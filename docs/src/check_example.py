#!/usr/bin/env python3
"""The checker at work: the hall figure from the gallery with its first, naive label positions (the
checks refuse it), then as shipped. Writes check-before.pdf (forced out with strict=False, only to show
it), check-after.pdf and check-message.txt (the error the checks printed)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "skills", "illustrations", "scripts"))
from house.iso import Iso  # noqa: E402
from house.scene import FigureCheckError, Scene  # noqa: E402


def hall(naive):
    s = Scene(504, 340, title="Grade 8 tables, the busiest, sit by the planned back-wall power",
              alt="Isometric hall layout: entrance at the front, three rows of project tables for grades 6, 7 "
                  "and 8, judges' table near the stage, and a planned power strip area along the back wall.")
    y = s.heading(0, 4, s.title)
    iso = Iso(s, box=(60, y + 20, 380, 340 - y - 30))
    iso.plate(0, 0, 14, 10, label="Fair hall")
    iso.block(0.3, 3, 0.18, 1.2, 4, 0.8)
    iso.block(2, 4, 0.18, 1.2, 2, 0.45)
    for k, rx in enumerate([4.5, 7.5, 10.5]):
        for j in range(3):
            iso.block(rx, 1 + j * 2.8, 0.18, 1.2, 2, 0.45, tone="accent" if k == 2 else "plain")
    iso.block(13.0, 1, 0.18, 0.6, 8, 0.3, tone="ghost")
    if naive:  # labels dropped next to their anchors, the way a first draft does it
        iso.callout((11.1, 1.5, 0.63), "Grade 8 tables", sub="Busiest, need power", dx=14, dy=20)
        iso.callout((8.1, 1.5, 0.63), "Grade 7 tables", dx=14, dy=22)
        iso.callout((5.1, 1.5, 0.63), "Grade 6 tables", dx=14, dy=22)
        iso.callout((13.3, 8, 0.48), "Power strips (planned)", dx=-20, dy=-20)
        iso.callout((2.6, 5, 0.63), "Judges' table", dx=16, dy=16)
        iso.callout((0.9, 3.5, 0.98), "Stage", dx=-60, dy=-30)
        iso.callout((7, 10, 0.18), "Entrance", dx=-30, dy=40)
    else:
        iso.callout((11.1, 1.5, 0.63), "Grade 8 tables", sub="Busiest, need power", dx=40, dy=-50)
        iso.callout((8.1, 1.5, 0.63), "Grade 7 tables", dx=30, dy=-70)
        iso.callout((5.1, 1.5, 0.63), "Grade 6 tables", dx=-60, dy=-75)
        iso.callout((13.3, 8, 0.48), "Power strips (planned)", dx=40, dy=30)
        iso.callout((2.6, 5, 0.63), "Judges' table", dx=-40, dy=70)
        iso.callout((0.9, 3.5, 0.98), "Stage", dx=-60, dy=-30)
        iso.callout((7, 10, 0.18), "Entrance", dx=-30, dy=40)
    iso.draw()
    return s


before = hall(True)
try:
    before.save(os.path.join(HERE, "check-before"), formats=("pdf",))
    msg = "(no problems found)"
except FigureCheckError as e:
    msg = str(e)
    before.save(os.path.join(HERE, "check-before"), formats=("pdf",), strict=False)
open(os.path.join(HERE, "check-message.txt"), "w").write(msg + "\n")
hall(False).save(os.path.join(HERE, "check-after"), formats=("pdf",))
print(msg)
