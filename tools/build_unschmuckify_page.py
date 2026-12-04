#!/usr/bin/env python3
"""Build the data behind docs/unschmuckify/ from the unschmuckify skills, so the page matches the tree.

    python3 tools/build_unschmuckify_page.py           write rules.js, data.js, previews/ and the numbers on the page
    python3 tools/build_unschmuckify_page.py --check   change nothing; exit 1 if any of them is out of date

What it writes, all under docs/unschmuckify/:
  rules.js     the patterns of scripts/check and scripts/check-generated, read out of the Python, for checker.js
  data.js      the catalog (every ### entry in the six subskills' references/), the before/after pairs with the
               real checker output for each side, the demo texts, the token cost and the community scan
  previews/    the UI fixtures, copied so the page can show them in sandboxed frames
  index.html   the four numbers (data-measure="..."), the checker output under the first screen, and the footer
               lines from scripts/check and check-page run on the page itself

Inputs that are not in skills/: docs/unschmuckify/demo/ (the reply demo), data/cost.json, data/community.json.
Standard library only. Needs nothing but python3; node is used only by tools/test_unschmuckify_parity.py.
"""
import html
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from importlib.machinery import SourceFileLoader

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SK = os.path.join(ROOT, "skills")
OUT = os.path.join(ROOT, "docs", "unschmuckify")
PAGE = os.path.join(OUT, "index.html")

DOMAINS = [
    # key, subskill, tab label, checker script
    ("writing", "unschmuckify-writing", "Writing", "check"),
    ("documents", "unschmuckify-documents", "Documents", "check-doc"),
    ("ui", "unschmuckify-ui", "UI and illustration", "check-page"),
    ("code", "unschmuckify-code", "Code", "check-code"),
    ("systems", "unschmuckify-systems", "Systems design", "check-design"),
    ("generated", "unschmuckify-generated", "PRs and changelogs", "check-generated"),
]
SUB = {k: s for k, s, _, _ in DOMAINS}
CHECKER = {k: c for k, _, _, c in DOMAINS}

# Before/after pairs per domain: (caption, before, after). A path is relative to the subskill's fixture folder;
# ("catalog", "<rule-id>") takes the first Bad and Fix lines of that catalog entry.
FIX = {
    "documents": "scripts/tests/doc-fixtures",
    "ui": "scripts/tests/page-fixtures",
    "code": "scripts/tests/code-fixtures",
    "systems": "scripts/tests/design-fixtures",
    "generated": "scripts/tests/fixtures",
}
PAIRS = {
    "writing": [
        ("A denial nobody asked for, then the claim", ("catalog", "not-x-but-y"), None),
        ("Two qualifiers in one sentence", ("catalog", "hedge-stack"), None),
        ("A concession before the objection", ("catalog", "agree-then-push-back"), None),
        ("Balance where one option is better", ("catalog", "fake-balance"), None),
    ],
    "documents": [
        ("The same design note, before and after", "demo_before.md", "demo_after.md"),
        ("A summary at the top and the bottom, against a report that states each fact once",
         "bad_summary-sandwich.md", "good_report.md"),
        ("A heading over every sentence, against a runbook with one heading per task",
         "bad_heading-per-sentence.md", "good_runbook.md"),
    ],
    "ui": [
        ("The same build dashboard, before and after", "demo_before.html", "demo_after.html"),
        ("Changes with no baseline, against a change with its period and source",
         "bad_fake_kpi.html", "good_kpi_with_baseline.html"),
        ("Ten fill colors that mean nothing, against a diagram with labeled arrows",
         "bad_svg_rainbow.svg", "good_figure.svg"),
        ("A generated landing page, against a plain one", "bad_llm_landing.html", "good_clean.html"),
    ],
    "code": [
        ("The same loader, before and after", "demo_before.py", "demo_after.py"),
        ("An error dropped, against an error wrapped and returned",
         "bad__swallowed-error__return-nil.go", "good__wrap-error.go"),
        ("Comments that narrate the code, against a comment that says why",
         "bad__narrating-comment__counter.js", "good__why-comment.py"),
        ("Log and raise again, against catching only the expected error",
         "bad__log-and-rethrow__loader.py", "good__narrow-except.py"),
    ],
    "systems": [
        ("The same design proposal, before and after", "demo_before.md", "demo_after.md"),
        ("Three options and no choice, against a design that names its choice and why",
         "bad_options-without-recommendation.md", "good_design.md"),
        ("Architecture named before any load is stated, against a design sized by its numbers",
         "bad_buzzword-architecture.md", "good_design.md"),
    ],
    "generated": [
        ("The same pull request description, before and after", "demo_before_pr.md", "demo_after_pr.md"),
        ("A changelog of commit chores, against one entry per effect",
         "synth_changelog_vague.changelog.md", "synth_changelog_good.changelog.md"),
        ("A commit body that lists files, against one that says what broke and why",
         "real_commit_file_dump.commit.md", "real_commit_good_jdk.commit.md"),
        ("\"Validated.\" with no command, against a test line with the command and result",
         "real_pr_test_theater_validated2.pr.md", "real_pr_good_sync_check.pr.md"),
    ],
}


