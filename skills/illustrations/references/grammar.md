# Figure grammar

The same kind of thing is always drawn the same way.

## Shapes

| Thing | Drawn as | Call |
|---|---|---|
| A step, system, place, document | rectangle, radius 6 | `s.box(..., shape="service")` |
| A person, team, organisation | pill | `s.box(..., shape="person")` |
| The subject of the figure | accent-soft fill, accent outline | `tone="accent"` |
| Planned, not built yet | dashed outline | `tone="planned"` |
| Done / live / reached | green-soft fill, green outline | `tone="good"` |
| Late / waiting / at risk | amber-soft fill, amber outline | `tone="warn"` |
| Not built, inert | grey | `tone="mute"` |
| A step number | accent disc | `badge=n` or `s.disc(cx, cy, n)` |
| A boundary, a site | panel rectangle behind its contents, label top-left | `s.rect(..., fill="panel")` + `s.eyebrow(...)` |

## Lines

| Meaning | Style | `kind` |
|---|---|---|
| The main flow | accent, 1.8 | `flow` |
| A neutral relation or sequence | grey, 1.1 | `neutral` |
| Control, a request, a dependency | grey dashed | `control` |
| Optional | green dotted | `optional` |
| A link that is down | its line plus `s.cross(x, y)` and a label | |

Arrowheads are filled triangles whose tip lands exactly on the target edge. An arrow shorter than 14 pt
is refused (it does not read as an arrow).

## Colour

- One accent per figure, on the subject. Everything else ink, grey and white.
- At most two status tones besides plain. Status is written as a word as well as coloured.
- No red, orange, yellow or purple: their meanings vary by reader and field. Show "bad" with the
  amber tone, a cross mark and a word.

## Labels

- Five words or fewer on a box heading; detail in the body line or the caption.
- Inside a box: heading first, then the quiet body line. Left-aligned in rows of peers.
- On an arrow: above a horizontal one, right of a vertical one.
- Over a drawing: on a leader line, with a halo (`halo=True`), never across a drawn object.
- Under the figure: a quiet note for the date or the meaning of the highlight (`s.note`).

## Size

- Canvas widths: 504 (page column), 840 (slide), 960 (full slide). Heights follow the content: call
  `s.fit()` or use a pattern (they fit themselves).
- Type at printed size: title 13, box heading 10.5, body 9.5, labels 8.5, minimum 7.
- Fewer, larger things. Six boxes in a row is the most a page column holds with readable labels.
