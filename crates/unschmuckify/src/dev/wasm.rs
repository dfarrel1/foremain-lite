//! Build each skill's scripts/unschmuckify.wasm.gz with only the checkers that skill runs, and the page's two.

use crate::{root, SKILLS};
use std::io::Write;
use std::path::Path;
use std::process::Command;

/// The page loads the text checkers first and the code checker only when its tab is opened.
pub const PAGE: [(&str, &str); 2] =
    [("unschmuckify-text.wasm.gz", "check-generated"), ("unschmuckify-code.wasm.gz", "check-code")];

fn build(features: &str) -> Result<Vec<u8>, String> {
    let r = root();
    let st = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .current_dir(&r)
        .args(["rustc", "-p", "unschmuckify", "--lib", "--locked", "--target", "wasm32-unknown-unknown"])
        .args(["--profile", "release-wasm", "--crate-type", "cdylib", "--no-default-features", "--features", features])
        .status()
        .map_err(|e| format!("cargo: {e}"))?;
    if !st.success() {
        return Err(format!("cargo failed for features {features}"));
    }
    std::fs::read(r.join("target/wasm32-unknown-unknown/release-wasm/unschmuckify.wasm")).map_err(|e| e.to_string())
}

pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut e = flate2::GzBuilder::new().mtime(0).write(Vec::new(), flate2::Compression::best());
    e.write_all(bytes).unwrap();
    e.finish().unwrap()
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

pub fn main(args: &[&str]) -> i32 {
    let r = root();
    let runner = std::fs::read(r.join("crates/unschmuckify/wasm/run.mjs")).expect("run.mjs");
    if args.contains(&"--check") {
        let mut bad = vec![];
        for (skill, _, _) in SKILLS {
            let s = r.join("skills").join(skill).join("scripts");
            if std::fs::read(s.join("run.mjs")).ok().as_deref() != Some(&runner[..]) {
                bad.push(format!("skills/{skill}/scripts/run.mjs differs from crates/unschmuckify/wasm/run.mjs"));
            }
            if !s.join("unschmuckify.wasm.gz").exists() {
                bad.push(format!("skills/{skill}/scripts/unschmuckify.wasm.gz is missing"));
            }
        }
        for (name, _) in PAGE {
            if !r.join("docs/unschmuckify").join(name).exists() {
                bad.push(format!("docs/unschmuckify/{name} is missing"));
            }
        }
        for b in &bad {
            println!("FAIL {b}");
        }
        println!("wasm: {}", if bad.is_empty() { "PASS" } else { "FAIL (run unschmuckify-dev wasm)" });
        return i32::from(!bad.is_empty());
    }
    let mut rows = vec![];
    for (skill, _, features) in SKILLS {
        let w = match build(features) {
            Ok(w) => w,
            Err(e) => {
                println!("wasm: {e}");
                return 1;
            }
        };
        let gz = gzip(&w);
        let s = r.join("skills").join(skill).join("scripts");
        write(&s.join("unschmuckify.wasm.gz"), &gz);
        write(&s.join("run.mjs"), &runner);
        rows.push((format!("skills/{skill}/scripts/unschmuckify.wasm.gz"), w.len(), gz.len()));
    }
    for (name, features) in PAGE {
        let w = build(features).unwrap_or_else(|e| panic!("{e}"));
        let gz = gzip(&w);
        write(&r.join("docs/unschmuckify").join(name), &gz);
        rows.push((format!("docs/unschmuckify/{name}"), w.len(), gz.len()));
    }
    for (p, raw, gz) in &rows {
        println!("{p}: {raw} bytes, {gz} gzipped");
    }
    0
}
