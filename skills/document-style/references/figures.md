# Figures for documents

The kit in `scripts/house/` draws figures at fixed, computed positions and checks them before writing.
Run Python from the skill's `scripts/` folder (or add it to `sys.path`).

```python
import sys; sys.path.insert(0, "/absolute/path/to/this/skill/scripts")   # an absolute path
from house import figures as F, timeline as TL
from house.scene import Scene
from house.iso import Iso

s = F.bar_chart("Saturday sales rose by half after the market moved",
                alt="Loaves sold on the busiest Saturday rose from 410 in October to 640 in March.",
                labels=["Oct", "Nov", "Dec", "Jan", "Feb", "Mar"], values=[410, 420, 455, 530, 590, 640],
                highlight=[3, 4, 5], source="Source: till records (example data).")
s.save("signups")      # signups.png + .pdf + .svg + .scene.json; then ![caption](signups.png)
```

| The reader asks | Call |
|---|---|
| In what order? | `F.process(title, alt, steps=[{"head", "body", "tone"}])` |
| What sits on what? | `F.layers(title, alt, items=[{"name", "detail", "tag"}], highlight=[i])` |
| One feeds many? | `F.fan_out(title, alt, source={...}, targets=[{...}])` |
| What changed? | `F.before_after(title, alt, before={"title", "steps", "count"}, after={...})` |
| Which option wins? | `F.matrix(title, alt, columns, rows=[(criterion, ["yes", "no", "part"])], highlight_col=i)` |
| How does it scale? | `F.hub_vs_mesh(title, alt, n=10)` |
| How far from the target? ("11 of 24 judges") | `F.progress(title, alt, have=11, need=24, have_label="signed up", need_label="still needed")` |
| What happens during one day? | `TL.day(title, alt, items=[{"start": "09:00", "end": "12:00", "label": "Morning shift"}], start="08:30", end="16:30", marks=[{"at": "15:30", "label": "Awards"}])` |
| Which numbers matter? | `F.big_numbers(title, alt, [("142", "projects")])` (or a `stats` block) |
| How much, which is biggest? | `F.bar_chart(...)` |
| What is the trend? | `F.line_chart(title, alt, x_labels, {"name": values}, events={i: "label"})` |
| When? | `TL.gantt`, `TL.swimlane`, `TL.milestones`, `TL.roadmap` |
| What does it look like? | `Iso` isometric illustration (see the `illustrations` skill) |

Give the source once: in the chart (`source=`) or in the caption, not both.

Width 504 (the default) fits the Letter text column. A figure that does not fit raises with what to do
(split it, shorten labels, use a table). Read the message and change the content; never turn the checks off.

Dates without a year: timeline calls need a full date; use the current year in the data (the figures
print day and month only). Never fill in a missing day or month.
