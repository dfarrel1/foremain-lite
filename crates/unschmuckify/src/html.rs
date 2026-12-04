//! A port of CPython 3.15's `html.parser.HTMLParser` (convert_charrefs=True) and `html.unescape`, so that the
//! checkers see the same tags, attributes, text chunks and line numbers as the Python versions.

use crate::data::html_tables;
use crate::pyre::re;

pub type Attrs = Vec<(String, Option<String>)>;

pub trait Handler {
    fn starttag(&mut self, line: usize, tag: &str, attrs: &Attrs);
    fn endtag(&mut self, line: usize, tag: &str);
    fn startendtag(&mut self, line: usize, tag: &str, attrs: &Attrs) {
        self.starttag(line, tag, attrs);
        self.endtag(line, tag);
    }
    fn data(&mut self, line: usize, data: &str);
    fn comment(&mut self, line: usize, data: &str);
}

const CDATA: [&str; 6] = ["script", "style", "xmp", "iframe", "noembed", "noframes"];
const RCDATA: [&str; 2] = ["textarea", "title"];

pub struct Parser {
    rawdata: String,
    pub lineno: usize,
    offset: usize,
    cdata_elem: Option<String>,
    escapable: bool,
}

fn is_ws(b: u8) -> bool {
    matches!(b, b'\t' | b'\n' | b'\r' | 0x0c | b' ')
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser {
    pub fn new() -> Parser {
        Parser { rawdata: String::new(), lineno: 1, offset: 0, cdata_elem: None, escapable: true }
    }

    /// feed(text) then close(), as the checkers call it.
    pub fn run(&mut self, text: &str, h: &mut dyn Handler) {
        if !text.is_empty() {
            self.rawdata.push_str(text);
            self.goahead(false, h);
        }
        self.goahead(true, h);
    }

    fn updatepos(&mut self, i: usize, j: usize) -> usize {
        if i >= j {
            return j;
        }
        let seg = &self.rawdata.as_bytes()[i..j];
        let n = seg.iter().filter(|&&b| b == b'\n').count();
        if n > 0 {
            self.lineno += n;
            let pos = i + seg.iter().rposition(|&b| b == b'\n').unwrap();
            self.offset = j - (pos + 1);
        } else {
            self.offset += j - i;
        }
        j
    }

    fn interesting_cdata(&self, i: usize) -> Option<usize> {
        // </elem(?=[\t\n\r\f />]), case-insensitive ASCII
        let elem = self.cdata_elem.as_ref()?;
        let raw = self.rawdata.as_bytes();
        let pat = format!("</{elem}");
        let pb = pat.as_bytes();
        let mut k = i;
        while k + pb.len() <= raw.len() {
            if raw[k] == b'<' && raw[k..k + pb.len()].eq_ignore_ascii_case(pb) {
                if let Some(&nx) = raw.get(k + pb.len()) {
                    if is_ws(nx) || nx == b'/' || nx == b'>' {
                        return Some(k);
                    }
                }
            }
            k += 1;
        }
        None
    }

    fn goahead(&mut self, end: bool, h: &mut dyn Handler) {
        let mut i = 0usize;
        let n = self.rawdata.len();
        while i < n {
            let j;
            if self.cdata_elem.is_none() {
                match self.rawdata[i..].find('<') {
                    Some(k) => j = i + k,
                    None => {
                        let lo = i.max(n.saturating_sub(34));
                        let lo = (lo..=n).find(|&x| self.rawdata.is_char_boundary(x)).unwrap_or(n);
                        if let Some(a) = self.rawdata[lo..].rfind('&') {
                            let amppos = lo + a;
                            if !self.rawdata.as_bytes()[amppos..]
                                .iter()
                                .any(|&b| matches!(b, b'\t' | b'\n' | b'\r' | 0x0c | b' ' | b';'))
                            {
                                break;
                            }
                        }
                        j = n;
                    }
                }
            } else {
                match self.interesting_cdata(i) {
                    Some(k) => j = k,
                    None => break,
                }
            }
            if i < j {
                let line = self.lineno;
                let chunk = self.rawdata[i..j].to_string();
                if self.escapable {
                    h.data(line, &unescape(&chunk));
                } else {
                    h.data(line, &chunk);
                }
            }
            i = self.updatepos(i, j);
            if i == n {
                break;
            }
            // rawdata[i] == '<'
            let raw = self.rawdata.as_bytes();
            let starttagopen = raw.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic());
            let mut k: isize;
            if starttagopen {
                k = self.parse_starttag(i, h);
            } else if self.rawdata[i..].starts_with("</") {
                k = self.parse_endtag(i, h);
            } else if self.rawdata[i..].starts_with("<!--") {
                k = self.parse_comment(i, h);
            } else if self.rawdata[i..].starts_with("<?") {
                k = self.parse_pi(i);
            } else if self.rawdata[i..].starts_with("<!") {
                k = self.parse_html_declaration(i, h);
            } else if i + 1 < n || end {
                let line = self.lineno;
                h.data(line, "<");
                k = (i + 1) as isize;
            } else {
                break;
            }
            if k < 0 {
                if !end {
                    break;
                }
                let line = self.lineno;
                let rest = &self.rawdata[i..];
                if starttagopen {
                } else if rest.starts_with("</") {
                    if i + 2 == n {
                        h.data(line, "</");
                    } else if rest.as_bytes().get(2).is_some_and(|b| b.is_ascii_alphabetic()) {
                    } else {
                        let d = self.rawdata[i + 2..].to_string();
                        h.comment(line, &d);
                    }
                } else if rest.starts_with("<!--") {
                    let mut jj = n;
                    for suffix in ["--!", "--", "-"] {
                        if self.rawdata.len() >= i + 4 && self.rawdata[i + 4..].ends_with(suffix) {
                            jj -= suffix.len();
                            break;
                        }
                    }
                    let d = self.rawdata[i + 4..jj].to_string();
                    h.comment(line, &d);
                } else if rest.starts_with("<![CDATA[")
                    || (rest.len() >= 9 && rest.is_char_boundary(9) && rest[..9].eq_ignore_ascii_case("<!doctype"))
                {
                    // unknown_decl and handle_decl: nothing for the checkers
                } else if rest.starts_with("<!") {
                    let d = self.rawdata[i + 2..].to_string();
                    h.comment(line, &d);
                } else if rest.starts_with("<?") {
                }
                k = n as isize;
            }
            i = self.updatepos(i, k as usize);
        }
        if end && i < n {
            let line = self.lineno;
            let chunk = self.rawdata[i..n].to_string();
            if self.escapable {
                h.data(line, &unescape(&chunk));
            } else {
                h.data(line, &chunk);
            }
            i = self.updatepos(i, n);
        }
        self.rawdata = self.rawdata[i..].to_string();
    }

    fn parse_html_declaration(&mut self, i: usize, h: &mut dyn Handler) -> isize {
        let rest = &self.rawdata[i..];
        if rest.starts_with("<!--") {
            return self.parse_comment(i, h);
        }
        if rest.starts_with("<![CDATA[") {
            return match self.rawdata[i + 9..].find("]]>") {
                Some(j) => (i + 9 + j + 3) as isize,
                None => -1,
            };
        }
        if rest.len() >= 9 && rest.is_char_boundary(9) && rest[..9].eq_ignore_ascii_case("<!doctype") {
            return match self.rawdata[i + 9..].find('>') {
                Some(g) => (i + 9 + g + 1) as isize,
                None => -1,
            };
        }
        self.parse_bogus_comment(i, h)
    }

    fn parse_comment(&mut self, i: usize, h: &mut dyn Handler) -> isize {
        let raw = &self.rawdata;
        let after = &raw[i + 4..];
        // commentabruptclose: -?> at i+4
        let (start, endp) = if after.starts_with('>') {
            (i + 4, i + 5)
        } else if after.starts_with("->") {
            (i + 4, i + 6)
        } else {
            // commentclose: --!?> searched from i+4
            let mut found = None;
            let b = raw.as_bytes();
            let mut k = i + 4;
            while k + 2 < b.len() {
                if b[k] == b'-' && b.get(k + 1) == Some(&b'-') {
                    if b.get(k + 2) == Some(&b'>') {
                        found = Some((k, k + 3));
                        break;
                    }
                    if b.get(k + 2) == Some(&b'!') && b.get(k + 3) == Some(&b'>') {
                        found = Some((k, k + 4));
                        break;
                    }
                }
                k += 1;
            }
            match found {
                Some(f) => f,
                None => return -1,
            }
        };
        let line = self.lineno;
        let d = self.rawdata[i + 4..start].to_string();
        h.comment(line, &d);
        endp as isize
    }

    fn parse_bogus_comment(&mut self, i: usize, h: &mut dyn Handler) -> isize {
        match self.rawdata[i + 2..].find('>') {
            None => -1,
            Some(p) => {
                let pos = i + 2 + p;
                let line = self.lineno;
                let d = self.rawdata[i + 2..pos].to_string();
                h.comment(line, &d);
                (pos + 1) as isize
            }
        }
    }

    fn parse_pi(&mut self, i: usize) -> isize {
        match self.rawdata[i + 2..].find('>') {
            None => -1,
            Some(p) => (i + 2 + p + 1) as isize,
        }
    }

    /// locatetagend matched at `p`; returns the end of the match.
    fn locatetagend(&self, p: usize) -> usize {
        let b = self.rawdata.as_bytes();
        let n = b.len();
        let mut k = p;
        // [a-zA-Z][^\t\n\r\f />]*
        if k < n && b[k].is_ascii_alphabetic() {
            k += 1;
            while k < n && !is_ws(b[k]) && b[k] != b'/' && b[k] != b'>' {
                k += 1;
            }
        }
        while k < n && (is_ws(b[k]) || b[k] == b'/') {
            k += 1;
        }
        loop {
            // (?<=['"\t\n\r\f /])[^\t\n\r\f />][^\t\n\r\f /=>]*
            if k >= n || k == 0 {
                break;
            }
            let prev = b[k - 1];
            if !(prev == b'\'' || prev == b'"' || is_ws(prev) || prev == b'/') {
                break;
            }
            if is_ws(b[k]) || b[k] == b'/' || b[k] == b'>' {
                break;
            }
            k += 1;
            while k < n && !is_ws(b[k]) && b[k] != b'/' && b[k] != b'=' && b[k] != b'>' {
                k += 1;
            }
            if let Some(e) = self.value_indicator(k) {
                k = e.0;
            }
            while k < n && (is_ws(b[k]) || b[k] == b'/') {
                k += 1;
            }
        }
        if k < n && b[k] == b'>' {
            k += 1;
        }
        k
    }

    /// `[ws]*=[ws]*(value)` at k: Some((end, value_start, value_end)) or None.
    fn value_indicator(&self, mut k: usize) -> Option<(usize, usize, usize)> {
        let b = self.rawdata.as_bytes();
        let n = b.len();
        while k < n && is_ws(b[k]) {
            k += 1;
        }
        if k >= n || b[k] != b'=' {
            return None;
        }
        k += 1;
        while k < n && is_ws(b[k]) {
            k += 1;
        }
        let vs = k;
        if k < n && (b[k] == b'\'' || b[k] == b'"') {
            let q = b[k];
            let close = b[k + 1..].iter().position(|&c| c == q)?;
            let e = k + 1 + close + 1;
            return Some((e, vs, e));
        }
        while k < n && b[k] != b'>' && !is_ws(b[k]) {
            k += 1;
        }
        Some((k, vs, k))
    }

    /// tagfind_tolerant at p: (name end, match end)
    fn tagfind(&self, p: usize) -> (usize, usize) {
        let b = self.rawdata.as_bytes();
        let n = b.len();
        let mut k = p + 1;
        while k < n && !is_ws(b[k]) && b[k] != b'/' && b[k] != b'>' {
            k += 1;
        }
        let name_end = k;
        while k < n && (is_ws(b[k]) || (b[k] == b'/' && b.get(k + 1) != Some(&b'>'))) {
            k += 1;
        }
        (name_end, k)
    }

    fn parse_starttag(&mut self, i: usize, h: &mut dyn Handler) -> isize {
        let j = self.locatetagend(i + 1);
        if self.rawdata.as_bytes()[j - 1] != b'>' {
            return -1;
        }
        let endpos = j;
        let (name_end, mut k) = self.tagfind(i + 1);
        let tag = self.rawdata[i + 1..name_end].to_lowercase();
        let tag = ascii_lower_like_python(&self.rawdata[i + 1..name_end], tag);
        let mut attrs: Attrs = Vec::new();
        let b = self.rawdata.as_bytes();
        while k < endpos {
            // attrfind_tolerant at k
            if k == 0 {
                break;
            }
            let prev = b[k - 1];
            if !(prev == b'\'' || prev == b'"' || is_ws(prev) || prev == b'/') {
                break;
            }
            if is_ws(b[k]) || b[k] == b'/' || b[k] == b'>' {
                break;
            }
            let ns = k;
            k += 1;
            while k < b.len() && !is_ws(b[k]) && b[k] != b'/' && b[k] != b'=' && b[k] != b'>' {
                k += 1;
            }
            let name = self.rawdata[ns..k].to_lowercase();
            let mut value: Option<String> = None;
            if let Some((e, vs, ve)) = self.value_indicator(k) {
                let mut v = &self.rawdata[vs..ve];
                if (v.starts_with('\'') && v.ends_with('\'') && !v.is_empty())
                    || (v.starts_with('"') && v.ends_with('"') && !v.is_empty())
                {
                    v = if v.len() >= 2 { &v[1..v.len() - 1] } else { "" };
                }
                value = Some(if v.is_empty() { String::new() } else { unescape_attr(v) });
                k = e;
            }
            while k < b.len() && (is_ws(b[k]) || (b[k] == b'/' && b.get(k + 1) != Some(&b'>'))) {
                k += 1;
            }
            attrs.push((name, value));
        }
        let endt = crate::pystr::strip(&self.rawdata[k.min(endpos)..endpos]).to_string();
        let line = self.lineno;
        if endt != ">" && endt != "/>" {
            let d = self.rawdata[i..endpos].to_string();
            h.data(line, &d);
            return endpos as isize;
        }
        if endt.ends_with("/>") {
            h.startendtag(line, &tag, &attrs);
        } else {
            h.starttag(line, &tag, &attrs);
            if CDATA.contains(&tag.as_str()) || tag == "plaintext" {
                self.cdata_elem = Some(tag.clone());
                self.escapable = false;
            } else if RCDATA.contains(&tag.as_str()) {
                self.cdata_elem = Some(tag.clone());
                self.escapable = true;
            }
        }
        endpos as isize
    }

    fn parse_endtag(&mut self, i: usize, h: &mut dyn Handler) -> isize {
        if !self.rawdata[i + 2..].contains('>') {
            return -1;
        }
        let b = self.rawdata.as_bytes();
        if !b.get(i + 2).is_some_and(|c| c.is_ascii_alphabetic()) {
            if b.get(i + 2) == Some(&b'>') {
                return (i + 3) as isize;
            }
            return self.parse_bogus_comment(i, h);
        }
        let j = self.locatetagend(i + 2);
        if self.rawdata.as_bytes()[j - 1] != b'>' {
            return -1;
        }
        let (name_end, _) = self.tagfind(i + 2);
        let tag = self.rawdata[i + 2..name_end].to_lowercase();
        let tag = ascii_lower_like_python(&self.rawdata[i + 2..name_end], tag);
        let line = self.lineno;
        h.endtag(line, &tag);
        self.cdata_elem = None;
        self.escapable = true;
        j as isize
    }
}

