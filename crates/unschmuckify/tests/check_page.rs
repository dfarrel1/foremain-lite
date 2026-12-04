//! Port of skills/unschmuckify-ui/scripts/tests/test_check_page.py.
mod common;
use common::*;
use unschmuckify::page::{check, PHit};

fn fix(name: &str) -> String {
    skill(&format!("unschmuckify-ui/scripts/tests/page-fixtures/{name}"))
}
fn hits_of(name: &str) -> Vec<PHit> {
    check(&read(&fix(name)), name.ends_with(".svg"))
}

#[test]
fn fixtures() {
    let bad = [
        ("bad_gradient_soup.html", "gradient-soup", "WARN"),
        ("bad_gradient_text.html", "gradient-soup", "FAIL"),
        ("bad_emoji_heading.html", "emoji-icons", "FAIL"),
        ("bad_emoji_list.html", "emoji-icons", "WARN"),
        ("bad_card_nested.html", "card-soup", "FAIL"),
        ("bad_card_many.html", "card-soup", "WARN"),
        ("bad_spacing.html", "inconsistent-spacing", "FAIL"),
        ("bad_type_sizes.html", "too-many-type-sizes", "WARN"),
        ("bad_colors.html", "too-many-colors", "WARN"),
        ("bad_tiny_text.html", "tiny-text", "FAIL"),
        ("bad_shadow.html", "heavy-shadow", "WARN"),
        ("bad_placeholder.html", "placeholder-copy", "FAIL"),
        ("bad_fake_kpi.html", "fake-dashboard", "WARN"),
        ("bad_svg_tiny.svg", "svg-tiny-text", "WARN"),
        ("bad_svg_overlap.svg", "label-collision", "WARN"),
        ("bad_svg_effects.svg", "diagram-effects", "WARN"),
        ("bad_svg_rainbow.svg", "rainbow-palette", "WARN"),
        ("bad_svg_arrows.svg", "unlabeled-arrow", "WARN"),
    ];
    for (name, rid, sev) in bad {
        assert!(hits_of(name).iter().any(|h| h.2 == rid && h.1 == sev), "{name}: expected {sev} {rid}");
    }
    let real = [
        (
            "bad_llm_landing.html",
            vec![
                "gradient-soup",
                "emoji-icons",
                "fake-dashboard",
                "placeholder-copy",
                "tiny-text",
                "heavy-shadow",
                "inconsistent-spacing",
                "too-many-colors",
                "too-many-type-sizes",
            ],
        ),
        (
            "demo_before.html",
            vec![
                "emoji-icons",
                "card-soup",
                "fake-dashboard",
                "inconsistent-spacing",
                "tiny-text",
                "too-many-colors",
                "too-many-type-sizes",
            ],
        ),
    ];
    for (name, rules) in real {
        let got: Vec<&str> = hits_of(name).iter().map(|h| h.2).collect();
        for r in rules {
            assert!(got.contains(&r), "{name}: missed {r}");
        }
    }
    for name in
        ["good_clean.html", "good_kpi_with_baseline.html", "good_figure.svg", "good_exempt.html", "demo_after.html"]
    {
        assert!(!hits_of(name).iter().any(|h| h.1 == "FAIL"), "{name}: good fixture FAILED");
    }
    for name in ["good_clean.html", "demo_after.html", "good_figure.svg"] {
        assert!(hits_of(name).is_empty(), "{name}: clean fixture has hits {:?}", hits_of(name));
    }
    let n = list(&skill("unschmuckify-ui/scripts/tests/page-fixtures"))
        .iter()
        .filter(|f| f.ends_with(".html") || f.ends_with(".svg"))
        .count();
    assert!(n >= 15);
}

#[test]
fn exemptions() {
    let html = "<h2>🚀 Go</h2>\n<!-- unschmuck-ok: emoji-icons -->\n<h2>🚀 Shown as an example</h2>\n";
    assert_eq!(check(html, false).iter().filter(|h| h.2 == "emoji-icons").count(), 1);
    let html = "<!-- unschmuck-ok: card-soup -->\n<h2>🚀 Go</h2>\n";
    assert!(check(html, false).iter().any(|h| h.2 == "emoji-icons"));
}

