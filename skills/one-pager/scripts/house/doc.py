"""Markdown to a print-quality PDF in the house style, then checked.

    python3 build_doc.py report.md -o report.pdf            # or: from house.doc import build; build(...)

The Markdown file starts with a front-matter block:

    ---
    title: The garden opens on 2 May if the shed roof is finished
    eyebrow: Elm Street community garden
    dek: Twenty-four beds are built and the permit is approved. One item is open.
    as_of: 13 April 2026
    footer: Example brief. All names and figures are made up.
    pages: 1                    # optional: fail if the PDF runs longer
    paper: letter               # or a4
    ---

Then ordinary Markdown: # and ## headings, paragraphs with **bold**, *italic*, `code` and [links](url),
- and 1. lists, | pipe | tables |, > callouts, ![caption](figure.png) and --- rules. House blocks:

    > **Ask:** approve $350 ...           a callout (accent); start with [!warn] or [!note] for the others
    ```stats                              big numbers on top rules: number | label, one per line
    24 | raised beds built
    ```
    ```columns                            two or three columns of Markdown, separated by a line ---
    ```
    <!-- pagebreak -->

A figure saved by Scene.save() has a .scene.json beside its PNG; the builder draws that as vectors.
"""
import io
import os
import re
from xml.sax.saxutils import escape

from . import tokens as T
from .tokens import C

PAPER = {"letter": (612.0, 792.0), "a4": (595.28, 841.89)}
MARGIN = 54.0  # 0.75 in
S = T.SCALE_DOC


class DocError(Exception):
    pass


# ------------------------------------------------------------------ markdown parsing

def parse(text):
    meta = {}
    lines = text.replace("\r\n", "\n").split("\n")
    if lines and lines[0].strip() == "---":
        end = lines.index("---", 1) if "---" in lines[1:] else None
        if end is None:
            raise DocError("front matter starts with --- but never ends with ---")
        for ln in lines[1:end]:
            if ":" in ln and not ln.strip().startswith("#"):
                k, v = ln.split(":", 1)
                v = v.split("  #")[0].strip()
                meta[k.strip()] = v.strip().strip('"')
        lines = lines[end + 1:]
    return meta, blocks(lines)


def blocks(lines):
    out, i = [], 0
    while i < len(lines):
        ln = lines[i]
        st = ln.strip()
        if not st:
            i += 1
            continue
        if st.startswith("```"):
            kind = st[3:].strip() or "code"
            body = []
            i += 1
            while i < len(lines) and not lines[i].strip().startswith("```"):
                body.append(lines[i])
                i += 1
            out.append((kind, body))
            i += 1
            continue
        if st in ("<!-- pagebreak -->", "\\pagebreak"):
            out.append(("pagebreak", None))
            i += 1
            continue
        m = re.match(r"^(#{1,3})\s+(.*)$", st)
        if m:
            out.append((f"h{len(m.group(1))}", m.group(2).strip()))
            i += 1
            continue
        if re.match(r"^(-{3,}|\*{3,})$", st):
            out.append(("rule", None))
            i += 1
            continue
        m = re.match(r"^!\[(.*?)\]\((.*?)\)$", st)
        if m:
            out.append(("figure", (m.group(1), m.group(2))))
            i += 1
            continue
        if st.startswith(">"):
            body = []
            while i < len(lines) and lines[i].strip().startswith(">"):
                body.append(lines[i].strip()[1:].strip())
                i += 1
            out.append(("callout", body))
            continue
        if st.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                cells = [c.strip() for c in lines[i].strip().strip("|").split("|")]
                if not all(re.match(r"^:?-{2,}:?$", c) for c in cells if c):
                    rows.append(cells)
                i += 1
            out.append(("table", rows))
            continue
        if re.match(r"^([-*+]|\d+[.)])\s+", st):
            ordered = bool(re.match(r"^\d", st))
            items = []
            while i < len(lines) and lines[i].strip():
                s2 = lines[i].strip()
                m = re.match(r"^([-*+]|\d+[.)])\s+(.*)$", s2)
                if m:
                    items.append(m.group(2))
                elif items:
                    items[-1] += " " + s2
                i += 1
            out.append(("ol" if ordered else "ul", items))
            continue
        para = [st]
        i += 1
        while i < len(lines) and lines[i].strip() and not re.match(r"^(#|>|\||```|!\[|[-*+]\s|\d+[.)]\s)", lines[i].strip()):
            para.append(lines[i].strip())
            i += 1
        out.append(("p", " ".join(para)))
    return out


