//! Python `re` patterns run on fancy-regex.
//!
//! fancy-regex already has look-behind, look-ahead and scoped flags such as `(?-i:...)`. The translation
//! below covers where Python and Rust syntax or meaning differ:
//!   - `$` without re.M matches at the end or before a final newline in Python: `(?=\n?\z)`;
//!   - `\Z` is `\z`; `\uXXXX` and `\UXXXXXXXX` are `\x{...}`;
//!   - `\s` also matches U+001C..U+001F in Python;
//!   - inside a class, `[`, `&&`, `--` and `~~` are literal in Python but class syntax in Rust: escaped;
//!   - a `{` or `}` that is not a repetition is literal in Python: escaped; `{,n}` is `{0,n}`.
//!
//! Offsets are byte offsets into the haystack; callers convert where Python counts characters.

use fancy_regex::{Captures, Regex};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Rx {
    /// the pattern in fancy-regex syntax
    pub source: String,
    pub names: Vec<String>,
    unicode: OnceLock<Regex>,
    ascii: OnceLock<Option<Regex>>,
}

#[derive(Clone, Debug)]
pub struct M<'h> {
    pub start: usize,
    pub end: usize,
    pub text: &'h str,
}

pub struct Caps<'h> {
    caps: Captures<'h, str>,
}

impl<'h> Caps<'h> {
    pub fn get(&self, i: usize) -> Option<M<'h>> {
        self.caps.get(i).map(|m| M { start: m.start(), end: m.end(), text: m.as_str() })
    }
    pub fn name(&self, n: &str) -> Option<M<'h>> {
        self.caps.name(n).map(|m| M { start: m.start(), end: m.end(), text: m.as_str() })
    }
    pub fn str(&self, i: usize) -> &'h str {
        self.caps.get(i).map(|m| m.as_str()).unwrap_or("")
    }
    pub fn m0(&self) -> M<'h> {
        self.get(0).unwrap()
    }
}

impl Rx {
    pub fn new(pattern: &str, flags: &str) -> Rx {
        let source = translate(pattern, flags);
        let names = source
            .match_indices("(?P<")
            .map(|(i, _)| source[i + 4..].split('>').next().unwrap_or("").to_string())
            .collect();
        Rx { source, names, unicode: OnceLock::new(), ascii: OnceLock::new() }
    }

    fn build(&self, unicode: bool) -> Result<Regex, fancy_regex::Error> {
        // No delegate prefilter: building Aho-Corasick/Teddy tables for case-insensitive alternations costs
        // more than it saves on the short texts the checkers read. No backtrack limit, as in Python.
        fancy_regex::RegexOptionsBuilder::new()
            .build_delegate_prefilter(false)
            .backtrack_limit(usize::MAX)
            .unicode_mode(unicode)
            .build(self.source.clone())
    }

    /// The compiled regex for this haystack. On ASCII text, ASCII mode gives the same matches as Unicode mode
    /// (\w, \b, \s, \d and case folding agree on ASCII) and compiles many times faster.
    fn re_for(&self, h: &str) -> &Regex {
        if h.is_ascii() {
            if let Some(r) = self.ascii.get_or_init(|| self.build(false).ok()) {
                return r;
            }
        }
        self.unicode.get_or_init(|| self.build(true).unwrap_or_else(|e| panic!("bad pattern {:?}: {e}", self.source)))
    }

    pub fn has_group(&self, n: &str) -> bool {
        self.names.iter().any(|x| x == n)
    }

