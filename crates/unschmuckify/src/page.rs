//! `check-page`: HTML pages and SVG figures (skills/unschmuckify-ui/scripts/check-page).

use crate::data::{self, konst, rx, strs};
use crate::host::{is_off, Host, Out};
use crate::html::{Attrs, Handler, Parser};
use crate::pyre::{re, re_f, re_i};
use crate::pystr::{chars_from, cut60, fmt_g, parse_float, py_round, strip};
use std::collections::HashSet;

const N: &str = "check-page";
const FAIL: &str = "FAIL";
const WARN: &str = "WARN";

fn set(var: &str) -> Vec<&'static str> {
    strs(konst(N, var))
}

pub fn marker_ids(s: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for c in rx(N, "MARKER").finditer(s) {
        for t in re(r"[\s,]+").split(c.str(1)) {
            if !t.is_empty() {
                out.insert(t.to_string());
            }
        }
    }
    for c in re(r"unschmuck-ok-([a-z][\w-]*)").finditer(s) {
        out.insert(c.str(1).to_string());
    }
    out
}

struct Node {
    tag: String,
    attrs: Vec<(String, String)>,
    line: usize,
    parent: Option<usize>,
    children: Vec<usize>,
    text: Vec<String>,
    exempt: HashSet<String>,
    svg: bool,
}

impl Node {
    fn get(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }
    fn has(&self, k: &str) -> bool {
        self.attrs.iter().any(|(a, _)| a == k)
    }
    fn a(&self, k: &str) -> &str {
        self.get(k).unwrap_or("")
    }
    fn classes(&self) -> Vec<&str> {
        self.a("class").split(crate::pystr::is_space).filter(|s| !s.is_empty()).collect()
    }
}

struct Tree {
    nodes: Vec<Node>, // nodes[0] is #root
    notext: Vec<&'static str>,
}