def inline(text):
    """Markdown inline marks to ReportLab paragraph markup."""
    codes = []

    def keep(m):
        codes.append(m.group(1))
        return f"\x00{len(codes) - 1}\x00"
    text = re.sub(r"`([^`]+)`", keep, text)
    text = escape(text)
    text = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", text)
    text = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<i>\1</i>", text)
    text = re.sub(r"\[(.+?)\]\((.+?)\)", lambda m: f'<a href="{m.group(2)}" color="{C["accent"]}">{m.group(1)}</a>',
                  text)
    for k, c in enumerate(codes):
        text = text.replace(f"\x00{k}\x00", f'<font name="HouseMono" size="{S["body"] - 0.8}">{escape(c)}</font>')
    return text


# ------------------------------------------------------------------ build

def build(src, out, meta_overrides=None, check=True, render=True):
    """Build the PDF from a Markdown file (or a Markdown string with src='-' and the text in meta['text']).
    Returns the check report (dict). Raises DocError on input problems."""
    from reportlab.lib.styles import ParagraphStyle
    from reportlab.platypus import BaseDocTemplate, Frame, PageTemplate
    T.register_fonts()
    if isinstance(src, str) and os.path.exists(src):
        base_dir = os.path.dirname(os.path.abspath(src))
        text = open(src, encoding="utf-8").read()
    else:
        base_dir = os.getcwd()
        text = src
    meta, blks = parse(text)
    meta.update(meta_overrides or {})
    if meta.get("palette"):
        pal = dict(kv.split("=", 1) for kv in (x.strip() for x in meta["palette"].split(",")) if "=" in kv)
        T.use_palette({k.strip(): v.strip() for k, v in pal.items()})
    paper = PAPER[meta.get("paper", "letter").lower()]
    styles = _styles(ParagraphStyle)

    def story():
        return _story(meta, blks, styles, base_dir, paper[0] - 2 * MARGIN)

    def make(total):
        buf = io.BytesIO()
        doc = BaseDocTemplate(buf, pagesize=paper, leftMargin=MARGIN, rightMargin=MARGIN,
                              topMargin=MARGIN + 14, bottomMargin=MARGIN, title=meta.get("title", ""),
                              author=meta.get("author", ""), subject=meta.get("dek", ""))
        frame = Frame(MARGIN, MARGIN, paper[0] - 2 * MARGIN, paper[1] - 2 * MARGIN - 14, leftPadding=0,
                      rightPadding=0, topPadding=0, bottomPadding=0, id="body")
        doc.addPageTemplates([PageTemplate(id="page", frames=[frame], onPage=_decorate(meta, total, paper))])
        doc.build(story())
        return buf.getvalue()

    try:
        first = make(0)
        total = _count_pages(first)
        data = make(total)
    except Exception as e:  # LayoutError and friends: say what to do
        name = type(e).__name__
        if "Layout" in name:
            raise DocError(f"Something is too tall to fit on a page ({e}). Split the table or callout, or make the "
                           f"figure shorter.") from e
        raise
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "wb") as f:
        f.write(data)
    report = {}
    if check:
        from .pdfcheck import check_pdf
        report = check_pdf(out, max_pages=int(meta["pages"]) if meta.get("pages") else None,
                           min_pt=T.MIN_PRINT_PT, render=render)
    return report


def _count_pages(data):
    try:
        import pymupdf as fitz
    except ImportError:
        try:
            import fitz
        except ImportError:
            fitz = None
    if fitz:
        return len(fitz.open(stream=data, filetype="pdf"))
    from pypdf import PdfReader
    return len(PdfReader(io.BytesIO(data)).pages)


