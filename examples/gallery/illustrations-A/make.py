import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "illustrations", "scripts"))
from house import figures as F
from house.scene import Scene
from house.iso import Iso
O=""
s=F.process("Seeds go out free and come back saved, sorted by volunteers",
 alt="A member takes up to five free seed packets, grows plants, saves seeds, returns them in a labelled envelope, and volunteers check and sort them before they go back in the cabinet.",
 steps=[{"head":"Take packets","body":"Free, up to 5","tone":"accent"},
 {"head":"Grow plants","body":"At home"},
 {"head":"Save seeds","body":"End of season"},
 {"head":"Return seeds","body":"Labelled envelope"},
 {"head":"Volunteers sort","body":"Check, then sort"},
 {"head":"Back in cabinet","body":"Ready to borrow","tone":"accent"}], numbered=True)
s.save(O+"how-it-works")

s=Scene(504,330,title="One wooden seed cabinet anchors the seed corner",
 alt="Isometric view of the seed corner by the front window: a wooden seed cabinet with drawers, a sorting table for volunteers, a returns box, and a planned display shelf for gardening books drawn dashed.")
y=s.heading(0,4,s.title,sub="Seed corner by the front window, Oak Lane library")
iso=Iso(s,box=(70,y+40,360,330-y-60))
iso.plate(0,0,12,8,label="")
iso.block(1,1,0.1,4,1.6,3,tone="accent")
for r in range(3):
    for c in range(3):
        iso.block(1.25+c*1.2,2.6,0.4+r*0.85,1.0,0.12,0.65)
iso.block(6.5,4,0.1,3,1.6,1.4)
iso.block(2,5.2,0.1,1.4,1.4,0.9,tone="plain")
iso.block(9.2,1,0.1,2.4,0.8,2.2,tone="ghost")
iso.callout((3,1.3,3.1),"Seed cabinet",dx=-30,dy=-40,sub="Drawers of seed packets")
iso.callout((8,5,1.5),"Sorting table",dx=40,dy=40,sub="For volunteers")
iso.callout((2.7,6,1.0),"Returns box",dx=-30,dy=40)
iso.callout((10.4,1.4,2.3),"Display shelf",dx=20,dy=-35,sub="Planned, next spring")
iso.draw()
s.save(O+"seed-corner")
