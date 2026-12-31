# Builds the women the villages offer the dragon, one of their own for each village (after drafts/princess.jpeg: flowing
# hair, a fitted bodice worked with gold, a long pleated gown), and exports them to assets/models/town/NAME.glb.
#   tools/blender/batch.py tools/blender/princess.py       (in a background Blender)
# One mesh each with six materials for its six parts, each about its own joint; src/people.rs moves them:
# 0 bodice (origin at the feet), 1 head (at the neck), 2 arm (at the shoulder, hanging), 3 leg (at the hip, hanging, under
# the gown), 4 the gown standing, 5 the gown sitting side-saddle, both legs over her left side. Front along -Y (+Z in the
# game), 6 a staff in the hand (Eleanor only). Colours are in the vertices. PRINCESS_SHEET=file.png in the environment renders them side by side.
import bpy, math, os, random
from mathutils import Vector, Matrix

NECK, SHOULDER = 1.445, (0.165, 1.375)      # as in src/people.rs


def lin(c): return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)
def mix(a, b, t): return tuple(x + (y - x) * t for x, y in zip(a, b))
def bump(x, w): return math.exp(-(x / w) ** 2)
def ease(a, b, x): x = max(0.0, min(1.0, (x - a) / (b - a))); return x * x * (3 - 2 * x)


