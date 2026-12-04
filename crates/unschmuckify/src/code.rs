//! `check-code`: LLM coding habits in source (skills/unschmuckify-code/scripts/check-code).
//! Python is read with a parser (rustpython-parser); other languages by the pattern families in the rules data
//! (C_RULES and the comment regexes), so a new regex family is a data change.

use crate::data::{self, konst, pattern, rx, strs};
use crate::host::{is_off, Entry, Host, Out};
use crate::pyast::{
    self, const_str, docstring, is_const_none, name, repr_const, segment, start, unparse, walk, Lines, N,
};
use crate::pyre::{re, re_i};
use crate::pystr::{
    abspath, basename, dirname, first_upper, head, is_upper, join, lstrip_chars, rstrip, splitext_ext, splitlines,
    strip,
};
use rustpython_parser::ast::{self, Constant, Expr, Stmt};
use std::collections::{HashMap, HashSet};

const C: &str = "check-code";
const FAIL: &str = "FAIL";
const WARN: &str = "WARN";

fn hint(rid: &str) -> String {
    data::hint(C, rid).to_string()
}

pub fn rule_ids() -> Vec<String> {
    let mut v: Vec<String> = data::rules(C).iter().map(|r| data::field(r, "id").to_string()).collect();
    v.sort();
    v
}

fn lang_of(path: &str, head200: &str) -> Option<&'static str> {
    let base = basename(path).to_lowercase();
    let ext = splitext_ext(&base).to_string();
    if strs(konst(C, "LOCKFILES")).contains(&base.as_str()) {
        return None;
    }
    if re(r"(?:^|[_.-])requirements[\w.-]*\.(?:txt|in)$").is_match(&base) {
        return Some("req");
    }
    for (name, kind) in [("pyproject.toml", "pyproject"), ("cargo.toml", "cargo"), ("package.json", "npm")] {
        if base == name
            || base.ends_with(&format!("_{name}"))
            || base.ends_with(&format!(".{name}"))
            || base.ends_with(&format!("-{name}"))
        {
            return Some(kind);
        }
    }
    if base == "dockerfile"
        || base == "containerfile"
        || base.starts_with("dockerfile.")
        || base.ends_with(".dockerfile")
    {
        return Some("docker");
    }
    if ext == ".yml" || ext == ".yaml" {
        return Some("yaml");
    }
    if strs(konst(C, "CONFIG_EXT")).contains(&ext.as_str()) || base.starts_with(".env") {
        return Some("config");
    }
    if let Some(l) = konst(C, "LANG").get(ext.as_str()).and_then(|v| v.as_str()) {
        return Some(l);
    }
    if ext.is_empty() && head200.starts_with("#!") {
        let first = splitlines(head200).first().copied().unwrap_or("");
        if first.contains("python") {
            return Some("py");
        }
        if re(r"\b(?:ba|z|da)?sh\b").is_match(first) {
            return Some("sh");
        }
        if first.contains("node") {
            return Some("c");
        }
    }
    None
}

fn generated(path: &str, text: &str) -> bool {
    if basename(path).contains(".min.")
        || path.ends_with("_pb2.py")
        || path.ends_with(".pb.go")
        || path.ends_with("_generated.go")
    {
        return true;
    }
    let first5 = splitlines(text).into_iter().take(5).collect::<Vec<_>>().join("\n");
    re(r"Code generated|DO NOT EDIT|@generated").is_match(&first5)
}

pub fn collect(args: &[String], host: &dyn Host) -> Vec<(String, String)> {
    let skip = strs(konst(C, "SKIP_DIRS"));
    let mut files = vec![];
    fn walk_dir(host: &dyn Host, a: &str, root: &str, skip: &[&str], files: &mut Vec<(String, String)>) {
        let mut dirs: Vec<String> = vec![];
        let mut names: Vec<String> = vec![];
        for e in host.list_dir(root) {
            match e {
                Entry::Dir(d) => dirs.push(d),
                Entry::File(f) => names.push(f),
            }
        }
        names.sort();
        for n in names {
            files.push((a.to_string(), join(root, &n)));
        }
        let mut dirs: Vec<String> =
            dirs.into_iter().filter(|d| !skip.contains(&d.as_str()) && !d.ends_with(".egg-info")).collect();
        dirs.sort();
        for d in dirs {
            walk_dir(host, a, &join(root, &d), skip, files);
        }
    }
    for a in args {
        if host.is_dir(a) {
            walk_dir(host, a, a, &skip, &mut files);
        } else {
            files.push((a.clone(), a.clone()));
        }
    }
    files
}

// ---------------------------------------------------------------- comments

/// (line, body, code before the comment)
type Comment = (usize, String, String);

fn words(s: &str) -> Vec<String> {
    let mut out = vec![];
    for w in re(r"[A-Za-z][A-Za-z0-9]*").find_strs(s) {
        for part in re(r"[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])").find_strs(w) {
            out.push(part.to_lowercase());
        }
    }
    out
}

