"""Timelines from a simple table: Gantt, swimlane plan, milestone strip, now/next/later roadmap.

    from house import timeline as TL
    tasks = [{"label": "Water permit", "start": "2026-01-12", "end": "2026-02-20", "status": "done"}, ...]
    s = TL.gantt("Planting starts as soon as the beds are built", alt="...", tasks=tasks,
                 start="2026-01-01", end="2026-07-01", today="2026-04-13",
                 milestones=[{"date": "2026-05-02", "label": "Opens 2 May"}])
    s.save("out/plan")

Status words: done, active, planned, late, blocked. Each is drawn by fill AND line style AND written in the
key, never by colour alone. Labels are placed so they never collide: inside the bar when they fit, else
beside it, else on a new row. Dates: "YYYY-MM-DD", "YYYY-MM" or datetime.date.
"""
import datetime as dt

from . import tokens as T
from .figures import Refused, _finish, _start
from .tokens import measure

FORMS = ["gantt", "swimlane", "milestones", "roadmap", "day"]

STATUS = {  # status -> (fill, stroke, text, dash, word)
    "done": ("good-soft", "good", "ink", None, "Done"),
    "active": ("accent", "accent", "on-accent", None, "In progress"),
    "planned": ("paper", "line", "ink", (3.5, 2.5), "Planned"),
    "late": ("warn-soft", "warn", "ink", None, "Late"),
    "blocked": ("mute-soft", "quiet", "ink", (1.5, 2), "Blocked"),
}
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]


def D(v):
    if isinstance(v, dt.date):
        return v
    p = [int(x) for x in str(v).split("-")]
    return dt.date(p[0], p[1], p[2] if len(p) > 2 else 1)


def _months(a, b):
    out, d = [], dt.date(a.year, a.month, 1)
    while d < b:
        out.append(d)
        d = dt.date(d.year + (d.month == 12), d.month % 12 + 1, 1)
    return out


def _key(s, x, y, statuses, extra=()):
    ls = T.SCALE_FIG["label"]
    for st in statuses:
        f, k, _t, dash, word = STATUS[st]
        s.rect(x, y - 7, 14, 9, fill=f, stroke=k, sw=1, r=2, dash=dash, kind="decor")
        s.text(x + 19, y + 0.5, word, ls, fill="quiet")
        x += 19 + measure(word, ls) + 16
    for word, draw in extra:
        draw(x + 7, y - 2.5)
        s.text(x + 18, y + 0.5, word, ls, fill="quiet")
        x += 18 + measure(word, ls) + 16
    return x


def _diamond(s, cx, cy, r=5, fill="ink"):
    s.poly([(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)], fill=fill, kind="mark")


def _axis(s, x0, x1, y, start, end, X, shade=True, bottom=None):
    ls = T.SCALE_FIG["label"]
    months = _months(start, end)
    for i, m in enumerate(months):
        mx = X(m)
        nx = X(months[i + 1]) if i + 1 < len(months) else x1
        if shade and i % 2 == 1 and bottom:
            s.rect(mx, y + 6, nx - mx, bottom - y - 6, fill="panel", kind="decor")
        label = MONTHS[m.month - 1] + (f" {m.year}" if m.month == 1 or i == 0 else "")
        if measure(label, ls) > nx - mx - 4:
            label = MONTHS[m.month - 1][0]
        s.text((mx + nx) / 2, y, label, ls, fill="quiet", anchor="middle")


