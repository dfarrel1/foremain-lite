# Scene primitives

Coordinates are points, origin top-left, y down. Text `y` is the baseline.

```python
from house.scene import Scene
s = Scene(width, height, title="<finding>", alt="<whole message, 40+ characters>")
```

| Call | What it does |
|---|---|
| `s.heading(x, y, title, sub=None)` | The figure's serif title and a quiet sub-line; returns the y below it |
| `s.box(x, y, w, h=None, head, body, tone, shape, badge, align, valign)` | A box sized to its text (h=None) or checked against h; returns a Box with `.left .right .top .bottom .cx .cy .x .y .w .h` |
| `s.box_height(w, head, body)` | The height a box would take, without drawing |
| `s.row(x, y, width, specs, gap=28)` | Equal boxes across a width, all as tall as the tallest |
| `s.column(x, y, width, specs, gap=22)` | Boxes stacked down |
| `s.connect(a, b, kind="flow", label=None)` | Arrow edge to edge: straight if aligned, else a right-angle path |
| `s.arrow(x1, y1, x2, y2, kind)` / `s.elbow(points, kind)` | Arrows along a straight line or a right-angle path |
| `s.line(x1, y1, x2, y2, kind)` / `s.polyline(points, kind)` | Lines without heads |
| `s.text(x, y, text, size, family, weight, fill, anchor, halo)` | One line; family sans / serif / mono; weight regular / semibold / bold / italic |
| `s.textblock(x, y_top, width, text, size, ...)` | Wrapped, balanced lines; returns (height, lines) |
| `s.eyebrow(x, y, text)` | Small letter-spaced capitals in the accent |
| `s.note(x, y, text, width)` | Quiet small note |
| `s.rect`, `s.circle`, `s.poly` | Raw shapes; fills and strokes are colour roles (`"panel"`, `"accent"`, ...) |
| `s.disc(cx, cy, n)`, `s.tick(cx, cy)`, `s.cross(cx, cy)` | Number disc, check mark, cut mark |
| `s.image(path, x, y, w)` | A photo or logo |
| `s.place(other_scene, x, y, k)` | Put one figure inside another, scaled |
| `s.fit(pad=4)` | Set the height to the content |
| `s.check()` | The list of problems (empty = clean) |
| `s.save(base)` | Check, then write base.png / .svg / .pdf / .scene.json |
| `s.draw_pptx(slide, x, y, k)` | Draw as native, editable PowerPoint shapes |

Colour roles: ink, quiet, rule, line, paper, panel, accent, accent-deep, accent-soft, good, good-soft,
warn, warn-soft, mute, mute-soft (see `house/tokens.py`).
