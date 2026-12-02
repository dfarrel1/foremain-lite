#!/usr/bin/env python3
"""Render the landing-page images from the genuine gallery outputs in examples/gallery/.

    python3 docs/build_assets.py        # needs pymupdf and pillow

Every image on the page is a page, slide or figure a fresh model produced with one skill (or, for the
"before" image, without any skill), rendered here at screen size. Nothing is redrawn for the page.
"""
import os
import sys

import pymupdf
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAL = os.path.join(ROOT, "examples", "gallery")
OUT = os.path.join(ROOT, "docs", "assets")

PAGES = [  # (output name, pdf, page index, width in pixels)
    ("slide-garden-title", "decks-B/deck.pdf", 0, 1600),
    ("slide-garden-chart", "decks-B/deck.pdf", 4, 1600),
    ("slide-garden-numbers", "decks-B/deck.pdf", 2, 1600),
    ("slide-garden-statement", "decks-B/deck.pdf", 1, 1600),
    ("slide-tidewater-title", "decks-A/deck.pdf", 0, 1600),
    ("slide-tidewater-chart", "decks-A/deck.pdf", 2, 1600),
    ("slide-tidewater-plan", "decks-A/deck.pdf", 5, 1600),
    ("slide-tidewater-decisions", "decks-A/deck.pdf", 7, 1600),
    ("page-loan-brief", "one-pager-B/brief.pdf", 0, 1100),
    ("page-judges-brief", "one-pager-A/brief.pdf", 0, 1100),
    ("page-proposal-1", "document-style-A/proposal.pdf", 0, 1100),
    ("page-proposal-2", "document-style-A/proposal.pdf", 1, 1100),
    ("page-fair-report-1", "document-style-B/report.pdf", 0, 1100),
    ("page-plain-draft", "plain-draft/brief.pdf", 0, 1100),
    # before and after: both decks' .pptx files rendered the same way (LibreOffice), slide by slide
    ("ba-plain-title", "plain-deck/deck-pptx-render.pdf", 0, 1200),
    ("ba-skill-title", "decks-B/deck-pptx-render.pdf", 0, 1200),
    ("ba-plain-numbers", "plain-deck/deck-pptx-render.pdf", 1, 1200),
    ("ba-skill-numbers", "decks-B/deck-pptx-render.pdf", 2, 1200),
    ("ba-plain-chart", "plain-deck/deck-pptx-render.pdf", 4, 1200),
    ("ba-skill-chart", "decks-B/deck-pptx-render.pdf", 4, 1200),
    ("fig-seed-corner", "illustrations-A/seed-corner.pdf", 0, 1300),
    ("fig-seed-process", "illustrations-A/how-it-works.pdf", 0, 1300),
    ("fig-hall", "illustrations-B/fig2-hall.pdf", 0, 1300),
    ("fig-signup", "illustrations-B/fig1-signup.pdf", 0, 1300),
    ("fig-tidewater-gantt", "planning-timelines-A/tidewater.pdf", 0, 1300),
    ("fig-garden-roadmap", "planning-timelines-B/roadmap.pdf", 0, 1300),
    ("fig-bakery-line", "visualization-A/bakery-sales.pdf", 0, 1300),
    ("fig-fair-years", "visualization-B/years.pdf", 0, 1300),
]


def render(pdf, page, width, out):
    doc = pymupdf.open(pdf)
    pg = doc[page]
    k = width / pg.rect.width
    pix = pg.get_pixmap(matrix=pymupdf.Matrix(k, k), alpha=False)
    img = Image.frombytes("RGB", (pix.width, pix.height), pix.samples)
    img.save(out, "WEBP", quality=88, method=6)
    doc.close()
    return img.size


CROPS = [  # (output, pdf, page, width px of the full render, crop box as fractions)
    ("ba-plain-zoom", "plain-deck/deck-pptx-render.pdf", 1, 2400, (0.495, 0.30, 0.70, 0.64)),
]


def crop(pdf, page, width, box, out):
    doc = pymupdf.open(pdf)
    pg = doc[page]
    k = width / pg.rect.width
    pix = pg.get_pixmap(matrix=pymupdf.Matrix(k, k), alpha=False)
    img = Image.frombytes("RGB", (pix.width, pix.height), pix.samples)
    w, h = img.size
    img.crop((int(w * box[0]), int(h * box[1]), int(w * box[2]), int(h * box[3]))).save(out, "WEBP", quality=90)
    doc.close()


def main():
    os.makedirs(OUT, exist_ok=True)
    sizes = {}
    for name, pdf, page, width in PAGES:
        size = render(os.path.join(GAL, pdf), page, width, os.path.join(OUT, name + ".webp"))
        sizes[name] = size
        print(f"{name}.webp {size[0]}x{size[1]}")
    for name, pdf, page, width, box in CROPS:
        crop(os.path.join(GAL, pdf), page, width, box, os.path.join(OUT, name + ".webp"))
        print(name + ".webp")
    # the checker example: the same figure before and after the fix
    for name in ("check-before", "check-after"):
        p = os.path.join(ROOT, "docs", "src", name + ".pdf")
        if os.path.exists(p):
            render(p, 0, 1100, os.path.join(OUT, name + ".webp"))
            print(name + ".webp")
    return sizes


if __name__ == "__main__":
    main()
    sys.exit(0)
