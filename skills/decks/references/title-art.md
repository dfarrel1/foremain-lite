# Title-slide illustration

A dark title slide with an isometric illustration on the right is the strongest opening. Make one for
every deck unless the person says not to. Draw the subject as a few plain volumes: what the deck is
about, in the place it happens. No labels are needed on a title illustration.

| Deck about | Draw |
|---|---|
| A product | the product as a cylinder or block (accent) among a few plain ones on a plate, or factory -> shop -> customer |
| A shop, a site, a building | the buildings as blocks on a plate; the new or changed one accent, a planned one ghost |
| A garden, a farm, a park | beds or plots as low blocks on a plate, the shed or tank accent |
| An event | the hall as a plate with rows of low blocks (tables), the stage accent |
| A team or process | three or four blocks joined by `link(..., kind="flow")`, the step that matters accent |

```python
import sys; sys.path.insert(0, "/absolute/path/to/this/skill/scripts")   # an absolute path
from house.scene import Scene
from house.iso import Iso

s = Scene(420, 320, title="Tidewater, from factory to river park",
          alt="An isometric scene: a factory, a crate, and a group of bottles with one highlighted.")
iso = Iso(s, box=(10, 10, 400, 300))
iso.plate(0, 0, 12, 9)
iso.block(1, 1, 0.18, 3, 2.5, 2.2)                          # factory
iso.block(5.2, 1.4, 0.18, 1.6, 1.6, 0.8)                    # crate
for i in range(3):
    for j in range(2):
        iso.cylinder(8.5 + i * 0.9, 1.6 + j * 0.9, 0.18, 0.32, 1.5, tone="accent" if (i, j) == (1, 0) else "plain")
iso.link((4, 2.2, 0.18), (5.2, 2.2, 0.18), kind="flow")
iso.draw()
s.save("out/title-art")      # then in the outline: "figure": {"scene": "title-art.scene.json"}
```

Rules: one accent; at most about 12 volumes; leave the title side of the slide empty (the builder puts
the figure on the right half). Look at the title slide in the contact sheet: the illustration should
read as one calm shape, not a busy scene.
