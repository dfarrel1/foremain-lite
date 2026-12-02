"""Draw a Scene as native PowerPoint shapes (python-pptx). Every shape stays editable in PowerPoint."""
from pptx.dml.color import RGBColor
from pptx.enum.dml import MSO_LINE_DASH_STYLE
from pptx.enum.shapes import MSO_SHAPE
from pptx.enum.text import MSO_ANCHOR, PP_ALIGN
from pptx.oxml.ns import qn
from pptx.util import Emu

from . import tokens as T
from .tokens import color

EMU = 12700  # per point


def E(v):
    return Emu(int(round(v * EMU)))


def rgb(role):
    h = color(role).lstrip("#")
    return RGBColor(int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))


def _no_shadow(shape):
    st = shape._element.find(qn("p:style"))
    if st is not None:  # the default shape style carries a shadow and theme colours
        shape._element.remove(st)
    sppr = shape._element.spPr
    eff = sppr.find(qn("a:effectLst"))
    if eff is None:
        sppr.append(sppr.makeelement(qn("a:effectLst"), {}))


def style(shape, fill, stroke, sw, dash, k=1.0):
    if fill:
        shape.fill.solid()
        shape.fill.fore_color.rgb = rgb(fill)
    else:
        shape.fill.background()
    if stroke and sw > 0:
        shape.line.color.rgb = rgb(stroke)
        shape.line.width = E(sw * k)
        if dash:
            shape.line.dash_style = MSO_LINE_DASH_STYLE.DASH if dash[0] > 2 else MSO_LINE_DASH_STYLE.ROUND_DOT
    else:
        shape.line.fill.background()
    _no_shadow(shape)


def add_text(slide, x, y_base, s, size, family="sans", weight="regular", fill="ink", anchor="start",
             tracking=0.0, width=None):
    """A one-line text box whose baseline sits at y_base (points)."""
    w = width or T.measure(s, size, family, weight, tracking) + size * 0.4
    left = x if anchor == "start" else x - w / 2 if anchor == "middle" else x - w
    top = y_base - 0.93 * size
    tb = slide.shapes.add_textbox(E(left), E(top), E(w), E(size * 1.25))
    tf = tb.text_frame
    tf.margin_left = tf.margin_right = tf.margin_top = tf.margin_bottom = 0
    tf.word_wrap = False
    tf.auto_size = None
    tf.vertical_anchor = MSO_ANCHOR.TOP
    p = tf.paragraphs[0]
    p.alignment = {"start": PP_ALIGN.LEFT, "middle": PP_ALIGN.CENTER, "end": PP_ALIGN.RIGHT}[anchor]
    r = p.add_run()
    r.text = s
    f = r.font
    f.name = T.OFFICE_FACE[family]
    f.size = Emu(int(size * EMU))
    f.bold = weight in ("bold", "semibold")
    f.italic = weight == "italic"
    f.color.rgb = rgb(fill)
    if tracking:
        r._r.get_or_add_rPr().set("spc", str(int(tracking * size * 100)))
    return tb


def add_block(slide, x, y_base, lines, size, family, weight, fill, anchor, leading, width):
    """One text box holding several wrapped lines (line breaks where the layout wrapped them), so the text
    edits as one paragraph in PowerPoint."""
    from pptx.util import Pt
    left = x if anchor == "start" else x - width / 2 if anchor == "middle" else x - width
    top = y_base - 0.93 * size
    h = size * leading * len(lines) + size * 0.3
    tb = slide.shapes.add_textbox(E(left), E(top), E(width + size * 0.6), E(h))
    tf = tb.text_frame
    tf.margin_left = tf.margin_right = tf.margin_top = tf.margin_bottom = 0
    tf.word_wrap = False
    tf.auto_size = None
    p = tf.paragraphs[0]
    p.alignment = {"start": PP_ALIGN.LEFT, "middle": PP_ALIGN.CENTER, "end": PP_ALIGN.RIGHT}[anchor]
    p.line_spacing = Pt(size * leading)
    for i, ln in enumerate(lines):
        if i:
            p.add_line_break()
        r = p.add_run()
        r.text = ln
        f = r.font
        f.name = T.OFFICE_FACE[family]
        f.size = Emu(int(size * EMU))
        f.bold = weight in ("bold", "semibold")
        f.italic = weight == "italic"
        f.color.rgb = rgb(fill)
    return tb