# The engineering section, right under the first screen: (rule id, kind, title, what breaks, before, after, source).
# Fixture paths are relative to the subskill's fixture folder; the checker output is run when the page is built.
ENGINEERING = [
    ("silent-fallback", "code", "A missing setting falls back to production",
     "A deploy with a missing DATABASE_URL connects to the production default instead of failing at start-up, so a "
     "staging run writes to the production database.",
     "bad__silent-fallback__database-url.py", "good__settings.py",
     "The Twelve-Factor App, the config factor: \u201cstrict separation of config from code\u201d"),
    ("test-weakening", "code", "A test skipped to get a green build",
     "The skipped test was the one that caught a coupon applied twice, and the loosened tolerance accepts a total "
     "that is half wrong. CI turns green and the pricing bug ships.",
     "bad__test-weakening__test_pricing.py", "good__test_pricing.py",
     "Google Testing Blog, Flaky Tests at Google: failures dismissed as flaky that were \u201ca legitimate failure "
     "caused by the code\u201d"),
    ("unpinned-version", "code", "An action pinned to a branch",
     "Whatever is on main of the action runs in your release job, with its secrets. In March 2025 the tags of "
     "tj-actions/changed-files were moved to a commit that printed CI secrets to the logs (CVE-2025-30066).",
     "bad__unpinned-version__workflow.yml", "good__workflow.yml",
     "GitHub Docs, Secure use reference: pin each action to a full commit hash"),
    ("sleep-in-test", "code", "A fixed sleep in place of a wait",
     "On a loaded CI runner the receipt takes longer than 3 seconds, the test fails one run in twenty, and the team "
     "learns to rerun red builds until real failures hide among the flaky ones.",
     "bad__sleep-in-test__checkout.spec.ts", "good__checkout.spec.ts",
     "Martin Fowler, Eradicating Non-Determinism in Tests: \u201cNever use bare sleeps\u201d"),
    ("always-ok-check", "code", "A health check that cannot fail",
     "The database connection dies, the health check still answers 200, and the load balancer keeps sending users "
     "to an instance that can only return errors.",
     "bad__always-ok-check__health.js", "good__health.js",
     "Google's Site Reliability Engineering book, Monitoring Distributed Systems: \u201cwhat\u2019s broken, and why?\u201d"),
    ("retry-masking", "code", "A retry that hides the cause",
     "Five silent attempts turn a rejected upload into a None return 10 seconds later, with no log line saying "
     "why, and the retries add load to a store that is already shedding it.",
     "bad__retry-masking__upload.py", "good__retry-with-cause.py",
     "Google's Site Reliability Engineering book, Addressing Cascading Failures: \u201cAlways use randomized exponential backoff\u201d"),
    ("no-failure-modes", "systems", "A plan that never says what fails",
     "When a published pack maps a field wrongly, nobody has decided how it is caught or how users get back to the "
     "last good version, so the rollback is designed during the incident.",
     "bad_no-failure-modes.md", "good_completion-plan.md",
     "Google's Site Reliability Engineering book, Monitoring Distributed Systems; 12 plan and design files in our sessions had no such section"),
    ("retry-without-budget", "systems", "\u201cIt retries until it succeeds\u201d",
     "When billing slows down, every relay instance retries at once and multiplies the load; billing stays down and "
     "the relay\u2019s memory queue fills and drops webhooks.",
     "bad_retry-without-budget.md", "good_retry-budget.md",
     "Google's Site Reliability Engineering book, Addressing Cascading Failures: \u201cConsider having a server-wide retry budget\u201d"),
]


