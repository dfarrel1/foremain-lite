//! `check-generated`: PR descriptions, commit messages, changelogs, release notes, status reports
//! (skills/unschmuckify-generated/scripts/check-generated). It runs the prose checker on the same text.

use crate::data::{self, konst, rx};
use crate::host::{is_off, Host, Out};
use crate::pyre::{re, re_i};
use crate::pystr::{basename, cut60 as _cut60, splitlines, strip, strip_chars};
use crate::writing;

const N: &str = "check-generated";
const FAIL: &str = "FAIL";
const WARN: &str = "WARN";

/// (line, severity, rule id, match, hint)
pub type Hit = (usize, &'static str, String, String, String);

struct L {
    n: usize,
    raw: String,
    clean: String,
    kind: &'static str,
}

fn t(key: &str) -> f64 {
    data::threshold(N, key)
}

fn hint(rid: &str) -> String {
    data::hint(N, rid).to_string()
}

fn read_lines(text: &str) -> Vec<L> {
    let mut out = vec![];
    let mut fence: Option<String> = None;
    let lines = splitlines(text);
    let skip = crate::common::front_matter(&lines);
    let bullet = rx(N, "BULLET");
    for (i, raw) in lines.iter().enumerate() {
        let n = i + 1;
        let s = strip(raw);
        let mk = |kind| L { n, raw: raw.to_string(), clean: String::new(), kind };
        if n <= skip {
            out.push(mk("fence"));
            continue;
        }
        let f3 = crate::common::fence_of(s);
        if f3 == "```" || f3 == "~~~" {
            fence = if fence.as_deref() == Some(f3) { None } else { Some(fence.unwrap_or_else(|| f3.to_string())) };
            out.push(mk("fence"));
            continue;
        }
        if fence.is_some() || (raw.starts_with("    ") && bullet.matches(raw).is_none()) {
            out.push(mk("fence"));
            continue;
        }
        let clean = re(r"`[^`]*`").sub("CODE", raw, 0);
        let clean = re(r"<!--(?!\s*unschmuck-ok).*?-->").sub(" ", &clean, 0);
        let clean = re(r"\]\([^)]*\)").sub("]", &clean, 0);
        let body = bullet.sub("", s, 1);
        let k = if s.is_empty() {
            "blank"
        } else if s.starts_with('>') {
            "quote"
        } else if re(r"(?:\*\*)?(?:Bad|Before)\b\s*:").matches(&body).is_some() {
            "bad"
        } else if s.starts_with('#')
            || re(r"^\*\*[^*]{1,60}\*\*:?$").is_match(s)
            || re(r"^[A-Z][\w /&-]{1,40}:$").is_match(s)
        {
            "head"
        } else if bullet.matches(raw).is_some() {
            "bullet"
        } else if s.starts_with('|') {
            "table"
        } else {
            "text"
        };
        out.push(L { n, raw: raw.to_string(), clean, kind: k });
    }
    out
}

fn prose_sentences(lines: &[L]) -> Vec<(usize, String)> {
    let mut sents = vec![];
    let mut para: Vec<String> = vec![];
    let mut start: Option<usize> = None;
    let sent_end = rx(N, "SENT_END");
    let flush = |para: &mut Vec<String>, start: &mut Option<usize>, sents: &mut Vec<(usize, String)>| {
        if !para.is_empty() {
            let joined = para.join(" ");
            let mut pos = 0;
            let ms = sent_end.finditer(&joined);
            let mut ends: Vec<Option<(usize, usize)>> = ms.iter().map(|c| Some((c.m0().start, c.m0().end))).collect();
            ends.push(None);
            for m in ends {
                let end = m.map(|x| x.0).unwrap_or(joined.len());
                let s = strip(&joined[pos..end]);
                if !s.is_empty() {
                    sents.push((start.unwrap_or(0), s.to_string()));
                }
                if let Some(x) = m {
                    pos = x.1;
                }
            }
        }
        para.clear();
        *start = None;
    };
    let trailer = re(r"(?i)^\s*(?:signed-off-by|co-authored-by|reviewed-by|change-id|fixes|closes|refs?)\s*:");
    for l in lines {
        if l.kind == "text" && trailer.matches(&l.raw).is_none() {
            if start.is_none() {
                start = Some(l.n);
            }
            para.push(strip(&l.clean).to_string());
        } else {
            flush(&mut para, &mut start, &mut sents);
        }
    }
    flush(&mut para, &mut start, &mut sents);
    sents
}

pub fn guess_kind(path: &str, text: &str) -> &'static str {
    let name = basename(path).to_lowercase();
    if name.contains("changelog") || name == "changes.md" || name.contains("history") {
        return "changelog";
    }
    if name.contains("release") {
        return "release";
    }
    if name.contains("status") || name.contains("report") || name.contains("standup") {
        return "status";
    }
    if name.contains("commit") || name.ends_with(".commit") {
        return "commit";
    }
    if re(r"(?m)^#{1,3}\s*\[?v?\d+\.\d+(?:\.\d+)?\]?(?:\s*-\s*\d{4}-\d\d-\d\d)?\s*$").is_match(text) {
        return "changelog";
    }
    let st = strip(text);
    let first = if st.is_empty() { "" } else { splitlines(st).first().copied().unwrap_or("") };
    let tl = splitlines(text);
    if re(r"^(?:[a-z]+(?:\([^)]*\))?!?: |\S.{0,71}$)").matches(first).is_some()
        && (tl.len() < 2 || strip(tl[1]).is_empty())
        && !first.starts_with('#')
    {
        return "commit";
    }
    "pr"
}

