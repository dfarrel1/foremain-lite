"""Slide decks in the house style: one source, a native PowerPoint file and a matching PDF.

    from house.deck import Deck
    d = Deck(footer="Corner Bakery - board meeting, 12 March 2026")
    d.title("A second shop by June", eyebrow="Board meeting", subtitle="What it costs, what it earns, "
            "and the one decision we need today", figure=iso_scene)
    d.statement("Demand already exceeds what one kitchen can bake.", eyebrow="Why now")
    d.chart("Saturday sell-outs started in March", labels=[...], series={"Loaves": [...]}, highlight=[3, 4, 5])
    d.points("Three things make June realistic", ["Lease: signed ...", "Ovens: ...", "Staff: ..."])
    d.numbers("The case in three numbers", [("$84k", "fit-out and ovens"), ("14 months", "to pay back"), ...])
    d.decisions("Two decisions today", ["Approve the $84,000 budget", "Name the shop lead"])
    d.save("out/bakery-deck")      # checks every slide, then writes .pptx, .pdf and a contact sheet .png

Slides are 960 x 540 points (13.33 x 7.5 in, 16:9). Every slide is checked before anything is written:
headline at most two lines, nothing below 10 pt, nothing past the footer line, no text overlaps, contrast.
Charts and tables are native PowerPoint objects (editable) in the .pptx and drawn vectors in the PDF.
"""
import os

from . import figures as F
from . import tokens as T
from .scene import ASC, FigureCheckError, Scene, render_png
from .tokens import measure, wrap

W, H = 960.0, 540.0
M = 60.0                  # side margin
CONTENT_BOTTOM = 486.0    # nothing below this but the footer
SS = T.SCALE_SLIDE


# What save() refuses on top of every figure check, slide by slide.
CHECKS = [
    "a headline over two lines", "a title slide over three lines", "more than five points",
    "a point over 24 words", "a table over seven rows", "content past the footer line",
]


LAYOUTS = ["title", "statement", "section", "points", "figure", "chart", "table", "cards", "numbers",
           "decisions", "closing"]

class DeckCheckError(Exception):
    pass


class _Slide:
    def __init__(self, scene, natives=(), notes=None, kind=""):
        self.scene, self.natives, self.notes, self.kind = scene, list(natives), notes, kind


