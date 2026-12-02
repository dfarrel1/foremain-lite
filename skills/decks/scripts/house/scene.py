"""A fixed-layout figure: shapes and measured text at exact positions, checked, then written out.

    from house.scene import Scene
    s = Scene(504, 220, title="Every tool is checked twice", alt="A tool is checked when it is donated "
              "and again when it comes back, so a broken tool never reaches a borrower.")
    a = s.box(0, 40, 110, head="Donation", body="At the shed")
    b = s.box(140, 40, 110, head="Safety check", tone="accent")
    s.connect(a, b)
    s.save("out/tools")          # checks, then writes tools.svg, tools.pdf, tools.png

Coordinates are points, origin top-left, y down. Text is measured before it is placed; boxes take the
height their text needs. `check()` refuses: text outside the canvas, text below the minimum size, text
on text, text across a box edge, a line through text, low contrast, arrows too short to read.
"""
import math
import os
import shutil
import subprocess
from xml.sax.saxutils import escape

from . import tokens as T
from .tokens import C, color, measure, wrap

ASC, DESC = 0.74, 0.22   # text box above / below the baseline, as a share of the size


# What save() refuses, in the order check() looks (iso adds the last two).
CHECKS = [
    "text below the minimum size", "text clipped by the canvas edge", "a shape off the canvas",
    "text on text", "text across a box edge", "a label sitting on a drawn object", "a line through text",
    "an arrow too short to read", "text below 4.5:1 contrast (3:1 when large)", "a word too wide for its box",
    "a box too short for its text", "a leader line crossing another object", "more than one accent subject",
]


class FigureCheckError(Exception):
    def __init__(self, problems, name=""):
        self.problems = problems
        super().__init__(f"{name}: {len(problems)} problem(s)\n  - " + "\n  - ".join(problems))


class Box:
    """A placed box. Anchors: left, right, top, bottom (x, y tuples on the edge midpoints)."""

    def __init__(self, x, y, w, h, label=""):
        self.x, self.y, self.w, self.h, self.label = x, y, w, h, label

    cx = property(lambda s: s.x + s.w / 2)
    cy = property(lambda s: s.y + s.h / 2)
    right_x = property(lambda s: s.x + s.w)
    bottom_y = property(lambda s: s.y + s.h)
    left = property(lambda s: (s.x, s.cy))
    right = property(lambda s: (s.x + s.w, s.cy))
    top = property(lambda s: (s.cx, s.y))
    bottom = property(lambda s: (s.cx, s.y + s.h))

    def __repr__(self):
        return f"Box({self.label!r} x={self.x:.0f} y={self.y:.0f} w={self.w:.0f} h={self.h:.0f})"


LINE_KINDS = {  # kind -> (colour, width, dash)
    "flow": ("accent", 1.8, None),
    "neutral": ("line", 1.1, None),
    "control": ("line", 1.1, (4, 3)),
    "optional": ("good", 1.4, (1.5, 3)),
    "good": ("good", 1.8, None),
    "warn": ("warn", 1.8, None),
    "rule": ("rule", 0.8, None),
    "grid": ("rule", 0.6, None),
}


