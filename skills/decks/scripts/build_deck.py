#!/usr/bin/env python3
"""Build a deck (.pptx + .pdf + contact sheet) from a JSON outline, checking every slide.

    python3 build_deck.py outline.json -o out/my-deck

outline.json:
{
  "footer": "Corner Bakery - board meeting, 12 March 2026",
  "slides": [
    {"layout": "title", "title": "A second shop by June", "eyebrow": "Board meeting",
     "subtitle": "What it costs and the one decision we need", "figure": {"scene": "kitchen.scene.json"}},
    {"layout": "statement", "text": "One kitchen can bake for two shops.", "eyebrow": "The answer"},
    {"layout": "chart", "headline": "...", "labels": ["Jan", "Feb"], "series": {"Loaves": [410, 530]},
     "highlight": [1], "source": "Source: till records (example data)."},
    {"layout": "points", "headline": "...", "points": ["Lease: signed for five years.", "..."]},
    {"layout": "figure", "headline": "...", "figure": {"pattern": "process", "steps": [{"head": "Order"}, ...]},
     "caption": "..."},
    {"layout": "table", "headline": "...", "columns": ["Item", "Cost"], "rows": [["Ovens", "$22,000"]]},
    {"layout": "cards", "headline": "...", "cards": [["Kitchen", "Bakes for both shops", "night shift"]]},
    {"layout": "numbers", "headline": "...", "items": [["$84k", "fit-out and ovens"], ["14 months", "to pay back"]]},
    {"layout": "decisions", "headline": "Two decisions today", "items": ["Approve the budget", "..."]},
    {"layout": "section", "title": "Part two"}
  ]
}
A figure is {"scene": "<file>.scene.json"} (saved by any house figure) or {"pattern": "<name>", ...arguments}
where name is a function in house.figures or house.timeline (title and alt are filled from the slide).
Every slide may carry "notes" (speaker notes). Exit 1 and a list of problems if any slide fails.
"""
import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from house import figures as F  # noqa: E402
from house import timeline as TL  # noqa: E402
from house.deck import Deck, DeckCheckError  # noqa: E402
from house.scene import Scene  # noqa: E402


def figure(spec, headline, base):
    if spec is None:
        return None
    if "scene" in spec:
        p = spec["scene"] if os.path.isabs(spec["scene"]) else os.path.join(base, spec["scene"])
        return Scene.from_json(open(p, encoding="utf-8").read())
    spec = dict(spec)
    name = spec.pop("pattern")
    fn = getattr(F, name, None) or getattr(TL, name, None)
    if fn is None:
        sys.exit(f"unknown figure pattern {name!r}")
    title = spec.pop("title", headline)
    alt = spec.pop("alt", f"{headline}. A {name.replace('_', ' ')} figure for this slide, built from its data.")
    return fn(title, alt, **spec)


ap = argparse.ArgumentParser()
ap.add_argument("outline")
ap.add_argument("-o", "--out", required=True)
ap.add_argument("--pngs", action="store_true", help="also write one PNG per slide")
a = ap.parse_args()
base = os.path.dirname(os.path.abspath(a.outline))
spec = json.load(open(a.outline, encoding="utf-8"))
d = Deck(footer=spec.get("footer", ""))
for i, sl in enumerate(spec["slides"]):
    sl = dict(sl)
    layout = sl.pop("layout")
    if "figure" in sl:
        sl["figure"] = figure(sl["figure"], sl.get("headline") or sl.get("title", ""), base)
    if layout == "cards":
        sl["cards"] = [tuple(c) for c in sl["cards"]]
    if layout in ("numbers", "closing") and sl.get("items"):
        sl["items"] = [tuple(x) for x in sl["items"]]
    if layout == "figure" and "side" in sl:
        sl["side"] = [tuple(x) for x in sl["side"]]
    fn = getattr(d, layout, None)
    if fn is None or layout.startswith("_") or layout in ("save", "check"):
        sys.exit(f"slide {i + 1}: unknown layout {layout!r}")
    try:
        fn(**sl)
    except TypeError as e:
        sys.exit(f"slide {i + 1} ({layout}): {e}")
try:
    out = d.save(a.out, pngs=a.pngs)
except DeckCheckError as e:
    print("FAIL", e)
    sys.exit(1)
print("wrote", *out, sep="\n  ")
print("RESULT: PASS - now open the contact sheet and look at every slide")
