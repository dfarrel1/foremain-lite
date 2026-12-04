//! What check-code needs from Python's `ast` module, on rustpython-parser: `ast.walk` order (breadth first,
//! children in CPython's field order), line numbers, `get_source_segment`, `get_docstring`, a small `unparse`,
//! and the comments `tokenize` reports.

use crate::pystr::{repr_float, repr_str};
use rustpython_parser::ast::{self, Constant, Expr, Ranged, Stmt};
use rustpython_parser::{lexer::lex, Mode, Parse, Tok};
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub enum N<'a> {
    Module(&'a [Stmt]),
    Stmt(&'a Stmt),
    Expr(&'a Expr),
    Handler(&'a ast::ExceptHandlerExceptHandler),
    Args(&'a ast::Arguments),
    Arg(&'a ast::Arg),
    Keyword(&'a ast::Keyword),
    Comp(&'a ast::Comprehension),
    WithItem(&'a ast::WithItem),
    Case(&'a ast::MatchCase),
    Pattern(&'a ast::Pattern),
    TypeParam(&'a ast::TypeParam),
}

pub fn parse(text: &str) -> Option<Vec<Stmt>> {
    if text.contains('\0') {
        return None;
    }
    ast::Suite::parse(text, "<unknown>").ok()
}

fn push_stmts<'a>(out: &mut Vec<N<'a>>, s: &'a [Stmt]) {
    out.extend(s.iter().map(N::Stmt));
}
fn push_exprs<'a>(out: &mut Vec<N<'a>>, s: &'a [Expr]) {
    out.extend(s.iter().map(N::Expr));
}
fn push_opt<'a>(out: &mut Vec<N<'a>>, e: &'a Option<Box<Expr>>) {
    if let Some(e) = e {
        out.push(N::Expr(e));
    }
}

/// `ast.iter_child_nodes`, without the operator and context leaves (they never matter here).
pub fn children<'a>(n: N<'a>) -> Vec<N<'a>> {
    let mut o = Vec::new();
    match n {
        N::Module(b) => push_stmts(&mut o, b),
        N::Stmt(s) => match s {
            Stmt::FunctionDef(f) => {
                o.push(N::Args(&f.args));
                push_stmts(&mut o, &f.body);
                push_exprs(&mut o, &f.decorator_list);
                push_opt(&mut o, &f.returns);
                o.extend(f.type_params.iter().map(N::TypeParam));
            }
            Stmt::AsyncFunctionDef(f) => {
                o.push(N::Args(&f.args));
                push_stmts(&mut o, &f.body);
                push_exprs(&mut o, &f.decorator_list);
                push_opt(&mut o, &f.returns);
                o.extend(f.type_params.iter().map(N::TypeParam));
            }
            Stmt::ClassDef(c) => {
                push_exprs(&mut o, &c.bases);
                o.extend(c.keywords.iter().map(N::Keyword));
                push_stmts(&mut o, &c.body);
                push_exprs(&mut o, &c.decorator_list);
                o.extend(c.type_params.iter().map(N::TypeParam));
            }
            Stmt::Return(r) => push_opt(&mut o, &r.value),
            Stmt::Delete(d) => push_exprs(&mut o, &d.targets),
            Stmt::Assign(a) => {
                push_exprs(&mut o, &a.targets);
                o.push(N::Expr(&a.value));
            }
            Stmt::TypeAlias(t) => {
                o.push(N::Expr(&t.name));
                o.extend(t.type_params.iter().map(N::TypeParam));
                o.push(N::Expr(&t.value));
            }
            Stmt::AugAssign(a) => {
                o.push(N::Expr(&a.target));
                o.push(N::Expr(&a.value));
            }
            Stmt::AnnAssign(a) => {
                o.push(N::Expr(&a.target));
                o.push(N::Expr(&a.annotation));
                push_opt(&mut o, &a.value);
            }
            Stmt::For(f) => {
                o.push(N::Expr(&f.target));
                o.push(N::Expr(&f.iter));
                push_stmts(&mut o, &f.body);
                push_stmts(&mut o, &f.orelse);
            }
            Stmt::AsyncFor(f) => {
                o.push(N::Expr(&f.target));
                o.push(N::Expr(&f.iter));
                push_stmts(&mut o, &f.body);
                push_stmts(&mut o, &f.orelse);
            }
            Stmt::While(w) => {
                o.push(N::Expr(&w.test));
                push_stmts(&mut o, &w.body);
                push_stmts(&mut o, &w.orelse);
            }
            Stmt::If(i) => {
                o.push(N::Expr(&i.test));
                push_stmts(&mut o, &i.body);
                push_stmts(&mut o, &i.orelse);
            }
            Stmt::With(w) => {
                o.extend(w.items.iter().map(N::WithItem));
                push_stmts(&mut o, &w.body);
            }
            Stmt::AsyncWith(w) => {
                o.extend(w.items.iter().map(N::WithItem));
                push_stmts(&mut o, &w.body);
            }
            Stmt::Match(m) => {
                o.push(N::Expr(&m.subject));
                o.extend(m.cases.iter().map(N::Case));
            }
            Stmt::Raise(r) => {
                push_opt(&mut o, &r.exc);
                push_opt(&mut o, &r.cause);
            }
            Stmt::Try(t) => {
                push_stmts(&mut o, &t.body);
                o.extend(t.handlers.iter().map(|h| match h {
                    ast::ExceptHandler::ExceptHandler(h) => N::Handler(h),
                }));
                push_stmts(&mut o, &t.orelse);
                push_stmts(&mut o, &t.finalbody);
            }
            Stmt::TryStar(t) => {
                push_stmts(&mut o, &t.body);
                o.extend(t.handlers.iter().map(|h| match h {
                    ast::ExceptHandler::ExceptHandler(h) => N::Handler(h),
                }));
                push_stmts(&mut o, &t.orelse);
                push_stmts(&mut o, &t.finalbody);
            }
            Stmt::Assert(a) => {
                o.push(N::Expr(&a.test));
                push_opt(&mut o, &a.msg);
            }
            Stmt::Expr(e) => o.push(N::Expr(&e.value)),
            _ => {}
        },
        N::Expr(e) => match e {
            Expr::BoolOp(b) => push_exprs(&mut o, &b.values),
            Expr::NamedExpr(x) => {
                o.push(N::Expr(&x.target));
                o.push(N::Expr(&x.value));
            }
            Expr::BinOp(b) => {
                o.push(N::Expr(&b.left));
                o.push(N::Expr(&b.right));
            }
            Expr::UnaryOp(u) => o.push(N::Expr(&u.operand)),
            Expr::Lambda(l) => {
                o.push(N::Args(&l.args));
                o.push(N::Expr(&l.body));
            }
            Expr::IfExp(i) => {
                o.push(N::Expr(&i.test));
                o.push(N::Expr(&i.body));
                o.push(N::Expr(&i.orelse));
            }
            Expr::Dict(d) => {
                o.extend(d.keys.iter().flatten().map(N::Expr));
                push_exprs(&mut o, &d.values);
            }
            Expr::Set(s) => push_exprs(&mut o, &s.elts),
            Expr::ListComp(c) => {
                o.push(N::Expr(&c.elt));
                o.extend(c.generators.iter().map(N::Comp));
            }
            Expr::SetComp(c) => {
                o.push(N::Expr(&c.elt));
                o.extend(c.generators.iter().map(N::Comp));
            }
            Expr::GeneratorExp(c) => {
                o.push(N::Expr(&c.elt));
                o.extend(c.generators.iter().map(N::Comp));
            }
            Expr::DictComp(c) => {
                o.push(N::Expr(&c.key));
                o.push(N::Expr(&c.value));
                o.extend(c.generators.iter().map(N::Comp));
            }
            Expr::Await(a) => o.push(N::Expr(&a.value)),
            Expr::Yield(y) => push_opt(&mut o, &y.value),
            Expr::YieldFrom(y) => o.push(N::Expr(&y.value)),
            Expr::Compare(c) => {
                o.push(N::Expr(&c.left));
                push_exprs(&mut o, &c.comparators);
            }
            Expr::Call(c) => {
                o.push(N::Expr(&c.func));
                push_exprs(&mut o, &c.args);
                o.extend(c.keywords.iter().map(N::Keyword));
            }
            Expr::FormattedValue(f) => {
                o.push(N::Expr(&f.value));
                push_opt(&mut o, &f.format_spec);
            }
            Expr::JoinedStr(j) => push_exprs(&mut o, &j.values),
            Expr::Attribute(a) => o.push(N::Expr(&a.value)),
            Expr::Subscript(s) => {
                o.push(N::Expr(&s.value));
                o.push(N::Expr(&s.slice));
            }
            Expr::Starred(s) => o.push(N::Expr(&s.value)),
            Expr::List(l) => push_exprs(&mut o, &l.elts),
            Expr::Tuple(t) => push_exprs(&mut o, &t.elts),
            Expr::Slice(s) => {
                push_opt(&mut o, &s.lower);
                push_opt(&mut o, &s.upper);
                push_opt(&mut o, &s.step);
            }
            _ => {}
        },
        N::Handler(h) => {
            push_opt(&mut o, &h.type_);
            push_stmts(&mut o, &h.body);
        }
        N::Args(a) => {
            o.extend(a.posonlyargs.iter().map(|x| N::Arg(&x.def)));
            o.extend(a.args.iter().map(|x| N::Arg(&x.def)));
            if let Some(v) = &a.vararg {
                o.push(N::Arg(v));
            }
            o.extend(a.kwonlyargs.iter().map(|x| N::Arg(&x.def)));
            o.extend(a.kwonlyargs.iter().filter_map(|x| x.default.as_deref()).map(N::Expr));
            if let Some(k) = &a.kwarg {
                o.push(N::Arg(k));
            }
            o.extend(a.posonlyargs.iter().chain(a.args.iter()).filter_map(|x| x.default.as_deref()).map(N::Expr));
        }
        N::Arg(a) => push_opt(&mut o, &a.annotation),
        N::Keyword(k) => o.push(N::Expr(&k.value)),
        N::Comp(c) => {
            o.push(N::Expr(&c.target));
            o.push(N::Expr(&c.iter));
            push_exprs(&mut o, &c.ifs);
        }
        N::WithItem(w) => {
            o.push(N::Expr(&w.context_expr));
            push_opt(&mut o, &w.optional_vars);
        }
        N::Case(c) => {
            o.push(N::Pattern(&c.pattern));
            push_opt(&mut o, &c.guard);
            push_stmts(&mut o, &c.body);
        }
        N::Pattern(p) => match p {
            ast::Pattern::MatchValue(v) => o.push(N::Expr(&v.value)),
            ast::Pattern::MatchSequence(s) => o.extend(s.patterns.iter().map(N::Pattern)),
            ast::Pattern::MatchMapping(m) => {
                push_exprs(&mut o, &m.keys);
                o.extend(m.patterns.iter().map(N::Pattern));
            }
            ast::Pattern::MatchClass(c) => {
                o.push(N::Expr(&c.cls));
                o.extend(c.patterns.iter().map(N::Pattern));
                o.extend(c.kwd_patterns.iter().map(N::Pattern));
            }
            ast::Pattern::MatchAs(a) => {
                if let Some(p) = &a.pattern {
                    o.push(N::Pattern(p));
                }
            }
            ast::Pattern::MatchOr(m) => o.extend(m.patterns.iter().map(N::Pattern)),
            _ => {}
        },
        N::TypeParam(t) => {
            if let ast::TypeParam::TypeVar(v) = t {
                push_opt(&mut o, &v.bound);
            }
        }
    }
    o
}

/// `ast.walk`: breadth first.
pub fn walk(n: N<'_>) -> Vec<N<'_>> {
    let mut out = Vec::new();
    let mut q = VecDeque::from([n]);
    while let Some(x) = q.pop_front() {
        q.extend(children(x));
        out.push(x);
    }
    out
}

/// Byte offsets of line starts, for `lineno`.
pub struct Lines {
    starts: Vec<usize>,
}

impl Lines {
    pub fn new(text: &str) -> Lines {
        let mut starts = vec![0];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        Lines { starts }
    }
    pub fn line(&self, off: usize) -> usize {
        match self.starts.binary_search(&off) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    }
    pub fn col_chars(&self, text: &str, off: usize) -> usize {
        let l = self.line(off);
        text[self.starts[l - 1]..off].chars().count()
    }
}

pub fn start<T: Ranged>(n: &T) -> usize {
    n.range().start().to_usize()
}

pub fn segment<'t, T: Ranged>(text: &'t str, n: &T) -> &'t str {
    let r = n.range();
    text.get(r.start().to_usize()..r.end().to_usize()).unwrap_or("")
}

/// `_name(node)`: a Name's id or an Attribute's attr.
pub fn name(e: &Expr) -> Option<&str> {
    match e {
        Expr::Name(n) => Some(n.id.as_str()),
        Expr::Attribute(a) => Some(a.attr.as_str()),
        _ => None,
    }
}

pub fn docstring(body: &[Stmt]) -> Option<&str> {
    if let Some(Stmt::Expr(e)) = body.first() {
        if let Expr::Constant(c) = &*e.value {
            if let Constant::Str(s) = &c.value {
                return Some(s);
            }
        }
    }
    None
}

pub fn is_const_none(e: &Expr) -> bool {
    matches!(e, Expr::Constant(c) if matches!(c.value, Constant::None))
}

pub fn const_str(e: &Expr) -> Option<&str> {
    match e {
        Expr::Constant(c) => match &c.value {
            Constant::Str(s) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

/// `repr()` of a constant.
pub fn repr_const(c: &Constant) -> String {
    match c {
        Constant::None => "None".into(),
        Constant::Bool(b) => if *b { "True" } else { "False" }.into(),
        Constant::Str(s) => repr_str(s),
        Constant::Bytes(b) => {
            let mut s = String::from("b'");
            for &x in b {
                match x {
                    b'\\' => s.push_str("\\\\"),
                    b'\'' => s.push_str("\\'"),
                    b'\n' => s.push_str("\\n"),
                    b'\r' => s.push_str("\\r"),
                    b'\t' => s.push_str("\\t"),
                    0x20..=0x7e => s.push(x as char),
                    _ => s.push_str(&format!("\\x{x:02x}")),
                }
            }
            s.push('\'');
            s
        }
        Constant::Int(i) => i.to_string(),
        Constant::Float(f) => repr_float(*f),
        Constant::Complex { real, imag } => {
            let im = repr_float(*imag);
            let im = im.strip_suffix(".0").unwrap_or(&im).to_string();
            if *real == 0.0 && !real.is_sign_negative() {
                format!("{im}j")
            } else {
                let re = repr_float(*real);
                format!("({re}+{im}j)")
            }
        }
        Constant::Tuple(t) => {
            let parts: Vec<String> = t.iter().map(repr_const).collect();
            if parts.len() == 1 {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        Constant::Ellipsis => "Ellipsis".into(),
    }
}

// CPython's unparse precedence levels.
const P_TUPLE: u8 = 1;
const P_TEST: u8 = 3;
const P_OR: u8 = 4;
const P_AND: u8 = 5;
const P_NOT: u8 = 6;
const P_CMP: u8 = 7;
const P_EXPR: u8 = 8;
const P_BOR: u8 = 9;
const P_BXOR: u8 = 10;
const P_BAND: u8 = 11;
const P_SHIFT: u8 = 12;
const P_ARITH: u8 = 13;
const P_TERM: u8 = 14;
const P_FACTOR: u8 = 15;
const P_POWER: u8 = 16;
const P_ATOM: u8 = 18;

fn binop(op: &ast::Operator) -> (&'static str, u8) {
    use ast::Operator::*;
    match op {
        Add => ("+", P_ARITH),
        Sub => ("-", P_ARITH),
        Mult => ("*", P_TERM),
        MatMult => ("@", P_TERM),
        Div => ("/", P_TERM),
        Mod => ("%", P_TERM),
        FloorDiv => ("//", P_TERM),
        Pow => ("**", P_POWER),
        LShift => ("<<", P_SHIFT),
        RShift => (">>", P_SHIFT),
        BitOr => ("|", P_BOR),
        BitXor => ("^", P_BXOR),
        BitAnd => ("&", P_BAND),
    }
}

fn cmpop(op: &ast::CmpOp) -> &'static str {
    use ast::CmpOp::*;
    match op {
        Eq => "==",
        NotEq => "!=",
        Lt => "<",
        LtE => "<=",
        Gt => ">",
        GtE => ">=",
        Is => "is",
        IsNot => "is not",
        In => "in",
        NotIn => "not in",
    }
}

fn wrap(s: String, mine: u8, need: u8) -> String {
    if mine < need {
        format!("({s})")
    } else {
        s
    }
}

/// `ast.unparse` for ordinary expressions; forms it does not know fall back to the source text.
pub fn unparse(text: &str, e: &Expr) -> String {
    up(text, e, P_TEST)
}

fn items(text: &str, es: &[Expr]) -> String {
    es.iter().map(|x| up(text, x, P_TEST)).collect::<Vec<_>>().join(", ")
}

fn up(text: &str, e: &Expr, need: u8) -> String {
    match e {
        Expr::Name(n) => n.id.to_string(),
        Expr::Attribute(a) => {
            let v = up(text, &a.value, P_ATOM);
            let v = if matches!(&*a.value, Expr::Constant(c) if matches!(c.value, Constant::Int(_))) {
                format!("({v})")
            } else {
                v
            };
            format!("{v}.{}", a.attr)
        }
        Expr::Constant(c) => match &c.value {
            Constant::Ellipsis => "...".into(),
            Constant::Float(f) if f.is_infinite() => if *f > 0.0 { "1e309" } else { "-1e309" }.into(),
            v => repr_const(v),
        },
        Expr::Call(c) => {
            let mut parts: Vec<String> = c.args.iter().map(|a| up(text, a, P_TEST)).collect();
            for k in &c.keywords {
                match &k.arg {
                    Some(a) => parts.push(format!("{a}={}", up(text, &k.value, P_TEST))),
                    None => parts.push(format!("**{}", up(text, &k.value, P_EXPR))),
                }
            }
            format!("{}({})", up(text, &c.func, P_ATOM), parts.join(", "))
        }
        Expr::Starred(s) => format!("*{}", up(text, &s.value, P_EXPR)),
        Expr::Subscript(s) => {
            let inner = match &*s.slice {
                Expr::Tuple(t) if !t.elts.is_empty() => {
                    let p = items(text, &t.elts);
                    if t.elts.len() == 1 {
                        format!("{p},")
                    } else {
                        p
                    }
                }
                x => up(text, x, P_TUPLE),
            };
            format!("{}[{inner}]", up(text, &s.value, P_ATOM))
        }
        Expr::List(l) => format!("[{}]", items(text, &l.elts)),
        Expr::Set(st) => {
            if st.elts.is_empty() {
                "{*()}".into()
            } else {
                format!("{{{}}}", items(text, &st.elts))
            }
        }
        Expr::Dict(d) => {
            let parts: Vec<String> = d
                .keys
                .iter()
                .zip(d.values.iter())
                .map(|(k, v)| match k {
                    Some(k) => format!("{}: {}", up(text, k, P_TEST), up(text, v, P_TEST)),
                    None => format!("**{}", up(text, v, P_EXPR)),
                })
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        Expr::Tuple(t) => {
            let p = items(text, &t.elts);
            let p = if t.elts.len() == 1 { format!("{p},") } else { p };
            if need > P_TUPLE || t.elts.is_empty() {
                format!("({p})")
            } else {
                p
            }
        }
        Expr::UnaryOp(u) => {
            let (op, mine) = match u.op {
                ast::UnaryOp::Not => ("not ", P_NOT),
                ast::UnaryOp::USub => ("-", P_FACTOR),
                ast::UnaryOp::UAdd => ("+", P_FACTOR),
                ast::UnaryOp::Invert => ("~", P_FACTOR),
            };
            wrap(format!("{op}{}", up(text, &u.operand, mine)), mine, need)
        }
        Expr::BoolOp(b) => {
            let (op, mine) = match b.op {
                ast::BoolOp::And => (" and ", P_AND),
                ast::BoolOp::Or => (" or ", P_OR),
            };
            let s = b.values.iter().map(|v| up(text, v, mine + 1)).collect::<Vec<_>>().join(op);
            wrap(s, mine, need)
        }
        Expr::Compare(c) => {
            let mut s = up(text, &c.left, P_CMP + 1);
            for (op, r) in c.ops.iter().zip(c.comparators.iter()) {
                s.push_str(&format!(" {} {}", cmpop(op), up(text, r, P_CMP + 1)));
            }
            wrap(s, P_CMP, need)
        }
        Expr::BinOp(b) => {
            let (op, mine) = binop(&b.op);
            let (l, r) = if mine == P_POWER { (mine + 1, mine) } else { (mine, mine + 1) };
            wrap(format!("{} {op} {}", up(text, &b.left, l), up(text, &b.right, r)), mine, need)
        }
        Expr::IfExp(i) => wrap(
            format!(
                "{} if {} else {}",
                up(text, &i.body, P_TEST + 1),
                up(text, &i.test, P_TEST + 1),
                up(text, &i.orelse, P_TEST)
            ),
            P_TEST,
            need,
        ),
        other => segment(text, other).to_string(),
    }
}

/// `ast.unparse` of an `assert` statement.
pub fn unparse_assert(text: &str, a: &ast::StmtAssert) -> String {
    match &a.msg {
        Some(m) => format!("assert {}, {}", unparse(text, &a.test), unparse(text, m)),
        None => format!("assert {}", unparse(text, &a.test)),
    }
}

/// `tokenize` COMMENT tokens: (line, column in characters, token text). None when the tokenizer fails.
pub fn comments(text: &str) -> Option<Vec<(usize, usize, String)>> {
    let lines = Lines::new(text);
    let mut out = Vec::new();
    for t in lex(text, Mode::Module) {
        match t {
            Ok((Tok::Comment(c), r)) => {
                let off = r.start().to_usize();
                out.push((lines.line(off), lines.col_chars(text, off), c));
            }
            Ok(_) => {}
            Err(_) => return None,
        }
    }
    Some(out)
}
