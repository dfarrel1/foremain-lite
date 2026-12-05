//! Build docs/unschmuckify/ from the unschmuckify skills, so the page matches the tree.
//!
//!   unschmuckify-dev site build [--foremain DIR]   write data.js, previews/ and the generated parts of index.html
//!   unschmuckify-dev site check [--foremain DIR]   change nothing; exit 1 if any of them is out of date or the page fails its checkers
//!
//! With --foremain DIR (a checkout of dfarrel1/foremain), the same generated parts are written into foremAIn's
//! page too, site/unschmuckify/index.html, so the two pages never drift: see `foremain_page`.
//!
//! data.js holds the catalog (every ### entry in the six subskills' references/), the before/after pairs with the
//! checker output for each side, the demo texts, the token cost and the community scan. index.html gets the
//! numbers (data-measure="..."), the checker output under the first screen, the engineering pairs and the
//! footer lines from check and check-page run on the page itself. The checkers run in-process: the same code
//! the CLI and the page's .wasm run. Inputs outside skills/: docs/unschmuckify/demo/ and data/*.json.

use crate::dirhost::run_in;
use crate::root;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use unschmuckify::pyre::{re, re_f};

const DOMAINS: [(&str, &str, &str, &str); 6] = [
    ("writing", "unschmuckify-writing", "Writing", "check"),
    ("documents", "unschmuckify-documents", "Documents", "check-doc"),
    ("ui", "unschmuckify-ui", "UI and illustration", "check-page"),
    ("code", "unschmuckify-code", "Code", "check-code"),
    ("systems", "unschmuckify-systems", "Systems design", "check-design"),
    ("generated", "unschmuckify-generated", "PRs and changelogs", "check-generated"),
];

fn sub(key: &str) -> &'static str {
    DOMAINS.iter().find(|d| d.0 == key).unwrap().1
}
fn checker(key: &str) -> &'static str {
    DOMAINS.iter().find(|d| d.0 == key).unwrap().3
}
fn fix(key: &str) -> &'static str {
    match key {
        "documents" => "scripts/tests/doc-fixtures",
        "ui" => "scripts/tests/page-fixtures",
        "code" => "scripts/tests/code-fixtures",
        "systems" => "scripts/tests/design-fixtures",
        "generated" => "scripts/tests/fixtures",
        _ => "",
    }
}

