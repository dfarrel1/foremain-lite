# Chart style

Use the colors from the `document-style` design system.

| Element | Value |
|---|---|
| Font | Arial / Helvetica |
| Title | 16-18 pt bold, Ink `#191C22` (or leave it to the document heading) |
| Axis labels, tick labels | 11-12 pt, Quiet `#555C68` |
| Annotations, direct labels | 12 pt, Ink |
| Source line | 10 pt, Quiet |
| Gridlines | horizontal only, Rule `#DDE1E6`, thin |
| Axis line | the zero line only, Line `#878F9C` |
| The series that carries the finding | Accent `#0B5A72` |
| Other series | greys `#878F9C`, `#B7BDC6` |
| Good / attention / problem | `#2A6A35` / `#875200` / `#B0261D`, only when the data is about status |
| Background | white |

## matplotlib starter

```python
import matplotlib.pyplot as plt
plt.rcParams.update({
    "font.family": "Arial", "font.size": 11,
    "axes.edgecolor": "#878F9C", "axes.labelcolor": "#555C68",
    "xtick.color": "#555C68", "ytick.color": "#555C68",
    "axes.spines.top": False, "axes.spines.right": False,
    "axes.grid": True, "axes.grid.axis": "y", "grid.color": "#DDE1E6",
    "figure.dpi": 200,
})
```

Save as SVG for documents that accept it, or PNG at 200 dpi or more.
