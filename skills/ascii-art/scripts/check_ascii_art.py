#!/usr/bin/env python3
"""Check text pictures: ASCII art and box-and-arrow diagrams.

Usage:
  check_ascii_art.py [--as markdown|diagram|card] PATH... ('-' reads stdin)

A picture passes only when every character is one column wide in every
terminal and its strokes line up. Each finding prints as
`path:line:col: rule: detail`; exit 1 on any finding, 2 when a file cannot be
read. Markdown files (the default for .md): every fenced block with no
language or a plain-text one is a picture; one that holds a box meets every
rule, any other (a tree, a listing, a screen) meets the lane rule. Other files
are one diagram; `--as card` checks one card picture (56 columns, art rules).

The same rules as `foremain ci ascii-art` in foremAIn.
"""
import os
import sys
import unicodedata

CARD_WIDTH = 56
DOC_WIDTH = 100
VERTICAL = set('|│║┃┆┊╎┇┋')
PICTURE_LANGS = {'', 'text', 'txt', 'ascii', 'diagram', 'plain', 'plaintext'}
RULE_ORDER = ['width', 'tab', 'trailing-space', 'too-wide', 'drift', 'label-touches-stroke',
              'label-crosses-stroke', 'corner', 'open-line', 'open-vertical', 'arrow-head', 'lane-drift']


class Finding:
    def __init__(self, r, c, rule, detail):
        self.line, self.col, self.rule, self.detail = r + 1, c + 1, rule, detail

    def key(self):
        return (self.line, self.col, RULE_ORDER.index(self.rule))

    def __str__(self):
        return f'line {self.line} col {self.col}: {self.rule}: {self.detail}'


def width_problem(ch):
    """Why ch is not one column wide everywhere, or None when it is."""
    cat = unicodedata.category(ch)
    if ch == '\t':
        return None
    if cat in ('Cc', 'Cs', 'Co', 'Cn'):
        narrow = wide = None
    elif cat in ('Mn', 'Me', 'Cf') or unicodedata.combining(ch):
        narrow = wide = 0
    else:
        ea = unicodedata.east_asian_width(ch)
        if ea == 'N' and any(unicodedata.east_asian_width(d) == 'A' for d in unicodedata.normalize('NFD', ch)):
            ea = 'A'  # such as U+2209, an ambiguous character with a combining mark
        narrow = 2 if ea in ('W', 'F') else 1
        wide = 2 if ea in ('W', 'F', 'A') else 1
    if narrow == 1 and wide == 1:
        return None
    cols = lambda w: 'no' if w is None else str(w)
    return (f'U+{ord(ch):04X} {ch!r} is {cols(narrow)} column(s) in most terminals and {cols(wide)} '
            'where East Asian ambiguous characters are wide; use a plain ASCII character')


class Grid:
    def __init__(self, lines, fn=lambda c: c):
        self.rows = [[fn(c) for c in l] for l in lines]

    def at(self, r, c):
        if r < 0 or c < 0 or r >= len(self.rows) or c >= len(self.rows[r]):
            return ' '
        return self.rows[r][c]

    def height(self):
        return len(self.rows)

    def width(self):
        return max((len(r) for r in self.rows), default=0)


def words(row):
    out, c = [], 0
    while c < len(row):
        if row[c].isascii() and row[c].isalpha():
            s = c
            while c < len(row) and row[c].isascii() and row[c].isalpha():
                c += 1
            if c - s >= 2:
                out.append((s, c))
        else:
            c += 1
    return out


def check_art(lines, max_width):
    """Width, tabs, trailing spaces, line width, strokes in one column, words clear of strokes."""
    out = []
    for r, line in enumerate(lines):
        bad = [(c, ch) for c, ch in enumerate(line) if width_problem(ch)]
        if bad:
            c, ch = bad[0]
            d = width_problem(ch)
            if len(bad) > 1:
                d += f' ({len(bad) - 1} more on this line)'
            out.append(Finding(r, c, 'width', d))
        if '\t' in line:
            out.append(Finding(r, line.index('\t'), 'tab',
                               'a tab is 2 to 8 columns depending on the terminal; use spaces'))
        trimmed = line.rstrip(' \t')
        if len(trimmed) < len(line):
            out.append(Finding(r, len(trimmed), 'trailing-space', 'spaces at the end of the line; remove them'))
        if len(line) > max_width:
            out.append(Finding(r, max_width, 'too-wide', f'{len(line)} columns, over the {max_width} allowed'))
    g = Grid(lines)
    v = lambda r, c: g.at(r, c) in VERTICAL
    lone = lambda r, c: v(r, c) and not v(r, c - 1) and not v(r, c + 1)
    for r in range(max(g.height() - 1, 0)):
        for c in range(g.width()):
            if not lone(r, c) or v(r + 1, c):
                continue
            for d in (c - 1, c + 1):
                if lone(r + 1, d) and not v(r, d):
                    out.append(Finding(r + 1, d, 'drift',
                                       f'this stroke continues the one at line {r + 1} col {c + 1} one column off; '
                                       f'put it in col {c + 1}'))
    for r, row in enumerate(g.rows):
        for s, e in words(row):
            word = ''.join(row[s:e])
            if v(r, s - 1) or v(r, e):
                c = s if v(r, s - 1) else e - 1
                out.append(Finding(r, c, 'label-touches-stroke',
                                   f'"{word}" touches a vertical stroke; leave a space between'))
            cross = [c for c in range(s, e) if v(r - 1, c) and v(r + 1, c)]
            if cross:
                out.append(Finding(r, cross[0], 'label-crosses-stroke',
                                   f'"{word}" sits in the column of the stroke above and below it; '
                                   'move the word into its own lane'))
    out.sort(key=Finding.key)
    return out