fn exempt(raw: &str, rid: &str) -> bool {
    crate::common::marker_exempts(raw, rid)
}

fn cut(s: &str) -> String {
    let s = strip(&re(r"\s+").sub(" ", s, 0)).to_string();
    _cut60(&s)
}

fn is_template_head(s: &str) -> bool {
    rx(N, "TEMPLATE_HEADS").matches(s).is_some()
}

fn title_of(raw: &str) -> String {
    strip(&re(r"^#+\s*|\*\*|:$").sub("", strip(raw), 0)).to_string()
}

pub fn check(text: &str, kind: &str, diff_lines: Option<i64>) -> (Vec<Hit>, usize) {
    let lines = read_lines(text);
    let by_n: std::collections::HashMap<usize, &str> = lines.iter().map(|l| (l.n, l.raw.as_str())).collect();
    let mut hits: Vec<Hit> = vec![];
    let hit = |hits: &mut Vec<Hit>, n: usize, sev: &'static str, rid: &str, m: &str| {
        if !exempt(by_n.get(&n).copied().unwrap_or(""), rid) {
            hits.push((n, sev, rid.to_string(), cut(m), hint(rid)));
        }
    };
    let checked: Vec<&L> = lines.iter().filter(|l| !matches!(l.kind, "fence" | "quote" | "bad" | "blank")).collect();
    let mut sents = prose_sentences(&lines);
    let bullets: Vec<&L> = lines.iter().filter(|l| l.kind == "bullet").collect();
    let word = re(r"[A-Za-z0-9']+");
    let words: usize = lines.iter().filter(|l| l.kind != "fence").map(|l| word.count(&l.raw)).sum();
    let bullet_rx = rx(N, "BULLET");

    if kind == "commit" && !checked.is_empty() && (checked[0].kind == "text" || checked[0].kind == "head") {
        let c0 = checked[0];
        if sents.is_empty() || sents[0].0 != c0.n {
            sents.insert(0, (c0.n, strip(&c0.clean).to_string()));
        }
    }

    // no-orientation
    if ["pr", "commit", "release", "status"].contains(&kind) {
        if sents.is_empty() {
            let n = checked.first().map(|l| l.n).unwrap_or(1);
            hit(&mut hits, n, FAIL, "no-orientation", if checked.is_empty() { "empty" } else { "no opening sentence" });
        } else {
            let (n, first) = (sents[0].0, sents[0].1.clone());
            let effect = rx(N, "EFFECT");
            if rx(N, "OPENER_FAIL").matches(&first).is_some() {
                hit(&mut hits, n, FAIL, "no-orientation", &first);
            } else if kind != "commit" && !sents.iter().take(2).any(|(_, s)| effect.is_match(s)) {
                hit(&mut hits, n, WARN, "no-orientation", &first);
            }
        }
    }
    let head_lines: Vec<&L> = lines.iter().filter(|l| l.kind == "head").collect();
    if kind == "pr" && !head_lines.is_empty() && head_lines[0].n == checked.first().map(|l| l.n).unwrap_or(0) {
        let raw = strip(&head_lines[0].raw);
        if re_i(r"^#+\s*(?:summary|what|changes|overview|description)\s*:?\s*$").matches(raw).is_some() {
            hit(&mut hits, head_lines[0].n, FAIL, "no-orientation", raw);
        }
    }

    // file-dump
    let mut rows: Vec<(usize, String)> = bullets.iter().map(|l| (l.n, bullet_rx.sub("", strip(&l.raw), 1))).collect();
    for l in &lines {
        if l.kind == "table" && re(r"^\|?\s*:?-{3,}").matches(strip(&l.raw)).is_none() {
            let cell = strip_chars(strip(&l.raw), "|").split('|').next().unwrap_or("");
            rows.push((l.n, strip(cell).to_string()));
        }
    }
    let path_rx = rx(N, "PATH");
    let pathy: Vec<&(usize, String)> = rows.iter().filter(|(_, r)| path_rx.matches(r).is_some()).collect();
    if rows.len() as f64 >= t("file_dump_min") && pathy.len() as f64 > t("file_dump_share") * rows.len() as f64 {
        hit(
            &mut hits,
            pathy[0].0,
            FAIL,
            "file-dump",
            &format!("{} of {} bullets start with a path", pathy.len(), rows.len()),
        );
    }

    // line-restatement
    let restate_rx = rx(N, "RESTATE");
    let reason = rx(N, "REASON");
    let restate: Vec<(usize, String)> = bullets
        .iter()
        .map(|l| (l.n, bullet_rx.sub("", strip(&l.raw), 1)))
        .filter(|(_, r)| restate_rx.matches(r).is_some() && !reason.is_match(r))
        .collect();
    if restate.len() as f64 > t("restate_fail") {
        hit(&mut hits, restate[0].0, FAIL, "line-restatement", &format!("{} bullets restate the diff", restate.len()));
    } else if restate.len() as f64 > t("restate_warn") {
        hit(&mut hits, restate[0].0, WARN, "line-restatement", &format!("{} bullets restate the diff", restate.len()));
    }

    // insider-reference
    let known = data::strs(konst(N, "KNOWN"));
    let mut refs: Vec<(String, usize)> = vec![];
    let (sha, ticket, short) = (rx(N, "SHA"), rx(N, "TICKET"), rx(N, "SHORT"));
    let short_case = rx(N, "SHORT_CASE");
    for l in &lines {
        if matches!(l.kind, "quote" | "bad" | "fence") || exempt(&l.raw, "insider-reference") {
            continue;
        }
        if re(r"(?i)^\s*(?:(?:fixes|closes|refs?|reverts?|link)\s*:|(?:fixes|closes|resolves) #\d|\(?cherry picked from commit)").matches(&l.raw).is_some() {
            continue;
        }
        for (ri, r) in [sha, ticket, short].iter().enumerate() {
            for c in r.finditer(&l.raw) {
                let m = c.m0();
                let tok = m.text;
                if known.contains(&tok.to_uppercase().as_str()) || known.contains(&tok) {
                    continue;
                }
                if ri == 2
                    && short_case.matches(tok).is_none()
                    && re(r"(?i)(?:lane|track|wave|phase|group|row)").matches(tok).is_none()
                {
                    continue;
                }
                if ri == 2 && re(r"[A-Z]\d").matches(tok).is_some() && tok != tok.to_uppercase() {
                    continue;
                }
                let after3 = crate::pystr::chars_from(&l.raw, m.end, 3);
                let after10 = crate::pystr::chars_from(&l.raw, m.end, 10);
                if re(r#"\s?\(\s?["'A-Za-z]"#).matches(after3).is_some()
                    && re(r"\s?\((?:squash|harness|head)\b").matches(after10).is_none()
                {
                    continue;
                }
                if !refs.iter().any(|(t, _)| t == tok) {
                    refs.push((tok.to_string(), l.n));
                }
            }
        }
    }
    if refs.len() as f64 > t("insider_fail") {
        let n = refs.iter().map(|r| r.1).min().unwrap();
        let names: Vec<&str> = refs.iter().take(6).map(|r| r.0.as_str()).collect();
        hit(&mut hits, n, FAIL, "insider-reference", &names.join(", "));
    } else if refs.len() as f64 > t("insider_warn") {
        let n = refs.iter().map(|r| r.1).min().unwrap();
        let names: Vec<&str> = refs.iter().map(|r| r.0.as_str()).collect();
        hit(&mut hits, n, WARN, "insider-reference", &names.join(", "));
    }

    // emoji-headers
    let emoji = rx(N, "EMOJI");
    for (i, l) in checked.iter().enumerate() {
        if (l.kind == "head" || (kind == "commit" && i == 0)) && emoji.is_match(&l.raw) {
            hit(&mut hits, l.n, FAIL, "emoji-headers", strip(&l.raw));
        }
    }

    // this-pr-boilerplate
    let empty_body = rx(N, "EMPTY_BODY");
    for (i, l) in lines.iter().enumerate() {
        if l.kind != "head" {
            continue;
        }
        let title = strip(&emoji.sub("", &title_of(&l.raw), 0)).to_string();
        if !is_template_head(&title) {
            continue;
        }
        let mut body: Vec<&str> = vec![];
        for l2 in &lines[i + 1..] {
            if l2.kind == "head" {
                break;
            }
            if !strip(&l2.raw).is_empty() {
                body.push(strip(&l2.raw));
            }
        }
        let content = body.iter().any(|b| empty_body.matches(strip(&bullet_rx.sub("", b, 1))).is_none());
        if !content {
            hit(&mut hits, l.n, FAIL, "this-pr-boilerplate", strip(&l.raw));
        }
    }
    for (n, s) in sents.iter().skip(1) {
        if re(r"(?i)this (?:pr|pull request|commit|change|patch)\b").matches(s).is_some() {
            hit(&mut hits, *n, WARN, "this-pr-boilerplate", s);
        }
    }

    // test-plan-theater
    let theater = rx(N, "THEATER");
    let evidence = rx(N, "EVIDENCE");
    for (i, l) in lines.iter().enumerate() {
        if matches!(l.kind, "fence" | "quote" | "bad" | "blank") {
            continue;
        }
        let Some(m) = theater.search(&l.clean) else { continue };
        let next: Vec<&str> = lines[i + 1..(i + 2).min(lines.len())].iter().map(|p| p.raw.as_str()).collect();
        let near = format!("{} {}", &l.clean[m.end..], next.join(" "));
        if !evidence.is_match(&near) && !evidence.is_match(&l.clean[..m.start]) {
            hit(&mut hits, l.n, FAIL, "test-plan-theater", strip(&l.raw));
        }
    }

    // length-mismatch
    if let Some(d) = diff_lines {
        if (words as f64) > t("length_per_line") * d as f64 + t("length_base") {
            hit(&mut hits, 1, WARN, "length-mismatch", &format!("{words} words for {d} changed lines"));
        }
    }

    // commits-not-effects
    if kind == "changelog" || kind == "release" {
        let entries: Vec<String> = bullets.iter().map(|l| bullet_rx.sub("", strip(&l.raw), 1)).collect();
        let ce = rx(N, "COMMIT_ENTRY");
        let commitish = entries
            .iter()
            .filter(|e| ce.matches(&re(r"^`?[0-9a-f]{7,40}`?\s*[-:]?\s*").sub("", e, 1)).is_some() || sha.is_match(e))
            .count();
        if entries.len() as f64 >= t("commits_min") && commitish as f64 > t("commits_share") * entries.len() as f64 {
            hit(
                &mut hits,
                bullets[0].n,
                FAIL,
                "commits-not-effects",
                &format!("{commitish} of {} entries are commits", entries.len()),
            );
        }
    }

    // vague-improvements, inflated-verbs, generated-footer
    let vague = rx(N, "VAGUE");
    let vague_subject = rx(N, "VAGUE_SUBJECT");
    let inflated = rx(N, "INFLATED");
    for (i, l) in checked.iter().enumerate() {
        if let Some(m) = vague.search(&l.clean) {
            hit(&mut hits, l.n, FAIL, "vague-improvements", m.text);
        } else if kind == "commit" && i == 0 && vague_subject.matches(strip(&l.clean)).is_some() {
            hit(&mut hits, l.n, FAIL, "vague-improvements", strip(&l.clean));
        }
        for c in inflated.finditer(&l.clean) {
            hit(&mut hits, l.n, WARN, "inflated-verbs", c.str(0));
        }
    }
    let footer = rx(N, "FOOTER");
    for l in &lines {
        if l.kind != "fence" && footer.is_match(&l.raw) {
            hit(&mut hits, l.n, WARN, "generated-footer", strip(&l.raw));
        }
    }

    // buried-breaking
    let breaking = rx(N, "BREAKING");
    let first_para: Vec<&str> = if sents.is_empty() {
        vec![]
    } else {
        sents.iter().filter(|(n, _)| *n == sents[0].0).map(|(_, s)| s.as_str()).collect()
    };
    let nb = t("breaking_sentences") as usize;
    let mut early = first_para.iter().take(nb).copied().collect::<Vec<_>>().join(" ");
    early.push(' ');
    early.push_str(&checked.iter().take(1).map(|l| l.raw.as_str()).collect::<Vec<_>>().join(" "));
    for l in &checked {
        if breaking.is_match(&l.clean)
            && !breaking.is_match(&early)
            && !re(r"(?i)breaking changes?:?\s*none").is_match(&l.clean)
        {
            if is_template_head(&title_of(&l.raw)) && l.kind == "head" {
                continue;
            }
            hit(&mut hits, l.n, FAIL, "buried-breaking", strip(&l.raw));
            break;
        }
    }

    // changelog-no-version
    if kind == "changelog" {
        let vh = rx(N, "VERSION_HEAD");
        let date = rx(N, "DATE");
        let vheads: Vec<&L> =
            lines.iter().filter(|l| l.kind == "head" && vh.matches(strip(&l.raw)).is_some()).collect();
        if vheads.is_empty() {
            hit(
                &mut hits,
                checked.first().map(|l| l.n).unwrap_or(1),
                WARN,
                "changelog-no-version",
                "no version heading",
            );
        }
        for l in vheads {
            if !date.is_match(&l.raw) && !l.raw.to_lowercase().contains("unreleased") {
                hit(&mut hits, l.n, WARN, "changelog-no-version", strip(&l.raw));
            }
        }
    }

    // status-no-word
    if kind == "status" {
        let joined = checked.iter().map(|l| l.clean.as_str()).collect::<Vec<_>>().join(" ");
        if !rx(N, "STATUS").is_match(&joined) {
            let n = checked.first().map(|l| l.n).unwrap_or(1);
            let m = checked.first().map(|l| strip(&l.raw)).unwrap_or("empty");
            hit(&mut hits, n, WARN, "status-no-word", m);
        }
    }

    hits.sort_by_key(|h| (h.0, h.1 != FAIL));
    (hits, words)
}

