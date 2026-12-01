#!/usr/bin/env python3
"""Build the example figures shown on the landing page.

Every position is computed from the data on a fixed grid, the way the skills describe.
Subjects are made up. Output: docs/assets/*.svg (render to PNG with render.sh).
"""
import datetime as dt
import os
from xml.sax.saxutils import escape

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "assets")

INK, QUIET, RULE, LINE, PAPER, PANEL = "#191C22", "#555C68", "#DDE1E6", "#878F9C", "#FFFFFF", "#F5F6F8"
ACCENT, ACCENT_SOFT = "#0B5A72", "#E2F0F4"
GOOD, GOOD_BG, WARN, WARN_BG = "#2A6A35", "#E4F3E6", "#875200", "#FCF0D7"
FONT = "Arial, Helvetica, sans-serif"


def width(text, size, bold=False):
    """Estimated text width for Arial: 0.55 x size per character (0.6 bold)."""
    return len(text) * size * (0.6 if bold else 0.55)


class Svg:
    def __init__(self, w, h, label):
        self.w, self.h, self.label, self.parts = w, h, label, []
        self.rect(0, 0, w, h, PAPER)

    def rect(self, x, y, w, h, fill, stroke=None, r=0, sw=1.5, dash=None):
        s = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{r}" fill="{fill}"{s}{d}/>')

    def text(self, x, y, t, size=15, fill=INK, bold=False, anchor="start"):
        b = ' font-weight="700"' if bold else ""
        self.parts.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}"{b} fill="{fill}" text-anchor="{anchor}">{escape(t)}</text>')

    def line(self, x1, y1, x2, y2, stroke=LINE, sw=1.5, dash=None):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{stroke}" stroke-width="{sw}"{d}/>')

    def path(self, d, fill="none", stroke=None, sw=1.5):
        s = f' stroke="{stroke}" stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round"' if stroke else ""
        self.parts.append(f'<path d="{d}" fill="{fill}"{s}/>')

    def circle(self, cx, cy, r, fill, stroke=None, sw=1.5):
        s = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
        self.parts.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r}" fill="{fill}"{s}/>')

    def arrow(self, x1, y1, x2, y2, color=LINE, sw=1.5, head=9):
        """Straight arrow; the tip lands exactly on (x2, y2)."""
        import math
        a = math.atan2(y2 - y1, x2 - x1)
        bx, by = x2 - head * math.cos(a), y2 - head * math.sin(a)
        self.line(x1, y1, bx, by, color, sw)
        px, py = math.sin(a) * head * 0.5, -math.cos(a) * head * 0.5
        self.path(f"M{x2:.1f},{y2:.1f} L{bx + px:.1f},{by + py:.1f} L{bx - px:.1f},{by - py:.1f} Z", fill=color)

    def check(self, cx, cy, s, color):
        self.path(f"M{cx - s:.1f},{cy:.1f} L{cx - s / 3:.1f},{cy + s * 0.7:.1f} L{cx + s:.1f},{cy - s * 0.7:.1f}", stroke=color, sw=2.2)

    def save(self, name):
        body = "\n".join(self.parts)
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {self.w} {self.h}" width="{self.w}" '
               f'height="{self.h}" role="img" aria-label="{escape(self.label)}" font-family="{FONT}">\n{body}\n</svg>\n')
        with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
            f.write(svg)


# ---------------------------------------------------------------- 1. planning timeline (swimlane plan)

