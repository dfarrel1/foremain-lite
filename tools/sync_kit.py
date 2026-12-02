#!/usr/bin/env python3
"""Copy the shared kit (kit/house and the command-line tools) into every skill that uses it, so each skill
works when uploaded on its own. --check exits 1 if any copy differs from kit/ (CI runs this)."""
import filecmp
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KIT = os.path.join(ROOT, "kit")
USES = {
    "document-style": ["build_doc.py", "check_pdf.py"],
    "one-pager": ["build_doc.py", "check_pdf.py"],
    "decks": ["build_deck.py", "check_pdf.py"],
    "illustrations": [],
    "planning-timelines": ["make_timeline.py"],
    "visualization": ["make_chart.py"],
}
IGNORE = shutil.ignore_patterns("__pycache__", "*.pyc", ".DS_Store")


def same_tree(a, b):
    d = filecmp.dircmp(a, b, ignore=["__pycache__", ".DS_Store"])
    if d.left_only or d.right_only or d.diff_files or d.funny_files:
        return False
    return all(same_tree(os.path.join(a, s), os.path.join(b, s)) for s in d.common_dirs)


def main():
    check = "--check" in sys.argv
    bad = []
    for skill, tools in USES.items():
        dst = os.path.join(ROOT, "skills", skill, "scripts")
        house = os.path.join(dst, "house")
        if check:
            if not os.path.isdir(house) or not same_tree(os.path.join(KIT, "house"), house):
                bad.append(f"{skill}/scripts/house")
            for t in tools:
                p = os.path.join(dst, t)
                if not os.path.exists(p) or not filecmp.cmp(os.path.join(KIT, "cli", t), p, shallow=False):
                    bad.append(f"{skill}/scripts/{t}")
            continue
        os.makedirs(dst, exist_ok=True)
        if os.path.isdir(house):
            shutil.rmtree(house)
        shutil.copytree(os.path.join(KIT, "house"), house, ignore=IGNORE)
        for t in tools:
            shutil.copy2(os.path.join(KIT, "cli", t), os.path.join(dst, t))
        print("synced", skill)
    if check:
        if bad:
            print("out of date (run python3 tools/sync_kit.py):", *bad, sep="\n  ")
            sys.exit(1)
        print("every skill carries the current kit")


main()