    /// `rx.search(h)`
    pub fn search<'h>(&self, h: &'h str) -> Option<M<'h>> {
        self.search_at(h, 0)
    }

    pub fn search_at<'h>(&self, h: &'h str, pos: usize) -> Option<M<'h>> {
        if pos > h.len() {
            return None;
        }
        match self.re_for(h).find_from_pos(h, pos) {
            Ok(Some(m)) => Some(M { start: m.start(), end: m.end(), text: m.as_str() }),
            _ => None,
        }
    }

    pub fn is_match(&self, h: &str) -> bool {
        self.search(h).is_some()
    }

    /// `rx.match(h)`: anchored at the start.
    pub fn matches<'h>(&self, h: &'h str) -> Option<Caps<'h>> {
        // leftmost-first search returns a match at 0 whenever one exists, the one Python's match() finds
        self.captures(h).filter(|c| c.m0().start == 0)
    }

    pub fn match_m<'h>(&self, h: &'h str) -> Option<M<'h>> {
        self.matches(h).map(|c| c.m0())
    }

    /// `rx.fullmatch(h)`
    pub fn fullmatch(&self, h: &str) -> bool {
        // Python fullmatch may pick a longer alternative than search would; emulate with an anchored copy.
        FULL.with(|f| {
            let mut f = f.borrow_mut();
            let key = self.source.clone();
            let re = f.entry(key.clone()).or_insert_with(|| Regex::new(&format!("\\A(?:{key})\\z")).unwrap());
            re.is_match(h).unwrap_or(false)
        })
    }

    pub fn captures<'h>(&self, h: &'h str) -> Option<Caps<'h>> {
        self.captures_at(h, 0)
    }

    pub fn captures_at<'h>(&self, h: &'h str, pos: usize) -> Option<Caps<'h>> {
        if pos > h.len() {
            return None;
        }
        match self.re_for(h).captures_from_pos(h, pos) {
            Ok(Some(c)) => Some(Caps { caps: c }),
            _ => None,
        }
    }

    /// `rx.finditer(h)` with Python's handling of empty matches.
    pub fn finditer<'h>(&self, h: &'h str) -> Vec<Caps<'h>> {
        let mut out = Vec::new();
        let mut pos = 0;
        let mut prev_empty_end: Option<usize> = None;
        while pos <= h.len() {
            let Some(c) = self.captures_at(h, pos) else { break };
            let m = c.m0();
            if m.start == m.end && prev_empty_end == Some(m.start) {
                if pos >= h.len() {
                    break;
                }
                pos = crate::pystr::next_boundary(h, pos);
                continue;
            }
            prev_empty_end = if m.start == m.end { Some(m.end) } else { None };
            pos = m.end;
            out.push(c);
        }
        out
    }

    /// `rx.findall(h)` as whole-match strings (for patterns whose groups the caller ignores).
    pub fn find_strs<'h>(&self, h: &'h str) -> Vec<&'h str> {
        self.finditer(h).into_iter().map(|c| c.str(0)).collect()
    }

    pub fn count(&self, h: &str) -> usize {
        self.finditer(h).len()
    }

    /// `rx.sub(repl, h, count)` with a literal replacement (count 0 = all).
    pub fn sub(&self, repl: &str, h: &str, count: usize) -> String {
        self.sub_with(h, count, |_| repl.to_string())
    }

    pub fn sub_with(&self, h: &str, count: usize, mut f: impl FnMut(&Caps) -> String) -> String {
        let mut out = String::new();
        let mut last = 0;
        for (n, c) in self.finditer(h).into_iter().enumerate() {
            if count > 0 && n >= count {
                break;
            }
            let m = c.m0();
            out.push_str(&h[last..m.start]);
            out.push_str(&f(&c));
            last = m.end;
        }
        out.push_str(&h[last..]);
        out
    }

    /// `rx.split(h)` for patterns without groups.
    pub fn split<'h>(&self, h: &'h str) -> Vec<&'h str> {
        let mut out = Vec::new();
        let mut last = 0;
        for c in self.finditer(h) {
            let m = c.m0();
            out.push(&h[last..m.start]);
            last = m.end;
        }
        out.push(&h[last..]);
        out
    }
}

thread_local! {
    static CACHE: RefCell<HashMap<(String, String), &'static Rx>> = RefCell::new(HashMap::new());
    static FULL: RefCell<HashMap<String, Regex>> = RefCell::new(HashMap::new());
}

/// A compiled pattern, cached for the life of the process.
pub fn re(pattern: &str) -> &'static Rx {
    re_f(pattern, "")
}

pub fn re_i(pattern: &str) -> &'static Rx {
    re_f(pattern, "i")
}

pub fn re_f(pattern: &str, flags: &str) -> &'static Rx {
    CACHE.with(|c| {
        let key = (pattern.to_string(), flags.to_string());
        if let Some(r) = c.borrow().get(&key) {
            return *r;
        }
        let r: &'static Rx = Box::leak(Box::new(Rx::new(pattern, flags)));
        c.borrow_mut().insert(key, r);
        r
    })
}