class Scene:
    def __init__(self, width, height, title="", alt="", min_text=None, background="paper", pad=0):
        if not title or not alt:
            raise ValueError("A figure needs a title that states its finding and alt text that states the whole "
                             "message in one sentence.")
        if len(alt) < 40:
            raise ValueError("alt text is too short: state the whole message and its key facts in one sentence")
        self.w, self.h, self.title, self.alt = float(width), float(height), title, alt
        self.min_text = T.MIN_PRINT_PT if min_text is None else min_text
        self.items = []
        self.background = background
        if background:
            self.rect(0, 0, width, height, fill=background, kind="bg")

    # -------------------------------------------------------------- primitives
    def rect(self, x, y, w, h, fill=None, stroke=None, sw=1.0, r=0, dash=None, opacity=1.0, kind="shape"):
        self.items.append(dict(t="rect", x=x, y=y, w=w, h=h, fill=fill, stroke=stroke, sw=sw, r=r, dash=dash,
                               opacity=opacity, kind=kind))
        return Box(x, y, w, h)

    def circle(self, cx, cy, r, fill=None, stroke=None, sw=1.0, dash=None, kind="shape"):
        self.items.append(dict(t="circle", cx=cx, cy=cy, r=r, fill=fill, stroke=stroke, sw=sw, dash=dash, kind=kind))
        return Box(cx - r, cy - r, 2 * r, 2 * r)

    def poly(self, points, fill=None, stroke=None, sw=1.0, dash=None, closed=True, kind="shape", join="round"):
        self.items.append(dict(t="poly", pts=[(float(a), float(b)) for a, b in points], fill=fill, stroke=stroke,
                               sw=sw, dash=dash, closed=closed, kind=kind, join=join))

    def line(self, x1, y1, x2, y2, kind="neutral", stroke=None, sw=None, dash=None, decor=False):
        col, w, d = LINE_KINDS[kind]
        self.items.append(dict(t="poly", pts=[(x1, y1), (x2, y2)], fill=None, stroke=stroke or col,
                               sw=sw or w, dash=dash if dash is not None else d, closed=False,
                               kind="decor" if decor or kind in ("grid", "rule") else "line", join="round"))

    def polyline(self, points, kind="neutral", decor=False):
        col, w, d = LINE_KINDS[kind]
        self.items.append(dict(t="poly", pts=list(points), fill=None, stroke=col, sw=w, dash=d, closed=False,
                               kind="decor" if decor else "line", join="round"))

    def text(self, x, y, s, size=None, family="sans", weight="regular", fill="ink", anchor="start",
             tracking=0.0, halo=False, upper=False, check=True):
        """One line of text with its baseline at y. Returns its bounding box."""
        size = size or T.SCALE_FIG["body"]
        s = s.upper() if upper else s
        w = measure(s, size, family, weight, tracking)
        x0 = x if anchor == "start" else x - w / 2 if anchor == "middle" else x - w
        it = dict(t="text", x=x, y=y, s=s, size=size, family=family, weight=weight, fill=fill, anchor=anchor,
                  tracking=tracking, halo=halo, bbox=(x0, y - ASC * size, w, (ASC + DESC) * size), check=check)
        self.items.append(it)
        return Box(*it["bbox"], label=s)

    def textblock(self, x, y_top, width, s, size=None, family="sans", weight="regular", fill="ink",
                  align="start", leading=1.3, max_lines=None, halo=False):
        """Wrapped text whose first line's top sits at y_top. Returns (height, lines)."""
        size = size or T.SCALE_FIG["body"]
        lines = wrap(s, size, width, family, weight)
        self._blk = getattr(self, "_blk", 0) + 1
        first = len(self.items)
        if max_lines and len(lines) > max_lines:
            self._problem(f"text needs {len(lines)} lines, the space allows {max_lines}: {s[:50]!r}")
        for i, ln in enumerate(lines):
            bx = x if align == "start" else x + width / 2 if align == "middle" else x + width
            self.text(bx, y_top + ASC * size + i * size * leading, ln, size, family, weight, fill, align, halo=halo)
            if measure(ln, size, family, weight) > width + 0.5:
                self._problem(f"word too wide for its space ({width:.0f} pt): {ln!r}")
        for it in self.items[first:]:
            if it["t"] == "text":
                it["blk"], it["leading"], it["bw"] = self._blk, leading, width
        return (len(lines) - 1) * size * leading + (ASC + DESC) * size, lines

    def _problem(self, msg):
        self.items.append(dict(t="problem", msg=msg))

    def image(self, path, x, y, w, h=None):
        """A raster image (a photo, a logo) at an exact box. h=None keeps the aspect ratio."""
        if not os.path.exists(path):
            self._problem(f"image not found: {path}")
            h = h or w * 0.6
        elif h is None:
            from PIL import Image as _I
            with _I.open(path) as im:
                h = w * im.height / im.width
        self.items.append(dict(t="image", path=os.path.abspath(path), x=x, y=y, w=w, h=h, kind="shape"))
        return Box(x, y, w, h)

    def place(self, sub, x, y, k=1.0, skip_heading=False, pdf_only=False):
        """Copy another Scene into this one with its top-left at (x, y), scaled by k. Text sizes scale too,
        so the minimum-size check applies at the size it is shown here."""
        import copy
        self._blk = getattr(self, "_blk", 0) + 1000
        dy = getattr(sub, "heading_bottom", 0) if skip_heading else 0
        y = y - dy * k
        for it in sub.items:
            if it.get("kind") == "bg" or (skip_heading and it.get("heading")):
                continue
            n = copy.deepcopy(it)
            if pdf_only:
                n["pdf_only"] = True
            t = n["t"]
            if t in ("rect", "image"):
                n.update(x=x + it["x"] * k, y=y + it["y"] * k, w=it["w"] * k, h=it["h"] * k)
                if t == "rect":
                    n["r"] = it["r"] * k
                    n["sw"] = it["sw"] * k
            elif t == "circle":
                n.update(cx=x + it["cx"] * k, cy=y + it["cy"] * k, r=it["r"] * k, sw=it["sw"] * k)
            elif t == "poly":
                n["pts"] = [(x + a * k, y + b * k) for a, b in it["pts"]]
                n["sw"] = it.get("sw", 1) * k
                if "length" in n:
                    n["length"] = it["length"] * k
            elif t == "text":
                bx, by, bw, bh = it["bbox"]
                n.update(x=x + it["x"] * k, y=y + it["y"] * k, size=it["size"] * k,
                         bbox=(x + bx * k, y + by * k, bw * k, bh * k))
                if "blk" in n:
                    n["blk"] += self._blk
                    n["bw"] = it["bw"] * k
            self.items.append(n)
        return Box(x, y + dy * k, sub.w * k, (sub.h - dy) * k)

    def to_json(self):
        import json
        def r(v):
            if isinstance(v, float):
                return round(v, 2)
            if isinstance(v, (list, tuple)):
                return [r(x) for x in v]
            if isinstance(v, dict):
                return {k: r(x) for k, x in v.items()}
            return v
        return json.dumps({"w": self.w, "h": self.h, "title": self.title, "alt": self.alt, "items": r(self.items)})

    @classmethod
    def from_json(cls, text):
        import json
        d = json.loads(text)
        s = cls(d["w"], d["h"], title=d["title"], alt=d["alt"], background=None)
        s.items = [dict(it, bbox=tuple(it["bbox"])) if it["t"] == "text" else it for it in d["items"]]
        for it in s.items:
            if it["t"] == "poly":
                it["pts"] = [tuple(p) for p in it["pts"]]
        return s

    # -------------------------------------------------------------- composite marks
    def box(self, x, y, w, h=None, head="", body="", tone="plain", shape="service", align="start",
            head_size=None, body_size=None, pad_x=10, pad_y=9, badge=None, valign="middle"):
        """A box sized to its text. shape: service (radius 6), person (pill), square. tone: see tokens.TONES.
        badge: a number in a disc on the top-left corner. Returns a Box."""
        fill, stroke, ink = T.TONES[tone]
        hs = head_size or T.SCALE_FIG["head"]
        bs = body_size or T.SCALE_FIG["body"]
        inner = w - 2 * pad_x
        ind = 21 if badge is not None and align == "start" else 0
        hl = wrap(head, hs, inner - ind, "sans", "semibold") if head else []
        bl = wrap(body, bs, inner - ind, "sans") if body else []
        need = 2 * pad_y + (len(hl) * hs * 1.25 if hl else 0) + (len(bl) * bs * 1.3 if bl else 0) \
            - (0.25 * hs if hl and not bl else 0) - (0.3 * bs if bl else 0) + (3 if hl and bl else 0)
        if h is None:
            h = math.ceil(need)
        elif need > h + 0.5:
            self._problem(f"box {head or body!r} needs {need:.0f} pt of height, has {h:.0f}")
        r = {"service": 6, "person": min(h / 2, 16), "square": 0}[shape]
        self.rect(x, y, w, h, fill=fill, stroke=stroke, sw=1.0 if tone != "solid" else 0, r=r,
                  dash=(4, 3) if tone == "planned" else None)
        ty = y + ((h - need) / 2 if valign == "middle" else 0) + pad_y
        tx = x + pad_x + ind if align == "start" else x + w / 2
        if badge is not None:
            if align == "start":
                self.disc(x + pad_x + 8, ty + 0.36 * hs, badge)
            else:
                self.disc(x + w / 2, y - 0.01, badge)
        anchor = "start" if align == "start" else "middle"
        head_fill = "on-accent" if tone in ("solid", "deep") else "ink" if tone != "mute" else "quiet"
        for ln in hl:
            self.text(tx, ty + ASC * hs, ln, hs, "sans", "semibold", head_fill, anchor)
            if measure(ln, hs, "sans", "semibold") > inner - ind + 0.5:
                self._problem(f"word too wide for box {head!r}: {ln!r}")
            ty += hs * 1.25
        if hl and bl:
            ty += 3
        body_fill = "on-accent" if tone in ("solid", "deep") else "quiet"
        for ln in bl:
            self.text(tx, ty + ASC * bs, ln, bs, "sans", "regular", body_fill, anchor)
            if measure(ln, bs) > inner - ind + 0.5:
                self._problem(f"word too wide for box {body!r}: {ln!r}")
            ty += bs * 1.3
        return Box(x, y, w, h, label=head or body)

    def box_height(self, w, head="", body="", head_size=None, body_size=None, pad_x=10, pad_y=9, badge=None):
        """The height box() would choose for this text, without drawing anything."""
        probe = Scene.__new__(Scene)
        probe.items = []
        b = Scene.box(probe, 0, 0, w, None, head, body, head_size=head_size, body_size=body_size, pad_x=pad_x,
                      pad_y=pad_y, badge=badge)
        return b.h

    def row(self, x, y, width, specs, gap=28, **kw):
        """Boxes side by side across `width`, all the height of the tallest. specs: list of dicts with
        head, body, tone (and optionally badge). Returns the boxes; connect them with connect()."""
        n = len(specs)
        x, width = x + 0.5, width - 1
        w = (width - gap * (n - 1)) / n
        h = max(self.box_height(w, s.get("head", ""), s.get("body", ""), badge=s.get("badge"),
                                head_size=kw.get("head_size"), body_size=kw.get("body_size")) for s in specs)
        kw.setdefault("valign", "top")
        return [self.box(x + i * (w + gap), y, w, h, **{**kw, **s}) for i, s in enumerate(specs)]

    def column(self, x, y, width, specs, gap=22, **kw):
        """Boxes stacked top to bottom, each the height its text needs."""
        out = []
        for s in specs:
            b = self.box(x + 0.5, y, width - 1, **{**kw, **s})
            out.append(b)
            y += b.h + gap
        return out

    def disc(self, cx, cy, n, r=8.5, tone="solid"):
        fill = {"solid": "accent", "deep": "accent-deep", "good": "good", "mute": "mute"}[tone]
        self.circle(cx, cy, r, fill=fill, stroke="paper", sw=1.5, kind="mark")
        self.text(cx, cy + 0.36 * 9, str(n), 9, "sans", "bold", "on-accent" if tone != "mute" else "ink", "middle")

    def arrow(self, x1, y1, x2, y2, kind="flow", head=6.5, label=None, label_side="above"):
        """Straight arrow; the tip lands exactly on (x2, y2)."""
        col, w, d = LINE_KINDS[kind]
        a = math.atan2(y2 - y1, x2 - x1)
        bx, by = x2 - head * math.cos(a), y2 - head * math.sin(a)
        self.items.append(dict(t="poly", pts=[(x1, y1), (bx, by)], fill=None, stroke=col, sw=w, dash=d,
                               closed=False, kind="line", join="round", arrow=True,
                               length=math.hypot(x2 - x1, y2 - y1)))
        px, py = math.sin(a) * head * 0.55, -math.cos(a) * head * 0.55
        self.poly([(x2, y2), (bx + px, by + py), (bx - px, by - py)], fill=col, kind="mark")
        if label:
            mx, my = (x1 + x2) / 2, (y1 + y2) / 2
            ls = T.SCALE_FIG["label"]
            if abs(y2 - y1) < 1:   # horizontal: label above
                self.text(mx, my - 5 if label_side == "above" else my + 5 + ASC * ls, label, ls, fill="quiet",
                          anchor="middle")
            else:
                self.text(mx + 6, my + 3, label, ls, fill="quiet")

    def elbow(self, points, kind="flow", head=6.5, label=None):
        """Arrow along a polyline of right angles; the last segment carries the head."""
        if len(points) > 2:
            self.polyline(points[:-1], kind)
        self.arrow(*points[-2], *points[-1], kind=kind, head=head)
        if label:
            (x1, y1), (x2, y2) = points[len(points) // 2 - 1], points[len(points) // 2]
            self.text((x1 + x2) / 2 + 5, (y1 + y2) / 2 - 4, label, T.SCALE_FIG["label"], fill="quiet")

    def connect(self, a, b, kind="flow", label=None, gap=0.0):
        """Arrow from box a to box b, edge to edge. Same row: horizontal; same column: vertical;
        otherwise a right-angle path that leaves a's side and enters b's top or bottom."""
        if abs(a.cy - b.cy) < 2:
            if b.x >= a.right_x:
                self.arrow(a.right_x + gap, a.cy, b.x - gap, b.cy, kind, label=label)
            else:
                self.arrow(a.x - gap, a.cy, b.right_x + gap, b.cy, kind, label=label)
        elif abs(a.cx - b.cx) < 2:
            if b.y >= a.bottom_y:
                self.arrow(a.cx, a.bottom_y + gap, b.cx, b.y - gap, kind, label=label)
            else:
                self.arrow(a.cx, a.y - gap, b.cx, b.bottom_y + gap, kind, label=label)
        else:
            sx = a.right_x if b.cx > a.cx else a.x
            ty = b.y if b.cy > a.cy else b.bottom_y
            self.elbow([(sx, a.cy), (b.cx, a.cy), (b.cx, ty)], kind, label=label)

    def eyebrow(self, x, y, s, fill="accent", size=None):
        size = size or T.SCALE_FIG["small"]
        return self.text(x, y, s, size, "sans", "semibold", fill, tracking=0.12, upper=True)

    def heading(self, x, y, title, sub=None, width=None):
        """The figure's own finding title (serif) and an optional quiet sub-line. Returns the y below it."""
        ts = T.SCALE_FIG["title"]
        width = width or self.w - x
        first = len(self.items)
        y0 = y
        h, _ = self.textblock(x, y, width, title, ts, "serif", "semibold", leading=1.2)
        y += h + 6
        if sub:
            h2, _ = self.textblock(x, y, width, sub, T.SCALE_FIG["label"], fill="quiet")
            y += h2 + 4
        for it in self.items[first:]:
            it["heading"] = True
        self.heading_bottom = y + 8 - y0
        return y

    def note(self, x, y, s, width=None, size=None):
        size = size or T.SCALE_FIG["small"]
        h, _ = self.textblock(x, y, width or self.w - x, s, size, fill="quiet")
        return h

    def cross(self, cx, cy, s=5, kind="warn"):
        """A cut mark on a link that is down."""
        col = LINE_KINDS[kind][0]
        self.line(cx - s, cy - s, cx + s, cy + s, stroke=col, sw=2.2, decor=True)
        self.line(cx - s, cy + s, cx + s, cy - s, stroke=col, sw=2.2, decor=True)

    def tick(self, cx, cy, s=4, fill="good"):
        self.poly([(cx - s, cy), (cx - s / 3, cy + s * 0.7), (cx + s, cy - s * 0.75)], stroke=fill, sw=1.6,
                  closed=False, kind="mark")

    # -------------------------------------------------------------- checks
    def check(self):
        P = [it["msg"] for it in self.items if it["t"] == "problem"]
        texts = [(i, it) for i, it in enumerate(self.items) if it["t"] == "text" and it.get("check", True)]
        shapes = [(i, it) for i, it in enumerate(self.items) if it["t"] in ("rect", "circle") and it["kind"] == "shape"]
        lines = [it for it in self.items if it["t"] == "poly" and it["kind"] == "line"]
        for _, t in texts:
            x, y, w, h = t["bbox"]
            name = repr(t["s"][:40])
            if t["size"] < self.min_text - 1e-6:
                P.append(f"text {name} is {t['size']} pt; the minimum here is {self.min_text} pt")
            if x < -0.5 or y < -0.5 or x + w > self.w + 0.5 or y + h > self.h + 0.5:
                P.append(f"text {name} is clipped by the canvas edge (box {x:.0f},{y:.0f} {w:.0f}x{h:.0f}, "
                         f"canvas {self.w:.0f}x{self.h:.0f})")
        for it in self.items:
            if it["t"] in ("rect", "circle", "poly") and it.get("kind") != "bg":
                x0, y0, x1, y1 = _extent(it)
                if x0 < -0.3 or y0 < -0.3 or x1 > self.w + 0.3 or y1 > self.h + 0.3:
                    P.append(f"a shape runs off the canvas ({x0:.1f},{y0:.1f} to {x1:.1f},{y1:.1f}; canvas "
                             f"{self.w:.0f}x{self.h:.0f}); inset it by half its stroke")
                    break
        # text on text
        for a in range(len(texts)):
            for b in range(a + 1, len(texts)):
                ta, tb = texts[a][1], texts[b][1]
                if _overlap(ta["bbox"], tb["bbox"], -0.6):
                    P.append(f"text {ta['s'][:30]!r} overlaps text {tb['s'][:30]!r}")
        # text across a box edge
        for _, t in texts:
            tb = t["bbox"]
            for _, s in shapes:
                sb = _shape_bbox(s)
                if sb[2] < 4 or sb[3] < 4:
                    continue
                if _overlap(tb, sb, -0.8) and not _inside(tb, sb, 1.5):
                    P.append(f"text {t['s'][:40]!r} crosses the edge of a shape at "
                             f"({sb[0]:.0f},{sb[1]:.0f} {sb[2]:.0f}x{sb[3]:.0f})")
        # labels sitting on drawn objects (isometric volumes)
        solids = [it for it in self.items if it["t"] == "poly" and it["kind"] == "solid"]
        for _, t in texts:
            x, y, w, h = t["bbox"]
            r = (x + 0.5, y + 0.5, w - 1, h - 1)
            for sp in solids:
                if _poly_rect(sp["pts"], r):
                    P.append(f"label {t['s'][:40]!r} sits on top of a drawn object; move it off with a leader line")
                    break
        # line through text
        for _, t in texts:
            if t["halo"]:
                continue
            x, y, w, h = t["bbox"]
            inner = (x + 1, y + 1, w - 2, h - 2)
            for ln in lines:
                pts = ln["pts"]
                if any(_seg_rect(pts[k], pts[k + 1], inner) for k in range(len(pts) - 1)):
                    P.append(f"a line runs through text {t['s'][:40]!r}")
                    break
        # arrows
        for ln in lines:
            if ln.get("arrow") and ln["length"] < 14:
                P.append(f"arrow at {ln['pts'][0][0]:.0f},{ln['pts'][0][1]:.0f} is {ln['length']:.0f} pt long; "
                         f"it needs 14 pt to read as an arrow")
        # contrast against what is under the text
        for i, t in texts:
            x, y, w, h = t["bbox"]
            cx, cy = x + w / 2, y + h / 2
            under = "paper" if t["halo"] else self._fill_under(cx, cy, i)
            need = 3.0 if (t["size"] >= 14 or (t["size"] >= 11 and t["weight"] in ("bold", "semibold"))) else 4.5
            ratio = T.contrast(t["fill"], under)
            if ratio < need:
                P.append(f"text {t['s'][:40]!r} has contrast {ratio:.1f}:1 on {under}; it needs {need}:1")
        return P

    def _fill_under(self, cx, cy, upto):
        found = self.background or "paper"
        for it in self.items[:upto]:
            if it["t"] == "rect" and it["fill"] and it.get("opacity", 1) >= 0.5:
                if it["x"] <= cx <= it["x"] + it["w"] and it["y"] <= cy <= it["y"] + it["h"]:
                    found = it["fill"]
            elif it["t"] == "circle" and it["fill"]:
                if math.hypot(cx - it["cx"], cy - it["cy"]) <= it["r"]:
                    found = it["fill"]
            elif it["t"] == "poly" and it["fill"] and it["closed"] and len(it["pts"]) >= 3:
                if _point_in_poly(cx, cy, it["pts"]):
                    found = it["fill"]
        return found

    def content_bottom(self):
        ys = []
        for it in self.items:
            if it["t"] == "text":
                ys.append(it["bbox"][1] + it["bbox"][3])
            elif it["t"] in ("rect", "circle", "poly") and it.get("kind") != "bg":
                ys.append(_extent(it)[3])
        return max(ys) if ys else 0

    def fit(self, pad=4):
        """Shrink (or grow) the canvas height to the content plus `pad`."""
        self.h = math.ceil(self.content_bottom() + pad)
        for it in self.items:
            if it.get("kind") == "bg":
                it["h"] = self.h
        return self.h

    # -------------------------------------------------------------- output
    def save(self, base, formats=("svg", "pdf", "png"), scale=2.5, strict=True):
        """Check, then write base.svg / base.pdf / base.png. Raises FigureCheckError if strict and the
        figure fails; the files are not written. Returns the list of paths written."""
        problems = self.check()
        if problems and strict:
            raise FigureCheckError(problems, os.path.basename(base))
        d = os.path.dirname(os.path.abspath(base))
        os.makedirs(d, exist_ok=True)
        out = []
        if "svg" in formats:
            with open(base + ".svg", "w", encoding="utf-8") as f:
                f.write(self.to_svg())
            out.append(base + ".svg")
        with open(base + ".scene.json", "w", encoding="utf-8") as f:
            f.write(self.to_json())   # lets the document and deck builders draw it as vectors
        if "pdf" in formats or "png" in formats:
            self.to_pdf(base + ".pdf")
            out.append(base + ".pdf")
        if "png" in formats:
            out.append(render_png(base + ".pdf", base + ".png", scale))
            if "pdf" not in formats:
                os.remove(base + ".pdf")
                out.remove(base + ".pdf")
        for p in problems:
            print("WARNING", p)
        return out

    def to_svg(self, dark=False):
        parts = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {self.w:g} {self.h:g}" '
                 f'width="{self.w:g}" height="{self.h:g}" role="img" aria-label="{escape(self.alt)}">',
                 f"<title>{escape(self.title)}</title>"]
        for it in self.items:
            parts.append(_svg_item(it))
        parts.append("</svg>")
        return "\n".join(p for p in parts if p)

    def to_pdf(self, path):
        from reportlab.pdfgen import canvas as rlcanvas
        T.register_fonts()
        c = rlcanvas.Canvas(path, pagesize=(self.w, self.h), pageCompression=1)
        c.setTitle(self.title)
        c.setSubject(self.alt)
        self.draw_reportlab(c, 0, 0, 1.0, self.h)
        c.showPage()
        c.save()

    def draw_reportlab(self, c, ox, oy, k, page_h):
        """Draw onto a ReportLab canvas with the figure's top-left at (ox, oy) in top-down page coordinates,
        scaled by k. page_h is the page height (to flip y)."""
        for it in self.items:
            _rl_item(c, it, ox, oy, k, page_h)

    def draw_pptx(self, slide, ox, oy, k=1.0):
        """Draw as native, editable PowerPoint shapes with the top-left at (ox, oy) points."""
        from . import pptx_backend
        pptx_backend.draw(slide, self, ox, oy, k)