class Deck:
    def __init__(self, footer="", page_numbers=True, min_text=None):
        self.footer, self.page_numbers = footer, page_numbers
        self.min_text = min_text or T.MIN_SLIDE_PT
        self.slides = []
        self.problems = []

    # ------------------------------------------------------------ frame
    def _new(self, title, alt, bg="paper"):
        s = Scene(W, H, title=title, alt=alt if len(alt) >= 40 else (alt + " " + title).ljust(40, "."),
                  min_text=self.min_text, background=bg)
        return s

    def _frame(self, s, n_slide, dark=False):
        if self.footer:
            s.text(M, H - 24, self.footer, SS["footer"], fill="on-accent" if dark else "quiet")
        if self.page_numbers:
            s.text(W - M, H - 24, str(n_slide), SS["footer"], fill="on-accent" if dark else "quiet", anchor="end")

    def _head(self, s, headline, eyebrow=None, dark=False, width=W - 2 * M):
        y = 58
        if eyebrow:
            s.eyebrow(M, y, eyebrow, fill="on-accent" if dark else "accent", size=SS["eyebrow"])
            y += 14
        size = SS["headline"]
        lines = wrap(headline, size, width, "serif", "regular")
        if len(lines) > 2:
            self.problems.append(f"slide {len(self.slides) + 1}: headline needs {len(lines)} lines; at most 2. "
                                 f"Shorten it: {headline!r}")
        h, _ = s.textblock(M, y + 6, width, headline, size, "serif", "regular",
                           fill="on-accent" if dark else "ink", leading=1.12)
        return y + 6 + h + 26

    def _add(self, s, natives=(), notes=None, kind="", dark=False):
        self._frame(s, len(self.slides) + 1, dark)
        if s.content_bottom() > H - 12:
            self.problems.append(f"slide {len(self.slides) + 1}: content runs off the slide")
        self.slides.append(_Slide(s, natives, notes, kind))
        return s

    def _check_bottom(self, s, y, what):
        if y > CONTENT_BOTTOM + 0.5:
            self.problems.append(f"slide {len(self.slides) + 1}: {what} ends at {y:.0f} pt, past the content "
                                 f"line at {CONTENT_BOTTOM:.0f}. Cut text or split the slide.")

    def _fit_figure(self, s, fig, x, y, w, h, pdf_only=False):
        """Place a Scene inside a box, scaled to fit (never above 2.2x), centred horizontally."""
        fh = fig.h - getattr(fig, "heading_bottom", 0)
        k = min(w / fig.w, h / fh, 2.2)
        ox = x + (w - fig.w * k) / 2
        spare = h - fh * k
        oy = y + (spare / 3 if spare > h * 0.35 else 0)   # a short figure sits a third of the way down
        return s.place(fig, ox, oy, k, skip_heading=True, pdf_only=pdf_only)

    # ------------------------------------------------------------ layouts
    def title(self, title, eyebrow=None, subtitle=None, figure=None, notes=None, date=None):
        """Dark opening slide. figure: a Scene (an isometric illustration works best) on the right."""
        s = self._new(title, f"Title slide: {title}. {subtitle or ''}", bg="accent-deep")
        tw = 400 if figure else W - 2 * M - 120
        y = 150 if figure else 170
        if eyebrow:
            s.eyebrow(M, y, eyebrow, fill="on-accent", size=SS["eyebrow"])
            y += 22
        lines = wrap(title, SS["title"], tw, "serif")
        if len(lines) > 3:
            self.problems.append(f"title slide: title needs {len(lines)} lines; at most 3")
        h, _ = s.textblock(M, y, tw, title, SS["title"], "serif", fill="on-accent", leading=1.08)
        y += h + 22
        if subtitle:
            h, _ = s.textblock(M, y, min(tw, 420), subtitle, SS["body"], fill="on-accent", leading=1.35)
            y += h
        if date:
            s.text(M, H - 52, date, SS["small"], fill="on-accent")
        if figure is not None:
            # light plate behind the figure so its own colours keep their contrast
            fx, fy, fw, fh = 500, 92, 400, 340
            self._fit_figure(s, figure, fx, fy, fw, fh)
        self._check_bottom(s, y, "title text")
        return self._add(s, notes=notes, kind="title", dark=True)

    def statement(self, text, eyebrow=None, sub=None, notes=None):
        """One sentence on the full accent colour: the point of a section, or the answer."""
        s = self._new(text, f"Statement: {text}", bg="accent")
        y = 150
        if eyebrow:
            s.eyebrow(M, y, eyebrow, fill="on-accent", size=SS["eyebrow"])
            y += 26
        lines = wrap(text, SS["statement"], 760, "serif")
        if len(lines) > 4:
            self.problems.append(f"statement slide: {len(lines)} lines; at most 4. Shorten: {text!r}")
        h, _ = s.textblock(M, y, 760, text, SS["statement"], "serif", fill="on-accent", leading=1.15)
        y += h + 24
        if sub:
            h, _ = s.textblock(M, y, 640, sub, SS["body"] - 1, fill="on-accent", leading=1.4)
            y += h
        self._check_bottom(s, y, "statement")
        return self._add(s, notes=notes, kind="statement", dark=True)

    def section(self, title, eyebrow=None, notes=None):
        """A divider between parts of a long deck."""
        s = self._new(title, f"Section: {title}", bg="panel")
        if eyebrow:
            s.eyebrow(M, 230, eyebrow, size=SS["eyebrow"])
        s.textblock(M, 246, 700, title, SS["title"] - 4, "serif", leading=1.1)
        return self._add(s, notes=notes, kind="section")

    def points(self, headline, points, eyebrow=None, figure=None, note=None, notes=None):
        """Up to five points. 'Lead: rest' sets the lead in bold. With a figure, points take the left third."""
        if len(points) > 5:
            self.problems.append(f"slide {len(self.slides) + 1}: {len(points)} points; at most 5")
        s = self._new(headline, f"{headline}. " + " ".join(points))
        y = self._head(s, headline, eyebrow)
        colw = 330 if figure is not None else 700
        size = SS["body"]
        for p in points:
            if len(p.split()) > 24:
                self.problems.append(f"slide {len(self.slides) + 1}: point has {len(p.split())} words; at most 24: "
                                     f"{p[:40]!r}")
            lead, rest = (p.split(":", 1) + [""])[:2] if ":" in p[:40] else ("", p)
            s.rect(M, y + 2, 3, size * 1.05, fill="accent", kind="decor")
            yy = y
            if lead:
                s.text(M + 16, yy + ASC * size, lead.strip(), size, "sans", "semibold", "ink")
                yy += size * 1.32
            h, _ = s.textblock(M + 16, yy, colw - 16, rest.strip(), size, fill="ink" if not lead else "quiet",
                               leading=1.32)
            y = yy + h + 18
        if note:
            h, _ = s.textblock(M, y + 4, colw, note, SS["small"], fill="quiet")
            y += h + 4
        self._check_bottom(s, y, "points")
        if figure is not None:
            top = 150
            self._fit_figure(s, figure, M + colw + 40, top, W - 2 * M - colw - 40, CONTENT_BOTTOM - top)
        return self._add(s, notes=notes, kind="points")

    def figure(self, headline, figure, eyebrow=None, caption=None, side=None, notes=None):
        """A headline and one figure (a Scene) filling the slide. side: list of (lead, text) shown in a
        panel on the right (the figure then takes two thirds)."""
        s = self._new(headline, f"{headline}. {figure.alt}")
        y = self._head(s, headline, eyebrow)
        cap_h = 26 if caption else 0
        fw = W - 2 * M if not side else 560
        box = self._fit_figure(s, figure, M, y, fw, CONTENT_BOTTOM - y - cap_h)
        yb = box.y + box.h
        if caption:
            h, _ = s.textblock(M, yb + 10, fw, caption, SS["caption"], fill="quiet")
            yb += 10 + h
        self._check_bottom(s, yb, "figure and caption")
        if side:
            x = M + fw + 30
            sw_ = W - M - x
            yy = y
            for lead, text in side:
                s.text(x, yy + ASC * SS["small"], lead, SS["small"], "sans", "semibold", "ink")
                h, _ = s.textblock(x, yy + SS["small"] * 1.4, sw_, text, SS["small"], fill="quiet", leading=1.35)
                yy += SS["small"] * 1.4 + h + 16
            self._check_bottom(s, yy, "side panel")
        return self._add(s, notes=notes, kind="figure")

    def chart(self, headline, labels, series, kind="bar", eyebrow=None, highlight=None, unit="", source=None,
              notes=None, annotate=None):
        """A native chart (editable in PowerPoint) that proves the headline. kind: bar or line.
        series: {name: [values]}; a bar chart takes one series. highlight: bar indices (bar) or the series
        name (line) drawn in the accent colour; the rest are grey."""
        s = self._new(headline, f"{headline}. Chart of {', '.join(series)} by {', '.join(map(str, labels[:6]))}.")
        y = self._head(s, headline, eyebrow)
        cap_h = 24 if source else 0
        box_h = CONTENT_BOTTOM - y - cap_h
        alt = f"{headline}: {', '.join(f'{l} {v}' for l, v in zip(labels, list(series.values())[0]))}."
        if kind == "bar":
            name, vals = next(iter(series.items()))
            fig = F.bar_chart(headline, alt, labels, vals, width=560, height=box_h * 560 / (W - 2 * M) + 40,
                              highlight=highlight, unit=unit, annotate=annotate)
        else:
            fig = F.line_chart(headline, alt, labels, series, width=560, height=box_h * 560 / (W - 2 * M) + 30,
                               highlight=highlight, unit=unit)
        box = self._fit_figure(s, fig, M, y, W - 2 * M, box_h, pdf_only=True)
        if source:
            s.textblock(M, box.y + box.h + 8, W - 2 * M, source, SS["caption"], fill="quiet")
        rect = (box.x, box.y, box.w, box.h)
        native = lambda slide: _native_chart(slide, rect, kind, labels, series, highlight, unit)  # noqa: E731
        return self._add(s, natives=[native], notes=notes, kind="chart")

    def table(self, headline, columns, rows, eyebrow=None, note=None, notes=None, highlight_row=None):
        """A native table. Up to 7 rows; longer belongs in a document. First column is the row label."""
        if len(rows) > 7:
            self.problems.append(f"slide {len(self.slides) + 1}: table has {len(rows)} rows; at most 7 on a slide")
        s = self._new(headline, f"{headline}. Table of {', '.join(columns)}.")
        y = self._head(s, headline, eyebrow)
        size = SS["small"] if len(rows) > 4 else SS["body"] - 2
        tw = W - 2 * M
        widths = _col_widths(columns, rows, size, tw)
        numeric = [_is_numeric([r[j] for r in rows]) for j in range(len(columns))]
        total_row = len(rows) if rows and str(rows[-1][0]).strip().lower().startswith("total") else None
        pad = 10
        layout = []
        est = sum(max(len(wrap(str(c), size, widths[j] - 2 * pad)) for j, c in enumerate(row)) * size * 1.3 + 16
                  for row in [columns] + rows)
        spare = CONTENT_BOTTOM - y - est - (30 if note else 0)
        if spare > 140:
            y += spare / 3          # a short table sits a third of the way down, not under the headline
        yy = y
        for r, row in enumerate([columns] + rows):
            cells = [wrap(str(c), size, widths[j] - 2 * pad, "sans",
                          "semibold" if (r == 0 or j == 0 or r == total_row) else "regular")
                     for j, c in enumerate(row)]
            h = max(len(c) for c in cells) * size * 1.3 + 2 * 8
            layout.append((yy, h, cells))
            yy += h
        first_item = len(s.items)
        for r, (ry, h, cells) in enumerate(layout):
            head = r == 0
            hi = highlight_row is not None and r - 1 == highlight_row
            fill = "accent-deep" if head else ("accent-soft" if hi else None)
            if fill:
                s.rect(M, ry, tw, h, fill=fill, kind="decor", )
            s.line(M, ry + h, M + tw, ry + h, kind="rule")
            if r == total_row:
                s.line(M, ry, M + tw, ry, stroke="ink", sw=1, decor=True)
            x = M
            for j, lines in enumerate(cells):
                wgt = "semibold" if (head or j == 0 or r == total_row) else "regular"
                col = "on-accent" if head else "ink"
                right = numeric[j]
                for k, ln in enumerate(lines):
                    s.text(x + widths[j] - pad if right else x + pad, ry + 8 + ASC * size + k * size * 1.3, ln,
                           size, "sans", wgt, col, "end" if right else "start")
                x += widths[j]
        for it in s.items[first_item:]:
            it["pdf_only"] = True  # the PPTX gets a native table in the same place
        yb = yy
        if note:
            h, _ = s.textblock(M, yb + 10, tw, note, SS["caption"], fill="quiet")
            yb += 10 + h
        self._check_bottom(s, yb, "table")
        native = lambda slide: _native_table(slide, M, y, widths, layout, size, highlight_row, numeric,  # noqa
                                             total_row)
        return self._add(s, natives=[native], notes=notes, kind="table")

    def numbers(self, headline, items, eyebrow=None, note=None, notes=None, dark=False):
        """Two to four numbers that carry the message, each on a top rule, with a short label."""
        if not 2 <= len(items) <= 4:
            self.problems.append(f"slide {len(self.slides) + 1}: numbers slide takes 2 to 4 numbers")
        s = self._new(headline, f"{headline}. " + "; ".join(f"{a} {b}" for a, b in items),
                      bg="accent-deep" if dark else "paper")
        y = self._head(s, headline, eyebrow, dark=dark)
        y = max(y + 20, (y + CONTENT_BOTTOM) / 2 - 90)
        gap = 36
        w = (W - 2 * M - gap * (len(items) - 1)) / len(items)
        size = SS["number"]
        while max(measure(n, size, "serif") for n, _ in items) > w - 6 and size > 30:
            size -= 2
        ink = "on-accent" if dark else "ink"
        yb = y
        for i, (num, label) in enumerate(items):
            x = M + i * (w + gap)
            s.line(x, y, x + w, y, stroke=ink, sw=1.4, decor=True)
            s.text(x, y + 16 + size * 0.86, num, size, "serif", "regular", ink)
            h, _ = s.textblock(x, y + 30 + size, w - 8, label, SS["body"] - 1, fill=ink if dark else "quiet",
                               leading=1.3)
            yb = max(yb, y + 30 + size + h)
        if note:
            h, _ = s.textblock(M, CONTENT_BOTTOM - 30, W - 2 * M, note, SS["small"], fill=ink if dark else "quiet")
        self._check_bottom(s, yb, "numbers")
        return self._add(s, notes=notes, kind="numbers", dark=dark)

    def cards(self, headline, cards, eyebrow=None, note=None, notes=None):
        """Two to four peers side by side: (head, body) or (head, body, tag). The tag is set in mono."""
        if not 2 <= len(cards) <= 4:
            self.problems.append(f"slide {len(self.slides) + 1}: cards slide takes 2 to 4 cards")
        s = self._new(headline, f"{headline}. " + "; ".join(c[0] for c in cards))
        y = self._head(s, headline, eyebrow) + 10
        gap = 18
        w = (W - 2 * M - gap * (len(cards) - 1)) / len(cards)
        hs, bs = 21, SS["small"]
        hts = []
        for c in cards:
            hb = len(wrap(c[1], bs, w - 36)) * bs * 1.38
            hts.append(36 + hs * 1.2 + 10 + hb + (26 if len(c) > 2 else 0) + 18)
        ch = max(max(hts), min(230, (CONTENT_BOTTOM - y) * 0.62))
        for i, c in enumerate(cards):
            x = M + i * (w + gap)
            s.rect(x, y, w, ch, fill="paper", stroke="rule", sw=1, r=4)
            s.text(x + 18, y + 26 + hs * 0.8, c[0], hs, "serif", "regular", "ink")
            s.textblock(x + 18, y + 36 + hs * 1.2, w - 36, c[1], bs, fill="quiet", leading=1.38)
            if len(c) > 2:
                s.text(x + 18, y + ch - 20, c[2], bs - 1, "mono", "regular", "accent")
        yb = y + ch
        if note:
            h, _ = s.textblock(M, yb + 16, W - 2 * M, note, SS["small"], fill="quiet")
            yb += 16 + h
        self._check_bottom(s, yb, "cards")
        return self._add(s, notes=notes, kind="cards")

    def decisions(self, headline, items, eyebrow=None, contact=None, notes=None):
        """Numbered decisions or next steps on the dark background: what you need from the room."""
        if len(items) > 6:
            self.problems.append(f"slide {len(self.slides) + 1}: {len(items)} items; at most 6")
        s = self._new(headline, f"{headline}. " + "; ".join(items), bg="accent-deep")
        y = self._head(s, headline, eyebrow, dark=True) + 6
        size = SS["body"] + 1 if len(items) > 3 else 24   # few decisions: larger, they are the point
        for i, it in enumerate(items):
            s.line(M, y, W - M, y, stroke="on-accent", sw=0.6, decor=True)
            pad = 16 if size < 20 else 22
            s.text(M, y + pad + ASC * size, str(i + 1), size, "sans", "regular", "on-accent")
            h, _ = s.textblock(M + 44, y + pad, 700, it, size, "serif", fill="on-accent")
            y += h + 2 * pad
        s.line(M, y, W - M, y, stroke="on-accent", sw=0.6, decor=True)
        if contact:
            s.text(M, CONTENT_BOTTOM - 4, contact, SS["small"], "mono", "regular", "on-accent")
        self._check_bottom(s, y, "decisions")
        return self._add(s, notes=notes, kind="decisions", dark=True)

    def closing(self, headline, items=None, line=None, link=None, eyebrow=None, notes=None):
        """The last slide: the headline, optional big numbers, one closing line and where to go next."""
        if items:
            s = self.numbers(headline, items, eyebrow=eyebrow, notes=notes)
        else:
            s = self._new(headline, f"Closing: {headline}")
            self._head(s, headline, eyebrow)
            self._add(s, notes=notes, kind="closing")
        if line:
            s.textblock(M, CONTENT_BOTTOM - 40, 520, line, SS["body"] - 1, fill="ink")
        if link:
            s.text(W - M, CONTENT_BOTTOM - 40 + ASC * (SS["body"] - 1), link, SS["body"] - 1, "mono", "regular",
                   "accent", "end")
        return s

    # ------------------------------------------------------------ output
    def check(self):
        P = list(self.problems)
        for i, sl in enumerate(self.slides):
            for p in sl.scene.check():
                P.append(f"slide {i + 1} ({sl.kind}): {p}")
        return P

    def save(self, base, strict=True, sheet=True, pngs=False):
        """Check every slide, then write base.pptx, base.pdf and base-sheet.png (all slides on one image).
        Raises DeckCheckError listing every problem if strict and any slide fails; nothing is written."""
        P = self.check()
        if P and strict:
            raise DeckCheckError(f"{len(P)} problem(s):\n  - " + "\n  - ".join(P))
        os.makedirs(os.path.dirname(os.path.abspath(base)), exist_ok=True)
        self._pdf(base + ".pdf")
        self._pptx(base + ".pptx")
        out = [base + ".pptx", base + ".pdf"]
        if sheet:
            out.append(contact_sheet(base + ".pdf", base + "-sheet.png"))
        if pngs:
            for i in range(len(self.slides)):
                out.append(render_png(base + ".pdf", f"{base}-{i + 1:02d}.png", 1.5, page=i))
        for p in P:
            print("WARNING", p)
        return out

    def _pdf(self, path):
        from reportlab.pdfgen import canvas as rlcanvas
        T.register_fonts()
        c = rlcanvas.Canvas(path, pagesize=(W, H), pageCompression=1)
        for sl in self.slides:
            sl.scene.draw_reportlab(c, 0, 0, 1.0, H)
            c.showPage()
        c.save()

    def _pptx(self, path):
        from pptx import Presentation
        from pptx.util import Emu
        from . import pptx_backend as PB
        prs = Presentation()
        prs.slide_width, prs.slide_height = Emu(int(W * 12700)), Emu(int(H * 12700))
        blank = prs.slide_layouts[6]
        for sl in self.slides:
            slide = prs.slides.add_slide(blank)
            bg = sl.scene.items[0]
            if bg.get("kind") == "bg" and bg["fill"] != "paper":
                fill = slide.background.fill
                fill.solid()
                fill.fore_color.rgb = PB.rgb(bg["fill"])
            PB.draw(slide, sl.scene, 0, 0, 1.0)
            for nat in sl.natives:
                nat(slide)
            if sl.notes:
                slide.notes_slide.notes_text_frame.text = sl.notes
        prs.core_properties.title = self.slides[0].scene.title if self.slides else ""
        prs.save(path)