def load(name, path):
    loader = SourceFileLoader(name, path)
    spec = importlib.util.spec_from_loader(name, loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


def script(key):
    return os.path.join(SK, SUB[key], "scripts", CHECKER[key])


def rel(p):
    return os.path.relpath(p, ROOT)


# ---------------------------------------------------------------- rules.js: the patterns, out of the Python

def _swap(c):
    return c.lower() if c.isupper() else c.upper()


def _fold_case(pat):
    """Expand a case-insensitive pattern holding (?-i:...) groups into one that needs no i flag: every ASCII
    letter outside those groups becomes [xX]. JavaScript has scoped flag groups only in recent engines."""
    out, i, stack, n = [], 0, [], len(pat)
    cs = lambda: any(stack)

    def escape(j):              # -> end index of the escape starting at pat[j] == "\\"
        c = pat[j + 1]
        if c == "u" and j + 2 < n and pat[j + 2] == "{":
            return pat.index("}", j) + 1
        if c == "u":
            return j + 6
        if c == "x":
            return j + 4
        if c == "k":
            return pat.index(">", j) + 1
        return j + 2

    while i < n:
        c = pat[i]
        if c == "\\":
            e = escape(i)
            out.append(pat[i:e])
            i = e
        elif c == "[":
            j = i + 1
            if j < n and pat[j] == "^":
                j += 1
            if j < n and pat[j] == "]":
                j += 1
            body_start = j
            while pat[j] != "]":
                j = escape(j) if pat[j] == "\\" else j + 1
            body = pat[body_start:j]
            head = pat[i:body_start]
            if not cs():
                extra, k = [], 0
                while k < len(body):
                    if body[k] == "\\":
                        k = escape(body_start + k) - body_start
                        continue
                    if k + 2 < len(body) and body[k + 1] == "-" and body[k].isalpha() and body[k + 2].isalpha() \
                            and body[k].isascii() and body[k + 2].isascii():
                        extra.append(_swap(body[k]) + "-" + _swap(body[k + 2]))
                        k += 3
                        continue
                    if body[k].isascii() and body[k].isalpha():
                        extra.append(_swap(body[k]))
                    k += 1
                body = body + "".join(extra)
            out.append(head + body + "]")
            i = j + 1
        elif pat.startswith("(?-i:", i):
            stack.append(True)
            out.append("(?:")
            i += 5
        elif c == "(":
            stack.append(False)
            m = re.match(r"\(\?(?:P?<[A-Za-z_]\w*>|<=|<!|[:=!])?", pat[i:])
            out.append(m.group(0).replace("(?P<", "(?<"))
            i += len(m.group(0))
        elif c == ")":
            stack.pop()
            out.append(c)
            i += 1
        elif c.isascii() and c.isalpha() and not cs():
            out.append("[" + c + _swap(c) + "]")
            i += 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def to_js(rx):
    """A compiled Python pattern as (JavaScript RegExp source, flags)."""
    pat = rx.pattern
    if re.search(r"\(\?[aiLmsux]+[):]", pat) or re.search(r"\(\?-[a-z]*[^i:][a-z]*:", pat) \
            or "\\Z" in pat or "\\A" in pat or "(?P=" in pat:
        raise SystemExit(f"pattern uses a construct with no JavaScript equivalent: {pat[:80]}")
    flags = ""
    pat = re.sub(r"\\U([0-9a-fA-F]{8})", lambda m: "\\u{%X}" % int(m.group(1), 16), pat)
    if "\\u{" in pat or re.search(r"[\U00010000-\U0010FFFF]", pat):
        flags += "u"   # characters beyond U+FFFF need code-point mode
    fold = "(?-i:" in pat and rx.flags & re.I
    pat = _fold_case(pat) if fold else pat.replace("(?P<", "(?<")
    if rx.flags & re.I and not fold:
        flags += "i"
    if rx.flags & re.M:
        flags += "m"
    if rx.flags & re.S:
        flags += "s"
    return pat, flags


def rules_js():
    w = load("uw_check", script("writing"))
    g = load("ug_check", script("generated"))
    known = sorted(w.load_known())
    writing = {
        "rules": [[rid, sev, *to_js(rx), hint] for (rid, sev, rx, hint) in w.COMPILED],
        "hedges": to_js(w.HEDGES)[0],
        "words": [[*to_js(rx), plain] for rx, plain in w.load_words()],
        "known": known,
        "warnCap": w.WARN_CAP,
        "ids": w.rule_ids(),
    }
    names = ["BULLET", "SENT_END", "OPENER_FAIL", "EFFECT", "PATH", "RESTATE", "REASON", "SHA", "TICKET", "SHORT",
             "SHORT_CASE", "EMOJI", "TEMPLATE_HEADS", "EMPTY_BODY", "THEATER", "EVIDENCE", "COMMIT_ENTRY", "VAGUE",
             "VAGUE_SUBJECT", "INFLATED", "FOOTER", "BREAKING", "VERSION_HEAD", "DATE", "STATUS"]
    generated = {
        "rules": [list(r) for r in g.RULES],
        "T": g.T,
        "known": sorted(g.KNOWN),
        "maxWarn": g.MAX_WARN,
        "rx": {n: list(to_js(getattr(g, n))) for n in names},
    }
    body = json.dumps({"writing": writing, "generated": generated}, ensure_ascii=True, indent=None, sort_keys=True)
    return ("/* Generated by tools/build_unschmuckify_page.py from skills/unschmuckify-writing/scripts/check and\n"
            "   skills/unschmuckify-generated/scripts/check-generated. Do not edit; rebuild. */\n"
            "(typeof window !== \"undefined\" ? window : globalThis).UNSCH_RULES = " + body + ";\n")


# ---------------------------------------------------------------- the catalog

HEAD_ID = re.compile(r"^### ([a-z0-9-]+):\s*(.*?)\s*\*\(([^)]*)\)\*\s*$")
HEAD_NUM = re.compile(r"^### (\d+)\.\s*(.*?)(?:\s*\*\(([^)]*)\)\*)?\s*$")
URL = re.compile(r"https?://[^\s`)>\]]+")


def parse_sources(text):
    out = {}
    m = re.search(r"^## Sources\s*$(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not m:
        return out
    items, cur = [], None
    for line in m.group(1).splitlines():
        if line.startswith("- "):
            cur = [line[2:]]
            items.append(cur)
        elif cur is not None and line.startswith("  "):
            cur.append(line.strip())
    for it in items:
        s = " ".join(it)
        mm = re.match(r"((?:\[[^\]]+\](?:,\s*)?)+):\s*(.*)$", s)
        if not mm:
            continue
        tags = re.findall(r"\[([^\]]+)\]", mm.group(1))
        rest = mm.group(2)
        u = URL.search(rest)
        url = u.group(0).rstrip(".,;") if u else ""
        label = URL.sub("", rest).replace("``", "").strip().rstrip(".,;: ").strip()
        label = re.sub(r"\s*`\s*$", "", label)
        for t in tags:
            out[t] = {"tag": t, "label": label, "url": url}
    return out


def md_inline(s):
    """Catalog Markdown to the little HTML the page shows: `code`, *emphasis*, **bold**. Escaped first."""
    s = html.escape(s, quote=False)
    s = re.sub(r"`([^`]+)`", r"<code>\1</code>", s)
    s = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", s)
    s = re.sub(r"(?<![\w*])\*([^*\n]+)\*(?![\w*])", r"<i>\1</i>", s)
    return s


def strip_quotes(s):
    s = s.strip()
    if len(s) >= 2 and s[0] == '"' and s.rstrip(".").endswith('"'):
        return s.rstrip(".")[1:-1]
    return s


def catalog():
    entries = []
    for key, sub, label, _ in DOMAINS:
        refdir = os.path.join(SK, sub, "references")
        files = sorted(f for f in os.listdir(refdir) if f.endswith(".md"))
        texts = {f: open(os.path.join(refdir, f), encoding="utf-8").read() for f in files}
        allsrc = {}
        for f in files:
            allsrc.update(parse_sources(texts[f]))
        for f in files:
            text = texts[f]
            own = parse_sources(text)
            title = re.search(r"^# (.+)$", text, re.M)
            lines = text.split("\n")
            i = 0
            while i < len(lines):
                line = lines[i]
                mi, mn = HEAD_ID.match(line), HEAD_NUM.match(line)
                if not (line.startswith("### ") and (mi or mn)):
                    i += 1
                    continue
                if mi:
                    rid, name, sevtext = mi.group(1), mi.group(2), mi.group(3)
                    checked = True
                else:
                    rid = f"{f[:-3]}-{mn.group(1)}"
                    name, sevtext = mn.group(2), (mn.group(3) or "")
                    checked = False
                body = []
                i += 1
                while i < len(lines) and not lines[i].startswith(("### ", "## ", "# ")):
                    body.append(lines[i])
                    i += 1
                fields, cur = {"bad": [], "breaks": [], "why": [], "fix": [], "keep": []}, None
                for b in body:
                    m = re.match(r"^- (Bad|Before|Breaks|Why|Fix|After)\s*:\s*(.*)$", b)
                    if m:
                        k = {"Before": "bad", "After": "fix"}.get(m.group(1), m.group(1).lower())
                        cur = [m.group(2)]
                        fields[k].append(cur)
                    elif cur is not None and b.startswith("  ") and b.strip():
                        cur.append(b.strip())
                    elif b.strip() and not b.startswith("- "):
                        cur = [b.strip()]
                        fields["keep"].append(cur)
                    else:
                        cur = None
                join = lambda xs: [" ".join(x) for x in xs]
                tags = []
                for t in re.findall(r"\[([^\]]+)\]", "\n".join(body)):
                    for part in re.split(r";\s*", t):
                        if part in (own or allsrc) or part in allsrc:
                            if part not in tags:
                                tags.append(part)
                srcmap = {**allsrc, **own}
                low = sevtext.lower()
                sev = "FAIL" if "fail" in low else "WARN" if "warn" in low else "manual"
                entries.append({
                    "id": rid,
                    "name": md_inline(name.strip()[:1].upper() + name.strip()[1:]),
                    "domain": key,
                    "sev": sev,
                    "sevtext": sevtext if checked else ("manual" + (f"; {sevtext}" if sevtext else "")),
                    "checked": checked,
                    "file": f"skills/{sub}/references/{f}",
                    "section": title.group(1).strip() if title else "",
                    "bad": [md_inline(strip_quotes(x)) for x in join(fields["bad"])],
                    "breaks": [md_inline(x) for x in join(fields["breaks"])],
                    "why": [md_inline(x) for x in join(fields["why"])],
                    "fix": [md_inline(strip_quotes(x)) for x in join(fields["fix"])],
                    "sources": [srcmap[t] for t in tags if t in srcmap],
                })
    return entries


def catalog_pair(rule_id):
    text = open(os.path.join(SK, "unschmuckify-writing", "references", "catalog.md"), encoding="utf-8").read()
    m = re.search(r"^### %s:.*?$(.*?)(?=^### |\Z)" % re.escape(rule_id), text, re.M | re.S)
    bad = re.search(r'^- Bad: "(.+?)"', m.group(1), re.M).group(1)
    fix = re.search(r'^- Fix: "(.+?)"', m.group(1), re.M).group(1)
    return bad, fix


# ---------------------------------------------------------------- running the Python checkers

GEN_INDEX = {}


def gen_index():
    if not GEN_INDEX:
        p = os.path.join(SK, "unschmuckify-generated", FIX["generated"], "index.tsv")
        for line in open(p, encoding="utf-8"):
            if line.startswith("#") or not line.strip():
                continue
            f, kind, diff, _exp, _o = line.rstrip("\n").split("\t")
            GEN_INDEX[f] = (kind, None if diff == "-" else int(diff))
    return GEN_INDEX


def run_checker(key, path, name=None):
    """Run the domain's Python checker on a file as a user would, from the file's folder. -> output text."""
    if name and name != os.path.basename(path):
        with tempfile.TemporaryDirectory() as d:
            p2 = os.path.join(d, name)
            shutil.copyfile(path, p2)
            return run_checker(key, p2)
    cwd, base = os.path.dirname(path), os.path.basename(path)
    args = [sys.executable, script(key)]
    if key == "generated" and base in gen_index():
        kind, diff = gen_index()[base]
        args += ["--kind", kind] + (["--diff-lines", str(diff)] if diff is not None else [])
    args.append(base)
    env = {k: v for k, v in os.environ.items() if k != "UNSCHMUCKIFY"}
    r = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    out = r.stdout.rstrip("\n")
    if not out.splitlines() or not out.splitlines()[-1].startswith(("check", "check-")):
        raise SystemExit(f"{CHECKER[key]} gave no result line for {base}:\n{r.stdout}{r.stderr}")
    return out


def run_text(key, text, name):
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        return run_checker(key, p)


def verdict(out):
    last = out.strip().splitlines()[-1] if out.strip() else ""
    m = re.search(r":?\s(PASS|FAIL)\s", " " + last)
    nf = re.search(r"(\d+) fail", last)
    nw = re.search(r"(\d+) warn", last)
    return {"verdict": m.group(1) if m else "", "fail": int(nf.group(1)) if nf else 0,
            "warn": int(nw.group(1)) if nw else 0}


def lang_of(name):
    ext = name.rsplit(".", 1)[-1]
    return {"md": "markdown", "py": "python", "go": "go", "js": "javascript", "ts": "typescript",
            "html": "html", "svg": "svg", "sh": "shell"}.get(ext, "text")


def pairs(previews):
    out = {}
    for key, sub, label, chk in DOMAINS:
        items = []
        for caption, before, after in PAIRS[key]:
            sides = []
            if isinstance(before, tuple) and before[0] == "catalog":
                bad, fix = catalog_pair(before[1])
                for side, text in (("before", bad), ("after", fix)):
                    name = f"{side}.md"
                    o = run_text(key, text + "\n", name)
                    sides.append({"side": side, "name": name, "lang": "markdown", "text": text, "out": o, **verdict(o)})
                src = f"skills/{sub}/references/catalog.md, entry {before[1]}"
            else:
                for side, fname in (("before", before), ("after", after)):
                    p = os.path.join(SK, sub, FIX[key], fname)
                    text = open(p, encoding="utf-8").read()
                    o = run_checker(key, p)
                    item = {"side": side, "name": fname, "lang": lang_of(fname), "text": text, "out": o, **verdict(o)}
                    if key == "ui":
                        previews[fname] = p
                        item["preview"] = "previews/" + fname
                    sides.append(item)
                src = f"skills/{sub}/{FIX[key]}/"
            items.append({"caption": caption, "source": src, "before": sides[0], "after": sides[1]})
        out[key] = items
    return out


# ---------------------------------------------------------------- the numbers

def list_lines(key):
    r = subprocess.run([sys.executable, script(key), "--list"], capture_output=True, text=True)
    return len([l for l in r.stdout.splitlines() if l.strip()])


def corpus_samples():
    n = 0
    for line in open(os.path.join(SK, "unschmuckify-writing", "scripts", "tests", "corpus.tsv"), encoding="utf-8"):
        if line.strip() and not line.startswith("#"):
            n += 1
    return n


def fixture_files():
    n = 0
    for _, sub, _, _ in DOMAINS:
        tests = os.path.join(SK, sub, "scripts", "tests")
        for d in os.listdir(tests):
            if "fixtures" in d and os.path.isdir(os.path.join(tests, d)):
                n += len([f for f in os.listdir(os.path.join(tests, d)) if not f.endswith(".tsv")])
    return n


def fmt(n):
    return f"{n:,}"


# ---------------------------------------------------------------- the page

def set_measure(page, key, value):
    new, k = re.subn(r'(data-measure="%s"[^>]*>)[^<]*(<)' % re.escape(key), r"\g<1>%s\2" % value, page)
    if k == 0:
        raise SystemExit(f'index.html has no data-measure="{key}"')
    return new


def set_block(page, name, content):
    a, b = f"<!-- gen:{name} -->", f"<!-- /gen:{name} -->"
    i, j = page.find(a), page.find(b)
    if i < 0 or j < 0:
        raise SystemExit(f"index.html has no {a} ... {b} block")
    return page[:i + len(a)] + content + page[j:]


def out_lines_html(out):
    rows = []
    for line in out.splitlines():
        cls = "f" if ": FAIL " in line else "w" if ": WARN " in line else "v" if line.startswith("check") else ""
        rows.append(f'<span class="ln {cls}">{html.escape(line, quote=False)}</span>')
    return "".join(rows)


def page_checks(page_text):
    """Run scripts/check and check-page on the page as it would be written. -> (check line, check-page line)."""
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "index.html")
        with open(p, "w", encoding="utf-8") as f:
            f.write(page_text)
        env = {k: v for k, v in os.environ.items() if k != "UNSCHMUCKIFY"}
        a = subprocess.run([sys.executable, script("writing"), "index.html"], cwd=d, capture_output=True, text=True,
                           env=env).stdout
        b = subprocess.run([sys.executable, script("ui"), "index.html"], cwd=d, capture_output=True, text=True,
                           env=env).stdout
    name = "docs/unschmuckify/index.html"
    la = a.strip().splitlines()[-1].replace("index.html", name)
    lb = b.strip().splitlines()[-1].replace("index.html", name)
    return la, lb, a, b


# ---------------------------------------------------------------- the community and cost sections

def q_inline(s):
    """Escape, then `tell` -> <q>tell</q>: quoted phrases are examples, which the checkers skip."""
    return re.sub(r"`([^`]+)`", r"<q>\1</q>", html.escape(s, quote=False))


def community_html(c, catalog_ids):
    sc = c["scope"]
    themes = sorted(c["themes"], key=lambda t: -t["estimate"])
    for t in themes:
        for r in t["rules"]:
            if r not in catalog_ids:
                raise SystemExit(f"community.json names rule {r}, which no catalog entry has")
    top = [t for t in themes if t["estimate"] >= 10]
    rest = [t for t in themes if t["estimate"] < 10]
    mx = max(t["estimate"] for t in themes)
    rows = []
    for t in top:
        ex = ""
        if t["example"]:
            link = f' <a href="{html.escape(t["thread"])}">thread</a>' if t["thread"] else ""
            ex = f'<span class="ex">{q_inline(t["example"])}{link}</span>'
        by = ("Caught by " + " ".join(f"<code>{r}</code>" for r in t["rules"]) if t["rules"]
              else "No checker rule; the writer checks it by reading")
        w = round(100 * t["estimate"] / mx, 1)
        rows.append(
            f'<div class="bar"><div class="th">{q_inline(t["theme"])}{ex}</div>'
            f'<div><div class="tr"><span class="tk"><span class="fl" style="width:{w}%"></span></span>'
            f'<span class="n">{t["estimate"]}</span></div>'
            f'<div class="by">{by}</div></div></div>')
    rest_txt = "; ".join(f'{q_inline(t["theme"])} ({t["estimate"]})' for t in rest)
    coded = "".join(f'<tr><td>{q_inline(f["form"])}</td><td class="n">{fmt(f["count"])}</td></tr>'
                    for f in c["coded_forms"])
    src = "https://github.com/dfarrel1/foremain-lite/blob/main/" + c["source"]
    return f"""
<h2>Hacker News readers complain about the same shoddy work</h2>
<p class="lead">Of {fmt(sc["unique"])} Hacker News comments read, {fmt(sc["kept"])} complain about AI-written text and {fmt(sc["named_tell"])} of those name a specific problem. Each bar counts the comments that complain about one problem: the keyword matches times the share of a hand-read sample that were real complaints. Beside each bar are the rules that catch it. The examples are paraphrased.</p>
<div class="facts">
<div><b>{fmt(sc["unique"])}</b><span>unique comments read</span></div>
<div><b>{fmt(sc["kept"])}</b><span>complain about AI-written text</span></div>
<div><b>{fmt(sc["coded"])}</b><span>say it in a coded or sarcastic form</span></div>
<div><b>{fmt(sc["on_dev_text"])}</b><span>name a README, PR, commit, changelog or issue</span></div>
</div>
<div class="bars" role="list" aria-label="Comments that complain about each problem, estimated">
{chr(10).join(rows)}
</div>
<p class="note">Fewer than 10 each: {rest_txt}.</p>
<div class="two">
<div>
<h3>{fmt(sc["coded"])} complaints are coded</h3>
<p class="note">Many readers do not name the problem. They answer the writer as if it were the model, or ask it for a poem.</p>
<p class="note">Collected {c["collected"]}. {html.escape(sc["method"], quote=False)} Every count, the searches and the sampled precision are in <a href="{src}">{c["source"]}</a>.</p>
</div>
<table class="t"><thead><tr><th>Form</th><th>Comments</th></tr></thead><tbody>{coded}</tbody></table>
</div>
"""


def code_inline(s):
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", html.escape(s, quote=False))


def cost_html(cost):
    mx = max(p["tokens"] for p in cost["parts"])
    rows = []
    for p in cost["parts"]:
        w = round(100 * p["tokens"] / mx, 1)
        kind = " (written by the model)" if p["kind"] == "out" else ""
        rows.append(f'<div class="bar"><div class="th">{code_inline(p["label"])}{kind}</div><div><div class="tr">'
                    f'<span class="tk"><span class="fl{" model" if p["kind"] == "out" else ""}" style="width:{w}%"></span></span>'
                    f'<span class="n">{fmt(p["tokens"])}</span></div></div></div>')
    rows.append(f'<div class="bar total"><div class="th">Total</div><div><div class="tr"><span></span>'
                f'<span class="n" data-measure="tokens-2">{fmt(cost["total"])}</span></div></div></div>')
    return f"""
<h2>Checking and fixing one PR description takes {fmt(cost["total"])} tokens</h2>
<p class="lead">Measured on {html.escape(cost["measured_on"])}, with the token counts the <code>claude</code> command line reports (model: {html.escape(cost["model"])}). Loading the two skills is most of it. The checker costs no tokens to run; the model reads its output and rewrites only the flagged lines.</p>
<div class="bars" role="list" aria-label="Tokens for each step">
{chr(10).join(rows)}
</div>
<div class="two">
<div>
<h3>Turn it down for work no person reads</h3>
<p class="note">The environment variable <code>UNSCHMUCKIFY</code> sets when the checkers run. Every checker reads it.</p>
</div>
<table class="t"><thead><tr><th>Value</th><th>What runs</th></tr></thead><tbody>
<tr><td><code>final-only</code></td><td>The default. One check, at the end, on the text a person will read.</td></tr>
<tr><td><code>off</code></td><td>Nothing. Each checker prints one line and exits 0. For trusted agents and bulk or mechanical edits.</td></tr>
<tr><td><code>on</code></td><td>Also drafts a person sees before the end, such as a draft sent for review.</td></tr>
</tbody></table>
</div>
<p class="note">How a count was taken: {html.escape(cost["method"], quote=False)}.</p>
"""


def badge(v):
    if v["verdict"] == "PASS" and not v["warn"]:
        return '<span class="vd PASS">PASS</span>'
    if v["verdict"] == "PASS":
        return f'<span class="vd WARN">PASS, {v["warn"]} WARN</span>'
    return f'<span class="vd FAIL">{v["fail"]} FAIL' + (f', {v["warn"]} WARN' if v["warn"] else "") + "</span>"


def engineering_html():
    gh = "https://github.com/dfarrel1/foremain-lite/blob/main/"
    def before_fails(e):
        p = os.path.join(SK, SUB[e[1]], FIX[e[1]], e[4])
        return verdict(run_checker(e[1], p))["fail"] > 0
    cards = []
    for rid, key, title, breaks, before, after, source in sorted(ENGINEERING, key=lambda e: not before_fails(e)):
        sides = []
        for label, fname in (("Before", before), ("After", after)):
            p = os.path.join(SK, SUB[key], FIX[key], fname)
            text = open(p, encoding="utf-8").read().rstrip("\n")
            out = run_checker(key, p)
            sides.append(f'<div class="side"><div class="lab">{label} {badge(verdict(out))} <code>{html.escape(fname)}</code>'
                         f'</div><pre class="code">{html.escape(text, quote=False)}</pre>'
                         f'<pre class="out" data-box="output">{out_lines_html(out)}</pre></div>')
        sev = "FAIL" if verdict(run_checker(key, os.path.join(SK, SUB[key], FIX[key], before)))["fail"] else "WARN"
        kind = "Code" if key == "code" else "Design"
        fixdir = f"skills/{SUB[key]}/{FIX[key]}/"
        cards.append(
            f'<article class="epair"><p class="etag"><span class="sev {sev}">{sev}</span> <code>{rid}</code> '
            f'<span>{kind}, <code>{CHECKER[key]}</code></span></p><h3>{html.escape(title, quote=False)}</h3>'
            f'<p class="breaks"><b>What breaks.</b> {html.escape(breaks, quote=False)}</p>'
            f'<div class="ba">{"".join(sides)}</div>'
            f'<p class="src">Source: {html.escape(source, quote=False)}. Files: <a href="{gh}{fixdir}">{fixdir}</a></p>'
            f'</article>')
    nc = sum(1 for e in ENGINEERING if e[1] == "code")
    return f"""
<h2>Code and designs, judged by what breaks</h2>
<p class="lead">The code and design checkers stop the engineering mistakes AI agents make: a failure that passes silently, a test skipped to go green, a dependency that changes under you, a design with no rollback. Where a mistake can be found mechanically, the checker finds it and CI can block it: <a href="{gh}skills/unschmuckify-code/ci/unschmuckify-code.yml">ci/unschmuckify-code.yml</a> runs <code>check-code</code> on the files a pull request changes and fails the job on any <code>FAIL</code>. Below are {nc} code pairs and {len(ENGINEERING) - nc} design pairs, each with the checker output printed when this page was built.</p>
<div class="epairs">
{chr(10).join(cards)}
</div>
"""


def build():
    """-> {relative path: content (str) or source path to copy (for previews)}."""
    files = {}
    previews = {}
    files["docs/unschmuckify/rules.js"] = rules_js()

    cat = catalog()
    prs = pairs(previews)
    demo = {}
    reply_b = open(os.path.join(OUT, "demo", "reply-before.md"), encoding="utf-8").read()
    reply_a = open(os.path.join(OUT, "demo", "reply-after.md"), encoding="utf-8").read()
    gfix = os.path.join(SK, "unschmuckify-generated", FIX["generated"])
    pr_b = open(os.path.join(gfix, "demo_before_pr.md"), encoding="utf-8").read()
    pr_a = open(os.path.join(gfix, "demo_after_pr.md"), encoding="utf-8").read()
    reply_out_b = run_checker("writing", os.path.join(OUT, "demo", "reply-before.md"), "reply.md")
    demo["reply"] = {"name": "reply.md", "before": reply_b, "after": reply_a,
                     "outBefore": reply_out_b,
                     "outAfter": run_checker("writing", os.path.join(OUT, "demo", "reply-after.md"), "reply.md")}
    kind, diff = gen_index()["demo_before_pr.md"]
    demo["pr"] = {"name": "pr-body.md", "kind": kind, "diff": diff, "before": pr_b, "after": pr_a,
                  "outBefore": run_text("generated", pr_b, "demo_before_pr.md").replace("demo_before_pr.md", "pr-body.md"),
                  "outAfter": run_text("generated", pr_a, "demo_after_pr.md").replace("demo_after_pr.md", "pr-body.md")}
    # run_text drops the --kind/--diff-lines of index.tsv only if the name is unknown; the names above are known.

    cost = json.load(open(os.path.join(OUT, "data", "cost.json"), encoding="utf-8"))
    cost["total"] = sum(p["tokens"] for p in cost["parts"])
    community = json.load(open(os.path.join(OUT, "data", "community.json"), encoding="utf-8"))

    rules_by = {k: list_lines(k) for k, _, _, _ in DOMAINS}
    corpus, fixtures = corpus_samples(), fixture_files()
    numbers = {
        "habits": len(cat),
        "rules": sum(rules_by.values()),
        "tests": corpus + fixtures,
        "tokens": cost["total"],
    }
    domains = []
    for key, sub, label, chk in DOMAINS:
        md = open(os.path.join(SK, sub, "SKILL.md"), encoding="utf-8").read()
        desc = re.search(r"^description:\s*\"?(.*?)\"?\s*$", md, re.M).group(1).replace('\\"', '"')
        domains.append({"key": key, "skill": sub, "label": label, "checker": f"skills/{sub}/scripts/{chk}",
                        "rules": rules_by[key], "habits": len([e for e in cat if e["domain"] == key]),
                        "description": desc})
    data = {
        "numbers": numbers,
        "counts": {"corpus": corpus, "fixtures": fixtures, "rulesBy": rules_by},
        "domains": domains,
        "pairs": prs,
        "catalog": cat,
        "demo": demo,
        "cost": cost,
        "community": community,
    }
    files["docs/unschmuckify/data.js"] = (
        "/* Generated by tools/build_unschmuckify_page.py from skills/unschmuckify*. Do not edit; rebuild. */\n"
        "window.UNSCH_DATA = " + json.dumps(data, ensure_ascii=False, indent=None, sort_keys=True) + ";\n")
    for name, src in previews.items():
        files["docs/unschmuckify/previews/" + name] = ("copy", src)

    # the page
    page = open(PAGE, encoding="utf-8").read()
    page = set_measure(page, "habits", fmt(numbers["habits"]))
    page = set_measure(page, "rules", fmt(numbers["rules"]))
    page = set_measure(page, "tests", fmt(numbers["tests"]))
    page = set_measure(page, "tokens", fmt(numbers["tokens"]))
    page = set_measure(page, "habits-2", fmt(numbers["habits"]))
    page = set_measure(page, "corpus", fmt(corpus))
    page = set_measure(page, "fixtures", fmt(fixtures))
    page = set_block(page, "stage-out", out_lines_html(reply_out_b))
    page = set_block(page, "stage-text", html.escape(reply_b.strip(), quote=False))
    vb = verdict(reply_out_b)
    page = set_block(page, "stage-tally", f'<b class="nf">{vb["fail"]} FAIL</b><b class="nw">{vb["warn"]} WARN</b>')
    lst = subprocess.run([sys.executable, script("writing"), "--list"], capture_output=True, text=True).stdout
    bg = ["$ python3 skills/unschmuckify-writing/scripts/check --list"]
    for l in lst.splitlines():
        rid, sev, hint = l.split("\t")
        bg.append(f"{rid:<24}{sev:<11}{hint}")
    bg += ["", "$ python3 skills/unschmuckify-generated/scripts/check-generated pr-body.md",
           demo["pr"]["outBefore"].splitlines()[-1]]
    page = set_block(page, "bgcode", html.escape("\n".join(bg), quote=False))
    keep = [l for l in reply_out_b.splitlines() if ":3: FAIL hedge-stack" in l or ":3: WARN jargon" in l]
    page = set_block(page, "what-out", out_lines_html("\n".join(keep + reply_out_b.splitlines()[-1:])))
    page = set_block(page, "engineering", engineering_html())
    page = set_block(page, "community", community_html(community, {e["id"] for e in cat if e["checked"]}))
    page = set_block(page, "cost", cost_html(cost))
    page = set_measure(page, "tokens-2", fmt(numbers["tokens"]))
    for _ in range(3):   # the footer lines are in <code>, which the checkers skip, so this settles at once
        la, lb, _, _ = page_checks(page)
        new = set_block(page, "footer-checks",
                        f"<code>{html.escape(la, quote=False)}</code><code>{html.escape(lb, quote=False)}</code>")
        if new == page:
            break
        page = new
    files["docs/unschmuckify/index.html"] = page
    return files


def main():
    check = "--check" in sys.argv[1:]
    files = build()
    stale = []
    for relp, content in files.items():
        path = os.path.join(ROOT, relp)
        if isinstance(content, tuple):
            want = open(content[1], "rb").read()
        else:
            want = content.encode("utf-8")
        have = open(path, "rb").read() if os.path.exists(path) else None
        if have != want:
            stale.append(relp)
            if not check:
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "wb") as f:
                    f.write(want)
    prev_dir = os.path.join(OUT, "previews")
    extra = [f for f in os.listdir(prev_dir) if "docs/unschmuckify/previews/" + f not in files] if os.path.isdir(prev_dir) else []
    for f in extra:
        stale.append("docs/unschmuckify/previews/" + f + " (not built from a fixture)")
        if not check:
            os.remove(os.path.join(prev_dir, f))
    page = files["docs/unschmuckify/index.html"]
    la, lb, a, b = page_checks(page)
    bad = []
    if " PASS " not in la + " ":
        bad.append("scripts/check fails on the page:\n" + a)
    if " PASS " not in lb + " ":
        bad.append("check-page fails on the page:\n" + b)
    for ref in re.findall(r'(?:src|href)="([^"#]+)"', page):
        if ref.startswith(("https://", "http://", "mailto:")):
            if not ref.startswith(("https://github.com/dfarrel1/foremain-lite", "https://dfarrel1.github.io/foremain-lite",
                                   "https://news.ycombinator.com/item?id=")):
                bad.append(f"external reference not allowed: {ref}")
        elif not os.path.exists(os.path.normpath(os.path.join(OUT, ref))):
            bad.append(f"missing file: {ref}")
    print(la)
    print(lb)
    if check and stale:
        print("out of date (run python3 tools/build_unschmuckify_page.py): " + ", ".join(stale))
    elif stale:
        print("wrote: " + ", ".join(stale))
    for x in bad:
        print("FAIL " + x)
    ok = not bad and not (check and stale)
    print("RESULT:", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