impl Tree {
    fn full_text(&self, i: usize) -> String {
        let n = &self.nodes[i];
        let mut parts: Vec<String> = n.text.clone();
        for &c in &n.children {
            if !self.notext.contains(&self.nodes[c].tag.as_str()) {
                parts.push(self.full_text(c));
            }
        }
        strip(&parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")).to_string()
    }
    fn ancestors(&self, i: usize) -> Vec<usize> {
        let mut out = vec![];
        let mut p = self.nodes[i].parent;
        while let Some(x) = p {
            out.push(x);
            p = self.nodes[x].parent;
        }
        out
    }
    fn walk(&self, i: usize, out: &mut Vec<usize>) {
        for &c in &self.nodes[i].children {
            out.push(c);
            self.walk(c, out);
        }
    }
}

struct PageParser {
    tree: Tree,
    stack: Vec<usize>,
    order: Vec<usize>,
    css: Vec<(usize, String, bool)>,
    pending: HashSet<String>,
    markers: HashSet<String>,
    void: Vec<&'static str>,
    autoclose: Vec<&'static str>,
}

impl PageParser {
    fn open(&mut self, line: usize, tag: &str, attrs: &Attrs) -> usize {
        let mut top = *self.stack.last().unwrap();
        if self.autoclose.contains(&tag) && self.tree.nodes[top].tag == tag {
            self.stack.pop();
            top = *self.stack.last().unwrap();
        }
        let mut a: Vec<(String, String)> = vec![];
        for (k, v) in attrs {
            let v = v.clone().unwrap_or_default();
            match a.iter_mut().find(|(x, _)| x == k) {
                Some(e) => e.1 = v,
                None => a.push((k.clone(), v)),
            }
        }
        let parent = &self.tree.nodes[top];
        let mut exempt = parent.exempt.clone();
        let svg = tag == "svg" || parent.svg;
        exempt.extend(self.pending.drain());
        for (_, v) in &a {
            let ids = marker_ids(v);
            exempt.extend(ids.iter().cloned());
            self.markers.extend(ids);
        }
        let style = a.iter().find(|(k, _)| k == "style").map(|(_, v)| v.clone());
        let idx = self.tree.nodes.len();
        self.tree.nodes.push(Node {
            tag: tag.into(),
            attrs: a,
            line,
            parent: Some(top),
            children: vec![],
            text: vec![],
            exempt,
            svg,
        });
        self.tree.nodes[top].children.push(idx);
        self.order.push(idx);
        if let Some(st) = style {
            self.css.push((line, format!("x{{{st}}}"), svg));
        }
        idx
    }
}

impl Handler for PageParser {
    fn starttag(&mut self, line: usize, tag: &str, attrs: &Attrs) {
        let n = self.open(line, tag, attrs);
        if !self.void.contains(&tag) {
            self.stack.push(n);
        }
    }
    fn startendtag(&mut self, line: usize, tag: &str, attrs: &Attrs) {
        self.open(line, tag, attrs);
    }
    fn endtag(&mut self, _line: usize, tag: &str) {
        for i in (1..self.stack.len()).rev() {
            if self.tree.nodes[self.stack[i]].tag == tag {
                self.stack.truncate(i);
                return;
            }
        }
    }
    fn data(&mut self, line: usize, data: &str) {
        let top = *self.stack.last().unwrap();
        if self.tree.nodes[top].tag == "style" {
            let svg = self.tree.nodes[top].svg;
            self.css.push((line, data.to_string(), svg));
            self.markers.extend(marker_ids(data));
            return;
        }
        let s = strip(data);
        if !s.is_empty() {
            self.tree.nodes[top].text.push(s.to_string());
        }
    }
    fn comment(&mut self, _line: usize, data: &str) {
        let ids = marker_ids(data);
        self.pending.extend(ids.iter().cloned());
        self.markers.extend(ids);
    }
}

// ---------------------------------------------------------------- CSS

struct Decl {
    line: usize,
    sel: String,
    prop: String,
    val: String,
    in_svg: bool,
}

fn css_decls(blocks: &[(usize, String, bool)]) -> Vec<Decl> {
    let mut out = vec![];
    for (start, text, in_svg) in blocks {
        let clean = re_f(r"/\*.*?\*/", "s")
            .sub_with(text, 0, |c| c.str(0).chars().map(|ch| if ch == '\n' { '\n' } else { ' ' }).collect());
        for rule in re(r"([^{}]*)\{([^{}]*)\}").finditer(&clean) {
            let sel = strip(rule.str(1)).to_string();
            let g2 = rule.get(2).unwrap();
            for d in re(r"([\w-]+)\s*:\s*([^;]+)").finditer(g2.text) {
                let off = g2.start + d.m0().start;
                let line = start + clean.as_bytes()[..off].iter().filter(|&&b| b == b'\n').count();
                out.push(Decl {
                    line,
                    sel: sel.clone(),
                    prop: d.str(1).to_lowercase(),
                    val: strip(d.str(2)).to_string(),
                    in_svg: *in_svg,
                });
            }
        }
    }
    out
}

fn to_px(num: &str, unit: &str) -> f64 {
    let n = parse_float(num);
    let f = match unit.to_lowercase().as_str() {
        "px" => 1.0,
        "rem" | "em" => 16.0,
        "pt" => 4.0 / 3.0,
        _ => 1.0,
    };
    n * f
}

fn norm_color(c: &str) -> String {
    let c = c.to_lowercase().replace(' ', "");
    if let Some(h) = c.strip_prefix('#') {
        let h = if h.chars().count() == 3 || h.chars().count() == 4 {
            h.chars().flat_map(|ch| [ch, ch]).collect()
        } else {
            h.to_string()
        };
        return format!("#{h}");
    }
    c
}

fn split_top(value: &str) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0i64;
    let mut cur = String::new();
    for ch in value.chars() {
        depth += i64::from(ch == '(');
        depth -= i64::from(ch == ')');
        if ch == ',' && depth == 0 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    out
}

fn last_simple(s: &str) -> String {
    re(r"[\s>+~]+").split(s).last().copied().unwrap_or("").to_string()
}

fn svg_selector(sel: &str, svg_classes: &HashSet<String>, html_classes: &HashSet<String>) -> bool {
    let parts: Vec<&str> = sel.split(',').map(strip).filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return false;
    }
    let svg_only = set("SVG_ONLY");
    for s in parts {
        let last = last_simple(s);
        let tag = re(r"^[a-z]+").match_m(&last).map(|m| m.text.to_string());
        let cls: HashSet<String> = re(r"\.([\w-]+)").finditer(&last).iter().map(|c| c.str(1).to_string()).collect();
        if tag.as_deref().is_some_and(|t| svg_only.contains(&t)) {
            continue;
        }
        if !cls.is_empty() && cls.is_subset(svg_classes) && cls.is_disjoint(html_classes) {
            continue;
        }
        if s.starts_with("svg") || format!(" {s} ").contains(" svg ") {
            continue;
        }
        return false;
    }
    true
}

