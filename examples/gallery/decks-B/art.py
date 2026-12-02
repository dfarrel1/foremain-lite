import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "decks", "scripts"))
from house.scene import Scene
from house.iso import Iso
s = Scene(420, 320, title="Elm Street Community Garden", alt="An isometric scene: raised garden beds on a plate with a shed highlighted.")
iso = Iso(s, box=(10, 10, 400, 300))
iso.plate(0, 0, 12, 9)
for i in range(4):
    for j in range(3):
        iso.block(1+i*2.2, 1+j*2.2, 0.18, 1.6, 1.6, 0.4)
iso.block(10, 1, 0.18, 1.5, 1.5, 1.4, tone="accent")
iso.draw()
s.save("title-art")