# ------------------------------------------------------------------ helpers

def _col_widths(columns, rows, size, total):
    longest = []
    for j in range(len(columns)):
        cells = [str(columns[j])] + [str(r[j]) for r in rows]
        longest.append(max(measure(c, size, "sans", "semibold") for c in cells) + 22)
    s = sum(longest)
    if s <= total:
        extra = (total - s) / len(longest)
        return [w + extra for w in longest]
    # shrink the widest columns first, keep every column at least 70 pt
    widths = longest[:]
    while sum(widths) > total:
        j = max(range(len(widths)), key=lambda k: widths[k])
        widths[j] -= 2
        if widths[j] < 70:
            break
    return widths


def _is_numeric(cells):
    import re
    vals = [str(c).strip() for c in cells if str(c).strip()]
    pat = re.compile(r"^[-+]?[$€£]?\s?[\d.,]+\s?(%|k|m|bn|h|min|kg|km|x)?$", re.I)
    return bool(vals) and all(pat.match(v) for v in vals)


def _native_table(slide, x, y, widths, layout, size, highlight_row, numeric=None, total_row=None):
    from pptx.util import Emu
    from . import pptx_backend as PB
    E = PB.E
    rows, cols = len(layout), len(widths)
    shape = slide.shapes.add_table(rows, cols, E(x), E(y), E(sum(widths)), E(sum(h for _, h, _ in layout)))
    tbl = shape.table
    tblPr = tbl._tbl.tblPr
    tblPr.set("firstRow", "0")
    tblPr.set("bandRow", "0")
    style = tblPr.find("{http://schemas.openxmlformats.org/drawingml/2006/main}tableStyleId")
    if style is not None:
        style.text = "{5940675A-B579-460E-94D1-54222C63F5DA}"  # "No Style, Table Grid"
    for j, w in enumerate(widths):
        tbl.columns[j].width = E(w)
    for r, (_ry, h, cells) in enumerate(layout):
        tbl.rows[r].height = E(h)
        for j, lines in enumerate(cells):
            cell = tbl.cell(r, j)
            cell.margin_left = cell.margin_right = E(10)
            cell.margin_top = cell.margin_bottom = E(8)
            head = r == 0
            hi = highlight_row is not None and r - 1 == highlight_row
            if head or hi:
                cell.fill.solid()
                cell.fill.fore_color.rgb = PB.rgb("accent-deep" if head else "accent-soft")
            else:
                cell.fill.background()
            PB.cell_borders(cell, "ink" if (r + 1) == total_row else "rule")
            tf = cell.text_frame
            tf.word_wrap = True
            p = tf.paragraphs[0]
            p.text = ""
            if numeric and numeric[j]:
                from pptx.enum.text import PP_ALIGN
                p.alignment = PP_ALIGN.RIGHT
            run = p.add_run()
            run.text = " ".join(lines)
            f = run.font
            f.name = T.OFFICE_FACE["sans"]
            f.size = Emu(int(size * 12700))
            f.bold = head or j == 0 or r == total_row
            f.color.rgb = PB.rgb("on-accent" if head else "ink")


