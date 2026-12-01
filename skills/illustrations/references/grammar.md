# Figure grammar

The same kind of thing is always drawn the same way.

## Canvas and type (SVG units)

| Item | Value |
|---|---|
| viewBox width | 1000 for a page, 1600 for a 16:9 slide |
| Height | slim up to 320, standard up to 420, tall up to 520 (page width 1000) |
| Outer margin | 24 |
| Gap between boxes | 32 (at least 40 when an arrow runs between them, so the arrow is visible) |
| Box padding | 18 left and right, 14 top and bottom |
| Clearance | 8 between text and any edge or line |
| Title | 22 bold (leave out if the document titles the figure) |
| Box heading | 17 bold |
| Box sub-line | 14, Quiet |
| Labels on arrows | 14 |
| Minimum text | 13 |
| Font | `font-family="Arial, Helvetica, sans-serif"` |

Estimate text width before placing it: about 0.55 x font size per character (0.6 x for bold). Make each box
as tall as its text needs. Give boxes in one row the same height.

## Shapes

| Thing | Drawn as |
|---|---|
| A step, system, tool or object | Rectangle, corner radius 8 |
| A person, team or organization | Rectangle, corner radius 22 (pill-like) |
| A boundary: a place, a group, a building | Larger rectangle, radius 12, Panel fill, label top-left inside |
| A step number | Accent circle, radius 13, white bold number |
| Something planned or not decided | Dashed outline (6 on, 5 off) |
| The shared base everything sits on | Full-width band |

## Lines

| Meaning | Style |
|---|---|
| The main flow | Accent, 2.5 wide, with arrowhead |
| A neutral connection or sequence | Line grey, 1.5 wide |
| Optional or occasional | Line grey, dotted |
| A link that is broken | The line with a small cross drawn over it, and a label saying so |

Arrowheads are small filled triangles drawn as paths, with the tip exactly on the edge of the target box.
Labels on a horizontal arrow sit above it, 8 units clear; on a vertical arrow, to its right.

## Color

| Fill / outline | Means |
|---|---|
| White fill, Line outline | An ordinary step or part |
| Accent-soft fill, Accent outline | The thing the figure is about (one per figure) |
| Good fill and text | Done, working, the good end state |
| Attention fill and text | Needs attention, waiting |
| Inactive fill | Not used, not built, out of scope |
| Panel fill | Background context or a boundary |

Never more than two colors besides plain. Red only for a real problem, never decoration. If the audience's
field reads red as danger or hostile, show status with grey shades and line patterns instead.

## Labels

- Name things with real words the reader knows: "Sorting table", not "Stage B".
- Left-align text inside boxes in a row; center only a single box or a column of equal boxes.
- Never break a word or a name across lines.
- A quiet note under the figure for dates or sources: "As of March 2026" when it shows status.