fn quantifier_len(chars: &[char], i: usize) -> Option<(usize, String)> {
    // chars[i] == '{'
    let mut j = i + 1;
    let mut a = String::new();
    while j < chars.len() && chars[j].is_ascii_digit() {
        a.push(chars[j]);
        j += 1;
    }
    let mut b: Option<String> = None;
    if j < chars.len() && chars[j] == ',' {
        j += 1;
        let mut s = String::new();
        while j < chars.len() && chars[j].is_ascii_digit() {
            s.push(chars[j]);
            j += 1;
        }
        b = Some(s);
    }
    if j < chars.len() && chars[j] == '}' && !(a.is_empty() && b.as_deref().is_none_or(|s| s.is_empty())) {
        let a = if a.is_empty() { "0".to_string() } else { a };
        let q = match b {
            None => format!("{{{a}}}"),
            Some(s) => format!("{{{a},{s}}}"),
        };
        return Some((j + 1 - i, q));
    }
    None
}

fn push_escaped_literal(out: &mut String, c: char) {
    if c.is_ascii_punctuation() && c != '<' && c != '>' {
        out.push('\\');
        out.push(c);
    } else if c.is_ascii_alphanumeric() || c == ' ' {
        out.push(c);
    } else {
        out.push_str(&format!("\\x{{{:x}}}", c as u32));
    }
}

fn has_case(c: u32) -> bool {
    match char::from_u32(c) {
        Some(ch) => {
            ch.is_lowercase()
                || ch.is_uppercase()
                || ch.to_lowercase().ne(std::iter::once(ch))
                || ch.to_uppercase().ne(std::iter::once(ch))
        }
        None => false,
    }
}

/// Record one literal of a class (and the range it closes) for the case-folding shortcut.
fn note_lit(lit: Option<u32>, prev: &mut Option<u32>, pending: &mut bool, cased: &mut bool) {
    match lit {
        None => {
            *prev = None;
            *pending = false;
        }
        Some(c) => {
            if *pending {
                if let Some(a) = *prev {
                    if c < a || c - a > 200_000 || (a..=c).any(has_case) {
                        *cased = true;
                    }
                }
                *pending = false;
                *prev = None;
            } else {
                if has_case(c) {
                    *cased = true;
                }
                *prev = Some(c);
            }
        }
    }
}