#[test]
fn rules_have_entries_and_references_pass() {
    let mut docs = String::new();
    for f in ["ui.md", "illustrations.md"] {
        docs += &read(&skill(&format!("unschmuckify-ui/references/{f}")));
    }
    let heads = unschmuckify::pyre::re_f(r"^### ([a-z0-9-]+):", "m");
    let e: Vec<String> = heads.finditer(&docs).iter().map(|c| c.str(1).to_string()).collect();
    let listed: Vec<String> = run("check-page", &["--list"], None, &[])
        .0
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split('\t').next().unwrap().to_string())
        .collect();
    assert_eq!(listed.len(), unschmuckify::data::rules("check-page").len());
    for rid in &listed {
        assert!(e.contains(rid), "rule {rid} has no entry");
    }
    for f in ["ui.md", "illustrations.md"] {
        let p = skill(&format!("unschmuckify-ui/references/{f}"));
        let text = read(&p);
        let n = unschmuckify::pyre::re_f(r"^### [a-z0-9-]+: .+ \*\((?:FAIL|WARN|manual)[^)]*\)\*$", "m").count(&text);
        assert!(n >= 10, "{f} has only {n} entries");
        assert!(text.contains("## Sources"));
        assert!(
            unschmuckify::pyre::re_f(r"^check: PASS ", "m").is_match(&run("check", &[&p], None, &[]).0),
            "{f} fails the prose checker"
        );
    }
}

#[test]
fn output_and_exit_status() {
    let (out, code) = run("check-page", &[&fix("bad_emoji_heading.html")], None, &[]);
    assert_eq!(code, 1);
    assert!(unschmuckify::pyre::re_f(r#"^\S+:\d+: FAIL emoji-icons ".*" -> "#, "m").is_match(&out));
    assert!(unschmuckify::pyre::re_f(r"^check-page: FAIL \S+: \d+ fail, \d+ warn$", "m").is_match(&out));
    assert_eq!(run("check-page", &[&fix("good_clean.html")], None, &[]).1, 0);
    assert_eq!(run("check-page", &["--strict", &fix("bad_fake_kpi.html")], None, &[]).1, 1);
    assert_eq!(run("check-page", &[&fix("bad_fake_kpi.html")], None, &[]).1, 0);
    assert_eq!(run("check-page", &["notes.txt"], None, &[]).1, 2);
    let (out, code) = run("check-page", &["/nonexistent/page.html"], None, &[("UNSCHMUCKIFY", "off")]);
    assert_eq!((out.trim(), code), ("check-page: skipped (UNSCHMUCKIFY=off)", 0));
    for v in ["final-only", "on"] {
        assert_eq!(run("check-page", &[&fix("bad_emoji_heading.html")], None, &[("UNSCHMUCKIFY", v)]).1, 1);
    }
}

#[test]
fn warn_cap_and_speed() {
    let d = tmpdir("page");
    let page = format!("{d}/_tmp_many_warn.html");
    let items: Vec<String> = (0..15).map(|i| format!("<li>✅ item {i}</li>")).collect();
    std::fs::write(
        &page,
        format!(
            "<h2>🚀 Title</h2><h3>🔥 Two</h3>\n<ul>\n{}\n</ul>\n<p>{}</p>\n",
            items.join("\n"),
            "word ".repeat(200)
        ),
    )
    .unwrap();
    let out = run("check-page", &[&page], None, &[]).0;
    let lines: Vec<&str> = out.lines().collect();
    let w = unschmuckify::pyre::re(r"\S+:\d+: WARN ");
    let f = unschmuckify::pyre::re(r"\S+:\d+: FAIL ");
    assert_eq!(lines.iter().filter(|l| f.matches(l).is_some()).count(), 2);
    assert_eq!(lines.iter().filter(|l| w.matches(l).is_some()).count(), 10);
    assert!(lines.contains(&"... 5 more WARN (--all to show)"));
    assert!(lines.iter().any(|l| l.ends_with("2 fail, 15 warn")));
    let all = run("check-page", &["--all", &page], None, &[]).0;
    assert_eq!(all.lines().filter(|l| w.matches(l).is_some()).count(), 15);
    assert!(!all.contains("word word"));
    std::fs::remove_dir_all(&d).unwrap();
    let mut big = "<!doctype html><html><head><style>\n".to_string()
        + &(0..400)
            .map(|i| format!(".c{i}{{margin:{}px;color:#{}{}{}}}", i % 7 * 4, i % 9, i % 9, i % 9))
            .collect::<Vec<_>>()
            .join("\n")
        + "\n</style></head><body>\n";
    big += &(0..1600)
        .map(|i| format!("<div class=\"row\"><p>Row {i}: 412 builds, +3% vs last week</p></div>"))
        .collect::<Vec<_>>()
        .join("\n");
    big += "\n</body></html>\n";
    let t = std::time::Instant::now();
    check(&big, false);
    assert!(big.matches('\n').count() >= 2000 && t.elapsed().as_secs_f64() < 1.0, "{:?}", t.elapsed());
}
