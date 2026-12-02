#!/usr/bin/env python3
"""Draw a timeline from a CSV table, checked, as SVG + PDF + PNG.

    python3 make_timeline.py plan.csv --form gantt --title "Planting starts as soon as the beds are built" \
        --alt "One sentence with the whole message." --start 2026-01-01 --end 2026-07-01 --today 2026-04-13 \
        -o out/plan

CSV columns (header row required; unused columns may be left out):
    label, start, end, status, lane, note, milestone
status: done | active | planned | late | blocked. A row with milestone=yes (and only a start date) is a
milestone. Forms: gantt (one row per task), swimlane (rows grouped by lane), milestones (dated events on
a line), roadmap (lane = Now / Next / Later; label and note become the card).
"""
import argparse
import csv
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from house import timeline as TL  # noqa: E402
from house.figures import Refused  # noqa: E402
from house.scene import FigureCheckError  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("csv")
ap.add_argument("--form", choices=["gantt", "swimlane", "milestones", "roadmap"], required=True)
ap.add_argument("--title", required=True, help="the finding, as a sentence")
ap.add_argument("--alt", required=True, help="the whole message in one sentence")
ap.add_argument("--sub")
ap.add_argument("--note")
ap.add_argument("--start")
ap.add_argument("--end")
ap.add_argument("--today")
ap.add_argument("--width", type=float, default=504, help="points: 504 = page column, 840 = slide")
ap.add_argument("-o", "--out", required=True)
a = ap.parse_args()
rows = [{k.strip().lower(): (v or "").strip() for k, v in r.items()} for r in csv.DictReader(open(a.csv, encoding="utf-8-sig"))]
ms = [dict(date=r["start"], label=r["label"]) for r in rows if r.get("milestone", "").lower() in ("yes", "y", "true", "1")]
tasks = [r for r in rows if r not in [x for x in rows if x.get("milestone", "").lower() in ("yes", "y", "true", "1")]]
common = dict(width=a.width, sub=a.sub, note=a.note)
try:
    if a.form == "gantt":
        s = TL.gantt(a.title, a.alt, [dict(label=r["label"], start=r["start"], end=r["end"],
                                           status=r.get("status") or "planned", note=r.get("note") or None)
                                      for r in tasks], a.start, a.end, today=a.today, milestones=ms, **common)
    elif a.form == "swimlane":
        s = TL.swimlane(a.title, a.alt, [dict(lane=r["lane"], label=r["label"], start=r["start"], end=r["end"],
                                              status=r.get("status") or "planned") for r in tasks],
                        a.start, a.end, today=a.today, milestones=ms, **common)
    elif a.form == "milestones":
        s = TL.milestones(a.title, a.alt, [dict(date=r["start"], label=r["label"], status=r.get("status") or "done")
                                           for r in rows], a.start, a.end, today=a.today, **common)
    else:
        cols = {}
        for r in rows:
            cols.setdefault(r["lane"], []).append({"head": r["label"], "body": r.get("note", "")})
        s = TL.roadmap(a.title, a.alt, cols, **common)
    print("wrote", *s.save(a.out), sep="\n  ")
    print("RESULT: PASS - now look at the PNG")
except (Refused, FigureCheckError) as e:
    print("FAIL", e)
    sys.exit(1)
