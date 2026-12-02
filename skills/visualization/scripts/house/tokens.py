"""House design tokens: colours, type, measurement.

Every colour in every output is one of the roles below. Every piece of text is measured with
`measure()` before it is placed. Units are points (1/72 inch) everywhere: a 16:9 slide is 960 x 540,
the text column of a US Letter page with 0.75 in margins is 504 wide.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FONT_DIR = os.path.join(HERE, "fonts")

# ------------------------------------------------------------------ colour roles (light, print-safe)
C = {
    "ink": "#141B2D",         # body text, headlines
    "quiet": "#566072",       # secondary text, captions, running heads
    "faint": "#8A93A3",       # axis labels on panels only (large or decorative)
    "rule": "#DCE1E8",        # hairlines, table rules, grid
    "line": "#8A93A3",        # neutral connectors, outlines
    "paper": "#FFFFFF",
    "panel": "#F3F5F8",       # context fills, table header, figure panels
    "accent": "#2348D0",      # the one thing that matters; links; eyebrows
    "accent-deep": "#101C3D", # dark slides, title page band
    "accent-soft": "#E6ECFB", # callouts, the highlighted box
    "accent-mid": "#5D7FEA",  # iso top faces, second-tier accent marks
    "on-accent": "#FFFFFF",
    "good": "#23663A",        # done, live, reached
    "good-soft": "#E3F1E7",
    "warn": "#8A5300",        # attention, waiting, at risk (text-safe amber-brown)
    "warn-soft": "#FBEFD9",
    "mute": "#B9C0CB",        # not built, inert, the grey bars
    "mute-soft": "#EEF0F3",
    # isometric faces (illustrations only)
    "iso-top": "#FFFFFF", "iso-left": "#E4E8EF", "iso-right": "#C8CFDB", "iso-edge": "#7C8596",
    "accent-dark": "#18339B", "plate": "#F1F3F7", "plate-side": "#DCE1E9", "plate-front": "#CDD4DF",
}

# Tones a box can take: (fill, outline, text)
TONES = {
    "plain": ("paper", "line", "ink"),
    "accent": ("accent-soft", "accent", "ink"),
    "solid": ("accent", "accent", "on-accent"),
    "deep": ("accent-deep", "accent-deep", "on-accent"),
    "good": ("good-soft", "good", "ink"),
    "warn": ("warn-soft", "warn", "ink"),
    "mute": ("mute-soft", "mute", "quiet"),
    "panel": ("panel", "panel", "ink"),
    "planned": ("paper", "line", "quiet"),   # drawn dashed
}

# ------------------------------------------------------------------ type
FAMILIES = {
    # family -> weight -> (registered name, file)
    "sans": {
        "regular": ("HouseSans", "IBMPlexSans-Regular.ttf"),
        "semibold": ("HouseSans-SemiBold", "IBMPlexSans-SemiBold.ttf"),
        "bold": ("HouseSans-Bold", "IBMPlexSans-Bold.ttf"),
        "italic": ("HouseSans-Italic", "IBMPlexSans-Italic.ttf"),
    },
    "serif": {
        "regular": ("HouseSerif", "SourceSerif4-Regular.ttf"),
        "semibold": ("HouseSerif-SemiBold", "SourceSerif4-Semibold.ttf"),
        "bold": ("HouseSerif-SemiBold", "SourceSerif4-Semibold.ttf"),
        "italic": ("HouseSerif-Italic", "SourceSerif4-It.ttf"),
    },
    "mono": {
        "regular": ("HouseMono", "IBMPlexMono-Regular.ttf"),
        "semibold": ("HouseMono", "IBMPlexMono-Regular.ttf"),
        "bold": ("HouseMono", "IBMPlexMono-Regular.ttf"),
        "italic": ("HouseMono", "IBMPlexMono-Regular.ttf"),
    },
}

# Names written into SVG and PPTX, where the reader's machine supplies the font.
CSS_STACK = {
    "sans": "'IBM Plex Sans', 'Helvetica Neue', Helvetica, Arial, sans-serif",
    "serif": "'Source Serif 4', Georgia, 'Times New Roman', serif",
    "mono": "'IBM Plex Mono', Menlo, Consolas, monospace",
}
OFFICE_FACE = {"sans": "Arial", "serif": "Georgia", "mono": "Courier New"}

# Type scale (points). Print documents and slides each have their own steps.
SCALE_DOC = {"title": 26, "h1": 17, "h2": 12.5, "h3": 10.5, "body": 10, "small": 8.5,
             "caption": 8.5, "eyebrow": 7.5, "stat": 22, "runhead": 7}
SCALE_SLIDE = {"title": 46, "headline": 30, "statement": 34, "body": 17, "small": 13,
               "eyebrow": 10, "footer": 10, "number": 54, "caption": 12}
SCALE_FIG = {"title": 13, "head": 10.5, "body": 9.5, "label": 8.5, "small": 7.5, "numeral": 20}

MIN_PRINT_PT = 7.0     # nothing printed smaller
MIN_SLIDE_PT = 10.0    # nothing on a slide smaller

_registered = False
_office = None


def register_fonts():
    """Register the bundled fonts with ReportLab (idempotent)."""
    global _registered
    if _registered:
        return
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont
    seen = set()
    for fam in FAMILIES.values():
        for name, fn in fam.values():
            if name in seen:
                continue
            seen.add(name)
            pdfmetrics.registerFont(TTFont(name, os.path.join(FONT_DIR, fn)))
    from reportlab.lib.fonts import addMapping
    addMapping("HouseSans", 0, 0, "HouseSans")
    addMapping("HouseSans", 1, 0, "HouseSans-Bold")
    addMapping("HouseSans", 0, 1, "HouseSans-Italic")
    addMapping("HouseSans", 1, 1, "HouseSans-Bold")
    addMapping("HouseSerif", 0, 0, "HouseSerif")
    addMapping("HouseSerif", 1, 0, "HouseSerif-SemiBold")
    addMapping("HouseSerif", 0, 1, "HouseSerif-Italic")
    addMapping("HouseSerif", 1, 1, "HouseSerif-SemiBold")
    _registered = True


def font_name(family="sans", weight="regular"):
    register_fonts()
    return FAMILIES[family][weight][0]


def _office_widths():
    global _office
    if _office is None:
        with open(os.path.join(HERE, "metrics-office.json"), encoding="utf-8") as f:
            _office = json.load(f)
    return _office


def measure(text, size, family="sans", weight="regular", tracking=0.0, office=True):
    """Width of `text` in points. With office=True (default) it is the wider of the bundled font and
    the Office face that PPTX and SVG fall back to, so text fits in every place it is shown."""
    from reportlab.pdfbase import pdfmetrics
    w = pdfmetrics.stringWidth(text, font_name(family, weight), size)
    if office and family in ("sans", "serif"):
        key = {"sans": "arial", "serif": "georgia"}[family]
        if weight in ("bold", "semibold"):
            key += "-bold"
        tab = _office_widths()[key]
        d = tab["_default"]
        w2 = sum(tab.get(ch, d) for ch in text) * size / 1000.0
        w = max(w, w2)
    return w + tracking * size * max(len(text) - 1, 0)


def wrap(text, size, width, family="sans", weight="regular", balance=True):
    """Split text into lines no wider than `width`. Never breaks inside a word; a word wider than the
    width is returned on its own line (the caller's check then fails). balance=True evens line lengths."""
    words = text.split()
    if not words:
        return [""]

    def greedy(limit):
        lines, cur = [], ""
        for w in words:
            t = (cur + " " + w).strip()
            if cur and measure(t, size, family, weight) > limit:
                lines.append(cur)
                cur = w
            else:
                cur = t
        lines.append(cur)
        return lines

    lines = greedy(width)
    if balance and len(lines) > 1:
        lo, hi = width * 0.5, width
        best = lines
        for _ in range(12):
            mid = (lo + hi) / 2
            cand = greedy(mid)
            if len(cand) <= len(lines):
                best, hi = cand, mid
            else:
                lo = mid
        lines = best
    return lines


def hex_rgb(h):
    h = C.get(h, h).lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))