# ------------------------------------------------------------------ geometry helpers

def _overlap(a, b, tol=0.0):
    return (a[0] < b[0] + b[2] + tol and b[0] < a[0] + a[2] + tol and
            a[1] < b[1] + b[3] + tol and b[1] < a[1] + a[3] + tol)


def _inside(a, b, margin=0.0):
    return (a[0] >= b[0] + margin - 0.01 and a[1] >= b[1] + margin * 0.5 - 0.01 and
            a[0] + a[2] <= b[0] + b[2] - margin + 0.01 and a[1] + a[3] <= b[1] + b[3] - margin * 0.5 + 0.01)


def _extent(it):
    hs = (it.get("sw") or 0) / 2 if it.get("stroke") else 0
    if it["t"] == "poly" and not it["closed"]:
        hs = 0
    if it["t"] in ("rect", "image"):
        return (it["x"] - hs, it["y"] - hs, it["x"] + it["w"] + hs, it["y"] + it["h"] + hs)
    if it["t"] == "circle":
        r = it["r"] + hs
        return (it["cx"] - r, it["cy"] - r, it["cx"] + r, it["cy"] + r)
    xs = [p[0] for p in it["pts"]]
    ys = [p[1] for p in it["pts"]]
    return (min(xs) - hs, min(ys) - hs, max(xs) + hs, max(ys) + hs)


