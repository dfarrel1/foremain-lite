#!/usr/bin/env python3
"""The JavaScript port in docs/unschmuckify/checker.js must find what the Python checkers find.

    python3 tools/test_unschmuckify_parity.py

Runs skills/unschmuckify-writing/scripts/check and skills/unschmuckify-generated/scripts/check-generated (as
Python modules) and checker.js (with node) over the same texts:
  - every sample in skills/unschmuckify-writing/scripts/tests/corpus.tsv (writing checker);
  - every fixture in skills/unschmuckify-generated/scripts/tests/fixtures/, with the kind and diff size from
    index.tsv (check-generated, its prose pass included), and the writing checker on the same files;
  - every Markdown file of the unschmuckify skills and the page's demo texts (writing checker).
A case passes when both report the same rule ids on the same lines with the same severity. The matched text is
compared too and reported. Exit 1 on any difference; exit 2 if node is not installed.
"""
import glob
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
from importlib.machinery import SourceFileLoader

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SK = os.path.join(ROOT, "skills")


def load(name, path):
    loader = SourceFileLoader(name, path)
    spec = importlib.util.spec_from_loader(name, loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


W = load("pw", os.path.join(SK, "unschmuckify-writing", "scripts", "check"))
G = load("pg", os.path.join(SK, "unschmuckify-generated", "scripts", "check-generated"))
B = load("pb", os.path.join(ROOT, "tools", "build_unschmuckify_page.py"))

NODE_SCRIPT = r"""
const fs = require("fs");
require(process.argv[2]);
const U = require(process.argv[3]);
const cases = JSON.parse(fs.readFileSync(0, "utf8"));
const out = cases.map(c => {
  const r = c.mode === "writing" ? U.checkText(c.text) : U.checkGenerated(c.text, c.kind, c.diff);
  return r.hits.map(h => [h[0], h[1], h[2], h[3]]);
});
process.stdout.write(JSON.stringify(out));
"""


def py_writing(text):
    hits, _ = W.check_text(text)
    return [[h[0], h[1], h[2], h[3]] for h in hits]


def py_generated(text, kind, diff):
    hits, _ = G.check(text, kind, diff)
    hits += G.prose_fails(W, text)
    hits.sort(key=lambda h: (h[0], h[1] != G.FAIL))
    return [[h[0], h[1], h[2], h[3]] for h in hits]


def main():
    node = shutil.which("node")
    if not node:
        print("parity: node is not installed, so the JavaScript port cannot be run; install Node.js 18 or later")
        return 2
    cases = []
    for line in open(os.path.join(SK, "unschmuckify-writing", "scripts", "tests", "corpus.tsv"), encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        rule, _origin, text = line.rstrip("\n").split("\t", 2)
        cases.append({"name": f"corpus: {text[:50]}", "mode": "writing", "text": text})
    fix = os.path.join(SK, "unschmuckify-generated", "scripts", "tests", "fixtures")
    index = B.gen_index()
    for path in sorted(glob.glob(os.path.join(fix, "*.md"))):
        name = os.path.basename(path)
        text = open(path, encoding="utf-8").read()
        kind, diff = index.get(name, (G.guess_kind(path, text), None))
        cases.append({"name": f"generated: {name}", "mode": "generated", "text": text, "kind": kind, "diff": diff})
        cases.append({"name": f"writing on fixture: {name}", "mode": "writing", "text": text})
    for path in sorted(glob.glob(os.path.join(SK, "**", "*.md"), recursive=True) + [os.path.join(ROOT, "README.md")]
                       + glob.glob(os.path.join(ROOT, "docs", "unschmuckify", "demo", "*.md"))):
        cases.append({"name": f"writing: {os.path.relpath(path, ROOT)}", "mode": "writing",
                      "text": open(path, encoding="utf-8").read()})

    with tempfile.TemporaryDirectory() as d:
        rules = os.path.join(d, "rules.js")
        with open(rules, "w", encoding="utf-8") as f:
            f.write(B.rules_js())   # built fresh from the Python, so a stale rules.js cannot hide a difference
        runner = os.path.join(d, "run.js")
        with open(runner, "w", encoding="utf-8") as f:
            f.write(NODE_SCRIPT)
        r = subprocess.run([node, runner, rules, os.path.join(ROOT, "docs", "unschmuckify", "checker.js")],
                           input=json.dumps(cases), capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stderr)
        print("parity: FAIL (node exited with an error)")
        return 1
    js = json.loads(r.stdout)

    ids_bad, text_bad, hits = [], [], 0
    for c, got in zip(cases, js):
        want = py_writing(c["text"]) if c["mode"] == "writing" else py_generated(c["text"], c["kind"], c["diff"])
        hits += len(want)
        if [h[:3] for h in want] != [h[:3] for h in got]:
            ids_bad.append((c["name"], want, got))
        elif want != got:
            text_bad.append((c["name"], want, got))
    for name, want, got in ids_bad + text_bad:
        print(f"DIFF {name}")
        print(f"  python: {want}")
        print(f"  js:     {got}")
    n_corpus = sum(1 for c in cases if c["name"].startswith("corpus"))
    n_gen = sum(1 for c in cases if c["mode"] == "generated")
    verdict = "PASS" if not ids_bad and not text_bad else "FAIL"
    print(f"parity: {verdict}: {len(cases)} texts ({n_corpus} corpus samples, {n_gen} generated fixtures, "
          f"{len(cases) - n_corpus - n_gen} other), {hits} hits; {len(ids_bad)} differ in rule ids or lines, "
          f"{len(text_bad)} in matched text only")
    return 0 if verdict == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
