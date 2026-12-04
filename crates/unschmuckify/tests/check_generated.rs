//! Port of skills/unschmuckify-generated/scripts/tests/test_check_generated.py.
mod common;
use common::*;
use unschmuckify::generated::{check, prose_fails};

#[test]
fn fixtures() {
    let dir = skill("unschmuckify-generated/scripts/tests/fixtures");
    let words = unschmuckify::writing::load_words();
    let (mut files, mut real) = (std::collections::HashSet::new(), 0);
    for line in read(&format!("{dir}/index.tsv")).lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let (name, kind, diff, rule, origin) = (f[0], f[1], f[2], f[3], f[4]);
        let text = read(&format!("{dir}/{name}"));
        let (mut hits, _) = check(&text, kind, if diff == "-" { None } else { diff.parse().ok() });
        hits.extend(prose_fails(&words, &text));
        if files.insert(name.to_string()) && origin.starts_with("from ") {
            real += 1;
        }
        if rule == "-" {
            assert!(!hits.iter().any(|h| h.1 == "FAIL"), "good fixture {name} FAILED {hits:?}");
        } else {
            assert!(hits.iter().any(|h| h.2 == rule), "bad fixture {name} missed {rule}");
        }
    }
    assert!(files.len() >= 20);
    assert!(real * 2 > files.len());
}

#[test]
fn catalog() {
    let catalog = read(&skill("unschmuckify-generated/references/catalog.md"));
    let e = entries(&catalog, r"^### ([a-z-]+):[^\n]*?\*\(([^)]*)\)\*");
    let ids = unschmuckify::data::rules("check-generated")
        .iter()
        .map(|r| unschmuckify::data::field(r, "id"))
        .collect::<Vec<_>>();
    for rid in &ids {
        assert!(e.contains_key(*rid), "rule {rid} has no entry");
    }
    for (rid, sev) in &e {
        assert!(ids.contains(&rid.as_str()) || sev == "manual");
    }
    for u in ["keepachangelog.com", "conventionalcommits.org", "eng-practices", "submitting-patches", "docs.github.com"]
    {
        assert!(catalog.contains(u));
    }
}

#[test]
fn command_line() {
    let (out, code) = run("check-generated", &["/nonexistent/file.md"], None, &[("UNSCHMUCKIFY", "off")]);
    assert_eq!((out.trim(), code), ("check-generated: skipped (UNSCHMUCKIFY=off)", 0));
    for mode in ["on", "final-only"] {
        assert_eq!(run("check-generated", &["--kind", "commit", "-"], Some("again\n"), &[("UNSCHMUCKIFY", mode)]).1, 1);
    }
    let body = "Retries uploads on HTTP 503, so a brief server error no longer loses a file.\n\n".to_string()
        + &(0..8).map(|i| format!("- step {i} enhances the robust and seamless flow\n")).collect::<String>()
        + "- [x] All tests pass\n- [x] Tested locally\n";
    let out = run("check-generated", &["--kind", "pr", "--no-prose", "-"], Some(&body), &[]).0;
    let lines: Vec<&str> = out.trim().lines().collect();
    assert_eq!(lines.iter().filter(|l| l.contains(": WARN ")).count(), 10);
    assert!(lines
        .iter()
        .any(|l| unschmuckify::pyre::re(r"\.\.\. \d+ more WARN \(--all to show\)$").matches(l).is_some()));
    assert_eq!(lines.iter().filter(|l| unschmuckify::pyre::re(r":\d+: FAIL ").is_match(l)).count(), 2);
    assert!(lines.last().unwrap().starts_with("check: FAIL"));
    let all = run("check-generated", &["--kind", "pr", "--no-prose", "--all", "-"], Some(&body), &[]).0;
    assert!(all.lines().filter(|l| l.contains(": WARN ")).count() > 10);
    let long = format!("Fixes {}. Various fixes and improvements {}\n", "x".repeat(200), "y".repeat(200));
    let out = run("check-generated", &["--kind", "pr", "--no-prose", "-"], Some(&long), &[]).0;
    for c in unschmuckify::pyre::re(r#""(.*)" ->"#).finditer(&out) {
        assert!(c.str(1).chars().count() <= 60);
    }
    assert!(!out.contains(&"x".repeat(61)) && !out.contains(&"y".repeat(61)));
    assert_eq!(run("check-generated", &["--kind", "commit", "-"], Some("again\n"), &[]).1, 1);
    let good = read(&skill("unschmuckify-generated/scripts/tests/fixtures/demo_after_pr.md"));
    assert_eq!(run("check-generated", &["--kind", "pr", "-"], Some(&good), &[]).1, 0);
    assert_eq!(run("check-generated", &["--kind", "status", "--strict", "-"], Some("Started the build.\n"), &[]).1, 1);
    let lst = run("check-generated", &["--list"], None, &[]).0;
    for rid in unschmuckify::data::rules("check-generated")
        .iter()
        .map(|r| unschmuckify::data::field(r, "id"))
        .collect::<Vec<_>>()
    {
        assert!(lst.contains(rid));
    }
    assert!(lst.contains("40%"));
    assert!(run("check-generated", &["--kind", "pr", "-"], Some(&good), &[("DIFF_LINES", "0")])
        .0
        .contains("length-mismatch"));
    assert_eq!(
        run(
            "check-generated",
            &["--kind", "commit", "-"],
            Some("again <!-- unschmuck-ok: vague-improvements -->\n"),
            &[]
        )
        .1,
        0
    );
    let t = std::time::Instant::now();
    run(
        "check-generated",
        &[&skill("unschmuckify-generated/scripts/tests/fixtures/demo_before_pr.md"), "--diff-lines", "3"],
        None,
        &[],
    );
    assert!(t.elapsed().as_secs_f64() < 1.0);
}

#[test]
fn skill_files_pass_the_prose_checker() {
    let words = unschmuckify::writing::load_words();
    for p in md_files(&skill("unschmuckify-generated")) {
        if p.contains("/fixtures") {
            continue;
        }
        let (hits, _) = unschmuckify::writing::check_text(&read(&p), false, &words);
        assert!(!hits.iter().any(|h| h.1 == "FAIL"), "{p} fails the prose checker");
    }
}
