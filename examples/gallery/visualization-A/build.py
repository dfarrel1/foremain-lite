import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "skills", "visualization", "scripts"))
from house import figures as F
m = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug"]
s = F.line_chart("Bread sales rose from 300 to 560 a week, overtaking pastry when the new oven arrived in April",
 "Line chart of average weekly sales, January to August. Bread rises from 300 to 560 per week, with growth steepening after the April oven. Pastry stays near 400 then eases to 385. Cakes rise slowly from 120 to 180.",
 m, {"Bread":[300,320,360,420,480,510,530,560],"Pastry":[400,410,405,400,395,390,380,385],"Cakes":[120,130,150,140,160,170,165,180]},
 highlight="Bread", events={3:"New oven"}, unit="", source="Source: Corner Bakery average weekly sales, loaves or items per week, Jan-Aug (example data).", height=260)
print(s.save("bakery-sales"))