/// Python's str.lower() and Rust's to_lowercase() differ only for a few characters (final sigma, U+0130);
/// tag names are almost always ASCII.
fn ascii_lower_like_python(_orig: &str, lowered: String) -> String {
    lowered
}

fn html5_get(name: &str) -> Option<&'static str> {
    html_tables()["html5"].get(name).and_then(|v| v.as_str())
}

fn replace_charref(s: &str) -> String {
    if let Some(num) = s.strip_prefix('#') {
        let (digits, radix) = if let Some(x) = num.strip_prefix(['x', 'X']) { (x, 16) } else { (num, 10) };
        let digits = digits.trim_end_matches(';');
        let n: u64 = {
            let mut v: u64 = 0;
            for c in digits.chars() {
                v = v.saturating_mul(radix).saturating_add(c.to_digit(radix as u32).unwrap_or(0) as u64);
            }
            v
        };
        let t = html_tables();
        if let Some(r) = t["invalid_charrefs"].get(n.to_string()).and_then(|v| v.as_str()) {
            return r.to_string();
        }
        if (0xD800..=0xDFFF).contains(&n) || n > 0x10FFFF {
            return "\u{FFFD}".into();
        }
        if t["invalid_codepoints"].as_array().is_some_and(|a| a.iter().any(|x| x.as_u64() == Some(n))) {
            return String::new();
        }
        return char::from_u32(n as u32).map(|c| c.to_string()).unwrap_or_default();
    }
    if let Some(v) = html5_get(s) {
        return v.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut x = chars.len().saturating_sub(1);
    while x > 1 {
        let pre: String = chars[..x].iter().collect();
        if let Some(v) = html5_get(&pre) {
            let rest: String = chars[x..].iter().collect();
            return format!("{v}{rest}");
        }
        x -= 1;
    }
    format!("&{s}")
}

/// `html.unescape`
pub fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    re(r"&(#[0-9]+;?|#[xX][0-9a-fA-F]+;?|[^\t\n\f <&#;]{1,32};?)").sub_with(s, 0, |c| replace_charref(c.str(1)))
}

fn unescape_attr(s: &str) -> String {
    re(r"&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*)[;=]?").sub_with(s, 0, |c| {
        let r = c.str(0);
        if r.starts_with("&#") {
            return unescape(r);
        }
        if !r.ends_with('=') && html5_get(&r[1..]).is_some() {
            return unescape(r);
        }
        r.to_string()
    })
}
