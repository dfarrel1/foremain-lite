"""Isometric illustrations: plain volumes in true 30-degree projection, three-tone faces, fitted to a box.

    from house.scene import Scene
    from house.iso import Iso
    s = Scene(504, 300, title="...", alt="...")
    iso = Iso(s, box=(0, 40, 504, 240))        # the drawing is scaled to fit this box
    iso.plate(0, 0, 10, 6, label="Shed")        # a thin slab: a site, a room, a table
    iso.block(1, 1, 2, 2, 1.2, tone="accent")   # the subject: accent faces
    iso.block(5, 1, 2, 2, 1.2)                  # context: grey faces
    iso.block(8, 1, 1.5, 1.5, 1, tone="ghost")  # planned: dashed outline
    iso.link((2, 2, 1.2), (6, 2, 1.2))          # a connection between two tops
    iso.callout((2, 2, 1.2), "Seed trays", dx=-30, dy=-40)
    iso.draw()                                  # sorts back to front and draws into the Scene

World axes: x runs down-right, y runs down-left, z runs up. Units are arbitrary; draw() picks the scale.
Rules: one identifying detail per volume at most, accent only on the subject, planned things as ghosts,
at most about six labels, every label on a leader line with a halo.
"""
import math

from .tokens import SCALE_FIG

COS, SIN = math.cos(math.radians(30)), math.sin(math.radians(30))

FACES = {  # tone -> (top, left face, right face, edge, dash)
    "plain": ("iso-top", "iso-left", "iso-right", "iso-edge", None),
    "accent": ("accent-mid", "accent", "accent-dark", "accent-dark", None),
    "deep": ("accent", "accent-deep", "accent-deep", "accent-deep", None),
    "good": ("good-soft", "good", "good", "good", None),
    "mute": ("mute-soft", "mute-soft", "mute", "line", None),
    "ghost": ("paper", "paper", "paper", "line", (3, 2.5)),
    "plate": ("plate", "plate-side", "plate-front", "iso-edge", None),
}


