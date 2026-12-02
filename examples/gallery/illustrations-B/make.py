import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "illustrations", "scripts"))
from house import figures as F
from house.scene import Scene
from house.iso import Iso
s = F.before_after("Online sign-up cuts four steps and two weeks to two steps, same day",
  alt="Before: a paper form, teacher collection, office spreadsheet entry and a confirmation slip sent home took about two weeks. After: an online form and a confirmation email, the same day.",
  before={"title":"Before: about 2 weeks","count":"4 steps","steps":["Student fills a paper form","Teacher collects the forms","Office types them into a spreadsheet","Confirmation slip sent home"]},
  after={"title":"After: same day","count":"2 steps","steps":["Student fills an online form","Confirmation email arrives"]},
  note="Project sign-up for the science fair.")
s.save("fig1-signup")

s = Scene(504, 340, title="Grade 8 tables, the busiest, sit by the planned back-wall power",
  alt="Isometric hall layout: entrance at the front, three rows of project tables for grades 6, 7 and 8, judges' table near the stage, and a planned power strip area along the back wall next to grade 8.")
y = s.heading(0, 4, s.title)
iso = Iso(s, box=(60, y+20, 380, 340-y-30))
iso.plate(0, 0, 14, 10, label="Fair hall")
# stage at left side (x=0 edge), judges near it
iso.block(0.3, 3, 0.18, 1.2, 4, 0.8)
iso.block(2, 4, 0.18, 1.2, 2, 0.45)
# rows of tables: y rows 1..9 ... rows along x
rowsx = [4.5, 7.5, 10.5]
for k, rx in enumerate(rowsx):
    for j in range(3):
        iso.block(rx, 1+j*2.8, 0.18, 1.2, 2, 0.45, tone="accent" if k==2 else "plain")
iso.block(13.0, 1, 0.18, 0.6, 8, 0.3, tone="ghost")
iso.callout((11.1, 1.5, 0.63), "Grade 8 tables", sub="Busiest, need power", dx=40, dy=-50)
iso.callout((8.1, 1.5, 0.63), "Grade 7 tables", dx=30, dy=-70)
iso.callout((5.1, 1.5, 0.63), "Grade 6 tables", dx=-60, dy=-75)
iso.callout((13.3, 8, 0.48), "Power strips (planned)", dx=40, dy=30)
iso.callout((2.6, 5, 0.63), "Judges' table", dx=-40, dy=70)
iso.callout((0.9, 3.5, 0.98), "Stage", dx=-60, dy=-30)
iso.callout((7, 10, 0.18), "Entrance", dx=-30, dy=40)
iso.draw()
s.save("fig2-hall")