def _bar_label(s, x, y, w, h, label, st, right_limit, markers=(), left_limit=0):
    """Label inside the bar if it fits (and no marker line crosses it), else to its right, else to its
    left, choosing a place no today or milestone line runs through. Returns the x where the label ends."""
    ls = T.SCALE_FIG["label"]
    f, k, t, dash, _ = STATUS[st]
    lw = measure(label, ls, "sans", "semibold")
    tick = 11 if st == "done" else 0
    clear = lambda a, b: all(not (a - 3 <= m <= b + 3) for m in markers)  # noqa: E731
    ty = y + h / 2 + 0.36 * ls
    if lw + tick + 12 <= w and clear(x + 6, x + 6 + tick + lw):
        if tick:
            s.tick(x + 9, y + h / 2, 3.2, "good")
        s.text(x + 6 + tick, ty, label, ls, "sans", "semibold", t)
        return x + w
    if lw + tick + 12 <= w:   # inside, but after the marker
        for m in sorted(markers):
            if x + 6 <= m <= x + w and m + 6 + lw <= x + w - 4:
                s.text(m + 6, ty, label, ls, "sans", "semibold", t)
                return x + w
    if x + w + 5 + lw <= right_limit and clear(x + w + 5, x + w + 5 + lw):
        s.text(x + w + 5, ty, label, ls, "sans", "semibold", "ink")
        return x + w + 5 + lw
    if x - 5 - lw >= left_limit and clear(x - 5 - lw, x - 5):
        s.text(x - 5, ty, label, ls, "sans", "semibold", "ink", "end")
        return x + w
    # no clear place: beside the bar with a halo, so the marker line breaks around the words
    s.text(x + w + 5, ty, label, ls, "sans", "semibold", "ink", halo=True)
    return x + w + 5 + lw


def _marker_xs(X, today, milestones):
    xs = [X(today)] if today else []
    return xs + [X(m["date"]) for m in milestones or []]


def gantt(title, alt, tasks, start, end, today=None, milestones=None, width=504, sub=None, note=None,
          label_width=None):
    """One task per row, a label column on the left, bars on a month grid."""
    if len(tasks) > 16:
        raise Refused("More than 16 rows: group tasks into workstreams (use swimlane) or split the plan.")
    start, end = D(start), D(end)
    ls, hs = T.SCALE_FIG["label"], T.SCALE_FIG["body"]
    s, y = _start(title, alt, width, 1200, sub)
    lab_y = y + 8
    y += 22 if (today or milestones) else 0
    lw = label_width or min(width * 0.3, max(measure(t["label"], hs, "sans", "semibold") for t in tasks) + 16)
    x0, x1 = lw, width - 1
    span = (end - start).days
    X = lambda d: x0 + (x1 - x0) * (D(d) - start).days / span  # noqa: E731
    row_h, bar_h = 24, 14
    top = y + 12
    bottom = top + len(tasks) * row_h
    _axis(s, x0, x1, y + 4, start, end, X, bottom=bottom)
    for i, t in enumerate(tasks):
        ry = top + i * row_h
        st = t.get("status", "planned")
        f, k, _tc, dash, _ = STATUS[st]
        s.text(0, ry + row_h / 2 + 0.36 * hs, t["label"], hs, "sans", "regular", "ink")
        bx, bw = X(t["start"]), max(X(t["end"]) - X(t["start"]), 4)
        s.rect(bx, ry + (row_h - bar_h) / 2, bw, bar_h, fill=f, stroke=k, sw=1, r=3, dash=dash, kind="decor")
        if t.get("note"):
            _bar_label(s, bx, ry + (row_h - bar_h) / 2, bw, bar_h, t["note"], st, x1,
                       _marker_xs(X, today, milestones), x0)
        s.line(0, ry + row_h, x1, ry + row_h, kind="grid")
    _today_and_milestones(s, X, lab_y, top, bottom, today, milestones)
    used = sorted({t.get("status", "planned") for t in tasks}, key=list(STATUS).index)
    extra = []
    if milestones:
        extra.append(("Milestone", lambda cx, cy: _diamond(s, cx, cy, 4.5)))
    _key(s, 0.5, bottom + 18, used, extra)
    return _finish(s, note)


