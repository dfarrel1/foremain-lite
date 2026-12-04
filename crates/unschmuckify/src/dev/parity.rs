//! Parity: each skill's shipped scripts/unschmuckify.wasm.gz, run through node and scripts/run.mjs, must print
//! the same bytes and exit with the same status as the native checkers, on every fixture, corpus sample and
//! skill Markdown file, with the flags (--list, --strict, --all, -h, none) and UNSCHMUCKIFY=off.

use crate::{root, SKILLS};
use std::collections::HashMap;
use std::path::Path;
use std::process::{Command, Stdio};
use unschmuckify::host::FsHost;

struct Case {
    env: Vec<(&'static str, String)>,
    stdin: Option<String>,
    args: Vec<String>,
}

fn case(args: &[&str]) -> Case {
    Case { env: vec![], stdin: None, args: args.iter().map(|s| s.to_string()).collect() }
}

fn files(dir: &Path, pred: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out = vec![];
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let rel = p.strip_prefix(root()).unwrap().to_string_lossy().into_owned();
                if pred(&rel) {
                    out.push(rel);
                }
            }
        }
    }
    out.sort();
    out
}

fn cases(checker: &str) -> Vec<Case> {
    let r = root();
    let sk = r.join("skills");
    let unsch = |p: &str| p.contains("unschmuckify");
    let mut md = files(&sk, &|p| unsch(p) && p.ends_with(".md"));
    md.push("README.md".into());
    let html = files(&sk, &|p| unsch(p) && (p.ends_with(".html") || p.ends_with(".htm")));
    let svg = files(&sk, &|p| unsch(p) && p.ends_with(".svg"));
    let mut v: Vec<Case> = vec![];
    let common = |v: &mut Vec<Case>, sample: &str| {
        v.push(case(&[]));
        v.push(case(&["-h"]));
        v.push(case(&["--list"]));
        let mut off = case(&[sample]);
        off.env.push(("UNSCHMUCKIFY", "off".into()));
        v.push(off);
        let mut on = case(&[sample]);
        on.env.push(("UNSCHMUCKIFY", "on".into()));
        v.push(on);
        v.push(case(&["--strict", sample]));
        v.push(case(&["--all", sample]));
        v.push(case(&["/nonexistent/file.md"]));
    };
    match checker {
        "check" => {
            let corpus = std::fs::read_to_string(sk.join("unschmuckify-writing/scripts/tests/corpus.tsv")).unwrap();
            for line in corpus.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
                let mut c = case(&["-"]);
                c.stdin = Some(format!("{}\n", line.splitn(3, '\t').nth(2).unwrap_or("")));
                v.push(c);
            }
            for f in md.iter().chain(html.iter()) {
                v.push(case(&[f]));
            }
            let mut all = vec!["--all"];
            all.extend(md.iter().map(|s| s.as_str()));
            v.push(case(&all));
            common(&mut v, "skills/unschmuckify-writing/references/catalog.md");
        }
        "check-doc" | "check-design" => {
            for f in md.iter().chain(html.iter()) {
                v.push(case(&[f]));
            }
            for f in &md {
                let mut c = case(&["-"]);
                c.stdin = Some(std::fs::read_to_string(r.join(f)).unwrap());
                v.push(c);
            }
            common(&mut v, "skills/unschmuckify-documents/scripts/tests/doc-fixtures/demo_before.md");
        }
        "check-page" => {
            for f in html.iter().chain(svg.iter()) {
                v.push(case(&[f]));
                v.push(case(&["--all", f]));
            }
            v.push(case(&["notes.txt"]));
            v.push(case(&["--bogus", "x.html"]));
            common(&mut v, "skills/unschmuckify-ui/scripts/tests/page-fixtures/demo_before.html");
        }
        "check-code" => {
            let fx = "skills/unschmuckify-code/scripts/tests/code-fixtures";
            for f in files(&r.join(fx), &|_| true) {
                v.push(case(&[&f]));
            }
            v.push(case(&[fx]));
            v.push(case(&["--all", fx]));
            for f in files(&r.join("crates/unschmuckify"), &|p| {
                p.ends_with(".rs") || p.ends_with(".mjs") || p.ends_with(".yml")
            }) {
                v.push(case(&[&f]));
            }
            v.push(case(&["docs/unschmuckify"]));
            v.push(case(&[".github"]));
            common(&mut v, "skills/unschmuckify-code/scripts/tests/code-fixtures/demo_before.py");
        }
        "check-generated" => {
            let fx = "skills/unschmuckify-generated/scripts/tests/fixtures";
            let index = std::fs::read_to_string(r.join(fx).join("index.tsv")).unwrap();
            for line in index.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
                let f: Vec<&str> = line.split('\t').collect();
                let path = format!("{fx}/{}", f[0]);
                if f[2] == "-" {
                    v.push(case(&["--kind", f[1], &path]));
                } else {
                    v.push(case(&["--kind", f[1], "--diff-lines", f[2], &path]));
                }
            }
            for f in files(&r.join(fx), &|p| p.ends_with(".md")) {
                v.push(case(&[&f]));
                v.push(case(&["--no-prose", &f]));
                let mut c = case(&[&f]);
                c.env.push(("DIFF_LINES", "5".into()));
                v.push(c);
            }
            for f in &md {
                v.push(case(&[f]));
            }
            v.push(case(&["--kind", "bogus", "x.md"]));
            v.push(case(&["--diff-lines", "x", "x.md"]));
            let demo = std::fs::read_to_string(r.join(fx).join("demo_before_pr.md")).unwrap();
            for k in ["pr", "commit", "changelog", "release", "status"] {
                let mut c = case(&[&format!("--kind={k}"), "-"]);
                c.stdin = Some(demo.clone());
                v.push(c);
            }
            common(&mut v, &format!("{fx}/demo_before_pr.md"));
        }
        _ => {}
    }
    v
}

