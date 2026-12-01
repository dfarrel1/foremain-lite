# PDFs

A PDF is what people print, attach and keep. It has to look right on paper.

## Two ways to make one

1. **From a Word document.** Build the .docx (see `word.md`) and convert it. In Claude's built-in
   abilities this is a conversion step; with LibreOffice it is
   `soffice --headless --convert-to pdf file.docx`.
2. **From an HTML page.** Write one HTML file with the design-system values as CSS, and print it to PDF
   with a browser engine (headless Chrome) or a library such as WeasyPrint. Good for one-pagers and pages
   with figures.

Use the built-in PDF ability for merging, splitting, filling forms or adding page numbers.

## Rules that keep PDFs clean

- **Fonts:** Arial / Helvetica only. Fonts like "system-ui" can embed badly and print as blurry shapes.
- **Symbols:** avoid special glyphs (arrows, check marks, circled numbers) in text. The font may not have
  them. Draw them in the figure, or write the word.
- **Width:** nothing wider than the text column. A table that is too wide makes the whole page shrink.
- **Breaks:** never split a figure, a call-out box or a table row across two pages. Never leave a heading
  alone at the bottom of a page.
- **Page count:** if the document should be one page, check that it is one page.
- **Light colors only:** print uses the light column of the color table.

## Check

Render every page to an image (for example `pdftoppm -png -r 110 file.pdf page`) and look at each one at
full size. Low resolution hides clipped text. Then go through `checklist.md`.