enum Side {
    Catalog(&'static str),
    Files(&'static str, &'static str),
}

/// Before/after pairs per domain: (caption, sides).
fn pairs_spec(key: &str) -> Vec<(&'static str, Side)> {
    use Side::*;
    match key {
        "writing" => vec![
            ("A denial nobody asked for, then the claim", Catalog("not-x-but-y")),
            ("Two qualifiers in one sentence", Catalog("hedge-stack")),
            ("A concession before the objection", Catalog("agree-then-push-back")),
            ("Balance where one option is better", Catalog("fake-balance")),
        ],
        "documents" => vec![
            ("The same design note, before and after", Files("demo_before.md", "demo_after.md")),
            (
                "A summary at the top and the bottom, against a report that states each fact once",
                Files("bad_summary-sandwich.md", "good_report.md"),
            ),
            (
                "A heading over every sentence, against a runbook with one heading per task",
                Files("bad_heading-per-sentence.md", "good_runbook.md"),
            ),
        ],
        "ui" => vec![
            ("The same build dashboard, before and after", Files("demo_before.html", "demo_after.html")),
            (
                "Changes with no baseline, against a change with its period and source",
                Files("bad_fake_kpi.html", "good_kpi_with_baseline.html"),
            ),
            (
                "Ten fill colors that mean nothing, against a diagram with labeled arrows",
                Files("bad_svg_rainbow.svg", "good_figure.svg"),
            ),
            ("A generated landing page, against a plain one", Files("bad_llm_landing.html", "good_clean.html")),
        ],
        "code" => vec![
            ("The same loader, before and after", Files("demo_before.py", "demo_after.py")),
            (
                "An error dropped, against an error wrapped and returned",
                Files("bad__swallowed-error__return-nil.go", "good__wrap-error.go"),
            ),
            (
                "Comments that narrate the code, against a comment that says why",
                Files("bad__narrating-comment__counter.js", "good__why-comment.py"),
            ),
            (
                "Log and raise again, against catching only the expected error",
                Files("bad__log-and-rethrow__loader.py", "good__narrow-except.py"),
            ),
        ],
        "systems" => vec![
            ("The same design proposal, before and after", Files("demo_before.md", "demo_after.md")),
            (
                "Three options and no choice, against a design that names its choice and why",
                Files("bad_options-without-recommendation.md", "good_design.md"),
            ),
            (
                "Architecture named before any load is stated, against a design sized by its numbers",
                Files("bad_buzzword-architecture.md", "good_design.md"),
            ),
        ],
        "generated" => vec![
            ("The same pull request description, before and after", Files("demo_before_pr.md", "demo_after_pr.md")),
            (
                "A changelog of commit chores, against one entry per effect",
                Files("synth_changelog_vague.changelog.md", "synth_changelog_good.changelog.md"),
            ),
            (
                "A commit body that lists files, against one that says what broke and why",
                Files("real_commit_file_dump.commit.md", "real_commit_good_jdk.commit.md"),
            ),
            (
                "\"Validated.\" with no command, against a test line with the command and result",
                Files("real_pr_test_theater_validated2.pr.md", "real_pr_good_sync_check.pr.md"),
            ),
        ],
        _ => vec![],
    }
}

/// The engineering section: (rule id, kind, title, what breaks, before, after, source).
const ENGINEERING: [(&str, &str, &str, &str, &str, &str, &str); 8] = [
    ("silent-fallback", "code", "A missing setting falls back to production",
     "A deploy with a missing DATABASE_URL connects to the production default instead of failing at start-up, so a staging run writes to the production database.",
     "bad__silent-fallback__database-url.py", "good__settings.py",
     "The Twelve-Factor App, the config factor: \u{201c}strict separation of config from code\u{201d}"),
    ("test-weakening", "code", "A test skipped to get a green build",
     "The skipped test was the one that caught a coupon applied twice, and the loosened tolerance accepts a total that is half wrong. CI turns green and the pricing bug ships.",
     "bad__test-weakening__test_pricing.py", "good__test_pricing.py",
     "Google Testing Blog, Flaky Tests at Google: failures dismissed as flaky that were \u{201c}a legitimate failure caused by the code\u{201d}"),
    ("unpinned-version", "code", "An action pinned to a branch",
     "Whatever is on main of the action runs in your release job, with its secrets. In March 2025 the tags of tj-actions/changed-files were moved to a commit that printed CI secrets to the logs (CVE-2025-30066).",
     "bad__unpinned-version__workflow.yml", "good__workflow.yml",
     "GitHub Docs, Secure use reference: pin each action to a full commit hash"),
    ("sleep-in-test", "code", "A fixed sleep in place of a wait",
     "On a loaded CI runner the receipt takes longer than 3 seconds, the test fails one run in twenty, and the team learns to rerun red builds until real failures hide among the flaky ones.",
     "bad__sleep-in-test__checkout.spec.ts", "good__checkout.spec.ts",
     "Martin Fowler, Eradicating Non-Determinism in Tests: \u{201c}Never use bare sleeps\u{201d}"),
    ("always-ok-check", "code", "A health check that cannot fail",
     "The database connection dies, the health check still answers 200, and the load balancer keeps sending users to an instance that can only return errors.",
     "bad__always-ok-check__health.js", "good__health.js",
     "Google's Site Reliability Engineering book, Monitoring Distributed Systems: \u{201c}what\u{2019}s broken, and why?\u{201d}"),
    ("retry-masking", "code", "A retry that hides the cause",
     "Five silent attempts turn a rejected upload into a None return 10 seconds later, with no log line saying why, and the retries add load to a store that is already shedding it.",
     "bad__retry-masking__upload.py", "good__retry-with-cause.py",
     "Google's Site Reliability Engineering book, Addressing Cascading Failures: \u{201c}Always use randomized exponential backoff\u{201d}"),
    ("no-failure-modes", "systems", "A plan that never says what fails",
     "When a published pack maps a field wrongly, nobody has decided how it is caught or how users get back to the last good version, so the rollback is designed during the incident.",
     "bad_no-failure-modes.md", "good_completion-plan.md",
     "Google's Site Reliability Engineering book, Monitoring Distributed Systems; 12 plan and design files in our sessions had no such section"),
    ("retry-without-budget", "systems", "\u{201c}It retries until it succeeds\u{201d}",
     "When billing slows down, every relay instance retries at once and multiplies the load; billing stays down and the relay\u{2019}s memory queue fills and drops webhooks.",
     "bad_retry-without-budget.md", "good_retry-budget.md",
     "Google's Site Reliability Engineering book, Addressing Cascading Failures: \u{201c}Consider having a server-wide retry budget\u{201d}"),
];

const GH: &str = "https://github.com/dfarrel1/foremain-lite/blob/main/";

fn sk() -> PathBuf {
    root().join("skills")
}
fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// `html.escape(s, quote=False)` and with quotes.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
fn escq(s: &str) -> String {
    esc(s).replace('"', "&quot;").replace('\'', "&#x27;")
}

fn fmt(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

// ---------------------------------------------------------------- the catalog

fn parse_sources(text: &str) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(m) = re_f(r"^## Sources\s*$(.*?)(?=^## |\Z)", "ms").captures(text) else { return out };
    let mut items: Vec<Vec<String>> = vec![];
    for line in m.str(1).lines() {
        if let Some(rest) = line.strip_prefix("- ") {
            items.push(vec![rest.to_string()]);
        } else if line.starts_with("  ") {
            if let Some(cur) = items.last_mut() {
                cur.push(line.trim().to_string());
            }
        }
    }
    let url = re(r"https?://[^\s`)>\]]+");
    for it in items {
        let s = it.join(" ");
        let Some(mm) = re(r"((?:\[[^\]]+\](?:,\s*)?)+):\s*(.*)$").matches(&s) else { continue };
        let tags: Vec<String> = re(r"\[([^\]]+)\]").finditer(mm.str(1)).iter().map(|c| c.str(1).to_string()).collect();
        let rest = mm.str(2);
        let u = url.search(rest).map(|m| m.text.trim_end_matches(['.', ',', ';']).to_string()).unwrap_or_default();
        let label = url.sub("", rest, 0).replace("``", "");
        let label = label.trim().trim_end_matches(['.', ',', ';', ':', ' ']).trim().to_string();
        let label = re(r"\s*`\s*$").sub("", &label, 0);
        for t in tags {
            out.insert(t.clone(), json!({"tag": t, "label": label, "url": u}));
        }
    }
    out
}

fn md_inline(s: &str) -> String {
    let s = esc(s);
    let s = re(r"`([^`]+)`").sub_with(&s, 0, |c| format!("<code>{}</code>", c.str(1)));
    let s = re(r"\*\*([^*]+)\*\*").sub_with(&s, 0, |c| format!("<b>{}</b>", c.str(1)));
    re(r"(?<![\w*])\*([^*\n]+)\*(?![\w*])").sub_with(&s, 0, |c| format!("<i>{}</i>", c.str(1)))
}

fn strip_quotes(s: &str) -> String {
    let s = s.trim();
    let r = s.trim_end_matches('.');
    if s.len() >= 2 && s.starts_with('"') && r.ends_with('"') && r.len() >= 2 {
        return r[1..r.len() - 1].to_string();
    }
    s.to_string()
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn catalog() -> Vec<Value> {
    let mut entries = vec![];
    let head_id = re(r"^### ([a-z0-9-]+):\s*(.*?)\s*\*\(([^)]*)\)\*\s*$");
    let head_num = re(r"^### (\d+)\.\s*(.*?)(?:\s*\*\(([^)]*)\)\*)?\s*$");
    for (key, sub, _, _) in DOMAINS {
        let refdir = sk().join(sub).join("references");
        let mut files: Vec<String> = std::fs::read_dir(&refdir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|f| f.ends_with(".md"))
            .collect();
        files.sort();
        let texts: Vec<String> = files.iter().map(|f| read(&refdir.join(f))).collect();
        let mut allsrc = Map::new();
        for t in &texts {
            allsrc.extend(parse_sources(t));
        }
        for (f, text) in files.iter().zip(texts.iter()) {
            let own = parse_sources(text);
            let title = re_f(r"^# (.+)$", "m").captures(text).map(|c| c.str(1).trim().to_string()).unwrap_or_default();
            let lines: Vec<&str> = text.split('\n').collect();
            let mut i = 0;
            while i < lines.len() {
                let line = lines[i];
                let mi = head_id.matches(line);
                let mn = head_num.matches(line);
                if !(line.starts_with("### ") && (mi.is_some() || mn.is_some())) {
                    i += 1;
                    continue;
                }
                let (rid, name, sevtext, checked) = if let Some(m) = &mi {
                    (m.str(1).to_string(), m.str(2).to_string(), m.str(3).to_string(), true)
                } else {
                    let m = mn.as_ref().unwrap();
                    (format!("{}-{}", &f[..f.len() - 3], m.str(1)), m.str(2).to_string(), m.str(3).to_string(), false)
                };
                let mut body: Vec<&str> = vec![];
                i += 1;
                while i < lines.len()
                    && !(lines[i].starts_with("### ") || lines[i].starts_with("## ") || lines[i].starts_with("# "))
                {
                    body.push(lines[i]);
                    i += 1;
                }
                let mut fields: std::collections::HashMap<&str, Vec<Vec<String>>> = Default::default();
                let mut cur: Option<(&str, usize)> = None;
                let field_rx = re(r"^- (Bad|Before|Breaks|Why|Fix|After)\s*:\s*(.*)$");
                for b in &body {
                    if let Some(m) = field_rx.matches(b) {
                        let k = match m.str(1) {
                            "Before" | "Bad" => "bad",
                            "After" | "Fix" => "fix",
                            "Breaks" => "breaks",
                            _ => "why",
                        };
                        let v = fields.entry(k).or_default();
                        v.push(vec![m.str(2).to_string()]);
                        cur = Some((k, v.len() - 1));
                    } else if let (Some((k, idx)), true) = (cur, b.starts_with("  ") && !b.trim().is_empty()) {
                        fields.get_mut(k).unwrap()[idx].push(b.trim().to_string());
                    } else if !b.trim().is_empty() && !b.starts_with("- ") {
                        let v = fields.entry("keep").or_default();
                        v.push(vec![b.trim().to_string()]);
                        cur = Some(("keep", v.len() - 1));
                    } else {
                        cur = None;
                    }
                }
                let joined = |k: &str| -> Vec<String> {
                    fields.get(k).map(|v| v.iter().map(|x| x.join(" ")).collect()).unwrap_or_default()
                };
                let mut tags: Vec<String> = vec![];
                let body_text = body.join("\n");
                for c in re(r"\[([^\]]+)\]").finditer(&body_text) {
                    for part in re(r";\s*").split(c.str(1)) {
                        let in_own = if own.is_empty() { allsrc.contains_key(part) } else { own.contains_key(part) };
                        if (in_own || allsrc.contains_key(part)) && !tags.iter().any(|t| t == part) {
                            tags.push(part.to_string());
                        }
                    }
                }
                let mut srcmap = allsrc.clone();
                srcmap.extend(own.clone());
                let low = sevtext.to_lowercase();
                let sev = if low.contains("fail") {
                    "FAIL"
                } else if low.contains("warn") {
                    "WARN"
                } else {
                    "manual"
                };
                let sevshow = if checked {
                    sevtext.clone()
                } else if sevtext.is_empty() {
                    "manual".into()
                } else {
                    format!("manual; {sevtext}")
                };
                entries.push(json!({
                    "id": rid,
                    "name": md_inline(&cap_first(name.trim())),
                    "domain": key,
                    "sev": sev,
                    "sevtext": sevshow,
                    "checked": checked,
                    "file": format!("skills/{sub}/references/{f}"),
                    "section": title,
                    "bad": joined("bad").iter().map(|x| md_inline(&strip_quotes(x))).collect::<Vec<_>>(),
                    "breaks": joined("breaks").iter().map(|x| md_inline(x)).collect::<Vec<_>>(),
                    "why": joined("why").iter().map(|x| md_inline(x)).collect::<Vec<_>>(),
                    "fix": joined("fix").iter().map(|x| md_inline(&strip_quotes(x))).collect::<Vec<_>>(),
                    "sources": tags.iter().filter_map(|t| srcmap.get(t).cloned()).collect::<Vec<_>>(),
                }));
            }
        }
    }
    entries
}

fn catalog_pair(rule_id: &str) -> (String, String) {
    let text = read(&sk().join("unschmuckify-writing/references/catalog.md"));
    let m = re_f(&format!(r"^### {}:.*?$(.*?)(?=^### |\Z)", unschmuckify_escape(rule_id)), "ms")
        .captures(&text)
        .expect("catalog entry");
    let body = m.str(1);
    let bad = re_f(r#"^- Bad: "(.+?)""#, "m").captures(body).unwrap().str(1).to_string();
    let fixed = re_f(r#"^- Fix: "(.+?)""#, "m").captures(body).unwrap().str(1).to_string();
    (bad, fixed)
}

fn unschmuckify_escape(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c.to_string() } else { format!("\\{c}") }).collect()
}

// ---------------------------------------------------------------- running the checkers

fn gen_index() -> std::collections::HashMap<String, (String, Option<String>)> {
    let p = sk().join("unschmuckify-generated").join(fix("generated")).join("index.tsv");
    let mut m = std::collections::HashMap::new();
    for line in read(&p).lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        m.insert(f[0].to_string(), (f[1].to_string(), if f[2] == "-" { None } else { Some(f[2].to_string()) }));
    }
    m
}

/// Run the domain's checker on a file from the file's folder, as a person would. -> output text.
fn run_checker(key: &str, path: &Path, name: Option<&str>) -> String {
    if let Some(n) = name {
        if n != path.file_name().unwrap().to_string_lossy() {
            let d = tmp();
            let p2 = d.join(n);
            std::fs::copy(path, &p2).unwrap();
            let out = run_checker(key, &p2, None);
            let _ = std::fs::remove_dir_all(&d);
            return out;
        }
    }
    let dir = path.parent().unwrap();
    let base = path.file_name().unwrap().to_string_lossy().into_owned();
    let mut args: Vec<String> = vec![];
    if key == "generated" {
        if let Some((kind, diff)) = gen_index().get(&base) {
            args.push("--kind".into());
            args.push(kind.clone());
            if let Some(d) = diff {
                args.push("--diff-lines".into());
                args.push(d.clone());
            }
        }
    }
    args.push(base.clone());
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let (out, _) = run_in(dir, checker(key), &a);
    let out = out.trim_end_matches('\n').to_string();
    let last = out.lines().last().unwrap_or("");
    if !last.starts_with("check") {
        panic!("{} gave no result line for {base}:\n{out}", checker(key));
    }
    out
}

fn tmp() -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "unschmuckify-site-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run_text(key: &str, text: &str, name: &str) -> String {
    let d = tmp();
    let p = d.join(name);
    std::fs::write(&p, text).unwrap();
    let out = run_checker(key, &p, None);
    let _ = std::fs::remove_dir_all(&d);
    out
}

