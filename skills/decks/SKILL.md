---
name: decks
description: Build slide decks - a native, editable PowerPoint file plus a matching PDF - in the house style, with every slide machine-checked before it is written. Use whenever someone asks for slides, a deck, a presentation, a pitch, a briefing, a board or team update to present, or "turn this into slides". Layouts - title, statement, points, figure, chart, table, cards, big numbers, decisions, section.
---

# Decks

A good deck can be understood from its headlines alone, read in a row. Each slide makes one point, says
it in the headline, and proves it with one thing: a chart, a figure, a table, three numbers. The tools
here build the .pptx (native charts and tables, editable) and a PDF from one outline, and refuse slides
that break the rules.

## What excellent looks like (the bar)

1. **Headlines are sentences that state the point**: "Saturday sell-outs started when the market moved",
   never "Sales". At most two lines.
2. **A rhythm**: a dark title slide (with an illustration if there is a good one), a full-colour
   statement slide with the answer, evidence slides, a numbers slide, a dark decisions slide.
3. **Evidence that proves the headline**: in a chart the bars that make the point are the only coloured
   ones; tables have at most 7 rows; points are at most 5, each at most 24 words, with a bold lead.
4. **Small eyebrows** name the section ("Demand", "Money"); the footer names the deck and date.
5. **Speaker notes carry the detail** so the slide does not have to.

## Steps

1. **Write the storyline first: headlines only**, one per slide, in order. Read them aloud in a row.
   If they do not tell the whole story, fix them before anything else. `references/storyline.md`.
2. **Pick a layout per slide** from the table below. Prefer a chart, figure or numbers over points.
   Make an isometric illustration for the title slide (`references/title-art.md`, about 15 lines of
   Python); it is what makes the deck look designed.
3. **Write the outline** as JSON (start from `references/outline-example.json`) and build:
   `python3 scripts/build_deck.py outline.json -o out/deck`
   It checks every slide (headline length, text under 10 pt, overlaps, text past the footer line,
   contrast, too many points or rows) and refuses to write anything until all pass. Fix the content
   it names; never shrink type to make something fit.
4. **Look at `out/deck-sheet.png`** (every slide on one image; `--pngs` for one image per slide) against
   `references/checklist.md`. Fix, rebuild, look again.
5. **Deliver both files**: `deck.pptx` (editable; charts and tables are native PowerPoint objects) and
   `deck.pdf` (fonts embedded, looks identical everywhere).

| Layout | Use for | Key fields |
|---|---|---|
| `title` | Opening; dark | title, eyebrow, subtitle, figure, date |
| `statement` | The answer or a section's point, on full accent | text, eyebrow, sub |
| `chart` | A trend or comparison that proves the headline | labels, series, kind (bar/line), highlight, source |
| `figure` | A process, plan, structure or illustration | figure, caption, side |
| `points` | Up to 5 reasons or steps ("Lead: detail") | points, figure (optional, right) |
| `table` | Up to 7 rows to compare | columns, rows, highlight_row, note |
| `cards` | 2 to 4 peers side by side | cards: [head, body, tag] |
| `numbers` | 2 to 4 numbers that carry the message | items: [number, label] |
| `decisions` | What you need from the room; dark | items, contact |
| `section` | A divider in a long deck | title |

Full fields and examples: `references/layouts.md`. Figures come from the kit in `scripts/house/`
(process, layers, before/after, timelines, isometric illustrations); in the outline write
`{"pattern": "process", "steps": [...]}` or save a figure and use `{"scene": "file.scene.json"}`.

If an import fails: `pip install reportlab python-pptx pymupdf pillow`.
