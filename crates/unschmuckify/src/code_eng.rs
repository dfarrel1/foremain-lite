//! check-code's engineering-defect rules: weakened tests, sleeps and retries in tests, silent fallbacks,
//! unpinned versions, hardcoded paths, platform assumptions, always-OK checks, copied blocks.
//! Pattern lists (GNU_ONLY, SKIP_C, SLEEP_C, HOME_PATH ...) come from the rules data.

use crate::code::{
    check_decorators, handler_label, is_log_call, line_of, outside_quotes, shell_cmd, FileHits, HitFn, BROAD,
};
use crate::data::{konst, pattern, rx, s as js, strs};
use crate::host::Host;
use crate::pyast::{self, name, start, unparse, unparse_assert, walk, Lines, N};
use crate::pyre::{re, re_i, Rx};
use crate::pystr::{
    abspath, basename, char_len, chars_from, dirname, head, join, lstrip, lstrip_chars, splitlines, strip, strip_chars,
};
use rustpython_parser::ast::{self, Constant, Expr, Stmt};
use std::collections::{HashMap, HashSet};

const C: &str = "check-code";
const FAIL: &str = "FAIL";
const WARN: &str = "WARN";

fn health() -> &'static str {
    js(konst(C, "HEALTH_PATH"))
}
fn unpinned_ref() -> &'static str {
    js(konst(C, "UNPINNED_REF"))
}

pub fn prod_default(value: &str) -> bool {
    if re_i(r"(?<![a-z])prod(?:uction)?(?![a-z])").is_match(value) {
        return true;
    }
    match re_i(r"[a-z][\w+.-]*://(?:[^@/\s]*@)?(\[[^\]]+\]|[^:/?#\s]+)").matches(strip(value)) {
        Some(c) => rx(C, "LOCAL_HOST").matches(c.str(1)).is_none(),
        None => false,
    }
}

fn fallback_sev(value: &str) -> &'static str {
    if prod_default(value) {
        FAIL
    } else {
        WARN
    }
}

fn is_test_path(path: &str, cwd: &str) -> bool {
    let base = basename(path).to_lowercase();
    if re(r"(?:^|__|_|-)test_[\w.-]*\.\w+$|_test\.\w+$|[._-](?:test|spec)\.\w+$|(?:^|__|-)test-[\w.-]*\.sh$|^test\.sh$")
        .is_match(&base)
    {
        return true;
    }
    let parent = basename(&dirname(&abspath(path, cwd))).to_lowercase();
    ["tests", "test", "__tests__", "spec"].contains(&parent.as_str())
        && !base.starts_with("conftest")
        && !base.starts_with("__init__")
        && [".py", ".js", ".ts", ".tsx", ".jsx", ".mjs", ".go", ".rs", ".sh", ".rb", ".java", ".kt"]
            .iter()
            .any(|e| base.ends_with(e))
}

fn code_part<'a>(raw: &'a str, lang: &str) -> &'a str {
    if ["py", "sh", "yaml", "docker", "req", "pyproject", "cargo", "config"].contains(&lang) {
        if lstrip(raw).starts_with('#') {
            return "";
        }
        return re(r"\s#(?![!{])").split(raw)[0];
    }
    let s = lstrip(raw);
    if s.starts_with("//") || s.starts_with("/*") || s.starts_with('*') {
        return "";
    }
    match re(r"\s//").search(raw) {
        Some(m) if outside_quotes(&raw[..m.start]) => &raw[..m.start],
        _ => raw,
    }
}

pub(crate) fn check_portable(text: &str, lang: &str, hit: &mut HitFn) {
    let home = rx(C, "HOME_PATH");
    for (i, raw) in splitlines(text).into_iter().enumerate() {
        let code = code_part(raw, lang);
        for c in home.finditer(code) {
            hit(i + 1, FAIL, "hardcoded-path", c.str(0));
        }
    }
}

// --- Python

fn const_truthy(e: &Expr) -> bool {
    match e {
        Expr::Constant(c) => match &c.value {
            Constant::Str(_) | Constant::None => false,
            Constant::Bool(b) => *b,
            Constant::Int(i) => i.to_string() != "0",
            Constant::Float(f) => *f != 0.0,
            Constant::Complex { real, imag } => *real != 0.0 || *imag != 0.0,
            Constant::Bytes(b) => !b.is_empty(),
            Constant::Tuple(t) => !t.is_empty(),
            Constant::Ellipsis => true,
        },
        _ => false,
    }
}