def draw(slide, scene, ox, oy, k=1.0):
    done_blk = set()
    items = scene.items
    for idx, it in enumerate(items):
        t = it["t"]
        if it.get("pdf_only"):
            continue
        if t == "text" and it.get("blk") is not None:
            if it["blk"] in done_blk:
                continue
            done_blk.add(it["blk"])
            group = [g for g in items if g["t"] == "text" and g.get("blk") == it["blk"]]
            if len(group) > 1:
                add_block(slide, ox + it["x"] * k, oy + it["y"] * k, [g["s"] for g in group], it["size"] * k,
                          it["family"], it["weight"], it["fill"], it["anchor"], it["leading"], it["bw"] * k)
                continue
        if t == "image":
            slide.shapes.add_picture(it["path"], E(ox + it["x"] * k), E(oy + it["y"] * k), E(it["w"] * k),
                                     E(it["h"] * k))
            continue
        if t == "rect":
            if it.get("kind") == "bg" and it["fill"] == "paper":
                continue
            shp = slide.shapes.add_shape(MSO_SHAPE.ROUNDED_RECTANGLE if it["r"] else MSO_SHAPE.RECTANGLE,
                                         E(ox + it["x"] * k), E(oy + it["y"] * k), E(it["w"] * k), E(it["h"] * k))
            if it["r"]:
                shp.adjustments[0] = min(0.5, it["r"] / max(1e-6, min(it["w"], it["h"])))
            style(shp, it["fill"], it["stroke"], it["sw"], it["dash"], k)
            shp.text_frame.text = ""
        elif t == "circle":
            r = it["r"]
            shp = slide.shapes.add_shape(MSO_SHAPE.OVAL, E(ox + (it["cx"] - r) * k), E(oy + (it["cy"] - r) * k),
                                         E(2 * r * k), E(2 * r * k))
            style(shp, it["fill"], it["stroke"], it["sw"], it["dash"], k)
        elif t == "poly":
            pts = [(ox + x * k, oy + y * k) for x, y in it["pts"]]
            if len(pts) == 2 and not it["closed"]:
                (x1, y1), (x2, y2) = pts
                ln = slide.shapes.add_connector(1, E(x1), E(y1), E(x2), E(y2))
                ln.line.color.rgb = rgb(it["stroke"])
                ln.line.width = E(it["sw"] * k)
                if it.get("dash"):
                    ln.line.dash_style = (MSO_LINE_DASH_STYLE.DASH if it["dash"][0] > 2
                                          else MSO_LINE_DASH_STYLE.ROUND_DOT)
                continue
            fb = slide.shapes.build_freeform(E(pts[0][0]), E(pts[0][1]), scale=1.0)
            fb.add_line_segments([(E(x), E(y)) for x, y in pts[1:]], close=it["closed"])
            shp = fb.convert_to_shape()
            style(shp, it["fill"] if it["closed"] else None, it["stroke"], it.get("sw", 1), it.get("dash"), k)
        elif t == "text":
            add_text(slide, ox + it["x"] * k, oy + it["y"] * k, it["s"], it["size"] * k, it["family"],
                     it["weight"], it["fill"], it["anchor"], it["tracking"])


def cell_borders(cell, bottom="rule", width=0.75):
    """Only a bottom hairline on a table cell (no grid)."""
    tcPr = cell._tc.get_or_add_tcPr()
    for tag in ("a:lnL", "a:lnR", "a:lnT", "a:lnB"):
        old = tcPr.find(qn(tag))
        if old is not None:
            tcPr.remove(old)
    for tag in ("a:lnL", "a:lnR", "a:lnT", "a:lnB"):
        ln = tcPr.makeelement(qn(tag), {"w": str(int(width * 12700)) if tag == "a:lnB" else "0"})
        if tag == "a:lnB" and bottom:
            sf = ln.makeelement(qn("a:solidFill"), {})
            clr = sf.makeelement(qn("a:srgbClr"), {"val": color(bottom).lstrip("#")})
            sf.append(clr)
            ln.append(sf)
        else:
            ln.append(ln.makeelement(qn("a:noFill"), {}))
        tcPr.insert(0, ln) if False else tcPr.append(ln)
