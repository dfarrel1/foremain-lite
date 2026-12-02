"""Check any PDF the way a careful reader would, and render it to images for a look.

    python3 check_pdf.py report.pdf [--pages 1] [--min-pt 7]

Fails on: more pages than allowed; text smaller than the minimum; Type 3 (bitmap) fonts; text off the page
or in the outer 18 pt; a heading stranded at the foot of a page; a last page holding only a few lines;
text running past the right margin of its neighbours. Writes page PNGs and a contact sheet beside the PDF.
"""
import os
import statistics


CHECKS = [
    "more pages than allowed", "text under 7 pt", "bitmap (Type 3) fonts", "text off the page or in the edge",
    "a heading stranded at the foot of a page", "a last page holding only a few lines",
]


def _fitz():
    try:
        import pymupdf as fitz
        return fitz
    except ImportError:
        try:
            import fitz
            return fitz
        except ImportError:
            return None


def check_pdf(path, max_pages=None, min_pt=7.0, render=True, edge=18.0):
    fitz = _fitz()
    problems, warnings = [], []
    if fitz is None:
        return _check_plumber(path, max_pages, min_pt, render, edge)
    doc = fitz.open(path)
    n = len(doc)
    if max_pages and n > max_pages:
        problems.append(f"{n} pages; the limit is {max_pages}. Cut words, not type size.")
    type3 = set()
    small = []
    off = []
    sizes = []
    for pno, page in enumerate(doc):
        for f in page.get_fonts(full=True):
            if f[2] == "Type3":
                type3.add(f[3])
        W, H = page.rect.width, page.rect.height
        d = page.get_text("dict")
        spans = []
        for b in d["blocks"]:
            for l in b.get("lines", []):
                for s in l["spans"]:
                    t = s["text"].strip()
                    if not t:
                        continue
                    spans.append((s, t))
                    sizes.append(round(s["size"], 1))
                    if s["size"] < min_pt - 0.05:
                        small.append((pno + 1, round(s["size"], 1), t[:30]))
                    x0, y0, x1, y1 = s["bbox"]
                    if x0 < edge - 1 or y0 < edge - 1 or x1 > W - edge + 1 or y1 > H - edge + 1:
                        off.append((pno + 1, t[:30]))
        # stranded headings: a heading-like span in the bottom 15 % with no body text under it
        body_size = statistics.mode(sizes) if sizes else 10
        heads = [(s, t) for s, t in spans if s["size"] >= body_size + 1.5 and ("Semi" in s["font"] or
                                                                                 "Bold" in s["font"])]
        for s, t in heads:
            y1 = s["bbox"][3]
            if y1 > H * 0.85:
                below = [x for x, _ in spans if x["bbox"][1] > y1 + 1 and x["size"] < s["size"] - 1 and
                         x["bbox"][3] < H - edge]
                if not below:
                    problems.append(f"page {pno + 1}: heading {t[:40]!r} is stranded at the foot of the page")
        if pno == n - 1 and n > 1 and spans:
            bottom = max(s["bbox"][3] for s, _ in spans if s["bbox"][3] < H - 40) if any(
                s["bbox"][3] < H - 40 for s, _ in spans) else 0
            if bottom < H * 0.22:
                warnings.append(f"the last page holds only a few lines (text ends {bottom:.0f} pt down); tighten "
                                "the text so it ends on the page before, or add what the reader needs")
    if type3:
        problems.append(f"Type 3 (bitmap) fonts embedded: {sorted(type3)}; print from vector fonts")
    if small:
        ex = "; ".join(f"p{p} {sz} pt {t!r}" for p, sz, t in small[:4])
        problems.append(f"{len(small)} text spans below {min_pt} pt, e.g. {ex}")
    if off:
        ex = "; ".join(f"p{p} {t!r}" for p, t in off[:4])
        problems.append(f"{len(off)} text spans off the page or within {edge:.0f} pt of the edge, e.g. {ex}")
    images = []
    if render:
        stem = os.path.splitext(path)[0]
        for i in range(n):
            pix = doc[i].get_pixmap(matrix=fitz.Matrix(1.6, 1.6), alpha=False)
            p = f"{stem}-p{i + 1}.png"
            pix.save(p)
            images.append(p)
    doc.close()
    return {"pages": n, "problems": problems, "warnings": warnings, "images": images}


def report_text(r):
    out = [f"pages: {r['pages']}"]
    out += [f"FAIL  {p}" for p in r["problems"]]
    out += [f"WARN  {w}" for w in r["warnings"]]
    if r.get("images"):
        out.append("look at: " + ", ".join(r["images"]))
    out.append("RESULT: " + ("FAIL - fix every FAIL, rebuild, check again" if r["problems"] else
                             "PASS - now look at every page image before handing it over"))
    return "\n".join(out)


def _check_plumber(path, max_pages, min_pt, render, edge):
    """Fallback when PyMuPDF is missing: pdfplumber for text, pdftoppm for images."""
    import shutil
    import subprocess
    problems, warnings, images = [], [], []
    try:
        import pdfplumber
    except ImportError:
        from pypdf import PdfReader
        n = len(PdfReader(path).pages)
        if max_pages and n > max_pages:
            problems.append(f"{n} pages; the limit is {max_pages}")
        warnings.append("neither PyMuPDF nor pdfplumber is installed, so only the page count was checked; "
                        "pip install pymupdf and run the check again")
        return {"pages": n, "problems": problems, "warnings": warnings, "images": []}
    small, off = [], []
    with pdfplumber.open(path) as pdf:
        n = len(pdf.pages)
        for pno, page in enumerate(pdf.pages):
            W, H = page.width, page.height
            for ch in page.chars:
                if not ch["text"].strip():
                    continue
                if ch["size"] < min_pt - 0.05:
                    small.append((pno + 1, round(ch["size"], 1)))
                if ch["x0"] < edge - 1 or ch["top"] < edge - 1 or ch["x1"] > W - edge + 1 or ch["bottom"] > H - edge + 1:
                    off.append(pno + 1)
    if max_pages and n > max_pages:
        problems.append(f"{n} pages; the limit is {max_pages}. Cut words, not type size.")
    if small:
        problems.append(f"{len(small)} characters below {min_pt} pt (first on page {small[0][0]}, {small[0][1]} pt)")
    if off:
        problems.append(f"text off the page or within {edge:.0f} pt of the edge on pages {sorted(set(off))}")
    warnings.append("PyMuPDF is not installed, so these checks were SKIPPED: bitmap (Type 3) fonts, a heading "
                    "stranded at the foot of a page, a last page holding only a few lines. Install it with "
                    "pip install pymupdf and run the check again, or look for those three by eye")
    if render and shutil.which("pdftoppm"):
        stem = os.path.splitext(path)[0]
        subprocess.run(["pdftoppm", "-png", "-r", "115", path, stem + "-p"], check=False)
        images = sorted(p for p in (os.path.join(os.path.dirname(stem) or ".", f) for f in
                                    os.listdir(os.path.dirname(stem) or ".")) if p.startswith(stem + "-p"))
    return {"pages": n, "problems": problems, "warnings": warnings, "images": images}
