# Layouts

All coordinates are points on a 960 x 540 slide (13.33 x 7.5 in). Python use:

```python
import sys; sys.path.insert(0, "/absolute/path/to/this/skill/scripts")   # an absolute path
from house.deck import Deck
d = Deck(footer="Corner Bakery - board meeting, 12 March 2026")
d.title(...); d.chart(...); ...
d.save("out/deck")         # raises DeckCheckError listing every problem; nothing written until clean
```

| Method / JSON layout | Fields | Notes |
|---|---|---|
| `title` | `title`, `eyebrow`, `subtitle`, `figure`, `date`, `notes` | Dark. Title up to 3 lines. A figure sits on the right (an isometric illustration reads best) |
| `statement` | `text`, `eyebrow`, `sub` | Full accent. Up to 4 lines of serif |
| `section` | `title`, `eyebrow` | Panel grey divider |
| `points` | `headline`, `points`, `eyebrow`, `figure`, `note` | Up to 5 points; "Lead: detail" bolds the lead; with a figure, points take the left third |
| `figure` | `headline`, `figure`, `eyebrow`, `caption`, `side` | The figure is scaled to fill the slide (up to 2.2x). `side`: [[lead, text], ...] in a right panel |
| `chart` | `headline`, `labels`, `series`, `kind`, `highlight`, `unit`, `source`, `annotate` | Native PowerPoint chart. bar: one series, highlight = bar indices; line: up to 5 series, highlight = a series name |
| `table` | `headline`, `columns`, `rows`, `note`, `highlight_row` | Native table. Up to 7 rows. Numbers right-aligned; a last row starting "Total" is bold with a rule above. `highlight_row`: one 0-based index into `rows` |
| `cards` | `headline`, `cards`, `eyebrow`, `note` | 2 to 4 cards: [head, body] or [head, body, tag] (tag in mono, accent) |
| `numbers` | `headline`, `items`, `eyebrow`, `note`, `dark` | 2 to 4 [number, label] on top rules |
| `decisions` | `headline`, `items`, `eyebrow`, `contact` | Dark. Numbered rows; contact at the foot in mono |
| `closing` | `headline`, `items`, `line`, `link` | Numbers plus a closing line and a link |

Every layout takes `notes` (speaker notes, any length).

Status words used by timeline figures: `done`, `active` (in progress), `planned`, `late`, `blocked`.
Milestones take `done` or `planned`. Status always comes from the person; never guess it.

Empty space: a slide with little content (two cards, a three-row table, a short figure) is placed a
third of the way down by the builder. If a slide still looks empty, it may not need to be its own slide:
merge it with its neighbour, or give it a figure.

Paths in the outline (`{"scene": "title-art.scene.json"}`) are relative to the outline file.
Units: `unit: "$"` prints $640; a word unit such as `"kg"` prints 1,110 kg.

## Figures on slides

A figure built for a page (width 504) is scaled up to fit; its text grows with it, so a 7.5 pt label
becomes about 12 pt. Its own title is dropped on a slide (the headline replaces it). Good figure choices:

- process line for a plan or a flow; `layers` for what sits on what; `before_after` for a change;
- `TL.gantt` / `TL.swimlane` / `TL.milestones` / `TL.roadmap` for time;
- an isometric illustration (`house.iso`) for the title slide or "what it looks like".
