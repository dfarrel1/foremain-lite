---
name: visualization
description: Choose the right picture for a set of numbers and draw an honest, readable, checked chart - bar or line charts with the finding as the title, one highlight colour, direct labels instead of legends, and a source line. Use whenever someone asks for a chart, graph, plot, "visualize this data", "what is the best way to show these numbers", a chart for a slide or report, or says a chart is cluttered or misleading.
---

# Visualization

Most charts fail in the same few ways: a label for a title, a rainbow of colours, a legend to decode,
an axis that does not start at zero, numbers without units or source. The tool here draws bar and line
charts that avoid all of them by construction and checks every label before writing the file.

## What excellent looks like (the bar)

1. **The title states the finding**: "Sign-ups doubled after the open day", never "Sign-ups by month".
2. **One highlight**: the bars or the line that prove the title are in the accent colour; the rest grey.
3. **Direct labels**: values on the bars, series names at the line ends; no legend to decode.
4. **Honest scales**: bars start at zero; ticks are round numbers; illustrative data says so.
5. **A source line** under every chart that shows data, with its date.

## Steps

1. **Decide what the reader should see**, as one sentence: that becomes the title. If there is no
   finding yet, look at the data first; if there is none, a table may serve better than a chart.
2. **Pick the form** from the question (`references/choose.md`): comparison of categories -> bar (it
   turns horizontal by itself for long labels); change over time -> line; two to four headline numbers
   -> big numbers; parts of a whole -> a bar of shares (no pie charts beyond two parts).
3. **Put the data in a CSV** (first column the categories or dates, one column per series) and run:

   `python3 scripts/make_chart.py data.csv --kind bar --title "<finding>" --alt "<whole message with
   numbers>" --highlight Apr,May,Jun --annotate "Apr=Open day" --source "Source: ... (date)" -o out/chart`

   For a line chart, mark a moment with `--event "Apr=New oven"`. It writes PNG, SVG, PDF and
   `.scene.json` (documents and decks draw that as vectors).
4. **Look at the PNG** against `references/critique.md`. Fix and run again.

For slides, the `decks` skill makes the same chart as a native PowerPoint chart. In Python:
`from house import figures as F; F.bar_chart(...)`, `F.line_chart(...)`, `F.big_numbers(...)`
(arguments in `references/charts.md`). If an import fails: `pip install reportlab pymupdf pillow`.
