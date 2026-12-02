#!/usr/bin/env python3
"""Build a house-style PDF from Markdown, then check it.

    python3 build_doc.py report.md -o report.pdf [--pages 1]

Prints the check report. Exit 0 = passed the checks (now look at the page images it lists);
exit 1 = a FAIL to fix. Markdown syntax: see references/markdown.md.
"""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from house.doc import DocError, build  # noqa: E402
from house.pdfcheck import report_text  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("src")
ap.add_argument("-o", "--out")
ap.add_argument("--pages", type=int, help="fail if the PDF has more pages than this")
ap.add_argument("--paper", choices=["letter", "a4"])
a = ap.parse_args()
out = a.out or os.path.splitext(a.src)[0] + ".pdf"
over = {}
if a.pages:
    over["pages"] = str(a.pages)
if a.paper:
    over["paper"] = a.paper
try:
    r = build(a.src, out, over)
except DocError as e:
    print("FAIL ", e)
    sys.exit(1)
print("wrote", out)
print(report_text(r))
sys.exit(1 if r["problems"] else 0)