def lane_starts(g):
    out = []
    for r, row in enumerate(g.rows):
        first = next((i for i, ch in enumerate(row) if ch != ' '), None)
        if first is None:
            continue
        c = first
        while c < len(row):
            if row[c] == ' ':
                s = c
                while c < len(row) and row[c] == ' ':
                    c += 1
                if c - s >= 2 and c < len(row):
                    e = next((x for x in range(c, len(row)) if row[x] == ' '), len(row))
                    out.append((r, c, e))
            else:
                c += 1
    return out


def check_lanes(lines):
    """Columns of text one column off a column a neighbouring line uses (right-aligned columns excepted)."""
    starts = lane_starts(Grid(lines))
    count = {}
    for _, c, _ in starts:
        count[c] = count.get(c, 0) + 1
    at = {(r, c): e for r, c, e in starts}
    out = []
    for r, c, e in starts:
        here = count[c]
        for other in (c - 1, c + 1):
            there = count.get(other, 0)
            near = lambda rr: (rr, other) in at and at[(rr, other)] != e
            beside = (r > 0 and near(r - 1)) or near(r + 1)
            if beside and (there > here or (there == here and other < c)):
                out.append(Finding(r, c, 'lane-drift',
                                   f'this column of text starts at col {c + 1}, {there} other line(s) start it at '
                                   f'col {other + 1}; line them up'))
                break
    return out


ASCII_OF = {}
for _ch in '┌┐└┘├┤┬┴┼╭╮╯╰╔╗╚╝╠╣╦╩╬':
    ASCII_OF[_ch] = '+'
for _ch in '─━═┄┈╌':
    ASCII_OF[_ch] = '-'
for _ch in '│┃║┆┊╎':
    ASCII_OF[_ch] = '|'
for _ch in '▶►→▸':
    ASCII_OF[_ch] = '>'
for _ch in '◀◄←◂':
    ASCII_OF[_ch] = '<'
for _ch in '▼↓▾':
    ASCII_OF[_ch] = 'v'
for _ch in '▲↑▴':
    ASCII_OF[_ch] = '^'


def ascii_grid(lines):
    return Grid(lines, lambda c: ASCII_OF.get(c, c))


def has_box(lines):
    g = ascii_grid(lines)
    return any(g.at(r, c) == '+' and g.at(r, c + 1) == '-' and g.at(r + 1, c) in '|+'
               for r in range(g.height()) for c in range(g.width()))


def check_diagram(lines, max_width):
    """The art rules, the lane rule, and box closure: corners with both edges, lines ending on edges."""
    out = check_art(lines, max_width) + check_lanes(lines)
    g = ascii_grid(lines)
    edge = lambda x: x in '|+'
    hedge = lambda x: x in '-+='
    vert = lambda x: x in '|+v^'
    joint = lambda x: x in '+<>'
    for r, row in enumerate(g.rows):
        for c, ch in enumerate(row):
            if ch != '+':
                continue
            left, right = g.at(r, c - 1), g.at(r, c + 1)
            h = left in '-=' or right in '-='
            vv = vert(g.at(r - 1, c)) or vert(g.at(r + 1, c))
            if h and not vv:
                out.append(Finding(r, c, 'corner', 'this corner has no vertical edge above or below it; close the box '
                                   'or line the edge up with it'))
            elif vv and not h and not joint(left) and not joint(right):
                out.append(Finding(r, c, 'corner',
                                   'this corner has no horizontal edge left or right of it; close the box'))
        c = 0
        while c < len(row):
            if row[c] not in '-=':
                c += 1
                continue
            s = c
            while c < len(row) and row[c] in '-=':
                c += 1
            left, right = g.at(r, s - 1), g.at(r, c)
            structural = lambda x: x in '+|<>'
            if c - s == 1 and not structural(left) and not structural(right):
                continue
            if left.isascii() and left.isalnum() and right.isascii() and right.isalnum():
                continue
            if left in '+|':
                pass
            elif left == '<' and edge(g.at(r, s - 2)):
                pass
            elif left == '<':
                out.append(Finding(r, s - 1, 'arrow-head',
                                   "this arrow head does not touch a box edge; end it on '|' or '+'"))
            else:
                out.append(Finding(r, s, 'open-line',
                                   "this line starts in the open; start it on a box edge ('|' or '+')"))
            if right in '+|':
                pass
            elif right == '>' and edge(g.at(r, c + 1)):
                pass
            elif right == '>':
                out.append(Finding(r, c, 'arrow-head',
                                   "this arrow head does not touch a box edge; end it on '|' or '+'"))
            else:
                out.append(Finding(r, c - 1, 'open-line', "this line ends in the open; end it on a box edge "
                                   "('|' or '+') or an arrow head touching one"))
    for c in range(g.width()):
        r = 0
        while r < g.height():
            if g.at(r, c) != '|':
                r += 1
                continue
            s = r
            while r < g.height() and g.at(r, c) == '|':
                r += 1
            above, below = g.at(s - 1, c), g.at(r, c)
            if above in '+-=':
                pass
            elif above == '^' and hedge(g.at(s - 2, c)):
                pass
            elif above == '^':
                out.append(Finding(s - 1, c, 'arrow-head',
                                   "this arrow head does not touch a box edge; end it on '-' or '+'"))
            else:
                out.append(Finding(s, c, 'open-vertical',
                                   "this vertical line starts in the open; start it on a box edge ('-' or '+')"))
            if below in '+-=':
                pass
            elif below == 'v' and hedge(g.at(r + 1, c)):
                pass
            elif below == 'v':
                out.append(Finding(r, c, 'arrow-head',
                                   "this arrow head does not touch a box edge; end it on '-' or '+'"))
            else:
                out.append(Finding(r - 1, c, 'open-vertical', "this vertical line ends in the open; end it on a box "
                                   "edge ('-' or '+') or an arrow head touching one"))
    seen, uniq = set(), []
    for f in sorted(out, key=Finding.key):
        k = (f.line, f.col, f.rule, f.detail)
        if k not in seen:
            seen.add(k)
            uniq.append(f)
    return uniq


