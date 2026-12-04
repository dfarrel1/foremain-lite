//! `check-doc`: document formatting habits (skills/unschmuckify-documents/scripts/check-doc).
//! Its parser, markers and command line are shared with `check-design`.

use crate::common::{attr, fence_of, front_matter, marker_exempts};
use crate::data::{self, konst, rx};
use crate::host::{is_off, Host, Out};
use crate::html::{Attrs, Handler, Parser};
use crate::pyre::re;
use crate::pystr::{cut60, splitlines, strip, strip_chars};

const N: &str = "check-doc";
pub const FAIL: &str = "FAIL";
pub const WARN: &str = "WARN";

#[derive(Clone, Debug)]
pub struct Line {
    pub n: Option<usize>,
    pub kind: &'static str,
    pub level: usize,
    pub text: String,
    pub raw: String,
    pub example: bool,
    pub lang: String,
}

impl Line {
    fn new(n: Option<usize>, kind: &'static str, text: String, raw: &str) -> Line {
        Line { n, kind, level: 0, text, raw: raw.to_string(), example: false, lang: String::new() }
    }
}

/// (line, severity, rule id, match, hint)
pub type Hit = (Option<usize>, &'static str, &'static str, String, String);

pub fn words(text: &str) -> usize {
    rx(N, "WORD").count(text)
}

fn clean(raw: &str) -> String {
    let t = re(r"`[^`]*`").sub("CODE", raw, 0);
    re(r"<!--(?!\s*unschmuck-ok).*?-->").sub(" ", &t, 0)
}

fn char_len(s: &str) -> isize {
    s.chars().count() as isize
}

pub fn parse(numbered: &[(Option<usize>, String)]) -> Vec<Line> {
    let mut out: Vec<Line> = vec![];
    let mut fence: Option<String> = None;
    let mut stack: Vec<isize> = vec![];
    let mut prev_blank = true;
    let mut code_idx: Option<usize> = None;
    let ex_rx = re(r"^(?:\*\*|_)?(?:Bad|Before)\b\s*:");
    for (n, raw) in numbered {
        let raw = raw.as_str();
        let s = strip(raw);
        let f3 = fence_of(s);
        if f3 == "```" || f3 == "~~~" {
            if fence.is_none() {
                fence = Some(f3.to_string());
                let mut l = Line::new(*n, "code", String::new(), raw);
                l.lang = strip(&s[f3.len()..]).to_lowercase();
                out.push(l);
                code_idx = Some(out.len() - 1);
            } else if fence.as_deref() == Some(f3) {
                fence = None;
            }
            prev_blank = false;
            continue;
        }
        if fence.is_some() {
            if let Some(ci) = code_idx {
                out[ci].text.push_str(raw);
                out[ci].text.push('\n');
            }
            continue;
        }
        if s.is_empty() {
            prev_blank = true;
            continue;
        }
        let rest = raw.trim_start_matches([' ', '\t']).replace('\t', "    ");
        let indent = char_len(raw) - char_len(&rest);
        let hm = re(r"^(#{1,6})\s+(.*?)\s*#*\s*$").captures(s);
        if let (Some(h), true) = (hm.as_ref(), indent < 4) {
            let mut l = Line::new(*n, "heading", clean(h.str(2)), raw);
            l.level = h.str(1).len();
            out.push(l);
            stack.clear();
        } else if re(r"^([-*_])(?:\s*\1){2,}$").is_match(s) {
            out.push(Line::new(*n, "hr", String::new(), raw));
            stack.clear();
        } else if s.starts_with('|') {
            let sep = re(r"^\|?(?:\s*:?-{2,}:?\s*\|)+\s*(?::?-{2,}:?\s*)?\|?$").is_match(s);
            out.push(Line::new(*n, if sep { "tablesep" } else { "table" }, clean(s), raw));
        } else if s.starts_with('>') {
            out.push(Line::new(*n, "quote", clean(s), raw));
        } else {
            let expanded = raw.replace('\t', "    ");
            let b = re(r"^(\s*)(?:[-*+]|\d+[.)])\s+(.*)$").captures(&expanded);
            if let Some(b) = b {
                let ind = char_len(b.str(1));
                while !stack.is_empty() && ind < *stack.last().unwrap() {
                    stack.pop();
                }
                if stack.is_empty() || ind >= stack.last().unwrap() + 2 {
                    stack.push(ind);
                }
                let body = b.str(2);
                let ex = ex_rx.is_match(body);
                let text = if ex { "Bad: EXAMPLE".to_string() } else { clean(body) };
                let mut l = Line::new(*n, "bullet", text, raw);
                l.level = stack.len();
                l.example = ex;
                out.push(l);
            } else if out.last().is_some_and(|l| l.kind == "bullet") && (!prev_blank || indent >= 2) {
                let last = out.last_mut().unwrap();
                if !last.example {
                    last.text.push(' ');
                    last.text.push_str(&clean(s));
                }
                last.raw.push('\n');
                last.raw.push_str(raw);
            } else {
                if indent == 0 {
                    stack.clear();
                }
                let ex = ex_rx.is_match(s);
                let mut l = Line::new(*n, "para", if ex { "Bad: EXAMPLE".to_string() } else { clean(s) }, raw);
                l.example = ex;
                out.push(l);
            }
        }
        prev_blank = false;
    }
    out
}