def _styles(PS):
    ink, quiet = C["ink"], C["quiet"]
    body = PS("body", fontName="HouseSans", fontSize=S["body"], leading=S["body"] * 1.45, textColor=ink,
              spaceAfter=7)
    return {
        "body": body,
        "dek": PS("dek", parent=body, fontSize=11.5, leading=16, textColor=quiet, spaceAfter=10),
        "title": PS("title", fontName="HouseSerif-SemiBold", fontSize=S["title"], leading=S["title"] * 1.12,
                    textColor=ink, spaceAfter=8),
        "h1": PS("h1", fontName="HouseSerif-SemiBold", fontSize=S["h1"], leading=S["h1"] * 1.2, textColor=ink,
                 spaceBefore=16, spaceAfter=6, keepWithNext=1),
        "h2": PS("h2", fontName="HouseSans-SemiBold", fontSize=S["h2"], leading=S["h2"] * 1.3, textColor=ink,
                 spaceBefore=12, spaceAfter=4, keepWithNext=1),
        "h3": PS("h3", fontName="HouseSans-SemiBold", fontSize=S["h3"], leading=S["h3"] * 1.3, textColor=ink,
                 spaceBefore=8, spaceAfter=2, keepWithNext=1),
        "cell": PS("cell", fontName="HouseSans", fontSize=S["small"], leading=S["small"] * 1.35, textColor=ink),
        "cellb": PS("cellb", fontName="HouseSans-SemiBold", fontSize=S["small"], leading=S["small"] * 1.35,
                    textColor=ink),
        "cellr": PS("cellr", fontName="HouseSans", fontSize=S["small"], leading=S["small"] * 1.35, textColor=ink,
                    alignment=2),
        "cellbr": PS("cellbr", fontName="HouseSans-SemiBold", fontSize=S["small"], leading=S["small"] * 1.35,
                     textColor=ink, alignment=2),
        "caption": PS("caption", fontName="HouseSans", fontSize=S["caption"], leading=S["caption"] * 1.4,
                      textColor=quiet, spaceBefore=4, spaceAfter=10),
        "callout": PS("callout", parent=body, spaceAfter=3),
        "li": PS("li", parent=body, spaceAfter=3),
        "code": PS("code", fontName="HouseMono", fontSize=S["small"], leading=S["small"] * 1.4, textColor=ink),
    }


def _decorate(meta, total, paper):
    W, H = paper
    title = meta.get("short_title") or meta.get("title", "")
    as_of = meta.get("as_of", "")
    footer = meta.get("footer", "")

    def draw(c, doc):
        from reportlab.lib.colors import HexColor
        c.saveState()
        n = doc.page
        bits = [title if len(title) <= 60 else title[:57] + "...", f"page {n} of {total or n}"]
        if as_of:
            bits.append(f"as of {as_of}")
        head = ", ".join(bits).upper()
        to = c.beginText(MARGIN, H - MARGIN + 6)
        to.setFont("HouseSans-SemiBold", S["runhead"])
        to.setCharSpace(0.6)
        to.setFillColor(HexColor(C["quiet"]))
        to.textOut(head)
        c.drawText(to)
        c.setStrokeColor(HexColor(C["rule"]))
        c.setLineWidth(0.6)
        c.line(MARGIN, H - MARGIN, W - MARGIN, H - MARGIN)
        if footer:
            c.setFont("HouseSans", S["runhead"] + 0.5)
            c.setFillColor(HexColor(C["quiet"]))
            c.drawString(MARGIN, MARGIN - 22, footer)
        c.restoreState()
    return draw


def _story(meta, blks, st, base_dir, col_w):
    from reportlab.lib.colors import HexColor
    from reportlab.platypus import (CondPageBreak, KeepTogether, ListFlowable, ListItem, PageBreak, Paragraph,
                                    Spacer)
    out = []
    if meta.get("eyebrow"):
        out.append(Eyebrow(meta["eyebrow"]))
    if meta.get("title"):
        out.append(Paragraph(inline(meta["title"]), st["title"]))
    if meta.get("dek"):
        out.append(Paragraph(inline(meta["dek"]), st["dek"]))
    if meta.get("title"):
        out.append(Rule(col_w, C["ink"], 1.0, 2, 10))
    for kind, val in blks:
        if kind in ("h1", "h2", "h3"):
            if kind == "h1":
                out.append(CondPageBreak(90))
            out.append(Paragraph(inline(val), st[kind]))
        elif kind == "p":
            out.append(Paragraph(inline(val), st["body"]))
        elif kind in ("ul", "ol"):
            items = [ListItem(Paragraph(inline(t), st["li"]), leftIndent=14,
                              value=None) for t in val]
            out.append(ListFlowable(items, bulletType="1" if kind == "ol" else "bullet", start=None if kind == "ol"
                                    else "•", leftIndent=14, bulletFontName="HouseSans-SemiBold" if kind == "ol"
                                    else "HouseSans", bulletFontSize=S["body"],
                                    bulletColor=HexColor(C["accent"] if kind == "ol" else C["quiet"]),
                                    spaceAfter=6))
        elif kind == "rule":
            out.append(Rule(col_w, C["rule"], 0.6, 6, 6))
        elif kind == "pagebreak":
            out.append(PageBreak())
        elif kind == "callout":
            out.append(_callout(val, st, col_w))
        elif kind == "table":
            out.append(_table(val, st, col_w))
        elif kind == "figure":
            out.append(_figure(val[0], val[1], st, base_dir, col_w))
        elif kind == "stats":
            out.append(Stats([tuple(p.strip() for p in ln.split("|", 1)) for ln in val if ln.strip()], col_w))
        elif kind == "columns":
            out.append(_columns(val, st, base_dir, col_w))
        elif kind == "code":
            out.append(Paragraph("<br/>".join(escape(l) for l in val), st["code"]))
            out.append(Spacer(1, 6))
        else:
            raise DocError(f"unknown block ```{kind}``` (use stats, columns or code)")
    return out