fn verdict(out: &str) -> (String, u64, u64) {
    let last = out.trim().lines().last().unwrap_or("");
    let v = re(r":?\s(PASS|FAIL)\s").captures(&format!(" {last}")).map(|c| c.str(1).to_string()).unwrap_or_default();
    let n = |p: &str| re(p).captures(last).and_then(|c| c.str(1).parse().ok()).unwrap_or(0);
    (v, n(r"(\d+) fail"), n(r"(\d+) warn"))
}

fn with_verdict(mut v: Map<String, Value>, out: &str) -> Value {
    let (vd, f, w) = verdict(out);
    v.insert("verdict".into(), json!(vd));
    v.insert("fail".into(), json!(f));
    v.insert("warn".into(), json!(w));
    Value::Object(v)
}

fn lang_of(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "md" => "markdown",
        "py" => "python",
        "go" => "go",
        "js" => "javascript",
        "ts" => "typescript",
        "html" => "html",
        "svg" => "svg",
        "sh" => "shell",
        _ => "text",
    }
}

fn pairs(previews: &mut Vec<(String, PathBuf)>) -> Value {
    let mut out = Map::new();
    for (key, sub, _, _) in DOMAINS {
        let mut items = vec![];
        for (caption, spec) in pairs_spec(key) {
            let mut sides = vec![];
            let src = match spec {
                Side::Catalog(rid) => {
                    let (bad, good) = catalog_pair(rid);
                    for (side, text) in [("before", bad), ("after", good)] {
                        let name = format!("{side}.md");
                        let o = run_text(key, &format!("{text}\n"), &name);
                        let mut m = Map::new();
                        m.insert("side".into(), json!(side));
                        m.insert("name".into(), json!(name));
                        m.insert("lang".into(), json!("markdown"));
                        m.insert("text".into(), json!(text));
                        m.insert("out".into(), json!(o));
                        sides.push(with_verdict(m, &o));
                    }
                    format!("skills/{sub}/references/catalog.md, entry {rid}")
                }
                Side::Files(before, after) => {
                    for (side, fname) in [("before", before), ("after", after)] {
                        let p = sk().join(sub).join(fix(key)).join(fname);
                        let o = run_checker(key, &p, None);
                        let mut m = Map::new();
                        m.insert("side".into(), json!(side));
                        m.insert("name".into(), json!(fname));
                        m.insert("lang".into(), json!(lang_of(fname)));
                        m.insert("text".into(), json!(read(&p)));
                        m.insert("out".into(), json!(o));
                        if key == "ui" {
                            if !previews.iter().any(|(n, _)| n == fname) {
                                previews.push((fname.to_string(), p.clone()));
                            }
                            m.insert("preview".into(), json!(format!("previews/{fname}")));
                        }
                        sides.push(with_verdict(m, &o));
                    }
                    format!("skills/{sub}/{}/", fix(key))
                }
            };
            items.push(json!({"caption": caption, "source": src, "before": sides[0], "after": sides[1]}));
        }
        out.insert(key.into(), Value::Array(items));
    }
    Value::Object(out)
}

