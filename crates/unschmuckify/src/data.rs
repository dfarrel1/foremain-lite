//! The rules data: one TOML file per checker under data/, compiled in. These files are the source of truth
//! for every pattern, severity, threshold and fix hint; see the crate README for how to add a rule.

use crate::pyre::{re_f, Rx};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

#[cfg(any(feature = "check", feature = "check-doc", feature = "check-page"))]
pub const HTML_JSON: &str = include_str!("../data/html.json");
#[cfg(feature = "check")]
pub const WORDS_TSV: &str = include_str!("../data/words.tsv");
#[cfg(feature = "check")]
pub const KNOWN_TSV: &str = include_str!("../data/known-terms.tsv");

fn source(name: &str) -> &'static str {
    match name {
        #[cfg(feature = "check")]
        "check" => include_str!("../data/check.toml"),
        #[cfg(feature = "check-doc")]
        "check-doc" => include_str!("../data/check-doc.toml"),
        #[cfg(feature = "check-design")]
        "check-design" => include_str!("../data/check-design.toml"),
        #[cfg(feature = "check-generated")]
        "check-generated" => include_str!("../data/check-generated.toml"),
        #[cfg(feature = "check-page")]
        "check-page" => include_str!("../data/check-page.toml"),
        #[cfg(feature = "check-code")]
        "check-code" => include_str!("../data/check-code.toml"),
        _ => "",
    }
}

/// The parsed data of one checker.
pub fn checker(name: &str) -> &'static Value {
    static CACHE: OnceLock<std::sync::Mutex<HashMap<String, &'static Value>>> = OnceLock::new();
    let m = CACHE.get_or_init(Default::default);
    let mut m = m.lock().unwrap();
    if let Some(v) = m.get(name) {
        return v;
    }
    let v: Value = basic_toml::from_str(source(name)).unwrap_or_else(|e| panic!("data/{name}.toml: {e}"));
    let v: &'static Value = Box::leak(Box::new(v));
    m.insert(name.to_string(), v);
    v
}

#[cfg(any(feature = "check", feature = "check-doc", feature = "check-page"))]
pub fn html_tables() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(HTML_JSON).expect("html.json"))
}

/// The --help text.
pub fn doc(name: &str) -> &'static str {
    checker(name)["help"].as_str().unwrap_or("")
}

/// The [[rule]] entries, in file order.
pub fn rules(name: &str) -> &'static [Value] {
    checker(name)["rule"].as_array().map(|a| a.as_slice()).unwrap_or(&[])
}

/// A rule's field (id, severity, threshold, hint, pattern), or "".
pub fn field<'a>(rule: &'a Value, key: &str) -> &'a str {
    rule[key].as_str().unwrap_or("")
}

/// The fix hint of a rule id.
pub fn hint(name: &str, rid: &str) -> &'static str {
    rules(name).iter().find(|r| field(r, "id") == rid).map(|r| field(r, "hint")).unwrap_or("")
}

/// A named regex from [regex.NAME].
pub fn rx(name: &str, var: &str) -> &'static Rx {
    let v = &checker(name)["regex"][var];
    pattern(v).unwrap_or_else(|| panic!("data/{name}.toml has no [regex.{var}]"))
}

/// A {pattern, flags} table as a compiled regex.
pub fn pattern(v: &Value) -> Option<&'static Rx> {
    let p = v.get("pattern")?.as_str()?;
    let f = v.get("flags").and_then(|f| f.as_str()).unwrap_or("");
    Some(re_f(p, f))
}

/// A value from [settings].
pub fn konst(name: &str, var: &str) -> &'static Value {
    &checker(name)["settings"][var]
}

/// A number from [thresholds].
pub fn threshold(name: &str, var: &str) -> f64 {
    checker(name)["thresholds"][var].as_f64().unwrap_or(0.0)
}

/// A tag list from [html]: skip, block, void.
pub fn html_set(name: &str, key: &str) -> Vec<&'static str> {
    strs(&checker(name)["html"][key])
}

pub fn strs(v: &'static Value) -> Vec<&'static str> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default()
}

pub fn s(v: &'static Value) -> &'static str {
    v.as_str().unwrap_or("")
}