def _shape_bbox(s):
    if s["t"] == "rect":
        return (s["x"], s["y"], s["w"], s["h"])
    return (s["cx"] - s["r"] * 0.72, s["cy"] - s["r"] * 0.72, s["r"] * 1.44, s["r"] * 1.44)


def _seg_rect(p, q, r):
    x, y, w, h = r
    if w <= 0 or h <= 0:
        return False
    (x1, y1), (x2, y2) = p, q
    if max(x1, x2) < x or min(x1, x2) > x + w or max(y1, y2) < y or min(y1, y2) > y + h:
        return False
    if x <= x1 <= x + w and y <= y1 <= y + h:
        return True
    edges = [((x, y), (x + w, y)), ((x + w, y), (x + w, y + h)), ((x, y + h), (x + w, y + h)), ((x, y), (x, y + h))]
    return any(_seg_seg(p, q, a, b) for a, b in edges)


def _seg_seg(p1, p2, p3, p4):
    def orient(a, b, c):
        v = (b[1] - a[1]) * (c[0] - b[0]) - (b[0] - a[0]) * (c[1] - b[1])
        return 0 if abs(v) < 1e-9 else (1 if v > 0 else 2)
    o1, o2, o3, o4 = orient(p1, p2, p3), orient(p1, p2, p4), orient(p3, p4, p1), orient(p3, p4, p2)
    return o1 != o2 and o3 != o4