fn empty_or_literal(v: &Expr) -> bool {
    match v {
        Expr::Constant(c) => !matches!(c.value, Constant::None),
        Expr::List(l) => l.elts.is_empty(),
        Expr::Tuple(t) => t.elts.is_empty(),
        Expr::Set(s) => s.elts.is_empty(),
        Expr::Dict(d) => d.keys.is_empty(),
        Expr::Call(c) => match &*c.func {
            Expr::Name(n) if ["dict", "list", "set", "tuple"].contains(&n.id.as_str()) => {
                c.args.is_empty() && c.keywords.is_empty()
            }
            _ => false,
        },
        Expr::Name(n) => re(r"(?:DEFAULT|FALLBACK)\w*$|default\w*$|fallback\w*$").matches(n.id.as_str()).is_some(),
        _ => false,
    }
}

fn uses(body: &[Stmt], nm: &str) -> bool {
    body.iter().any(|s| walk(N::Stmt(s)).iter().any(|n| matches!(n, N::Expr(Expr::Name(x)) if x.id.as_str() == nm)))
}

fn env_key(call: &ast::ExprCall) -> Option<&str> {
    let Expr::Attribute(f) = &*call.func else { return None };
    if !(f.attr.as_str() == "getenv" || (f.attr.as_str() == "get" && name(&f.value) == Some("environ"))) {
        return None;
    }
    call.args.first().and_then(pyast::const_str)
}

/// Python `str()` of a constant, for f-strings.
fn str_const(c: &Constant) -> String {
    match c {
        Constant::Str(s) => s.clone(),
        other => pyast::repr_const(other),
    }
}

fn num_value(c: &Constant) -> Option<f64> {
    match c {
        Constant::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Constant::Int(i) => i.to_string().parse().ok(),
        Constant::Float(f) => Some(*f),
        _ => None,
    }
}

fn literalish(v: &Expr) -> bool {
    match v {
        Expr::Constant(_) => true,
        Expr::List(l) => l.elts.iter().all(literalish),
        Expr::Tuple(t) => t.elts.iter().all(literalish),
        Expr::Set(s) => s.elts.iter().all(literalish),
        Expr::Dict(d) => d.keys.iter().all(|k| k.as_ref().is_none_or(literalish)) && d.values.iter().all(literalish),
        Expr::Attribute(a) => re(r"HTTP_200|OK$").matches(a.attr.as_str()).is_some(),
        Expr::Call(c) => {
            name(&c.func).is_some_and(|n| {
                [
                    "jsonify",
                    "JSONResponse",
                    "Response",
                    "PlainTextResponse",
                    "HttpResponse",
                    "JsonResponse",
                    "make_response",
                    "dict",
                ]
                .contains(&n)
            }) && c.args.iter().all(literalish)
                && c.keywords.iter().all(|k| literalish(&k.value))
        }
        _ => false,
    }
}

fn is_health(s: &str) -> bool {
    re(&format!(r"\A(?:{}/?)\Z", health())).is_match(s)
}

