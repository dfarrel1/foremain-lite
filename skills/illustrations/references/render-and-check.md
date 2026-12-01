# Render and check

Most problems in a figure are only visible when you look at the rendered image. Looking is part of making
the figure, not an extra.

## Render

Turn the SVG into a PNG at twice its size, with whatever is available:

- Python: `pip install cairosvg`, then `cairosvg.svg2png(url="fig.svg", write_to="fig.png", scale=2)`.
- Command line: `rsvg-convert -z 2 fig.svg -o fig.png`, or a headless browser screenshot.
- If nothing can render, show the SVG as an artifact or open it in a browser, and look at it there.

Then open the PNG and look at it at the size it will appear: about 16 cm wide for a page, full screen for
a slide.

## Look for these, one at a time

| Defect | Look for | Fix |
|---|---|---|
| Overlap | text touching or crossing a line, a box edge or other text | move or resize using the grid; do not nudge by eye |
| Clipped text | a label cut off at a box edge or the canvas edge | widen the box or shorten the label |
| Tiny text | anything you have to squint at | make it larger, or show fewer things |
| Empty space | a big blank area, a box much bigger than its text | tighten the grid |
| Crowding | many small repeated items | show fewer, larger, with a label saying what they stand for |
| Prose in the drawing | sentences inside boxes or on arrows | move detail to the caption |
| Unclear labels | numbers without units, "it", "this", internal codes | say what it is |
| Orphans | one word alone on a line | shorten or rebalance |
| Color drift | two accent colors, red for decoration, status shown only by color | one accent; status word |
| Arrow errors | arrowhead floating short of or inside its target | put the tip on the edge |
| Wrong meaning | a box inside a box that is not really part of it | redraw the containment |

## Repeat

Fix every defect in the SVG, render again, and look again. Stop only when a full pass finds nothing.