def _native_chart(slide, rect, kind, labels, series, highlight, unit):
    from pptx.chart.data import CategoryChartData
    from pptx.enum.chart import XL_CHART_TYPE, XL_LABEL_POSITION, XL_LEGEND_POSITION
    from pptx.util import Pt
    from . import pptx_backend as PB
    E = PB.E
    x, y, w, h = rect
    cd = CategoryChartData()
    cd.categories = [str(l) for l in labels]
    for name, vals in series.items():
        cd.add_series(name, vals)
    ctype = XL_CHART_TYPE.COLUMN_CLUSTERED if kind == "bar" else XL_CHART_TYPE.LINE
    gf = slide.shapes.add_chart(ctype, E(x), E(y), E(w), E(h), cd)
    ch = gf.chart
    ch.font.name = T.OFFICE_FACE["sans"]
    ch.font.size = Pt(12)
    ch.font.color.rgb = PB.rgb("quiet")
    ch.has_title = False
    va = ch.value_axis
    va.has_major_gridlines = True
    va.major_gridlines.format.line.color.rgb = PB.rgb("rule")
    va.format.line.fill.background()
    va.tick_labels.font.size = Pt(11)
    ca = ch.category_axis
    ca.format.line.color.rgb = PB.rgb("line")
    ca.tick_labels.font.size = Pt(12)
    ca.tick_labels.font.color.rgb = PB.rgb("ink")
    if kind == "bar":
        ch.has_legend = False
        plot = ch.plots[0]
        plot.gap_width = 60
        plot.has_data_labels = True
        dl = plot.data_labels
        dl.position = XL_LABEL_POSITION.OUTSIDE_END
        dl.font.size = Pt(13)
        dl.font.bold = True
        if unit:
            dl.number_format = ('"$"#,##0' if unit == "$" else f'#,##0"{unit}"')
            dl.number_format_is_linked = False
        vals = next(iter(series.values()))
        hi = highlight if highlight is not None else [max(range(len(vals)), key=lambda i: vals[i])]
        ser = plot.series[0]
        for i in range(len(vals)):
            pt = ser.points[i]
            pt.format.fill.solid()
            pt.format.fill.fore_color.rgb = PB.rgb("accent" if i in hi else "mute")
            pt.format.line.fill.background()
            pt.data_label.font.color.rgb = PB.rgb("accent" if i in hi else "quiet")
            pt.data_label.font.size = Pt(13)
            pt.data_label.font.bold = True
    else:
        names = list(series)
        hl = highlight or names[0]
        ch.has_legend = len(names) > 1
        if ch.has_legend:
            ch.legend.position = XL_LEGEND_POSITION.RIGHT
            ch.legend.include_in_layout = False
            ch.legend.font.size = Pt(12)
        for ser, name in zip(ch.plots[0].series, names):
            ser.smooth = False
            ln = ser.format.line
            ln.color.rgb = PB.rgb("accent" if name == hl else "line")
            ln.width = Pt(3 if name == hl else 1.75)
            ser.marker.style = None


def contact_sheet(pdf, png, cols=3, scale=0.5):
    """All pages of a PDF tiled on one image, for a quick look at the whole deck or document."""
    import tempfile
    from PIL import Image
    try:
        import pymupdf as fitz
    except ImportError:
        import fitz
    doc = fitz.open(pdf)
    n = len(doc)
    doc.close()
    tiles = []
    with tempfile.TemporaryDirectory() as td:
        for i in range(n):
            p = render_png(pdf, os.path.join(td, f"{i}.png"), scale * 1.5, page=i)
            tiles.append(Image.open(p).copy())
    tw, th = tiles[0].size
    gap = 12
    rows = (n + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * gap, rows * th + (rows + 1) * gap), "#C9CED6")
    for i, im in enumerate(tiles):
        sheet.paste(im, (gap + (i % cols) * (tw + gap), gap + (i // cols) * (th + gap)))
    sheet.save(png)
    return png