fn stem(w: &str) -> String {
    if w.chars().count() > 3 && w.ends_with('s') {
        w[..w.len() - 1].to_string()
    } else {
        w.to_string()
    }
}

fn comments_py(text: &str) -> Vec<Comment> {
    let lines = splitlines(text);
    match pyast::comments(text) {
        Some(cs) => cs
            .into_iter()
            .map(|(line, col, s)| {
                let code = lines.get(line - 1).map(|l| head(l, col)).unwrap_or("");
                (line, strip(&s[1..]).to_string(), strip(code).to_string())
            })
            .collect(),
        None => comments_regex(text, "sh"),
    }
}

pub(crate) fn outside_quotes(prefix: &str) -> bool {
    prefix.matches('"').count() % 2 == 0
        && prefix.matches('\'').count() % 2 == 0
        && prefix.matches('`').count() % 2 == 0
}

fn comments_regex(text: &str, lang: &str) -> Vec<Comment> {
    let mut out = vec![];
    let mut block = false;
    for (i, raw) in splitlines(text).into_iter().enumerate() {
        let n = i + 1;
        if lang == "sh" {
            if n == 1 && raw.starts_with("#!") {
                continue;
            }
            for c in re(r"(?:^|(?<=\s))#").finditer(raw) {
                let m = c.m0();
                let pre = &raw[..m.start];
                if outside_quotes(pre) && !rstrip(pre).ends_with('$') {
                    out.push((n, strip(&raw[m.end..]).to_string(), strip(pre).to_string()));
                    break;
                }
            }
            continue;
        }
        if block {
            let mut body = strip(lstrip_chars(strip(raw), "*")).to_string();
            if raw.contains("*/") {
                block = false;
                body = strip(body.split("*/").next().unwrap_or("")).to_string();
            }
            out.push((n, body, String::new()));
            continue;
        }
        for c in re(r"//+|/\*").finditer(raw) {
            let m = c.m0();
            let pre = &raw[..m.start];
            if !outside_quotes(pre) || pre.ends_with(':') {
                continue;
            }
            let mut body = &raw[m.end..];
            if m.text == "/*" {
                if body.contains("*/") {
                    body = body.split("*/").next().unwrap_or("");
                } else {
                    block = true;
                }
            }
            out.push((n, strip(lstrip_chars(strip(body), "*!/")).to_string(), strip(pre).to_string()));
            break;
        }
    }
    out
}

fn next_code_line(lines: &[&str], line: usize, comment_lines: &HashSet<usize>) -> String {
    for (i, l) in lines.iter().enumerate().skip(line) {
        let s = strip(l);
        if !s.is_empty() && !comment_lines.contains(&(i + 1)) {
            return s.to_string();
        }
    }
    String::new()
}

pub(crate) type HitFn<'a> = dyn FnMut(usize, &'static str, &str, &str) + 'a;

fn check_comments(comments: &[Comment], lines: &[&str], hit: &mut HitFn) {
    let whole: HashSet<usize> = comments.iter().filter(|c| c.2.is_empty()).map(|c| c.0).collect();
    let (apology, session, vcs, placeholder, filler) =
        (rx(C, "APOLOGY"), rx(C, "SESSION"), rx(C, "VCS"), rx(C, "PLACEHOLDER"), rx(C, "FILLER"));
    let (narrate, codeish) = (rx(C, "NARRATE_VERB"), rx(C, "CODEISH"));
    let stop = strs(konst(C, "STOP"));
    let mut run: Vec<usize> = vec![];
    let flush_run = |run: &[usize], hit: &mut HitFn| {
        if run.len() >= 3 {
            hit(run[0], WARN, "dead-flag", &format!("{} commented-out code lines", run.len()));
        }
    };
    for (ln, body, code) in comments {
        let ln = *ln;
        if body.is_empty() {
            continue;
        }
        if let Some(m) = apology.search(body) {
            hit(ln, FAIL, "apology-comment", m.text);
        }
        if let Some(m) = session.search(body) {
            hit(ln, WARN, "session-comment", m.text);
        }
        if vcs.is_match(body) {
            hit(ln, WARN, "vcs-comment", head(body, 60));
        }
        if let Some(m) = placeholder.search(body) {
            hit(ln, FAIL, "placeholder", m.text);
        } else if re(r"\A(?:pass|\.\.\.|return(?: None)?|\{\s*\})\Z").is_match(code)
            && re_i(r"\b(?:placeholder|stub|todo|implement\w*|fill in)\b").is_match(body)
        {
            hit(ln, FAIL, "placeholder", &format!("{code}  # {}", head(body, 40)));
        }
        if let Some(m) = filler.search(body) {
            hit(ln, WARN, "filler-docstring", m.text);
        }
        if code.is_empty() {
            let nxt = next_code_line(lines, ln, &whole);
            let cw: Vec<String> = words(body).iter().map(|w| stem(w)).collect();
            let content: Vec<&String> = cw.iter().filter(|w| !stop.contains(&w.as_str())).collect();
            let nw: HashSet<String> = words(&nxt).iter().map(|w| stem(w)).collect();
            if (2..=7).contains(&cw.len())
                && !nxt.is_empty()
                && !re_i(r"\b(?:because|so that|since|why|unless|otherwise)\b").is_match(body)
            {
                let verb = narrate.matches(body).is_some();
                let rest: Vec<&String> = if verb { content.iter().skip(1).copied().collect() } else { content.clone() };
                let shared = rest.iter().filter(|w| nw.contains(w.as_str())).count();
                if (verb && shared > 0 && shared as f64 >= rest.len() as f64 / 2.0)
                    || (!verb && rest.len() >= 3 && shared as f64 >= 0.75 * rest.len() as f64)
                {
                    hit(ln, WARN, "narrating-comment", head(body, 60));
                }
            }
        }
        if code.is_empty()
            && codeish.matches(body).is_some()
            && re(r"^[A-Z][a-z]+ [a-z]+ [a-z]+").matches(body).is_none()
        {
            if run.last() == Some(&(ln.wrapping_sub(1))) && !run.is_empty() {
                run.push(ln);
            } else {
                flush_run(&run, hit);
                run = vec![ln];
            }
        } else {
            flush_run(&run, hit);
            run.clear();
        }
    }
    flush_run(&run, hit);
}