class Build:
    """Smooth surfaces: grids of points that share their corners, with a colour for each corner of each face."""
    def __init__(self, seed): self.v, self.f, self.c, self.m, self.mat, self.r = [], [], [], [], 0, random.Random(seed)

    def grid(self, rows, col, close=True, keep=None, crisp=False, lining=False, flip=False):
        """`rows` of points; col(i, j) the colour at row i, column j; keep(i, j) leaves faces out;
        `crisp` gives each face one colour, for embroidery.
        A closed one faces outward whichever way its rows run (a `lining` inward): the game draws only the fronts of faces.
        An open one faces where row and column lead it; `flip` turns it over."""
        base, n = len(self.v), len(rows[0])
        first = len(self.f)
        for r in rows: self.v += [tuple(p) for p in r]
        for i in range(len(rows) - 1):
            for j in range(n if close else n - 1):
                if keep and not keep(i, j): continue
                k = (j + 1) % n
                self.f.append((base + i * n + j, base + i * n + k, base + (i + 1) * n + k, base + (i + 1) * n + j))
                self.c.append([(*lin(col(a, b)), 1) for a, b in (((i, j),) * 4 if crisp else ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)))])
                self.m.append(self.mat)
        if close:
            mid = sum((p for r in rows for p in r), Vector()) / (n * len(rows))
            corners = [[Vector(self.v[k]) - mid for k in f] for f in self.f[first:]]
            volume = sum(a.dot(b.cross(c)) + a.dot(c.cross(d)) for a, b, c, d in corners)
            flip = (volume > 0) == lining
        if flip:
            self.f[first:] = [f[::-1] for f in self.f[first:]]
            self.c[first:] = [c[::-1] for c in self.c[first:]]

    def rings(self, rings, col, n=28, close_ends=False):
        """Around a line of (centre, half width, half depth), standing on Z."""
        rows = [[Vector((x + w * math.cos(math.tau * j / n), y + d * math.sin(math.tau * j / n), z)) for j in range(n)] for (x, y, z), w, d in rings]
        if close_ends: rows = [[sum(rows[0], Vector()) / n] * n] + rows + [[sum(rows[-1], Vector()) / n] * n]
        self.grid(rows, col)

    def ball(self, at, size, col, n=10):
        rows = [[Vector(at) + Vector((size[0] * math.sin(a) * math.cos(b), size[1] * math.sin(a) * math.sin(b), -size[2] * math.cos(a))) for b in [math.tau * j / n for j in range(n)]] for a in [math.pi * i / (n // 2) for i in range(n // 2 + 1)]]
        self.grid(rows, lambda i, j: col)

    def lock(self, pts, width, col, flat=0.55, n=6, steps=7, tip=0.12):
        """A lock of hair (or a cord): along a smooth line through `pts`, tapering to its tip."""
        line = [curve(pts, i / steps) for i in range(steps + 1)]
        rows = []
        for i, p in enumerate(line):
            t = (line[min(i + 1, steps)] - line[max(i - 1, 0)]).normalized()
            out = Vector((p.x, p.y, 0)); out = (out - t * out.dot(t)); out = out.normalized() if out.length > 1e-4 else Vector((0, 1, 0))
            side = t.cross(out).normalized()
            k = i / steps
            w = width * (0.55 + 0.45 * math.sin(math.pi * min(1, k * 1.6 + 0.15))) * (1 - (1 - tip) * ease(0.45, 1, k))
            rows.append([p + side * (w * math.cos(math.tau * j / n)) + out * (w * flat * math.sin(math.tau * j / n)) for j in range(n)])
        rows.append([line[-1]] * n)
        self.grid(rows, lambda i, j: mix(col, (1, 1, 1), 0.10 * math.sin(math.tau * j / n)) if j % 2 else mix(col, (0, 0, 0), 0.12))


def curve(pts, t):
    """Catmull-Rom through the points."""
    p = [Vector(q) for q in pts]; p = [2 * p[0] - p[1]] + p + [2 * p[-1] - p[-2]]
    x = t * (len(p) - 3); i = min(int(x), len(p) - 4); u = x - i
    a, b, c, d = p[i:i + 4]
    return 0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u * u + (3 * b - a - 3 * c + d) * u ** 3)


# ------------------------------------------------------------------------------------------------ who they are
GOLD, SILVER, WHITE = (0.88, 0.68, 0.24), (0.80, 0.84, 0.90), (0.95, 0.93, 0.87)
# skin, lips, eyes, hair and its style; gown, underskirt, trim, sleeve; what she wears on her head, over her shoulders
WOMEN = {
    "maren":   dict(skin=(0.87, 0.67, 0.54), lips=(0.72, 0.30, 0.28), eyes=(0.30, 0.20, 0.10), hair=(0.25, 0.14, 0.08), style="flowing", gown=(0.95, 0.92, 0.83), under=(0.98, 0.96, 0.90), trim=GOLD, crown="circlet", mantle=None),
    "brenna":  dict(skin=(0.93, 0.76, 0.66), lips=(0.78, 0.36, 0.32), eyes=(0.18, 0.42, 0.22), hair=(0.66, 0.24, 0.08), style="braid", gown=(0.10, 0.38, 0.24), under=(0.78, 0.86, 0.66), trim=(0.86, 0.76, 0.42), crown="wreath", mantle=None),
    "elin":    dict(skin=(0.94, 0.79, 0.70), lips=(0.77, 0.40, 0.40), eyes=(0.22, 0.42, 0.66), hair=(0.90, 0.78, 0.50), style="crown", gown=(0.42, 0.62, 0.82), under=(0.90, 0.95, 0.99), trim=SILVER, crown="tiara", mantle=(0.93, 0.94, 0.97)),
    "sunniva": dict(skin=(0.46, 0.28, 0.18), lips=(0.52, 0.20, 0.18), eyes=(0.22, 0.12, 0.06), hair=(0.07, 0.045, 0.04), style="curls", gown=(0.72, 0.12, 0.13), under=(0.95, 0.66, 0.20), trim=GOLD, crown="band", mantle=None),
    "aldith":  dict(skin=(0.88, 0.70, 0.55), lips=(0.70, 0.26, 0.30), eyes=(0.12, 0.09, 0.08), hair=(0.05, 0.05, 0.08), style="straight", gown=(0.25, 0.15, 0.47), under=(0.60, 0.52, 0.82), trim=SILVER, crown="star", mantle=(0.14, 0.09, 0.30)),
    # after drafts/eleonor.jpeg: a gown like embers, a staff that burns
    "eleanor": dict(skin=(0.84, 0.62, 0.48), lips=(0.66, 0.26, 0.22), eyes=(0.55, 0.32, 0.08), hair=(0.36, 0.20, 0.11), style="flowing", gown=(0.80, 0.30, 0.08), under=(0.95, 0.58, 0.20), trim=(0.62, 0.40, 0.18), crown="circlet", mantle=None, staff=True),
}


def head(b, w):
    b.mat = 1
    skin, hair = w["skin"], w["hair"]
    N, R = 48, 32
    c = Vector((0, -0.012, 0.135))                          # the middle of the head over the neck
    def at(i, j, grow=1.0):
        a, t = math.pi * i / R, math.tau * j / N
        x, y, z = math.sin(a) * math.cos(t), math.sin(a) * math.sin(t), -math.cos(a)
        low = max(0.0, -z)
        wx, wy = 0.074 * (1 - 0.40 * low ** 1.7), 0.091 * (1 - 0.18 * low ** 2)
        p = Vector((x * wx, y * wy, z * 0.114))
        front = max(0.0, -y)
        if grow == 1.0 and front > 0:
            p.y -= 0.0165 * bump(p.x, 0.0068) * bump(p.z + 0.020, 0.0125)                          # the nose
            p.y -= 0.0065 * bump(p.x, 0.0050) * bump(p.z - 0.002, 0.018)
            p.y -= 0.006 * bump(p.x, 0.013) * bump(p.z + 0.090, 0.013)                           # the chin
            p.y -= 0.004 * bump(p.x, 0.018) * bump(p.z + 0.054, 0.012)                           # the mouth
            p.y += 0.008 * (bump(p.x - 0.029, 0.014) + bump(p.x + 0.029, 0.014)) * bump(p.z - 0.008, 0.012)
        return c + p * grow
    def face_col(i, j):
        p = at(i, j) - c
        blush = 0.35 * (bump(p.x - 0.042, 0.016) + bump(p.x + 0.042, 0.016)) * bump(p.z + 0.028, 0.016) * (p.y < 0)
        return mix(skin, w["lips"], min(0.4, blush))
    b.grid([[at(i, j) for j in range(N)] for i in range(R + 1)], face_col)
    def on_face(x, z, out=0.0):
        """The point of the face at x, z."""
        best = min((at(i, j) for i in range(R + 1) for j in range(N // 2, N + 1)), key=lambda p: (p.x - x) ** 2 + (p.z - c.z - z) ** 2)
        return Vector((x, best.y - out, c.z + z))
    for s in (-1, 1):
        e = on_face(s * 0.029, 0.006)
        b.ball(e + Vector((0, 0.004, 0)), (0.0155, 0.008, 0.0086), (0.96, 0.95, 0.93))
        b.ball(e + Vector((0, -0.0022, 0)), (0.0074, 0.0042, 0.0080), w["eyes"])
        b.ball(e + Vector((0, -0.0045, 0)), (0.0036, 0.0028, 0.0042), (0.02, 0.02, 0.02))
        dark = mix(hair, (0.05, 0.03, 0.03), 0.6)
        b.lock([e + Vector((-s * 0.015, -0.001, 0.002)), e + Vector((0, -0.006, 0.0105)), e + Vector((s * 0.020, 0.002, 0.0065))], 0.0026, dark, 1.0, 5, 6)     # lashes
        b.lock([e + Vector((-s * 0.013, -0.004, 0.020)), e + Vector((s * 0.003, -0.006, 0.025)), e + Vector((s * 0.020, 0.004, 0.019))], 0.0020, mix(hair, dark, 0.5), 0.6, 5, 6)
        b.ball(c + Vector((s * 0.074, 0.008, -0.012)), (0.008, 0.015, 0.024), skin, 8)
        if w["trim"] == GOLD: b.ball(c + Vector((s * 0.080, 0.002, -0.046)), (0.006, 0.006, 0.012), GOLD, 6)
    m = on_face(0, -0.054)
    b.ball(m + Vector((0, 0.0005, 0.0032)), (0.0185, 0.0055, 0.0042), w["lips"])
    b.ball(m + Vector((0, 0.0, -0.0040)), (0.0150, 0.0065, 0.0052), mix(w["lips"], (1, 0.7, 0.7), 0.15))
    # ---- the hair: a cap that leaves the face free, then its locks
    curls = w["style"] == "curls"
    def cap(i, j):
        t = math.tau * j / N; strand = 1 + 0.010 * math.sin(t * 24 + i * 0.12) + 0.006 * math.sin(t * 9 - i * 0.2)
        return at(i, j, (1.20 if curls else 1.11) * strand) + Vector((0, 0.006, 0.004))
    def covered(i, j):
        z, back = -math.cos(math.pi * (i + 0.5) / R), math.sin(math.tau * (j + 0.5) / N)
        brow = 0.52 if w["style"] != "straight" else 0.36
        return z > brow or (back > -0.62 and z > 0.18) or (back > -0.25 and z > -0.55)
    shade = lambda i, j: mix(hair, (1, 0.95, 0.85), 0.07 + 0.07 * math.sin(math.tau * (j % N) / N * 24 + i * 0.12))
    b.grid([[cap(i, j) for j in range(N)] for i in range(R + 1)], shade, keep=covered)
    root = lambda a, z=0.10: c + Vector((0.080 * math.cos(a), 0.012 + 0.094 * math.sin(a), z - 0.06))
    r = b.r
    if w["style"] == "flowing":             # loose and windblown to one side, long
        for k in range(26):
            a = math.pi * (-0.10 + 1.2 * k / 25); p = root(a, 0.12 - 0.02 * (k % 3)); s = math.cos(a)
            sway = 0.10 + 0.10 * r.random()
            b.lock([p, p + Vector((s * 0.035, 0.05, -0.12)), p + Vector((s * 0.03 + sway * 0.6, 0.085, -0.28)), p + Vector((sway * 1.2, 0.10 + 0.05 * r.random(), -0.42)), p + Vector((sway * 2.1, 0.14 + 0.08 * r.random(), -0.52 - 0.10 * r.random()))], 0.024, mix(hair, (0.6, 0.35, 0.18), 0.18 * r.random()))
        for s in (-1, 1):
            p = c + Vector((s * 0.055, -0.066, 0.070)); b.lock([p, p + Vector((s * 0.030, 0.004, -0.06)), p + Vector((s * 0.034, 0.022, -0.14)), p + Vector((s * 0.050, 0.020, -0.24))], 0.014, hair)
    if w["style"] == "straight":            # like black silk, to the hips, with a fringe
        for k in range(24):
            a = math.pi * (-0.06 + 1.12 * k / 23); p = root(a, 0.11); s = math.cos(a)
            b.lock([p, p + Vector((s * 0.022, 0.035, -0.15)), p + Vector((s * 0.035, 0.065, -0.36)), p + Vector((s * 0.035, 0.085, -0.60 - 0.03 * r.random()))], 0.024, mix(hair, (0.25, 0.25, 0.45), 0.14 * (k % 3)), tip=0.45)
        for k in range(9):
            x = -0.056 + 0.014 * k; p = c + Vector((x, -0.086 + 9 * x * x, 0.078)); b.lock([p, p + Vector((x * 0.08, -0.012, -0.020)), p + Vector((x * 0.12, -0.010, -0.042))], 0.010, hair, tip=0.5)
        for s in (-1, 1):
            p = c + Vector((s * 0.066, -0.050, 0.060)); b.lock([p, p + Vector((s * 0.016, 0.0, -0.08)), p + Vector((s * 0.014, 0.002, -0.20)), p + Vector((s * 0.022, -0.004, -0.34))], 0.015, hair, tip=0.5)
    if w["style"] == "curls":               # a great cloud of curls
        for k in range(210):
            a, z = math.pi * r.uniform(-0.18, 1.18), r.uniform(-0.13, 0.135); wide = 1.05 + 0.75 * r.random() * (0.35 + ease(0.10, -0.10, z))
            f = math.sqrt(max(0.05, 1 - (z / 0.150) ** 2)) if z > 0 else 1.0
            p = c + Vector((0.094 * wide * f * math.cos(a), 0.018 + 0.106 * wide * f * math.sin(a), z)); q = 0.016 + 0.010 * r.random()
            b.ball(p, (q, q, q * 1.15), mix(hair, (0.32, 0.18, 0.10), 0.30 * r.random()), 8)
    if w["style"] in ("braid", "crown"):    # a thick braid over the shoulder, or wound round the head
        def braid(path, n, size, thin):
            for i in range(n):
                t = i / (n - 1); p = curve(path, t); q = size * (1 - thin * t)
                d = (curve(path, min(1, t + 0.02)) - curve(path, max(0, t - 0.02))).normalized(); o = d.cross(Vector((0, 1, 0.3))).normalized()
                b.ball(p + o * q * 0.42 * (-1) ** i, (q, q * 0.85, q * 1.05), mix(hair, (1, 0.9, 0.7), 0.13 * (i % 3)), 8)
        if w["style"] == "braid":
            for k in range(12):
                a = math.pi * (0.02 + 0.96 * k / 11); p = root(a, 0.05); b.lock([p, p.lerp(c + Vector((0.055, 0.09, -0.12)), 0.6) + Vector((0, 0.03, 0)), c + Vector((0.075, 0.065, -0.15))], 0.026, hair, tip=0.5)
            braid([c + Vector((0.065, 0.075, -0.13)), c + Vector((0.125, 0.0, -0.20)), c + Vector((0.115, -0.125, -0.30)), c + Vector((0.085, -0.160, -0.46)), c + Vector((0.075, -0.150, -0.60))], 24, 0.030, 0.45)
            for s in (-1, 1): p = c + Vector((s * 0.055, -0.064, 0.072)); b.lock([p, p + Vector((s * 0.030, 0.000, -0.07)), p + Vector((s * 0.026, 0.004, -0.15)), p + Vector((s * 0.040, -0.006, -0.20))], 0.011, hair)
        else:
            braid([c + Vector((0.082 * math.cos(a), 0.014 + 0.096 * math.sin(a), 0.074 + 0.016 * math.sin(a))) for a in [math.tau * i / 12 for i in range(13)]], 40, 0.0185, 0.0)
            for k in range(14):
                a = math.pi * (0.12 + 0.76 * k / 13); p = root(a, 0.05); s = math.cos(a)
                b.lock([p, p + Vector((s * 0.03, 0.045, -0.13)), p + Vector((s * 0.06, 0.055, -0.28)), p + Vector((s * 0.05 + 0.02 * math.sin(k * 2), 0.085, -0.44 - 0.04 * r.random()))], 0.025, mix(hair, (1, 0.93, 0.75), 0.25 * r.random()))
            for s in (-1, 1): p = c + Vector((s * 0.058, -0.060, 0.066)); b.lock([p, p + Vector((s * 0.026, 0.0, -0.07)), p + Vector((s * 0.018, 0.004, -0.14)), p + Vector((s * 0.034, 0.0, -0.21))], 0.011, hair)
    # ---- what she wears on it
    trim = w["trim"]
    ring = lambda a, z, k=1.0: c + Vector((0.0795 * k * math.cos(a), 0.006 + 0.0985 * k * math.sin(a), z + 0.014 * math.sin(a)))
    if w["crown"] == "wreath":
        for k in range(30):
            a = math.tau * k / 30; b.ball(ring(a, 0.076, 1.03 + 0.03 * (k % 2)), (0.019, 0.019, 0.015), ((0.20, 0.42, 0.16), WHITE, (0.26, 0.50, 0.20), (0.95, 0.60, 0.68), (0.20, 0.42, 0.16), (0.96, 0.82, 0.36))[k % 6], 6)
    else:
        k = 1.13 if curls else 1.03
        thick = 0.013 if w["crown"] == "band" else 0.0055
        n = 36
        rows = [[ring(math.tau * j / n, 0.062 + dz, k + dk) for j in range(n)] for dz, dk in ((-thick, 0), (-thick, 0.045), (thick, 0.045), (thick, 0))]
        b.grid(rows, lambda i, j: mix(trim, w["gown"], 0.75) if w["crown"] == "band" and j % 4 == 0 else trim)
        front = lambda a, z: ring(-math.pi / 2 + a, 0.062 + z, k + 0.05)
        if w["crown"] == "tiara":
            for i in range(-4, 5): h = 0.050 - 0.008 * abs(i); b.lock([front(i * 0.17, 0), front(i * 0.17, h * 0.5), front(i * 0.17, h)], 0.0075, trim, 0.5, 5, 4); b.ball(front(i * 0.17, h), (0.006, 0.006, 0.006), (0.62, 0.82, 0.98), 6)
        b.ball(front(0, -0.004), (0.010, 0.006, 0.013), {"circlet": (0.75, 0.10, 0.14), "band": (0.10, 0.55, 0.45), "tiara": (0.30, 0.55, 0.95), "star": (0.85, 0.92, 1.0)}[w["crown"]], 8)
        if w["crown"] == "star":
            for i in range(8): a = math.tau * i / 8; o = front(0, 0.030); q = 0.032 if i % 2 == 0 else 0.018; b.lock([o, o + Vector((q * 0.5 * math.cos(a), 0, q * 0.5 * math.sin(a))), o + Vector((q * math.cos(a), 0.002, q * math.sin(a)))], 0.0050, trim, 0.6, 5, 4)


def bodice(b, w):
    b.mat = 0
    skin, gown, trim = w["skin"], w["gown"], w["trim"]
    N = 80
    # height, half width, half depth, how far forward
    rough = [(0.90, 0.176, 0.134, 0.0), (0.955, 0.163, 0.125, 0.0), (1.01, 0.134, 0.104, 0.0), (1.06, 0.112, 0.090, 0.0), (1.11, 0.111, 0.090, 0.002), (1.16, 0.120, 0.097, 0.006), (1.21, 0.131, 0.108, 0.012), (1.25, 0.138, 0.114, 0.014), (1.29, 0.141, 0.108, 0.010),
            (1.325, 0.143, 0.094, 0.004), (1.355, 0.143, 0.078, 0.0), (1.38, 0.128, 0.066, -0.002), (1.40, 0.088, 0.056, -0.004), (1.42, 0.053, 0.049, -0.004), (1.445, 0.045, 0.045, -0.002), (1.48, 0.043, 0.043, 0.002), (1.53, 0.044, 0.044, 0.004)]
    line = []                                  # twice as fine, for the embroidery
    for p, q in zip(rough, rough[1:]): line += [p, tuple((x + y) / 2 for x, y in zip(p, q))]
    line.append(rough[-1])
    def col(i, j):
        z = line[i][0]; front = abs((j % N) + 0.5 - 0.75 * N)                                     # columns from the middle of the front
        edge = 1.300 + 0.030 * ease(2, 16, front) if front < 30 else 1.30                          # the neckline: heart-shaped, higher at the sides
        if z > edge: return skin
        if z > edge - 0.022: return trim
        if 1.03 < z < 1.085: return trim if z < 1.045 or z > 1.075 else mix(trim, gown, 0.6 * ((j // 2) % 2))      # the girdle
        if z < 1.03: return gown
        if front < 1 or 10 < front < 12: return trim                                             # a worked panel between two seams
        if front < 10: return trim if (i + int(front)) % 5 == 0 or (i - int(front)) % 5 == 0 else mix(gown, (1, 1, 1), 0.10)
        return mix(gown, trim, 0.75) if front < 32 and i % 4 == 0 and int(front) % 4 == 0 else gown
    b.grid([[Vector((wd * math.cos(math.tau * j / N), -fw + dp * math.sin(math.tau * j / N), z)) for j in range(N)] for z, wd, dp, fw in line], col, crisp=True)
    # a necklace
    for k in range(17):
        a = math.pi * (1.10 + 0.80 * k / 16); drop = 0.030 * math.sin(math.pi * k / 16)
        b.ball((0.070 * math.cos(a), 0.004 + 0.072 * math.sin(a) - drop * 0.6, 1.402 - drop), (0.0045,) * 3, trim, 6)
    b.ball((0, -0.092, 1.360), (0.009, 0.006, 0.013), mix(w["gown"], (1, 1, 1), 0.3) if w["gown"] != WHITE else GOLD, 8)
    if w["mantle"]:                         # a short cloak from the shoulders down the back
        m = w["mantle"]; n = 30
        def cloak(i, j):
            a = math.pi * (-0.10 + 1.20 * j / (n - 1)); t = i / 9; fold = 1 + 0.10 * t * math.sin(j * 1.25)
            return Vector(((0.172 + 0.10 * t) * fold * math.cos(a), 0.02 + (0.105 + 0.16 * t) * fold * math.sin(a), 1.402 - 0.02 * abs(math.cos(a)) - 0.50 * t))
        spark = lambda i, j: trim if i in (0, 9) or (w["crown"] == "star" and (i * 7 + j * 5) % 23 == 0) else mix(m, (0, 0, 0), 0.10 * (j % 2))
        b.grid([[cloak(i, j) for j in range(n)] for i in range(10)], spark, close=False, flip=True)
        b.grid([[cloak(i, j) * 0.995 for j in reversed(range(n))] for i in range(10)], lambda i, j: mix(m, (0, 0, 0), 0.25), close=False, flip=True)
        if w["crown"] == "tiara":           # with a collar of white fur
            for k in range(44): a = math.pi * (-0.22 + 1.44 * (k % 22) / 21); b.ball((0.165 * math.cos(a), 0.012 + 0.098 * math.sin(a), 1.385 + 0.020 * (k // 22) + 0.006 * math.sin(k * 3)), (0.027, 0.027, 0.021), mix(m, (0.75, 0.78, 0.85), 0.35 * b.r.random()), 6)


def arm(b, w):
    b.mat = 2
    skin, gown, trim = w["skin"], w["gown"], w["trim"]
    N = 14
    bend = lambda z: -0.10 * ease(-0.24, -0.58, z)       # a soft bend at the elbow, forward
    line = [(0.010, 0.020), (0.000, 0.038), (-0.03, 0.046), (-0.10, 0.043), (-0.18, 0.038), (-0.25, 0.034), (-0.32, 0.034), (-0.40, 0.030), (-0.48, 0.024), (-0.53, 0.021), (-0.555, 0.024)]
    b.rings([((0, bend(z), z), r, r) for z, r in line], lambda i, j: skin, N, True)
    # the hand
    b.ball((0, bend(-0.58) - 0.006, -0.592), (0.017, 0.028, 0.045), skin, 10)
    for k in range(4): b.lock([(0, bend(-0.6) - 0.026 + 0.013 * k, -0.62), (-0.003, bend(-0.6) - 0.030 + 0.013 * k, -0.655), (-0.010, bend(-0.6) - 0.030 + 0.012 * k, -0.685 + 0.008 * abs(k - 1.4))], 0.0065, skin, 1, 5, 4, 0.6)
    b.lock([(0, bend(-0.58) - 0.028, -0.575), (0, bend(-0.58) - 0.050, -0.600), (-0.004, bend(-0.58) - 0.054, -0.628)], 0.0075, skin, 1, 5, 4, 0.6)
    # the sleeve: a puffed cap, a band, and a long open fall from the elbow
    puff = [(0.034, 0.002), (0.031, 0.026), (0.018, 0.046), (-0.010, 0.058), (-0.045, 0.061), (-0.080, 0.054), (-0.105, 0.043), (-0.125, 0.043)]
    b.rings([((0, 0, z), r, r) for z, r in puff], lambda i, j: trim if i >= 6 else mix(gown, w["under"], 0.55 if j % 2 else 0.0), 18)
    M = 26
    fall = [(-0.225, 0.038, 0.0), (-0.243, 0.040, 0.0), (-0.32, 0.050, 0.02), (-0.42, 0.068, 0.07), (-0.52, 0.088, 0.14), (-0.545, 0.093, 0.16)]
    def drape(i, j, k=1.0):
        z, r, back = fall[i]; a = math.tau * j / M; hang = max(0.0, math.sin(a))                  # longer behind
        pleat = 1 + 0.10 * (i / 5) * math.sin(a * 6)
        return Vector((r * k * pleat * math.cos(a), bend(z) + r * k * pleat * math.sin(a) + back * hang * 0.6, z - back * hang * 1.1))
    silk = mix(w["under"], (1, 1, 1), 0.15)
    b.grid([[drape(i, j) for j in range(M)] for i in range(6)], lambda i, j: trim if i in (0, 4) else silk, crisp=True)
    b.grid([[drape(i, -j, 0.95) for j in range(M)] for i in range(6)], lambda i, j: mix(silk, (0, 0, 0), 0.18), lining=True)


def leg(b, w):
    b.mat = 3
    b.rings([((0, 0, z), r, r) for z, r in [(0.0, 0.075), (-0.2, 0.070), (-0.44, 0.050), (-0.62, 0.050), (-0.84, 0.030)]], lambda i, j: w["skin"], 10, True)
    b.ball((0, -0.045, -0.905), (0.034, 0.095, 0.036), w["trim"], 10)


def staff(b, w):
    """In the hand (its origin): dark twisted wood, a cage of iron at the top, a flame in it."""
    if not w.get("staff"): return
    b.mat = 6
    wood, iron = (0.20, 0.12, 0.08), (0.16, 0.15, 0.16)
    b.rings([((0.008 * math.sin(z * 9), 0.008 * math.cos(z * 9), z), 0.014, 0.014) for z in [-0.70 + 0.1 * i for i in range(17)]], lambda i, j: mix(wood, (0, 0, 0), 0.3 * ((i + j) % 2)), 8, True)
    for k in range(5):
        a = math.tau * k / 5; q = Vector((math.cos(a), math.sin(a), 0))
        b.lock([Vector((0, 0, 0.88)), q * 0.055 + Vector((0, 0, 0.94)), q * 0.050 + Vector((0, 0, 1.02)), q * 0.075 + Vector((0, 0, 1.08))], 0.008, iron, 1, 5, 6, 0.4)
    for size, c, up in ((0.045, (1.0, 0.42, 0.06), 0.0), (0.030, (1.0, 0.80, 0.30), 0.012)):
        b.rings([((0.012 * math.sin(i), 0, 0.95 + up + 0.030 * i), size * s, size * s) for i, s in enumerate((0.3, 0.9, 1.0, 0.75, 0.45, 0.12))], lambda i, j: c, 8, True)


def cloth(w, i, a, rows, front, pattern):
    """The gown's colours: an open overskirt with worked edges over a light underskirt, and bands at the hem."""
    gown, under, trim = w["gown"], w["under"], w["trim"]
    d = abs(a - front)
    d = min(d, 1 - d)
    if i >= rows - 1: return trim
    if d < 0.085: return mix(under, trim, 0.6) if i == rows - 2 and pattern % 3 == 0 else under
    if d < 0.098: return trim
    if i == rows - 2: return trim if pattern % 4 < 2 else gown
    if i == rows - 3 and pattern % 6 == 0: return mix(gown, trim, 0.8)
    return mix(gown, (0, 0, 0), 0.04 * (pattern % 2))


def standing(b, w):
    b.mat = 4
    N, R = 96, 14
    def at(i, j, k=1.0):
        t = i / R; a = math.tau * j / N
        z = 1.045 - 1.035 * t
        r = 0.112 + 0.075 * ease(0, 0.16, t) + 0.215 * t ** 1.35
        pleat = 1 + 0.085 * ease(0.08, 0.7, t) * math.sin(a * 16 + 1.5 * math.sin(a * 3)) + 0.05 * t * math.sin(a * 5 + 1)
        train = 0.30 * max(0.0, math.sin(a)) ** 2 * ease(0.55, 1.0, t)
        return Vector((r * pleat * k * math.cos(a), r * pleat * k * 0.86 * math.sin(a) + train, z))
    b.grid([[at(i, j) for j in range(N)] for i in range(R + 1)], lambda i, j: cloth(w, i, (j + 0.5) / N, R, 0.75, j), crisp=True)


def sitting(b, w):
    """Side-saddle: over her left thigh, down from the knees, the hem blown back a little."""
    b.mat = 5
    N, R = 80, 20
    # the middle of the gown, half its width along the seat's Y, half its thickness
    line = [((0.0, 0.0, 1.045), 0.100, 0.118), ((0.0, 0.005, 0.99), 0.128, 0.150), ((0.03, 0.005, 0.935), 0.160, 0.150), ((0.13, -0.01, 0.905), 0.172, 0.115), ((0.27, -0.03, 0.90), 0.165, 0.095), ((0.39, -0.045, 0.875), 0.160, 0.092),
            ((0.475, -0.045, 0.79), 0.165, 0.094), ((0.515, -0.03, 0.66), 0.185, 0.095), ((0.540, 0.0, 0.50), 0.225, 0.105), ((0.565, 0.045, 0.33), 0.275, 0.115), ((0.600, 0.10, 0.17), 0.330, 0.125)]
    mid = [l[0] for l in line]
    def at(i, j, k=1.0):
        t = i / R; a = math.tau * j / N
        p = curve(mid, t); d = (curve(mid, min(1, t + 0.02)) - curve(mid, max(0, t - 0.02))).normalized()
        x = t * (len(line) - 1); q = min(int(x), len(line) - 2); u = x - q
        wd, th = line[q][1] * (1 - u) + line[q + 1][1] * u, line[q][2] * (1 - u) + line[q + 1][2] * u
        along = Vector((0, 1, 0)); along = (along - d * along.dot(d)).normalized(); out = along.cross(d).normalized()
        pleat = 1 + 0.12 * ease(0.2, 0.9, t) * math.sin(a * 13 + 1.5 * math.sin(a * 2)) + 0.05 * t * math.sin(a * 4)
        flare = Vector((0, 0.10, 0.05)) * max(0.0, math.sin(a)) * ease(0.7, 1, t)
        return p - out * (th * pleat * k * math.cos(a)) + along * (wd * pleat * k * math.sin(a)) + flare
    b.grid([[at(i, j) for j in range(N)] for i in range(R + 1)], lambda i, j: cloth(w, i, (j + 0.5) / N, R, 0.78, j), crisp=True)
    b.grid([[at(i, -j, 0.96) for j in range(N)] for i in range(R - 5, R + 1)], lambda i, j: mix(w["under"], (0, 0, 0), 0.15), lining=True)
    # what is left of it lies behind her on the saddle
    M = 26
    def fall(i, j):
        t, s = i / 8, j / (M - 1) * 2 - 1
        return Vector((s * (0.15 + 0.13 * t) + 0.02, 0.10 + 0.26 * t - 0.05 * s * s, 0.965 - 0.12 * t - 0.16 * t * abs(s) ** 1.5 + 0.012 * math.sin(j * 1.9) * t))
    b.grid([[fall(i, j) for j in range(M)] for i in range(9)], lambda i, j: w["trim"] if i == 8 or j in (0, M - 1) else mix(w["gown"], (0, 0, 0), 0.10 * (j % 2)), close=False)
    b.grid([[fall(i, j) - Vector((0, 0, 0.006)) for j in reversed(range(M))] for i in range(9)], lambda i, j: mix(w["gown"], (0, 0, 0), 0.25), close=False)
    # her ankles and slippers
    for x, y, z in ((0.560, -0.035, 0.12), (0.590, 0.050, 0.10)):
        b.rings([((x, y, z + h), r, r) for h, r in ((0.16, 0.036), (0.06, 0.027), (0.0, 0.028))], lambda i, j: w["skin"], 10, True)
        b.ball((x + 0.008, y - 0.045, z - 0.03), (0.030, 0.088, 0.030), w["trim"], 10)


def material(i):
    m = bpy.data.materials.new(f"Princess{i}"); m.use_nodes = True
    nt = m.node_tree; nt.nodes.clear()
    out, bsdf, col = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeBsdfPrincipled"), nt.nodes.new("ShaderNodeVertexColor")
    col.layer_name = "Col"; bsdf.inputs["Roughness"].default_value = 0.75
    nt.links.new(col.outputs["Color"], bsdf.inputs["Base Color"]); nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return m


for o in list(bpy.data.objects): bpy.data.objects.remove(o)
mats = [material(i) for i in range(7)]
made = {}
for n, (name, w) in enumerate(WOMEN.items()):
    b = Build(700 + n)
    for part in (bodice, head, arm, leg, standing, sitting, staff): part(b, w)
    me = bpy.data.meshes.new(name); me.from_pydata(b.v, [], b.f)
    for m in mats[:7 if w.get("staff") else 6]: me.materials.append(m)
    me.polygons.foreach_set("material_index", b.m); me.polygons.foreach_set("use_smooth", [True] * len(b.f))
    col = me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER")
    col.data.foreach_set("color", [x for f in b.c for q in f for x in q])
    o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o)
    made[name] = (o, b)
    for x in bpy.context.scene.objects: x.select_set(x == o)
    bpy.context.view_layer.objects.active = o
    bpy.ops.export_scene.gltf(filepath=os.path.abspath(f"assets/models/town/{name}.glb"), use_selection=True, export_format="GLB", export_yup=True, export_vertex_color="MATERIAL", export_tangents=False, export_skins=False, export_animations=False, export_extras=False)
    print(name, sum(len(f) - 2 for f in b.f), "triangles")

sheet = os.environ.get("PRINCESS_SHEET")
if sheet:
    def put(name, parts, x, turn, tilt=0.35):
        """The parts put together as the game does."""
        o, b = made[name]
        for part, at, side, rot in parts:
            sel = [i for i, m in enumerate(b.m) if m == part]
            me = bpy.data.meshes.new("p"); me.from_pydata(b.v, [], [b.f[i] for i in sel]); me.materials.append(mats[0])
            me.polygons.foreach_set("use_smooth", [True] * len(sel))
            c = me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER"); c.data.foreach_set("color", [v for i in sel for q in b.c[i] for v in q])
            q = bpy.data.objects.new("p", me); bpy.context.scene.collection.objects.link(q)
            q.matrix_world = Matrix.Translation((x, 0, 0)) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Translation(at) @ Matrix.Rotation(side, 4, "Y") @ Matrix.Rotation(rot, 4, "X")
    for o, _ in made.values(): o.hide_render = True
    for i, name in enumerate(made):
        arms = [(2, (s * SHOULDER[0], 0, SHOULDER[1]), -s * 0.22, 0.25) for s in (-1, 1)]
        put(name, [(0, (0, 0, 0), 0, 0), (1, (0, 0, NECK), 0, 0), (4, (0, 0, 0), 0, 0)] + arms + ([(6, (-0.29, -0.16, 0.80), 0, 0)] if WOMEN[name].get("staff") else []), i * 1.15, 0.3)
        put(name, [(0, (0, 0, 0), 0, 0), (1, (0, 0, NECK), 0, 0), (5, (0, 0, 0), 0, 0)] + arms, i * 1.15 + 7.6, 0.1)
    s = bpy.context.scene
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); s.collection.objects.link(cam); s.camera = cam; cam.data.type = "ORTHO"
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); sun.data.energy = 3.2; sun.rotation_euler = (0.8, 0.2, -0.6); s.collection.objects.link(sun)
    s.world = bpy.data.worlds.new("w"); s.world.use_nodes = True; s.world.node_tree.nodes["Background"].inputs[0].default_value = (0.35, 0.42, 0.52, 1)
    s.render.engine = "CYCLES"; s.cycles.samples = 20; s.cycles.use_denoising = False; s.view_settings.view_transform = "Standard"
    def shot(file, x, z, wide, w, h, y=-8, yaw=0.0):
        cam.data.ortho_scale = wide; cam.location = (x, y, z); cam.rotation_euler = (math.pi / 2, 0, 0); s.render.resolution_x, s.render.resolution_y = w, h; s.render.filepath = file; bpy.ops.render.render(write_still=True)
    shot(sheet, 2.9, 0.95, 7.0, 1600, 520)
    shot(sheet.replace(".png", "_sit.png"), 10.5, 0.95, 7.0, 1600, 520)
    shot(sheet.replace(".png", "_faces.png"), 2.9, 1.50, 6.4, 3000, 380)
