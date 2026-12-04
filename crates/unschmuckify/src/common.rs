//! Small helpers several checkers share.

use crate::pyre::re;
use crate::pystr::{self, head, strip};

/// `dict(attrs).get(name)`: the last one wins; a valueless attribute is None.
pub fn attr<'a>(attrs: &'a [(String, Option<String>)], name: &str) -> Option<&'a str> {
    attrs.iter().rev().find(|(k, _)| k == name).and_then(|(_, v)| v.as_deref())
}

/// YAML front matter: the number of leading lines to skip.
pub fn front_matter(lines: &[&str]) -> usize {
    if !lines.is_empty() && strip(lines[0]) == "---" {
        (1..lines.len()).find(|&i| strip(lines[i]) == "---").map(|i| i + 1).unwrap_or(0)
    } else {
        0
    }
}

pub fn fence_of(s: &str) -> &str {
    head(s, 3)
}

/// The line holding `offset` carries `unschmuck-ok:` naming `rid` (or "all").
pub fn marker_exempts(line: &str, rid: &str) -> bool {
    match re(r"unschmuck-ok:\s*([\w ,-]+)").captures(line) {
        Some(c) => {
            let g = c.str(1);
            re(r"[\s,]+").split(g).contains(&rid) || g.contains("all")
        }
        None => false,
    }
}

pub fn looks_html(path: &str, text: &str) -> bool {
    let low = path.to_lowercase();
    low.ends_with(".html")
        || low.ends_with(".htm")
        || (path == "-" && {
            let h = head(pystr::lstrip(text), 15).to_lowercase();
            h.starts_with("<!doctype") || h.starts_with("<html")
        })
}
