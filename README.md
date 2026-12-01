# foremAIn-lite

Seven skills that teach Claude to make clear, professional documents in one consistent style: Word
documents, PDFs, slide decks, one-page briefs, planning timelines, diagrams and charts. Install them once in
the Claude app, then ask for a document the way you normally would. Claude follows a set design system
(colors, fonts, spacing), states the point of every page and figure up front, draws figures at exact
positions instead of letting a tool place them, and checks the result by looking at it before handing it
over.

Landing page with examples: https://dfarrel1.github.io/foremain-lite/

## Install in the Claude app (desktop or claude.ai)

1. **Download** `foremain-lite-all-skills.zip` from the
   [latest release](https://github.com/dfarrel1/foremain-lite/releases/latest/download/foremain-lite-all-skills.zip).
   Double-click it to unzip. You get a folder with seven smaller zip files, one per skill.
2. **Open Settings.** In the Claude app or at claude.ai, click your name or initials in the lower-left
   corner, then click **Settings**.
3. **Turn on code execution.** Click **Capabilities**. Make sure **Code execution and file creation** is
   switched on. Skills need it.
4. **Upload the skills.** On the same page, in the **Skills** section, click **Upload skill** and choose one
   of the seven zip files. Repeat for each one you want. Check that each skill's switch is on.
5. **Use them.** Start a new chat and ask for what you need, for example "Make a one-page brief about our
   spring fundraiser". Claude picks the right skill by itself.

## Install in Claude Code

```
/plugin marketplace add dfarrel1/foremain-lite
/plugin install foremain-lite@foremain-lite
```

## The skills and what to ask

### document-style
The house design system, and how to make Word documents, PDFs and slide decks in it.
- "Turn these notes into a two-page report as a Word document."
- "Make a 6-slide deck from this plan for the board meeting."
- "Make this letter look professional and give it to me as a PDF."

### one-pager
One-page briefs and summaries a busy reader understands in a minute.
- "Write a one-page brief asking the council for $350 for the shed roof."
- "Summarize this 20-page report on one page for my manager."
- "Make a one-page fact sheet about our volunteer program."

### planning-timelines
Timelines, schedules, roadmaps and simple Gantt charts.
- "Draw a timeline of our project from January to June with these milestones."
- "Make a roadmap with now, next and later for these ideas."
- "Show these five workstreams as a plan, with what is done and what is late."

### illustrations
Diagrams and figures drawn at exact positions and checked as images.
- "Draw a diagram of how a library book goes from return to the shelf."
- "Make a before-and-after figure of our sign-up process."
- "Illustrate who does what in our event-day setup."

### visualization
Choosing the right picture, and honest, readable charts.
- "What is the best way to show these monthly numbers? Then make it."
- "Make a bar chart of this data for a slide, with the main point as the title."
- "This chart looks cluttered. Fix it."

### write-for-the-reader
Planning a document so it does what was asked and a newcomer can follow it.
- "Before you write, tell me who this proposal is for and what it must achieve."
- "This report is too long and confusing. Restructure it for someone who has five minutes."
- "Turn our meeting notes into a short plan for people who were not there."

### unschmuckify
A final pass that removes filler, jargon, sales voice and other habits that make AI text hard to read.
- "Unschmuckify this email before I send it."
- "This sounds like AI wrote it. Make it plain."
- "Check this announcement for jargon and filler."

## What is in this repository

- `skills/` - the seven skills. Each folder has a short `SKILL.md` and a `references/` folder with the detail.
- `docs/` - the landing page and the example images.
- `examples/build.py` - the code that drew the example figures, as a model of the method.

Shared as is.

License: MIT or Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`.
