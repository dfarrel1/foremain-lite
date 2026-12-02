---
name: planning-timelines
description: Turn a plan, schedule or list of dates into a clean, checked timeline figure - Gantt chart, swimlane plan, milestone strip, or now/next/later roadmap - from a simple table, with labels that never collide and status shown by fill, line style and word. Use whenever someone asks for a timeline, schedule, roadmap, Gantt chart, project plan picture, milestones, phases, "what happens when", or a status view of workstreams.
---

# Planning timelines

A plan picture answers "when?" and "what is late?" at a glance. The tool here takes a table and draws it
on a computed month grid; labels go inside a bar when they fit, beside it when they do not, onto a new
row rather than collide; today and the milestones are marked; status is a fill, a line style and a word
in the key. It refuses data that cannot make a readable figure and says what to do.

## What excellent looks like (the bar)

1. **The title states what the plan means**: "The shop opens in June if the fit-out catches up",
   never "Project timeline".
2. **Today is marked** on any plan that shows status, and every status claim is as of that date.
3. **Status by more than colour**: done (green, tick), in progress (accent), planned (dashed), late
   (amber), blocked (grey dotted), each named in the key.
4. **The right form**: Gantt for up to about 12 tasks; swimlane when tasks belong to workstreams;
   milestones when only dates matter; roadmap when dates are not promised.
5. **Nothing invented**: dates and status come from the person. Unknown dates are left out or the
   item goes in a roadmap column, never guessed.

## Steps

1. **Write the table** as CSV with a header row. Status words: `done`, `active` (in progress),
   `planned`, `late`, `blocked`; a milestone row has `milestone` = yes and only a start date. Columns: `label, start, end, status, lane, note,
   milestone` (use the ones the form needs). Dates as `2026-03-15` or `2026-03`. Examples:
   `references/example-gantt.csv`, `references/example-swimlane.csv`.
2. **Pick the form** (`references/forms.md`) and run:

   `python3 scripts/make_timeline.py plan.csv --form gantt --title "<finding>" --alt "<whole message>"
   --start 2026-01-01 --end 2026-07-01 --today 2026-04-13 -o out/plan`

   It writes `plan.png`, `.svg`, `.pdf` and `.scene.json` (which the `document-style`, `one-pager` and
   `decks` builders draw as vectors). On FAIL it prints each problem with what to change.
3. **Look at the PNG** against `references/checklist.md`; fix the table or the title, run again.
4. Use `--width 840` for a slide. In Python: `from house import timeline as TL` and call
   `TL.gantt / TL.swimlane / TL.milestones / TL.roadmap` with the same fields.

If an import fails: `pip install reportlab pymupdf pillow`.
