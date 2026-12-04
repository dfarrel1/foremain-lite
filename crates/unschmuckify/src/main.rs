//! `unschmuckify <checker> [args]`, or called as one of the six checker names (argv[0] dispatch:
//! `ln -s unschmuckify check-doc`).

use std::io::Write;
use unschmuckify::host::FsHost;
use unschmuckify::{pystr, run, ALL_CHECKERS, CHECKERS};

fn main() {
    let mut argv: Vec<String> = std::env::args().collect();
    let prog = argv.first().map(|a| pystr::basename(a).to_string()).unwrap_or_default();
    let checker = if ALL_CHECKERS.contains(&prog.as_str()) {
        prog
    } else if argv.len() > 1 && ALL_CHECKERS.contains(&argv[1].as_str()) {
        argv.remove(1)
    } else {
        println!("usage: unschmuckify <{}> [args]", CHECKERS.join("|"));
        println!("  or call it by a checker's name: ln -s unschmuckify check-doc");
        std::process::exit(2);
    };
    let (out, code) = run(&checker, &argv[1..], &mut FsHost::default());
    let mut so = std::io::stdout().lock();
    let _ = so.write_all(out.as_bytes());
    let _ = so.flush();
    std::process::exit(code);
}