fn num(v: Option<&str>, default: f64) -> f64 {
    match re(r"\s*(-?\d*\.?\d+)").captures(v.unwrap_or("")).filter(|c| c.m0().start == 0) {
        Some(c) => parse_float(c.str(1)),
        None => default,
    }
}

pub type PHit = (usize, &'static str, &'static str, String);

struct Checker<'a> {
    lines: Vec<&'a str>,
    markers: &'a HashSet<String>,
    hits: Vec<PHit>,
}

impl Checker<'_> {
    fn hit(
        &mut self,
        line: usize,
        sev: &'static str,
        rid: &'static str,
        m: &str,
        node: Option<&Node>,
        aggregate: bool,
    ) {
        if let Some(n) = node {
            if n.exempt.contains(rid) || n.exempt.contains("all") {
                return;
            }
        }
        if aggregate && (self.markers.contains(rid) || self.markers.contains("all")) {
            return;
        }
        let src = if line > 0 && line <= self.lines.len() { self.lines[line - 1] } else { "" };
        let ids = marker_ids(src);
        if ids.contains(rid) || ids.contains("all") {
            return;
        }
        let m = strip(&re(r"\s+").sub(" ", m, 0)).to_string();
        self.hits.push((line, sev, rid, cut60(&m)));
    }
}

const HEADS: [&str; 8] = ["h1", "h2", "h3", "h4", "h5", "h6", "button", "summary"];

