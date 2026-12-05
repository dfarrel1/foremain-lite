"""Every picture in good/ passes; every picture in bad/ breaks the rule its
name starts with (<rule>--<what>.txt). Files ending .card.txt are card art,
the rest diagrams. Run: python3 scripts/tests/run.py"""
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(here))
import check_ascii_art as c  # noqa: E402

failed = 0
for kind in ('good', 'bad'):
    d = os.path.join(here, kind)
    for name in sorted(os.listdir(d)):
        mode = 'card' if name.endswith('.card.txt') else 'diagram'
        fs, _ = c.check_text(open(os.path.join(d, name), encoding='utf-8').read(), mode)
        rules = {f.rule for f in fs}
        if kind == 'good' and fs:
            failed += 1
            print(f'FAIL good/{name}: ' + '; '.join(map(str, fs)))
        if kind == 'bad' and name.split('--')[0] not in rules:
            failed += 1
            print(f'FAIL bad/{name}: wanted {name.split("--")[0]}, got {sorted(rules)}')
print(f'ascii-art tests: {"FAILED, " + str(failed) + " picture(s) wrong" if failed else "all pass"}')
sys.exit(1 if failed else 0)
