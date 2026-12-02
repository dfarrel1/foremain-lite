# Design system

One system for documents, slides and figures. The values live in `scripts/house/tokens.py`; this page
explains them. Never type a colour or size by eye: use the role.

## Colour roles

Each colour has one job. A page uses ink and greys for almost everything and the accent for the one
thing that matters.

| Role | Hex | Job |
|---|---|---|
| `ink` | `#141B2D` | Body text, headlines |
| `quiet` | `#566072` | Captions, dates, running heads, secondary labels (6.3:1 on white) |
| `rule` | `#DCE1E8` | Hairlines, table rules, grid lines |
| `line` | `#8A93A3` | Neutral connectors and outlines in figures |
| `paper` / `panel` | `#FFFFFF` / `#F3F5F8` | Page / context fills, table header, figure frames |
| `accent` | `#2348D0` | The highlighted bar, the subject box, eyebrows, links (7.2:1 on white) |
| `accent-deep` | `#101C3D` | Dark slides, the highlighted layer |
| `accent-soft` | `#E6ECFB` | Callouts, the highlighted box, the "after" panel |
| `good` on `good-soft` | `#23663A` on `#E3F1E7` | Done, live, reached |
| `warn` on `warn-soft` | `#8A5300` on `#FBEFD9` | Late, at risk, waiting |
| `mute` / `mute-soft` | `#B9C0CB` / `#EEF0F3` | The grey bars, not built, inert |

Rules:
- One accent per page, slide or figure. At most two status colours besides it.
- Status is always written as a word too ("Late", "Done"). Colour is never the only signal.
- There is no red. Status is shown by the word, a fill and a line style (planned = dashed). Red,
  orange, yellow and purple carry fixed meanings for many readers; the system avoids them.
- Every text/background pair above passes WCAG AA (4.5:1). `tokens.TEXT_PAIRS` lists them and
  `tokens.use_palette()` re-checks them when you adopt other colours.

## Type

Three faces, bundled in `scripts/house/fonts/` and embedded in every PDF, so the document looks the same
on every machine:

| Face | Used for |
|---|---|
| Source Serif 4 (SemiBold) | The title, section headings, figure titles, big numbers |
| IBM Plex Sans | Body, tables, labels, eyebrows |
| IBM Plex Mono | Codes, file names, commands, identifiers |

PowerPoint and SVG name Georgia, Arial and Courier New as the fallback faces; every measurement takes
the wider of the two faces, so text fits either way.

| Style (document) | Size / leading (pt) | Face |
|---|---|---|
| Title | 26 / 29 | Serif SemiBold |
| Dek (the summary under the title) | 11.5 / 16 | Sans, quiet |
| Eyebrow (above the title) | 7.5, letter-spaced, capitals | Sans SemiBold, accent |
| Heading 1 | 17 / 20 | Serif SemiBold |
| Heading 2 | 12.5 / 16 | Sans SemiBold |
| Body | 10 / 14.5 | Sans |
| Table text, captions | 8.5 / 11.5 | Sans |
| Stats numbers | 22 | Serif |
| Running head | 7, letter-spaced capitals | Sans SemiBold, quiet |
| Minimum anywhere in print | 7 | (the checker fails anything smaller) |

Slides use their own steps (title 46, headline 30, body 17, minimum 10). Figures: title 13, box heading
10.5, body 9.5, labels 8.5, minimum 7 at printed size.

## Grid and spacing

- Paper: US Letter (default) or A4 (`paper: a4`). Margins 0.75 in (54 pt). Text column 504 pt on Letter.
- Running head on every page: `SHORT TITLE, PAGE n OF N, AS OF date`, with a hairline under it.
- Footer line (optional): the source or a note such as "Example figures".
- Space above a heading is about three times the space below it; headings keep with what follows.
- Figures span the column inside a light rounded frame, the caption below in quiet 8.5 pt.

## Tables

- Header row on the panel fill, SemiBold; first column SemiBold; hairline rules between rows; no
  vertical lines; no zebra stripes.
- Number columns are right-aligned automatically; a last row that starts with "Total" is bold with an
  ink rule above it.
- A cell holds a phrase, not a paragraph. More than about 12 words in a cell: move it into the text.

## Figures

All figures come from the kit (see `figures.md`): fixed positions computed from the data, text measured
before it is placed, checked for overlaps, clipping, tiny text and contrast before anything is written.
No Graphviz, Mermaid or auto-layout tools for figures that are shared.

## Adopting a provided brand

If the reader has brand colours, map them onto the roles before building anything:

```python
from house import tokens
tokens.use_palette({"accent": "#0B5A72", "accent-soft": "#E2F0F4", "accent-deep": "#0A2A35"})
```

It raises if any text pair falls below 4.5:1. Adopt for the whole document or not at all.
