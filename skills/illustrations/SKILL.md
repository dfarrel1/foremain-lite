---
name: illustrations
description: Make clear diagrams and explanatory figures (process steps, how parts fit together, before and after, who does what) by drawing an SVG at fixed coordinates and checking the rendered image. Use whenever someone asks for a diagram, illustration, flowchart, process picture, figure, infographic, "draw how this works", or a picture to go in a document, one-pager or slide.
---

# Illustrations

Good figures are drawn on purpose, not generated. Every box, arrow and label gets an exact position on a
fixed grid. Then the figure is rendered to an image and looked at, and fixed, until nothing is wrong.

## Never use automatic layout

Do not use Graphviz, Mermaid, draw.io or any tool that places boxes for you. Automatic layout makes long,
thin shapes; once fitted to a page or slide, the labels shrink until they cannot be read. Write the SVG
yourself, with positions you chose, sized for where the figure will go.

## Steps

1. **Write the finding as the title.** "Every order is checked twice before it ships", not "Order
   process". If the title needs "and", make two figures.
2. **Write the alt text**: the whole message in one sentence with its key facts.
3. **Pick the form** from the question the reader is asking (`references/forms.md`): steps in order,
   parts inside a whole, before and after, one choice between options, layers, a map with numbered points.
4. **Sketch the grid** on paper or in a comment: how many columns and rows, the size of each box.
   Use the measurements in `references/grammar.md`. Fewer, larger things beat many small ones.
5. **Draw the SVG** with the house colors and Arial. Same kind of thing, same shape, every time.
6. **Render it to PNG and look at it** at the size it will be used (`references/render-and-check.md`).
   List every defect, fix it in the SVG, render again. Stop only when a full look finds nothing.

## The rules that matter most

- Labels five words or fewer. Detail goes in the caption, not the drawing.
- Text never smaller than 13 units at a width of 1000.
- 8 units of clear space between any text and any edge or line.
- One accent color for the thing the figure is about. Status colors only for status, with the word.
- A box inside a box means "is part of". Only draw it if that is true.
- No shadows, gradients, 3-D, clip art, or fake screenshots.

A worked example with its SVG source: `references/example.svg`.
