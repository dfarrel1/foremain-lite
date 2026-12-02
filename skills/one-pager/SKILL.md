---
name: one-pager
description: Write one-page briefs, summaries, fact sheets and handouts that a busy reader understands in one minute, built as a checked PDF that is guaranteed to be exactly one page. Use whenever someone asks for a one-pager, brief, summary page, executive summary, fact sheet, handout, project overview, status page, or "put this on one page".
---

# One-pager

A one-pager is read in about a minute, usually by someone deciding something. It holds one message, the
facts that prove it, the ask, and what happens next. It is exactly one page: the build fails if it is not.

## What excellent looks like (the bar)

1. **The headline is the message**, a full sentence: "The garden opens on 2 May if the shed roof is
   finished by 18 April". Never "Project overview".
2. **The answer, then the ask, then the proof**: a two-line dek, the ask in an accent callout, three or
   four numbers in a stats row, then one figure or table.
3. **One figure at most**, and only if it carries the message faster than words: a timeline for a plan,
   a bar chart for a trend, a process for a change.
4. **Done / Next in two columns**; an "If not" line when a decision is asked (what happens without it).
5. **Plain and neutral**: no selling, no reassurance, no meta ("This brief summarizes..."), numbers with
   units, dates only when given, illustrative data labelled as such.

## Steps

1. **Write the message in one sentence.** If it needs "and", choose the half that matters.
2. **Name the reader and what they will do** after reading: approve, fund, join, decide.
3. **Copy `references/template.md`** and fill it. Cut anything the reader does not need for their decision.
4. **One figure that carries the message**, from `scripts/house/` (calls in `references/figures.md`):
   an ask for people or money -> `figures.progress` ("11 of 24 judges"); a plan -> `timeline.milestones`
   or `gantt`; a single day -> `timeline.day`; a trend -> `figures.bar_chart`; a change ->
   `figures.process` or `before_after`. Save it beside the Markdown (`s.save("fig")`, then
   `![Caption.](fig.png)`). Keep it short: about 120 to 220 pt tall.
5. **Build:** `python3 scripts/build_doc.py brief.md -o brief.pdf --pages 1`.
   Over one page is a FAIL. Cut in this order: a block that repeats another (Done/Next when a timeline
   shows the same dates), a table whose total is already a stat, the longest paragraph, then the
   figure's height. Never shrink type.
6. **Look at the page PNG** against `references/checklist.md`. Fix and rebuild until a look finds nothing.

Good and bad blocks side by side: `references/examples.md`. The Markdown syntax (callouts, stats,
columns, tables) is in `references/markdown.md`. If an import fails, install the libraries once: `pip install reportlab pymupdf pillow python-pptx`.
The PDF check uses PyMuPDF. Without it, it falls back to pdfplumber and prints a WARN line naming the
three checks it skipped (bitmap fonts, a stranded heading, a near-empty last page): install PyMuPDF
and rerun, or check those three by eye, and tell the person which checks ran.
