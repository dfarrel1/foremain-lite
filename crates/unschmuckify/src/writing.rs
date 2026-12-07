//! `check`: the prose checker (skills/unschmuckify-writing/scripts/check).

use crate::common::{attr, fence_of, front_matter, looks_html, marker_exempts};
use crate::data::{self, konst, rx};
use crate::host::{is_off, Host, Out};
use crate::html::{Attrs, Handler, Parser};
use crate::pyre::{re, re_f, re_i, Rx};
use crate::pystr::{self, cut60, head, lstrip_chars, splitlines, strip};

const N: &str = "check";
pub const FAIL: &str = "FAIL";
pub const WARN: &str = "WARN";

pub struct Rule {
    pub id: &'static str,
    pub sev: &'static str,
    pub rx: &'static Rx,
    pub hint: &'static str,
}

pub fn rules() -> Vec<Rule> {
    data::rules(N)
        .iter()
        .filter(|r| !data::field(r, "pattern").is_empty())
        .map(|r| Rule {
            id: data::field(r, "id"),
            sev: data::field(r, "severity"),
            rx: re_f(data::field(r, "pattern"), "im"),
            hint: data::field(r, "hint"),
        })
        .collect()
}

/// (line, severity, rule id, match, hint)
pub type Hit = (usize, &'static str, String, String, String);

pub fn rule_ids() -> Vec<String> {
    let mut ids: Vec<String> = data::rules(N).iter().map(|r| data::field(r, "id").to_string()).collect();
    for x in ["hedge-stack", "em-dash", "staccato", "listicle", "jargon", "undefined-acronym", "unexplained-code"] {
        ids.push(x.into());
    }
    ids.sort();
    ids.dedup();
    ids
}

// ---------------------------------------------------------------- reading the text

struct HtmlText {
    skip: Vec<&'static str>,
    block: Vec<&'static str>,
    void: Vec<&'static str>,
    stack: Vec<(String, bool)>,
    paras: Vec<(usize, String)>,
    cur: Vec<String>,
    cur_line: Option<usize>,
}

impl HtmlText {
    fn skipping(&self) -> bool {
        self.stack.iter().any(|(_, s)| *s)
    }
    fn flush(&mut self) {
        let joined = self.cur.concat();
        let text = strip(&re(r"\s+").sub(" ", &joined, 0)).to_string();
        if !text.is_empty() {
            self.paras.push((self.cur_line.unwrap_or(0), text));
        }
        self.cur.clear();
        self.cur_line = None;
    }
}

impl Handler for HtmlText {
    fn starttag(&mut self, _line: usize, tag: &str, attrs: &Attrs) {
        if self.block.contains(&tag) {
            self.flush();
        }
        if self.void.contains(&tag) {
            return;
        }
        let cls = attr(attrs, "class").unwrap_or("");
        let skip = self.skip.contains(&tag) || re(r"\b(?:bad|example)\b").is_match(cls);
        self.stack.push((tag.to_string(), skip));
    }
    fn endtag(&mut self, _line: usize, tag: &str) {
        if let Some(i) = self.stack.iter().rposition(|(t, _)| t == tag) {
            self.stack.truncate(i);
        }
        if self.block.contains(&tag) {
            self.flush();
        }
    }
    fn data(&mut self, line: usize, data: &str) {
        if self.skipping() {
            if !self.cur.is_empty() {
                self.cur.push(" ".into());
            }
            return;
        }
        if self.cur_line.is_none() && !strip(data).is_empty() {
            self.cur_line = Some(line);
        }
        self.cur.push(data.to_string());
    }
    fn comment(&mut self, _line: usize, data: &str) {
        if data.contains("unschmuck-ok") && !self.skipping() {
            self.cur.push(format!(" {} ", strip(data)));
        }
    }
}

pub fn html_paragraphs(text: &str) -> Vec<(usize, String)> {
    let mut h = HtmlText {
        skip: data::html_set(N, "skip"),
        block: data::html_set(N, "block"),
        void: data::html_set(N, "void"),
        stack: vec![],
        paras: vec![],
        cur: vec![],
        cur_line: None,
    };
    let mut p = Parser::new();
    p.run(text, &mut h);
    h.flush();
    h.paras
}

pub fn text_paragraphs(text: &str) -> Vec<(usize, String)> {
    let mut paras: Vec<(usize, String)> = vec![];
    let mut cur: Vec<String> = vec![];
    let mut start: Option<usize> = None;
    let mut fence: Option<String> = None;
    let lines = splitlines(text);
    let skip_to = front_matter(&lines);
    let flush = |paras: &mut Vec<(usize, String)>, cur: &mut Vec<String>, start: &mut Option<usize>| {
        if !cur.is_empty() {
            paras.push((start.unwrap_or(0), cur.join("\n")));
        }
        cur.clear();
        *start = None;
    };
    for (idx, raw) in lines.iter().enumerate() {
        let n = idx + 1;
        if n <= skip_to {
            continue;
        }
        let s = strip(raw);
        let f3 = fence_of(s);
        if f3 == "```" || f3 == "~~~" {
            fence = if fence.as_deref() == Some(f3) { None } else { Some(fence.unwrap_or_else(|| f3.to_string())) };
            flush(&mut paras, &mut cur, &mut start);
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if s.is_empty() {
            flush(&mut paras, &mut cur, &mut start);
            continue;
        }
        let body = re(r"^(?:[-*+]|\d+\.)\s+").sub("", s, 1);
        let body = re(r"^(?:\*\*|_)").sub("", &body, 1);
        if s.starts_with('>') || re(r"(?:Bad|Before)\b\s*:").matches(&body).is_some() {
            flush(&mut paras, &mut cur, &mut start);
            continue;
        }
        let line = re(r"`[^`]*`").sub("CODE", raw, 0);
        let line = re(r"<!--(?!\s*unschmuck-ok).*?-->").sub(" ", &line, 0);
        let line = re(r"<(?!!--)[^>]+>").sub(" ", &line, 0);
        let newblock = re(r"\s*(?:[-*+]\s|\d+\.\s|#|\|)").matches(raw).is_some();
        if newblock {
            flush(&mut paras, &mut cur, &mut start);
        }
        if start.is_none() {
            start = Some(n);
        }
        cur.push(line);
        if newblock && (s.starts_with('#') || s.starts_with('|')) {
            flush(&mut paras, &mut cur, &mut start);
        }
    }
    flush(&mut paras, &mut cur, &mut start);
    paras
}

fn sentences(para: &str) -> Vec<(usize, &str)> {
    let mut out = vec![];
    let mut pos = 0;
    for c in rx(N, "SENT_END").finditer(para) {
        let m = c.m0();
        out.push((pos, &para[pos..m.start]));
        pos = m.end;
    }
    if pos < para.len() {
        out.push((pos, &para[pos..]));
    }
    out
}

// ---------------------------------------------------------------- checks

pub struct Word {
    /// lowercase ASCII text every match contains; the regex is compiled only for text that holds it
    pub needle: String,
    pub pattern: String,
    pub plain: String,
}

pub struct Words {
    pub list: Vec<Word>,
    pub known: std::collections::HashSet<String>,
}

pub fn load_words() -> Words {
    let mut list = vec![];
    for line in data::WORDS_TSV.split_inclusive('\n') {
        if strip(line).is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.trim_end_matches('\n').split('\t').collect();
        if parts.len() < 2 {
            continue;
        }
        let phrase = parts[0].to_lowercase();
        let stem = escape(phrase.trim_end_matches('*'));
        let tail = if phrase.ends_with('*') { r"\w*" } else { "" };
        list.push(Word {
            needle: phrase.trim_end_matches('*').to_string(),
            pattern: format!(r"(?<![\w-]){stem}{tail}(?![\w-])"),
            plain: parts[1].to_string(),
        });
    }
    let known = data::KNOWN_TSV
        .split_inclusive('\n')
        .filter(|t| !strip(t).is_empty() && !t.starts_with('#'))
        .map(|t| strip(t).to_string())
        .collect();
    Words { list, known }
}

/// `re.escape`
pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii() {
            out.push(c);
        } else {
            out.push('\\');
            out.push(c);
        }
    }
    out
}

