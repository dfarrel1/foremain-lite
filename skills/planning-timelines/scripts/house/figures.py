"""Figure patterns. Each returns a checked-ready Scene you can extend, then save:

    from house import figures as F
    s = F.process("Every tool is checked twice", alt="...", steps=[{"head": "Donated", "body": "At the shed"}, ...])
    s.save("out/tools")

Every pattern takes `width` (points; 504 = a Letter text column, 960 = a full slide) and refuses data that
cannot fit (raises Refused with what to do instead). Titles state the finding; alt states the message.
"""
import math

from . import tokens as T
from .scene import ASC, Scene
from .tokens import measure, wrap


FORMS = ["process", "layers", "fan_out", "before_after", "matrix", "hub_vs_mesh", "big_numbers", "progress",
         "bar_chart", "line_chart"]


class Refused(Exception):
    pass


def _start(title, alt, width, height, sub=None, min_text=None):
    s = Scene(width, height, title=title, alt=alt, min_text=min_text)
    y = s.heading(0, 2, title, sub)
    return s, y + 8


def _finish(s, note, pad=4):
    if note:
        y = s.content_bottom() + 12
        s.note(0, y, note)
    s.fit(pad)
    return s


# ---------------------------------------------------------------- process line

def process(title, alt, steps, width=504, sub=None, note=None, numbered=True):
    """Steps in order, left to right, with arrows. Up to 5 in one row; 6-8 snake onto two rows."""
    n = len(steps)
    if n < 2:
        raise Refused("A process needs at least two steps; one step is a sentence.")
    if n > 8:
        raise Refused(f"{n} steps is too many for one figure: group them into phases (at most 8) or use a table.")
    s, y = _start(title, alt, width, 600, sub)
    rows = [steps] if n <= 5 else [steps[: math.ceil(n / 2)], steps[math.ceil(n / 2):]]
    per = len(rows[0])
    gap = 26
    w = (width - 1 - gap * (per - 1)) / per
    specs = [dict(head=st.get("head", ""), body=st.get("body", ""), tone=st.get("tone", "plain"),
                  badge=(i + 1) if numbered else None) for i, st in enumerate(steps)]
    h = max(s.box_height(w, sp["head"], sp["body"], badge=sp["badge"]) for sp in specs)
    boxes = []
    for r, row in enumerate(rows):
        for c, _ in enumerate(row):
            i = r * per + c
            boxes.append(s.box(0.5 + c * (w + gap), y + r * (h + 40), w, h, valign="top", **specs[i]))
    for a, b in zip(boxes, boxes[1:]):
        if abs(a.cy - b.cy) < 1:
            s.connect(a, b)
        else:  # wrap from the end of row 1 to the start of row 2
            midy = a.bottom_y + 20
            s.elbow([(a.cx, a.bottom_y), (a.cx, midy), (b.cx, midy), (b.cx, b.y)])
    return _finish(s, note)


# ---------------------------------------------------------------- layers / stack

def layers(title, alt, items, width=504, sub=None, note=None, highlight=()):
    """What sits on what: bands from top to bottom. items: dicts with name, detail, tag (right, mono).
    highlight: indices drawn dark (the layers the figure is about)."""
    if len(items) > 7:
        raise Refused("More than 7 layers: merge neighbours or use a table.")
    s, y = _start(title, alt, width, 600, sub)
    hs = T.SCALE_FIG["head"]
    bs = T.SCALE_FIG["body"]
    name_w = max(measure(it["name"], hs, "sans", "semibold") for it in items) + 28
    tag_w = max([measure(it.get("tag", ""), bs, "mono") for it in items] + [0]) + 20
    det_w = width - name_w - tag_w - 24
    for i, it in enumerate(items):
        lines = wrap(it.get("detail", ""), bs, det_w) if it.get("detail") else [""]
        h = max(30, 16 + len(lines) * bs * 1.3)
        dark = i in highlight
        s.rect(0.5, y, width - 1, h, fill="accent-deep" if dark else "panel",
               stroke="accent-deep" if dark else "rule", sw=1, r=3)
        ink, quiet = ("on-accent", "on-accent") if dark else ("ink", "quiet")
        base = y + h / 2 + 0.36 * hs
        s.text(14, base, it["name"], hs, "sans", "semibold", ink)
        ty = y + (h - len(lines) * bs * 1.3) / 2 + ASC * bs + 0.15 * bs
        for k, ln in enumerate(lines):
            s.text(name_w, ty + k * bs * 1.3, ln, bs, "sans", "regular", quiet)
        if it.get("tag"):
            s.text(width - 14, base, it["tag"], bs, "mono", "regular", quiet, "end")
        y += h + 5
    return _finish(s, note)


