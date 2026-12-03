#!/usr/bin/env python3
"""Check the landing page against the tree. Every number in data-measure="<key>" must equal what the
tree says; every local image and font must exist; no request may leave github.com / this site.

    python3 docs/build.py
"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "kit"))
from house import deck, figures, iso, pdfcheck, scene, timeline  # noqa: E402,F401

SKILL_DIRS = sorted(os.path.basename(os.path.dirname(p)) for p in glob.glob(os.path.join(ROOT, "skills", "*", "SKILL.md")))
# A subskill (unschmuckify-writing under unschmuckify) counts with its parent skill, not as a skill of its own.
TOP_SKILLS = [d for d in SKILL_DIRS if not any(d.startswith(o + "-") for o in SKILL_DIRS if o != d)]

MEASURES = {
    "skills": len(TOP_SKILLS),
    "layouts": len(deck.LAYOUTS),
    "forms": len(figures.FORMS) + len(timeline.FORMS) + 1,   # + the isometric illustration
    "checks": len(scene.CHECKS) + len(deck.CHECKS) + len(pdfcheck.CHECKS),
}


def main():
    page = open(os.path.join(ROOT, "docs", "index.html"), encoding="utf-8").read()
    bad = []
    for key, val in MEASURES.items():
        m = re.search(r'data-measure="%s">([^<]+)<' % key, page)
        if not m:
            bad.append(f"no data-measure={key} on the page")
        elif m.group(1).strip() != str(val):
            bad.append(f"{key}: page says {m.group(1).strip()}, tree says {val}")
    for f in deck.LAYOUTS:
        if not hasattr(deck.Deck, f):
            bad.append(f"deck.LAYOUTS names {f} but Deck has no such method")
    for f in figures.FORMS:
        if not hasattr(figures, f):
            bad.append(f"figures.FORMS names {f} but it does not exist")
    for f in timeline.FORMS:
        if not hasattr(timeline, f):
            bad.append(f"timeline.FORMS names {f} but it does not exist")
    for ref in re.findall(r'(?:src|href)="([^"#]+)"', page) + re.findall(r'url\(([^)]+)\)', page):
        if ref.startswith("https://"):
            if not ref.startswith(("https://github.com/dfarrel1/foremain-lite",)):
                bad.append(f"external reference not allowed: {ref}")
        elif not os.path.exists(os.path.join(ROOT, "docs", ref)):
            bad.append(f"missing file: docs/{ref}")
    if re.search(r"TODO|TBD|lorem|placeholder", page, re.I):
        bad.append("placeholder text left on the page")
    for b in bad:
        print("FAIL", b)
    print("measures:", MEASURES)
    print("RESULT:", "FAIL" if bad else "PASS")
    sys.exit(1 if bad else 0)


main()