struct HtmlToMd {
    skip: Vec<&'static str>,
    block: Vec<&'static str>,
    void: Vec<&'static str>,
    lines: Vec<(Option<usize>, String)>,
    stack: Vec<(String, bool)>,
    buf: Vec<String>,
    line: Option<usize>,
    prefix: String,
    lists: isize,
    quote: isize,
    cells: Option<Vec<String>>,
    cell: Option<Vec<String>>,
    pos: usize,
}

fn is_heading_tag(tag: &str) -> bool {
    tag.len() == 2 && tag.starts_with('h') && matches!(tag.as_bytes()[1], b'1'..=b'6')
}

impl HtmlToMd {
    fn skipping(&self) -> bool {
        self.stack.iter().any(|(_, s)| *s)
    }
    fn flush(&mut self) {
        let text = strip(&re(r"\s+").sub(" ", &self.buf.concat(), 0)).to_string();
        if !text.is_empty() {
            let q = "> ".repeat(self.quote.max(0) as usize);
            self.lines.push((Some(self.line.unwrap_or(self.pos)), format!("{q}{}{text}", self.prefix)));
        }
        self.buf.clear();
        self.line = None;
        self.prefix.clear();
    }
}

impl Handler for HtmlToMd {
    fn starttag(&mut self, line: usize, tag: &str, attrs: &Attrs) {
        self.pos = line;
        let cls = attr(attrs, "class").unwrap_or("").to_string();
        if self.skipping() {
            if !self.void.contains(&tag) {
                self.stack.push((tag.into(), true));
            }
            return;
        }
        if tag == "pre" {
            self.flush();
            self.lines.push((Some(line), "```".into()));
            self.stack.push((tag.into(), true));
            return;
        }
        if tag == "code" {
            self.buf.push(" CODE ".into());
            self.stack.push((tag.into(), true));
            return;
        }
        if tag == "img" || tag == "svg" {
            self.buf.push(" ![image](x) ".into());
        }
        if tag == "hr" {
            self.flush();
            self.lines.push((Some(line), "---".into()));
            return;
        }
        if self.void.contains(&tag) {
            if tag == "br" {
                self.flush();
            }
            return;
        }
        let skip = self.skip.contains(&tag) || re(r"\b(?:bad|example)\b").is_match(&cls);
        self.stack.push((tag.into(), skip));
        if skip {
            return;
        }
        if is_heading_tag(tag) {
            self.flush();
            self.prefix = format!("{} ", "#".repeat((tag.as_bytes()[1] - b'0') as usize));
        } else if tag == "ul" || tag == "ol" {
            self.flush();
            self.lists += 1;
        } else if tag == "li" {
            self.flush();
            self.prefix = format!("{}- ", "  ".repeat((self.lists - 1).max(0) as usize));
        } else if tag == "blockquote" {
            self.flush();
            self.quote += 1;
        } else if tag == "tr" {
            self.flush();
            self.cells = Some(vec![]);
            self.line = Some(line);
        } else if (tag == "td" || tag == "th") && self.cells.is_some() {
            self.cell = Some(vec![]);
        } else if tag == "strong" || tag == "b" {
            self.buf.push("**".into());
        } else if self.block.contains(&tag) {
            self.flush();
            if re(r"\b(?:note|warning|caution|callout|admonition|important|tip)\b").is_match(&cls) {
                self.buf.push("**Note** ".into());
            }
        }
        if tag == "svg" {
            let l = self.stack.len();
            self.stack[l - 1] = (tag.into(), true);
        }
    }