fn native(checker: &str, c: &Case) -> (String, i32) {
    let env: HashMap<String, String> = c.env.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    let mut h = FsHost { stdin: Some(c.stdin.clone().unwrap_or_default()), env: Some(env) };
    unschmuckify::run(checker, &c.args, &mut h)
}

fn wasm(skill: &str, checker: &str, c: &Case) -> (String, i32) {
    let runner = format!("skills/{skill}/scripts/run.mjs");
    let mut cmd = Command::new("node");
    cmd.current_dir(root()).arg(&runner).arg(checker).args(&c.args);
    cmd.env_remove("UNSCHMUCKIFY").env_remove("DIFF_LINES").env_remove("UNSCHMUCKIFY_WASM");
    for (k, v) in &c.env {
        cmd.env(k, v);
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().expect("node");
    {
        use std::io::Write;
        let mut si = child.stdin.take().unwrap();
        let _ = si.write_all(c.stdin.clone().unwrap_or_default().as_bytes());
    }
    let o = child.wait_with_output().expect("node");
    (String::from_utf8_lossy(&o.stdout).into_owned(), o.status.code().unwrap_or(-1))
}

pub fn main(_args: &[&str]) -> i32 {
    std::env::set_current_dir(root()).unwrap();
    let (mut total, mut same) = (0, 0);
    for (skill, checkers, _) in SKILLS {
        for checker in checkers.iter() {
            let cs = cases(checker);
            let mut ok = 0;
            for c in &cs {
                let a = native(checker, c);
                let b = wasm(skill, checker, c);
                if a == b {
                    ok += 1;
                } else {
                    println!(
                        "DIFF {skill} {checker} {:?} env {:?}: native exit {} wasm exit {}",
                        c.args, c.env, a.1, b.1
                    );
                    for (x, y) in a.0.lines().zip(b.0.lines()).filter(|(x, y)| x != y).take(3) {
                        println!("  native: {x}\n  wasm:   {y}");
                    }
                }
            }
            println!("{skill}: {checker} {ok} of {} identical", cs.len());
            total += cs.len();
            same += ok;
        }
    }
    println!("parity: {same} of {total} identical (native against each skill's .wasm.gz through node)");
    i32::from(same != total)
}
