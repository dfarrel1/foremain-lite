#!/usr/bin/env python3
"""Check any PDF (from this kit, from Word, from anywhere) and render its pages to PNG.

    python3 check_pdf.py file.pdf [--pages 2] [--min-pt 7]
"""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from house.pdfcheck import check_pdf, report_text  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("pdf")
ap.add_argument("--pages", type=int)
ap.add_argument("--min-pt", type=float, default=7.0)
a = ap.parse_args()
r = check_pdf(a.pdf, a.pages, a.min_pt)
print(report_text(r))
sys.exit(1 if r["problems"] else 0)
