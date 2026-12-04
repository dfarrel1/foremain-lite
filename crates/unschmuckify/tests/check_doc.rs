//! Port of skills/unschmuckify-documents/scripts/tests/test_check_doc.py.
mod common;
use common::*;
use unschmuckify::doc::{check_lines, load_text, Hit, FAIL};

fn hits_of(path: Option<&str>, text: Option<&str>, name: &str) -> Vec<Hit> {
    let p = path.unwrap_or(name);
    let t = match text {
        Some(t) => t.to_string(),
        None => read(p),
    };
    check_lines(&load_text(p, &t))
}

fn rules() -> Vec<String> {
    unschmuckify::data::rules("check-doc").iter().map(|r| unschmuckify::data::field(r, "id").to_string()).collect()
}

#[test]
fn fixtures() {
    let dir = skill("unschmuckify-documents/scripts/tests/doc-fixtures");
    let names = list(&dir);
    assert!(names.len() >= 15);
    for name in &names {
        let path = format!("{dir}/{name}");
        let hits = hits_of(Some(&path), None, "");
        let rules_hit: Vec<&str> = hits.iter().map(|h| h.2).collect();
        if let Some(rest) = name.strip_prefix("bad_") {
            let rid: String = rest.chars().take_while(|c| c.is_ascii_lowercase() || *c == '-').collect();
            assert!(rules().contains(&rid), "{name}: {rid} is not a check-doc rule");
            assert!(rules_hit.contains(&rid.as_str()), "{name}: missed {rid} (got {rules_hit:?})");
        } else if name.starts_with("good_") {
            assert!(!hits.iter().any(|h| h.1 == FAIL), "{name}: good fixture FAILED");
        } else if name == "demo_before.md" {
            let mut u = rules_hit.clone();
            u.sort();
            u.dedup();
            assert!(u.len() >= 6);
        } else if name == "demo_after.md" {
            assert!(hits.is_empty(), "demo_after has hits: {hits:?}");
        }
    }
}

#[test]
fn catalog_entries_and_reference_passes() {
    let refp = skill("unschmuckify-documents/references/documents.md");
    let text = read(&refp);
    let e = entries(&text, r"^### ([a-z-]+): [^\n]*\*\(([^)]*)\)\*\s*$");
    for rid in rules() {
        assert!(e.contains_key(&rid), "rule {rid} has no entry");
    }
    for (rid, sev) in &e {
        assert!(rules().contains(rid) || sev == "manual");
    }
    assert!(e.len() >= 10);
    assert!(!hits_of(Some(&refp), None, "").iter().any(|h| h.1 == FAIL));
    assert!(run("check", &[&refp], None, &[]).0.contains("check: PASS"));
    let dir = skill("unschmuckify-documents/scripts/tests/doc-fixtures");
    for name in list(&dir) {
        let out = run("check", &[&format!("{dir}/{name}")], None, &[]).0;
        assert!(out.contains("check: PASS"), "{name} fails the prose checker:\n{out}");
    }
}

#[test]
fn exemptions() {
    let h = |t: &str| hits_of(None, Some(t), "x.md");
    assert!(h("# T\n\n- Bad: \"## 🚀 Overview **a** **b** **c** **d**\"\n").is_empty());
    assert!(h("# T\n\n## Risks `🚀`\n\nText here.\n").is_empty());
    assert!(h("# T\n\n## 🚀 Risks <!-- unschmuck-ok: emoji-headings -->\n\nText here.\n").is_empty());
    let got: Vec<&str> =
        h("# T\n\n# 🚀 Two <!-- unschmuck-ok: header-soup -->\n\nText.\n").iter().map(|x| x.2).collect();
    assert_eq!(got, vec!["emoji-headings"]);
    let frag = format!("# T\n\n{}", (0..10).map(|i| format!("- item {i}\n")).collect::<String>());
    assert!(h(&frag).iter().any(|x| x.2 == "bullet-fragmentation"));
    assert!(h(&format!("{frag}\n<!-- unschmuck-ok: bullet-fragmentation -->\n")).is_empty());
}

#[test]
fn exit_status_list_and_off() {
    assert_eq!(run("check-doc", &["-"], Some("# T\n\n## 🚀 Risks\n\nText.\n"), &[]).1, 1);
    assert_eq!(run("check-doc", &["-"], Some("# T\n\nPlain text.\n"), &[]).1, 0);
    assert_eq!(run("check-doc", &["--strict", "-"], Some("# T\n\n## Overview\n\nText.\n"), &[]).1, 1);
    assert_eq!(run("check-doc", &["--list"], None, &[]).0.matches('\n').count(), rules().len());
    let (out, code) = run("check-doc", &["/nonexistent/file.md"], None, &[("UNSCHMUCKIFY", "off")]);
    assert_eq!((out.as_str(), code), ("check-doc: skipped (UNSCHMUCKIFY=off)\n", 0));
    for mode in ["on", "final-only"] {
        assert_eq!(run("check-doc", &["-"], Some("# T\n\n## 🚀 Risks\n\nText.\n"), &[("UNSCHMUCKIFY", mode)]).1, 1);
    }
}

#[test]
fn output_is_hits_only() {
    let tail = "zebra-tail-text-that-must-not-appear";
    let mut doc = "# T\n\n".to_string() + &(0..15).map(|i| format!("## Overview {i}\n\nText.\n\n")).collect::<String>();
    doc += &format!("## 🚀 {} {tail}\n\nText.\n", "a".repeat(70));
    let out = run("check-doc", &["-"], Some(&doc), &[]).0;
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.iter().filter(|x| x.contains(": WARN ")).count(), 10);
    assert!(lines.iter().any(|x| x.starts_with("... ") && x.ends_with(" more WARN (--all to show)")));
    assert!(
        lines.iter().any(|x| x.contains(": FAIL emoji-headings"))
            && lines.iter().any(|x| x.contains(": FAIL summary-sandwich"))
    );
    assert!(!out.contains(tail));
    for c in unschmuckify::pyre::re(r#""([^"]*)" ->"#).finditer(&out) {
        assert!(c.str(1).chars().count() <= 60);
    }
    let all = run("check-doc", &["--all", "-"], Some(&doc), &[]).0;
    assert!(all.matches(": WARN ").count() == 15 && !all.contains("more WARN"));
    let shape = unschmuckify::pyre::re(r"^(?:-:\d+: (?:FAIL|WARN) |\.\.\. |check-doc: )");
    assert!(lines.iter().all(|x| shape.matches(x).is_some()));
}

#[test]
fn fast_and_html() {
    let big = "# T\n\n".to_string()
        + &(0..500)
            .map(|i| {
                format!("## Section {i}\n\nThe **job** runs every {i} minutes and writes one row.\n\n- step {i}\n")
            })
            .collect::<String>();
    let t = std::time::Instant::now();
    run("check-doc", &["-"], Some(&big), &[]);
    assert!(t.elapsed().as_secs_f64() < 1.0);
    let html =
        "<html><body><h1>T</h1><h2>\u{1F680} Risks</h2><p>Text.</p><p class='bad'><b>a</b><b>b</b></p></body></html>";
    let got: Vec<&str> = hits_of(None, Some(html), "x.html").iter().map(|x| x.2).collect();
    assert_eq!(got, vec!["emoji-headings"]);
}