// ---------------------------------------------------------------- the numbers

fn list_lines(key: &str) -> u64 {
    let (out, _) = run_in(&root(), checker(key), &["--list"]);
    out.lines().filter(|l| !l.trim().is_empty()).count() as u64
}

fn corpus_samples() -> u64 {
    read(&sk().join("unschmuckify-writing/scripts/tests/corpus.tsv"))
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .count() as u64
}

fn fixture_files() -> u64 {
    let mut n = 0;
    for (_, sub, _, _) in DOMAINS {
        let tests = sk().join(sub).join("scripts/tests");
        let Ok(rd) = std::fs::read_dir(&tests) else { continue };
        for d in rd.flatten() {
            if d.file_name().to_string_lossy().contains("fixtures") && d.path().is_dir() {
                n += std::fs::read_dir(d.path())
                    .unwrap()
                    .flatten()
                    .filter(|f| !f.file_name().to_string_lossy().ends_with(".tsv"))
                    .count() as u64;
            }
        }
    }
    n
}

// ---------------------------------------------------------------- the page

fn set_measure(page: &str, key: &str, value: &str) -> String {
    let rx = re(&format!(r#"(data-measure="{}"[^>]*>)[^<]*(<)"#, unschmuckify_escape(key)));
    if rx.search(page).is_none() {
        panic!("index.html has no data-measure=\"{key}\"");
    }
    rx.sub_with(page, 0, |c| format!("{}{value}{}", c.str(1), c.str(2)))
}

fn set_block(page: &str, name: &str, content: &str) -> String {
    let (a, b) = (format!("<!-- gen:{name} -->"), format!("<!-- /gen:{name} -->"));
    let (Some(i), Some(j)) = (page.find(&a), page.find(&b)) else { panic!("index.html has no {a} ... {b} block") };
    format!("{}{content}{}", &page[..i + a.len()], &page[j..])
}

fn out_lines_html(out: &str) -> String {
    out.lines()
        .map(|line| {
            let cls = if line.contains(": FAIL ") {
                "f"
            } else if line.contains(": WARN ") {
                "w"
            } else if line.starts_with("check") {
                "v"
            } else {
                ""
            };
            format!("<span class=\"ln {cls}\">{}</span>", esc(line))
        })
        .collect()
}

/// check and check-page on the page as it would be written: (check line, check-page line, outputs).
fn page_checks(page: &str, name: &str) -> (String, String, String, String) {
    let d = tmp();
    std::fs::write(d.join("index.html"), page).unwrap();
    let (a, _) = run_in(&d, "check", &["index.html"]);
    let (b, _) = run_in(&d, "check-page", &["index.html"]);
    let _ = std::fs::remove_dir_all(&d);
    let la = a.trim().lines().last().unwrap_or("").replace("index.html", name);
    let lb = b.trim().lines().last().unwrap_or("").replace("index.html", name);
    (la, lb, a, b)
}

fn q_inline(s: &str) -> String {
    re(r"`([^`]+)`").sub_with(&esc(s), 0, |c| format!("<q>{}</q>", c.str(1)))
}

fn code_inline(s: &str) -> String {
    re(r"`([^`]+)`").sub_with(&esc(s), 0, |c| format!("<code>{}</code>", c.str(1)))
}

fn round1(x: f64) -> String {
    let v = unschmuckify::pystr::py_round(x, 1);
    unschmuckify::pystr::repr_float(v)
}

fn community_html(c: &Value, catalog_ids: &[String]) -> String {
    let sc = &c["scope"];
    let n = |k: &str| fmt(sc[k].as_u64().unwrap_or(0));
    let mut themes: Vec<&Value> = c["themes"].as_array().unwrap().iter().collect();
    themes.sort_by_key(|t| -(t["estimate"].as_i64().unwrap_or(0)));
    for t in &themes {
        for r in t["rules"].as_array().unwrap() {
            if !catalog_ids.iter().any(|x| Some(x.as_str()) == r.as_str()) {
                panic!("community.json names rule {r}, which no catalog entry has");
            }
        }
    }
    let est = |t: &Value| t["estimate"].as_i64().unwrap_or(0);
    let top: Vec<&&Value> = themes.iter().filter(|t| est(t) >= 10).collect();
    let rest: Vec<&&Value> = themes.iter().filter(|t| est(t) < 10).collect();
    let mx = themes.iter().map(|t| est(t)).max().unwrap_or(1) as f64;
    let mut rows = vec![];
    for t in top {
        let mut ex = String::new();
        if let Some(e) = t["example"].as_str().filter(|e| !e.is_empty()) {
            let link = t["thread"]
                .as_str()
                .filter(|x| !x.is_empty())
                .map(|x| format!(" <a href=\"{}\">thread</a>", escq(x)))
                .unwrap_or_default();
            ex = format!("<span class=\"ex\">{}{link}</span>", q_inline(e));
        }
        let rules: Vec<String> =
            t["rules"].as_array().unwrap().iter().map(|r| format!("<code>{}</code>", r.as_str().unwrap())).collect();
        let by = if rules.is_empty() {
            "No checker rule; the writer checks it by reading".to_string()
        } else {
            format!("Caught by {}", rules.join(" "))
        };
        let w = round1(100.0 * est(t) as f64 / mx);
        rows.push(format!(
            "<div class=\"bar\"><div class=\"th\">{}{ex}</div><div><div class=\"tr\"><span class=\"tk\"><span class=\"fl\" style=\"width:{w}%\"></span></span><span class=\"n\">{}</span></div><div class=\"by\">{by}</div></div></div>",
            q_inline(t["theme"].as_str().unwrap()),
            est(t)
        ));
    }
    let rest_txt = rest
        .iter()
        .map(|t| format!("{} ({})", q_inline(t["theme"].as_str().unwrap()), est(t)))
        .collect::<Vec<_>>()
        .join("; ");
    let coded: String = c["coded_forms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            format!(
                "<tr><td>{}</td><td class=\"n\">{}</td></tr>",
                q_inline(f["form"].as_str().unwrap()),
                fmt(f["count"].as_u64().unwrap())
            )
        })
        .collect();
    let source = c["source"].as_str().unwrap();
    let src = format!("{GH}{source}");
    format!(
        "\n<h2>Hacker News readers complain about the same shoddy work</h2>\n<p class=\"lead\">Of {} Hacker News comments read, {} complain about AI-written text and {} of those name a specific problem. Each bar counts the comments that complain about one problem: the keyword matches times the share of a hand-read sample that were real complaints. Beside each bar are the rules that catch it. The examples are paraphrased.</p>\n<div class=\"facts\">\n<div><b>{}</b><span>unique comments read</span></div>\n<div><b>{}</b><span>complain about AI-written text</span></div>\n<div><b>{}</b><span>say it in a coded or sarcastic form</span></div>\n<div><b>{}</b><span>name a README, PR, commit, changelog or issue</span></div>\n</div>\n<div class=\"bars\" role=\"list\" aria-label=\"Comments that complain about each problem, estimated\">\n{}\n</div>\n<p class=\"note\">Fewer than 10 each: {rest_txt}.</p>\n<div class=\"two\">\n<div>\n<h3>{} complaints are coded</h3>\n<p class=\"note\">Many readers do not name the problem. They answer the writer as if it were the model, or ask it for a poem.</p>\n<p class=\"note\">Collected {}. {} Every count, the searches and the sampled precision are in <a href=\"{src}\">{source}</a>.</p>\n</div>\n<table class=\"t\"><thead><tr><th>Form</th><th>Comments</th></tr></thead><tbody>{coded}</tbody></table>\n</div>\n",
        n("unique"),
        n("kept"),
        n("named_tell"),
        n("unique"),
        n("kept"),
        n("coded"),
        n("on_dev_text"),
        rows.join("\n"),
        n("coded"),
        c["collected"].as_str().unwrap_or(""),
        esc(sc["method"].as_str().unwrap_or("")),
    )
}

