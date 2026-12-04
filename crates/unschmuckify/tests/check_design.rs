//! Port of skills/unschmuckify-systems/scripts/tests/test_check_design.py.
mod common;
use common::*;
use unschmuckify::doc::{load_text, Hit, FAIL};

fn hits_of(path: Option<&str>, text: Option<&str>) -> Vec<Hit> {
    let p = path.unwrap_or("x.md");
    let t = text.map(String::from).unwrap_or_else(|| read(p));
    unschmuckify::design::check_design(&load_text(p, &t))
}
fn ids(t: &str) -> Vec<&'static str> {
    hits_of(None, Some(t)).iter().map(|h| h.2).collect()
}
fn rules() -> std::collections::BTreeMap<String, String> {
    unschmuckify::data::rules("check-design")
        .iter()
        .map(|r| (unschmuckify::data::field(r, "id").to_string(), unschmuckify::data::field(r, "severity").to_string()))
        .collect()
}

#[test]
fn fixtures() {
    let dir = skill("unschmuckify-systems/scripts/tests/design-fixtures");
    let names = list(&dir);
    assert!(names.len() >= 10);
    let extra = ["buzzword-architecture", "microservice-per-noun", "future-proof-goal", "decision-surfacing"];
    for name in &names {
        let hits = hits_of(Some(&format!("{dir}/{name}")), None);
        let got: Vec<&str> = hits.iter().map(|h| h.2).collect();
        if let Some(rest) = name.strip_prefix("bad_") {
            let rid: String = rest.chars().take_while(|c| c.is_ascii_lowercase() || *c == '-').collect();
            assert!(rules().contains_key(&rid), "{name}: {rid} is not a rule");
            assert!(got.contains(&rid.as_str()), "{name}: missed {rid} (got {got:?})");
            if name == "bad_options-without-recommendation__llm.md" {
                for x in extra {
                    assert!(got.contains(&x), "{name}: missed {x}");
                }
            }
        } else if name.starts_with("good_") {
            assert!(!hits.iter().any(|h| h.1 == FAIL), "{name}: good fixture FAILED {hits:?}");
        } else if name == "demo_before.md" {
            let mut u = got.clone();
            u.sort();
            u.dedup();
            assert!(u.len() >= 6);
        } else if name == "demo_after.md" {
            assert!(hits.is_empty(), "{hits:?}");
        }
    }
}

#[test]
fn catalog_and_reference() {
    let refp = skill("unschmuckify-systems/references/design.md");
    let e = entries(&read(&refp), r"^### ([a-z-]+): [^\n]*\*\(([^)]*)\)\*\s*$");
    for rid in rules().keys() {
        assert!(e.contains_key(rid), "rule {rid} has no entry");
    }
    for (rid, sev) in &e {
        assert!(rules().contains_key(rid) || sev == "manual");
    }
    assert!((10..=20).contains(&e.len()));
    assert!(!hits_of(Some(&refp), None).iter().any(|h| h.1 == FAIL));
    assert!(run("check-doc", &[&refp], None, &[]).0.contains("check-doc: PASS"));
    assert!(run("check", &[&refp], None, &[]).0.contains("check: PASS"));
    let dir = skill("unschmuckify-systems/scripts/tests/design-fixtures");
    for name in list(&dir) {
        assert!(run("check", &[&format!("{dir}/{name}")], None, &[]).0.contains("check: PASS"), "{name}");
    }
}

#[test]
fn exemptions() {
    let opts = "# T\n\nLoad is 5 req/s.\n\n## Options\n\nA or B.\n";
    assert!(ids(opts).contains(&"options-without-recommendation"));
    assert!(hits_of(
        None,
        Some(&opts.replace("## Options", "## Options <!-- unschmuck-ok: options-without-recommendation -->"))
    )
    .is_empty());
    assert!(hits_of(None, Some(&format!("{opts}\n## Decision\n\nWe will use A because it is cheaper.\n"))).is_empty());
    let buzz = "# T\n\nKafka, Kubernetes, CQRS and a service mesh.\n";
    assert!(ids(buzz).contains(&"buzzword-architecture"));
    assert!(!ids(&format!("{buzz}\nPeak load is 40,000 req/s.\n")).contains(&"buzzword-architecture"));
    assert!(!ids(&format!("{buzz}\n<!-- unschmuck-ok: buzzword-architecture -->\n")).contains(&"buzzword-architecture"));
}