pub fn check(text: &str, is_svg_file: bool) -> Vec<PHit> {
    let mut p = PageParser {
        tree: Tree {
            nodes: vec![Node {
                tag: "#root".into(),
                attrs: vec![],
                line: 1,
                parent: None,
                children: vec![],
                text: vec![],
                exempt: HashSet::new(),
                svg: false,
            }],
            notext: set("NOTEXT"),
        },
        stack: vec![0],
        order: vec![],
        css: vec![],
        pending: HashSet::new(),
        markers: HashSet::new(),
        void: set("VOID"),
        autoclose: set("AUTOCLOSE"),
    };
    let mut parser = Parser::new();
    parser.run(text, &mut p);
    let tree = &p.tree;
    let nodes = &p.order;
    let nd = |i: usize| &tree.nodes[i];
    let notext = set("NOTEXT");
    let mut ck = Checker { lines: text.split('\n').collect(), markers: &p.markers, hits: vec![] };
    let decls = css_decls(&p.css);
    let mut svg_classes = HashSet::new();
    let mut html_classes = HashSet::new();
    for &i in nodes {
        for c in nd(i).classes() {
            if nd(i).svg {
                svg_classes.insert(c.to_string());
            } else {
                html_classes.insert(c.to_string());
            }
        }
    }

    // gradients
    let gradient = rx(N, "GRADIENT");
    let mut grads: Vec<usize> = vec![];
    for d in &decls {
        for _ in gradient.finditer(&d.val) {
            grads.push(d.line);
        }
        if (d.prop == "background-clip" || d.prop == "-webkit-background-clip") && d.val.to_lowercase().contains("text")
        {
            ck.hit(d.line, FAIL, "gradient-soup", &format!("{}: {}", d.prop, d.val), None, false);
        }
        if d.prop == "-webkit-text-fill-color" && d.val.to_lowercase().contains("transparent") {
            ck.hit(d.line, FAIL, "gradient-soup", &format!("{}: {}", d.prop, d.val), None, false);
        }
    }
    let svg_grads: Vec<usize> =
        nodes.iter().copied().filter(|&i| nd(i).tag == "lineargradient" || nd(i).tag == "radialgradient").collect();
    let total = grads.len() + svg_grads.len();
    if total > 3 {
        let first = grads.iter().copied().chain(svg_grads.iter().map(|&i| nd(i).line)).min().unwrap();
        ck.hit(first, WARN, "gradient-soup", &format!("{total} gradients"), None, true);
    }

    // emoji
    let emoji = rx(N, "EMOJI");
    for &i in nodes {
        let n = nd(i);
        if notext.contains(&n.tag.as_str()) || n.svg {
            continue;
        }
        let own = n.text.join(" ");
        if HEADS.contains(&n.tag.as_str()) || n.get("role") == Some("button") {
            let t = tree.full_text(i);
            if emoji.is_match(&t) {
                ck.hit(n.line, FAIL, "emoji-icons", &format!("<{}> {t}", n.tag), Some(n), false);
            }
            continue;
        }
        if tree.ancestors(i).iter().any(|&a| HEADS.contains(&nd(a).tag.as_str())) {
            continue;
        }
        let t = tree.full_text(i);
        if n.tag == "li" && !t.is_empty() && emoji.matches(&t).is_some() {
            ck.hit(n.line, WARN, "emoji-icons", &format!("<li> {t}"), Some(n), false);
        } else if !own.is_empty() && n.children.is_empty() && strip(&emoji.sub("", &own, 0)).is_empty() && n.tag != "li"
        {
            let parent_li =
                n.parent.is_some_and(|pi| nd(pi).tag == "li" && emoji.matches(&tree.full_text(pi)).is_some());
            if !parent_li {
                ck.hit(n.line, WARN, "emoji-icons", &format!("<{}> {own}", n.tag), Some(n), false);
            }
        }
    }

    // cards
    let card_token = rx(N, "CARD_TOKEN");
    let is_card = |i: usize| !nd(i).svg && nd(i).classes().iter().any(|c| card_token.matches(c).is_some());
    let cards: Vec<usize> = nodes.iter().copied().filter(|&i| is_card(i)).collect();
    for &i in &cards {
        if let Some(outer) = tree.ancestors(i).into_iter().find(|&a| is_card(a)) {
            ck.hit(
                nd(i).line,
                FAIL,
                "card-soup",
                &format!("class=\"{}\" inside line {}", nd(i).a("class"), nd(outer).line),
                Some(nd(i)),
                false,
            );
        }
    }
    if cards.len() > 12 {
        ck.hit(
            nd(cards[12]).line,
            WARN,
            "card-soup",
            &format!("{} card, tile or panel elements", cards.len()),
            None,
            true,
        );
    }

    // spacing, type sizes, colors, shadows
    let spacing_prop = rx(N, "SPACING_PROP");
    let length = rx(N, "LENGTH");
    let color = rx(N, "COLOR");
    let mut spacing: Vec<(f64, usize)> = vec![];
    let mut sizes: Vec<(f64, usize)> = vec![];
    let mut colors: Vec<(String, usize)> = vec![];
    let mut shadows: Vec<(String, usize)> = vec![];
    fn setdefault_f(v: &mut Vec<(f64, usize)>, k: f64, line: usize) {
        if !v.iter().any(|(x, _)| *x == k) {
            v.push((k, line));
        }
    }
    fn setdefault_s(v: &mut Vec<(String, usize)>, k: String, line: usize) {
        if !v.iter().any(|(x, _)| *x == k) {
            v.push((k, line));
        }
    }
    for d in &decls {
        if spacing_prop.matches(&d.prop).is_some() {
            for c in length.finditer(&d.val) {
                let v = py_round(to_px(c.str(1), c.str(2)).abs() * 2.0, 0) / 2.0;
                if v != 0.0 {
                    setdefault_f(&mut spacing, v, d.line);
                }
            }
        }
        if d.prop == "font-size" || d.prop == "font" {
            let first = d.val.split('/').next().unwrap_or("");
            if let Some(c) = length.finditer(first).into_iter().next() {
                let px = py_round(to_px(c.str(1), c.str(2)), 1);
                setdefault_f(&mut sizes, px, d.line);
                let svgish = d.in_svg || is_svg_file || svg_selector(&d.sel, &svg_classes, &html_classes);
                if px < 12.0 && !svgish {
                    let m = if d.sel != "x" {
                        format!("{} {{{}: {}}}", d.sel, d.prop, d.val)
                    } else {
                        format!("{}: {}", d.prop, d.val)
                    };
                    ck.hit(d.line, FAIL, "tiny-text", &m, None, false);
                }
            }
        }
        for c in color.find_strs(&d.val) {
            setdefault_s(&mut colors, norm_color(c), d.line);
        }
        let low = d.val.to_lowercase();
        if d.prop == "box-shadow" && !["none", "inherit", "initial", "unset"].contains(&low.as_str()) {
            setdefault_s(&mut shadows, d.val.clone(), d.line);
            for sh in split_top(&d.val) {
                let toks = re(r"\([^)]*\)").sub(" ", &sh, 0);
                let lens: Vec<f64> = toks
                    .split(crate::pystr::is_space)
                    .filter(|t| !t.is_empty())
                    .filter_map(|t| re_i(r"^(-?\d*\.?\d+)(px|rem|em)?$").captures(t))
                    .map(|c| to_px(c.str(1), c.get(2).map(|m| m.text).unwrap_or("px")))
                    .collect();
                if lens.len() >= 3 && lens[2] >= 20.0 {
                    ck.hit(d.line, WARN, "heavy-shadow", &format!("box-shadow: {}", d.val), None, false);
                    break;
                }
            }
        }
    }
    for &i in nodes {
        for a in ["fill", "stroke", "stop-color", "color", "bgcolor"] {
            for c in color.find_strs(nd(i).a(a)) {
                setdefault_s(&mut colors, norm_color(c), nd(i).line);
            }
        }
    }
    let agg_f =
        |ck: &mut Checker, store: &[(f64, usize)], limit: usize, sev: &'static str, rid: &'static str, unit: &str| {
            if store.len() > limit {
                let mut vals: Vec<f64> = store.iter().map(|x| x.0).collect();
                vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let mut ls: Vec<usize> = store.iter().map(|x| x.1).collect();
                ls.sort();
                let shown = vals.iter().map(|v| format!("{}{unit}", fmt_g(*v))).collect::<Vec<_>>().join(", ");
                ck.hit(ls[limit], sev, rid, &format!("{} values: {shown}", store.len()), None, true);
            }
        };
    if spacing.len() > 14 {
        agg_f(&mut ck, &spacing, 14, FAIL, "inconsistent-spacing", "px");
    } else {
        agg_f(&mut ck, &spacing, 8, WARN, "inconsistent-spacing", "px");
    }
    agg_f(&mut ck, &sizes, 6, WARN, "too-many-type-sizes", "px");
    if colors.len() > 12 {
        let mut vals: Vec<&String> = colors.iter().map(|x| &x.0).collect();
        vals.sort();
        let mut ls: Vec<usize> = colors.iter().map(|x| x.1).collect();
        ls.sort();
        let shown = vals.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ");
        ck.hit(ls[12], WARN, "too-many-colors", &format!("{} values: {shown}", colors.len()), None, true);
    }
    if shadows.len() > 4 {
        let mut ls: Vec<usize> = shadows.iter().map(|x| x.1).collect();
        ls.sort();
        ck.hit(ls[4], WARN, "heavy-shadow", &format!("{} distinct box-shadows", shadows.len()), None, true);
    }

    // placeholder copy and fake KPIs
    let placeholder = rx(N, "PLACEHOLDER");
    let kpi = rx(N, "KPI");
    let context = rx(N, "CONTEXT");
    for &i in nodes {
        let n = nd(i);
        if notext.contains(&n.tag.as_str()) || tree.ancestors(i).iter().any(|&a| notext.contains(&nd(a).tag.as_str())) {
            continue;
        }
        let own = n.text.join(" ");
        let mut srcs: Vec<&str> = vec![&own];
        for a in ["placeholder", "value", "alt", "title", "content", "aria-label"] {
            srcs.push(n.a(a));
        }
        for src in srcs {
            if let Some(m) = placeholder.search(src) {
                ck.hit(n.line, FAIL, "placeholder-copy", chars_from(src, m.start, 40), Some(n), false);
                break;
            }
        }
        for c in kpi.finditer(&own) {
            let mt = c.str(0);
            let scope = match n.parent {
                Some(pi) if nd(pi).tag != "#root" => pi,
                _ => i,
            };
            let mut ctx = tree.full_text(scope);
            ctx.push(' ');
            let mut extra = vec![];
            for x in [i, scope] {
                for a in ["title", "aria-label"] {
                    extra.push(nd(x).a(a));
                }
            }
            ctx.push_str(&extra.join(" "));
            if let Some(t) = tree.ancestors(i).into_iter().find(|&a| nd(a).tag == "table") {
                ctx.push(' ');
                ctx.push_str(&tree.full_text(t));
            }
            if !context.is_match(&ctx.replace(mt, " ")) {
                ck.hit(n.line, WARN, "fake-dashboard", mt, Some(n), false);
            }
        }
    }

    check_svg(tree, nodes, &decls, &mut ck);
    let mut hits = ck.hits;
    hits.sort_by_key(|h| (h.0, h.1 != FAIL));
    hits
}