def color(role):
    """Resolve a role name (or a literal #hex, for a provided design system) to #RRGGBB."""
    if role in C:
        return C[role]
    if isinstance(role, str) and role.startswith("#") and len(role) == 7:
        return role
    raise KeyError(f"unknown colour role {role!r}; use one of {sorted(C)}")


def luminance(h):
    def ch(c):
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = hex_rgb(color(h))
    return 0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)


def contrast(fg, bg):
    a, b = luminance(fg), luminance(bg)
    hi, lo = max(a, b), min(a, b)
    return (hi + 0.05) / (lo + 0.05)


def use_palette(overrides):
    """Adopt a provided design system: map its colours onto the roles, e.g. {"accent": "#0B5A72"}.
    Checks the pairs that carry text and raises if any falls below 4.5:1."""
    for k, v in overrides.items():
        if k not in C:
            raise KeyError(f"unknown role {k!r}")
        C[k] = v
    bad = [(f, b, round(contrast(f, b), 2)) for f, b in TEXT_PAIRS if contrast(f, b) < 4.5]
    if bad:
        raise ValueError(f"palette fails contrast (need 4.5:1): {bad}")


TEXT_PAIRS = [("ink", "paper"), ("quiet", "paper"), ("ink", "panel"), ("quiet", "panel"),
              ("accent", "paper"), ("ink", "accent-soft"), ("on-accent", "accent"),
              ("on-accent", "accent-deep"), ("good", "paper"), ("good", "good-soft"), ("ink", "good-soft"),
              ("warn", "paper"), ("warn", "warn-soft"), ("ink", "warn-soft"), ("quiet", "mute-soft"),
              ("accent", "accent-soft")]
