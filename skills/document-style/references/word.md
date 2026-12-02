# Word documents

When the reader will edit the file, make a .docx with the built-in Word ability (python-docx), using
these styles. Define them once and apply them; never format paragraphs by hand.

| Style | Font | Size | Colour | Spacing |
|---|---|---|---|---|
| Title | Georgia | 24 pt | `#141B2D` | 4 pt after |
| Subtitle (the dek) | Arial | 11.5 pt | `#566072` | 12 pt after |
| Heading 1 | Georgia | 16 pt | `#141B2D` | 18 pt before, 6 after, keep with next |
| Heading 2 | Arial bold | 12.5 pt | `#141B2D` | 12 pt before, 4 after, keep with next |
| Normal | Arial | 10.5 pt | `#141B2D` | line 1.3, 6 pt after |
| Caption | Arial | 9 pt | `#566072` | 4 pt before, 10 after |

- Page: Letter or A4, margins 0.75 in. Header from page 2: short title, Arial 8 pt, quiet.
  Footer: "Page X of Y", right.
- The ask: a one-cell table, fill `#E6ECFB`, a 3 pt left border in `#2348D0`.
- Tables: header row fill `#F3F5F8`, bold; bottom borders `#DCE1E8` 0.5 pt; no vertical borders;
  numbers right-aligned; header row repeats; rows do not split.
- Figures: the PNG the kit wrote (2.5x), full text width, caption below.
- Georgia and Arial are on every Office install; the bundled PDF faces are not, so the .docx names these.

Then convert to PDF if a PDF is wanted too, and run `python3 scripts/check_pdf.py file.pdf` on it.
