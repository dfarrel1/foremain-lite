//! `unschmuckify-dev`: the commands that build and check what ships, with no Python.
//!
//!   unschmuckify-dev wasm [--check]        build each skill's scripts/unschmuckify.wasm.gz (and the page's), copy run.mjs
//!   unschmuckify-dev site build|check [--foremain DIR]   build docs/unschmuckify/ from the skills, or check it is
//!                                          current and passes; with --foremain, foremAIn's page in DIR too
//!   unschmuckify-dev parity                every skill's shipped .wasm.gz (through node) against the native checkers
//!   unschmuckify-dev trigger-test [--model sonnet] [--runs 1]   which skill a model picks per task (needs claude)
//!
//! Run from anywhere in the repository; paths are found from this crate's location.

mod dirhost;
mod parity;
mod site;
mod trigger;
mod wasm;

use std::path::PathBuf;

/// The repository root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repository root")
}

/// The skills that ship a checker: (folder, checkers, cargo features).
pub const SKILLS: [(&str, &[&str], &str); 6] = [
    ("unschmuckify-writing", &["check"], "check"),
    ("unschmuckify-documents", &["check-doc"], "check-doc"),
    ("unschmuckify-ui", &["check-page"], "check-page"),
    ("unschmuckify-code", &["check-code"], "check-code"),
    ("unschmuckify-systems", &["check-design"], "check-design"),
    ("unschmuckify-generated", &["check-generated"], "check-generated"),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let code = match a.as_slice() {
        ["wasm", rest @ ..] => wasm::main(rest),
        ["site", "build"] => site::main(false, None),
        ["site", "check"] => site::main(true, None),
        ["site", "build", "--foremain", dir] => site::main(false, Some(std::path::Path::new(dir))),
        ["site", "check", "--foremain", dir] => site::main(true, Some(std::path::Path::new(dir))),
        ["parity", rest @ ..] => parity::main(rest),
        ["trigger-test", rest @ ..] => trigger::main(rest),
        _ => {
            println!("usage: unschmuckify-dev wasm [--check] | site build|check [--foremain DIR] | parity | trigger-test [--model M] [--runs N]");
            2
        }
    };
    std::process::exit(code);
}