fn translate_of(tree: &Tree, i: usize) -> (f64, f64) {
    let (mut dx, mut dy) = (0.0, 0.0);
    let mut chain = vec![i];
    chain.extend(tree.ancestors(i));
    for a in chain {
        if let Some(c) = re(r"translate\(\s*(-?[\d.]+)[\s,]*(-?[\d.]+)?").captures(tree.nodes[a].a("transform")) {
            dx += parse_float(c.str(1));
            dy += c.get(2).map(|m| parse_float(m.text)).unwrap_or(0.0);
        }
    }
    (dx, dy)
}

fn check_svg(tree: &Tree, nodes: &[usize], decls: &[Decl], ck: &mut Checker) {
    let nd = |i: usize| &tree.nodes[i];
    let svg_nodes: Vec<usize> = nodes.iter().copied().filter(|&i| nd(i).svg).collect();
    if svg_nodes.is_empty() {
        return;
    }
    let length = rx(N, "LENGTH");
    let mut class_size: std::collections::HashMap<String, f64> = Default::default();
    let mut tag_size: std::collections::HashMap<String, f64> = Default::default();
    for d in decls {
        if d.prop != "font-size" || d.sel == "x" {
            continue;
        }
        let size = match length.search(&d.val) {
            Some(_) => {
                let c = length.captures(&d.val).unwrap();
                Some(to_px(c.str(1), c.str(2)))
            }
            None => {
                if re(r"\s*\d").matches(&d.val).is_some() {
                    Some(num(Some(&d.val), 0.0))
                } else {
                    None
                }
            }
        };
        let Some(size) = size else { continue };
        for s in d.sel.split(',') {
            let last = last_simple(strip(s));
            for c in re(r"\.([\w-]+)").finditer(&last) {
                class_size.insert(c.str(1).to_string(), size);
            }
            if let Some(t) = re(r"^[a-z]+").match_m(&last) {
                tag_size.insert(t.text.to_string(), size);
            }
        }
    }
    let font_size = |i: usize| -> f64 {
        let mut chain = vec![i];
        chain.extend(tree.ancestors(i));
        for a in chain {
            let n = nd(a);
            if let Some(c) = re(r"font-size\s*:\s*([^;]+)").captures(n.a("style")) {
                return num(Some(c.str(1)), 16.0);
            }
            if n.has("font-size") {
                return num(n.get("font-size"), 16.0);
            }
            for c in n.classes() {
                if let Some(v) = class_size.get(c) {
                    return *v;
                }
            }
            if let Some(v) = tag_size.get(&n.tag) {
                return *v;
            }
            if n.tag == "svg" {
                break;
            }
        }
        16.0
    };

    let texts: Vec<usize> = svg_nodes.iter().copied().filter(|&i| nd(i).tag == "text").collect();
    let mut boxes: Vec<(f64, f64, f64, f64, usize, String)> = vec![];
    for &t in &texts {
        let fs = font_size(t);
        if fs < 11.0 {
            ck.hit(
                nd(t).line,
                WARN,
                "svg-tiny-text",
                &format!("{} units: {}", fmt_g(fs), tree.full_text(t)),
                Some(nd(t)),
                false,
            );
        }
        let positioned: Vec<usize> = nd(t)
            .children
            .iter()
            .copied()
            .filter(|&c| nd(c).tag == "tspan" && (nd(c).has("y") || nd(c).has("dy")))
            .collect();
        let parts = if positioned.is_empty() { vec![t] } else { positioned };
        let (dx, dy) = translate_of(tree, t);
        let x0 = num(nd(t).get("x"), 0.0);
        let y0 = num(nd(t).get("y"), 0.0);
        let mut y_run = y0;
        for part in parts {
            let label = tree.full_text(part);
            if label.is_empty() {
                continue;
            }
            let pfs = font_size(part);
            let x = num(nd(part).get("x"), x0) + dx;
            if nd(part).has("y") {
                y_run = num(nd(part).get("y"), 0.0);
            } else if nd(part).has("dy") {
                let dyv = nd(part).a("dy");
                y_run += num(Some(dyv), 0.0) * (if strip(dyv).ends_with("em") { pfs } else { 1.0 });
            }
            let y = y_run + dy;
            let w = label.chars().count() as f64 * 0.55 * pfs;
            let anchor = [nd(part).a("text-anchor"), nd(t).a("text-anchor")]
                .into_iter()
                .find(|s| !s.is_empty())
                .unwrap_or("start");
            let left = if anchor == "middle" {
                x - w / 2.0
            } else if anchor == "end" {
                x - w
            } else {
                x
            };
            boxes.push((left, y - 0.75 * pfs, left + w, y + 0.2 * pfs, t, label));
        }
    }
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            let (a, b) = (&boxes[i], &boxes[j]);
            if a.4 == b.4 && a.5 == b.5 {
                continue;
            }
            let ix = a.2.min(b.2) - a.0.max(b.0);
            let iy = a.3.min(b.3) - a.1.max(b.1);
            if ix > 1.0 && iy > 1.0 {
                ck.hit(
                    nd(b.4).line,
                    WARN,
                    "label-collision",
                    &format!("\"{}\" / \"{}\"", a.5, b.5),
                    Some(nd(b.4)),
                    false,
                );
            }
        }
    }

    // effects on shapes
    let shapes = set("SHAPES");
    let mut defs: std::collections::HashMap<&str, usize> = Default::default();
    for &i in &svg_nodes {
        if let Some(id) = nd(i).get("id").filter(|s| !s.is_empty()) {
            defs.insert(id, i);
        }
    }
    let shadow_filter = |f: usize| {
        let mut kids = vec![];
        tree.walk(f, &mut kids);
        kids.iter().any(|&k| nd(k).tag == "fedropshadow" || nd(k).tag == "fegaussianblur")
    };
    let style_val = |style: &str, prop: &str| -> String {
        re(&format!(r"{prop}\s*:\s*([^;]+)")).captures(style).map(|c| c.str(1).to_string()).unwrap_or_default()
    };
    let url = re(r"url\(\s*#([\w-]+)");
    for &i in &svg_nodes {
        let n = nd(i);
        if !shapes.contains(&n.tag.as_str()) {
            continue;
        }
        let style = n.a("style");
        let fill = format!("{} {}", n.a("fill"), style_val(style, "fill"));
        let filt = format!("{} {}", n.a("filter"), style_val(style, "filter"));
        if let Some(c) = url.captures(&fill) {
            let id = c.str(1);
            if let Some(&d) = defs.get(id) {
                if nd(d).tag == "lineargradient" || nd(d).tag == "radialgradient" {
                    ck.hit(n.line, WARN, "diagram-effects", &format!("<{} fill=url(#{id})>", n.tag), Some(n), false);
                    continue;
                }
            }
        }
        let by_ref = url.captures(&filt).and_then(|c| defs.get(c.str(1)).copied()).is_some_and(shadow_filter);
        if by_ref || filt.contains("drop-shadow") {
            ck.hit(n.line, WARN, "diagram-effects", &format!("<{} filter={}>", n.tag, strip(&filt)), Some(n), false);
        }
    }

    // fills
    let color = rx(N, "COLOR");
    let mut fills: Vec<(String, usize)> = vec![];
    let add = |fills: &mut Vec<(String, usize)>, k: String, line: usize| {
        if !fills.iter().any(|(x, _)| *x == k) {
            fills.push((k, line));
        }
    };
    for &i in &svg_nodes {
        let n = nd(i);
        if !shapes.contains(&n.tag.as_str()) && n.tag != "text" {
            continue;
        }
        let style = n.a("style");
        for v in [n.a("fill").to_string(), style_val(style, "fill")] {
            let v = strip(&v).to_lowercase();
            if !v.is_empty()
                && !["none", "transparent", "currentcolor", "inherit"].contains(&v.as_str())
                && !v.starts_with("url")
            {
                add(&mut fills, norm_color(&v), n.line);
            }
        }
    }
    for d in decls {
        if d.prop == "fill" && (d.in_svg || d.sel != "x") {
            let v = strip(&d.val).to_lowercase();
            if color.matches(&v).is_some() {
                add(&mut fills, norm_color(&v), d.line);
            }
        }
    }
    if fills.len() > 8 {
        let mut ls: Vec<usize> = fills.iter().map(|x| x.1).collect();
        ls.sort();
        let mut names: Vec<&str> = fills.iter().map(|x| x.0.as_str()).collect();
        names.sort();
        ck.hit(
            ls[8],
            WARN,
            "rainbow-palette",
            &format!("{} fill colors: {}", fills.len(), names.join(", ")),
            None,
            true,
        );
    }

    // arrows
    let centers: Vec<(f64, f64, usize)> =
        (0..boxes.len()).map(|k| ((boxes[k].0 + boxes[k].2) / 2.0, (boxes[k].1 + boxes[k].3) / 2.0, k)).collect();
    for &i in &svg_nodes {
        let n = nd(i);
        if !["line", "path", "polyline"].contains(&n.tag.as_str()) {
            continue;
        }
        if !(n.has("marker-end") || n.a("style").contains("marker-end")) {
            continue;
        }
        let (dx, dy) = translate_of(tree, i);
        let pts: [(f64, f64); 2] = if n.tag == "line" {
            [(num(n.get("x1"), 0.0), num(n.get("y1"), 0.0)), (num(n.get("x2"), 0.0), num(n.get("y2"), 0.0))]
        } else {
            let src = if n.has("d") { n.a("d") } else { n.a("points") };
            let nums: Vec<f64> = re(r"-?\d*\.?\d+").find_strs(src).iter().map(|v| parse_float(v)).collect();
            if nums.len() < 4 {
                continue;
            }
            [(nums[0], nums[1]), (nums[nums.len() - 2], nums[nums.len() - 1])]
        };
        let mx = (pts[0].0 + pts[1].0) / 2.0 + dx;
        let my = (pts[0].1 + pts[1].1) / 2.0 + dy;
        let near = centers.iter().any(|&(cx, cy, k)| {
            let b = &boxes[k];
            (cx - mx).hypot(cy - my) <= 60.0
                || (b.0 - 8.0 <= mx && mx <= b.2 + 8.0 && b.1 - 30.0 <= my && my <= b.3 + 30.0)
        });
        if !near {
            ck.hit(
                n.line,
                WARN,
                "unlabeled-arrow",
                &format!("<{}> at {},{}", n.tag, fmt_g(mx), fmt_g(my)),
                Some(n),
                false,
            );
        }
    }
}