# ---------------------------------------------------------------- fan-out

def fan_out(title, alt, source, targets, width=504, sub=None, note=None, label=None, kind="flow"):
    """One thing feeding several: a box on the left, targets stacked on the right, joined by a spine."""
    if not 2 <= len(targets) <= 6:
        raise Refused("A fan-out shows 2 to 6 targets; more is a table or a grouped figure.")
    s, y = _start(title, alt, width, 800, sub)
    tw = min(220, width * 0.4)
    sw = min(190, width * 0.34)
    tx = width - tw - 0.5
    col = s.column(tx, y, tw, [dict(head=t.get("head", ""), body=t.get("body", ""),
                                         tone=t.get("tone", "plain")) for t in targets], gap=10)
    top, bot = col[0].cy, col[-1].cy
    sh = s.box_height(sw, source.get("head", ""), source.get("body", ""))
    src = s.box(0.5, (top + bot) / 2 - sh / 2, sw, sh, head=source.get("head", ""), body=source.get("body", ""),
                tone=source.get("tone", "accent"))
    spine = src.right_x + (tx - src.right_x) * 0.45
    s.line(src.right_x, src.cy, spine, src.cy, kind=kind)
    s.line(spine, top, spine, bot, kind=kind)
    for b in col:
        s.arrow(spine, b.cy, b.x, b.cy, kind)
    if label:
        s.text((src.right_x + spine) / 2, src.cy - 6, label, T.SCALE_FIG["label"], fill="quiet", anchor="middle")
    return _finish(s, note)


# ---------------------------------------------------------------- before / after

def before_after(title, alt, before, after, width=504, sub=None, note=None):
    """What changed: two panels side by side. before/after: dict(title, steps=[str], tone)."""
    s, y = _start(title, alt, width, 800, sub)
    gap = 28
    pw = (width - gap) / 2
    hs, bs = T.SCALE_FIG["head"], T.SCALE_FIG["body"]
    n = max(len(before["steps"]), len(after["steps"]))
    if n > 6:
        raise Refused("More than 6 steps a side: shorten to the steps that changed.")
    heights = []
    for side in (before, after):
        heights.append(sum(s.box_height(pw - 28, body=st) + 8 for st in side["steps"]))
    ph = max(heights) + 44
    for k, side in enumerate((before, after)):
        x = k * (pw + gap)
        good = k == 1
        s.rect(x + 0.5, y, pw - 1, ph, fill="panel" if not good else "accent-soft",
               stroke="rule" if not good else "accent", r=8)
        s.eyebrow(x + 14, y + 20, side.get("title", "Before" if k == 0 else "After"),
                  fill="quiet" if not good else "accent")
        yy = y + 32
        for st in side["steps"]:
            b = s.box(x + 14, yy, pw - 28, body=st, tone="plain")
            yy += b.h + 8
        if side.get("count"):
            s.text(x + pw - 14, y + 20, side["count"], hs, "sans", "semibold",
                   "ink" if not good else "accent", "end")
    return _finish(s, note)


# ---------------------------------------------------------------- comparison matrix

MARKS = {"yes": ("good", "Yes"), "no": ("quiet", "No"), "part": ("warn", "Partly")}


