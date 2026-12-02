---
name: document-style
description: The house design system and a build tool that turns Markdown into a print-quality, machine-checked PDF - reports, memos, letters, handouts, proposals, status updates, plans. Use whenever someone asks for a report, memo, letter, handout, proposal, PDF, printable document or a Word document, or asks to make a document look professional. Also use when a PDF looks wrong (crowded, tiny text, a heading stranded at the bottom of a page, broken figures). For a single page use one-pager; for slides use decks.
---

# Document style

A document is finished when a reader who was not in the conversation gets the answer from page one, and
every page passes the machine checks and a look. This skill gives you the system and the tools to get
there every time: write Markdown, run one command, fix what it reports, look at the pages.

## What excellent looks like (the bar)

1. **The title states the finding**: "The garden opens on 2 May if the shed roof is finished", never
   "Garden update". Every section heading and figure title does the same.
2. **Answer first**: the title, a two-line dek and, if something is asked, an `Ask` callout, all before
   any background. A reader who stops after the first screen knows the answer.
3. **Evidence that reads at a glance**: a stats row for the three or four numbers that matter, at
   least one figure that proves the title (a chart for numbers across categories or time, a timeline
   for a plan, a process for a change), tables with a bold total row and numbers right-aligned.
   A document of more than one page with numbers in it and no figure is below the bar.
4. **Specific and honest**: real names, units, dates and sources; illustrative numbers say so; planned
   things are called planned. No filler, no selling, no notes to the requester inside the document.
5. **Typeset, not formatted**: serif display headlines, a humanist sans for reading, mono for codes;
   one accent colour that marks meaning; a running head on every page with the date.

## Steps

1. **Purpose and reader.** One sentence each. If either is unclear and would change the document, ask
   once. (The `write-for-the-reader` skill covers this in depth.)
2. **Outline as headings that state findings.** Read the headings alone, in order: they must tell the
   story. Put the answer first.
3. **Write the Markdown** in the house syntax: `references/markdown.md` (front matter, callouts, stats,
   columns, tables, figures). Start from `references/example.md`.
4. **Make at least one figure** with the kit in `scripts/house/` (`figures`, `timeline`, `iso`, `Scene`):
   each figure is measured, checked and saved as PNG + PDF + a `.scene.json` that the build draws as
   vectors. Patterns and calls: `references/figures.md`.
5. **Build and check:**
   `python3 scripts/build_doc.py report.md -o report.pdf` (add `--pages N` for a hard page limit).
   It prints FAIL lines (pages over the limit, text under 7 pt, text off the page, a stranded heading,
   bitmap fonts) and writes one PNG per page. Fix every FAIL in the Markdown, never by shrinking type.
6. **Look at every page PNG** against `references/checklist.md`. Fix, rebuild, look again. Deliver only a
   file whose pages you have looked at.
7. **Finish the words** with the `unschmuckify` pass if that skill is installed.

If an import fails, install the libraries once: `pip install reportlab pymupdf pillow python-pptx`.
The PDF check uses PyMuPDF. Without it, it falls back to pdfplumber and prints a WARN line naming the
three checks it skipped (bitmap fonts, a stranded heading, a near-empty last page): install PyMuPDF
and rerun, or check those three by eye, and tell the person which checks ran.
For an editable Word file instead of a PDF, use the built-in docx ability with the values in
`references/word.md`. The design system itself (colours, type scale, grid, table and figure styles) is
in `references/design-system.md`; to adopt someone else's brand colours, see its last section.
