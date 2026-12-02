# Gallery

Every folder here is the output of one fresh Claude session. Each session was given only one skill's
folder and a short brief about a made-up subject, and asked to produce the deliverable. The files are as
the session left them, with two exceptions: absolute paths in the scripts were made relative, and the
seed-corner figure (illustrations-A) had its second accent volume set to plain to meet the one-accent
check that was added after the run.

| Folder | Skill | Brief |
|---|---|---|
| decks-A | decks | 8-10 slide team deck for a water bottle launch |
| decks-B | decks | 7-9 slide deck for a community garden's members' meeting |
| document-style-A | document-style | 3-page proposal for a bakery's second shop |
| document-style-B | document-style | 2-page science fair report for the parents' association |
| one-pager-A | one-pager | Call for science fair judges |
| one-pager-B | one-pager | Loan request for the bakery's second shop |
| illustrations-A | illustrations | How a seed library works, and what its corner looks like |
| illustrations-B | illustrations | Sign-up before and after; the fair hall layout |
| planning-timelines-A | planning-timelines | Launch status timeline as of a date |
| planning-timelines-B | planning-timelines | Garden plan by workstream; ideas roadmap |
| visualization-A | visualization | Weekly sales by product |
| visualization-B | visualization | Fair entries over five years and by grade |
| plain-draft | (none) | The one-pager-B brief, made by a fresh session with no skill |
| plain-deck | (none) | The decks-B brief, made by a fresh session with no skill |

`deck-pptx-render.pdf` in decks-B and plain-deck is each session's .pptx rendered by LibreOffice, so the
two PowerPoint files can be compared the same way. `python3 examples/build_gallery.py` rebuilds every
example that has a source (scripts, Markdown, outlines, tables) with the current skills; CI runs it.
