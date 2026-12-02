import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "document-style", "scripts"))
from house import figures as F
s = F.bar_chart("Saturday sales rose by half after the market moved",
    alt="Loaves sold on the busiest Saturday rose from 410 in October to 640 in March.",
    labels=["Oct","Nov","Dec","Jan","Feb","Mar"], values=[410,420,455,530,590,640],
    highlight=[3,4,5], source="Busiest Saturday per month, loaves. Example data.")
s.save("sales")
