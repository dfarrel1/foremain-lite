---
name: unschmuckify
description: A final pass that removes the habits that make AI-written text hard to read - filler, jargon, slogans, sales voice, hedging, invented terms and references only the writer understands. Use just before handing over any document, email, message, page, slide or figure a person will read; when someone says a draft is confusing, full of jargon, too clever or "sounds like AI"; or when asked to make writing plainer. If the draft is already plain, make no change.
---

# Unschmuckify

One pass at the end, on finished work a person will read. It fixes only the lines that fail. If nothing
fails, the answer is "no change".

## The checks

1. **A newcomer can follow it.** Every name, code and term is either something the reader knows or is
   explained in the same text. Nothing that only makes sense to the writer.
2. **Plain words.** No slang dressed up as expertise, no idioms, no made-up terms. Many readers read
   English as a second language.
3. **Connected.** Each sentence follows from the one before.
4. **Information, not tone.** Cut `to be clear`, `honestly`, slogans, clever closing lines, and the
   second, prettier version of a point already made.
5. **No sales voice.** Cut `exciting`, `seamless`, `game-changer`, `unlock`, `journey`. State what the
   thing is and does.
6. **No reassurance or warmth that reads as talking down.** `We heard you!` becomes the fact.
7. **True and specific.** Numbers have units and a source. Status words say exactly what state.
8. **Shaped for the reader.** The answer first. The length fits the reader's time. No notes to the writer
   left inside the text.
9. **One spelling system.** American spelling unless the reader uses another.

## When most lines fail

Rewrite the whole text from its facts: list the facts in the draft (who, what, where, how much, by when),
drop every claim that cannot be checked ("revolutionary", "meticulous"), and write those facts plainly,
answer first. Never add a fact that was not there. If the reader will need a fact the draft lacks (an
opening date, opening hours, a size), say so in your reply to the person, not in the text.

## Scan (optional)

If code can run, `scripts/scan <file>` lists phrases from `references/words.tsv` with their plain
replacements, acronyms that are never spelled out, and short codes the reader may not know. Each hit is a
prompt to look, not a verdict: a term that is explained, or a word used in its plain meaning, stays.
Without code, read the draft against `references/words.tsv` by eye.

## Catalogs

Open only the one for the work at hand. Each lists common habits with a bad example and a fix.

| Work | File |
|---|---|
| Sentences and word choice | `references/writing.md` |
| Documents, reports, one-pagers, slides | `references/documents.md` |
| Emails and messages | `references/messages.md` |
| Figures, charts and tables | `references/figures.md` |