pub(crate) fn check_python_eng(path: &str, text: &str, tree: &[Stmt], cwd: &str, hit: &mut HitFn) {
    let li = Lines::new(text);
    let ln = |off: usize| li.line(off);
    let test = is_test_path(path, cwd);
    let keyname = rx(C, "KEYNAME");
    for node in walk(N::Module(tree)) {
        match node {
            N::Stmt(Stmt::ClassDef(c)) => check_decorators(text, &c.decorator_list, c.name.as_str(), &li, hit),
            N::Stmt(s @ Stmt::Assert(a)) => {
                let t = &*a.test;
                if const_truthy(t) {
                    hit(ln(start(s)), WARN, "test-weakening", head(&format!("assert {}", unparse(text, t)), 40));
                } else if let Expr::BoolOp(b) = t {
                    if matches!(b.op, ast::BoolOp::Or) && b.values.iter().any(const_truthy) {
                        hit(ln(start(s)), WARN, "test-weakening", head(&unparse_assert(text, a), 50));
                    }
                }
            }
            N::Expr(e @ Expr::Call(c)) => {
                let fname = name(&c.func).unwrap_or("");
                let line = ln(start(e));
                if let Some(key) = env_key(c) {
                    if keyname.is_match(&key.to_uppercase()) && c.args.len() >= 2 {
                        if let Some(v) = pyast::const_str(&c.args[1]) {
                            if !strip(v).is_empty() {
                                hit(line, fallback_sev(v), "silent-fallback", head(&unparse(text, e), 60));
                            }
                        }
                    }
                }
                if test && fname == "sleep" {
                    let zero = matches!(c.args.first(), Some(Expr::Constant(k)) if num_value(&k.value) == Some(0.0));
                    if !zero {
                        hit(line, WARN, "sleep-in-test", head(&unparse(text, e), 40));
                    }
                }
                if test && ["approx", "isclose", "allclose", "assert_allclose"].contains(&fname) {
                    for k in &c.keywords {
                        let arg = k.arg.as_deref().unwrap_or("");
                        if arg == "rel" || arg == "rtol" {
                            if let Expr::Constant(kc) = &k.value {
                                if num_value(&kc.value).is_some_and(|v| v >= 0.1) {
                                    hit(
                                        line,
                                        WARN,
                                        "test-weakening",
                                        &format!("{fname}(..., {arg}={})", str_const(&kc.value)),
                                    );
                                }
                            }
                        }
                    }
                }
                if test && (fname == "assertAlmostEqual" || fname == "assertNotAlmostEqual") {
                    for k in &c.keywords {
                        if k.arg.as_deref() == Some("places") {
                            if let Expr::Constant(kc) = &k.value {
                                if num_value(&kc.value).is_some_and(|v| v == 0.0 || v == 1.0) {
                                    hit(
                                        line,
                                        WARN,
                                        "test-weakening",
                                        &format!("{fname}(..., places={})", str_const(&kc.value)),
                                    );
                                }
                            }
                        }
                    }
                }
            }
            N::Expr(e @ Expr::BoolOp(b)) if matches!(b.op, ast::BoolOp::Or) && b.values.len() == 2 => {
                if let (Expr::Call(a), Some(v)) = (&b.values[0], pyast::const_str(&b.values[1])) {
                    if let Some(key) = env_key(a) {
                        if keyname.is_match(&key.to_uppercase()) && !strip(v).is_empty() {
                            hit(ln(start(e)), fallback_sev(v), "silent-fallback", head(&unparse(text, e), 60));
                        }
                    }
                }
            }
            N::Handler(h) => {
                let (names, label) = handler_label(&h.type_);
                let broad = h.type_.is_none() || names.iter().any(|n| n.as_deref().is_some_and(|n| BROAD.contains(&n)));
                let body: Vec<&Stmt> = h
                    .body
                    .iter()
                    .filter(|s| !matches!(s, Stmt::Expr(x) if matches!(&*x.value, Expr::Constant(_))))
                    .collect();
                if broad && !body.is_empty() {
                    if let Stmt::Return(r) = body[body.len() - 1] {
                        if let Some(v) = r.value.as_deref() {
                            if empty_or_literal(v) && body[..body.len() - 1].iter().all(|s| is_log_call(s)) {
                                hit(
                                    ln(start(body[body.len() - 1])),
                                    FAIL,
                                    "silent-fallback",
                                    head(&format!("{label} return {}", unparse(text, v)), 60),
                                );
                            }
                        }
                    }
                }
            }
            N::Stmt(s @ (Stmt::For(_) | Stmt::While(_))) => {
                let body = match s {
                    Stmt::For(f) => &f.body,
                    Stmt::While(w) => &w.body,
                    _ => unreachable!(),
                };
                check_retry_loop(ln(start(s)), body, test, hit);
            }
            N::Stmt(s @ Stmt::If(i)) => {
                let Expr::Compare(cmp) = &*i.test else { continue };
                let healthy = cmp.comparators.iter().any(|c| pyast::const_str(c).is_some_and(is_health));
                if healthy && i.body.len() == 1 {
                    if let Stmt::Return(r) = &i.body[0] {
                        if let Some(v) = r.value.as_deref().filter(|v| literalish(v)) {
                            let p = cmp
                                .comparators
                                .iter()
                                .find_map(|c| if let Expr::Constant(k) = c { Some(str_const(&k.value)) } else { None })
                                .unwrap_or_default();
                            hit(
                                ln(start(s)),
                                WARN,
                                "always-ok-check",
                                head(&format!("{p}: returns {}", unparse(text, v)), 60),
                            );
                        }
                    }
                }
            }
            N::Stmt(s @ (Stmt::FunctionDef(_) | Stmt::AsyncFunctionDef(_))) => {
                let (fname, body, decos) = match s {
                    Stmt::FunctionDef(f) => (f.name.as_str(), &f.body, &f.decorator_list),
                    Stmt::AsyncFunctionDef(f) => (f.name.as_str(), &f.body, &f.decorator_list),
                    _ => unreachable!(),
                };
                if test && fname.starts_with("test") {
                    for st in body {
                        if let Stmt::Expr(x) = st {
                            if let Expr::Call(c) = &*x.value {
                                let fnm = name(&c.func);
                                let pytest_skip = fnm == Some("skip")
                                    && matches!(&*c.func, Expr::Attribute(a) if name(&a.value) == Some("pytest"));
                                if fnm == Some("skipTest") || pytest_skip {
                                    hit(ln(start(st)), FAIL, "test-weakening", head(&unparse(text, &x.value), 40));
                                }
                            }
                        }
                    }
                }
                check_health_handler(text, ln(start(s)), body, decos, hit);
            }
            _ => {}
        }
    }
}

