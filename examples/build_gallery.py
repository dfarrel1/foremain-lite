#!/usr/bin/env python3
"""Rebuild every gallery example from its source with the skills in this repository, and fail if any
build or check fails. The examples were first made by a fresh model given only one skill's folder and a
short brief (examples/gallery/README.md); this script proves the current skills still build them clean.

    python3 examples/build_gallery.py            # builds into a temporary folder, prints PASS / FAIL
    python3 examples/build_gallery.py --keep out # keeps the rebuilt files in ./out
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAL = os.path.join(ROOT, "examples", "gallery")
PY = sys.executable

# Command-line builds for the examples that start from a CSV table (their titles are the ones the model wrote).
CSV_BUILDS = {
    "planning-timelines-A": [
        ["make_timeline.py", "plan.csv", "--form", "gantt", "--start", "2026-04-01", "--end", "2026-09-10",
         "--today", "2026-07-03", "-o", "tidewater", "--title-from", "tidewater"]],
    "planning-timelines-B": [
        ["make_timeline.py", "plan.csv", "--form", "swimlane", "--start", "2027-01-01", "--end", "2027-11-01",
         "-o", "plan", "--title-from", "plan"],
        ["make_timeline.py", "road.csv", "--form", "roadmap", "-o", "roadmap", "--title-from", "roadmap"]],
    "visualization-B": [
        ["make_chart.py", "years.csv", "--kind", "bar", "--highlight", "2026", "--annotate",
         "2026=Online sign-up began", "--source", "Source: school records, 2022-2026 (example data).", "-o", "years",
         "--title-from", "years"],
        ["make_chart.py", "grades.csv", "--kind", "bar", "--highlight", "Grade 6", "--source",
         "Source: fair registration, 2026 (example data).", "-o", "grades", "--title-from", "grades"]],
}


def skill_of(run):
    return run.rsplit("-", 1)[0]


def run_cmd(cmd, cwd):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    ok = p.returncode == 0
    tail = (p.stdout + p.stderr).strip().splitlines()[-3:]
    return ok, tail


def main():
    keep = sys.argv[sys.argv.index("--keep") + 1] if "--keep" in sys.argv else None
    work = os.path.abspath(keep) if keep else tempfile.mkdtemp(prefix="gallery-")
    failures = 0
    for run in sorted(os.listdir(GAL)):
        src = os.path.join(GAL, run)
        if not os.path.isdir(src):
            continue
        dst = os.path.join(work, run)
        if os.path.isdir(dst):
            shutil.rmtree(dst)
        # sources only: scripts, Markdown, outlines and tables; the outputs are rebuilt
        os.makedirs(dst)
        for f in os.listdir(src):
            if f.endswith((".py", ".md", ".csv")) or f == "outline.json":
                shutil.copy2(os.path.join(src, f), dst)
        scripts = os.path.join(ROOT, "skills", skill_of(run), "scripts")
        steps = []
        for f in sorted(os.listdir(dst)):
            if f.endswith(".py"):
                # the example scripts find the skill relative to their own folder: run them in place
                steps.append(([PY, os.path.join(src, f)], dst, f))
        for f in sorted(os.listdir(dst)):
            if f.endswith(".md"):
                steps.append(([PY, os.path.join(scripts, "build_doc.py"), f, "-o", f[:-3] + ".pdf"], dst, f))
            if f == "outline.json":
                steps.append(([PY, os.path.join(scripts, "build_deck.py"), f, "-o", "deck"], dst, f))
        for cmd in CSV_BUILDS.get(run, []):
            cmd = list(cmd)
            name = cmd.pop(cmd.index("--title-from") + 1)
            cmd.remove("--title-from")
            meta = json.load(open(os.path.join(src, name + ".scene.json"), encoding="utf-8"))
            cmd += ["--title", meta["title"], "--alt", meta["alt"]]
            if meta["w"] > 600:
                cmd += ["--width", str(int(meta["w"]))]
            steps.append(([PY, os.path.join(scripts, cmd[0])] + cmd[1:], dst, cmd[1]))
        for cmd, cwd, label in steps:
            if cmd[1].startswith(src):
                # scripts write their outputs to the working folder
                pass
            ok, tail = run_cmd(cmd, cwd)
            print(("PASS " if ok else "FAIL ") + f"{run}/{label}")
            if not ok:
                failures += 1
                print("     " + "\n     ".join(tail))
    print(f"\n{failures} failure(s); rebuilt in {work}")
    if not keep:
        shutil.rmtree(work, ignore_errors=True)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