def _today_and_milestones(s, X, lab_y, top, bottom, today, milestones):
    """Labels on one row above the month axis, dodged sideways; lines run from the grid top to the bottom."""
    ls = T.SCALE_FIG["label"]
    marks = []
    if today:
        d = D(today)
        marks.append((X(today), f"Today, {d.day} {MONTHS[d.month - 1]}", "accent", "today"))
    for m in milestones or []:
        marks.append((X(m["date"]), m["label"], "ink", "milestone"))
    placed = []
    for mx, lab, col, kind in sorted(marks):
        w = measure(lab, ls, "sans", "semibold")
        lx = mx - w / 2
        lx = max(lx, placed[-1] + 8 if placed else 0)
        lx = min(lx, s.w - w - 1)
        placed.append(lx + w)
        # marker lines are checked: a bar label they run through fails the figure (shorten or move it)
        if kind == "today":
            s.line(mx, top - 2, mx, bottom, stroke="accent", sw=1.4)
        else:
            s.line(mx, top, mx, bottom, kind="control")
            _diamond(s, mx, top, 4.5)
        s.text(lx, lab_y, lab, ls, "sans", "semibold", col, halo=True)
        s.line(mx, lab_y + 3, mx, top - 6, stroke=col if kind == "today" else "line", sw=0.8, decor=True)


def swimlane(title, alt, items, start, end, today=None, milestones=None, width=504, sub=None, note=None,
             lanes=None):
    """Workstreams as lanes; each item is a bar in its lane. Items that would collide (bar or label) drop to
    a new row inside the lane. items: dicts with lane, label, start, end, status."""
    start, end = D(start), D(end)
    lanes = lanes or list(dict.fromkeys(it["lane"] for it in items))
    if len(lanes) > 8:
        raise Refused("More than 8 lanes: merge workstreams or split the plan.")
    ls, hs = T.SCALE_FIG["label"], T.SCALE_FIG["body"]
    s, y = _start(title, alt, width, 1500, sub)
    lab_y = y + 8
    y += 22 if (today or milestones) else 0
    lw = min(width * 0.24, max(measure(l, hs, "sans", "semibold") for l in lanes) + 16)
    x0, x1 = lw, width - 1
    span = (end - start).days
    X = lambda d: x0 + (x1 - x0) * (D(d) - start).days / span  # noqa: E731
    bar_h, row_h = 16, 22
    # pack each lane
    packed = {}
    for lane in lanes:
        rows = []
        for it in sorted([i for i in items if i["lane"] == lane], key=lambda i: D(i["start"])):
            bx, bw = X(it["start"]), max(X(it["end"]) - X(it["start"]), 4)
            lwid = measure(it["label"], ls, "sans", "semibold") + 12 + (11 if it.get("status") == "done" else 0)
            ext = bx + max(bw, 0) if lwid <= bw else bx + bw + 5 + lwid
            if ext > x1 + 0.5:
                raise Refused(f"Label {it['label']!r} cannot fit beside its bar: shorten it.")
            for r in rows:
                if r[-1][1] + 6 <= bx:
                    r.append((bx, ext, it))
                    break
            else:
                rows.append([(bx, ext, it)])
        packed[lane] = rows
    top = y + 12
    ly = top
    lane_box = []
    for lane in lanes:
        n = max(1, len(packed[lane]))
        h = n * row_h + 10
        lane_box.append((lane, ly, h))
        ly += h
    bottom = ly
    _axis(s, x0, x1, y + 4, start, end, X, shade=False)
    for k, (lane, ly, h) in enumerate(lane_box):
        s.rect(0, ly, x1, h, fill="panel" if k % 2 == 0 else "paper", kind="decor")
        s.text(8, ly + 5 + row_h / 2 + 0.36 * hs, lane, hs, "sans", "semibold", "ink")
        for r, row in enumerate(packed[lane]):
            for bx, _ext, it in row:
                st = it.get("status", "planned")
                f, kk, _tc, dash, _ = STATUS[st]
                by = ly + 5 + r * row_h + (row_h - bar_h) / 2
                bw = max(X(it["end"]) - bx, 4)
                s.rect(bx, by, bw, bar_h, fill=f, stroke=kk, sw=1, r=3, dash=dash, kind="decor")
                _bar_label(s, bx, by, bw, bar_h, it["label"], st, x1, _marker_xs(X, today, milestones), x0)
    _today_and_milestones(s, X, lab_y, top, bottom, today, milestones)
    used = sorted({i.get("status", "planned") for i in items}, key=list(STATUS).index)
    extra = [("Milestone", lambda cx, cy: _diamond(s, cx, cy, 4.5))] if milestones else []
    _key(s, 0.5, bottom + 18, used, extra)
    return _finish(s, note)