def _callout(lines, st, col_w):
    tone = "accent"
    if lines and lines[0].lower().startswith("[!warn]"):
        tone, lines = "warn", [lines[0][7:].strip()] + lines[1:]
    elif lines and lines[0].lower().startswith("[!note]"):
        tone, lines = "note", [lines[0][7:].strip()] + lines[1:]
    paras, cur = [], []
    for ln in lines:
        if ln:
            cur.append(ln)
        elif cur:
            paras.append(" ".join(cur))
            cur = []
    if cur:
        paras.append(" ".join(cur))
    return Callout([inline(p) for p in paras], st["callout"], col_w, tone)


def _table(rows, st, col_w):
    from reportlab.lib.colors import HexColor
    from reportlab.platypus import Paragraph, Table, TableStyle
    from .tokens import measure
    if not rows:
        raise DocError("empty table")
    ncol = max(len(r) for r in rows)
    rows = [r + [""] * (ncol - len(r)) for r in rows]
    import re as _re
    num_pat = _re.compile(r"^[-+]?[$€£]?\s?[\d.,]+\s?(%|k|m|bn|h|min|kg|km|x)?$", _re.I)
    numeric = [all(num_pat.match(_strip_md(r[j])) for r in rows[1:] if _strip_md(r[j])) and
               any(_strip_md(r[j]) for r in rows[1:]) for j in range(ncol)]
    total = len(rows) - 1 if _strip_md(rows[-1][0]).lower().startswith("total") else None
    # widths from content
    need = []
    for j in range(ncol):
        longest = max(measure(_strip_md(r[j]), S["small"], "sans", "semibold", office=False) for r in rows) + 14
        need.append(min(longest, col_w * 0.55))
    floor = [min(n, 60) for n in need]
    s = sum(need)
    if s > col_w:
        widths = [max(f, n * col_w / s) for f, n in zip(floor, need)]
        k = col_w / sum(widths)
        widths = [w * k for w in widths]
    elif s < col_w * 0.62:
        # a small table keeps its natural width: numbers stay next to their labels
        widths = [n + 24 for n in need]
    else:
        extra = col_w - s
        # give the room to text columns, not number columns
        texty = [j for j in range(ncol) if not numeric[j]] or list(range(ncol))
        widths = [need[j] + (extra / len(texty) if j in texty else 0) for j in range(ncol)]
    data = []
    for i, r in enumerate(rows):
        line = []
        for j, c in enumerate(r):
            bold = i == 0 or j == 0 or i == total
            key = ("cellb" if bold else "cell") + ("r" if numeric[j] and j > 0 else "")
            line.append(Paragraph(inline(c), st[key]))
        data.append(line)
    t = Table(data, colWidths=widths, repeatRows=1, hAlign="LEFT")
    style = [("BACKGROUND", (0, 0), (-1, 0), HexColor(C["panel"])),
             ("VALIGN", (0, 0), (-1, -1), "TOP"),
             ("TOPPADDING", (0, 0), (-1, -1), 4.5), ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
             ("LEFTPADDING", (0, 0), (-1, -1), 7), ("RIGHTPADDING", (0, 0), (-1, -1), 7),
             ("LINEBELOW", (0, 0), (-1, -1), 0.5, HexColor(C["rule"])),
             ("LINEBELOW", (0, 0), (-1, 0), 0.8, HexColor(C["line"]))]
    if total is not None:
        style.append(("LINEABOVE", (0, total), (-1, total), 0.9, HexColor(C["ink"])))
    t.setStyle(TableStyle(style))
    t.spaceAfter = 10
    t.spaceBefore = 2
    return t


