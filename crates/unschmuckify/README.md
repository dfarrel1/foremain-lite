# unschmuckify

The six unschmuckify checkers in one Rust crate: `check` (prose), `check-doc` (document layout), `check-page`
(HTML and SVG), `check-code` (source, CI and dependency files), `check-design` (design documents) and
`check-generated` (PR, commit, changelog, release and status text). The same code builds a native binary and
the WebAssembly each skill ships.

## Run it

```
unschmuckify check reply.md            # or call it by a checker's name: ln -s unschmuckify check
unschmuckify check-generated --kind pr --diff-lines 120 pr-body.md
node wasm/run.mjs check-doc README.md  # the .wasm through Node.js, no other dependency
```

Each skill's `scripts/check*` is a POSIX sh wrapper: it runs `unschmuckify` when it is on PATH, else
`node run.mjs` with the `unschmuckify.wasm.gz` beside it. Output, flags and exit status are the same either
way: 0 when nothing FAILs, 1 when something does, 2 on a usage error.

## Layout

| Path | What it holds |
|---|---|
| `data/<checker>.toml` | Every pattern, severity, threshold, fix hint and help text. The source of truth. |
| `data/words.tsv`, `data/known-terms.tsv` | The jargon list (with plain replacements) and the acronyms that need no definition. |
| `data/html.json` | The HTML5 entity table the HTML reader uses. |
| `src/<checker>.rs` | The logic of each checker: `writing.rs`, `doc.rs`, `page.rs`, `code.rs` and `code_eng.rs`, `design.rs`, `generated.rs`. |
| `src/pyre.rs`, `src/html.rs`, `src/pyast.rs` | Python-compatible regexes on fancy-regex, an HTML tokenizer, the Python parser check-code uses. |
| `src/wasm.rs`, `wasm/run.mjs` | The wasm32 entry point (`us_run`, JSON in and out) and the Node runner. |
| `src/dev/` | `unschmuckify-dev`: builds the page and the per-skill `.wasm.gz`, parity, the trigger test. |
| `tests/` | One test file per checker, over the fixtures in `skills/unschmuckify-*/scripts/tests/`. |

Each checker is a cargo feature (`check-design` pulls in `check-doc`; `check-generated` and `check-page` pull in
`check`), so a skill's `.wasm` carries only what it runs.

## How to add a rule

1. **A pattern rule in the prose checker.** Add a `[[rule]]` to `data/check.toml` with `id`, `severity`
   (`FAIL` or `WARN`), `pattern` and `hint`. Patterns use Python regex syntax and are matched with
   ignore-case and multi-line; `(?-i:...)` makes a part case-sensitive, and a group named `h` marks the part to
   report. Write patterns as TOML literal strings (`'...'` or `'''...'''`), so backslashes stay as typed.
2. **A pattern rule in check-code for C-like files** (js, ts, go, rs, java, kotlin, swift, c, zig): add a
   `[[c_rule]]` to `data/check-code.toml` with `id`, `severity`, `pattern`, `flags` and an optional `label`
   (printed instead of the match). Add the id with its hint as a `[[rule]]` too, if it is new.
3. **A rule with logic** (counts, thresholds, document structure): add the `[[rule]]` entry (with `threshold`,
   the text `--list` prints) to the checker's TOML, put any pattern it needs under `[regex.NAME]`, and write
   the check in that checker's `src/*.rs`, reading the pattern with `data::rx(checker, "NAME")`.
4. **Give it a catalog entry** in the skill's `references/` (`### rule-id: title *(FAIL)*`) and a fixture:
   `bad__<rule-id>__<name>.<ext>` for code, `bad_<rule-id>.md` for documents and designs, a corpus line for
   prose. The tests fail when a rule has no catalog entry or a bad fixture misses its rule.
5. Rebuild what ships, then check:

```
cargo test -p unschmuckify --release
cargo run -p unschmuckify --release --features dev --bin unschmuckify-dev -- wasm
cargo run -p unschmuckify --release --features dev --bin unschmuckify-dev -- parity
cargo run -p unschmuckify --release --features dev --bin unschmuckify-dev -- site build
```

`wasm` rebuilds every skill's `scripts/unschmuckify.wasm.gz` and the page's two; `parity` runs each shipped
`.wasm.gz` through Node against the native checkers on every fixture; `site build` rebuilds
`docs/unschmuckify/` and fails if the page no longer passes its own checkers.

foremAIn's page on these skills (`site/unschmuckify/index.html` in dfarrel1/foremain) carries the same
generated parts: the reply's checker output, the code and design pairs, the Hacker News complaints and the token
cost. After a change here, write them into a foremAIn checkout as well, so the two pages stay in step:

```
cargo run -p unschmuckify --release --features dev --bin unschmuckify-dev -- site build --foremain ../foremain
```

## Release builds

`.github/workflows/unschmuckify.yml` builds static binaries for macOS (arm64, x86_64) and Linux musl (x86_64,
arm64, linked with rust-lld) and the full `.wasm`; `release.yml` attaches them to each release.
