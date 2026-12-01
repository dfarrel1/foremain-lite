# Design system

All values in one place. Documents, PDFs, slides and figures use these and nothing else.

## Colors

Each color has one job. Do not add colors.

| Role | Light | Dark (screens only) | Use for |
|---|---|---|---|
| Ink | `#191C22` | `#E7E9EC` | All body text |
| Quiet | `#555C68` | `#A5ACB7` | Captions, dates, page numbers, secondary labels |
| Rule | `#DDE1E6` | `#30363E` | Thin lines, table borders |
| Line | `#878F9C` | `#7B8592` | Arrows and connectors in figures |
| Paper | `#FFFFFF` | `#121417` | Page background |
| Panel | `#F5F6F8` | `#1A1D21` | Shaded boxes, table header rows, call-outs |
| Accent | `#0B5A72` | `#6CC3DA` | Headings, the one highlighted thing, links |
| Accent soft | `#E2F0F4` | `#14303A` | Fill behind the highlighted thing |
| Good | `#2A6A35` on `#E4F3E6` | `#6FC480` on `#1B2E20` | Done, on track |
| Attention | `#875200` on `#FCF0D7` | `#E2B04E` on `#32291A` | Needs attention, at risk, waiting |
| Problem | `#B0261D` on `#FBEAE8` | `#F08B80` on `#3A1F1F` | Late, blocked, a real problem |
| Inactive | `#5A606A` on `#EFEEEB` | `#9BA2AC` on `#24262B` | Not started, cancelled, out of scope |

Rules:
- At most one accent and two status colors in any one figure, slide or table.
- Status is always written as a word as well ("On track", "At risk"). About one person in twelve cannot
  tell red from green.
- Print and PDF always use the light column.
- Some audiences read red as danger or hostile and orange or yellow as special categories. If the reader's
  field has color conventions, follow them, and show status with grey shades and line patterns instead.

## Type

One family: **Arial** (Helvetica on a Mac). It is on every computer and embeds cleanly in PDFs.
Never lead with a font the reader may not have.

| Style | Document (pt) | Slide (pt) | Weight | Color |
|---|---|---|---|---|
| Title | 24 | 40 | Bold | Ink |
| Subtitle / date line | 11 | 20 | Regular | Quiet |
| Heading 1 | 16 | 32 (slide title) | Bold | Accent |
| Heading 2 | 12.5 | 24 | Bold | Ink |
| Body | 11 | 20 minimum | Regular | Ink |
| Table text | 10 | 16 minimum | Regular | Ink |
| Caption, footnote | 9 | 14 | Regular | Quiet |

- Line spacing 1.25 for body text, 1.1 for headings.
- Left-aligned text. Never justified (it makes uneven gaps).
- Bold for a few words at most. No underline except links. No italics for whole sentences.
- Numbers in tables are right-aligned and use the same number of decimals.

## Spacing

Use multiples of 4 points.

| Item | Value |
|---|---|
| Page margins | 2.5 cm (1 inch) all sides; 2 cm for a one-pager |
| Space before Heading 1 / after | 18 pt / 6 pt |
| Space before Heading 2 / after | 12 pt / 4 pt |
| Space after a paragraph | 6 pt |
| Table cell padding | 4 pt top and bottom, 6 pt left and right |
| Gap between figure and caption | 4 pt |
| Slide margins | 0.6 inch (5% of the width) on all sides |

## Page layout

- Paper: Letter in the US and Canada, A4 elsewhere. Ask if unsure.
- Single column for reports and memos. Two columns only for a one-pager's lower half.
- Header: nothing on page 1. From page 2, the short title on the left in Quiet 9 pt.
- Footer: page number on the right in Quiet 9 pt ("2 of 5").
- The top of page 1 carries: title, one date line (date, author or team), then a two- or three-sentence
  summary in a Panel box. A reader who stops there knows the answer.

## Tables

- Header row: Panel fill, bold, Ink text. No colored header bars.
- Horizontal Rule lines between rows; no vertical lines.
- Same order of items in a table, its figure and its text.

## Figures

- Drawn in the same colors and font; see the `illustrations` and `visualization` skills.
- Title above (states the finding), caption below in Quiet 9 pt, source and date if it shows data.
- Figure text never smaller than 9 pt once placed on the page.
