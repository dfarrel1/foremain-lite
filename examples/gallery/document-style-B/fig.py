import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "document-style", "scripts"))
from house import figures as F
s = F.bar_chart("Grade 6 had the most entries, 52 of 142",
  alt="Projects entered by grade: grade 6 had 52, grade 7 had 49, grade 8 had 41.",
  labels=["Grade 6","Grade 7","Grade 8"], values=[52,49,41], highlight=[0],
  source="Source: fair registration (example data).")
s.save("entries")
