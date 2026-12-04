//! Shared helpers for the ports of the Python checker tests. Fixtures stay where the skills keep them.
#![allow(dead_code)]

use std::collections::HashMap;
use unschmuckify::host::FsHost;

pub fn skills() -> String {
    format!("{}/../../skills", env!("CARGO_MANIFEST_DIR"))
}

pub fn skill(name: &str) -> String {
    format!("{}/{name}", skills())
}

pub fn read(path: &str) -> String {
    unschmuckify::pystr::decode(&std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}")))
}

pub fn list(dir: &str) -> Vec<String> {
    let mut v: Vec<String> =
        std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// Run a checker as its command line would: (stdout, exit status).
pub fn run(checker: &str, args: &[&str], stdin: Option<&str>, env: &[(&str, &str)]) -> (String, i32) {
    let mut e: HashMap<String, String> = HashMap::new();
    for (k, v) in env {
        e.insert(k.to_string(), v.to_string());
    }
    let mut h = FsHost { stdin: Some(stdin.unwrap_or("").to_string()), env: Some(e) };
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    unschmuckify::run(checker, &args, &mut h)
}

pub fn host() -> FsHost {
    FsHost { stdin: Some(String::new()), env: Some(HashMap::new()) }
}

/// Every `.md` file under a directory.
pub fn md_files(dir: &str) -> Vec<String> {
    let mut out = vec![];
    let mut stack = vec![dir.to_string()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path().to_string_lossy().into_owned();
            if e.path().is_dir() {
                stack.push(p);
            } else if p.ends_with(".md") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// `re.findall(r"^### ([a-z-]+)...\*\(([^)]*)\)\*", text, re.M)` as a map.
pub fn entries(text: &str, pattern: &str) -> HashMap<String, String> {
    let re = unschmuckify::pyre::re_f(pattern, "m");
    re.finditer(text).iter().map(|c| (c.str(1).to_string(), c.str(2).to_string())).collect()
}

pub fn tmpdir(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("unschmuckify-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_string_lossy().into_owned()
}