// ---------------------------------------------------------------- Python (ast)

pub(crate) const BROAD: [&str; 2] = ["Exception", "BaseException"];

fn loggers() -> Vec<&'static str> {
    strs(konst(C, "LOGGERS"))
}

pub(crate) fn is_log_call(s: &Stmt) -> bool {
    let Stmt::Expr(e) = s else { return false };
    let Expr::Call(c) = &*e.value else { return false };
    if let Expr::Name(n) = &*c.func {
        if n.id.as_str() == "print" {
            return true;
        }
    }
    let Expr::Attribute(f) = &*c.func else { return false };
    let lg = loggers();
    let vname = name(&f.value);
    vname.is_some_and(|v| lg.contains(&v))
        || (matches!(&*f.value, Expr::Attribute(_)) && vname.is_some_and(|v| lg.contains(&v)))
        || (["exception", "error", "warning", "warn"].contains(&f.attr.as_str())
            && vname.is_some_and(|v| lg.contains(&v) || v == "self"))
}

fn is_abstract_fn(decos: &[Expr]) -> bool {
    decos.iter().any(|d| name(d).is_some_and(|n| ["abstractmethod", "abstractproperty", "overload"].contains(&n)))
}

fn raises_not_impl(s: &Stmt) -> bool {
    if let Stmt::Raise(r) = s {
        if let Some(e) = &r.exc {
            let target = match &**e {
                Expr::Call(c) => &*c.func,
                x => x,
            };
            return name(target) == Some("NotImplementedError");
        }
    }
    false
}

#[derive(Default)]
struct PyIndex {
    bases: HashMap<String, usize>,
    loads: HashSet<String>,
}

fn is_identifier(s: &str) -> bool {
    let mut cs = s.chars();
    match cs.next() {
        Some(c) if c == '_' || c.is_alphabetic() => {}
        _ => return false,
    }
    cs.all(|c| c == '_' || c.is_alphanumeric())
}

