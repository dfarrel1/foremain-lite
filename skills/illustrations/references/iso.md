# Isometric illustrations

For "what does it look like" and "where is what": a site, a room, a kit on a table, a set of buildings,
machines on a network. Plain volumes in true 30-degree projection with three-tone faces read as a clean,
modern illustration and print well.

```python
from house.scene import Scene
from house.iso import Iso

s = Scene(504, 300, title="One shed and one tank serve all twelve beds",
          alt="An isometric view of the garden: twelve raised beds, one tool shed, one water tank, "
              "and a planned greenhouse drawn as a dashed outline.")
y = s.heading(0, 4, s.title)
iso = Iso(s, box=(40, y + 30, 400, 300 - y - 40))   # the drawing is scaled to fit this box
iso.plate(0, 0, 14, 9, label="Elm Street plot")      # ground slab
for i in range(4):
    for j in range(3):
        iso.block(1 + i * 2.2, 1 + j * 2.4, 0.18, 1.6, 1.6, 0.45)        # x, y, z, width, depth, height
iso.block(10.6, 1, 0.18, 2.4, 2, 1.8, tone="accent")   # the subject
iso.block(10.8, 4.6, 0.18, 1.4, 1.4, 1.6)
iso.block(10.2, 6.6, 0.18, 3, 2, 1.4, tone="ghost")    # planned
iso.callout((11.8, 2, 1.98), "Tool shed", dx=30, dy=-40, sub="Every tool lives here")
iso.callout((11.7, 7.6, 1.58), "Greenhouse", dx=60, dy=30, sub="Planned for 2027")
iso.callout((1.8, 1.8, 0.63), "12 raised beds", dx=-40, dy=-30)
iso.draw()
s.save("out/garden")
```

Axes: x runs down to the right, y runs down to the left, z runs up. On the picture, the corner (0, 0)
is the top (the back of the room); the far corner (width, depth) is the bottom (the front). The wall
along y = 0 is the back-right edge, the wall along x = 0 the back-left edge; put an entrance on a
front edge (x = width or y = depth) so it faces the reader. A plate's `label` is written outside its
left corner. Blocks are drawn back to front
automatically. `callout(at, text, dx, dy)` puts the label (dx, dy) points from the projected point,
joined by a leader line; `n=3` draws a numbered disc instead, keyed in the caption.

`iso.cylinder(x, y, z, r, h, tone)` draws an upright cylinder centred at (x, y): a tank, a bottle, a
silo, a column, a tree trunk.

Tones: `plain` (white top, grey sides), `accent` (the subject), `deep`, `good`, `mute`, `ghost`
(dashed, planned), `plate` (ground). `iso.link(a, b, kind, dashed)` draws a connection between two
3-D points on the ground plane, under the objects.

Placing callouts: anchor on the top face of the thing (its centre at z = top), and push the label
outward, away from the middle of the drawing: things on the left get dx < 0, things at the back get
dy < 0, things at the front get dy > 0. save() refuses a label on a volume and a leader line that
crosses another volume; when it does, move the label further out on the same side.

Details on a volume (drawers, windows, a door) are thin blocks on a visible face: the faces you see are
the one at y + depth (lower left) and the one at x + width (lower right). Materials (wood, steel) are
not coloured: keep the volume plain and name the material in the label.

Rules that keep it clean:
- Accent on one thing (`accent` or `deep`, not both on different things). Everything else plain.
  The check refuses more than two accent volumes unless they are one group.
- At most about six labels; every label off the objects (save() refuses a label sitting on a volume).
- One identifying detail per volume at most; no textures, no shadows, no gradients.
- Leave room around the drawing for labels: fit the iso box inside the canvas with 30-60 pt to spare.
- Titles state the finding even for an illustration: "One shed serves all twelve beds".
