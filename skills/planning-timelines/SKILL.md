---
name: planning-timelines
description: Draw clear schedule, timeline, roadmap and milestone figures (and simple Gantt-style plans) that read at a glance. Use whenever someone asks for a timeline, schedule, roadmap, project plan figure, milestone chart, Gantt chart, phases, "what happens when", or a picture of a plan for a document, one-pager or slide.
---

# Planning timelines

A plan figure answers "what happens when, and what depends on what". It is drawn as an SVG at fixed
coordinates in the house style, then rendered and checked by eye.

## Steps

1. **State the finding** as the figure's title: "Planting starts once the beds are built in April", not
   "Project timeline". Write one sentence of alt text that carries the whole message.
2. **Pick the form** (details in `references/forms.md`):
   - a few dated events → **milestone line**;
   - work that takes time, in parallel streams → **swimlane plan** (simple Gantt);
   - stages without exact dates → **phase strip**;
   - what is now, next and later → **now / next / later** columns.
3. **Collect the facts**: every item, its start and end (or date), its owner if given, and its status.
   Use only dates the person gave. Never invent a date. Undated items go in a phase or "later" column.
4. **Lay it out on a grid** using the measurements in `references/layout.md`. Compute positions from dates.
   Do not use an automatic layout tool or chart library that places things for you.
5. **Draw the SVG** using the house colors (`document-style` skill) and the status styles below.
6. **Render to PNG and look at it** at the size it will be used. Fix overlaps, clipped labels and crowding.
   Repeat until clean. Checklist: `references/checklist.md`.

## Status is shown the same way every time

| Status | Bar or marker |
|---|---|
| Done | solid fill, Good green, with a check mark drawn as a path |
| In progress | solid Accent fill, with a "today" line crossing it |
| Planned | white fill, Line-grey solid outline |
| At risk | Attention amber outline and the words "At risk" |
| Not decided | dashed grey outline |

Always write the status word somewhere visible, or add a small key. Color is never the only signal.

A worked example with its full SVG source is in `references/example.svg`.