    fn endtag(&mut self, line: usize, tag: &str) {
        self.pos = line;
        let Some(i) = self.stack.iter().rposition(|(t, _)| t == tag) else { return };
        let was_skip = self.stack[..i].iter().any(|(_, s)| *s);
        self.stack.truncate(i);
        if was_skip {
            return;
        }
        if tag == "pre" {
            self.lines.push((Some(line), "```".into()));
        } else if tag == "strong" || tag == "b" {
            self.buf.push("**".into());
        } else if tag == "ul" || tag == "ol" {
            self.flush();
            self.lists = (self.lists - 1).max(0);
        } else if tag == "blockquote" {
            self.flush();
            self.quote = (self.quote - 1).max(0);
        } else if (tag == "td" || tag == "th") && self.cell.is_some() {
            let c = self.cell.take().unwrap().concat();
            let c = strip(&re(r"\s+").sub(" ", &c, 0)).to_string();
            if let Some(cells) = self.cells.as_mut() {
                cells.push(c);
            }
        } else if tag == "tr" && self.cells.is_some() {
            let cells = self.cells.take().unwrap();
            self.lines.push((self.line, format!("| {} |", cells.join(" | "))));
            self.line = None;
        } else if is_heading_tag(tag) || tag == "li" || tag == "p" || self.block.contains(&tag) {
            self.flush();
        }
    }

    fn comment(&mut self, line: usize, data: &str) {
        self.pos = line;
        if data.contains("unschmuck-ok") {
            self.buf.push(format!(" <!-- {} --> ", strip(data)));
        }
    }

    fn data(&mut self, line: usize, data: &str) {
        self.pos = line;
        if self.skipping() {
            return;
        }
        if let Some(c) = self.cell.as_mut() {
            c.push(data.to_string());
            return;
        }
        if self.line.is_none() && !strip(data).is_empty() {
            self.line = Some(line);
        }
        self.buf.push(data.to_string());
    }
}

pub fn is_html_input(path: &str, text: &str) -> bool {
    crate::common::looks_html(path, text)
}

pub fn load_text(path: &str, text: &str) -> Vec<Line> {
    let numbered: Vec<(Option<usize>, String)> = if is_html_input(path, text) {
        let mut h = HtmlToMd {
            skip: data::html_set(N, "skip"),
            block: data::html_set(N, "block"),
            void: data::html_set(N, "void"),
            lines: vec![],
            stack: vec![],
            buf: vec![],
            line: None,
            prefix: String::new(),
            lists: 0,
            quote: 0,
            cells: None,
            cell: None,
            pos: 1,
        };
        let mut p = Parser::new();
        p.run(text, &mut h);
        h.pos = p.lineno;
        h.flush();
        h.lines
    } else {
        let raw = splitlines(text);
        let skip = front_matter(&raw);
        raw.iter().enumerate().filter(|(i, _)| i + 1 > skip).map(|(i, r)| (Some(i + 1), r.to_string())).collect()
    };
    parse(&numbered)
}

// ---------------------------------------------------------------- helpers shared with check-design

pub fn markers(lines: &[Line]) -> std::collections::HashSet<String> {
    let mut ids = std::collections::HashSet::new();
    for ln in lines {
        for c in re(r"unschmuck-ok:\s*([\w ,-]+)").finditer(&ln.raw) {
            for x in re(r"[\s,]+").split(c.str(1)) {
                if !x.is_empty() {
                    ids.insert(x.to_string());
                }
            }
        }
    }
    ids
}

pub fn line_exempt(ln: &Line, rid: &str) -> bool {
    marker_exempts(&ln.raw, rid)
}

/// [(heading index or None, body indices)]
pub fn sections(lines: &[Line]) -> Vec<(Option<usize>, Vec<usize>)> {
    let mut out = vec![];
    let mut cur = None;
    let mut body = vec![];
    for (i, ln) in lines.iter().enumerate() {
        if ln.kind == "heading" {
            out.push((cur, std::mem::take(&mut body)));
            cur = Some(i);
        } else {
            body.push(i);
        }
    }
    out.push((cur, body));
    out
}