fn cost_html(cost: &Value, total: u64) -> String {
    let parts = cost["parts"].as_array().unwrap();
    let mx = parts.iter().map(|p| p["tokens"].as_u64().unwrap()).max().unwrap_or(1) as f64;
    let mut rows = vec![];
    for p in parts {
        let w = round1(100.0 * p["tokens"].as_u64().unwrap() as f64 / mx);
        let out = p["kind"].as_str() == Some("out");
        let kind = if out { " (written by the model)" } else { "" };
        rows.push(format!(
            "<div class=\"bar\"><div class=\"th\">{}{kind}</div><div><div class=\"tr\"><span class=\"tk\"><span class=\"fl{}\" style=\"width:{w}%\"></span></span><span class=\"n\">{}</span></div></div></div>",
            code_inline(p["label"].as_str().unwrap()),
            if out { " model" } else { "" },
            fmt(p["tokens"].as_u64().unwrap())
        ));
    }
    rows.push(format!(
        "<div class=\"bar total\"><div class=\"th\">Total</div><div><div class=\"tr\"><span></span><span class=\"n\" data-measure=\"tokens-2\">{}</span></div></div></div>",
        fmt(total)
    ));
    format!(
        "\n<h2>Checking and fixing one PR description takes {} tokens</h2>\n<p class=\"lead\">Measured on {}, with the token counts the <code>claude</code> command line reports (model: {}). Loading the two skills is most of it. The checker costs no tokens to run; the model reads its output and rewrites only the flagged lines.</p>\n<div class=\"bars\" role=\"list\" aria-label=\"Tokens for each step\">\n{}\n</div>\n<div class=\"two\">\n<div>\n<h3>Turn it down for work no person reads</h3>\n<p class=\"note\">The environment variable <code>UNSCHMUCKIFY</code> sets when the checkers run. Every checker reads it.</p>\n</div>\n<table class=\"t\"><thead><tr><th>Value</th><th>What runs</th></tr></thead><tbody>\n<tr><td><code>final-only</code></td><td>The default. One check, at the end, on the text a person will read.</td></tr>\n<tr><td><code>off</code></td><td>Nothing. Each checker prints one line and exits 0. For trusted agents and bulk or mechanical edits.</td></tr>\n<tr><td><code>on</code></td><td>Also drafts a person sees before the end, such as a draft sent for review.</td></tr>\n</tbody></table>\n</div>\n<p class=\"note\">How a count was taken: {}.</p>\n",
        fmt(total),
        escq(cost["measured_on"].as_str().unwrap_or("")),
        escq(cost["model"].as_str().unwrap_or("")),
        rows.join("\n"),
        esc(cost["method"].as_str().unwrap_or(""))
    )
}