impl PyIndex {
    fn add(&mut self, tree: &[Stmt]) {
        for n in walk(N::Module(tree)) {
            match n {
                N::Stmt(Stmt::ClassDef(c)) => {
                    for b in &c.bases {
                        if let Some(nm) = name(b) {
                            *self.bases.entry(nm.to_string()).or_insert(0) += 1;
                        }
                    }
                }
                N::Expr(Expr::Name(x)) if matches!(x.ctx, ast::ExprContext::Load) => {
                    self.loads.insert(x.id.to_string());
                }
                N::Expr(Expr::Attribute(a)) => {
                    self.loads.insert(a.attr.to_string());
                }
                N::Expr(Expr::Constant(c)) => {
                    if let Constant::Str(s) = &c.value {
                        if is_identifier(s) {
                            self.loads.insert(s.clone());
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn is_script(path: &str, text: &str, cwd: &str) -> bool {
    let base = basename(path);
    let parent = basename(&dirname(&abspath(path, cwd))).to_string();
    text.starts_with("#!")
        || text.contains("__main__")
        || ["__main__.py", "cli.py", "main.py", "setup.py", "conftest.py", "manage.py"].contains(&base)
        || base.contains("test_")
        || base.ends_with("_test.py")
        || ["bin", "scripts", "tools", "examples"].contains(&parent.as_str())
}

pub(crate) fn handler_label(t: &Option<Box<Expr>>) -> (Vec<Option<String>>, String) {
    let names: Vec<Option<String>> = match t.as_deref() {
        None => vec![],
        Some(Expr::Tuple(tp)) => tp.elts.iter().map(|e| name(e).map(|s| s.to_string())).collect(),
        Some(e) => vec![name(e).map(|s| s.to_string())],
    };
    let label = if t.is_none() {
        "except:".to_string()
    } else {
        format!(
            "except {}:",
            names.iter().map(|n| n.clone().unwrap_or_else(|| "?".into())).collect::<Vec<_>>().join(", ")
        )
    };
    (names, label)
}

fn contains_raise(body: &[Stmt]) -> bool {
    walk(N::Module(body)).iter().any(|n| matches!(n, N::Stmt(Stmt::Raise(_))))
}

fn falsy_const(c: &Constant) -> bool {
    match c {
        Constant::Bool(b) => !b,
        Constant::None => true,
        Constant::Int(i) => i.to_string() == "0",
        Constant::Float(f) => *f == 0.0,
        Constant::Complex { real, imag } => *real == 0.0 && *imag == 0.0,
        _ => false,
    }
}

fn check_python(path: &str, text: &str, tree: &[Stmt], index: &PyIndex, cwd: &str, hit: &mut HitFn) {
    let lines_v = splitlines(text);
    let li = Lines::new(text);
    let ln = |off: usize| li.line(off);
    let script = is_script(path, text, cwd);
    let test_file = re(r"(?:^|_)test_\w*\.py$|_test\.py$").is_match(basename(path));
    let decor = rx(C, "DECOR");

    for s in tree {
        if let Stmt::Assign(a) = s {
            if a.targets.len() == 1 {
                if let Expr::Name(nm) = &a.targets[0] {
                    if let Expr::Constant(c) = &*a.value {
                        let n = nm.id.as_str();
                        if is_upper(n)
                            && matches!(c.value, Constant::Bool(false) | Constant::None)
                            && !index.loads.contains(n)
                        {
                            hit(ln(start(s)), WARN, "dead-flag", &format!("{n} = {}", repr_const(&c.value)));
                        }
                    }
                }
            }
        }
    }

    for node in walk(N::Module(tree)) {
        match node {
            N::Handler(h) => {
                let t = &h.type_;
                let (names, label) = handler_label(t);
                let broad = t.is_none() || names.iter().any(|n| n.as_deref().is_some_and(|n| BROAD.contains(&n)));
                let body = &h.body;
                let raises = contains_raise(body);
                let empty = body.iter().all(|s| {
                    matches!(s, Stmt::Pass(_) | Stmt::Continue(_))
                        || matches!(s, Stmt::Expr(e) if matches!(&*e.value, Expr::Constant(_)))
                });
                let line = ln(h.range.start().to_usize());
                if broad && empty {
                    let kind = match body.first() {
                        Some(Stmt::Pass(_)) => "pass",
                        Some(Stmt::Continue(_)) => "continue",
                        _ => "...",
                    };
                    hit(line, FAIL, "swallowed-error", &format!("{label} {kind}"));
                } else if t.is_none() && !raises {
                    hit(line, FAIL, "swallowed-error", "bare except: without raise");
                } else if broad && body.iter().all(is_log_call) {
                    hit(line, WARN, "swallowed-error", &format!("{label} only logs"));
                } else if broad
                    && body.len() == 1
                    && matches!(&body[0], Stmt::Return(r) if r.value.as_deref().is_none_or(is_const_none))
                {
                    hit(line, WARN, "swallowed-error", &format!("{label} return None"));
                }
                if body.len() == 2
                    && is_log_call(&body[0])
                    && matches!(&body[1], Stmt::Raise(r) if r.exc.as_deref().is_none_or(|e| matches!(e, Expr::Name(_))))
                {
                    hit(line, WARN, "log-and-rethrow", &format!("{label} log, raise"));
                }
            }
            N::Stmt(s @ (Stmt::If(_) | Stmt::While(_))) => {
                let (test, kw) = match s {
                    Stmt::If(i) => (&*i.test, "if"),
                    Stmt::While(w) => (&*w.test, "while"),
                    _ => unreachable!(),
                };
                if let Expr::Constant(c) = test {
                    if falsy_const(&c.value) {
                        hit(ln(start(s)), FAIL, "dead-flag", &format!("{kw} {}:", repr_const(&c.value)));
                    }
                }
            }
            N::Stmt(s @ Stmt::ClassDef(c)) => {
                let abs = c.bases.iter().any(|b| name(b).is_some_and(|n| n == "ABC" || n == "Protocol"))
                    || c.keywords
                        .iter()
                        .any(|k| k.arg.as_deref() == Some("metaclass") && name(&k.value) == Some("ABCMeta"));
                if abs && index.bases.get(c.name.as_str()).copied().unwrap_or(0) == 1 {
                    hit(ln(start(s)), WARN, "needless-abstraction", &format!("class {}: one subclass", c.name));
                }
                for f in &c.body {
                    let (fname, fbody, decos) = match f {
                        Stmt::FunctionDef(f) => (f.name.as_str(), &f.body, &f.decorator_list),
                        Stmt::AsyncFunctionDef(f) => (f.name.as_str(), &f.body, &f.decorator_list),
                        _ => continue,
                    };
                    if !is_abstract_fn(decos) && !abs && !index.bases.contains_key(c.name.as_str()) {
                        for st in fbody {
                            if raises_not_impl(st) {
                                hit(ln(start(st)), WARN, "placeholder", &format!("{fname}: raise NotImplementedError"));
                            }
                        }
                    }
                }
            }
            N::Stmt(s @ (Stmt::FunctionDef(_) | Stmt::AsyncFunctionDef(_))) => {
                check_function(text, s, &li, test_file, hit)
            }
            N::Expr(e @ Expr::Call(c)) => {
                let Expr::Name(f) = &*c.func else { continue };
                if f.id.as_str() != "print" {
                    continue;
                }
                let first = c.args.first();
                let dbg = match first {
                    Some(a @ Expr::JoinedStr(_)) => segment(text, a).contains("=}"),
                    Some(a) => {
                        const_str(a).is_some_and(|v| re(r"\s*(?:debug|DEBUG|>>>|here\b|XXX)").matches(v).is_some())
                    }
                    None => false,
                };
                if dbg || !script {
                    let seg = segment(text, e);
                    let seg = if seg.is_empty() { "print(" } else { seg };
                    hit(ln(start(e)), WARN, "print-debug", head(seg, 50));
                }
                if let Some(v) = c.args.iter().filter_map(const_str).find(|v| decor.is_match(v)) {
                    hit(ln(start(e)), WARN, "decorated-log", decor.search(v).unwrap().text);
                }
            }
            _ => {}
        }
    }

    for f in tree {
        let (fname, body) = match f {
            Stmt::FunctionDef(f) => (f.name.as_str(), &f.body),
            Stmt::AsyncFunctionDef(f) => (f.name.as_str(), &f.body),
            _ => continue,
        };
        for st in body {
            if raises_not_impl(st) {
                hit(ln(start(st)), FAIL, "placeholder", &format!("{fname}: raise NotImplementedError"));
            }
        }
    }

    let filler = rx(C, "FILLER");
    for node in walk(N::Module(tree)) {
        let body: &[Stmt] = match node {
            N::Module(b) => b,
            N::Stmt(Stmt::FunctionDef(f)) => &f.body,
            N::Stmt(Stmt::AsyncFunctionDef(f)) => &f.body,
            N::Stmt(Stmt::ClassDef(c)) => &c.body,
            _ => continue,
        };
        if let Some(doc) = docstring(body).filter(|d| !d.is_empty()) {
            if let Some(m) = filler.search(doc) {
                let line = body.first().map(|s| ln(start(s))).unwrap_or(1);
                hit(line, WARN, "filler-docstring", m.text);
            }
        }
    }

    check_comments(&comments_py(text), &lines_v, hit);
}

fn constructed(v: &Expr) -> bool {
    match v {
        Expr::List(_)
        | Expr::Dict(_)
        | Expr::Set(_)
        | Expr::Tuple(_)
        | Expr::ListComp(_)
        | Expr::DictComp(_)
        | Expr::SetComp(_)
        | Expr::JoinedStr(_) => true,
        Expr::Constant(c) => !matches!(c.value, Constant::None),
        Expr::Call(c) => match &*c.func {
            Expr::Name(n) => first_upper(n.id.as_str()) || ["dict", "list", "set", "str"].contains(&n.id.as_str()),
            _ => false,
        },
        _ => false,
    }
}

fn none_test(t: &Expr, nm: &str) -> bool {
    match t {
        Expr::BoolOp(b) => b.values.iter().any(|v| none_test(v, nm)),
        Expr::Compare(c) => {
            matches!(&*c.left, Expr::Name(n) if n.id.as_str() == nm) && c.comparators.iter().any(is_const_none)
        }
        _ => false,
    }
}

fn check_function(text: &str, s: &Stmt, li: &Lines, test_file: bool, hit: &mut HitFn) {
    let (fname, args, body, decos) = match s {
        Stmt::FunctionDef(f) => (f.name.as_str(), &*f.args, &f.body, &f.decorator_list),
        Stmt::AsyncFunctionDef(f) => (f.name.as_str(), &*f.args, &f.body, &f.decorator_list),
        _ => return,
    };
    let line = li.line(start(s));
    let params: Vec<&ast::ArgWithDefault> =
        args.posonlyargs.iter().chain(args.args.iter()).chain(args.kwonlyargs.iter()).collect();
    let nones = params.iter().filter(|p| p.default.as_deref().is_some_and(is_const_none)).count();
    if nones >= 5 {
        hit(line, WARN, "over-configuration", &format!("def {fname}: {nones} parameters default to None"));
    }

    let stmts: Vec<&Stmt> =
        body.iter().filter(|s| !matches!(s, Stmt::Expr(e) if matches!(&*e.value, Expr::Constant(_)))).collect();
    let names: Vec<&str> = params.iter().map(|p| p.def.arg.as_str()).filter(|a| *a != "self" && *a != "cls").collect();
    if stmts.len() == 1 && decos.is_empty() {
        if let Stmt::Return(r) = stmts[0] {
            if let Some(Expr::Call(call)) = r.value.as_deref() {
                let argn: Vec<&str> = call
                    .args
                    .iter()
                    .filter_map(|x| if let Expr::Name(n) = x { Some(n.id.as_str()) } else { None })
                    .collect();
                let kwn: Vec<&str> = call
                    .keywords
                    .iter()
                    .filter_map(|k| match (&k.value, &k.arg) {
                        (Expr::Name(n), Some(a)) if a.as_str() == n.id.as_str() => Some(n.id.as_str()),
                        _ => None,
                    })
                    .collect();
                let callee = name(&call.func).unwrap_or("");
                let joined: Vec<&str> = argn.iter().chain(kwn.iter()).copied().collect();
                if !names.is_empty()
                    && argn.len() == call.args.len()
                    && kwn.len() == call.keywords.len()
                    && joined == names
                    && callee != fname.trim_start_matches('_')
                    && args.vararg.is_none()
                    && args.kwarg.is_none()
                {
                    hit(line, WARN, "needless-abstraction", &format!("def {fname}: only forwards to {callee}()"));
                } else if re(r"(?:create|make|build|get|new)_\w+|\w+_factory$").matches(fname).is_some()
                    && first_upper(callee)
                    && matches!(&*call.func, Expr::Name(_))
                    && call.args.is_empty()
                    && call.keywords.is_empty()
                    && names.is_empty()
                {
                    hit(line, WARN, "needless-abstraction", &format!("def {fname}: factory for one class"));
                }
            }
        }
    }

    let all = walk(N::Stmt(s));
    let mut blocks: Vec<&[Stmt]> = vec![body];
    for n in &all {
        match n {
            N::Stmt(Stmt::If(i)) => blocks.push(&i.body),
            N::Stmt(Stmt::For(f)) => blocks.push(&f.body),
            N::Stmt(Stmt::While(w)) => blocks.push(&w.body),
            N::Stmt(Stmt::With(w)) => blocks.push(&w.body),
            _ => {}
        }
    }
    for blk in blocks {
        for pair in blk.windows(2) {
            if let (Stmt::Assign(a), Stmt::If(i)) = (&pair[0], &pair[1]) {
                if a.targets.len() == 1 {
                    if let Expr::Name(t) = &a.targets[0] {
                        if constructed(&a.value) && none_test(&i.test, t.id.as_str()) {
                            hit(
                                li.line(start(&pair[1])),
                                WARN,
                                "defensive-impossible",
                                &format!("{} is None, just after assigning it", t.id),
                            );
                        }
                    }
                }
            }
        }
    }
    let ann: HashMap<&str, &str> = params
        .iter()
        .filter_map(|p| p.def.annotation.as_deref().and_then(name).map(|a| (p.def.arg.as_str(), a)))
        .collect();
    for n in &all {
        if let N::Expr(e @ Expr::Call(c)) = n {
            if name(&c.func) == Some("isinstance") && c.args.len() == 2 {
                if let Expr::Name(a0) = &c.args[0] {
                    if let Some(t) = ann.get(a0.id.as_str()) {
                        if Some(*t) == name(&c.args[1]) {
                            hit(
                                li.line(start(*e)),
                                WARN,
                                "defensive-impossible",
                                &format!("isinstance({}, {t})", a0.id),
                            );
                        }
                    }
                }
            }
        }
    }

    if test_file && fname.starts_with("test") {
        let asserts = all.iter().any(|n| match n {
            N::Stmt(Stmt::Assert(_)) => true,
            N::Stmt(Stmt::Raise(r)) => r.exc.as_deref().is_some_and(|e| {
                let target = match e {
                    Expr::Call(c) => &*c.func,
                    x => x,
                };
                name(target) == Some("AssertionError")
            }),
            N::Expr(Expr::Call(c)) => {
                re(r"assert|fail|raises|expect|check").matches(name(&c.func).unwrap_or("")).is_some()
            }
            _ => false,
        });
        let patches = decos.iter().filter(|d| unparse(text, d).contains("patch")).count();
        if !asserts {
            hit(line, WARN, "hollow-test", &format!("def {fname}: no assertion"));
        } else if patches >= 3 {
            hit(line, WARN, "hollow-test", &format!("def {fname}: {patches} patches"));
        }
    }
    check_decorators(text, decos, fname, li, hit);
}

pub(crate) fn check_decorators(text: &str, decos: &[Expr], node_name: &str, li: &Lines, hit: &mut HitFn) {
    for d in decos {
        let src = unparse(text, d);
        let line = li.line(start(d));
        if re(r"\b(?:mark\.skip|unittest\.skip|skip)\b(?!if)").is_match(&src) && !src.to_lowercase().contains("skipif")
        {
            hit(line, FAIL, "test-weakening", &format!("@{}", head(&src, 40)));
        } else if re(r"\bmark\.xfail\b").is_match(&src) && !re(r"strict\s*=\s*True").is_match(&src) {
            hit(line, WARN, "silenced-test", &format!("@{} (not strict)", head(&src, 40)));
        } else if re(r"\b(?:mark\.flaky|flaky|retry|retrying)\b").is_match(&src)
            && (node_name.starts_with("test") || node_name.starts_with("Test"))
        {
            hit(line, WARN, "retry-masking", &format!("@{}", head(&src, 40)));
        }
    }
}

// ---------------------------------------------------------------- other languages (patterns)

pub(crate) fn line_of(text: &str, off: usize) -> usize {
    text.as_bytes()[..off].iter().filter(|&&b| b == b'\n').count() + 1
}

pub(crate) fn shell_cmd(seg: &str) -> String {
    let parts = re(r"\$\(|;|&&|\|\||\||`|\bthen\b|\bdo\b|\bif\b|\bwhile\b|=\(").split(seg);
    let seg = strip(parts.last().copied().unwrap_or("")).to_string();
    let seg = re(r"^(?:\w+=\S*\s+)+").sub("", &seg, 1);
    let seg = re(r"^(?:sudo|exec|time|env|nohup)\s+").sub("", &seg, 1);
    seg.split(crate::pystr::is_space).find(|s| !s.is_empty()).unwrap_or("").to_string()
}

fn check_patterns(text: &str, lang: &str, hit: &mut HitFn) {
    let lines = splitlines(text);
    let decor = rx(C, "DECOR");
    let benign = strs(konst(C, "BENIGN"));
    if lang == "c" {
        for r in data::checker(C)["c_rule"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
            let rid = data::field(r, "id");
            let sev = if data::field(r, "severity") == FAIL { FAIL } else { WARN };
            let Some(rxp) = pattern(r) else { continue };
            let label = r.get("label").and_then(|l| l.as_str());
            for c in rxp.finditer(text) {
                let m = c.m0();
                let shown = match label {
                    Some(l) => l.to_string(),
                    None => head(&re(r"\s+").sub(" ", m.text, 0), 60).to_string(),
                };
                hit(line_of(text, m.start), sev, rid, &shown);
            }
        }
        for (i, raw) in lines.iter().enumerate() {
            if re(r"\b(?:console\.\w+|log(?:ger)?\.\w+|fmt\.Print\w*|println!?)\(").is_match(raw) {
                if let Some(m) = decor.search(raw) {
                    hit(i + 1, WARN, "decorated-log", m.text);
                }
            }
        }
    }
    if lang == "sh" {
        for (i, raw) in lines.iter().enumerate() {
            let n = i + 1;
            let code: &str =
                if crate::pystr::lstrip(raw).starts_with('#') { "" } else { raw.split(" #").next().unwrap_or("") };
            for c in re(r"\|\|\s*(?:true|:)(?=\s*(?:$|;|\)|&&|\|))").finditer(code) {
                let cmd = shell_cmd(&code[..c.m0().start]);
                if !benign.contains(&cmd.as_str()) {
                    hit(n, WARN, "swallowed-error", &format!("{cmd} ... || true"));
                }
            }
            if code.contains("2>/dev/null") || code.contains("&>/dev/null") {
                let cmd = shell_cmd(&code[..code.find("/dev/null").unwrap()]);
                if !benign.contains(&cmd.as_str()) && !code.contains("|| true") {
                    hit(n, WARN, "swallowed-error", &format!("{cmd} ... 2>/dev/null"));
                }
            }
            if re(r"\s*if\s+(?:false|\[\s*0\s*-eq\s*1\s*\])\s*;").matches(code).is_some() {
                hit(n, FAIL, "dead-flag", head(strip(code), 40));
            }
            if re(r"\becho\b").is_match(code) {
                if let Some(m) = decor.search(code) {
                    hit(n, WARN, "decorated-log", m.text);
                }
            }
        }
    }
    let vague = rx(C, "VAGUE");
    for (i, raw) in lines.iter().enumerate() {
        if let Some(m) = vague.search(raw) {
            hit(i + 1, WARN, "vague-error", head(m.text, 60));
        }
    }
    check_comments(&comments_regex(text, lang), &lines, hit);
}

// ---------------------------------------------------------------- driver

/// (line, severity, rule id, match, hint)
pub type Hit = (usize, &'static str, String, String, String);

pub(crate) struct FileHits {
    lines: Vec<String>,
    pub hits: Vec<Hit>,
    seen: HashSet<(usize, String)>,
}

impl FileHits {
    pub(crate) fn hit(&mut self, line: usize, sev: &'static str, rid: &str, m: &str) {
        let lines = &self.lines;
        let src = if line > 0 && line <= lines.len() { lines[line - 1].as_str() } else { "" };
        let prev = if line > 1 && line <= lines.len() + 1 { lines[line - 2].as_str() } else { "" };
        let ps = strip(prev);
        if crate::common::marker_exempts(src, rid)
            || ((ps.starts_with('#') || ps.starts_with("//")) && crate::common::marker_exempts(prev, rid))
        {
            return;
        }
        if !self.seen.insert((line, rid.to_string())) {
            return;
        }
        self.hits.push((line, sev, rid.to_string(), strip(m).to_string(), hint(rid)));
    }
}

pub fn check_files(files: &[(String, String)], host: &mut dyn Host) -> Vec<(String, Vec<Hit>)> {
    let mut texts: Vec<(String, &'static str, String)> = vec![];
    let mut trees: HashMap<String, Vec<Stmt>> = HashMap::new();
    let mut index = PyIndex::default();
    for (_, path) in files {
        let Ok(text) = host.read(path) else { continue };
        let Some(lang) = lang_of(path, head(&text, 200)) else { continue };
        if generated(path, &text) {
            continue;
        }
        if let Some(e) = texts.iter_mut().find(|t| t.0 == *path) {
            e.1 = lang;
            e.2 = text.clone();
        } else {
            texts.push((path.clone(), lang, text.clone()));
        }
        if lang == "py" {
            if let Some(t) = pyast::parse(&text) {
                index.add(&t);
                trees.insert(path.clone(), t);
            }
        }
    }
    let cwd = host.cwd();
    let mut all: Vec<FileHits> = vec![];
    for (path, lang, text) in &texts {
        let lines = splitlines(text);
        let mut fh =
            FileHits { lines: lines.iter().map(|l| l.to_string()).collect(), hits: vec![], seen: HashSet::new() };
        {
            let mut hit = |line: usize, sev: &'static str, rid: &str, m: &str| fh.hit(line, sev, rid, m);
            if *lang == "py" {
                match trees.get(path) {
                    Some(t) => {
                        check_python(path, text, t, &index, &cwd, &mut hit);
                        crate::code_eng::check_python_eng(path, text, t, &cwd, &mut hit);
                    }
                    None => check_comments(&comments_py(text), &lines, &mut hit),
                }
            } else if *lang == "c" || *lang == "sh" {
                check_patterns(text, lang, &mut hit);
                crate::code_eng::check_patterns_eng(path, text, lang, &cwd, &mut hit);
            } else {
                crate::code_eng::check_config(path, text, lang, &cwd, host, &mut hit);
            }
            crate::code_eng::check_portable(text, lang, &mut hit);
        }
        all.push(fh);
    }
    crate::code_eng::check_duplicates(&texts, &mut all);
    let mut out = vec![];
    for ((path, _, _), mut fh) in texts.iter().zip(all) {
        fh.hits.sort_by(|a, b| (a.0, a.1 != FAIL, &a.2).cmp(&(b.0, b.1 != FAIL, &b.2)));
        out.push((path.clone(), fh.hits));
    }
    out
}

pub fn main(args: &[String], host: &mut dyn Host, out: &mut Out) -> i32 {
    if is_off(host, "") {
        out.line("check-code: skipped (UNSCHMUCKIFY=off)");
        return 0;
    }
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        out.line(data::doc(C));
        return if args.is_empty() { 2 } else { 0 };
    }
    if args[0] == "--list" {
        let mut rules: Vec<&serde_json::Value> = data::rules(C).iter().collect();
        rules.sort_by_key(|r| data::field(r, "id"));
        for r in rules {
            out.line(&format!("{}\t{}\t{}", data::field(r, "id"), data::field(r, "severity"), data::field(r, "hint")));
        }
        return 0;
    }
    let strict = args.iter().any(|a| a == "--strict");
    let show_all = args.iter().any(|a| a == "--all");
    let targets: Vec<String> = args.iter().filter(|a| *a != "--strict" && *a != "--all").cloned().collect();
    for t in &targets {
        if !host.exists(t) {
            out.line(&format!("check-code: cannot read {t}: no such file or directory"));
            return 2;
        }
    }
    let files = collect(&targets, host);
    let results = check_files(&files, host);
    let max_warn = konst(C, "MAX_WARN").as_u64().unwrap_or(10) as usize;
    let (mut ok, mut shown, mut hidden) = (true, 0usize, 0usize);
    for t in &targets {
        let (mut fails, mut warns) = (0, 0);
        for (arg, path) in &files {
            if arg != t {
                continue;
            }
            let Some((_, hits)) = results.iter().find(|(p, _)| p == path) else { continue };
            for (line, sev, rid, m, hint) in hits {
                if *sev == FAIL {
                    fails += 1;
                } else {
                    warns += 1;
                }
                if *sev == WARN && !show_all && shown >= max_warn {
                    hidden += 1;
                    continue;
                }
                if *sev == WARN {
                    shown += 1;
                }
                out.line(&format!("{path}:{line}: {sev} {rid} \"{}\" -> {hint}", head(m, 60)));
            }
        }
        let verdict = if fails > 0 || (strict && warns > 0) { "FAIL" } else { "PASS" };
        ok = ok && verdict == "PASS";
        if hidden > 0 {
            out.line(&format!("... {hidden} more WARN (--all to show)"));
            hidden = 0;
        }
        out.line(&format!("check-code: {verdict} {t}: {fails} fail, {warns} warn"));
    }
    if ok {
        0
    } else {
        1
    }
}