def _strip_md(s):
    return re.sub(r"[*`]", "", str(s)).strip()


def _figure(caption, path, st, base_dir, col_w):
    from reportlab.platypus import Image, KeepTogether, Paragraph
    p = path if os.path.isabs(path) else os.path.join(base_dir, path)
    stem = os.path.splitext(p)[0]
    scene_json = stem + ".scene.json"
    if os.path.exists(scene_json):
        from .scene import Scene
        sc = Scene.from_json(open(scene_json, encoding="utf-8").read())
        fl = SceneFlowable(sc, col_w - 24)
    elif os.path.exists(p):
        from PIL import Image as PI
        with PI.open(p) as im:
            w, h = im.size
            dpi = im.info.get("dpi", (144, 144))[0] or 144
        natural = w * 72.0 / max(dpi, 72)
        fw = min(col_w - 24, natural if natural > 120 else col_w - 24)
        fl = Image(p, width=fw, height=fw * h / w)
    else:
        raise DocError(f"figure not found: {path} (looked in {base_dir})")
    items = [Panel(fl, col_w)]
    if caption:
        items.append(Paragraph(inline(caption), st["caption"]))
    return KeepTogether(items)


def _columns(lines, st, base_dir, col_w):
    from reportlab.platypus import Table, TableStyle
    parts, cur = [], []
    for ln in lines:
        if ln.strip() == "---":
            parts.append(cur)
            cur = []
        else:
            cur.append(ln)
    parts.append(cur)
    if not 2 <= len(parts) <= 3:
        raise DocError("a columns block holds 2 or 3 columns separated by lines of ---")
    gap = 18
    cw = (col_w - gap * (len(parts) - 1)) / len(parts)
    cells = [_story({}, blocks(p), st, base_dir, cw) for p in parts]
    widths = []
    for k in range(len(parts)):
        widths.append(cw + (gap if k < len(parts) - 1 else 0))
    t = Table([cells], colWidths=widths, hAlign="LEFT")
    t.setStyle(TableStyle([("VALIGN", (0, 0), (-1, -1), "TOP"), ("LEFTPADDING", (0, 0), (-1, -1), 0),
                           ("RIGHTPADDING", (0, 0), (-2, -1), gap), ("RIGHTPADDING", (-1, 0), (-1, -1), 0),
                           ("TOPPADDING", (0, 0), (-1, -1), 0), ("BOTTOMPADDING", (0, 0), (-1, -1), 0)]))
    t.spaceAfter = 6
    return t


# ------------------------------------------------------------------ custom flowables

def _flowable_base():
    from reportlab.platypus import Flowable
    return Flowable


class Eyebrow(_flowable_base()):
    def __init__(self, text):
        super().__init__()
        self.text = text.upper()

    def wrap(self, aw, ah):
        return aw, S["eyebrow"] + 8

    def draw(self):
        from reportlab.lib.colors import HexColor
        to = self.canv.beginText(0, 6)
        to.setFont("HouseSans-SemiBold", S["eyebrow"])
        to.setCharSpace(S["eyebrow"] * 0.14)
        to.setFillColor(HexColor(C["accent"]))
        to.textOut(self.text)
        self.canv.drawText(to)


class Rule(_flowable_base()):
    def __init__(self, width, color, weight, before, after):
        super().__init__()
        self.w, self.color, self.weight, self.before, self.after = width, color, weight, before, after

    def wrap(self, aw, ah):
        return aw, self.before + self.after + self.weight

    def draw(self):
        from reportlab.lib.colors import HexColor
        self.canv.setStrokeColor(HexColor(self.color))
        self.canv.setLineWidth(self.weight)
        y = self.after
        self.canv.line(0, y, self.w, y)


