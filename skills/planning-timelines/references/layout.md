# Layout measurements

All values are SVG units. Draw on a `viewBox` of the target width; the figure scales as a whole.

| Target | viewBox width | Height budget |
|---|---|---|
| Inside a document page | 1000 | up to 420 |
| One-pager (a third of the page) | 1000 | up to 340 |
| A 16:9 slide | 1600 | 900 (leave the top 150 for the slide title if the figure is the whole slide) |

| Item | Value |
|---|---|
| Outer margin | 24 |
| Title | 22 bold, Ink, at y = 36 (or leave out when the document already titles the figure) |
| Axis and grid labels | 14, Quiet |
| Item labels | 15 bold for names, 13 Quiet for sub-lines |
| Minimum text size | 13 at width 1000. Smaller text becomes unreadable once the figure is placed |
| Clearance | 8 between any text and any edge or line |
| Bar height / lane height | 24 / 44 |
| Gap between label rows | 6 |

## Computing positions from dates

```
x(date) = left + (date - start) / (end - start) * (right - left)
```

Pick `start` and `end` a little outside the first and last dates, so no marker sits on the edge.
Snap the grid to whole months (or weeks for short plans).

## Text width

Estimate a label's width before placing it: about 0.55 x font size per character for Arial regular,
0.6 x for bold. If a label does not fit with 8 units to spare, shorten it, move it outside the bar, or
alternate it above and below. Never shrink the text below the minimum.

## SVG rules

- Fonts: `font-family="Arial, Helvetica, sans-serif"`.
- Colors from the design system only.
- Arrowheads as small filled triangle paths, the tip exactly on the target edge.
- A white (Paper) rectangle behind everything, so the figure works on any background.
- Give the `<svg>` a `role="img"` and an `aria-label` with the alt text.