def _poly_rect(pts, r):
    x, y, w, h = r
    corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x + w / 2, y + h / 2)]
    if any(_point_in_poly(cx, cy, pts) for cx, cy in corners):
        return True
    if any(x <= px <= x + w and y <= py <= y + h for px, py in pts):
        return True
    n = len(pts)
    return any(_seg_rect(pts[i], pts[(i + 1) % n], r) for i in range(n))


def _point_in_poly(x, y, pts):
    inside = False
    j = len(pts) - 1
    for i in range(len(pts)):
        xi, yi = pts[i]
        xj, yj = pts[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi:
            inside = not inside
        j = i
    return inside


# ------------------------------------------------------------------ SVG backend

_WEIGHT = {"regular": "400", "semibold": "600", "bold": "700", "italic": "400"}


def _svg_paint(it):
    s = f' fill="{color(it["fill"])}"' if it.get("fill") else ' fill="none"'
    if it.get("stroke") and it.get("sw", 0) > 0:
        s += f' stroke="{color(it["stroke"])}" stroke-width="{it["sw"]:g}"'
        if it.get("dash"):
            s += f' stroke-dasharray="{" ".join(str(v) for v in it["dash"])}"'
    if it.get("opacity", 1) < 1:
        s += f' opacity="{it["opacity"]:g}"'
    return s


def _svg_item(it):
    t = it["t"]
    if t == "rect":
        r = f' rx="{it["r"]:g}"' if it["r"] else ""
        return (f'<rect x="{it["x"]:.2f}" y="{it["y"]:.2f}" width="{it["w"]:.2f}" height="{it["h"]:.2f}"{r}'
                f'{_svg_paint(it)}/>')
    if t == "circle":
        return f'<circle cx="{it["cx"]:.2f}" cy="{it["cy"]:.2f}" r="{it["r"]:g}"{_svg_paint(it)}/>'
    if t == "poly":
        d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in it["pts"]) + (" Z" if it["closed"] else "")
        return f'<path d="{d}" stroke-linejoin="{it.get("join", "round")}" stroke-linecap="round"{_svg_paint(it)}/>'
    if t == "image":
        import base64
        ext = os.path.splitext(it["path"])[1].lower().strip(".").replace("jpg", "jpeg")
        try:
            with open(it["path"], "rb") as f:
                data = base64.b64encode(f.read()).decode()
        except OSError:
            return ""
        return (f'<image x="{it["x"]:.2f}" y="{it["y"]:.2f}" width="{it["w"]:.2f}" height="{it["h"]:.2f}" '
                f'href="data:image/{ext};base64,{data}"/>')
    if t == "text":
        anchor = {"start": "start", "middle": "middle", "end": "end"}[it["anchor"]]
        style = ' font-style="italic"' if it["weight"] == "italic" else ""
        ls = f' letter-spacing="{it["tracking"] * it["size"]:.2f}"' if it["tracking"] else ""
        halo = (f' stroke="{C["paper"]}" stroke-width="3" paint-order="stroke" stroke-linejoin="round"'
                if it["halo"] else "")
        return (f'<text x="{it["x"]:.2f}" y="{it["y"]:.2f}" font-family="{escape(T.CSS_STACK[it["family"]])}" '
                f'font-size="{it["size"]:g}" font-weight="{_WEIGHT[it["weight"]]}"{style}{ls} '
                f'text-anchor="{anchor}" fill="{color(it["fill"])}"{halo}>{escape(it["s"])}</text>')
    return ""


