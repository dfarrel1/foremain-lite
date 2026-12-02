# Which form

| The reader asks | Form | Data | Limits |
|---|---|---|---|
| What happens when, and what is late? | `gantt` | one row per task: label, start, end, status, note (shown beside the bar) | 16 rows |
| Who is doing what, when? | `swimlane` | lane, label, start, end, status; items in a lane that would collide drop to a new row | 8 lanes |
| Which dates matter? | `milestones` | label, start (the date), status done / planned | 12 milestones |
| What happens during one day? | `day` (Python: `TL.day`) | start, end as "09:00", label, tone; marks for single moments | 8 blocks |
| What comes first, without promised dates? | `roadmap` | lane = Now / Next / Later, label, note | 4 columns, 6 per column |

A row with `milestone` = yes in a gantt or swimlane table becomes a diamond with a dashed line and a
label above the grid (it needs only a start date).

Python equivalents, for building figures inside a document or deck script:

```python
from house import timeline as TL
s = TL.gantt(title, alt, tasks=[{"label", "start", "end", "status", "note"}], start, end, today=None,
             milestones=[{"date", "label"}], width=504)
s = TL.swimlane(title, alt, items=[{"lane", "label", "start", "end", "status"}], start, end, today, milestones)
s = TL.milestones(title, alt, items=[{"date", "label", "status"}], start=None, end=None, today=None)
s = TL.roadmap(title, alt, columns={"Now": ["..."], "Next": [{"head": "...", "body": "..."}], "Later": [...]})
s.save("out/plan")
```

Writing the labels: three or four words ("Tool shed roof", not "Complete the roof of the tool shed");
the bar note says the state in a few words ("Waiting on $350"). Start and end set the visible window:
pad by a few days so the first and last bars do not touch the edge.

Dates without a year: the tools need a full date to place an item. When the person gave only day and
month, use the current year in the data; the figures print day and month only, so no year is invented
on the page. Never fill in a missing day or month.