// ---------------------------------------------------------------- output

fn report(out: &mut Out, path: &str, hits: &[PHit], strict: bool, show_all: bool) -> bool {
    let cap = konst(N, "WARN_CAP").as_u64().unwrap_or(10) as usize;
    let fails = hits.iter().filter(|h| h.1 == FAIL).count();
    let warns = hits.len() - fails;
    let mut shown = 0;
    for (line, sev, rid, m) in hits {
        if *sev == WARN {
            shown += 1;
            if shown > cap && !show_all {
                continue;
            }
        }
        out.line(&format!("{path}:{line}: {sev} {rid} \"{m}\" -> {}", data::hint(N, rid)));
    }
    if warns > cap && !show_all {
        out.line(&format!("... {} more WARN (--all to show)", warns - cap));
    }
    let verdict = if fails > 0 || (strict && warns > 0) { "FAIL" } else { "PASS" };
    out.line(&format!("check-page: {verdict} {path}: {fails} fail, {warns} warn"));
    verdict == "PASS"
}

pub fn main(args: &[String], host: &mut dyn Host, out: &mut Out) -> i32 {
    if is_off(host, "") {
        out.line("check-page: skipped (UNSCHMUCKIFY=off)");
        return 0;
    }
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        out.line(data::doc(N));
        return if args.is_empty() { 2 } else { 0 };
    }
    if args.iter().any(|a| a == "--list") {
        for r in data::rules(N) {
            let f = |k| data::field(r, k);
            out.line(&format!("{}\t{}\t{}\t-> {}", f("id"), f("severity"), f("threshold"), f("hint")));
        }
        return 0;
    }
    let flags: HashSet<&str> = args.iter().filter(|a| a.starts_with("--")).map(|a| a.as_str()).collect();
    let mut unknown: Vec<&str> =
        flags.iter().copied().filter(|f| !["--strict", "--all", "--prose"].contains(f)).collect();
    if !unknown.is_empty() {
        unknown.sort();
        out.line(&format!("check-page: unknown option {}", unknown[0]));
        return 2;
    }
    let paths: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if paths.is_empty() {
        out.line("check-page: no files given");
        return 2;
    }
    let strict = flags.contains("--strict");
    let mut ok = true;
    for path in &paths {
        let low = path.to_lowercase();
        if !(low.ends_with(".html") || low.ends_with(".htm") || low.ends_with(".svg")) {
            out.line(&format!("check-page: {path}: not .html, .htm or .svg"));
            return 2;
        }
        let text = match host.read(path) {
            Ok(t) => t,
            Err(e) => {
                out.line(&format!("check-page: cannot read {path}: {e}"));
                return 2;
            }
        };
        ok = report(out, path, &check(&text, low.ends_with(".svg")), strict, flags.contains("--all")) && ok;
    }
    if flags.contains("--prose") {
        let mut pargs: Vec<String> = vec![];
        if strict {
            pargs.push("--strict".into());
        }
        pargs.extend(paths.iter().filter(|p| !p.to_lowercase().ends_with(".svg")).map(|p| p.to_string()));
        let rc = crate::writing::main(&pargs, host, out);
        ok = ok && rc == 0;
    }
    if ok {
        0
    } else {
        1
    }
}