class Callout(_flowable_base()):
    TONES = {"accent": ("accent-soft", "accent"), "warn": ("warn-soft", "warn"), "note": ("panel", "line")}

    def __init__(self, paras, style, width, tone="accent"):
        super().__init__()
        from reportlab.platypus import Paragraph
        self.ps = [Paragraph(p, style) for p in paras]
        self.width, self.tone = width, tone
        self.pad = 10

    def wrap(self, aw, ah):
        self.hs = [p.wrap(self.width - 2 * self.pad - 4, ah)[1] for p in self.ps]
        self.h = sum(self.hs) + 3 * (len(self.ps) - 1) + 2 * self.pad - 3
        return self.width, self.h + 10

    def draw(self):
        from reportlab.lib.colors import HexColor
        fill, bar = self.TONES[self.tone]
        c = self.canv
        c.setFillColor(HexColor(C[fill]))
        c.roundRect(0, 10, self.width, self.h, 4, stroke=0, fill=1)
        c.setFillColor(HexColor(C[bar]))
        c.rect(0, 10, 3, self.h, stroke=0, fill=1)
        y = 10 + self.h - self.pad
        for p, h in zip(self.ps, self.hs):
            y -= h
            p.drawOn(c, self.pad + 4, y + 3)
            y -= 3


class Stats(_flowable_base()):
    def __init__(self, items, width):
        super().__init__()
        if not 2 <= len(items) <= 5:
            raise DocError("a stats block holds 2 to 5 lines of 'number | label'")
        self.items, self.width = items, width

    def wrap(self, aw, ah):
        from .tokens import wrap as twrap
        gap = 16
        self.cw = (self.width - gap * (len(self.items) - 1)) / len(self.items)
        self.gap = gap
        self.lab = [twrap(it[1] if len(it) > 1 else "", S["small"], self.cw - 4, office=False)
                    if False else _wrap_plain(it[1] if len(it) > 1 else "", S["small"], self.cw - 4)
                    for it in self.items]
        self.h = 8 + S["stat"] + 6 + max(len(l) for l in self.lab) * S["small"] * 1.3 + 4
        return self.width, self.h + 8

    def draw(self):
        from reportlab.lib.colors import HexColor
        c = self.canv
        top = self.h + 8
        for k, it in enumerate(self.items):
            x = k * (self.cw + self.gap)
            c.setStrokeColor(HexColor(C["ink"]))
            c.setLineWidth(0.9)
            c.line(x, top, x + self.cw, top)
            c.setFillColor(HexColor(C["ink"]))
            c.setFont("HouseSerif", S["stat"])
            c.drawString(x, top - 8 - S["stat"] * 0.82, it[0])
            c.setFillColor(HexColor(C["quiet"]))
            c.setFont("HouseSans", S["small"])
            y = top - 8 - S["stat"] - 6 - S["small"] * 0.8
            for ln in self.lab[k]:
                c.drawString(x, y, ln)
                y -= S["small"] * 1.3


def _wrap_plain(text, size, width):
    from .tokens import wrap as twrap
    return twrap(text, size, width, balance=False)


class Panel(_flowable_base()):
    """A figure in a light rounded frame."""

    def __init__(self, inner, width, pad=12):
        super().__init__()
        self.inner, self.width, self.pad = inner, width, pad

    def wrap(self, aw, ah):
        w, h = self.inner.wrap(self.width - 2 * self.pad, ah)
        self.iw, self.ih = w, h
        return self.width, h + 2 * self.pad

    def draw(self):
        from reportlab.lib.colors import HexColor
        c = self.canv
        c.setStrokeColor(HexColor(C["rule"]))
        c.setLineWidth(0.8)
        c.roundRect(0.4, 0.4, self.width - 0.8, self.ih + 2 * self.pad - 0.8, 6, stroke=1, fill=0)
        self.inner.drawOn(c, self.pad + (self.width - 2 * self.pad - self.iw) / 2, self.pad)


class SceneFlowable(_flowable_base()):
    """A Scene drawn as vectors, scaled down to fit the column (never up by more than 15 %)."""

    def __init__(self, scene, max_width):
        super().__init__()
        self.sc = scene
        self.k = min(max_width / scene.w, 1.15)

    def wrap(self, aw, ah):
        self.k = min(self.k, aw / self.sc.w)
        return self.sc.w * self.k, self.sc.h * self.k

    def draw(self):
        h = self.sc.h * self.k
        self.sc.draw_reportlab(self.canv, 0, 0, self.k, h)