pub fn translate(p: &str, flags: &str) -> String {
    let chars: Vec<char> = p.chars().collect();
    let multiline = flags.contains('m');
    let mut out = String::new();
    for f in ['i', 'm', 's'] {
        if flags.contains(f) {
            out.push_str(&format!("(?{f})"));
        }
    }
    assert!(!flags.contains('x'), "verbose patterns are not supported");
    let mut i = 0;
    let mut in_class = false;
    let mut class_start = 0usize;
    // Case-insensitive patterns: a class with no cased character, and \w \d \s, are closed under case
    // folding, so they are wrapped in (?-i:...); regex-syntax then skips folding large Unicode classes.
    let ci = flags.contains('i');
    let mut class_out = 0usize;
    let mut class_cased = false;
    let mut prev_lit: Option<u32> = None;
    let mut range_pending = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            let d = chars[i + 1];
            if in_class {
                let lit: Option<u32> = match d {
                    'U' | 'u' | 'x' => {
                        let n = match d {
                            'U' => 8,
                            'u' => 4,
                            _ => 2,
                        };
                        if i + 2 + n <= chars.len() {
                            u32::from_str_radix(&chars[i + 2..i + 2 + n].iter().collect::<String>(), 16).ok()
                        } else {
                            None
                        }
                    }
                    'w' | 'W' | 'd' | 'D' | 's' | 'S' => None,
                    'n' => Some(10),
                    't' => Some(9),
                    'r' => Some(13),
                    'f' => Some(12),
                    'v' => Some(11),
                    'a' => Some(7),
                    'b' => Some(8),
                    other => Some(other as u32),
                };
                note_lit(lit, &mut prev_lit, &mut range_pending, &mut class_cased);
            } else if ci && matches!(d, 'w' | 'W' | 'd' | 'D' | 's' | 'S') {
                out.push_str("(?-i:");
                match d {
                    's' => out.push_str("[\\s\\x{1c}-\\x{1f}]"),
                    'S' => out.push_str("[^\\s\\x{1c}-\\x{1f}]"),
                    _ => {
                        out.push('\\');
                        out.push(d);
                    }
                }
                out.push(')');
                i += 2;
                continue;
            }
            let hex = |n: usize| -> Option<u32> {
                if i + 2 + n <= chars.len() {
                    let s: String = chars[i + 2..i + 2 + n].iter().collect();
                    u32::from_str_radix(&s, 16).ok()
                } else {
                    None
                }
            };
            match d {
                'U' if hex(8).is_some() => {
                    out.push_str(&format!("\\x{{{:x}}}", hex(8).unwrap()));
                    i += 10;
                    continue;
                }
                'u' if hex(4).is_some() => {
                    out.push_str(&format!("\\x{{{:x}}}", hex(4).unwrap()));
                    i += 6;
                    continue;
                }
                'x' if hex(2).is_some() => {
                    out.push_str(&format!("\\x{{{:x}}}", hex(2).unwrap()));
                    i += 4;
                    continue;
                }
                's' => out.push_str(if in_class { "\\s\\x{1c}-\\x{1f}" } else { "[\\s\\x{1c}-\\x{1f}]" }),
                'S' if !in_class => out.push_str("[^\\s\\x{1c}-\\x{1f}]"),
                'Z' if !in_class => out.push_str("\\z"),
                'a' => out.push_str("\\x{7}"),
                'b' if in_class => out.push_str("\\x{8}"),
                'A' | 'b' | 'B' | 'd' | 'D' | 'w' | 'W' | 'S' | 'n' | 't' | 'r' | 'f' | 'v' => {
                    out.push('\\');
                    out.push(d);
                }
                '0'..='9' => {
                    out.push('\\');
                    out.push(d);
                }
                _ => push_escaped_literal(&mut out, d),
            }
            i += 2;
            continue;
        }
        if in_class {
            match c {
                ']' if i > class_start => {
                    in_class = false;
                    out.push(']');
                    if ci && !class_cased {
                        out.insert_str(class_out, "(?-i:");
                        out.push(')');
                    }
                }
                '[' | '&' | '~' => {
                    out.push('\\');
                    out.push(c);
                }
                '-' if chars.get(i + 1) == Some(&'-') => {
                    note_lit(Some('-' as u32), &mut prev_lit, &mut range_pending, &mut class_cased);
                    out.push_str("\\-")
                }
                '-' if i == class_start || chars.get(i + 1) == Some(&']') => {
                    note_lit(Some('-' as u32), &mut prev_lit, &mut range_pending, &mut class_cased);
                    out.push_str("\\-")
                }
                '-' if prev_lit.is_some() => {
                    range_pending = true;
                    out.push('-');
                }
                _ if c.is_whitespace() || (c as u32) < 0x20 => {
                    note_lit(Some(c as u32), &mut prev_lit, &mut range_pending, &mut class_cased);
                    out.push_str(&format!("\\x{{{:x}}}", c as u32))
                }
                _ => {
                    note_lit(Some(c as u32), &mut prev_lit, &mut range_pending, &mut class_cased);
                    out.push(c)
                }
            }
            i += 1;
            continue;
        }
        match c {
            '[' => {
                in_class = true;
                class_out = out.len();
                class_cased = false;
                prev_lit = None;
                range_pending = false;
                out.push('[');
                i += 1;
                if chars.get(i) == Some(&'^') {
                    out.push('^');
                    i += 1;
                }
                class_start = i;
                if chars.get(i) == Some(&']') {
                    note_lit(Some(']' as u32), &mut prev_lit, &mut range_pending, &mut class_cased);
                    out.push_str("\\]");
                    i += 1;
                }
                continue;
            }
            '$' => {
                if multiline {
                    out.push('$');
                } else {
                    out.push_str("(?=\\n?\\z)");
                }
            }
            '{' => {
                if let Some((n, q)) = quantifier_len(&chars, i) {
                    out.push_str(&q);
                    i += n;
                    continue;
                }
                out.push_str("\\{");
            }
            '}' => out.push_str("\\}"),
            '(' if chars.get(i + 1) == Some(&'?')
                && chars.get(i + 2) == Some(&'P')
                && chars.get(i + 3) == Some(&'<') =>
            {
                out.push_str("(?P<");
                i += 4;
                continue;
            }
            _ if c.is_whitespace() && c != ' ' => out.push_str(&format!("\\x{{{:x}}}", c as u32)),
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dollar_before_final_newline() {
        assert!(re(r"ab$").is_match("ab\n"));
        assert!(!re(r"ab$").is_match("ab\nc"));
        assert!(re_f(r"ab$", "m").is_match("ab\nc"));
    }

    #[test]
    fn class_literals() {
        assert!(re(r"[[]").is_match("["));
        assert!(re(r"[a--]").is_match("-"));
        assert!(re(r"x{").is_match("x{"));
        assert!(re(r"x{,2}y").is_match("xxy"));
    }
}
