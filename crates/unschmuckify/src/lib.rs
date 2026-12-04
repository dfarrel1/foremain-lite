//! The unschmuckify checkers: one crate, six commands, the same rules data for the native binary and the .wasm.
//! Each checker is a cargo feature, so a skill's .wasm can carry only the checkers it runs.

#[cfg(feature = "check-code")]
pub mod code;
#[cfg(feature = "check-code")]
pub mod code_eng;
pub mod common;
pub mod data;
#[cfg(feature = "check-design")]
pub mod design;
#[cfg(feature = "check-doc")]
pub mod doc;
#[cfg(feature = "check-generated")]
pub mod generated;
pub mod host;
#[cfg(any(feature = "check", feature = "check-doc", feature = "check-page"))]
pub mod html;
#[cfg(feature = "check-page")]
pub mod page;
#[cfg(feature = "check-code")]
pub mod pyast;
pub mod pyre;
pub mod pystr;
#[cfg(target_arch = "wasm32")]
pub mod wasm;
#[cfg(feature = "check")]
pub mod writing;

use host::{Host, Out};

/// The checkers this build carries.
pub const CHECKERS: &[&str] = &[
    #[cfg(feature = "check")]
    "check",
    #[cfg(feature = "check-doc")]
    "check-doc",
    #[cfg(feature = "check-page")]
    "check-page",
    #[cfg(feature = "check-code")]
    "check-code",
    #[cfg(feature = "check-design")]
    "check-design",
    #[cfg(feature = "check-generated")]
    "check-generated",
];

/// Every checker name, built in or not.
pub const ALL_CHECKERS: [&str; 6] =
    ["check", "check-doc", "check-page", "check-code", "check-design", "check-generated"];

/// Run one checker with its command-line arguments; returns (stdout, exit status).
pub fn run(checker: &str, args: &[String], host: &mut dyn Host) -> (String, i32) {
    let mut out = Out::default();
    let _ = (&args, &host);
    let code = match checker {
        #[cfg(feature = "check")]
        "check" => writing::main(args, host, &mut out),
        #[cfg(feature = "check-doc")]
        "check-doc" => doc::main(args, host, &mut out),
        #[cfg(feature = "check-design")]
        "check-design" => design::main(args, host, &mut out),
        #[cfg(feature = "check-generated")]
        "check-generated" => generated::main(args, host, &mut out),
        #[cfg(feature = "check-page")]
        "check-page" => page::main(args, host, &mut out),
        #[cfg(feature = "check-code")]
        "check-code" => code::main(args, host, &mut out),
        _ => {
            out.line(&format!("unschmuckify: this build has no checker {checker:?}; it has: {}", CHECKERS.join(", ")));
            2
        }
    };
    (out.buf, code)
}