fn exempt(para: &str, offset: usize, rid: &str) -> bool {
    let line_start = para[..offset.min(para.len())].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = para[offset.min(para.len())..].find('\n').map(|i| i + offset);
    let line = &para[line_start..line_end.unwrap_or(para.len())];
    marker_exempts(line, rid)
}

type PHit = (usize, &'static str, String, String, String, usize);

fn check_paragraph(para: &str, rules: &[Rule], words: &Words) -> Vec<(usize, &'static str, String, String, String)> {
    let mut hits: Vec<PHit> = vec![];
    for r in rules {
        let has_h = r.rx.has_group("h");
        for c in r.rx.finditer(para) {
            let g = if has_h { c.name("h").filter(|m| !m.text.is_empty()) } else { None };
            let m = g.unwrap_or_else(|| c.m0());
            let text = m.text;
            let lead = text.len() - lstrip_chars(text, ".!?;:( \n").len();
            hits.push((
                m.start + lead,
                r.sev,
                r.id.to_string(),
                strip(&text[lead..]).to_string(),
                r.hint.to_string(),
                m.end,
            ));
        }
    }
    // (?i) also matches U+017F for s and U+212A for k; fold those before the substring test
    let folded: String = para
        .chars()
        .map(|c| match c {
            '\u{17f}' => 's',
            '\u{212a}' => 'k',
            c => c.to_ascii_lowercase(),
        })
        .collect();
    for w in &words.list {
        if !folded.contains(w.needle.as_str()) {
            continue;
        }
        for c in re_i(&w.pattern).finditer(para) {
            let m = c.m0();
            hits.push((m.start, WARN, "jargon".into(), m.text.to_string(), w.plain.clone(), m.end));
        }
    }
    let hedges = rx(N, "HEDGES");
    let word = re(r"[A-Za-z']+");
    let mut shorts = 0;
    for (off, s) in sentences(para) {
        let st = pystr::lstrip(s);
        let probe = if st.starts_with("May ") {
            st.to_string()
        } else {
            let mut ch = st.chars();
            match ch.next() {
                Some(c0) => format!("{}{}", c0.to_lowercase(), ch.as_str()),
                None => String::new(),
            }
        };
        let found = hedges.find_strs(&probe);
        if found.len() >= 2 {
            hits.push((
                off,
                FAIL,
                "hedge-stack".into(),
                found.join(", "),
                "keep at most one qualifier; say what would settle the uncertainty".into(),
                off,
            ));
        }
        let dashes = s.matches('—').count() + s.matches(" -- ").count();
        if dashes >= 2 {
            hits.push((
                off,
                FAIL,
                "em-dash".into(),
                head(strip(s), 60).to_string(),
                "two dashes in one sentence: split it, or use commas or parentheses".into(),
                off,
            ));
        } else if dashes == 1 {
            hits.push((
                off,
                WARN,
                "em-dash".into(),
                head(strip(s), 60).to_string(),
                "use a comma, colon or full stop instead".into(),
                off,
            ));
        }
        let n = word.count(s);
        if n > 0 && n <= 3 && strip(s).ends_with('.') {
            shorts += 1;
            if shorts >= 3 {
                hits.push((
                    off,
                    FAIL,
                    "staccato".into(),
                    strip(s).to_string(),
                    "three fragments in a row read as a slogan; write one sentence with the facts".into(),
                    off,
                ));
            }
        } else {
            shorts = 0;
        }
    }
    hits.sort_by(|a, b| {
        ((a.1 != FAIL), a.0, std::cmp::Reverse(a.5)).cmp(&((b.1 != FAIL), b.0, std::cmp::Reverse(b.5)))
    });
    let mut out = vec![];
    let mut spans: Vec<(usize, usize, String, &'static str)> = vec![];
    for h in hits {
        let start = h.0;
        let end = h.5.max(h.0 + 1);
        if exempt(para, start, &h.2) {
            continue;
        }
        let whole = matches!(h.2.as_str(), "hedge-stack" | "em-dash" | "staccato");
        if spans.iter().any(|(s, e, r, sev)| {
            (*r == h.2 && start < *e && end > *s) || (*sev == FAIL && *s <= start && end <= *e && !whole)
        }) {
            continue;
        }
        spans.push((start, end, h.2.clone(), h.1));
        out.push((h.0, h.1, h.2, h.3, h.4));
    }
    out.sort();
    out
}

fn is_acronym(part: &str) -> bool {
    let b = part.as_bytes();
    (2..=6).contains(&b.len())
        && b[0].is_ascii_uppercase()
        && b.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && b.iter().filter(|c| c.is_ascii_uppercase()).count() >= 2
}

fn check_references(paras: &[(usize, String)], known: &std::collections::HashSet<String>) -> Vec<Hit> {
    let mut acronyms: Vec<(String, usize)> = vec![];
    let mut codes: Vec<(String, usize)> = vec![];
    let mut defined = std::collections::HashSet::new();
    let token = rx(N, "TOKEN");
    let code = rx(N, "CODE");
    for (line, para) in paras {
        for c in re(r"\(([A-Z][A-Z0-9]{1,5})s?\)|\b([A-Z][A-Z0-9]{1,5})s? \(").finditer(para) {
            let g = c.get(1).or_else(|| c.get(2)).map(|m| m.text.to_string()).unwrap_or_default();
            defined.insert(g);
        }
        for tok in token.find_strs(para) {
            if tok == "CODE" {
                continue;
            }
            let rest = &tok[tok.chars().next().map(|c| c.len_utf8()).unwrap_or(0)..];
            let v_num = tok.starts_with(['v', 'V']) && !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
            if code.matches(tok).is_some() && !v_num && !known.contains(tok) {
                if !codes.iter().any(|(t, _)| t == tok) {
                    codes.push((tok.to_string(), *line));
                }
                continue;
            }
            for part in tok.split('-') {
                if is_acronym(part) && !known.contains(part) && !acronyms.iter().any(|(t, _)| t == part) {
                    acronyms.push((part.to_string(), *line));
                }
            }
        }
    }
    let mut hits = vec![];
    for (tok, line) in acronyms {
        if !defined.contains(&tok) && !defined.contains(tok.trim_end_matches('s')) {
            hits.push((
                line,
                WARN,
                "undefined-acronym".into(),
                tok,
                "spell it out once, or use the plain words".into(),
            ));
        }
    }
    for (tok, line) in codes {
        hits.push((line, WARN, "unexplained-code".into(), tok, "say what it names beside it, or drop the code".into()));
    }
    hits
}

fn listicle(paras: &[(usize, String)]) -> Vec<Hit> {
    let mut hits = vec![];
    let mut run: Vec<usize> = vec![];
    let word = re(r"[A-Za-z']+");
    let item = re(r"\s*(?:[-*+]|\d+\.)\s");
    let hint = "a run of fragments hides how the items relate; write the sentences";
    for (line, para) in paras {
        if item.matches(para).is_some() && word.count(para) <= 4 {
            run.push(*line);
            continue;
        }
        if run.len() >= 6 {
            hits.push((run[0], WARN, "listicle".into(), format!("{} fragment items", run.len()), hint.into()));
        }
        run.clear();
    }
    if run.len() >= 6 {
        hits.push((run[0], WARN, "listicle".into(), format!("{} fragment items", run.len()), hint.into()));
    }
    hits
}

fn words_of(text: &str) -> Vec<(usize, usize, String)> {
    re(r"[A-Za-z0-9][A-Za-z0-9']*")
        .finditer(text)
        .into_iter()
        .map(|c| {
            let m = c.m0();
            (m.start, m.end, m.text.to_lowercase())
        })
        .collect()
}

fn line_of(para: &str, off: usize) -> usize {
    para.as_bytes()[..off.min(para.len())].iter().filter(|&&b| b == b'\n').count()
}

/// brief-echo: headings, kickers and short standalone lines that name their reader or the brief (FAIL); the
/// same words in body text (WARN).
fn brief_echo(paras: &[(usize, String)]) -> Vec<Hit> {
    let short = konst(N, "BRIEF_ECHO_SHORT").as_u64().unwrap_or(12) as usize;
    let word = re(r"[A-Za-z']+");
    let bold_line = re(r"^\s*(?:[-*+]\s+)?(?:\*\*|__)[^*_\n]+(?:\*\*|__)\s*:?\s*$");
    let mut hits = vec![];
    for (line, para) in paras {
        let standalone = strip(para).starts_with('#') || word.count(para) <= short;
        for c in rx(N, "BRIEF_ECHO").finditer(para) {
            let m = c.m0();
            if exempt(para, m.start, "brief-echo") {
                continue;
            }
            let ls = para[..m.start].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let le = para[m.start..].find('\n').map(|i| i + m.start).unwrap_or(para.len());
            let fail = standalone || bold_line.matches(&para[ls..le]).is_some();
            let sev = if fail { FAIL } else { WARN };
            hits.push((
                line + line_of(para, m.start),
                sev,
                "brief-echo".into(),
                m.text.to_string(),
                data::rules(N)
                    .iter()
                    .find(|r| data::field(r, "id") == "brief-echo" && data::field(r, "severity") == sev)
                    .map(|r| data::field(r, "hint").to_string())
                    .unwrap_or_default(),
            ));
        }
    }
    hits
}

/// brief-echo with --brief: every run of BRIEF_COPY_RUN or more consecutive words the output shares with the
/// brief, once per run.
pub fn brief_copies(paras: &[(usize, String)], brief: &str) -> Vec<Hit> {
    let n = konst(N, "BRIEF_COPY_RUN").as_u64().unwrap_or(6) as usize;
    let bw: Vec<String> = words_of(brief).into_iter().map(|w| w.2).collect();
    let grams: std::collections::HashSet<String> = bw.windows(n).map(|w| w.join(" ")).collect();
    let mut hits = vec![];
    if grams.is_empty() {
        return hits;
    }
    for (line, para) in paras {
        let ws = words_of(para);
        let mut i = 0;
        while i + n <= ws.len() {
            let key = ws[i..i + n].iter().map(|w| w.2.as_str()).collect::<Vec<_>>().join(" ");
            if !grams.contains(&key) {
                i += 1;
                continue;
            }
            let mut j = i + n;
            while j < ws.len() {
                let k = ws[j + 1 - n..=j].iter().map(|w| w.2.as_str()).collect::<Vec<_>>().join(" ");
                if !grams.contains(&k) {
                    break;
                }
                j += 1;
            }
            let (s, e) = (ws[i].0, ws[j - 1].1);
            if !exempt(para, s, "brief-echo") {
                hits.push((
                    line + line_of(para, s),
                    FAIL,
                    "brief-echo".into(),
                    re(r"\s+").sub(" ", &para[s..e], 0),
                    format!("{} words copied from the brief; write what the content says, not the request", j - i),
                ));
            }
            i = j;
        }
    }
    hits
}

pub fn check_text(text: &str, is_html: bool, words: &Words) -> (Vec<Hit>, usize) {
    check_text_brief(text, is_html, words, None)
}

pub fn check_text_brief(text: &str, is_html: bool, words: &Words, brief: Option<&str>) -> (Vec<Hit>, usize) {
    let rules = rules();
    let paras = if is_html { html_paragraphs(text) } else { text_paragraphs(text) };
    let mut hits: Vec<Hit> = vec![];
    for (line, para) in &paras {
        for (off, sev, rid, m, hint) in check_paragraph(para, &rules, words) {
            let nl = para.as_bytes()[..off.min(para.len())].iter().filter(|&&b| b == b'\n').count();
            hits.push((line + nl, sev, rid, m, hint));
        }
    }
    hits.extend(check_references(&paras, &words.known));
    hits.extend(brief_echo(&paras));
    if let Some(b) = brief {
        hits.extend(brief_copies(&paras, b));
    }
    if !is_html {
        hits.extend(listicle(&paras));
    }
    hits.sort_by_key(|h| (h.0, h.1 != FAIL));
    let word = re(r"[A-Za-z']+");
    let n = paras.iter().map(|(_, p)| word.count(p)).sum();
    (hits, n)
}

fn report(out: &mut Out, path: &str, hits: &[Hit], words: usize, strict: bool, show_all: bool) -> bool {
    let cap = konst(N, "WARN_CAP").as_u64().unwrap_or(10) as usize;
    let fails = hits.iter().filter(|h| h.1 == FAIL).count();
    let warns = hits.len() - fails;
    let mut shown = 0;
    for (line, sev, rid, m, hint) in hits {
        if *sev == WARN {
            shown += 1;
            if shown > cap && !show_all {
                continue;
            }
        }
        out.line(&format!("{path}:{line}: {sev} {rid} \"{}\" -> {hint}", cut60(m)));
    }
    if warns > cap && !show_all {
        out.line(&format!("... {} more WARN (--all to show)", warns - cap));
    }
    let verdict = if fails > 0 || (strict && warns > 0) { "FAIL" } else { "PASS" };
    out.line(&format!("check: {verdict} {path}: {fails} fail, {warns} warn, {words} words checked"));
    verdict == "PASS"
}

pub fn main(args: &[String], host: &mut dyn Host, out: &mut Out) -> i32 {
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        out.line(data::doc(N));
        return if args.is_empty() { 2 } else { 0 };
    }
    if args[0] == "--list" {
        let rules = rules();
        for rid in rule_ids() {
            let mut sevs: Vec<&str> = rules.iter().filter(|r| r.id == rid).map(|r| r.sev).collect();
            sevs.sort();
            sevs.dedup();
            let sev = if sevs.is_empty() { "FAIL/WARN".to_string() } else { sevs.join("/") };
            let hint = rules.iter().find(|r| r.id == rid).map(|r| r.hint).unwrap_or("see references/catalog.md");
            out.line(&format!("{rid}\t{sev}\t{hint}"));
        }
        return 0;
    }
    if is_off(host, "final-only") {
        out.line("check: skipped (UNSCHMUCKIFY=off)");
        return 0;
    }
    let strict = args.iter().any(|a| a == "--strict");
    let show_all = args.iter().any(|a| a == "--all");
    let mut brief_path: Option<String> = None;
    let mut paths: Vec<&String> = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--strict" || a == "--all" {
            continue;
        } else if a == "--brief" {
            match it.next() {
                Some(p) => brief_path = Some(p.clone()),
                None => {
                    out.line("check: --brief needs a file (the ask or prompt the text was written from)");
                    return 2;
                }
            }
        } else if let Some(p) = a.strip_prefix("--brief=") {
            brief_path = Some(p.to_string());
        } else {
            paths.push(a);
        }
    }
    let brief = match &brief_path {
        Some(p) => match host.read(p) {
            Ok(t) => Some(t),
            Err(e) => {
                out.line(&format!("check: cannot read brief {p}: {e}"));
                return 2;
            }
        },
        None => None,
    };
    let words = load_words();
    let mut ok = true;
    for path in paths {
        let text = if path == "-" {
            host.stdin()
        } else {
            match host.read(path) {
                Ok(t) => t,
                Err(e) => {
                    out.line(&format!("check: cannot read {path}: {e}"));
                    return 2;
                }
            }
        };
        let is_html = looks_html(path, &text);
        let (hits, n) = check_text_brief(&text, is_html, &words, brief.as_deref());
        ok = report(out, path, &hits, n, strict, show_all) && ok;
    }
    if ok {
        0
    } else {
        1
    }
}
