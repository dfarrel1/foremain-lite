import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "one-pager", "scripts"))
from house import timeline as TL
s = TL.milestones("The shop opens 15 June if the loan is decided by 25 March",
  alt="Milestones: lease signed 1 March, loan decision 25 March, fit-out from 1 April, ovens 20 April, opening 15 June.",
  items=[{"date":"2026-03-01","label":"Lease signed","status":"done"},
         {"date":"2026-03-25","label":"Loan decision","status":"planned"},
         {"date":"2026-04-01","label":"Fit-out starts","status":"planned"},
         {"date":"2026-04-20","label":"Ovens","status":"planned"},
         {"date":"2026-06-15","label":"Opening","status":"planned"}])
s.save("fig")