def milestones(title, alt, items, start=None, end=None, width=504, sub=None, note=None, today=None):
    """Dated milestones on one line. Labels alternate above and below and climb to a new level rather than
    collide. items: dicts with date, label, optional sub and status (done / planned)."""
    if len(items) > 12:
        raise Refused("More than 12 milestones: keep the ones a reader must remember.")
    items = sorted(items, key=lambda i: D(i["date"]))
    start = D(start) if start else D(items[0]["date"]) - dt.timedelta(days=10)
    end = D(end) if end else D(items[-1]["date"]) + dt.timedelta(days=10)
    hs, ls = T.SCALE_FIG["head"] - 0.5, T.SCALE_FIG["label"]
    s, y = _start(title, alt, width, 900, sub)
    pad = 6
    span = (end - start).days
    x0, x1 = pad, width - pad
    X = lambda d: x0 + (x1 - x0) * (D(d) - start).days / span  # noqa: E731
    level_h = 34
    levels = {1: [], -1: []}
    plan = []
    for i, it in enumerate(items):
        cx = X(it["date"])
        d = D(it["date"])
        date_s = f"{d.day} {MONTHS[d.month - 1]}"
        w = max(measure(it["label"], hs, "sans", "semibold"), measure(date_s, ls), measure(it.get("sub", ""), ls))
        lx = min(max(cx - w / 2, 0), width - w)
        side = 1 if i % 2 == 0 else -1
        for lev in range(3):
            for sd in (side, -side):
                rowlist = levels[sd]
                while len(rowlist) <= lev:
                    rowlist.append([])
                if all(lx > b + 10 or lx + w < a - 10 for a, b in rowlist[lev]):
                    rowlist[lev].append((lx, lx + w))
                    plan.append((it, cx, lx, w, sd, lev, date_s))
                    break
            else:
                continue
            break
        else:
            raise Refused(f"Milestone {it['label']!r} cannot be placed without a collision: shorten labels or "
                          "drop a milestone.")
    up = max([lev for *_, sd, lev, _d in plan if sd == 1] + [-1]) + 1
    down = max([lev for *_, sd, lev, _d in plan if sd == -1] + [-1]) + 1
    line_y = y + up * level_h + 10
    s.line(0, line_y, width, line_y, stroke="ink", sw=1.4, decor=True)
    if today:
        tx = X(today)
        s.line(tx, line_y - 6, tx, line_y + 6, stroke="accent", sw=2, decor=True)
    for it, cx, lx, w, sd, lev, date_s in plan:
        done = it.get("status", "done") == "done"
        if sd == 1:
            ty = line_y - 12 - lev * level_h
            s.line(cx, ty + 3, cx, line_y, stroke="rule", sw=1, decor=True)
            s.text(lx, ty - hs * 1.15, date_s, ls, "sans", "regular", "quiet")
            s.text(lx, ty, it["label"], hs, "sans", "semibold", "ink")
        else:
            ty = line_y + 22 + lev * level_h
            s.line(cx, line_y, cx, ty - hs * 0.8, stroke="rule", sw=1, decor=True)
            s.text(lx, ty, it["label"], hs, "sans", "semibold", "ink")
            s.text(lx, ty + ls * 1.3, date_s, ls, "sans", "regular", "quiet")
        s.circle(cx, line_y, 4.5, fill="accent" if done else "paper", stroke="accent", sw=1.4, kind="mark")
    sts = {it.get("status", "done") for it in items}
    if len(sts) > 1:  # a key only when both kinds are shown
        yk = line_y + 22 + max(down - 1, 0) * level_h + 30 if down else line_y + 26
        s.circle(5, yk - 3, 4, fill="accent", stroke="accent", sw=1.2, kind="mark")
        s.text(14, yk, "Done", ls, fill="quiet")
        s.circle(55, yk - 3, 4, fill="paper", stroke="accent", sw=1.2, kind="mark")
        s.text(64, yk, "Planned", ls, fill="quiet")
    return _finish(s, note)