def timeline():
    W, H = 1000, 430
    s = Svg(W, H, "Garden plan, January to June: the permit arrives in February, beds are built in March, "
                  "planting starts in April, and the garden opens on 2 May.")
    s.text(24, 38, "Planting starts as soon as the beds are built", 22, bold=True)
    s.text(24, 62, "Elm Street community garden, plan for January to June", 14, QUIET)
    left, right, top = 190, W - 30, 96
    start, end = dt.date(2026, 1, 1), dt.date(2026, 7, 1)
    span = (end - start).days

    def x(d):
        return left + (d - start).days / span * (right - left)

    months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]
    lane_h, lanes = 56, ["Permits", "Build", "Planting", "Volunteers"]
    bottom = top + 24 + lane_h * len(lanes)
    for i, m in enumerate(months):
        d0, d1 = dt.date(2026, i + 1, 1), dt.date(2026, i + 2, 1) if i < 5 else end
        if i % 2 == 0:
            s.rect(x(d0), top + 24, x(d1) - x(d0), lane_h * len(lanes), PANEL)
        s.text((x(d0) + x(d1)) / 2, bottom + 22, m, 14, QUIET, anchor="middle")
    for j, name in enumerate(lanes):
        y = top + 24 + j * lane_h
        s.text(24, y + lane_h / 2 + 5, name, 15, bold=True)
        s.line(24, y + lane_h, right, y + lane_h, RULE, 1)
    s.line(24, top + 24, right, top + 24, RULE, 1)

    D = dt.date
    bars = [  # lane, start, end, label, status
        (0, D(2026, 1, 12), D(2026, 2, 20), "Water permit", "done"),
        (1, D(2026, 2, 23), D(2026, 3, 27), "Build beds", "done"),
        (1, D(2026, 3, 30), D(2026, 4, 24), "Tool shed", "progress"),
        (2, D(2026, 4, 6), D(2026, 5, 15), "Spring planting", "progress"),
        (2, D(2026, 5, 18), D(2026, 6, 26), "Summer beds", "planned"),
        (3, D(2026, 1, 19), D(2026, 3, 6), "Sign-up drive", "done"),
        (3, D(2026, 4, 20), D(2026, 6, 26), "Weekly rota", "planned"),
    ]
    tx_today = x(D(2026, 4, 13))
    od = x(D(2026, 5, 2))
    s.line(tx_today, top + 20, tx_today, bottom, ACCENT, 2)
    s.line(od, top + 20, od, bottom, ACCENT, 1.5, dash="3 3")
    s.text(tx_today - 8, top + 12, "Today, 13 April", 14, ACCENT, bold=True, anchor="end")
    s.text(od + 14, top + 12, "Opens 2 May", 14, ACCENT, bold=True)
    s.path(f"M{od:.1f},{top + 15:.1f} l8,8 l-8,8 l-8,-8 Z", fill=ACCENT)
    bh = 26
    for lane, a, b, label, st in bars:
        y = top + 24 + lane * lane_h + (lane_h - bh) / 2
        x0, x1 = x(a), x(b)
        if st == "done":
            s.rect(x0, y, x1 - x0, bh, GOOD_BG, GOOD, r=4)
            color = GOOD
        elif st == "progress":
            s.rect(x0, y, x1 - x0, bh, ACCENT_SOFT, ACCENT, r=4, sw=2)
            color = ACCENT
        else:
            s.rect(x0, y, x1 - x0, bh, PAPER, LINE, r=4, dash="6 4")
            color = INK
        tx = x0 + 10
        if st == "done":
            s.check(x0 + 15, y + bh / 2, 5, GOOD)
            tx = x0 + 28
        assert tx + width(label, 14, True) + 8 <= x1, label
        s.text(tx, y + bh / 2 + 5, label, 14, color if st != "planned" else INK, bold=True)

    # dependency: build -> planting
    bx = x(D(2026, 3, 27))
    s.path(f"M{bx:.1f},{top + 24 + lane_h + 41:.1f} L{bx:.1f},{top + 24 + 2 * lane_h + 28:.1f} "
           f"L{x(D(2026, 4, 6)) - 9:.1f},{top + 24 + 2 * lane_h + 28:.1f}", stroke=LINE, sw=1.5)
    s.arrow(x(D(2026, 4, 6)) - 10, top + 24 + 2 * lane_h + 28, x(D(2026, 4, 6)), top + 24 + 2 * lane_h + 28)

    # key
    ky = H - 26
    items = [("Done", GOOD_BG, GOOD, None), ("In progress", ACCENT_SOFT, ACCENT, None), ("Planned", PAPER, LINE, "6 4")]
    kx = 24
    for name, fill, stroke, dash in items:
        s.rect(kx, ky - 13, 28, 16, fill, stroke, r=3, dash=dash)
        s.text(kx + 36, ky, name, 14, QUIET)
        kx += 36 + width(name, 14) + 30
    s.path(f"M{kx + 7:.1f},{ky - 13:.1f} l7,7 l-7,7 l-7,-7 Z", fill=ACCENT)
    s.text(kx + 22, ky, "Milestone", 14, QUIET)
    s.text(W - 24, ky, "Example plan. Dates are illustrative.", 13, QUIET, anchor="end")
    s.save("example-timeline.svg")


