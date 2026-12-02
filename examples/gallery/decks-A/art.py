import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "decks", "scripts"))
from house.scene import Scene
from house.iso import Iso
s = Scene(420, 320, title="Tidewater, from factory to river park",
          alt="An isometric scene: a factory, a crate, and a group of bottles with one highlighted.")
iso = Iso(s, box=(10, 10, 400, 300))
iso.plate(0, 0, 12, 9)
iso.block(1, 1, 0.18, 3, 2.5, 2.2)
iso.block(5.2, 1.4, 0.18, 1.6, 1.6, 0.8)
for i in range(3):
    for j in range(2):
        iso.cylinder(8.5 + i * 0.9, 1.6 + j * 0.9, 0.18, 0.32, 1.5, tone="accent" if (i, j) == (1, 0) else "plain")
iso.link((4, 2.2, 0.18), (5.2, 2.2, 0.18), kind="flow")
iso.draw()
s.save("title-art")
