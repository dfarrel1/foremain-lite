# Chart calls

```python
import sys; sys.path.insert(0, "/absolute/path/to/this/skill/scripts")   # an absolute path
from house import figures as F

s = F.bar_chart(title, alt, labels, values, width=504, highlight=[3, 4, 5], unit="", annotate={3: "Open day"},
                horizontal=None, source="Source: ... (example data).", sub=None, note=None)
s = F.line_chart(title, alt, x_labels, {"Bread": [...], "Pastry": [...]}, highlight="Bread", unit="",
                 events={3: "New oven"}, source="...", height=240)
s = F.big_numbers(title, alt, [("142", "projects entered"), ("38", "schools"), ("9 h", "of judging")])
s.save("out/chart")
```

- `highlight` (bar): indices in the accent colour; default the largest bar. (line): the series name.
- `unit`: `"$"` gives $1,250; `"%"` or any suffix is appended.
- `horizontal`: None decides by itself (long labels or more than 8 bars).
- Up to 16 bars and 5 lines; more raises `Refused` with what to do (group into "Other", highlight one).
- `alt` states the message with its key numbers; it is the text a screen reader speaks.