# ---------------------------------------------------------------- 2. process diagram

def diagram():
    W, H = 1000, 300
    s = Svg(W, H, "Tool library process: a donated tool is cleaned and checked, listed in the catalog, lent out, "
                  "and checked again on return before it goes back on the shelf.")
    s.text(24, 38, "Every tool is checked before it is lent, and again when it comes back", 22, bold=True)
    steps = [
        ("Donation", "At the shed", False),
        ("Clean, check", "Safe? Complete?", True),
        ("Catalog", "Photo and shelf", False),
        ("Lend", "Up to two weeks", False),
        ("Return check", "Damage noted", True),
    ]
    n, gap, left = len(steps), 44, 24
    bw = (W - 2 * left - gap * (n - 1)) / n
    by, bh = 70, 104
    centers = []
    for i, (head, sub, key) in enumerate(steps):
        bx = left + i * (bw + gap)
        if key:
            s.rect(bx, by, bw, bh, ACCENT_SOFT, ACCENT, r=8, sw=2)
        else:
            s.rect(bx, by, bw, bh, PAPER, LINE, r=8)
        s.circle(bx + 30, by + 30, 14, ACCENT)
        s.text(bx + 30, by + 35, str(i + 1), 15, "#FFFFFF", bold=True, anchor="middle")
        assert width(head, 16, True) + 36 <= bw, head
        assert width(sub, 14) + 36 <= bw, sub
        s.text(bx + 18, by + 70, head, 16, bold=True)
        s.text(bx + 18, by + 92, sub, 14, QUIET)
        centers.append(bx + bw / 2)
        if i:
            s.arrow(bx - gap + 6, by + bh / 2, bx - 1, by + bh / 2, ACCENT, 2.5)
    # return loop: from step 5 back to step 3 (shelf)
    ly = by + bh + 58
    x5, x3 = centers[4], centers[2]
    s.path(f"M{x5:.1f},{by + bh + 1:.1f} L{x5:.1f},{ly:.1f} L{x3:.1f},{ly:.1f} L{x3:.1f},{by + bh + 12:.1f}",
           stroke=LINE, sw=1.5)
    s.arrow(x3, by + bh + 14, x3, by + bh + 1)
    lab = "Back on the shelf"
    s.rect((x3 + x5) / 2 - width(lab, 14) / 2 - 8, ly - 11, width(lab, 14) + 16, 22, PAPER)
    s.text((x3 + x5) / 2, ly + 5, lab, 14, QUIET, anchor="middle")
    # failed check branch from step 2
    x2 = centers[1]
    s.path(f"M{x2:.1f},{by + bh + 1:.1f} L{x2:.1f},{ly - 10:.1f}", stroke=LINE, sw=1.5, )
    s.parts[-1] = s.parts[-1].replace('fill="none"', 'fill="none" stroke-dasharray="2 5"')
    s.text(x2, ly + 10, "Fails: repaired or recycled", 14, QUIET, anchor="middle")
    s.text(24, H - 22, "Highlighted steps are the two checks.", 13, QUIET)
    s.save("example-diagram.svg")