def matrix(title, alt, columns, rows, width=504, sub=None, note=None, highlight_col=None):
    """Which option is better, on what. rows: list of (criterion, [values]). A value is 'yes', 'no',
    'part' (drawn as a mark and its word) or short text. Up to 7 rows and 4 options."""
    if len(rows) > 7 or len(columns) > 4:
        raise Refused("Up to 7 rows and 4 options in a figure; more is a table.")
    s, y = _start(title, alt, width, 800, sub)
    hs, bs = T.SCALE_FIG["head"], T.SCALE_FIG["body"]
    lw = min(width * 0.36, max(measure(r[0], bs, "sans", "semibold") for r in rows) + 20)
    cw = (width - lw) / len(columns)
    if highlight_col is not None:
        s.rect(lw + highlight_col * cw + 2, y - 4, cw - 4, 30 + len(rows) * 30 + 4, fill="accent-soft", r=6,
               kind="decor")
    for j, c in enumerate(columns):
        s.text(lw + j * cw + cw / 2, y + 16, c, hs, "sans", "semibold", "ink", "middle")
    y += 28
    for i, (crit, vals) in enumerate(rows):
        s.line(0, y, width, y, kind="rule")
        s.text(0, y + 19, crit, bs, "sans", "semibold", "ink")
        for j, v in enumerate(vals):
            cx = lw + j * cw + cw / 2
            if v in MARKS:
                col, word = MARKS[v]
                if v == "yes":
                    s.tick(cx - measure(word, bs) / 2 - 8, y + 15, 3.5, col)
                elif v == "part":
                    s.circle(cx - measure(word, bs) / 2 - 8, y + 15.5, 3.5, fill="warn-soft", stroke="warn", sw=1,
                             kind="mark")
                s.text(cx, y + 19, word, bs, "sans", "regular", col if v != "no" else "quiet", "middle")
            else:
                s.text(cx, y + 19, str(v), bs, "sans", "regular", "ink", "middle")
        y += 30
    s.line(0, y, width, y, kind="rule")
    return _finish(s, note)


# ---------------------------------------------------------------- hub against mesh

def hub_vs_mesh(title, alt, n=8, width=504, sub=None, note=None, left="Every pair connected",
                right="One shared line"):
    """How it scales: n parties connected pairwise (n(n-1)/2 links) against n on one shared line (n)."""
    if not 4 <= n <= 12:
        raise Refused("Use 4 to 12 parties; the point is made by the count in the label.")
    s, y = _start(title, alt, width, 800, sub)
    half = width / 2
    r = min(half * 0.36, 90)
    cx, cy = half / 2, y + r + 14
    pts = [(cx + r * math.cos(2 * math.pi * i / n - math.pi / 2), cy + r * math.sin(2 * math.pi * i / n - math.pi / 2))
           for i in range(n)]
    for i in range(n):
        for j in range(i + 1, n):
            s.line(*pts[i], *pts[j], stroke="line", sw=0.8, decor=True)
    for p in pts:
        s.circle(*p, 4.5, fill="paper", stroke="ink", sw=1.1, kind="mark")
    links = n * (n - 1) // 2
    hs = T.SCALE_FIG["head"]
    s.text(cx, cy + r + 30, f"{left}: {links} links", hs, "sans", "semibold", "ink", "middle")
    # bus
    bx0, bx1 = half + 30, width - 30
    by = cy
    s.line(bx0, by, bx1, by, stroke="accent", sw=4, decor=True)
    step = (bx1 - bx0) / (n - 1)
    for i in range(n):
        x = bx0 + i * step
        yy = by - r * 0.7 if i % 2 == 0 else by + r * 0.7
        s.line(x, yy, x, by, stroke="ink", sw=1.1, decor=True)
        s.circle(x, yy, 4.5, fill="paper", stroke="ink", sw=1.1, kind="mark")
    s.text((bx0 + bx1) / 2, cy + r + 30, f"{right}: {n} connections", hs, "sans", "semibold", "accent", "middle")
    return _finish(s, note)


# ---------------------------------------------------------------- big numbers

def big_numbers(title, alt, items, width=504, sub=None, note=None, size=None):
    """Two to four numbers that carry the message, each on a top rule with a short label under it."""
    if not 2 <= len(items) <= 4:
        raise Refused("Show 2 to 4 numbers.")
    s, y = _start(title, alt, width, 600, sub)
    gap = 22
    w = (width - gap * (len(items) - 1)) / len(items)
    size = size or min(34, w / 3.2)
    for i, (num, label) in enumerate(items):
        x = i * (w + gap)
        s.line(x, y, x + w, y, stroke="ink", sw=1.2, decor=True)
        while measure(num, size, "serif") > w and size > 14:
            size -= 1
        s.text(x, y + 10 + size * 0.9, num, size, "serif", "regular", "ink")
        s.textblock(x, y + 18 + size, w - 6, label, T.SCALE_FIG["body"], fill="quiet")
    return _finish(s, note)


# ---------------------------------------------------------------- charts

