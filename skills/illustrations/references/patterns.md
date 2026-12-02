# Patterns

```python
import sys; sys.path.insert(0, "/absolute/path/to/this/skill/scripts")   # an absolute path
from house import figures as F
```

Every pattern takes `title` (the finding), `alt` (the whole message, at least 40 characters), the data,
and optional `width` (default 504), `sub` (a quiet line under the title) and `note` (under the figure).
It returns a Scene; extend it if needed, then `s.save("out/name")`. A pattern raises `F.Refused` with
what to do instead when the data cannot make a good figure (too many steps, rows or bars).

| Pattern | Data | Limits |
|---|---|---|
| `process(title, alt, steps)` | `steps=[{"head": "Donated", "body": "At the shed", "tone": "accent"}]`; `numbered=True` | 2-8 steps; 6-8 wrap onto two rows |
| `layers(title, alt, items, highlight=[1])` | `items=[{"name": "Kitchen plan", "detail": "What to bake", "tag": "spreadsheet"}]` | up to 7 |
| `fan_out(title, alt, source, targets, label=None)` | `source={"head", "body"}`, `targets=[{"head", "body", "tone"}]` | 2-6 targets |
| `before_after(title, alt, before, after)` | `{"title": "Before", "steps": ["Paper form", ...], "count": "5 steps"}` | up to 6 a side |
| `matrix(title, alt, columns, rows, highlight_col=1)` | `rows=[("Fits the room", ["part", "yes", "no"])]`; values yes / no / part or short text | 7 rows, 4 options |
| `hub_vs_mesh(title, alt, n=10)` | | 4-12 |
| `big_numbers(title, alt, items)` | `[("142", "projects entered"), ("38", "schools")]` | 2-4 |
| `bar_chart`, `line_chart` | see the `visualization` skill | |

Timelines (`house.timeline`: `gantt`, `swimlane`, `milestones`, `roadmap`) are in the
`planning-timelines` skill and work the same way.

## Extending a pattern

```python
s = F.process("Every tool is checked twice", alt="...", steps=[...])
b = s.box(380, s.content_bottom() + 20, 120, head="Repair bench", tone="warn")
s.note(0, s.content_bottom() + 10, "Highlighted steps are the two checks.")
s.fit()          # grow or shrink the canvas to the content
s.save("out/tools")
```
