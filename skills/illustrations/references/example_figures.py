#!/usr/bin/env python3
"""Worked example: three figures for a tool library, built from patterns and primitives.

Run from anywhere:  python3 example_figures.py out/
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "scripts"))
from house import figures as F  # noqa: E402
from house.iso import Iso  # noqa: E402
from house.scene import Scene  # noqa: E402

out = sys.argv[1] if len(sys.argv) > 1 else "out"

# 1. A process from the pattern, extended with a note.
s = F.process(
    "Every tool is checked before it is lent, and again when it comes back",
    alt="A donated tool is checked, catalogued and lent for up to two weeks; it is checked again on return, "
        "so a broken tool never reaches a borrower.",
    steps=[{"head": "Donated", "body": "At the shed"},
           {"head": "Checked", "body": "Safe and complete?", "tone": "accent"},
           {"head": "Lent", "body": "Up to two weeks"},
           {"head": "Checked again", "body": "Damage noted", "tone": "accent"}],
    note="Highlighted steps are the two checks.")
s.save(os.path.join(out, "tool-checks"))

# 2. Built from primitives: a row of boxes, a branch and a labelled return path.
s = Scene(504, 240, title="A failed check sends the tool to the repair bench",
          alt="If a tool fails either check it goes to the repair bench and returns to the shelf only after "
              "it passes; tools that cannot be repaired are recycled.")
y = s.heading(0, 4, s.title)
a, b, c = s.row(0, y + 10, 504, [{"head": "Check"}, {"head": "Repair bench", "tone": "warn"},
                                 {"head": "Shelf", "tone": "good"}], gap=60)
s.connect(a, b, label="fails")
s.connect(b, c, label="passes")
d = s.box(b.x, b.bottom_y + 40, b.w, head="Recycled", body="Cannot be repaired", tone="mute")
s.connect(b, d, kind="neutral")
s.note(0, d.bottom_y + 14, "Status words are written on the boxes; colour repeats them.")
s.fit()
s.save(os.path.join(out, "repair-branch"))

# 3. An isometric illustration of the shed.
s = Scene(504, 280, title="Tools are stored by how often they go out",
          alt="Inside the shed: the most-borrowed tools hang by the door, seasonal tools sit on the back "
              "shelves, and a planned second rack is drawn dashed.")
y = s.heading(0, 4, s.title)
iso = Iso(s, box=(60, y + 24, 380, 280 - y - 34))
iso.plate(0, 0, 10, 7, label="Tool shed, 3 x 2 m")
iso.block(0.5, 0.5, 0.18, 1.2, 6, 2.6)                      # back shelves
iso.block(7.6, 0.6, 0.18, 1.8, 1, 2.2, tone="accent")      # by the door
iso.block(3.2, 4.8, 0.18, 3.0, 1.2, 1.4, tone="ghost")     # planned rack
iso.callout((8.5, 1.1, 2.38), "Most borrowed", dx=36, dy=-34, sub="By the door")
iso.callout((1.1, 1.5, 2.78), "Seasonal tools", dx=-40, dy=-26)
iso.callout((4.7, 5.4, 1.58), "Second rack", dx=70, dy=34, sub="Planned")
iso.draw()
s.save(os.path.join(out, "shed-layout"))
print("wrote three figures to", out)
