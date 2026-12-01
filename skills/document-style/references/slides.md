# Slide decks

Use Claude's built-in PowerPoint (pptx) ability. In Claude Code, the `python-pptx` library does the same.

## The rules

- **16:9**, white background, 0.6 inch margins.
- **One message per slide.** The title is that message as a full sentence: "Sign-ups doubled after the
  open day", not "Sign-ups".
- **Body text 20 pt or larger.** If it does not fit at 20 pt, there is too much on the slide. Split it.
- **At most five bullets**, each one line. No paragraphs.
- **A picture beats bullets.** Use a figure (from the `illustrations`, `planning-timelines` or
  `visualization` skill) when the content is a sequence, a comparison, a structure or a trend.
- **One accent color**, used for the one thing the audience must look at.
- **Same position for the same thing** on every slide: title top-left, slide number bottom-right in
  Quiet 14 pt, source line bottom-left in Quiet 14 pt.
- No clip art, no stock photos with text on them, no animations or transitions, no shadows or 3-D.

## Layouts

Use only these. They cover almost every deck.

| Layout | Contents |
|---|---|
| Title | Title (40 pt), subtitle line (20 pt Quiet), date. Thin accent rule above the title. |
| Statement | One sentence, 40 pt, centered left. For the main finding. |
| Title + figure | Title, one figure filling the space below, one-line caption. |
| Title + 3 points | Title, three short labeled blocks side by side (heading 24 pt, one line 20 pt). |
| Title + table | Title, a table of at most 6 rows and 5 columns, 16 pt minimum. |
| Next steps | Title "Next steps", a numbered list of actions, each with an owner and a date if one was given. |

## Shape of a deck

1. Title slide.
2. The answer in one Statement slide: what the audience should know or decide.
3. Three to eight slides that support it, one point each.
4. Next steps.

## Steps

1. Write the slide titles first, as a list. Read only the titles: they should tell the whole story.
2. Pick a layout for each slide.
3. Make the figures (as PNG at 2x or SVG) at 16:9 or the space they fill.
4. Build the deck. Set fonts and colors from `design-system.md`.
5. Render every slide to an image and look at each one. Check `checklist.md`.
