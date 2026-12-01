---
name: document-style
description: A house design system (colors, fonts, sizes, spacing, page layout) and the steps to make polished Word documents, PDFs and slide decks in it. Use whenever someone asks for a report, memo, letter, handout, proposal, Word document, PDF, slide deck or presentation, or asks to make a document look more professional. Use it together with Claude's built-in Word (docx), PowerPoint (pptx) and PDF abilities.
---

# Document style

Every document, PDF and slide deck uses one small design system, so that everything looks like it came
from the same careful hand. The full values are in `references/design-system.md`. Read it before you
produce any file.

## Before you write

1. Say in one sentence what the document is for and who will read it. If the person did not say, ask once.
2. Pick the format from what the reader will do with it:
   - read and edit it → Word document (.docx);
   - read it, print it or receive it by email → PDF;
   - see it on a screen while someone talks → slides (.pptx);
   - one page that must be understood in one minute → use the `one-pager` skill.
3. Write the content first, in plain words (see the `unschmuckify` skill). Then apply the style.

## The rules that matter most

- **One font family, two weights.** Arial (or Helvetica). Regular for text, bold for headings.
- **One accent color.** Deep teal `#0B5A72` for headings, rules and the one thing that matters. Everything
  else is near-black text on white, with light grey panels.
- **Status colors only mean status.** Green = done or good, amber = needs attention, red = a problem.
  Never use them for decoration. Always write the status word next to the color.
- **Titles state the point.** "Volunteers doubled in spring", not "Volunteer update".
- **Generous white space.** Margins 2.5 cm (1 inch). Space above a heading is twice the space below it.
- **Short blocks.** Paragraphs of three sentences or fewer. Lists for lists. Tables for comparisons.
- **Every figure has a title that states its finding and a one-line caption.**

## Making the file

- **Word:** use the built-in docx ability. Set the styles from `references/design-system.md` (Title,
  Heading 1, Heading 2, Normal, Caption) instead of formatting text by hand. Steps: `references/word.md`.
- **PDF:** build it from the Word document or from an HTML page with the same values. Steps:
  `references/pdf.md`.
- **Slides:** use the built-in pptx ability, 16:9. One message per slide, its title states that message.
  Steps and slide layouts: `references/slides.md`.

## Check before handing over

Render the file to images (one per page or slide) and look at every one. Fix anything that fails the
checklist in `references/checklist.md`, then render again. Do not hand over a file you have not looked at.