#[test]
fn command_line() {
    let opts = "# T\n\nLoad is 5 req/s.\n\n## Options\n\nA or B.\n";
    assert_eq!(run("check-design", &["-"], Some(opts), &[]).1, 1);
    assert_eq!(run("check-design", &["-"], Some("# T\n\nLoad is 5 req/s.\n"), &[]).1, 0);
    assert_eq!(run("check-design", &["--strict", "-"], Some("# T\n\nNo numbers here.\n"), &[]).1, 1);
    assert_eq!(run("check-design", &["--list"], None, &[]).0.matches('\n').count(), rules().len());
    let (out, code) = run("check-design", &["/nonexistent/file.md"], None, &[("UNSCHMUCKIFY", "off")]);
    assert_eq!((out.as_str(), code), ("check-design: skipped (UNSCHMUCKIFY=off)\n", 0));
    assert_eq!(run("check-design", &["-"], Some(opts), &[("UNSCHMUCKIFY", "final-only")]).1, 1);
    let tail = "zebra-tail-text-that-must-not-appear";
    let doc = "# T\n\n## Goals\n\n".to_string()
        + &(0..14).map(|i| format!("- The system must be flexible, case {i}.\n")).collect::<String>()
        + &format!(
            "\n## Options\n\nA or B.\n\n## Plan\n\nWe rewrite the {} platform from scratch {tail}\n",
            "x".repeat(60)
        );
    let out = run("check-design", &["-"], Some(&doc), &[]).0;
    assert_eq!(out.lines().filter(|x| x.contains(": WARN ")).count(), 10);
    assert!(out.lines().any(|x| x.ends_with(" more WARN (--all to show)")));
    assert!(out.contains(": FAIL options-without-recommendation"));
    assert!(!out.contains(tail));
    let all = run("check-design", &["--all", "-"], Some(&doc), &[]).0;
    assert!(!all.contains("more WARN") && all.matches(": WARN ").count() > 10);
    let big = "# T\n\n".to_string()
        + &(0..500)
            .map(|i| format!("## Part {i}\n\nThe OrderService handles {i} req/s with Kafka.\n\n- step {i}\n"))
            .collect::<String>();
    let t = std::time::Instant::now();
    run("check-design", &["-"], Some(&big), &[]);
    assert!(t.elapsed().as_secs_f64() < 1.0);
}

#[test]
fn engineering_rules() {
    for (rid, sev) in [
        ("no-failure-modes", "FAIL"),
        ("config-sprawl", "WARN"),
        ("retry-without-budget", "WARN"),
        ("check-theater", "WARN"),
    ] {
        assert_eq!(rules()[rid], sev);
    }
    let three = "# T\n\nLoad is 5 req/s.\n\n## A\n\nOne.\n\n## B\n\nWe will use B.\n\n## C\n\nThree.\n";
    assert!(ids(three).contains(&"no-failure-modes"));
    assert!(!ids(&format!("{three}\n## Risks and rollback\n\nRedeploy the old image.\n")).contains(&"no-failure-modes"));
    assert!(!ids("# T\n\nLoad is 5 req/s.\n").contains(&"no-failure-modes"));
    let r1 = "# T\n\nLoad is 5 req/s.\n\nThe client retries on error.\n";
    assert!(ids(r1).contains(&"retry-without-budget"));
    assert!(!ids(&r1.replace("on error", "up to 3 times with backoff")).contains(&"retry-without-budget"));
    let h1 = "# T\n\nLoad is 5 req/s.\n\nThe `/health` endpoint returns 200.\n";
    assert!(ids(h1).contains(&"check-theater"));
    assert!(!ids(&h1.replace("returns 200", "runs SELECT 1 and returns 200")).contains(&"check-theater"));
}