def _nice_ticks(vmax, n=4):
    if vmax <= 0:
        return [0, 1]
    raw = vmax / n
    mag = 10 ** math.floor(math.log10(raw))
    for m in (1, 2, 2.5, 5, 10):
        step = m * mag
        if step >= raw:
            break
    top = math.ceil(vmax / step) * step
    k = int(round(top / step))
    return [round(i * step, 10) for i in range(k + 1)]


def _fmt(v, unit=""):
    if unit == "$":
        return f"${v:,.0f}" if abs(v) >= 100 or v == int(v) else f"${v:,.2f}"
    s = f"{v:,.0f}" if v == int(v) else f"{v:,.1f}"
    if unit and unit[0].isalpha():
        return s + " " + unit   # 1,110 kg, 9 h
    return s + unit


def bar_chart(title, alt, labels, values, width=504, height=None, sub=None, note=None, highlight=None,
              unit="", annotate=None, horizontal=None, source=None):
    """Bars that prove the title. highlight: indices in the accent colour (the rest are grey); default the
    largest. annotate: {index: "short note"} drawn above that bar. Horizontal when labels are long or many."""
    n = len(labels)
    if n != len(values):
        raise ValueError("labels and values differ in length")
    if n > 16:
        raise Refused("More than 16 bars: group the small ones into 'Other' or use a table.")
    if highlight is None:
        highlight = [max(range(n), key=lambda i: values[i])]
    ls, vs = T.SCALE_FIG["label"], T.SCALE_FIG["body"]
    if horizontal is None:
        horizontal = n > 8 or max(measure(l, ls) for l in labels) > (width / n) - 8
    s, y = _start(title, alt, width, 900, sub)
    ticks = _nice_ticks(max(values))
    vmax = ticks[-1]
    if horizontal:
        lw = max(measure(l, ls) for l in labels) + 12
        vw = max(measure(_fmt(v, unit), vs, "sans", "semibold") for v in values) + 10
        bh, gap = 16, 9
        plot_w = width - lw - vw
        for i, (l, v) in enumerate(zip(labels, values)):
            yy = y + i * (bh + gap)
            w = plot_w * v / vmax
            hi = i in highlight
            s.rect(lw, yy, max(w, 1), bh, fill="accent" if hi else "mute", kind="decor")
            s.text(lw - 8, yy + bh / 2 + 0.36 * ls, l, ls, "sans", "regular", "ink", "end")
            s.text(lw + w + 6, yy + bh / 2 + 0.36 * vs, _fmt(v, unit), vs, "sans", "semibold",
                   "accent" if hi else "quiet")
        y = y + n * (bh + gap)
    else:
        top_pad = 30 if annotate else 18
        plot_h = height - (y + top_pad) - 34 if height else min(200, width * 0.42, max(110, 34 * n))
        y0 = y + top_pad
        base = y0 + plot_h
        axis_w = max(measure(_fmt(t, unit), ls) for t in ticks) + 8
        plot_x = axis_w
        plot_w = width - plot_x
        for t in ticks:
            ty = base - plot_h * t / vmax
            s.line(plot_x, ty, width, ty, kind="grid" if t else "rule")
            s.text(plot_x - 6, ty + 0.36 * ls, _fmt(t, unit), ls, fill="quiet", anchor="end")
        slot = plot_w / n
        bw = min(slot * 0.62, 56)
        for i, (l, v) in enumerate(zip(labels, values)):
            cx = plot_x + slot * i + slot / 2
            h = plot_h * v / vmax
            hi = i in highlight
            s.rect(cx - bw / 2, base - h, bw, h, fill="accent" if hi else "mute", kind="decor")
            s.text(cx, base - h - 5, _fmt(v, unit), vs, "sans", "semibold", "accent" if hi else "quiet", "middle")
            s.text(cx, base + 14, l, ls, fill="ink", anchor="middle")
            if annotate and i in annotate:
                s.text(cx, base - h - 8 - vs, annotate[i], ls, "sans", "semibold", "ink", "middle")
        y = base + 20
    if source:
        s.note(0, s.content_bottom() + 10, source)
    return _finish(s, note)


