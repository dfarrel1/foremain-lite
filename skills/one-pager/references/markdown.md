# House Markdown

`scripts/build_doc.py` reads ordinary Markdown plus a few house blocks.

## Front matter (required)

```
---
title: The second shop pays for itself in 14 months      # the finding, as a sentence
eyebrow: Corner Bakery - proposal to the owners          # who it is from or what it belongs to
dek: Two ovens and a night shift let one kitchen bake for two shops. The fit-out costs $84,000.
as_of: 12 March 2026                                      # running head; ONLY a date the person gave - else leave the line out
short_title: Second shop proposal                         # running head; defaults to the title
footer: Example document. Figures are illustrative.       # optional, foot of every page
pages: 3                                                  # optional hard limit; the build fails above it
paper: letter                                             # or a4
palette: accent=#0B5A72, accent-soft=#E2F0F4              # optional brand colours (checked for contrast)
---
```

## Blocks

| Write | You get |
|---|---|
| `# Heading` | Section heading (serif). State a finding: "Demand passed what one shop can sell" |
| `## Heading` / `### Heading` | Sub-headings (sans) |
| Paragraph with `**bold**`, `*italic*`, `` `code` ``, `[text](url)` | Body text |
| `- item` / `1. item` | Lists (numbered lists get accent numerals) |
| `| a | b |` rows with a `|---|---|` line | A house table (header shaded, numbers right-aligned, Total row bold) |
| `> **Ask:** ...` | Accent callout. Use for the ask or the one thing to remember |
| `> [!warn] **At risk:** ...` | Amber callout |
| `> [!note] ...` | Grey callout |
| `![Caption sentence.](figure.png)` | Framed figure with caption. If `figure.scene.json` sits beside it, it is drawn as vectors |
| `---` on its own line | Hairline rule |
| `<!-- pagebreak -->` | New page |

### Stats row (2 to 5 numbers)

````
```stats
$84,000 | fit-out, ovens and opening stock
14 months | to pay back from the second shop's margin
+60% | loaves a week by September
```
````

### Columns (2 or 3)

````
```columns
## Done
- Lease signed
---
## Next
- Ovens delivered (April)
```
````

## Writing rules the build cannot check

- Title and headings state findings. Headings read alone must tell the story.
- The first screen holds the answer: title, dek, the ask, the key numbers.
- Paragraphs of three sentences or fewer. A list for parallel items, a table to compare, a figure to show
  a shape (a sequence, a plan, a trend).
- Dates only when the person gave them or they are facts; never invent a year or an as-of date.
  Illustrative numbers say so in the footer, once.
- A dated plan reads better as a timeline figure (`house.timeline.milestones` or `gantt`) than as a table of dates.
- Nothing addressed to the requester inside the document ("Here is your report", "I have assumed").
