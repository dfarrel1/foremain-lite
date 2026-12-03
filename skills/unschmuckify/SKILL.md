---
name: unschmuckify
description: The last pass on writing a person will read. Runs scripts/check, which finds the habits that make AI-written text hard to read (contrast framing like "not just X, but Y", hedging, flattery like "great question", "it's worth noting", lists of three, dash-heavy sentences, summaries that repeat, clever closing lines, needless questions, vague warnings, "honestly" and "to be precise", jargon and sales words) and blocks text that fails until it is rewritten. Use just before handing over any document, email, message, page, slide or figure; when someone says a draft is confusing, full of jargon, too clever or "sounds like AI"; or when asked to make writing plainer.
---
# Unschmuckify

The last pass on finished writing a person will read. Text that fails `scripts/check` is rewritten before it is
handed over. `references/catalog.md` names each habit the checker finds, with a real example, the reason it costs
the reader, the rewrite and its sources. `references/standards.md` gives the rules from the Google, Microsoft,
Apple, US plain language and Economist style guides and Orwell's six rules, each quoted with its source.

## Procedure

1. **Save the draft** as a file, exactly as it will be sent.
2. **Run the checker:** `scripts/check <file>` (Markdown or text; `.html` is read as HTML).
3. **Rewrite every FAIL.** Rewrite the sentence, not only the trigger word. The catalog entry with the same id
   shows a before and after.
4. **Read every WARN.** Keep the sentence only if it is the plainest way to say the fact.
5. **Run the checker again** until it prints `check: PASS`.
6. **Read the checks below**, which no pattern can find.

If code cannot run, read the draft against the catalog by eye, entry by entry. Never hand over text with a FAIL,
and never add an exemption marker (`unschmuck-ok`) to prose; it is only for lines that show a habit on purpose.

## The checks the checker cannot do

1. **Answer first.** The first sentence is the answer, the result or the request.
2. **A newcomer can follow it.** Every name, code and term is one the reader knows or is explained in the text.
3. **Connected.** Each sentence follows from the one before.
4. **True and specific.** Numbers have units and a source. Status words say exactly what state.
5. **No sales voice and no talking down.** Cut `exciting`, `game-changer`, `journey`; `We heard you!` becomes the fact.
6. **One spelling system.** American spelling unless the reader uses another.

## When most lines fail

Rewrite the whole text from its facts: list the facts in the draft (who, what, where, how much, by when),
drop every claim that cannot be checked (`revolutionary`, `meticulous`), and write those facts plainly,
answer first. Never add a fact that was not there. If the reader will need a fact the draft lacks (an
opening date, opening hours, a size), say so in your reply to the person, not in the text.

## Files

| File | What it holds |
|---|---|
| `scripts/check` | The checker. `--list` prints every rule. Exit 1 on any FAIL. |
| `scripts/tests/test_check.py` | Tests against `scripts/tests/corpus.tsv`, a set of bad and good samples. |
| `references/catalog.md` | The habits, one entry per checker rule. |
| `references/standards.md` | The style guide rules, quoted and cited. |
| `references/writing.md` | Sentences and word choice, with everyday examples. |
| `references/documents.md` | Documents, reports, one-pagers, slides. |
| `references/messages.md` | Emails and messages. |
| `references/figures.md` | Figures, charts and tables. |
| `references/words.tsv` | Idioms, slang and sales words the checker warns on, each with its plain wording. |
