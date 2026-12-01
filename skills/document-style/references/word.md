# Word documents

Use Claude's built-in Word (docx) ability. In Claude Code, the `python-docx` library does the same.

## Steps

1. Write the content as plain text with headings first. Check it with the `unschmuckify` skill.
2. Create the document and set the page: size (Letter or A4), margins 2.5 cm.
3. Define the styles once, from `design-system.md`, then apply them. Do not format paragraphs by hand.
   - Normal: Arial 11 pt, Ink, line spacing 1.25, 6 pt after.
   - Title: Arial 24 pt bold, Ink, 4 pt after.
   - Subtitle: Arial 11 pt, Quiet, 12 pt after.
   - Heading 1: Arial 16 pt bold, Accent `#0B5A72`, 18 pt before, 6 pt after, keep with next.
   - Heading 2: Arial 12.5 pt bold, Ink, 12 pt before, 4 pt after, keep with next.
   - Caption: Arial 9 pt, Quiet.
   - List Bullet / List Number: Normal, with 6 mm hanging indent.
4. Page 1: Title, Subtitle (date and author), then a one-cell table with Panel fill `#F5F6F8` holding the
   two- or three-sentence summary.
5. Tables: header row bold with Panel fill; thin `#DDE1E6` bottom borders; no vertical borders; repeat the
   header row on each page; do not let a row split across pages.
6. Figures: insert as PNG at 2x resolution (or SVG if the reader uses a recent Word), full text width,
   title above as Heading 2, caption below.
7. Footer: page number right-aligned, "Page X of Y", Quiet 9 pt.
8. Save, convert to PDF (see `pdf.md`), render the pages to images and check them against `checklist.md`.

## Common mistakes

- Spaces or blank lines used for layout. Use paragraph spacing.
- A heading alone at the bottom of a page. Set "keep with next" on headings.
- Colors typed by eye. Use the exact values.
- Body text in a table cell longer than two lines. Shorten it or move it to the text.