class Iso:
    def __init__(self, scene, box, max_unit=60):
        self.s, self.box, self.max_unit = scene, box, max_unit
        self.ground, self.links, self.objects, self.labels = [], [], [], []

    @staticmethod
    def project(x, y, z):
        return ((x - y) * COS, (x + y) * SIN - z)

    # ---------------------------------------------------------------- content
    def plate(self, x, y, w, d, h=0.18, tone="plate", label=None, label_at="front"):
        """A thin slab on the ground: a site, a room, a table. Label sits along its front-left edge."""
        self.ground.append(("block", (x, y, 0, w, d, h, tone)))
        if label:
            self.labels.append(("edge", (x, y + d, h, label)))

    def block(self, x, y, z, w, d, h, tone="plain"):
        """A box with its near-bottom corner at (x, y, z) and size w (x), d (y), h (z)."""
        self.objects.append(("block", (x, y, z, w, d, h, tone)))

    def cylinder(self, x, y, z, r, h, tone="plain"):
        """An upright cylinder centred at (x, y) on height z: a tank, a bottle, a silo, a column."""
        self.objects.append(("cyl", (x - r, y - r, z, 2 * r, 2 * r, h, tone)))

    def cube(self, x, y, size=1.0, z=0.18, tone="plain"):
        self.block(x, y, z, size, size, size * 0.9, tone)

    def link(self, a, b, kind="neutral", dashed=False):
        """A connection between two 3-D points, drawn on top of the ground and under the objects."""
        self.links.append((a, b, "control" if dashed else kind))

    def callout(self, at, text, dx=0, dy=-36, sub=None, n=None):
        """A label for the 3-D point `at`, offset (dx, dy) points on the page, joined by a leader line.
        n: a numbered disc instead of text on the drawing (key it in the caption or beside the figure)."""
        self.labels.append(("callout", (at, text, dx, dy, sub, n)))

    # ---------------------------------------------------------------- drawing
    def _all_points(self):
        pts = []
        # (cylinders are bounded by their box, which is close enough for fitting)
        for _, (x, y, z, w, d, h, _t) in self.ground + self.objects:
            for cx in (x, x + w):
                for cy in (y, y + d):
                    for cz in (z, z + h):
                        pts.append(self.project(cx, cy, cz))
        for a, b, _k in self.links:
            pts += [self.project(*a), self.project(*b)]
        return pts

    def _fit(self):
        pts = self._all_points()
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        bx, by, bw, bh = self.box
        ew, eh = max(xs) - min(xs), max(ys) - min(ys)
        u = min(bw / ew, bh / eh, self.max_unit)
        ox = bx + (bw - ew * u) / 2 - min(xs) * u
        oy = by + (bh - eh * u) / 2 - min(ys) * u
        self.u, self.ox, self.oy = u, ox, oy

    def P(self, x, y, z):
        X, Y = self.project(x, y, z)
        return (self.ox + X * self.u, self.oy + Y * self.u)

    def _block(self, x, y, z, w, d, h, tone, kind="solid"):
        top, left, right, edge, dash = FACES[tone]
        P = self.P
        sw = 0.8
        # left-facing side (the face at y + d), right-facing side (the face at x + w), then the top
        self.s.poly([P(x, y + d, z), P(x + w, y + d, z), P(x + w, y + d, z + h), P(x, y + d, z + h)],
                    fill=left, stroke=edge, sw=sw, dash=dash, kind=kind)
        self.s.poly([P(x + w, y, z), P(x + w, y + d, z), P(x + w, y + d, z + h), P(x + w, y, z + h)],
                    fill=right, stroke=edge, sw=sw, dash=dash, kind=kind)
        self.s.poly([P(x, y, z + h), P(x + w, y, z + h), P(x + w, y + d, z + h), P(x, y + d, z + h)],
                    fill=top, stroke=edge, sw=sw, dash=dash, kind=kind)

    def _cyl(self, x, y, z, w, d, h, tone, kind="solid"):
        top, left, right, edge, dash = FACES[tone]
        cx, cy, r = x + w / 2, y + d / 2, w / 2
        n = 36
        ring = [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]
        # the visible half of the side runs from angle 45 deg (screen right) to 225 deg (screen left)
        a0, a1 = math.radians(-45), math.radians(135)
        arc = [(cx + r * math.cos(a0 + (a1 - a0) * i / 18), cy + r * math.sin(a0 + (a1 - a0) * i / 18))
               for i in range(19)]
        side = [self.P(px, py, z) for px, py in arc] + [self.P(px, py, z + h) for px, py in reversed(arc)]
        mid = len(arc) // 2
        light = [self.P(px, py, z) for px, py in arc[mid:]] + [self.P(px, py, z + h) for px, py in reversed(arc[mid:])]
        self.s.poly(side, fill=right, stroke=edge, sw=0.8, dash=dash, kind=kind)
        self.s.poly(light, fill=left, stroke=None, kind="decor")
        self.s.poly([self.P(px, py, z + h) for px, py in ring], fill=top, stroke=edge, sw=0.8, dash=dash, kind=kind)

    def _leader_check(self, solids, a, b, text):
        """A leader may leave the volume it labels, but must not cross another volume."""
        from .scene import _point_in_poly, _seg_seg
        own = [sp for sp in solids if _point_in_poly(a[0], a[1], sp["pts"])]
        # the faces of the anchored volume are the ones drawn last among those containing the anchor
        owner = own[-1] if own else None
        for sp in solids:
            if sp is owner or (owner is not None and _same_volume(sp, owner)):
                continue
            pts = sp["pts"]
            n = len(pts)
            if any(_seg_seg(a, b, pts[i], pts[(i + 1) % n]) for i in range(n)):
                self.s._problem(f"the leader line for {text!r} crosses another drawn object; move the label "
                                "or pick an anchor on the side facing the label")
                return

    def draw(self):
        self._fit()
        key = lambda o: (o[1][0] + o[1][1] + o[1][2], o[1][2])  # noqa: E731
        for _, args in sorted(self.ground, key=key):
            self._block(*args, kind="decor")
        for a, b, kind in self.links:
            (x1, y1), (x2, y2) = self.P(*a), self.P(*b)
            self.s.line(x1, y1, x2, y2, kind=kind, decor=True)
        for kind, args in sorted(self.objects, key=lambda o: (o[1][0] + o[1][1], o[1][2])):
            (self._cyl if kind == "cyl" else self._block)(*args)
        ls = SCALE_FIG["label"]
        solids = [it for it in self.s.items if it["t"] == "poly" and it.get("kind") == "solid"]
        sizes = {(round(a[3], 2), round(a[4], 2), round(a[5], 2)) for k, a in self.objects if a[6] in ("accent", "deep")}
        accents = len(sizes)
        if accents > 1:
            self.s._problem(f"{accents} volumes are accent or deep: keep the accent for the one subject "
                            "(a group of identical items counts as one)")
        for kind, args in self.labels:
            if kind == "edge":
                x, y, h, text = args
                X, Y = self.P(x, y, 0)   # the plate's left corner: label sits outside it, to the left
                self.s.text(X - 6, Y + 3, text, ls, "sans", "semibold", "quiet", "end", halo=True)
            else:
                at, text, dx, dy, sub, n = args
                X, Y = self.P(*at)
                tx, ty = X + dx, Y + dy
                self.s.circle(X, Y, 2.2, fill="ink", kind="mark")
                if n is not None:
                    self.s.line(X, Y, tx, ty, stroke="ink", sw=0.7, decor=True)
                    self.s.disc(tx, ty, n)
                    continue
                anchor = "middle" if abs(dx) < 12 else ("start" if dx > 0 else "end")
                hs = SCALE_FIG["head"] - 1
                if anchor == "start":
                    ex, ey = tx - 4, ty - 0.35 * hs
                elif anchor == "end":
                    ex, ey = tx + 4, ty - 0.35 * hs
                else:
                    ex, ey = tx, (ty + 4 + (11 if sub else 0)) if dy < 0 else ty - hs
                self.s.line(X, Y, ex, ey, stroke="ink", sw=0.7, decor=True)
                self._leader_check(solids, (X, Y), (ex, ey), text)
                self.s.text(tx, ty, text, SCALE_FIG["head"] - 1, "sans", "semibold", "ink", anchor, halo=True)
                if sub:
                    self.s.text(tx, ty + 11, sub, ls - 0.5, "sans", "regular", "quiet", anchor, halo=True)


def _same_volume(p, q):
    """Faces of one block share corner points."""
    sp = {(round(x, 1), round(y, 1)) for x, y in p["pts"]}
    sq = {(round(x, 1), round(y, 1)) for x, y in q["pts"]}
    return len(sp & sq) >= 2
