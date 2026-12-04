//! `check-design`: design-document habits (skills/unschmuckify-systems/scripts/check-design), on check-doc's parser.

use crate::data::{konst, rx, strs};
use crate::doc::{self, heading_text, line_exempt, markers, subtree, Hit, Line, FAIL, WARN};
use crate::host::{is_off, Host, Out};
use crate::pyre::{re, re_i};

const N: &str = "check-design";

fn has_diagram(lines: &[Line]) -> Option<usize> {
    for (i, ln) in lines.iter().enumerate() {
        if ln.kind == "code"
            && (["mermaid", "plantuml", "dot", "graphviz", "d2"].contains(&ln.lang.as_str())
                || re(r"-->|->|→|<-|\+-{2,}").is_match(&ln.text))
        {
            return Some(i);
        }
        if re(r"!\[[^\]]*\]\([^)]+\)|<img|<svg").is_match(&ln.raw) {
            return Some(i);
        }
    }
    None
}

pub fn check_design(lines: &[Line]) -> Vec<Hit> {
    let mut hits: Vec<Hit> = vec![];
    let doc_ok = markers(lines);
    let hint = |rid: &str| crate::data::hint(N, rid).to_string();
    let hit =
        |hits: &mut Vec<Hit>, ln: Option<&Line>, sev: &'static str, rid: &'static str, m: String, per_line: bool| {
            if !per_line && doc_ok.contains(rid) {
                return;
            }
            if per_line {
                if let Some(l) = ln {
                    if line_exempt(l, rid) {
                        return;
                    }
                }
            }
            hits.push((ln.map(|l| l.n).unwrap_or(Some(1)), sev, rid, m, hint(rid)));
        };

    let prose: Vec<&Line> = lines
        .iter()
        .filter(|l| matches!(l.kind, "para" | "bullet" | "table" | "quote" | "heading") && !l.example)
        .collect();
    let full = prose.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n");
    let numbers = rx(N, "UNITS").is_match(&full);
    let options = rx(N, "OPTIONS");
    let decided = rx(N, "DECIDED");
    let opt_head = re_i(r"^option\s");

    // options-without-recommendation
    let mut i = 0;
    while i < lines.len() {
        let ln = &lines[i];
        if ln.kind == "heading" && options.matches(&heading_text(ln)).is_some() {
            let title = heading_text(ln);
            let (bs, end) = if opt_head.matches(&title).is_some() {
                let mut j = i + 1;
                while j < lines.len() && !(lines[j].kind == "heading" && lines[j].level < ln.level) {
                    if lines[j].kind == "heading"
                        && lines[j].level == ln.level
                        && opt_head.matches(&heading_text(&lines[j])).is_none()
                    {
                        break;
                    }
                    j += 1;
                }
                (i + 1, j)
            } else {
                subtree(lines, i)
            };
            let after: &[Line] = if end < lines.len() { &lines[end..(end + 2).min(lines.len())] } else { &[] };
            let mut window: Vec<&Line> = vec![ln];
            window.extend(lines[bs..end].iter());
            window.extend(after.iter().filter(|x| x.kind != "code"));
            let text = window.iter().filter(|x| !x.example).map(|x| x.text.as_str()).collect::<Vec<_>>().join("\n");
            if !decided.is_match(&text) {
                hit(&mut hits, Some(ln), FAIL, "options-without-recommendation", title, true);
            }
            i = end;
            continue;
        }
        i += 1;
    }

    // options as bold labels or plain lines
    let opt_lines: Vec<&Line> = lines
        .iter()
        .filter(|l| {
            (l.kind == "para" || l.kind == "bullet")
                && re_i(r"^(?:\*\*)?option\s+(?:[a-z0-9])\b").matches(&l.text).is_some()
        })
        .collect();
    if opt_lines.len() >= 2 && !hits.iter().any(|h| h.2 == "options-without-recommendation") && !decided.is_match(&full)
    {
        hit(
            &mut hits,
            Some(opt_lines[0]),
            FAIL,
            "options-without-recommendation",
            format!("{} options, none chosen", opt_lines.len()),
            true,
        );
    }

    // decision-surfacing
    let openq = rx(N, "OPENQ");
    for (k, ln) in lines.iter().enumerate() {
        if ln.kind == "heading" && openq.is_match(&heading_text(ln)) {
            let (bs, be) = subtree(lines, k);
            let items: Vec<&Line> = lines[bs..be].iter().filter(|x| x.kind == "bullet" && x.level == 1).collect();
            if items.len() > 5 {
                hit(&mut hits, Some(ln), WARN, "decision-surfacing", format!("{} open questions", items.len()), true);
            }
            let ans = re_i(r"\b(?:recommend\w*|resolved|answer:)");
            if let Some(a) = items.iter().find(|x| ans.is_match(&x.text)) {
                hit(
                    &mut hits,
                    Some(a),
                    WARN,
                    "decision-surfacing",
                    "an open question that carries its answer".into(),
                    true,
                );
            }
        }
    }

    // buzzword-architecture
    let buzz_rx = rx(N, "BUZZ");
    let mut buzz: Vec<(&Line, String)> = vec![];
    for ln in &prose {
        for c in buzz_rx.finditer(&ln.text) {
            buzz.push((ln, c.str(1).to_string()));
        }
    }
    if buzz.len() > 3 && !numbers {
        let mut names: Vec<String> = buzz.iter().map(|(_, b)| b.to_lowercase()).collect();
        names.sort();
        names.dedup();
        hit(
            &mut hits,
            Some(buzz[0].0),
            FAIL,
            "buzzword-architecture",
            format!("{} mentions: {}", buzz.len(), names.join(", ")),
            false,
        );
    }

    // future-proof-goal
    let goals = rx(N, "GOALS");
    let nongoal = rx(N, "NONGOAL");
    let flex = rx(N, "FLEX");
    let flex_goal = rx(N, "FLEX_GOAL");
    let mut in_goals = false;
    for ln in lines {
        if ln.kind == "heading" {
            let t = heading_text(ln);
            in_goals = goals.is_match(&t) && !nongoal.is_match(&t);
            continue;
        }
        if ln.example || !matches!(ln.kind, "para" | "bullet" | "table") {
            continue;
        }
        let m = (if in_goals { flex.search(&ln.text) } else { None }).or_else(|| flex_goal.search(&ln.text));
        if let Some(m) = m {
            hit(&mut hits, Some(ln), WARN, "future-proof-goal", m.text.to_string(), true);
        }
    }

    // microservice-per-noun and missing-diagram
    let service = rx(N, "SERVICE");
    let not_names = strs(konst(N, "NOT_NAMES"));
    let mut services: std::collections::HashSet<String> = Default::default();
    let mut first_svc: Option<&Line> = None;
    for ln in &prose {
        for c in service.finditer(&ln.text) {
            let name = c.get(1).or_else(|| c.get(2)).map(|m| m.text.to_lowercase()).unwrap_or_default();
            if not_names.contains(&name.as_str()) {
                continue;
            }
            services.insert(name);
            first_svc = first_svc.or(Some(ln));
        }
    }
    let sent = rx("check-doc", "SENT");
    let mut reqs = 0usize;
    let mut in_req = false;
    for ln in lines {
        if ln.kind == "heading" {
            let t = heading_text(ln);
            in_req = goals.is_match(&t) && !nongoal.is_match(&t);
        } else if in_req && (ln.kind == "bullet" || ln.kind == "table") {
            reqs += 1;
        } else if in_req && ln.kind == "para" {
            let c = sent.count(&ln.text);
            reqs += if c == 0 { 1 } else { c };
        }
    }
    if services.len() >= 3 && services.len() > reqs {
        hit(
            &mut hits,
            first_svc,
            WARN,
            "microservice-per-noun",
            format!("{} services, {reqs} stated requirements", services.len()),
            false,
        );
    }
    let diagram = has_diagram(lines);
    if services.len() > 3 && diagram.is_none() {
        hit(&mut hits, first_svc, WARN, "missing-diagram", format!("{} services, no diagram", services.len()), false);
    }
    if let Some(d) = diagram {
        let d = &lines[d];
        if d.kind == "code" && d.lang == "mermaid" && !re(r"--|->|==>|-\.-").is_match(&d.text) {
            hit(&mut hits, Some(d), WARN, "missing-diagram", "diagram has boxes and no arrows".into(), true);
        }
    }

    // requirements-without-numbers
    if !numbers && !prose.is_empty() {
        hit(
            &mut hits,
            Some(prose[0]),
            WARN,
            "requirements-without-numbers",
            "no number with a unit in the document".into(),
            false,
        );
    }

    // no-failure-modes
    let heads: Vec<&Line> = lines.iter().filter(|l| l.kind == "heading" && l.level >= 2).collect();
    let textlines = prose.iter().filter(|l| l.kind != "heading").count();
    let failure_head = rx(N, "FAILURE_HEAD");
    if (heads.len() >= 3 || textlines >= 25)
        && !heads.iter().any(|h| failure_head.is_match(&heading_text(h)))
        && !prose
            .iter()
            .any(|l| re_i(r"^(?:\*\*)?(?:failure modes?|risks?|rollback|what breaks)\b").matches(&l.text).is_some())
    {
        let first = lines.iter().find(|l| l.kind == "heading").or_else(|| prose.first().copied());
        if first.is_some() {
            hit(
                &mut hits,
                first,
                FAIL,
                "no-failure-modes",
                format!("{} sections, none on failure, risk or rollback", heads.len()),
                false,
            );
        }
    }

    // config-sprawl
    let config_head = rx(N, "CONFIG_HEAD");
    let knob = rx(N, "KNOB");
    let default_why = rx(N, "DEFAULT_WHY");
    for (k, ln) in lines.iter().enumerate() {
        if ln.kind == "heading"
            && config_head.is_match(&heading_text(ln))
            && options.matches(&heading_text(ln)).is_none()
        {
            let (bs, be) = subtree(lines, k);
            let body = &lines[bs..be];
            let knobs = body
                .iter()
                .filter(|x| {
                    (x.kind == "bullet" || x.kind == "table")
                        && knob
                            .matches(crate::pystr::strip(&re(r"^\s*(?:[-*+]|\d+\.)\s+").sub("", &x.raw, 1)))
                            .is_some()
                })
                .count();
            let text = body.iter().map(|x| x.text.as_str()).collect::<Vec<_>>().join("\n");
            if knobs > 8 && !default_why.is_match(&text) {
                hit(
                    &mut hits,
                    Some(ln),
                    WARN,
                    "config-sprawl",
                    format!("{knobs} settings, no reason for any default"),
                    true,
                );
            }
        }
    }

    // retry-without-budget
    let retry = rx(N, "RETRY");
    let retry_bound = rx(N, "RETRY_BOUND");
    for ln in &prose {
        for sent in re(r"(?<=[.!?])\s+").split(&ln.text) {
            if retry.is_match(sent) && !retry_bound.is_match(sent) && !crate::pystr::rstrip(sent).ends_with('?') {
                hit(
                    &mut hits,
                    Some(ln),
                    WARN,
                    "retry-without-budget",
                    crate::pystr::head(crate::pystr::strip(sent), 60).to_string(),
                    true,
                );
                break;
            }
        }
    }

    // check-theater
    let theater: Vec<(&'static crate::pyre::Rx, &'static crate::pyre::Rx)> = crate::data::checker(N)["theater"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    let f = |k| crate::data::field(p, k);
                    (crate::pyre::re_f(f("claim"), f("claim_flags")), crate::pyre::re_f(f("real"), f("real_flags")))
                })
                .collect()
        })
        .unwrap_or_default();
    for ln in &prose {
        let src = ln.raw.replace('`', "");
        for (claim, real) in &theater {
            if let Some(m) = claim.search(&src) {
                if !real.is_match(&src) {
                    hit(&mut hits, Some(ln), WARN, "check-theater", m.text.to_string(), true);
                    break;
                }
            }
        }
    }

    // big-bang-rewrite
    let rewrite = rx(N, "REWRITE");
    for ln in &prose {
        if let Some(m) = rewrite.search(&ln.text) {
            hit(&mut hits, Some(ln), WARN, "big-bang-rewrite", m.text.to_string(), true);
        }
    }
    hits
}

pub fn main(args: &[String], host: &mut dyn Host, out: &mut Out) -> i32 {
    if is_off(host, "") {
        out.line(&format!("{N}: skipped (UNSCHMUCKIFY=off)"));
        return 0;
    }
    doc::run(args, N, host, out, check_design)
}
