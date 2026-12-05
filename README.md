# foremAIn-lite

Claude skills that make reports, one-page briefs, slide decks, timelines, charts and illustrations in one
designed house style, and check every page before you see it.

Landing page with a gallery of genuine outputs: https://dfarrel1.github.io/foremain-lite/

Each skill carries a small Python kit. Claude writes the content, the kit lays it out at exact positions
with bundled open fonts (Source Serif 4, IBM Plex), and refuses to write a page, slide or figure that
fails a check: text under the minimum size, text on text, a label across a box edge or on a drawing, a
line through a word, low contrast, a document over its page limit, a heading stranded at the foot of a
page. Then Claude looks at the rendered pages and fixes what it sees.

## Install in the Claude app (desktop or claude.ai)

1. **Download** `foremain-lite-all-skills.zip` from the
   [latest release](https://github.com/dfarrel1/foremain-lite/releases/latest/download/foremain-lite-all-skills.zip)
   and double-click it. You get a folder with one zip file per skill.
2. **Open Settings.** Click your name or initials in the lower-left corner, then **Settings**.
3. **Turn on code execution.** Under **Capabilities**, switch on **Code execution and file creation**.
4. **Upload the skills.** In the **Skills** section, click **Upload skill** and choose a zip file. Repeat
   for each skill you want, and check each switch is on.
5. **Use them.** Start a new chat and ask, for example "Make a one-page brief about our spring
   fundraiser". Claude picks the right skill by itself.

## Install in Claude Code

```
/plugin marketplace add dfarrel1/foremain-lite
/plugin install foremain-lite@foremain-lite
```

## The skills

| Skill | Makes | Tool |
|---|---|---|
| `document-style` | Reports, proposals, memos, letters as a typeset, checked PDF from Markdown | `scripts/build_doc.py` |
| `one-pager` | A one-page brief: the message, the ask, three numbers, one figure; exactly one page | `scripts/build_doc.py --pages 1` |
| `decks` | A native .pptx (editable charts and tables) and a matching PDF from one outline; 11 layouts | `scripts/build_deck.py` |
| `illustrations` | Process, structure, before-and-after and isometric figures at exact positions | `house.figures`, `house.iso` |
| `planning-timelines` | Gantt, swimlane, milestones, a single day or a roadmap from a table | `scripts/make_timeline.py` |
| `visualization` | The right chart for the question: the finding as title, one highlight, direct labels | `scripts/make_chart.py` |
| `write-for-the-reader` | Plans any document so it does what was asked and a newcomer can follow it | |
| `ascii-art` | Card art and box-and-arrow diagrams as text (Markdown, READMEs, PR text, chat) that line up in every terminal; a picture that still fails after real effort is reported FAILED | `scripts/check_ascii_art.py` |
| `unschmuckify` | Stops AI agents from doing shoddy work, the kind that is painful to read or use and the kind that breaks; a router over six subskills: writing, documents, UI and figures, code, systems design, generated PR and changelog text | one checker per subskill |

What to ask for, for example:

- "Turn these notes into a three-page proposal for the owners, as a PDF."
- "Make a one-page brief asking the council for $350 for the shed roof."
- "Make a 9-slide deck for the members' meeting."
- "Draw how the seed library works, and what the seed corner looks like."
- "Show the launch plan as of today, with what is late."
- "What is the best way to show these monthly sales? Make it."

## What is in this repository

- `skills/` - the nine skills. Each folder has a short `SKILL.md`, `references/` with the detail and
  `scripts/` with the tools. Each works uploaded on its own.
- `kit/house/` - the shared layout and checking kit (`tokens`, `scene`, `figures`, `timeline`, `iso`,
  `deck`, `doc`, `pdfcheck`) and `kit/cli/` - the command-line tools. `tools/sync_kit.py` copies them into
  every skill that uses them; CI fails if a copy differs.
- `examples/gallery/` - genuine outputs: each was made by a fresh Claude session given only one skill's
  folder and a short brief about a made-up subject. `examples/build_gallery.py` rebuilds every one from
  its source; CI runs it on every change.
- `docs/` - the landing page; `docs/build.py` checks its numbers against the tree.
- `crates/unschmuckify/` - the six unschmuckify checkers in Rust: one binary, and per-skill WebAssembly
  builds that each skill ships as `scripts/unschmuckify.wasm.gz`. See its README.

The layout tools need Python with `reportlab`, `python-pptx`, `pymupdf` and `pillow` (present in the
Claude app's code sandbox; elsewhere `pip install reportlab python-pptx pymupdf pillow`). The unschmuckify
checkers need Node.js 18 or later, or the `unschmuckify` binary from the releases page on your PATH.

## License

MIT or Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`. The bundled fonts are under the
SIL Open Font License: IBM Plex (`OFL-IBM-Plex.txt`) and Source Serif 4 (`OFL-Source-Serif.txt`).