pub fn prose_fails(words: &writing::Words, text: &str) -> Vec<Hit> {
    let (hits, _) = writing::check_text(text, false, words);
    hits.into_iter().filter(|h| h.1 == FAIL).map(|(l, s, r, m, h)| (l, s, format!("prose:{r}"), cut(&m), h)).collect()
}

pub fn main(args: &[String], host: &mut dyn Host, out: &mut Out) -> i32 {
    if is_off(host, "") {
        out.line("check-generated: skipped (UNSCHMUCKIFY=off)");
        return 0;
    }
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        out.line(data::doc(N));
        return if args.is_empty() { 2 } else { 0 };
    }
    if args.iter().any(|a| a == "--list") {
        for r in data::rules(N) {
            let f = |k| data::field(r, k);
            out.line(&format!("{}\t{}\t{}\t-> {}", f("id"), f("severity"), f("threshold"), f("hint")));
        }
        return 0;
    }
    let kinds = data::strs(konst(N, "KINDS"));
    let (mut kind, mut diff): (Option<String>, Option<String>) = (None, None);
    let (mut strict, mut show_all, mut prose) = (false, false, true);
    let mut paths: Vec<String> = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--kind" {
            kind = it.next().cloned();
            if !kind.as_deref().is_some_and(|k| kinds.contains(&k)) {
                out.line(&format!("check-generated: --kind must be one of {}", kinds.join(", ")));
                return 2;
            }
        } else if let Some(v) = a.strip_prefix("--kind=") {
            kind = Some(v.to_string());
        } else if a == "--diff-lines" {
            diff = it.next().cloned();
        } else if let Some(v) = a.strip_prefix("--diff-lines=") {
            diff = Some(v.to_string());
        } else if a == "--strict" {
            strict = true;
        } else if a == "--all" {
            show_all = true;
        } else if a == "--no-prose" {
            prose = false;
        } else {
            paths.push(a.clone());
        }
    }
    let diff = diff.or_else(|| host.env("DIFF_LINES").filter(|v| !v.is_empty()));
    let diff: Option<i64> = match diff {
        None => None,
        Some(d) => match parse_int(&d) {
            Some(v) => Some(v),
            None => {
                out.line("check-generated: --diff-lines must be a whole number");
                return 2;
            }
        },
    };
    let max_warn = konst(N, "MAX_WARN").as_u64().unwrap_or(10) as usize;
    let words_list = if prose { Some(writing::load_words()) } else { None };
    let mut ok = true;
    for path in &paths {
        let text = if path == "-" {
            host.stdin()
        } else {
            match host.read(path) {
                Ok(t) => t,
                Err(e) => {
                    out.line(&format!("check-generated: cannot read {path}: {e}"));
                    return 2;
                }
            }
        };
        let k = kind.clone().unwrap_or_else(|| guess_kind(path, &text).to_string());
        let (mut hits, words) = check(&text, &k, diff);
        if let Some(w) = &words_list {
            hits.extend(prose_fails(w, &text));
        }
        hits.sort_by_key(|h| (h.0, h.1 != FAIL));
        let fails: Vec<&Hit> = hits.iter().filter(|h| h.1 == FAIL).collect();
        let warns: Vec<&Hit> = hits.iter().filter(|h| h.1 == WARN).collect();
        let shown_w: Vec<&Hit> = if show_all { warns.clone() } else { warns.iter().take(max_warn).copied().collect() };
        let mut shown: Vec<&Hit> = fails.iter().chain(shown_w.iter()).copied().collect();
        shown.sort_by_key(|h| (h.0, h.1 != FAIL));
        for (line, sev, rid, m, hint) in shown {
            out.line(&format!("{path}:{line}: {sev} {rid} \"{m}\" -> {hint}"));
        }
        if warns.len() > shown_w.len() {
            out.line(&format!("... {} more WARN (--all to show)", warns.len() - shown_w.len()));
        }
        let verdict = if !fails.is_empty() || (strict && !warns.is_empty()) { "FAIL" } else { "PASS" };
        out.line(&format!(
            "check: {verdict} {path} (kind {k}): {} fail, {} warn, {words} words",
            fails.len(),
            warns.len()
        ));
        ok = ok && verdict == "PASS";
    }
    if ok {
        0
    } else {
        1
    }
}

/// Python `int(s)`: surrounding whitespace, a sign, digits and underscores between digits.
fn parse_int(s: &str) -> Option<i64> {
    let t = strip(s);
    let (neg, d) =
        if let Some(r) = t.strip_prefix('-') { (true, r) } else { (false, t.strip_prefix('+').unwrap_or(t)) };
    if d.is_empty() || d.starts_with('_') || d.ends_with('_') || d.contains("__") {
        return None;
    }
    let digits: String = d.chars().filter(|&c| c != '_').collect();
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: i64 = digits.parse().ok()?;
    Some(if neg { -v } else { v })
}