# ------------------------------------------------------------------ ReportLab backend

def _rl_paint(c, it):
    from reportlab.lib.colors import HexColor
    fill = bool(it.get("fill"))
    stroke = bool(it.get("stroke")) and it.get("sw", 0) > 0
    if fill:
        c.setFillColor(HexColor(color(it["fill"])))
    if stroke:
        c.setStrokeColor(HexColor(color(it["stroke"])))
    return fill, stroke


def _rl_item(c, it, ox, oy, k, H):
    from reportlab.lib.colors import HexColor
    t = it["t"]
    if t in ("problem",):
        return
    c.saveState()
    if t in ("rect", "circle", "poly"):
        fill, stroke = _rl_paint(c, it)
        if stroke:
            c.setLineWidth(it["sw"] * k)
            c.setDash([v * k for v in it["dash"]] if it.get("dash") else [])
            c.setLineJoin(1)
            c.setLineCap(1)
        if it.get("opacity", 1) < 1:
            c.setFillAlpha(it["opacity"])
            c.setStrokeAlpha(it["opacity"])
    if t == "rect":
        x, y = ox + it["x"] * k, H - (oy + (it["y"] + it["h"]) * k)
        if it["r"]:
            c.roundRect(x, y, it["w"] * k, it["h"] * k, it["r"] * k, stroke=int(stroke), fill=int(fill))
        else:
            c.rect(x, y, it["w"] * k, it["h"] * k, stroke=int(stroke), fill=int(fill))
    elif t == "circle":
        c.circle(ox + it["cx"] * k, H - (oy + it["cy"] * k), it["r"] * k, stroke=int(stroke), fill=int(fill))
    elif t == "poly":
        p = c.beginPath()
        for n, (x, y) in enumerate(it["pts"]):
            X, Y = ox + x * k, H - (oy + y * k)
            p.moveTo(X, Y) if n == 0 else p.lineTo(X, Y)
        if it["closed"]:
            p.close()
        c.drawPath(p, stroke=int(stroke), fill=int(fill and it["closed"]))
    elif t == "image":
        if os.path.exists(it["path"]):
            c.drawImage(it["path"], ox + it["x"] * k, H - (oy + (it["y"] + it["h"]) * k), it["w"] * k, it["h"] * k,
                        mask="auto")
    elif t == "text":
        size = it["size"] * k
        fn = T.font_name(it["family"], it["weight"])
        w = measure(it["s"], it["size"], it["family"], it["weight"], it["tracking"], office=False) * k
        x = ox + it["x"] * k
        if it["anchor"] == "middle":
            x -= w / 2
        elif it["anchor"] == "end":
            x -= w
        y = H - (oy + it["y"] * k)
        for halo_pass in ([True, False] if it["halo"] else [False]):
            c.saveState()  # the text render mode is graphics state: isolate each pass
            to = c.beginText(x, y)
            to.setFont(fn, size)
            if it["tracking"]:
                to.setCharSpace(it["tracking"] * size)
            if halo_pass:
                to.setTextRenderMode(1)
                to.setStrokeColor(HexColor(C["paper"]))
                c.setLineWidth(3 * k)
                c.setLineJoin(1)
            else:
                to.setTextRenderMode(0)
                to.setFillColor(HexColor(color(it["fill"])))
            to.textOut(it["s"])
            c.drawText(to)
            c.restoreState()
    c.restoreState()


# ------------------------------------------------------------------ raster

def render_png(pdf, png, scale=2.5, page=0):
    """Render one page of a PDF to PNG. Tries PyMuPDF, then pdftoppm. Returns the PNG path."""
    try:
        import pymupdf as fitz  # noqa
    except ImportError:
        try:
            import fitz  # noqa
        except ImportError:
            fitz = None
    if fitz is not None:
        doc = fitz.open(pdf)
        pix = doc[page].get_pixmap(matrix=fitz.Matrix(scale, scale), alpha=False)
        pix.save(png)
        doc.close()
        return png
    if shutil.which("pdftoppm"):
        stem = png[:-4]
        subprocess.run(["pdftoppm", "-png", "-r", str(int(72 * scale)), "-f", str(page + 1), "-l", str(page + 1),
                        "-singlefile", pdf, stem], check=True)
        return png
    raise RuntimeError("No PDF renderer: install PyMuPDF (pip install pymupdf) or poppler (pdftoppm)")
