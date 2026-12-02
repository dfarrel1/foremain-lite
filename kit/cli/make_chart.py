#!/usr/bin/env python3
"""Draw a chart from a CSV table, checked, as SVG + PDF + PNG.

    python3 make_chart.py data.csv --kind bar --title "Sign-ups doubled after the open day" \
        --alt "One sentence with the whole message and its key numbers." --highlight Apr,May,Jun \
        --source "Source: sign-up sheets (example data)." -o out/signups

CSV: first column = categories (or x values), one more column per series, header row required.
bar takes one series; line takes up to five (the first, or --highlight, in the accent colour).
--annotate (bar) and --event (line) mark a moment: --event "Apr=New oven".
"""
import argparse
import csv
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from house import figures as F  # noqa: E402
from house.scene import FigureCheckError  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("csv")
ap.add_argument("--kind", choices=["bar", "line"], required=True)
ap.add_argument("--title", required=True)
ap.add_argument("--alt", required=True)
ap.add_argument("--highlight", help="bar: category names, comma separated; line: the series name")
ap.add_argument("--unit", default="", help="$ or %% or a word such as kg")
ap.add_argument("--source")
ap.add_argument("--sub")
ap.add_argument("--note")
ap.add_argument("--annotate", help="bar: category=text, e.g. Apr=Open day")
ap.add_argument("--event", action="append", help="line: x=label, e.g. Apr=New oven (repeatable)")
ap.add_argument("--width", type=float, default=504)
ap.add_argument("-o", "--out", required=True)
a = ap.parse_args()
rows = list(csv.reader(open(a.csv, encoding="utf-8-sig")))
head, body = rows[0], [r for r in rows[1:] if r and r[0].strip()]
labels = [r[0].strip() for r in body]


def num(v):
    return float(v.replace(",", "").replace("$", "").replace("%", "").strip() or 0)


series = {head[j].strip(): [num(r[j]) for r in body] for j in range(1, len(head))}
try:
    if a.kind == "bar":
        vals = next(iter(series.values()))
        hl = [labels.index(x.strip()) for x in a.highlight.split(",")] if a.highlight else None
        ann = None
        if a.annotate:
            k, v = a.annotate.split("=", 1)
            ann = {labels.index(k.strip()): v.strip()}
        s = F.bar_chart(a.title, a.alt, labels, vals, width=a.width, highlight=hl, unit=a.unit, source=a.source,
                        sub=a.sub, note=a.note, annotate=ann)
    else:
        ev = None
        if a.event:
            ev = {labels.index(k.strip()): v.strip() for k, v in (e.split("=", 1) for e in a.event)}
        s = F.line_chart(a.title, a.alt, labels, series, width=a.width, highlight=a.highlight, unit=a.unit,
                         source=a.source, sub=a.sub, note=a.note, events=ev)
    print("wrote", *s.save(a.out), sep="\n  ")
    print("RESULT: PASS - now look at the PNG")
except (F.Refused, FigureCheckError) as e:
    print("FAIL", e)
    sys.exit(1)