fn check_retry_loop(line: usize, body: &[Stmt], test: bool, hit: &mut HitFn) {
    for st in body {
        let Stmt::Try(tr) = st else { continue };
        for h in &tr.handlers {
            let ast::ExceptHandler::ExceptHandler(h) = h;
            let raises = h.body.iter().any(|s| walk(N::Stmt(s)).iter().any(|n| matches!(n, N::Stmt(Stmt::Raise(_)))));
            if raises {
                continue;
            }
            if test {
                hit(line, WARN, "retry-masking", "a loop that retries on an exception, in a test");
                return;
            }
            let exits = tr
                .body
                .iter()
                .chain(tr.orelse.iter())
                .any(|s| walk(N::Stmt(s)).iter().any(|n| matches!(n, N::Stmt(Stmt::Break(_) | Stmt::Return(_)))));
            let logged = h.body.iter().any(is_log_call);
            let used = h.name.as_ref().is_some_and(|n| !n.as_str().is_empty() && uses(&h.body, n.as_str()));
            if exits && !logged && !used {
                hit(line, WARN, "retry-masking", "retry loop that drops the cause of each failure");
                return;
            }
        }
    }
}

fn check_health_handler(text: &str, line: usize, body: &[Stmt], decos: &[Expr], hit: &mut HitFn) {
    for d in decos {
        let Expr::Call(c) = d else { continue };
        let Some(p) = c.args.first().and_then(pyast::const_str) else { continue };
        if !is_health(p) {
            continue;
        }
        let b: Vec<&Stmt> =
            body.iter().filter(|s| !matches!(s, Stmt::Expr(x) if matches!(&*x.value, Expr::Constant(_)))).collect();
        if b.len() == 1 {
            if let Stmt::Return(r) = b[0] {
                if let Some(v) = r.value.as_deref().filter(|v| literalish(v)) {
                    hit(line, WARN, "always-ok-check", head(&format!("{p}: returns {}", unparse(text, v)), 60));
                }
            }
        }
    }
}

// --- other languages, by pattern

/// Byte index just past the parenthesis group that opens at byte i, looking at most 2000 characters.
fn balanced(text: &str, i: usize) -> Option<usize> {
    let mut depth = 0i64;
    for (j, c) in text[i..].char_indices().take(2000) {
        if c == '(' {
            depth += 1;
        } else if c == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(i + j + 1);
            }
        }
    }
    None
}

fn collapse(s: &str) -> String {
    re(r"\s+").sub(" ", s, 0)
}

fn patterns(var: &str) -> Vec<(&'static Rx, &'static str)> {
    crate::data::checker(C)[var]
        .as_array()
        .map(|a| a.iter().filter_map(|x| Some((pattern(x)?, x["label"].as_str().unwrap_or("")))).collect())
        .unwrap_or_default()
}