fn badge(v: &(String, u64, u64)) -> String {
    if v.0 == "PASS" && v.2 == 0 {
        return "<span class=\"vd PASS\">PASS</span>".into();
    }
    if v.0 == "PASS" {
        return format!("<span class=\"vd WARN\">PASS, {} WARN</span>", v.2);
    }
    format!(
        "<span class=\"vd FAIL\">{} FAIL{}</span>",
        v.1,
        if v.2 > 0 { format!(", {} WARN", v.2) } else { String::new() }
    )
}

fn engineering_html() -> String {
    let path = |key: &str, f: &str| sk().join(sub(key)).join(fix(key)).join(f);
    let mut eng: Vec<_> = ENGINEERING.iter().collect();
    eng.sort_by_key(|e| verdict(&run_checker(e.1, &path(e.1, e.4), None)).1 == 0);
    let mut cards = vec![];
    for (rid, key, title, breaks, before, after, source) in eng {
        let mut sides = vec![];
        for (label, fname) in [("Before", before), ("After", after)] {
            let p = path(key, fname);
            let text = read(&p);
            let text = text.trim_end_matches('\n');
            let out = run_checker(key, &p, None);
            sides.push(format!(
                "<div class=\"side\"><div class=\"lab\">{label} {} <code>{}</code></div><pre class=\"code\">{}</pre><pre class=\"out\" data-box=\"output\">{}</pre></div>",
                badge(&verdict(&out)),
                escq(fname),
                esc(text),
                out_lines_html(&out)
            ));
        }
        let sev = if verdict(&run_checker(key, &path(key, before), None)).1 > 0 { "FAIL" } else { "WARN" };
        let kind = if *key == "code" { "Code" } else { "Design" };
        let fixdir = format!("skills/{}/{}/", sub(key), fix(key));
        cards.push(format!(
            "<article class=\"epair\"><p class=\"etag\"><span class=\"sev {sev}\">{sev}</span> <code>{rid}</code> <span>{kind}, <code>{}</code></span></p><h3>{}</h3><p class=\"breaks\"><b>What breaks.</b> {}</p><div class=\"ba\">{}</div><p class=\"src\">Source: {}. Files: <a href=\"{GH}{fixdir}\">{fixdir}</a></p></article>",
            checker(key),
            esc(title),
            esc(breaks),
            sides.join(""),
            esc(source)
        ));
    }
    let nc = ENGINEERING.iter().filter(|e| e.1 == "code").count();
    format!(
        "\n<h2>Code and designs, judged by what breaks</h2>\n<p class=\"lead\">The code and design checkers stop the engineering mistakes AI agents make: a failure that passes silently, a test skipped to go green, a dependency that changes under you, a design with no rollback. Where a mistake can be found mechanically, the checker finds it and CI can block it: <a href=\"{GH}skills/unschmuckify-code/ci/unschmuckify-code.yml\">ci/unschmuckify-code.yml</a> runs <code>check-code</code> on the files a pull request changes and fails the job on any <code>FAIL</code>. Below are {nc} code pairs and {} design pairs, each with the checker output printed when this page was built.</p>\n<div class=\"epairs\">\n{}\n</div>\n",
        ENGINEERING.len() - nc,
        cards.join("\n")
    )
}

/// Sort object keys, as json.dumps(sort_keys=True) does.
fn sorted(v: Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<(String, Value)> = m.into_iter().collect();
            keys.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(keys.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sorted).collect()),
        x => x,
    }
}

enum Content {
    Text(String),
    Copy(PathBuf),
}

