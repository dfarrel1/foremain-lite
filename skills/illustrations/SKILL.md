---
name: illustrations
description: Draw diagrams, process figures, structure pictures, before-and-after figures and isometric illustrations at exact, computed positions, checked by machine for overlaps, clipped or tiny labels and contrast, then looked at. Use whenever someone asks for a diagram, illustration, figure, schematic, flow, process picture, "how it works" picture, architecture or layout drawing, an isometric or 3-D looking illustration, or to "add a picture" to a document, slide or page; and when an existing figure looks wrong.
---

# Illustrations

Figures here are built by code from a small kit (`scripts/house/`): every box takes the size its text
needs, every arrow ends on an edge, every label is measured before it is placed, and `save()` refuses to
write a figure with overlapping text, text across a box edge, a line through a label, text off the canvas,
text under 7 pt or low contrast. Then you look at the PNG. That combination is what makes figures come
out clean every time.

## What excellent looks like (the bar)

1. **The title states the finding**: "Every tool is checked before it is lent, and again when it comes
   back", never "Tool process". If it needs "and" for two ideas, make two figures.
2. **One idea, few things, large**: at most about 8 boxes or 6 labelled objects. Show a few and let a
   label say how many they stand for.
3. **Meaning before ornament**: shape, colour and line style each mean one thing (`references/grammar.md`);
   one accent for the subject; planned things dashed; status written as a word.
4. **Words on the thing**: labels sit on or beside what they name, five words or fewer; detail goes in a
   quiet sub-line or the caption. No legend where a direct label fits.
5. **Isometric when the reader asks "what does it look like"**: true 30-degree projection, three-tone
   faces, plain volumes, accent on the subject only, labels on leader lines (`references/iso.md`).

## Steps

1. **Write the title (the finding) and the alt text** (the whole message in one sentence) first.
2. **Pick the form** from the question the reader is asking:

| The reader asks | Start from |
|---|---|
| In what order? | `figures.process` |
| What sits on what? | `figures.layers` |
| One thing feeds several? | `figures.fan_out` |
| What changed? | `figures.before_after` |
| Which option wins, on what? | `figures.matrix` |
| How does it scale? | `figures.hub_vs_mesh` |
| What does it look like, where is what? | `iso.Iso` isometric illustration |
| Anything else | `scene.Scene` primitives: `box`, `row`, `column`, `connect`, `elbow`, `text`, `note` |

3. **Start from the pattern, then extend** it with Scene primitives if needed. Calls and arguments:
   `references/patterns.md`; primitives: `references/scene-api.md`; a worked script:
   `references/example_figures.py`.
4. **`s.save("out/name")`** writes `name.png`, `.svg`, `.pdf` and `.scene.json` only if every check
   passes; otherwise it raises `FigureCheckError` listing each problem with its position. Fix the
   cause (wider box, shorter label, move the label off the object); never pass `strict=False` to ship.
5. **Look at the PNG** against `references/checklist.md`: balance, empty areas, what the eye lands on
   first. Fix and save again. Deliver PNG for documents and chat, SVG for web pages, PDF for print.

Width is in points: 504 fits a Letter page column, 840 a slide. If an import fails:
`pip install reportlab pymupdf pillow`.