def line_chart(title, alt, x_labels, series, width=504, height=240, sub=None, note=None, highlight=None,
               unit="", source=None, events=None):
    """Trends with end labels instead of a legend. series: {name: [values]}. highlight: the series in the
    accent colour (default the first); others grey. events: {x_index: "label"} drawn as a dashed marker."""
    names = list(series)
    if len(names) > 5:
        raise Refused("More than 5 lines: use small multiples or highlight one and grey the rest.")
    highlight = highlight or names[0]
    ls = T.SCALE_FIG["label"]
    s, y = _start(title, alt, width, 900, sub)
    allv = [v for vs in series.values() for v in vs]
    ticks = _nice_ticks(max(allv))
    vmax = ticks[-1]
    end_w = max(measure(f"{n} {_fmt(series[n][-1], unit)}", ls, "sans", "semibold") for n in names) + 12
    axis_w = max(measure(_fmt(t, unit), ls) for t in ticks) + 8
    y0 = y + (24 if events else 10)
    plot_h = height - (y0 - 0) - 26
    base = y0 + plot_h
    x0, x1 = axis_w, width - end_w
    for t in ticks:
        ty = base - plot_h * t / vmax
        s.line(x0, ty, x1, ty, kind="grid" if t else "rule")
        s.text(x0 - 6, ty + 0.36 * ls, _fmt(t, unit), ls, fill="quiet", anchor="end")
    n = len(x_labels)
    X = lambda i: x0 + (x1 - x0) * i / (n - 1)  # noqa: E731
    every = max(1, math.ceil(n / 8))
    for i, l in enumerate(x_labels):
        if i % every == 0 or i == n - 1:
            s.text(X(i), base + 14, l, ls, fill="quiet", anchor="middle")
    if events:
        for i, lab in events.items():
            s.line(X(i), y0 - 4, X(i), base, kind="control", decor=True)
            s.text(X(i) + 4, y0 - 8, lab, ls, "sans", "semibold", "ink")
    ends = []
    for name in sorted(names, key=lambda k: k == highlight):
        vals = series[name]
        pts = [(X(i), base - plot_h * v / vmax) for i, v in enumerate(vals)]
        hi = name == highlight
        s.polyline(pts, kind="flow" if hi else "neutral", decor=True)
        s.circle(*pts[-1], 2.6, fill="accent" if hi else "line", kind="mark")
        ends.append([pts[-1][1], name, hi])
    ends.sort()
    for k in range(1, len(ends)):  # dodge end labels
        if ends[k][0] - ends[k - 1][0] < ls * 1.25:
            ends[k][0] = ends[k - 1][0] + ls * 1.25
    for yy, name, hi in ends:
        s.text(x1 + 7, yy + 0.36 * ls, f"{name} {_fmt(series[name][-1], unit)}", ls,
               "sans", "semibold" if hi else "regular", "accent" if hi else "quiet")
    if source:
        s.note(0, s.content_bottom() + 10, source)
    return _finish(s, note)


# ---------------------------------------------------------------- progress toward a target

def progress(title, alt, have, need, have_label="have", need_label="still needed", width=504, sub=None,
             note=None, unit_label=None):
    """How far from the target: one square per unit (up to 60), the ones you have in the accent, the
    missing ones dashed. For counts of people, places, items: "11 of 24 judges"."""
    if need <= 0 or have < 0 or need > 60:
        raise Refused("progress shows 1 to 60 units; for larger targets use big_numbers or a bar")
    s, y = _start(title, alt, width, 600, sub)
    max_row = 20 if width < 700 else 30
    per_row = math.ceil(need / math.ceil(need / max_row))   # balanced rows, no stragglers
    gap = 5
    size = min(22, (width - 2 - gap * (per_row - 1)) / per_row)
    rows = math.ceil(need / per_row)
    for i in range(need):
        r, c = divmod(i, per_row)
        x, yy = c * (size + gap) + 0.5, y + 4 + r * (size + gap)
        if i < have:
            s.rect(x, yy, size, size, fill="accent", r=3, kind="decor")
        else:
            s.rect(x, yy, size, size, fill="paper", stroke="line", sw=1, dash=(3, 2.5), r=3, kind="decor")
    yb = y + 4 + rows * (size + gap) + 18
    hs = T.SCALE_FIG["head"] + 2
    a = s.text(0, yb, f"{have} {have_label}", hs, "sans", "semibold", "accent")
    s.text(a.right_x + 18, yb, f"{need - have} {need_label}", hs, "sans", "semibold", "quiet")
    if unit_label:
        s.text(width, yb, unit_label, T.SCALE_FIG["label"], fill="quiet", anchor="end")
    return _finish(s, note)