/// Body of the heading at i (indices i+1..j) and j.
pub fn subtree(lines: &[Line], i: usize) -> (usize, usize) {
    let lvl = lines[i].level;
    let mut j = i + 1;
    while j < lines.len() && !(lines[j].kind == "heading" && lines[j].level <= lvl) {
        j += 1;
    }
    (i + 1, j)
}

pub fn count_sentences<'a>(body: impl Iterator<Item = &'a Line>) -> usize {
    let sent = rx(N, "SENT");
    let mut n = 0;
    for ln in body {
        match ln.kind {
            "bullet" => n += sent.count(&ln.text).max(1),
            "table" | "code" => n += 1,
            "para" | "quote" => {
                let c = sent.count(&ln.text);
                n += if c == 0 { 1 } else { c };
            }
            _ => {}
        }
    }
    n
}

pub fn heading_text(ln: &Line) -> String {
    let t = re(r"^[\d.\s]+").sub("", &ln.text, 1);
    let t = rx(N, "EMOJI").sub("", &t, 0);
    strip_chars(&t, " *_:").to_string()
}

fn rule_hint(rid: &str) -> String {
    data::hint(N, rid).to_string()
}

// ---------------------------------------------------------------- checks

pub fn check_lines(lines: &[Line]) -> Vec<Hit> {
    let mut hits: Vec<Hit> = vec![];
    let doc_ok = markers(lines);
    let mut hit = |ln: Option<&Line>, sev: &'static str, rid: &'static str, m: String, per_line: bool| {
        let n = match ln {
            Some(l) => l.n,
            None => Some(1),
        };
        if doc_ok.contains(rid) && !per_line {
            return;
        }
        if per_line {
            if let Some(l) = ln {
                if line_exempt(l, rid) {
                    return;
                }
            }
        }
        hits.push((n, sev, rid, m, rule_hint(rid)));
    };

    // bullet-fragmentation
    let units: Vec<&Line> = lines.iter().filter(|l| l.kind == "bullet" || l.kind == "para").collect();
    if units.len() >= 8 {
        let short: Vec<&Line> =
            units.iter().copied().filter(|l| l.kind == "bullet" && !l.example && words(&l.text) <= 8).collect();
        let share = short.len() as f64 / units.len() as f64;
        if share > 0.4 {
            hit(
                short.first().copied(),
                if share > 0.6 { FAIL } else { WARN },
                "bullet-fragmentation",
                format!("{} of {} text lines are short bullets ({:.0}%)", short.len(), units.len(), share * 100.0),
                false,
            );
        }
    }

    // bold-everywhere and inline-header-list
    let label = rx(N, "LABEL");
    let bold = rx(N, "BOLD");
    let (mut spans, mut nwords) = (0usize, 0usize);
    let mut first_bold: Option<&Line> = None;
    let mut run: Vec<&Line> = vec![];
    for ln in lines {
        if matches!(ln.kind, "para" | "bullet" | "table") && !ln.example {
            let mut t = ln.text.clone();
            nwords += words(&t);
            if ln.kind == "bullet" && label.matches(&t).is_some() {
                t = label.sub("", &t, 1);
            }
            let found = bold.count(&t);
            if found > 0 && first_bold.is_none() {
                first_bold = Some(ln);
            }
            spans += found;
        }
        if ln.kind == "bullet" && label.matches(&ln.text).is_some() {
            run.push(ln);
            continue;
        }
        if run.len() >= 6 {
            hit(
                Some(run[0]),
                WARN,
                "inline-header-list",
                format!("{} bullets start with a bold label", run.len()),
                true,
            );
        }
        run.clear();
    }
    if run.len() >= 6 {
        hit(Some(run[0]), WARN, "inline-header-list", format!("{} bullets start with a bold label", run.len()), true);
    }
    if nwords >= 50 && spans >= 3 {
        let dens = (spans * 100) as f64 / nwords as f64;
        if dens > 2.0 {
            hit(
                first_bold,
                if dens > 4.0 { FAIL } else { WARN },
                "bold-everywhere",
                format!("{spans} bold spans in {nwords} words ({dens:.1} per 100)"),
                false,
            );
        }
    }

    // heading-per-sentence
    let mut filled: Vec<(usize, usize, bool)> = vec![];
    for (h, body) in sections(lines) {
        let Some(h) = h else { continue };
        let c = count_sentences(body.iter().map(|&i| &lines[i]));
        let ex = body.iter().any(|&i| lines[i].example);
        if c > 0 {
            filled.push((h, c, ex));
        }
    }
    let short: Vec<usize> =
        filled.iter().filter(|(h, c, ex)| *c <= 2 && !ex && lines[*h].level > 1).map(|x| x.0).collect();
    if short.len() >= 3 && short.len() * 3 >= filled.len() {
        hit(
            Some(&lines[short[0]]),
            FAIL,
            "heading-per-sentence",
            format!("{} of {} sections hold 1 or 2 sentences", short.len(), filled.len()),
            false,
        );
    }

    // tables
    let mut i = 0;
    while i < lines.len() {
        if lines[i].kind == "table" || lines[i].kind == "tablesep" {
            let mut j = i;
            while j < lines.len()
                && (lines[j].kind == "table" || lines[j].kind == "tablesep")
                && diff_n(&lines[j], &lines[j - usize::from(j > i)]) <= 1
            {
                j += 1;
            }
            let block = &lines[i..j];
            let rows: Vec<Vec<String>> = block
                .iter()
                .filter(|l| l.kind == "table")
                .map(|l| {
                    let t = strip_chars(strip(&l.text), "|");
                    re(r"(?<!\\)\|").split(t).iter().map(|c| strip(c).to_string()).collect()
                })
                .collect();
            let data: &[Vec<String>] =
                if block.iter().any(|l| l.kind == "tablesep") && !rows.is_empty() { &rows[1..] } else { &rows };
            if data.len() >= 3 && rows.iter().all(|r| r.len() == 2) {
                let a = data.iter().map(|r| words(&r[0])).sum::<usize>() as f64 / data.len() as f64;
                let b = data.iter().map(|r| words(&r[1])).sum::<usize>() as f64 / data.len() as f64;
                if a <= 4.0 && b >= 8.0 {
                    hit(
                        Some(&block[0]),
                        WARN,
                        "table-should-be-prose",
                        format!("2-column table, {} rows of label and sentence", data.len()),
                        true,
                    );
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }

    // nested-bullets
    let mut flagged = false;
    for ln in lines {
        if ln.kind != "bullet" {
            flagged = false;
            continue;
        }
        if ln.level >= 4 && !flagged {
            hit(Some(ln), WARN, "nested-bullets", format!("list item at level {}", ln.level), true);
            flagged = true;
        }
    }

    // headings
    let emoji = rx(N, "EMOJI");
    let restate = rx(N, "RESTATE");
    let mut h1s = 0;
    let mut prev: Option<usize> = None;
    let mut restating: Vec<&Line> = vec![];
    for ln in lines {
        if ln.kind != "heading" {
            continue;
        }
        if emoji.is_match(&ln.text) {
            hit(Some(ln), FAIL, "emoji-headings", strip(&ln.text).to_string(), true);
        }
        if ln.level == 1 {
            h1s += 1;
            if h1s == 2 {
                hit(Some(ln), WARN, "header-soup", format!("second H1: {}", strip(&ln.text)), true);
            }
        }
        if let Some(p) = prev {
            if ln.level > p + 1 {
                hit(Some(ln), WARN, "header-soup", format!("H{p} then H{}: {}", ln.level, strip(&ln.text)), true);
            }
        }
        prev = Some(ln.level);
        let ht = heading_text(ln);
        if restate.matches(&ht).is_some() {
            hit(Some(ln), WARN, "restating-section", ht, true);
            restating.push(ln);
        }
    }
    if restating.len() >= 2 {
        let names: Vec<String> = restating.iter().take(4).map(|l| heading_text(l)).collect();
        hit(Some(restating[1]), FAIL, "summary-sandwich", names.join(" + "), false);
    }

    // horizontal rules and callouts
    let hrs: Vec<&Line> = lines.iter().filter(|l| l.kind == "hr").collect();
    if hrs.len() > 3 {
        hit(Some(hrs[3]), WARN, "rule-separators", format!("{} horizontal rules", hrs.len()), false);
    }
    let cq = rx(N, "CALLOUT_Q");
    let cp = rx(N, "CALLOUT_P");
    let calls: Vec<&Line> = lines
        .iter()
        .filter(|l| {
            (l.kind == "quote" && cq.matches(&l.text).is_some())
                || ((l.kind == "para" || l.kind == "bullet") && cp.matches(&l.text).is_some())
        })
        .collect();
    if calls.len() > 3 {
        hit(Some(calls[3]), WARN, "callout-overuse", format!("{} callouts", calls.len()), false);
    }

    // structure-first
    if let Some(first) = lines.iter().find(|l| matches!(l.kind, "para" | "bullet" | "table" | "code")) {
        if first.kind == "para" {
            let t = re(r"^[*_]+").sub("", strip(&first.text), 1);
            if let Some(m) = rx(N, "STRUCT").match_m(&t) {
                hit(Some(first), WARN, "structure-first", m.text.to_string(), true);
            }
        }
    }
    hits
}

fn diff_n(a: &Line, b: &Line) -> i64 {
    a.n.unwrap_or(0) as i64 - b.n.unwrap_or(0) as i64
}

// ---------------------------------------------------------------- output

fn fmt_line(n: Option<usize>) -> String {
    n.map(|x| x.to_string()).unwrap_or_else(|| "None".into())
}

pub fn report(out: &mut Out, name: &str, path: &str, mut hits: Vec<Hit>, strict: bool, show_all: bool) -> bool {
    let max_warn = konst(N, "MAX_WARN").as_u64().unwrap_or(10) as usize;
    hits.sort_by_key(|h| (h.0, h.1 != FAIL));
    let fails = hits.iter().filter(|h| h.1 == FAIL).count();
    let warns = hits.len() - fails;
    let mut shown = 0;
    for (line, sev, rid, m, hint) in &hits {
        if *sev != FAIL {
            if !show_all && shown >= max_warn {
                continue;
            }
            shown += 1;
        }
        let m = cut60(&m.replace('\n', " "));
        out.line(&format!("{path}:{}: {sev} {rid} \"{m}\" -> {hint}", fmt_line(*line)));
    }
    if warns > shown {
        out.line(&format!("... {} more WARN (--all to show)", warns - shown));
    }
    let verdict = if fails > 0 || (strict && warns > 0) { "FAIL" } else { "PASS" };
    out.line(&format!("{name}: {verdict} {path}: {fails} fail, {warns} warn"));
    verdict == "PASS"
}

/// The command line shared by check-doc and check-design.
pub fn run(args: &[String], name: &str, host: &mut dyn Host, out: &mut Out, checker: fn(&[Line]) -> Vec<Hit>) -> i32 {
    if is_off(host, "") {
        out.line(&format!("{name}: skipped (UNSCHMUCKIFY=off)"));
        return 0;
    }
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        out.line(data::doc(name));
        return if args.is_empty() { 2 } else { 0 };
    }
    if args[0] == "--list" {
        for r in data::rules(name) {
            out.line(&format!(
                "{}\t{}\t{}\t{}",
                data::field(r, "id"),
                data::field(r, "severity"),
                data::field(r, "threshold"),
                data::field(r, "hint")
            ));
        }
        return 0;
    }
    let strict = args.iter().any(|a| a == "--strict");
    let show_all = args.iter().any(|a| a == "--all");
    let paths: Vec<&String> = args.iter().filter(|a| *a != "--strict" && *a != "--all").collect();
    if paths.is_empty() {
        out.line(&format!("{name}: no file given"));
        return 2;
    }
    let mut ok = true;
    for path in paths {
        let text = if path == "-" {
            host.stdin()
        } else {
            match host.read(path) {
                Ok(t) => t,
                Err(e) => {
                    out.line(&format!("{name}: cannot read {path}: {e}"));
                    return 2;
                }
            }
        };
        let lines = load_text(path, &text);
        ok = report(out, name, path, checker(&lines), strict, show_all) && ok;
    }
    if ok {
        0
    } else {
        1
    }
}

pub fn main(args: &[String], host: &mut dyn Host, out: &mut Out) -> i32 {
    run(args, N, host, out, check_lines)
}
