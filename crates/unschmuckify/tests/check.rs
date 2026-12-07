//! Port of skills/unschmuckify-writing/scripts/tests/test_check.py.
mod common;
use common::*;
use unschmuckify::writing::{check_text, load_words, rule_ids, FAIL};

fn fails_of(text: &str) -> (Vec<String>, Vec<unschmuckify::writing::Hit>) {
    let (hits, _) = check_text(text, false, &load_words());
    (hits.iter().filter(|h| h.1 == FAIL).map(|h| h.2.clone()).collect(), hits)
}

#[test]
fn corpus_samples_are_flagged_or_clean() {
    let corpus = read(&skill("unschmuckify-writing/scripts/tests/corpus.tsv"));
    let mut n = 0;
    for line in corpus.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.splitn(3, '\t').collect();
        let (rule, text) = (parts[0], parts[2]);
        n += 1;
        let (fails, hits) = fails_of(text);
        if rule == "-" {
            assert!(fails.is_empty(), "good sample FAILED {fails:?}: {text}");
        } else {
            assert!(hits.iter().any(|h| h.2 == rule), "bad sample missed {rule}: {text}");
        }
    }
    assert!(n >= 60, "corpus has only {n} samples");
}

#[test]
fn every_rule_has_a_catalog_entry() {
    let catalog = read(&skill("unschmuckify-writing/references/catalog.md"));
    let e = entries(&catalog, r"^### ([a-z-]+):?[^\n]*?\*\(([^)]*)\)\*");
    let ids = rule_ids();
    for rid in &ids {
        assert!(e.contains_key(rid), "rule {rid} has no catalog entry");
    }
    for (rid, sev) in &e {
        assert!(ids.contains(rid) || sev == "manual", "catalog entry {rid} is neither a rule nor manual");
    }
}

#[test]
fn exemptions() {
    assert!(fails_of("- Bad: \"Great question!\"\n").0.is_empty());
    assert!(fails_of("> You're absolutely right.\n").0.is_empty());
    assert!(fails_of("```\nhope this helps\n```\n").0.is_empty());
    assert!(fails_of("Great question! <!-- unschmuck-ok: sycophancy -->\n").0.is_empty());
    assert!(fails_of("Great question, hope this helps <!-- unschmuck-ok: sycophancy -->\n")
        .0
        .contains(&"closing-offer".to_string()));
    let html = "<p>The limit is 100.</p><p class=\"bad\">Great question!</p><blockquote>Honestly, wow.</blockquote><code>let me know if you</code><p>Hope this helps!</p>";
    let (hits, _) = check_text(html, true, &load_words());
    let f: Vec<&str> = hits.iter().filter(|h| h.1 == FAIL).map(|h| h.2.as_str()).collect();
    assert_eq!(f, vec!["closing-offer"]);
}

#[test]
fn exit_status_strict_off_and_cap() {
    assert_eq!(run("check", &["-"], Some("Great question!\n"), &[]).1, 1);
    assert_eq!(run("check", &["-"], Some("The limit is 100.\n"), &[]).1, 0);
    assert_eq!(run("check", &["--strict", "-"], Some("There are three tests.\n"), &[]).1, 1);
    let (out, code) = run("check", &["-"], Some("Great question!\n"), &[("UNSCHMUCKIFY", "off")]);
    assert_eq!((out.trim(), code), ("check: skipped (UNSCHMUCKIFY=off)", 0));
    let many: String = (0..15).map(|i| format!("There are {i} tests.")).collect::<Vec<_>>().join("\n\n") + "\n";
    let out = run("check", &["-"], Some(&many), &[]).0;
    assert_eq!(out.matches(": WARN ").count(), 10);
    assert!(out.contains("5 more WARN"));
    assert_eq!(run("check", &["--all", "-"], Some(&many), &[]).0.matches(": WARN ").count(), 15);
}

#[test]
fn the_skill_files_pass() {
    for p in md_files(&skill("unschmuckify-writing")) {
        let (fails, hits) = fails_of(&read(&p));
        assert!(
            fails.is_empty(),
            "{p} fails its own checker: {:?}",
            hits.iter().filter(|h| h.1 == FAIL).collect::<Vec<_>>()
        );
    }
}

#[test]
fn brief_echo_on_headings_and_copied_brief() {
    let d = skill("unschmuckify-writing/scripts/tests/brief-fixtures");
    let (brief, bad, good) =
        (format!("{d}/brief.txt"), format!("{d}/bad_brief-echo.txt"), format!("{d}/good_brief-echo.txt"));
    // without --brief: the labels alone FAIL on headings and WARN in body text
    let (out, code) = run("check", &[&bad], None, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains(":5: FAIL brief-echo \"For the enthusiast\""), "{out}");
    assert!(out.contains(":7: FAIL brief-echo \"The long version\""), "{out}");
    assert!(out.contains(":9: WARN brief-echo \"for readers who\""), "{out}");
    // with --brief: runs of six or more words copied from the brief FAIL too
    let (out, _) = run("check", &["--brief", &brief, &bad], None, &[]);
    assert!(out.contains("7 words copied from the brief"), "{out}");
    assert!(out.contains(":9: FAIL brief-echo \"walks through Shor's algorithm and error correction\""), "{out}");
    let (out, code) = run("check", &[&format!("--brief={brief}"), &good], None, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains(" brief-echo "), "{out}");
    assert_eq!(run("check", &[&good, "--brief"], None, &[]).1, 2);
    assert_eq!(run("check", &["--brief", "/nonexistent/brief.txt", &good], None, &[]).1, 2);
}