# ---------------------------------------------------------------- 3. one-pager (Letter page, 8.5 x 11 in at 96 units/in)

def one_pager():
    W, H = 816, 1056
    m = 72  # 0.75 in
    s = Svg(W, H, "One-page brief: the Elm Street garden opens on 2 May if the shed roof is finished on 18 April.")
    y = m + 28
    s.rect(m, m - 4, 56, 4, ACCENT)
    s.text(m, y, "The garden opens on 2 May if the shed roof", 28, bold=True)
    y += 36
    s.text(m, y, "is finished on 18 April", 28, bold=True)
    y += 28
    s.text(m, y, "Elm Street community garden  ·  Brief for the neighborhood council  ·  13 April 2026", 13, QUIET)
    y += 24
    cw = W - 2 * m
    s.rect(m, y, cw, 84, PANEL, r=6)
    lines = ["Twenty-four raised beds are built and the water permit is approved.",
             "Spring planting has started. The tool shed is the last open item: it needs",
             "one more Saturday of work and $350 of roofing."]
    for i, t in enumerate(lines):
        s.text(m + 18, y + 28 + i * 21, t, 15)
    y += 84 + 16
    s.rect(m, y, cw, 44, ACCENT_SOFT, ACCENT, r=6)
    s.text(m + 18, y + 28, "Ask: approve $350 from the council's small-projects fund at the 15 April meeting.", 15, ACCENT, bold=True)
    y += 44 + 30
    facts = [("24", "raised beds"), ("31", "volunteers signed up"), ("$3,850", "of $4,200 spent"), ("2 May", "opening day")]
    fw = cw / 4
    for i, (big, small) in enumerate(facts):
        fx = m + i * fw
        if i:
            s.line(fx, y - 6, fx, y + 50, RULE, 1)
        s.text(fx + (0 if i == 0 else 16), y + 26, big, 30, ACCENT, bold=True)
        s.text(fx + (0 if i == 0 else 16), y + 48, small, 13, QUIET)
    y += 50 + 34
    s.text(m, y, "Four of five stages are done", 17, bold=True)
    y += 16
    phases = [("Permit", "done"), ("Beds", "done"), ("Sign-ups", "done"), ("Planting", "done"), ("Shed", "now")]
    pg, ph = 14, 58
    pw = (cw - pg * (len(phases) - 1)) / len(phases)
    for i, (name, st) in enumerate(phases):
        px = m + i * (pw + pg)
        if st == "done":
            s.rect(px, y, pw, ph, GOOD_BG, GOOD, r=6)
            color, word = GOOD, "Done"
        else:
            s.rect(px, y, pw, ph, WARN_BG, WARN, r=6, sw=2)
            color, word = WARN, "At risk"
        assert width(name, 15, True) + 28 <= pw, name
        s.text(px + 14, y + 25, name, 15, color, bold=True)
        if st == "done":
            s.check(px + 20, y + 41, 5, GOOD)
            s.text(px + 32, y + 46, word, 13, color)
        else:
            s.text(px + 14, y + 46, word, 13, color, bold=True)
    y += ph + 40
    colw = (cw - 32) / 2
    cols = [("Done", ["Water permit approved (20 February)", "24 beds built over three Saturdays",
                      "31 volunteers on the weekly rota", "Seedlings in 10 beds"]),
            ("Next", ["Council decision on $350 (15 April)", "Shed roof work day (18 April)",
                      "Plot holders' meeting (25 April)", "Opening day (2 May)"])]
    for i, (head, items) in enumerate(cols):
        cx = m + i * (colw + 32)
        s.text(cx, y, head, 17, bold=True)
        s.line(cx, y + 10, cx + colw, y + 10, RULE, 1)
        for j, t in enumerate(items):
            ty = y + 38 + j * 28
            s.circle(cx + 5, ty - 5, 3, ACCENT)
            assert width(t, 14) + 18 <= colw, t
            s.text(cx + 18, ty, t, 14)
    y += 38 + 4 * 28 + 16
    s.text(m, y, "If the money is not approved", 17, bold=True)
    s.line(m, y + 10, m + cw, y + 10, RULE, 1)
    s.text(m, y + 38, "The garden still opens on 2 May. Tools stay in volunteers' cars until the shed is finished.", 14)
    y += 38 + 36
    s.text(m, y, "Budget", 17, bold=True)
    s.line(m, y + 10, m + cw, y + 10, RULE, 1)
    rows = [("Lumber and soil", "$2,450", "Spent"), ("Water line", "$900", "Spent"),
            ("Seedlings", "$500", "Spent"), ("Shed roof", "$350", "Not funded")]
    for j, (item, amt, st) in enumerate(rows):
        ry = y + 34 + j * 25
        s.text(m, ry, item, 14)
        s.text(m + 330, ry, amt, 14, anchor="end")
        s.text(m + 360, ry, st, 14, WARN if st != "Spent" else QUIET, bold=st != "Spent")
    ry = y + 34 + 4 * 25 + 4
    s.line(m, ry - 18, m + 330, ry - 18, RULE, 1)
    s.text(m, ry, "Total", 14, bold=True)
    s.text(m + 330, ry, "$4,200", 14, bold=True, anchor="end")
    assert ry + 16 < H - m - 20, ry
    s.line(m, H - m - 20, m + cw, H - m - 20, RULE, 1)
    s.text(m, H - m, "Contact: the garden committee, at the Saturday work days, 9:00 to 12:00.", 12, QUIET)
    s.text(m + cw, H - m, "Example brief. All names and figures are made up.", 12, QUIET, anchor="end")
    s.save("example-one-pager.svg")