def fenced_blocks(markdown):
    """(first content line from 1, language, lines) of each fenced code block."""
    out, open_ = [], None
    for n, line in enumerate(markdown.split('\n')):
        t = line.lstrip(' ')
        indent = len(line) - len(t)
        fence = ''
        for ch in t:
            if ch in '`~':
                fence += ch
            else:
                break
        is_fence = indent <= 3 and len(fence) >= 3 and len(set(fence)) == 1
        if open_ is None:
            if is_fence:
                lang = (t[len(fence):].split() or [''])[0]
                open_ = (fence, [n + 2, lang, []])
        else:
            f, b = open_
            tt = t.rstrip()
            if is_fence and t.startswith(f) and set(tt) == {f[0]}:
                out.append(tuple(b))
                open_ = None
            else:
                b[2].append(line)
    return out


def picture_blocks(markdown):
    return [b for b in fenced_blocks(markdown) if b[1] in PICTURE_LANGS]


def check_text(text, mode):
    lines = text.split('\n')
    if lines and lines[-1] == '':
        lines.pop()
    if mode == 'card':
        return check_art(lines, CARD_WIDTH), 1
    if mode == 'diagram':
        return check_diagram(lines, DOC_WIDTH), 1
    out, blocks = [], picture_blocks(text)
    for first, _, bl in blocks:
        fs = check_diagram(bl, DOC_WIDTH) if has_box(bl) else check_lanes(bl)
        for f in sorted(fs, key=Finding.key):
            f.line += first - 1
            out.append(f)
    return out, len(blocks)


def walk(p, out):
    if os.path.isdir(p):
        for name in sorted(os.listdir(p)):
            q = os.path.join(p, name)
            if os.path.isdir(q):
                if name.startswith('.') or name in ('target', 'node_modules'):
                    continue
                walk(q, out)
            elif name.endswith('.md'):
                out.append(q)
    else:
        out.append(p)


def main(argv):
    mode = None
    args = list(argv)
    if args[:1] in (['-h'], ['--help']) or not args:
        print(__doc__.strip())
        return 0 if args else 2
    if args[0] == '--as':
        if len(args) < 3 or args[1] not in ('markdown', 'diagram', 'card'):
            print('check_ascii_art: --as takes markdown, diagram or card, then PATH...', file=sys.stderr)
            return 2
        mode, args = args[1], args[2:]
    files = []
    for p in args:
        if p == '-':
            files.append('-')
        elif not os.path.exists(p):
            print(f'check_ascii_art: {p}: no such file', file=sys.stderr)
            return 2
        else:
            walk(p, files)
    pictures = bad = 0
    for f in files:
        try:
            text = sys.stdin.read() if f == '-' else open(f, encoding='utf-8').read()
        except (OSError, UnicodeDecodeError) as e:
            print(f'check_ascii_art: {f}: {e}', file=sys.stderr)
            return 2
        m = mode or ('markdown' if f.endswith('.md') else 'diagram')
        fs, n = check_text(text, m)
        pictures += n
        for x in fs:
            bad += 1
            print(f'{f}:{x.line}:{x.col}: {x.rule}: {x.detail}')
    if bad == 0:
        print(f'ascii-art: {pictures} picture(s) in {len(files)} file(s), no findings')
        return 0
    print(f'ascii-art: FAILED, {bad} finding(s) in {pictures} picture(s)')
    return 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
