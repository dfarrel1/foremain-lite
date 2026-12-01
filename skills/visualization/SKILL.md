---
name: visualization
description: Choose the right picture for a message and make honest, readable charts and figures in the house style. Use whenever someone asks for a chart, graph, plot, visual, infographic, comparison graphic, or "what is the best way to show this", or when a figure in a document looks wrong (overlaps, clipped or tiny text, a misleading scale, too many colors).
---

# Visualization

Choose the form from the question the reader is asking, state the finding as the title, draw it in the
house style, then render it and look at it until nothing is wrong.

## 1. State the finding first

Before drawing, write two sentences:
1. **The title, as the finding**: "Visits doubled after the newsletter started", never "Visits by month".
2. **The alt text**: the whole message in one sentence with its key numbers.

If you cannot write them, you do not yet know what the figure is for.

## 2. Pick the form

| The reader asks | Use | Skill |
|---|---|---|
| How much? Which is bigger? | Bar chart, sorted, starting at zero | this one |
| What is the trend? | Line chart, labeled directly at the line ends | this one |
| How do several things compare over time? | Small multiples: several small charts on one shared scale | this one |
| What share of the whole? | A single stacked bar or a simple table. Pie only for 2 or 3 parts | this one |
| Which option, on what? | A table | `document-style` |
| When? What happens next? | Timeline or plan | `planning-timelines` |
| In what order? What is inside what? | Diagram | `illustrations` |

More detail: `references/charts.md`.

## 3. Draw it without distortion

- Bars start at zero. Axes are labeled with units.
- Label lines and bars directly; avoid legends.
- Four series or fewer per chart. More becomes small multiples.
- Numbers come from the data. Give the source and date in a quiet line under the chart.
- One accent color for the series that carries the finding; the rest in grey.
- No 3-D, no shadows, no double axes, no decoration.

Charts may be drawn with a library (matplotlib in Python is fine) as long as the result follows the house
colors and type in `references/style.md`. Diagrams are drawn by hand (`illustrations` skill).

## 4. Look, fix, repeat

Render the figure to PNG at the size it will be used and look at it. Go through
`references/critique.md`, fix what is wrong, render again. Stop only when a full look finds nothing.