pub(crate) fn check_patterns_eng(path: &str, text: &str, lang: &str, cwd: &str, hit: &mut HitFn) {
    let lines = splitlines(text);
    let test = is_test_path(path, cwd);
    let keyname = rx(C, "KEYNAME");
    if lang == "c" {
        let (skip_c, sleep_c) = (rx(C, "SKIP_C"), rx(C, "SLEEP_C"));
        for (i, raw) in lines.iter().enumerate() {
            let n = i + 1;
            let code = code_part(raw, lang);
            if strip(code).is_empty() {
                continue;
            }
            if let Some(m) = re(r#"\b(?:it|test|describe)\.only\(|(?<![\w.])f(?:it|describe)\(\s*['"`]"#).search(code) {
                if outside_quotes(&code[..m.start]) {
                    hit(n, WARN, "silenced-test", crate::pystr::rstrip_chars(m.text, "'\"` "));
                }
            }
            if let Some(m) = skip_c.search(code) {
                if outside_quotes(&code[..m.start]) {
                    let bare_call = re(r#"\b(?:t\.Skip\w*|test\.skip)\(\s*(?:\)|['"`][^'"`]*['"`]\s*\))"#)
                        .is_match(code)
                        && !re(r#"\btest\.skip\(\s*['"`][^'"`]*['"`]\s*,"#).is_match(code);
                    let prev = (0..i).rev().map(|k| strip(lines[k])).find(|s| !s.is_empty()).unwrap_or("");
                    if !(bare_call
                        && (re(r"(?:\}\s*)?(?:if|else)\b").matches(prev).is_some() || re(r"\bif\b").is_match(code)))
                    {
                        hit(n, FAIL, "test-weakening", m.text);
                    }
                }
            }
            if re(
                r"\bassert!?\(\s*true\s*\)|\bassert\.ok\(\s*true\s*\)|\bexpect\(\s*true\s*\)\.to(?:Be|Equal)\(\s*true",
            )
            .is_match(code)
            {
                hit(n, WARN, "test-weakening", head(strip(code), 40));
            }
            if test {
                if let Some(m) = sleep_c.search(code) {
                    hit(n, WARN, "sleep-in-test", &format!("{}...", m.text));
                }
            }
            if let Some(m) = re(r"\bjest\.retryTimes\(|\bthis\.retries\(\s*[1-9]|\bretries\s*:\s*[1-9]").search(code) {
                if test
                    || basename(path).to_lowercase().contains("config")
                    || m.text.contains("jest")
                    || m.text.contains("this")
                {
                    hit(n, WARN, "retry-masking", m.text);
                }
            }
            for c in re(r#"process\.env(?:\.([A-Z][A-Z0-9_]*)|\[\s*['"]([A-Z][A-Z0-9_]*)['"]\s*\])\s*(?:\|\||\?\?)\s*(['"`])([^'"`]+)\3"#).finditer(code) {
                let k = c.get(1).or_else(|| c.get(2)).map(|m| m.text).unwrap_or("");
                if keyname.is_match(k) {
                    hit(n, fallback_sev(c.str(4)), "silent-fallback", c.str(0));
                }
            }
            if let Some(c) =
                re(r#"env::var\(\s*"([A-Z][A-Z0-9_]*)"\s*\)\s*\.unwrap_or(?:_else)?\((?:[^"\n]*"([^"\n]*)")?"#)
                    .captures(code)
            {
                if keyname.is_match(c.str(1)) {
                    hit(n, fallback_sev(c.get(2).map(|m| m.text).unwrap_or("")), "silent-fallback", head(c.str(0), 60));
                }
            }
        }
        let lit =
            r#"(?:\[\s*\]|\{\s*\}|\(\s*\{\s*\}\s*\)|['"`][^'"`\n]*['"`]|-?\d+(?:\.\d+)?|true|false|null|undefined)"#;
        for c in re(&format!(r"\bcatch\s*(?:\(\s*\w*(?:\s*:\s*\w+)?\s*\))?\s*\{{\s*return\s+{lit}\s*;?\s*\}}"))
            .finditer(text)
        {
            hit(line_of(text, c.m0().start), FAIL, "silent-fallback", head(&collapse(c.str(0)), 60));
        }
        for c in re(r#"\.catch\(\s*(?:\(\s*\w*\s*\)|\w+)\s*=>\s*(?:\[\s*\]|\(\s*\{\s*\}\s*\)|-?\d+|['"`][^'"`\n]*['"`]|true|false)\s*\)"#).finditer(text) {
            hit(line_of(text, c.m0().start), FAIL, "silent-fallback", head(&collapse(c.str(0)), 60));
        }
        for c in re(r#"if\s+err\s*!=\s*nil\s*\{\s*return\s+(?:""|0|false|\[\]\w+\{\}|\w+\{\})\s*,\s*nil\s*\}"#)
            .finditer(text)
        {
            hit(line_of(text, c.m0().start), FAIL, "silent-fallback", head(&collapse(c.str(0)), 60));
        }
        for c in re(r"\bexpect\(").finditer(text) {
            let m = c.m0();
            let before = &text[..m.start];
            let nb = before.chars().count();
            let back: String = before.chars().skip(nb.saturating_sub(9)).collect();
            let back = crate::pystr::rstrip(&back);
            if back.ends_with("function") || back.ends_with("def") || back.ends_with("fn") {
                continue;
            }
            let Some(end) = balanced(text, m.end - 1) else { continue };
            let after = lstrip(chars_from(text, end, 40));
            if !(after.starts_with('.') || after.starts_with(')') || after.starts_with(',') || after.starts_with('?')) {
                hit(
                    line_of(text, m.start),
                    WARN,
                    "test-weakening",
                    &format!("{} (no matcher)", head(&collapse(&text[m.start..end]), 40)),
                );
            }
        }
        let hw = strs(konst(C, "HANDLER_WORDS"));
        let route = format!(
            r#"(?:\.(?:get|route|all|use|head)|\bHandleFunc|\bHandle|\bGET|\bhandle)\(\s*['"`]{}/?['"`]\s*,"#,
            health()
        );
        for c in re(&route).finditer(text) {
            let m = c.m0();
            let Some(st) = text[..m.end].rfind('(') else { continue };
            let Some(end) = balanced(text, st) else { continue };
            let handler = &text[m.end..end - 1];
            let rest = re(r#"(['"`])(?:\\.|(?!\1).)*\1|\b\d+\b"#).sub(" ", handler, 0);
            let left: HashSet<&str> =
                re(r"[A-Za-z_]\w*").find_strs(&rest).into_iter().filter(|w| !hw.contains(w)).collect();
            if left.is_empty() && re(r"200|StatusOK|ok|OK|send|json|Write|NoContent").is_match(handler) {
                hit(line_of(text, m.start), WARN, "always-ok-check", head(&collapse(&text[m.start..end]), 60));
            }
        }
    }
    if lang == "sh" {
        let platform = rx(C, "PLATFORM_CHECK").is_match(text);
        let gnu = patterns("gnu_only");
        let curl = rx(C, "CURL_SH");
        for (i, raw) in lines.iter().enumerate() {
            let n = i + 1;
            let code = code_part(raw, lang);
            if strip(code).is_empty() {
                continue;
            }
            if !platform {
                for (r, label) in &gnu {
                    if r.is_match(code) {
                        hit(n, WARN, "env-assumption", label);
                        break;
                    }
                }
            }
            if test && re(r"\s*sleep\s+[\d.]+").matches(code).is_some() {
                hit(n, WARN, "sleep-in-test", head(strip(code), 40));
            }
            for c in re(r"\$\{([A-Z][A-Z0-9_]*):?-([^}]+)\}").finditer(code) {
                let g2 = c.str(2);
                if keyname.is_match(c.str(1)) && strip(g2) != "\"\"" && strip(g2) != "''" {
                    hit(n, fallback_sev(strip_chars(g2, "\"'")), "silent-fallback", c.str(0));
                }
            }
            if let Some(c) = curl.captures(code) {
                if !re(r"/v?\d+\.\d+|[0-9a-f]{40}").is_match(c.str(1)) {
                    hit(n, WARN, "unpinned-version", c.str(0));
                }
            }
            if re(r"\buntil\b[^;\n]*;\s*do\s+sleep\b").is_match(code) {
                hit(n, WARN, "retry-masking", head(strip(code), 50));
            }
            if re(r"\s*(?:for \w+ in (?:\{\d+\.\.\d+\}|\$\(seq [^)]*\)|(?:\d+\s+)+\d+)|while true)\s*;\s*do\b")
                .matches(code)
                .is_some()
            {
                let mut block: Vec<&str> = vec![];
                for l in lines.iter().take((n + 10).min(lines.len())).skip(n) {
                    block.push(l);
                    if re(r"\s*done\b").matches(l).is_some() {
                        break;
                    }
                }
                let b = block.join("\n");
                if re(r"\bbreak\b").is_match(&b)
                    && re(r"\bsleep\b").is_match(&b)
                    && !re(r"\becho\b|\bprintf\b|\blog\w*\b|>&2").is_match(&b)
                {
                    hit(n, WARN, "retry-masking", head(strip(code), 50));
                }
            }
        }
    }
}

// --- configuration, CI and dependency files

fn indent_of(s: &str) -> usize {
    char_len(s) - char_len(lstrip(s))
}

fn step_block(lines: &[&str], i: usize) -> String {
    let ind = indent_of(lines[i]) as isize;
    let mut st = i;
    for k in (0..=i).rev() {
        let s = lines[k];
        let ik = indent_of(s) as isize;
        if re(r"\s*-\s").matches(s).is_some() && ik < ind {
            st = k;
            break;
        }
        if !strip(s).is_empty() && ik < ind - 2 && re(r"\s*-\s").matches(s).is_none() {
            st = k;
            break;
        }
    }
    let sind = indent_of(lines[st]);
    let mut end = lines.len();
    for (k, s) in lines.iter().enumerate().skip(st + 1) {
        if !strip(s).is_empty() && indent_of(s) <= sind {
            end = k;
            break;
        }
    }
    lines[st..end].join("\n")
}

fn testy() -> &'static Rx {
    rx(C, "TESTY")
}

pub(crate) fn check_config(path: &str, text: &str, lang: &str, cwd: &str, host: &dyn Host, hit: &mut HitFn) {
    let lines = splitlines(text);
    let benign = strs(konst(C, "BENIGN"));
    let curl = rx(C, "CURL_SH");
    let ur = unpinned_ref();
    if lang == "yaml" {
        for (i, raw) in lines.iter().enumerate() {
            let n = i + 1;
            let code = code_part(raw, lang);
            if strip(code).is_empty() {
                continue;
            }
            if re(r"^\s*continue-on-error\s*:\s*true\b").is_match(code) {
                let block = step_block(&lines, i);
                if testy().is_match(&re(r"continue-on-error").sub("", &block, 0)) {
                    hit(n, FAIL, "test-weakening", "continue-on-error: true on a test or check step");
                } else {
                    hit(n, WARN, "always-ok-check", "continue-on-error: true: this step cannot fail the job");
                }
            }
            for c in re(r#"\|\|\s*(?:true|:|exit 0)(?=\s*(?:$|;|\)|&&|\||["']))"#).finditer(code) {
                let seg = &code[..c.m0().start];
                let arg = if re(r"\s*-?\s*run\s*:").matches(code).is_some() {
                    seg.split_once(':').map(|x| x.1).unwrap_or(seg)
                } else {
                    seg
                };
                let cmd = shell_cmd(arg);
                if testy().is_match(seg) {
                    hit(n, FAIL, "test-weakening", &format!("{cmd} ... || true"));
                } else if !cmd.is_empty() && !benign.contains(&cmd.as_str()) {
                    hit(n, WARN, "always-ok-check", &format!("{cmd} ... || true: this command cannot fail the step"));
                }
            }
            if re(r"--reruns\b|--retries\s+[1-9]|--retry\s+[1-9]|\bpytest-rerunfailures\b").is_match(code)
                && testy().is_match(code)
            {
                hit(n, WARN, "retry-masking", head(strip(code), 50));
            }
            if let Some(m) = re(r#"\bpytest\b.*?(?:-k\s+['"]?not\b|--deselect\b)"#).search(code) {
                hit(n, WARN, "test-weakening", head(m.text, 50));
            }
            let shown = || head(lstrip_chars(strip(code), "- "), 60).to_string();
            if re(&format!(r##"\s*-?\s*uses\s*:\s*['"]?([^\s'"#@]+)@{ur}\b"##)).matches(code).is_some() {
                hit(n, FAIL, "unpinned-version", &shown());
            }
            if re(r##"\s*-?\s*(?:uses\s*:\s*['"]?docker://|image\s*:\s*['"]?)([^\s'"#]+?):latest\b"##)
                .matches(code)
                .is_some()
            {
                hit(n, FAIL, "unpinned-version", &shown());
            }
            if let Some(c) = curl.captures(code) {
                if !re(r"/v?\d+\.\d+|[0-9a-f]{40}").is_match(c.str(1)) {
                    hit(n, WARN, "unpinned-version", c.str(0));
                }
            }
            if re(r"\bsleep\s+\d").is_match(code) && testy().is_match(code) {
                hit(n, WARN, "sleep-in-test", head(strip(code), 40));
            }
        }
    } else if lang == "docker" {
        let mut stages: HashSet<String> = HashSet::new();
        for (i, raw) in lines.iter().enumerate() {
            let n = i + 1;
            let code = code_part(raw, lang);
            if let Some(c) = re_i(r"\s*FROM\s+(?:--\S+\s+)*(\S+)(?:\s+AS\s+(\S+))?").matches(code) {
                let img = c.str(1);
                if let Some(a) = c.get(2) {
                    stages.insert(a.text.to_lowercase());
                }
                if stages.contains(&img.to_lowercase())
                    || img == "scratch"
                    || img.starts_with('$')
                    || img.contains("@sha256:")
                {
                    continue;
                }
                let last = img.rsplit('/').next().unwrap_or(img);
                let tag = last.split_once(':').map(|x| x.1).unwrap_or("");
                if tag == "latest" {
                    hit(n, FAIL, "unpinned-version", &format!("FROM {img}"));
                } else if tag.is_empty() {
                    hit(n, FAIL, "unpinned-version", &format!("FROM {img} (no tag means :latest)"));
                }
                continue;
            }
            if let Some(c) = curl.captures(code) {
                if !re(r"/v?\d+\.\d+|[0-9a-f]{40}").is_match(c.str(1)) {
                    hit(n, WARN, "unpinned-version", c.str(0));
                }
            }
            if let Some(c) = re(r"\bpip3?\s+install\s+((?:[^&|;\n\\])+)").captures(code) {
                let pkgs: Vec<&str> = c
                    .str(1)
                    .split(crate::pystr::is_space)
                    .filter(|p| !p.is_empty())
                    .filter(|p| {
                        !(p.starts_with('-') || p.starts_with('.') || p.starts_with('/') || p.starts_with('$'))
                            && !p.contains("==")
                            && !(p.ends_with(".txt") || p.ends_with(".whl") || p.ends_with(".tar.gz"))
                    })
                    .collect();
                if !pkgs.is_empty() && !re(r"\s-r\s").is_match(c.str(0)) {
                    hit(n, WARN, "unpinned-version", &format!("pip install {} (no ==)", head(&pkgs.join(" "), 40)));
                }
            }
        }
    } else if lang == "req" {
        for (i, raw) in lines.iter().enumerate() {
            let n = i + 1;
            let code = strip(code_part(raw, lang));
            if code.is_empty()
                || (code.starts_with('-') && !(code.starts_with("-e ") || code.starts_with("--editable")))
            {
                continue;
            }
            let spec = strip(code.split(';').next().unwrap_or(""));
            if let Some(c) = re(r"git\+\S+?(?:@([\w./-]+))?(?:#|$)").captures(spec) {
                let r = c.get(1).map(|m| m.text);
                if r.is_none_or(|r| r.is_empty() || re(&format!(r"\A(?:{ur})\Z")).is_match(r)) {
                    hit(n, FAIL, "unpinned-version", head(spec, 60));
                }
                continue;
            }
            if re(r"[A-Za-z0-9]").matches(spec).is_some()
                && !spec.contains("===")
                && !spec.contains("==")
                && !spec.contains('@')
            {
                hit(n, WARN, "unpinned-version", &format!("{} (no ==)", head(spec, 60)));
            }
        }
    } else if lang == "pyproject" || lang == "cargo" {
        let pat = format!(
            r#"^\s*["']?[\w.-]+["']?\s*=\s*["']\*["']|\bversion\s*=\s*["']\*["']|\bbranch\s*=\s*["']{ur}["']|["'][\w.\[\],-]+\s*\*["']"#
        );
        for (i, raw) in lines.iter().enumerate() {
            let code = code_part(raw, lang);
            if re(&pat).is_match(code) {
                hit(i + 1, FAIL, "unpinned-version", head(strip(code), 60));
            }
        }
    } else if lang == "npm" {
        let data: serde_json::Value =
            serde_json::from_str(text).unwrap_or(serde_json::Value::Object(Default::default()));
        let dir = dirname(&abspath(path, cwd));
        let lock = ["package-lock.json", "yarn.lock", "pnpm-lock.yaml", "npm-shrinkwrap.json", "bun.lockb"]
            .iter()
            .any(|f| host.exists(&join(&dir, f)));
        for sect in ["dependencies", "devDependencies", "optionalDependencies"] {
            let Some(deps) = data.as_object().and_then(|o| o.get(sect)).and_then(|d| d.as_object()) else { continue };
            for (nm, ver) in deps {
                let Some(ver) = ver.as_str() else { continue };
                let needle = format!("\"{nm}\"");
                let n = lines.iter().position(|l| l.contains(&needle) && l.contains(':')).map(|i| i + 1).unwrap_or(1);
                let v = strip(ver);
                let bad = ["*", "latest", "", "x", "next"].contains(&v)
                    || re(&format!(r"#(?:{ur})$")).is_match(v)
                    || (re(r"(?:github:|git\+|git://|https://github\.com/)").matches(v).is_some() && !v.contains('#'));
                if bad {
                    hit(n, FAIL, "unpinned-version", &format!("\"{nm}\": \"{v}\""));
                } else if sect == "devDependencies" && !lock && re(r"[\^~>]").matches(v).is_some() {
                    hit(n, WARN, "unpinned-version", &format!("\"{nm}\": \"{v}\" with no lockfile"));
                }
            }
        }
    }
}

// --- copied-and-diverged

fn norm_line(raw: &str) -> Option<String> {
    let s = strip(raw);
    if s.is_empty()
        || s.starts_with('#')
        || s.starts_with("//")
        || s.starts_with("/*")
        || s.starts_with('*')
        || s.starts_with("--")
    {
        return None;
    }
    let s = re(r#""(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|`[^`]*`"#).sub("S", s, 0);
    let s = re(r"(?<![\w.])\d+(?:\.\d+)?\b").sub("0", &s, 0);
    Some(re(r"\s+").sub(" ", &s, 0))
}

pub(crate) fn check_duplicates(texts: &[(String, &'static str, String)], files: &mut [FileHits]) {
    let window = konst(C, "DUP_WINDOW").as_u64().unwrap_or(8) as usize;
    let trivial = rx(C, "TRIVIAL");
    let mut seen: HashMap<Vec<String>, (usize, usize, usize)> = HashMap::new();
    let mut reported: HashMap<(usize, usize, i64), usize> = HashMap::new();
    let mut whole: HashSet<&str> = HashSet::new();
    for (fi, (path, lang, text)) in texts.iter().enumerate() {
        if !["py", "c", "sh"].contains(lang) || whole.contains(text.as_str()) {
            continue;
        }
        whole.insert(text);
        let norm: Vec<(usize, String)> =
            splitlines(text).into_iter().enumerate().filter_map(|(i, r)| norm_line(r).map(|s| (i + 1, s))).collect();
        if norm.len() < window {
            continue;
        }
        for k in 0..=(norm.len() - window) {
            let win = &norm[k..k + window];
            let body: Vec<String> = win.iter().map(|(_, s)| s.clone()).collect();
            let solid = body.iter().filter(|s| trivial.matches(s).is_none() && char_len(s) > 6).count();
            if solid < 6 || body.iter().map(|s| char_len(s)).sum::<usize>() < 120 {
                continue;
            }
            let Some(&(p1, k1, line1)) = seen.get(&body) else {
                seen.insert(body, (fi, k, win[0].0));
                continue;
            };
            if p1 == fi && k < k1 + window {
                continue;
            }
            let diag = (fi, p1, k as i64 - k1 as i64);
            if let Some(&r) = reported.get(&diag) {
                if k as i64 - r as i64 <= 1 {
                    reported.insert(diag, k);
                    continue;
                }
            }
            reported.insert(diag, k);
            let where_ = if p1 == fi {
                format!("line {line1}")
            } else {
                let p1s = &texts[p1].0;
                let tail = if basename(p1s) != basename(path) {
                    basename(p1s).to_string()
                } else {
                    join(basename(&dirname(p1s)), basename(p1s))
                };
                let tl = char_len(&tail);
                let tail: String = tail.chars().skip(tl.saturating_sub(40)).collect();
                format!("{tail}:{line1}")
            };
            files[fi].hit(win[0].0, WARN, "copied-and-diverged", &format!("{window}+ lines as {where_}"));
        }
    }
}