/// The generated parts both pages carry: gen blocks by name, and the numbers by key.
pub struct Shared {
    blocks: Vec<(&'static str, String)>,
    numbers: Vec<(&'static str, String)>,
}

fn build() -> (Vec<(String, Content)>, Shared) {
    let out_dir = root().join("docs/unschmuckify");
    let mut files: Vec<(String, Content)> = vec![];
    let mut previews = vec![];
    let cat = catalog();
    let prs = pairs(&mut previews);
    let reply_b = read(&out_dir.join("demo/reply-before.md"));
    let reply_a = read(&out_dir.join("demo/reply-after.md"));
    let gfix = sk().join("unschmuckify-generated").join(fix("generated"));
    let pr_b = read(&gfix.join("demo_before_pr.md"));
    let pr_a = read(&gfix.join("demo_after_pr.md"));
    let cfix = sk().join("unschmuckify-code").join(fix("code"));
    let code_b = read(&cfix.join("demo_before.py"));
    let code_a = read(&cfix.join("demo_after.py"));
    let reply_out_b = run_checker("writing", &out_dir.join("demo/reply-before.md"), Some("reply.md"));
    let reply_out_a = run_checker("writing", &out_dir.join("demo/reply-after.md"), Some("reply.md"));
    let (kind, diff) = gen_index()["demo_before_pr.md"].clone();
    let pr_out_b = run_text("generated", &pr_b, "demo_before_pr.md").replace("demo_before_pr.md", "pr-body.md");
    let pr_out_a = run_text("generated", &pr_a, "demo_after_pr.md").replace("demo_after_pr.md", "pr-body.md");
    let demo = json!({
        "reply": {"name": "reply.md", "before": reply_b, "after": reply_a, "outBefore": reply_out_b, "outAfter": reply_out_a},
        "pr": {"name": "pr-body.md", "kind": kind, "diff": diff.as_ref().map(|d| d.parse::<u64>().unwrap()), "before": pr_b, "after": pr_a,
               "outBefore": pr_out_b, "outAfter": pr_out_a},
        "code": {"name": "loader.py", "before": code_b, "after": code_a,
                 "outBefore": run_text("code", &code_b, "loader.py"), "outAfter": run_text("code", &code_a, "loader.py")},
    });
    let mut cost: Value = serde_json::from_str(&read(&out_dir.join("data/cost.json"))).unwrap();
    let total: u64 = cost["parts"].as_array().unwrap().iter().map(|p| p["tokens"].as_u64().unwrap()).sum();
    cost["total"] = json!(total);
    let community: Value = serde_json::from_str(&read(&out_dir.join("data/community.json"))).unwrap();
    let mut rules_by = Map::new();
    for (k, _, _, _) in DOMAINS {
        rules_by.insert(k.into(), json!(list_lines(k)));
    }
    let rules_total: u64 = rules_by.values().map(|v| v.as_u64().unwrap()).sum();
    let (corpus, fixtures) = (corpus_samples(), fixture_files());
    let habits = cat.len() as u64;
    let mut domains = vec![];
    for (key, sub, label, chk) in DOMAINS {
        let md = read(&sk().join(sub).join("SKILL.md"));
        let desc = re_f(r#"^description:\s*"?(.*?)"?\s*$"#, "m")
            .captures(&md)
            .map(|c| c.str(1).replace("\\\"", "\""))
            .unwrap_or_default();
        domains
            .push(json!({"key": key, "skill": sub, "label": label, "checker": format!("skills/{sub}/scripts/{chk}"),
            "rules": rules_by[key], "habits": cat.iter().filter(|e| e["domain"] == key).count(), "description": desc}));
    }
    let data = json!({
        "numbers": {"habits": habits, "rules": rules_total, "tests": corpus + fixtures, "tokens": total},
        "counts": {"corpus": corpus, "fixtures": fixtures, "rulesBy": rules_by},
        "domains": domains, "pairs": prs, "catalog": cat, "demo": demo, "cost": cost, "community": community,
    });
    files.push((
        "docs/unschmuckify/data.js".into(),
        Content::Text(format!(
            "/* Generated by `unschmuckify-dev site build` from skills/unschmuckify*. Do not edit; rebuild. */\nwindow.UNSCH_DATA = {};\n",
            serde_json::to_string(&sorted(data)).unwrap()
        )),
    ));
    for (name, src) in previews {
        files.push((format!("docs/unschmuckify/previews/{name}"), Content::Copy(src)));
    }

    let mut page = read(&out_dir.join("index.html"));
    page = set_measure(&page, "habits", &fmt(habits));
    page = set_measure(&page, "rules", &fmt(rules_total));
    page = set_measure(&page, "tests", &fmt(corpus + fixtures));
    page = set_measure(&page, "tokens", &fmt(total));
    page = set_measure(&page, "habits-2", &fmt(habits));
    page = set_measure(&page, "corpus", &fmt(corpus));
    page = set_measure(&page, "fixtures", &fmt(fixtures));
    let stage_out = out_lines_html(&reply_out_b);
    page = set_block(&page, "stage-out", &stage_out);
    let stage_text = esc(reply_b.trim());
    page = set_block(&page, "stage-text", &stage_text);
    let vb = verdict(&reply_out_b);
    let stage_tally = format!("<b class=\"nf\">{} FAIL</b><b class=\"nw\">{} WARN</b>", vb.1, vb.2);
    page = set_block(&page, "stage-tally", &stage_tally);
    let (lst, _) = run_in(&root(), "check", &["--list"]);
    let mut bg = vec!["$ skills/unschmuckify-writing/scripts/check --list".to_string()];
    for l in lst.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        bg.push(format!("{:<24}{:<11}{}", f[0], f[1], f[2]));
    }
    bg.push(String::new());
    bg.push("$ skills/unschmuckify-generated/scripts/check-generated pr-body.md".into());
    bg.push(demo["pr"]["outBefore"].as_str().unwrap().lines().last().unwrap().to_string());
    page = set_block(&page, "bgcode", &esc(&bg.join("\n")));
    let keep: Vec<&str> =
        reply_out_b.lines().filter(|l| l.contains(":3: FAIL hedge-stack") || l.contains(":3: WARN jargon")).collect();
    let mut what = keep.join("\n");
    what.push('\n');
    what.push_str(reply_out_b.lines().last().unwrap());
    let what_out = out_lines_html(&what);
    page = set_block(&page, "what-out", &what_out);
    let engineering = engineering_html();
    page = set_block(&page, "engineering", &engineering);
    let ids: Vec<String> =
        cat.iter().filter(|e| e["checked"] == true).map(|e| e["id"].as_str().unwrap().to_string()).collect();
    let community_block = community_html(&community, &ids);
    page = set_block(&page, "community", &community_block);
    let cost_block = cost_html(&cost, total);
    page = set_block(&page, "cost", &cost_block);
    page = set_measure(&page, "tokens-2", &fmt(total));
    for _ in 0..3 {
        let (la, lb, _, _) = page_checks(&page, "docs/unschmuckify/index.html");
        let new = set_block(&page, "footer-checks", &format!("<code>{}</code><code>{}</code>", esc(&la), esc(&lb)));
        if new == page {
            break;
        }
        page = new;
    }
    files.push(("docs/unschmuckify/index.html".into(), Content::Text(page)));
    let shared = Shared {
        blocks: vec![
            ("stage-out", stage_out),
            ("stage-text", stage_text),
            ("stage-tally", stage_tally),
            ("what-out", what_out),
            ("engineering", engineering),
            ("community", community_block),
            ("cost", cost_block),
        ],
        numbers: vec![
            ("habits", fmt(habits)),
            ("habits-2", fmt(habits)),
            ("rules", fmt(rules_total)),
            ("tests", fmt(corpus + fixtures)),
            ("corpus", fmt(corpus)),
            ("fixtures", fmt(fixtures)),
            ("tokens", fmt(total)),
            ("tokens-2", fmt(total)),
        ],
    };
    (files, shared)
}

/// foremAIn's page on the same skills, site/unschmuckify/index.html in dfarrel1/foremain, with this page's
/// generated parts in it (`main` also copies the live checker's files beside it). Each `<!-- gen:NAME -->` block it holds gets the content this page gets, and each
/// element marked `data-unsch="KEY"` the same number (foremAIn's own site check owns `data-measure`, so the
/// marks inside the blocks are renamed, it wants every `<pre>` marked as a command or output box, and its
/// `ci no-personal` scan takes a marker on the lines in `FOREMAIN_ALLOW`). A part it does not hold is left out; its footer-checks block gets
/// check and check-page run on foremAIn's page itself.
fn foremain_page(page: &str, sh: &Shared) -> String {
    let mut page = page.to_string();
    for (name, content) in &sh.blocks {
        if page.contains(&format!("<!-- gen:{name} -->")) {
            let content = content
                .replace("data-measure=\"", "data-unsch=\"")
                .replace("<pre class=\"code\">", "<pre class=\"code\" data-box=\"output\">");
            let content: Vec<String> = content
                .split('\n')
                .map(|line| match FOREMAIN_ALLOW.iter().find(|(needle, _)| line.contains(needle)) {
                    Some((_, why)) => format!("{line}<!-- no-personal: allow ({why}) -->"),
                    None => line.to_string(),
                })
                .collect();
            page = set_block(&page, name, &content.join("\n"));
        }
    }
    for (key, value) in &sh.numbers {
        let rx = re(&format!(r#"(data-unsch="{}"[^>]*>)[^<]*(<)"#, unschmuckify_escape(key)));
        page = rx.sub_with(&page, 0, |c| format!("{}{value}{}", c.str(1), c.str(2)));
    }
    if page.contains("<!-- gen:footer-checks -->") {
        for _ in 0..3 {
            let (la, lb, _, _) = page_checks(&page, FOREMAIN_PAGE);
            let new = set_block(&page, "footer-checks", &format!("<code>{}</code><code>{}</code>", esc(&la), esc(&lb)));
            if new == page {
                break;
            }
            page = new;
        }
    }
    page
}

const FOREMAIN_PAGE: &str = "site/unschmuckify/index.html";

/// Lines foremAIn's `ci no-personal` scan would flag that must keep their text: (what the line holds, why).
/// The marker is the scan's own, one per line.
const FOREMAIN_ALLOW: [(&str, &str); 2] = [
    ("https://news.ycombinator.com/", "a public Hacker News thread, cited as the source"),
    ("app@db.prod.exa", "the fixture's address at example.com, cut short in the checker output"),
];

pub fn main(check: bool, foremain: Option<&Path>) -> i32 {
    let r = root();
    let (mut files, shared) = build();
    if let Some(fm) = foremain {
        let path = fm.join(FOREMAIN_PAGE);
        let Ok(old) = std::fs::read_to_string(&path) else {
            println!("FAIL --foremain: no {}", path.display());
            return 1;
        };
        files.push((path.to_string_lossy().into_owned(), Content::Text(foremain_page(&old, &shared))));
        // The live checker runs on foremAIn's page from the same files: the data, the script, the two
        // checkers compiled to WebAssembly and the rendered previews.
        let dir = fm.join(FOREMAIN_PAGE).parent().unwrap().to_path_buf();
        let mut mirror: Vec<(String, Content)> = vec![];
        for (rel, content) in &files {
            if let Some(name) = rel.strip_prefix("docs/unschmuckify/") {
                // The previews are fixture pages built to fail; foremAIn's site check skips a vendor/ folder.
                if name == "data.js" {
                    let Content::Text(t) = content else { unreachable!() };
                    // data.js is one line of JSON holding the catalog's cited public sources and its fixtures'
                    // example paths, which foremAIn's `ci no-personal` scan flags, so the line carries its marker.
                    let t = t.replace("\"previews/", "\"vendor/previews/").replacen(
                        ";\n",
                        "; // no-personal: allow (the catalog's cited public sources and its fixtures' example paths)\n",
                        1,
                    );
                    mirror.push((dir.join(name).to_string_lossy().into_owned(), Content::Text(t)));
                } else if name.starts_with("previews/") {
                    let Content::Copy(p) = content else { unreachable!() };
                    let to = dir.join("vendor").join(name).to_string_lossy().into_owned();
                    let text = read(p);
                    if name.ends_with(".svg") && text.lines().next().is_some_and(|l| l.contains("www.w3.org")) {
                        // the scan reads the SVG namespace URL on the first line as a host name
                        let text = text.replacen('\n', "<!-- no-personal: allow (the SVG namespace) -->\n", 1);
                        mirror.push((to, Content::Text(text)));
                    } else {
                        mirror.push((to, Content::Copy(p.clone())));
                    }
                }
            }
        }
        let names = ["app.js"].into_iter().chain(crate::wasm::PAGE.iter().map(|(n, _)| *n));
        for name in names {
            mirror.push((
                dir.join(name).to_string_lossy().into_owned(),
                Content::Copy(r.join("docs/unschmuckify").join(name)),
            ));
        }
        files.extend(mirror);
    }
    let mut stale = vec![];
    for (rel, content) in &files {
        let path = r.join(rel);
        let want = match content {
            Content::Text(t) => t.as_bytes().to_vec(),
            Content::Copy(src) => std::fs::read(src).unwrap(),
        };
        if std::fs::read(&path).ok().as_deref() != Some(&want[..]) {
            stale.push(rel.clone());
            if !check {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &want).unwrap();
            }
        }
    }
    let prev_dir = r.join("docs/unschmuckify/previews");
    if let Ok(rd) = std::fs::read_dir(&prev_dir) {
        for e in rd.flatten() {
            let rel = format!("docs/unschmuckify/previews/{}", e.file_name().to_string_lossy());
            if !files.iter().any(|(p, _)| *p == rel) {
                stale.push(format!("{rel} (not built from a fixture)"));
                if !check {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
    let page = match &files.iter().find(|(p, _)| p == "docs/unschmuckify/index.html").unwrap().1 {
        Content::Text(t) => t.clone(),
        Content::Copy(_) => unreachable!(),
    };
    let (la, lb, a, b) = page_checks(&page, "docs/unschmuckify/index.html");
    let mut bad = vec![];
    if let Some(fm) = foremain {
        let path = fm.join(FOREMAIN_PAGE).to_string_lossy().into_owned();
        if let Some((_, Content::Text(t))) = files.iter().find(|(p, _)| *p == path) {
            let (fa, fb, a, b) = page_checks(t, FOREMAIN_PAGE);
            for (line, out, what) in [(&fa, &a, "check"), (&fb, &b, "check-page")] {
                if !format!("{line} ").contains(" PASS ") {
                    bad.push(format!("{what} fails on foremAIn's page:\n{out}"));
                }
            }
            println!("{fa}");
            println!("{fb}");
        }
    }
    if !format!("{la} ").contains(" PASS ") {
        bad.push(format!("check fails on the page:\n{a}"));
    }
    if !format!("{lb} ").contains(" PASS ") {
        bad.push(format!("check-page fails on the page:\n{b}"));
    }
    for c in re(r##"(?:src|href)="([^"#]+)""##).finditer(&page) {
        let rf = c.str(1);
        if rf.starts_with("https://") || rf.starts_with("http://") || rf.starts_with("mailto:") {
            let ok = [
                "https://github.com/dfarrel1/foremain-lite",
                "https://dfarrel1.github.io/foremain-lite",
                "https://news.ycombinator.com/item?id=",
            ]
            .iter()
            .any(|p| rf.starts_with(p));
            if !ok {
                bad.push(format!("external reference not allowed: {rf}"));
            }
        } else if !r.join("docs/unschmuckify").join(rf).exists() {
            bad.push(format!("missing file: {rf}"));
        }
    }
    for (name, _) in crate::wasm::PAGE {
        if !r.join("docs/unschmuckify").join(name).exists() {
            bad.push(format!("missing file: {name} (run unschmuckify-dev wasm)"));
        }
    }
    println!("{la}");
    println!("{lb}");
    if check && !stale.is_empty() {
        println!("out of date (run unschmuckify-dev site build): {}", stale.join(", "));
    } else if !stale.is_empty() {
        println!("wrote: {}", stale.join(", "));
    }
    for x in &bad {
        println!("FAIL {x}");
    }
    let ok = bad.is_empty() && !(check && !stale.is_empty());
    println!("RESULT: {}", if ok { "PASS" } else { "FAIL" });
    i32::from(!ok)
}