def roadmap(title, alt, columns, width=504, sub=None, note=None):
    """Now / next / later. columns: {"Now": [items], "Next": [...], "Later": [...]} where an item is a
    string or dict(head, body). The first column is the one in progress (accent)."""
    names = list(columns)
    if not 2 <= len(names) <= 4:
        raise Refused("Use 2 to 4 columns.")
    if max(len(v) for v in columns.values()) > 6:
        raise Refused("More than 6 items in a column: keep what a reader must know.")
    s, y = _start(title, alt, width, 1200, sub)
    gap = 14
    cw = (width - gap * (len(names) - 1)) / len(names)
    heights = []
    for name in names:
        h = 34
        for it in columns[name]:
            it = it if isinstance(it, dict) else {"head": it}
            h += s.box_height(cw - 20, it.get("head", ""), it.get("body", "")) + 8
        heights.append(h + 4)
    ph = max(heights)
    for k, name in enumerate(names):
        x = k * (cw + gap)
        first = k == 0
        s.rect(x + 0.5, y, cw - 1, ph, fill="accent-soft" if first else "panel",
               stroke="accent" if first else "rule", r=8)
        s.eyebrow(x + 10, y + 20, name, fill="accent" if first else "quiet")
        yy = y + 32
        for it in columns[name]:
            it = it if isinstance(it, dict) else {"head": it}
            b = s.box(x + 10, yy, cw - 20, head=it.get("head", ""), body=it.get("body", ""),
                      tone="plain" if k < len(names) - 1 else "planned")
            yy += b.h + 8
    return _finish(s, note)


def _hm(t):
    h, m = (str(t).split(":") + ["0"])[:2]
    return int(h) * 60 + int(m)


def day(title, alt, items, start="08:00", end="17:00", width=504, sub=None, note=None, marks=None):
    """One day as a strip of time blocks: shifts, sessions, a programme. items: dicts with start, end
    ("09:00"), label, optional tone (accent / plain / panel). marks: [{"at": "15:30", "label": "Awards"}]."""
    if len(items) > 8:
        raise Refused("More than 8 blocks in a day: merge sessions or use a table.")
    s, y = _start(title, alt, width, 600, sub)
    t0, t1 = _hm(start), _hm(end)
    X = lambda t: (width - 1) * (_hm(t) - t0) / (t1 - t0) + 0.5  # noqa: E731
    ls, hs = T.SCALE_FIG["label"], T.SCALE_FIG["head"]
    y += 14 if marks else 0
    bh = 40
    top = y + 14
    for h in range(t0 // 60, t1 // 60 + 1):
        if t0 <= h * 60 <= t1:
            x = X(f"{h}:00")
            s.line(x, top - 4, x, top + bh + 4, kind="grid")
            s.text(min(max(x, 12), width - 12), y + 4, f"{h:02d}:00", ls, fill="quiet", anchor="middle")
    for it in items:
        x0, x1 = X(it["start"]), X(it["end"])
        tone = it.get("tone", "accent")
        fill, stroke, ink = {"accent": ("accent", "accent", "on-accent"), "plain": ("paper", "line", "ink"),
                             "soft": ("accent-soft", "accent", "ink"), "panel": ("panel", "rule", "ink")}[tone]
        s.rect(x0 + 1, top, x1 - x0 - 2, bh, fill=fill, stroke=stroke, sw=1, r=4)
        lab = it["label"]
        if measure(lab, hs, "sans", "semibold") + 16 > x1 - x0:
            raise Refused(f"Block {lab!r} is too short for its label: shorten the label")
        s.text(x0 + 9, top + 17, lab, hs, "sans", "semibold", ink)
        s.text(x0 + 9, top + 31, f"{it['start']} to {it['end']}", ls, fill=ink if tone == "accent" else "quiet")
    for m in marks or []:
        x = X(m["at"])
        _diamond(s, x, top + bh / 2, 5)
        s.text(min(x, width - measure(m["label"], ls, "sans", "semibold") / 2 - 1), y - 10, m["label"] +
               f" {m['at']}", ls, "sans", "semibold", "ink", "middle")
        s.line(x, y - 6, x, top + bh / 2 - 6, stroke="line", sw=0.8, decor=True)
    return _finish(s, note)