# ---------------------------------------------------------------- 4. slide (16:9)

def slide():
    W, H = 1600, 900
    s = Svg(W, H, "Slide: volunteer sign-ups doubled after the open day, from 11 in March to 24 in April, "
                  "and reached 31 in June.")
    m = 80
    s.rect(m, 70, 64, 5, ACCENT)
    s.text(m, 140, "Sign-ups doubled after the open day", 48, bold=True)
    s.text(m, 188, "New volunteers per month, Elm Street community garden, 2026", 24, QUIET)
    data = [("Jan", 8), ("Feb", 9), ("Mar", 11), ("Apr", 24), ("May", 27), ("Jun", 31)]
    cl, cr, ct, cb = m + 60, W - m - 40, 270, 760
    vmax = 35
    def yv(v):
        return cb - v / vmax * (cb - ct)
    for v in (0, 10, 20, 30):
        s.line(cl, yv(v), cr, yv(v), RULE if v else LINE, 1.5 if v else 2)
        s.text(cl - 16, yv(v) + 7, str(v), 20, QUIET, anchor="end")
    slot = (cr - cl) / len(data)
    bw = slot * 0.56
    for i, (mon, v) in enumerate(data):
        bx = cl + i * slot + (slot - bw) / 2
        color = ACCENT if i >= 3 else "#B7BDC6"
        s.rect(bx, yv(v), bw, cb - yv(v), color)
        s.text(bx + bw / 2, yv(v) - 14, str(v), 26, ACCENT if i >= 3 else QUIET, bold=True, anchor="middle")
        s.text(bx + bw / 2, cb + 36, mon, 22, QUIET, anchor="middle")
    # annotation for open day between Mar and Apr
    ax = cl + 3 * slot
    s.line(ax, ct - 10, ax, cb, INK, 1.5, dash="5 5")
    s.text(ax + 14, ct + 8, "Open day, 18 April", 22, INK, bold=True)
    s.text(m, H - 44, "Source: volunteer sign-up sheets, January to June 2026 (example data).", 18, QUIET)
    s.text(W - m, H - 44, "4", 18, QUIET, anchor="end")
    s.save("example-slide.svg")


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    timeline()
    diagram()
    one_pager()
    slide()
    print("built 4 figures in", os.path.normpath(OUT))
