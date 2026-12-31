# Builds the houses, castles and walls of the villages and cities, their ruins, and the people who live there.
#   tools/blender/run.py tools/blender/town.py             (through the MCP bridge)
#   tools/blender/batch.py tools/blender/town.py           (in a background Blender)
# then tools/blender/town_export.py. One mesh and one material each, coloured by vertex colours; NAME_ruin is what is
# left when NAME is destroyed. The origin is in the middle of the footprint on the ground; the front (the door) looks
# along -Y, which is +Z in the game, and the ridge of a roof runs along X. Footings go 1 m into the ground.
# People: one mesh each with four materials for its four parts, each part about its own joint: 0 torso (origin at the
# feet), 1 head (at the neck), 2 arm (at the shoulder, hanging), 3 leg (at the hip, hanging). src/people.rs moves them.
# Replaces the collection Game.
import bpy, math, random
from mathutils import Vector, Matrix


def lin(c): return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)
def mix(a, b, t): return tuple(x + (y - x) * t for x, y in zip(a, b))
def V(*a): return Vector(a)

PLASTER, WHITE, OCHRE = (0.80, 0.74, 0.62), (0.88, 0.85, 0.78), (0.78, 0.62, 0.40)
TIMBER, PLANK, THATCH = (0.30, 0.20, 0.12), (0.45, 0.32, 0.20), (0.62, 0.50, 0.28)
TILE, SLATE, STONE = (0.58, 0.25, 0.15), (0.30, 0.35, 0.42), (0.56, 0.54, 0.51)
PALE, GLASS, CHAR = (0.70, 0.67, 0.61), (0.13, 0.16, 0.20), (0.09, 0.075, 0.065)
GOLD, IRON, RED, BLUE = (0.85, 0.65, 0.20), (0.25, 0.26, 0.28), (0.66, 0.13, 0.10), (0.16, 0.28, 0.55)
GREEN, WHEAT, EARTH = (0.22, 0.42, 0.16), (0.80, 0.66, 0.28), (0.34, 0.24, 0.15)


class Build:
    """Flat faces with their own corners and colours. `at` moves everything built until it is changed back."""
    def __init__(self, seed):
        self.v, self.f, self.n, self.c, self.m = [], [], [], [], []
        self.r = random.Random(seed)
        self.at, self.mat, self.shade = Matrix.Identity(4), 0, True

    def face(self, pts, col, nor=None, vary=0.05):
        pts = [self.at @ Vector(p) for p in pts]
        n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalized()
        j = 1 + self.r.uniform(-vary, vary)
        i = len(self.v)
        self.v += [tuple(p) for p in pts]
        self.f.append(tuple(range(i, i + len(pts))))
        self.n += [tuple((self.at.to_3x3() @ Vector(q)).normalized()) for q in nor] if nor else [tuple(n)] * len(pts)
        for p in pts:       # darker near the ground, as if dirty and in the shade
            k = j * (0.72 + 0.28 * max(0.0, min(1.0, p.z / 2.5)) if self.shade else 1.0)
            self.c.append((*lin([max(0.0, min(1.0, x * k)) for x in col]), 1.0))
        self.m.append(self.mat)

    def box(self, c, s, col, yaw=0.0, tilt=0.0, taper=1.0, vary=0.05):
        """A box: middle of its bottom, size; its top `taper` times as wide."""
        m = Matrix.Translation(c) @ Matrix.Rotation(yaw, 4, "Z") @ Matrix.Rotation(tilt, 4, "Y")
        x, y, z = s[0] / 2, s[1] / 2, s[2]
        b = [m @ V(a * x, d * y, 0) for a, d in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        t = [m @ V(a * x * taper, d * y * taper, z) for a, d in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        for i in range(4): self.face([b[i], b[(i + 1) % 4], t[(i + 1) % 4], t[i]], col, vary=vary)
        self.face(t, col, vary=vary); self.face(b[::-1], col, vary=vary)

    def tube(self, c, r0, r1, h, n, col, smooth=True, cap=True, turn=0.0):
        """A round tower, post or (r1 = 0) pointed roof."""
        c = Vector(c)
        for i in range(n):
            a, b = math.tau * i / n + turn, math.tau * (i + 1) / n + turn
            p, q = V(math.cos(a), math.sin(a), 0), V(math.cos(b), math.sin(b), 0)
            up = V(0, 0, (r0 - r1) / max(h, 0.01))
            no = [p + up, q + up, q + up, p + up] if smooth else None
            if r1 > 0:
                self.face([c + p * r0, c + q * r0, c + q * r1 + V(0, 0, h), c + p * r1 + V(0, 0, h)], col, no)
                if cap: self.face([c + V(0, 0, h), c + p * r1 + V(0, 0, h), c + q * r1 + V(0, 0, h)], col)
            else:
                self.face([c + p * r0, c + q * r0, c + V(0, 0, h)], col, no and no[:3])
                self.face([c + q * r0, c + p * r0, c], mix(col, CHAR, 0.4))

    def roof(self, w, d, z, h, col, over=0.5, bands=5, x=0.0, y=0.0, gable=PLASTER):
        """A gable roof over a w × d house from height z, laid in rows, with its gable walls."""
        W, D = w / 2 + over, d / 2 + over
        drop = h * over / (d / 2)
        for sg in (-1, 1):
            for i in range(bands):
                t0, t1 = i / bands, (i + 1) / bands
                p = lambda t, lift: (y + sg * D * (1 - t), z - drop + (h + drop) * t + lift)
                (y0, z0), (y1, z1) = p(t0, 0.13), p(t1, 0.03)
                c = mix(col, CHAR, 0.10 * (i % 2) + 0.06 * self.r.random())
                q = [(x - W, y0, z0), (x + W, y0, z0), (x + W, y1, z1), (x - W, y1, z1)]
                self.face(q if sg < 0 else q[::-1], c)
                e = [(x - W, y0, z0 - 0.13), (x + W, y0, z0 - 0.13), (x + W, y0, z0), (x - W, y0, z0)]
                self.face(e if sg < 0 else e[::-1], mix(c, CHAR, 0.35))
            u = [(x - W, y + sg * D, z - drop), (x + W, y + sg * D, z - drop), (x + W, y, z + h - 0.08), (x - W, y, z + h - 0.08)]
            self.face(u[::-1] if sg < 0 else u, mix(col, CHAR, 0.55))
        for sg in (-1, 1):
            g = [(x + sg * w / 2, y - d / 2, z), (x + sg * w / 2, y + d / 2, z), (x + sg * w / 2, y, z + h - 0.05)]
            self.face(g if sg > 0 else g[::-1], gable)
        self.box((x, y, z + h - 0.08), (w + 2 * over, 0.3, 0.2), mix(col, CHAR, 0.3))

    def window(self, x, y, z, side=-1, w=0.8, h=1.0, shutter=TIMBER, axis="y"):
        """A window on the wall at y (looking along -Y or +Y) or, with axis x, on the wall at x."""
        def b(dx, out, dz, s, c):
            if axis == "y": self.box((x + dx, y + side * out, z + dz), (s[0], s[1], s[2]), c)
            else: self.box((x + side * out, y + dx, z + dz), (s[1], s[0], s[2]), c)
        b(0, 0.02, 0, (w, 0.10, h), GLASS)
        b(0, 0.06, -0.12, (w + 0.3, 0.22, 0.12), TIMBER); b(0, 0.05, h, (w + 0.2, 0.16, 0.12), TIMBER); b(0, 0.05, 0, (0.07, 0.12, h), TIMBER)
        if shutter:
            for s in (-1, 1): b(s * (w * 0.75 + 0.05), 0.05, 0, (w * 0.45, 0.08, h), shutter)

    def door(self, x, y, w=1.2, h=2.1, col=PLANK, side=-1):
        self.box((x, y + side * 0.03, 0), (w + 0.35, 0.16, h + 0.18), TIMBER)
        self.box((x, y + side * 0.08, 0), (w, 0.16, h), col)
        self.box((x, y + side * 0.45, 0), (w + 0.5, 0.8, 0.18), STONE)

    def frame(self, w, d, z0, z1, n=4, col=TIMBER):
        """Timber framing over the walls between two heights."""
        for sg in (-1, 1):
            y = sg * (d / 2 + 0.02)
            for z in (z0, z1 - 0.22): self.box((0, y, z), (w + 0.16, 0.12, 0.22), col)
            for i in range(n + 1): self.box((-w / 2 + w * i / n, y, z0), (0.2, 0.12, z1 - z0), col)
            for sx in (-1, 1): self.box((sx * (w / 2 - w / n / 2), y, z0 + 0.1), (0.15, 0.10, (z1 - z0) * 1.02), col, tilt=sx * -0.55)
            x = sg * (w / 2 + 0.02)
            for z in (z0, z1 - 0.22): self.box((x, 0, z), (0.12, d + 0.16, 0.22), col)
            for i in range(1, 3): self.box((x, -d / 2 + d * i / 3, z0), (0.12, 0.2, z1 - z0), col)

    def chimney(self, x, y, z, top): self.box((x, y, z), (0.8, 0.8, top - z), STONE); self.box((x, y, top), (1.0, 1.0, 0.2), mix(STONE, CHAR, 0.4))

    def crenels(self, x0, x1, y, z, col=STONE, axis="x", t=0.5):
        n = max(2, round(abs(x1 - x0) / 1.7))
        for i in range(n):
            u = x0 + (x1 - x0) * (i + 0.5) / n
            self.box((u, y, z) if axis == "x" else (y, u, z), (0.95, t, 1.0) if axis == "x" else (t, 0.95, 1.0), col)

    def courses(self, w, d, z0, z1, col, n):
        """Single stones standing out of a wall, so that it does not look poured."""
        for _ in range(n):
            s = self.r.choice((-1, 1)); z = self.r.uniform(z0, z1 - 0.5); c = mix(col, self.r.choice((CHAR, WHITE)), self.r.uniform(0.05, 0.22))
            if self.r.random() < w / (w + d): self.box((self.r.uniform(-w / 2 + 0.6, w / 2 - 0.6), s * d / 2, z), (self.r.uniform(0.6, 1.2), 0.14, 0.42), c)
            else: self.box((s * w / 2, self.r.uniform(-d / 2 + 0.6, d / 2 - 0.6), z), (0.14, self.r.uniform(0.6, 1.2), 0.42), c)

    def make(self, name, coll, mats):
        me = bpy.data.meshes.new(name)
        me.from_pydata(self.v, [], self.f)
        for m in mats: me.materials.append(m)
        me.polygons.foreach_set("material_index", self.m)
        me.polygons.foreach_set("use_smooth", [True] * len(self.f))
        me.uv_layers.new(name="UVMap")
        col = me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER")
        col.data.foreach_set("color", [x for c in self.c for x in c])
        me.normals_split_custom_set(self.n)
        me.update()
        o = bpy.data.objects.new(name, me)
        coll.objects.link(o)
        return o


# ------------------------------------------------------------------------------------------------ villages

def body(b, w, d, h, col, base=0.6): b.box((0, 0, -1), (w + 0.2, d + 0.2, 1 + base), STONE); b.box((0, 0, base), (w, d, h - base), col)

def cottage(b):
    body(b, 8, 6, 3.0, PLASTER)
    b.frame(8, 6, 0.6, 3.0, 3)
    b.roof(8, 6, 3.0, 3.4, THATCH, 0.7, 4)
    b.door(-0.6, -3); b.window(2.2, -3, 1.2); b.window(-2.9, -3, 1.2); b.window(1.5, 3, 1.2, 1); b.window(4, 0, 1.2, 1, axis="x")
    b.chimney(2.6, 0.8, 3.0, 6.9)
    b.box((3.2, -3.6, 0), (1.3, 0.5, 0.5), PLANK); b.box((3.2, -3.6, 0.5), (1.2, 0.4, 0.3), GREEN)

def farmhouse(b):
    body(b, 11, 7, 3.4, WHITE)
    b.frame(11, 7, 0.6, 3.4, 5)
    b.roof(11, 7, 3.4, 3.9, TILE, 0.6, 6, gable=PLANK)
    b.door(0, -3.5)
    for x in (-4.2, -2.1, 2.1, 4.2): b.window(x, -3.5, 1.3, shutter=GREEN)
    for x in (-3, 3): b.window(x, 3.5, 1.3, 1, shutter=GREEN)
    b.window(5.5, 0, 4.5, 1, axis="x", shutter=None); b.window(-5.5, 0, 4.5, -1, axis="x", shutter=None)
    b.chimney(-3.4, 0.6, 3.4, 8.2)
    for x in (-1.3, 1.3): b.box((x, -5.0, 0), (0.18, 0.18, 2.4), TIMBER)
    b.box((0, -4.3, 2.4), (3.2, 1.9, 0.15), TILE)

def barn(b):
    body(b, 13, 8.4, 4.0, PLANK, 0.4)
    for i in range(14):
        x = -6.5 + 13 * (i + 0.5) / 14
        for sg in (-1, 1): b.box((x, sg * 4.22, 0.4), (0.12, 0.08, 3.6), TIMBER)
    b.roof(13, 8.4, 4.0, 4.6, THATCH, 0.7, 5, gable=PLANK)
    b.box((0, -4.22, 0), (4.2, 0.16, 3.4), TIMBER)
    for sg in (-1, 1): b.box((sg * 1.0, -4.32, 0.1), (1.85, 0.12, 3.1), mix(PLANK, RED, 0.45)); b.box((sg * 1.0, -4.40, 0.2), (0.16, 0.08, 3.4), TIMBER, tilt=sg * 0.5)
    b.window(6.5, 0, 5.0, 1, 1.2, 1.2, None, "x")
    for x, y in ((4.8, -5.3), (5.9, -5.6), (5.2, -6.4)): b.tube((x, y, 0), 0.6, 0.6, 1.0, 9, WHEAT)

def smithy(b):
    b.box((0, 0.8, -1), (9.2, 5.6, 1.3), STONE)
    b.box((0, 2.2, 0.3), (9, 2.8, 2.9), STONE); b.courses(9, 5.9, 0.4, 3.0, STONE, 0)
    for x in (-4.3, 0, 4.3): b.box((x, -1.9, 0), (0.3, 0.3, 3.2), TIMBER)
    b.box((0, -1.9, 3.0), (9, 0.3, 0.25), TIMBER)
    b.roof(9, 6.0, 3.2, 2.9, SLATE, 0.6, 5, y=0.8, gable=PLANK)
    b.box((2.2, 0.2, 0), (2.4, 1.6, 1.0), STONE); b.box((2.2, 0.2, 1.0), (1.8, 1.1, 0.12), (0.98, 0.42, 0.08), vary=0.2)
    b.box((2.2, 0.7, 1.0), (1.6, 1.2, 6.2), STONE, taper=0.7)
    b.door(-2.8, 0.8)
    b.box((-1.0, -3.4, 0), (0.6, 0.6, 0.55), TIMBER); b.box((-1.0, -3.4, 0.55), (0.35, 0.25, 0.22), IRON); b.box((-1.0, -3.4, 0.77), (0.9, 0.32, 0.18), IRON)      # the anvil
    b.tube((0.6, -2.8, 0), 0.42, 0.45, 0.8, 9, PLANK)

def inn(b):
    body(b, 13, 8, 3.2, STONE, 0.4); b.courses(13, 8, 0.5, 3.1, STONE, 34)
    b.box((0, 0, 3.2), (13.8, 8.8, 3.0), PLASTER); b.frame(13.8, 8.8, 3.2, 6.2, 6)
    b.roof(13.8, 8.8, 6.2, 4.2, TILE, 0.6, 7)
    b.door(0, -4, 1.7, 2.3)
    for x in (-4.6, -2.5, 2.5, 4.6): b.window(x, -4, 1.2, shutter=RED)
    for x in (-5.7, -3.4, -1.15, 1.15, 3.4, 5.7): b.window(x, -4.4, 4.1, shutter=None); b.window(x, 4.4, 4.1, 1, shutter=None)
    b.chimney(-4.5, 1, 6, 11.4); b.chimney(4.8, 1, 6, 11.4)
    b.box((2.0, -5.0, 3.0), (0.12, 1.6, 0.12), TIMBER); b.box((2.0, -5.3, 1.9), (0.10, 1.0, 1.0), GOLD)
    for x in (-5, 5): b.box((x, -6.2, 0.45), (2.0, 0.8, 0.1), PLANK); b.box((x, -6.2, 0), (0.2, 0.6, 0.45), TIMBER)

def chapel(b):
    body(b, 13, 7, 4.4, WHITE)
    b.roof(13, 7, 4.4, 4.6, SLATE, 0.4, 6, gable=WHITE)
    for x in (-3.4, -0.4, 2.6, 5.0):
        for sg in (-1, 1): b.window(x, sg * 3.5, 1.5, sg, 0.7, 2.0, None)
        for sg in (-1, 1): b.box((x + 1.4, sg * 3.7, -1), (0.5, 0.7, 4.6), STONE)
    b.box((-8.0, 0, -1), (4.0, 4.0, 11), WHITE); b.box((-8.0, 0, 10), (4.4, 4.4, 0.3), STONE)
    for y in (-2.02, 2.02): b.box((-8.0, y, 7.6), (1.3, 0.1, 1.8), GLASS)
    b.tube((-8.0, 0, 10.3), 3.0, 0, 5.2, 4, SLATE, False, turn=math.pi / 4)
    b.tube((-8.0, 0, 15.3), 0.28, 0, 1.6, 6, GOLD)
    b.door(-8.0, -2.0, 1.4, 2.5)

def windmill(b):
    b.tube((0, 0, -1), 3.9, 3.7, 1.8, 12, STONE, cap=False); b.tube((0, 0, 0.8), 3.5, 2.3, 9.0, 12, WHITE)
    b.tube((0, 0, 9.8), 2.7, 2.6, 0.5, 12, TIMBER); b.tube((0, 0, 10.3), 2.7, 0, 2.6, 12, THATCH)
    b.door(0, -3.4, 1.2, 2.2); b.window(0, -2.95, 4.2, shutter=None); b.window(0, -2.6, 7.0, shutter=None)
    b.box((0, -2.6, 10.4), (0.35, 1.4, 0.35), TIMBER)

def windmill_sails(b):
    """About the hub, turning round Y."""
    b.shade = False
    b.box((0, 0, -0.3), (0.6, 0.6, 0.6), IRON)
    for k in range(4):
        b.at = Matrix.Rotation(k * math.pi / 2, 4, "Y")
        b.box((0, 0, 0), (0.22, 0.18, 7.4), TIMBER)
        b.box((0.65, 0.05, 1.4), (1.2, 0.05, 5.8), WHITE)
        for z in range(6): b.box((0.6, -0.02, 1.4 + z * 1.13), (1.3, 0.10, 0.09), TIMBER)

def stall(b, cloth=RED):
    for x in (-1.8, 1.8):
        for y, h in ((-1.2, 2.3), (1.2, 2.9)): b.box((x, y, 0), (0.13, 0.13, h), TIMBER)
    for i in range(6):
        x0, x1 = -2.1 + 4.2 * i / 6, -2.1 + 4.2 * (i + 1) / 6
        c = cloth if i % 2 else WHITE
        q = [(x0, -1.6, 2.2), (x1, -1.6, 2.2), (x1, 1.4, 3.0), (x0, 1.4, 3.0)]
        b.face(q, c); b.face(q[::-1], mix(c, CHAR, 0.3)); e = [(x0, -1.6, 1.85), (x1, -1.6, 1.85), (x1, -1.6, 2.2), (x0, -1.6, 2.2)]; b.face(e, c); b.face(e[::-1], c)
    b.box((0, -0.9, 0), (3.6, 0.8, 0.9), PLANK)
    for i in range(16): b.box((b.r.uniform(-1.6, 1.6), b.r.uniform(-1.15, -0.65), 0.9), (0.22, 0.22, 0.2), b.r.choice((RED, GOLD, GREEN, (0.85, 0.45, 0.12), WHEAT)))
    b.box((1.1, 0.7, 0), (0.9, 0.7, 0.6), PLANK); b.tube((-1.1, 0.7, 0), 0.4, 0.4, 0.9, 8, PLANK)

def well(b):
    b.tube((0, 0, -1), 1.3, 1.25, 1.9, 12, STONE, cap=False); b.tube((0, 0, 0.55), 1.0, 1.0, 0.02, 12, (0.08, 0.14, 0.18))
    for x in (-1.1, 1.1): b.box((x, 0, 0), (0.18, 0.18, 2.7), TIMBER)
    b.box((0, 0, 2.05), (2.2, 0.16, 0.16), TIMBER); b.roof(2.4, 2.2, 2.6, 0.9, THATCH, 0.2, 2, gable=PLANK)
    b.box((0, 0, 1.1), (0.04, 0.04, 0.95), WHEAT); b.tube((0, 0, 0.8), 0.17, 0.21, 0.32, 8, PLANK)

def woodpile(b):
    for r in range(3):
        for i in range(6 - r):
            b.at = Matrix.Translation((0.6 + 0.34 * i + 0.17 * r, 1.0, 0.17 + 0.3 * r)) @ Matrix.Rotation(math.pi / 2, 4, "X")
            b.tube((0, 0, -0.6), 0.165, 0.165, 1.2, 6, mix(PLANK, TIMBER, b.r.random()))
    b.at = Matrix.Identity(4)
    b.tube((0, 0, -0.3), 0.36, 0.34, 0.85, 9, PLANK)
    for _ in range(7): b.box((b.r.uniform(-1.4, 1.4), b.r.uniform(-1.2, 0.4), 0), (0.42, 0.13, 0.12), WHEAT, yaw=b.r.uniform(0, 3))

def field(b):
    b.box((0, 0, -1), (16, 11, 1.08), EARTH)
    for i in range(9):
        y = -4.8 + 9.6 * i / 8
        for k in range(30):
            x = -7.6 + 15.2 * k / 29 + b.r.uniform(-0.1, 0.1); h = b.r.uniform(0.75, 1.1); c = mix(WHEAT, GREEN, b.r.uniform(0, 0.35))
            a = b.r.uniform(-0.5, 0.5); d = V(math.cos(a), math.sin(a), 0) * 0.24
            q = [V(x, y, 0) - d, V(x, y, 0) + d, V(x + 0.08, y, h) + d * 1.3, V(x + 0.08, y, h) - d * 1.3]
            up = [(0, 0, 1)] * 4
            b.face(q, c, up); b.face(q[::-1], c, up)

def altar(b):
    """Where a village leaves what it gives the dragon: steps, a garlanded gate, two fires."""
    for i, (r, h) in enumerate(((5.2, 0.3), (4.4, 0.6), (3.6, 0.9))): b.tube((0, 0, -1), r, r, 1 + h, 16, mix(PALE, STONE, 0.3 * i), False)
    for x in (-2.3, 2.3):
        b.tube((x, 1.9, 0.9), 0.3, 0.24, 4.6, 8, WHITE); b.box((x, 1.9, 5.5), (0.8, 0.8, 0.25), PALE)
    b.box((0, 1.9, 5.75), (6.2, 0.6, 0.45), PALE)
    for i in range(34):
        t = i / 33; x = -2.3 + 4.6 * t
        b.box((x, 1.62, 5.5 - 1.1 * math.sin(math.pi * t) + b.r.uniform(-0.08, 0.08)), (0.26, 0.26, 0.24), b.r.choice((GREEN, GREEN, RED, WHITE, GOLD, (0.9, 0.55, 0.65))), yaw=b.r.uniform(0, 1.5))
        for sx in (-2.3, 2.3): b.box((sx + 0.33 * math.cos(i * 0.9), 1.9 + 0.33 * math.sin(i * 0.9), 1.0 + 4.3 * t), (0.17, 0.17, 0.17), b.r.choice((GREEN, GREEN, WHITE, (0.9, 0.55, 0.65))))
    for x in (-3.0, 3.0): b.tube((x, -0.9, 0.9), 0.12, 0.12, 0.9, 6, IRON); b.tube((x, -0.9, 1.8), 0.25, 0.5, 0.35, 8, IRON); b.tube((x, -0.9, 2.1), 0.36, 0, 0.8, 6, (1.0, 0.55, 0.12))
    for x, y in ((-1.6, 1.2), (1.6, 1.3)): b.box((x, y, 0.9), (0.8, 0.6, 0.4), PLANK); b.box((x, y, 1.3), (0.6, 0.45, 0.2), b.r.choice((RED, WHEAT)))

def watchtower(b):
    b.box((0, 0, -1), (4.6, 4.6, 2.2), STONE); b.box((0, 0, 1.2), (4.1, 4.1, 11.6), STONE, taper=0.92); b.courses(4.1, 4.1, 1.4, 11, STONE, 40)
    for sg in (-1, 1): [(b.box((x, sg * 2.05, 11.6), (0.3, 0.3, 2.2), TIMBER), b.box((sg * 2.05, x, 11.6), (0.3, 0.3, 2.2), TIMBER), b.box((sg * 1.95, x, 11.6), (0.25, 0.25, 2.5), TIMBER, tilt=sg * 0.45)) for x in (-1.6, 1.6)]
    b.box((0, 0, 13.7), (6.5, 6.5, 0.6), PLANK)
    for sg in (-1, 1): b.box((0, sg * 3.15, 14.3), (6.5, 0.14, 0.9), PLANK); b.box((sg * 3.15, 0, 14.3), (0.14, 6.5, 0.9), PLANK)
    b.door(0, -2.1); b.window(0, -2.0, 5.5, w=0.35, h=1.3, shutter=None); b.window(0, -1.95, 9.0, w=0.35, h=1.3, shutter=None)

def watchtower_roof(b):
    b.shade = False
    for x in (-2.9, 2.9):
        for y in (-2.9, 2.9): b.box((x, y, 14.3), (0.28, 0.28, 2.8), TIMBER)
    b.tube((0, 0, 17.0), 5.0, 0, 3.6, 4, THATCH, False, turn=math.pi / 4)


# ------------------------------------------------------------------------------------------------ cities

def town_a(b):
    """Three floors, each standing out over the one below."""
    body(b, 8, 8, 3.0, STONE, 0.4); b.courses(8, 8, 0.5, 2.9, STONE, 24)
    b.box((0, 0, 3.0), (8.6, 8.6, 2.7), OCHRE); b.frame(8.6, 8.6, 3.0, 5.7, 4)
    b.box((0, 0, 5.7), (9.2, 9.2, 2.5), PLASTER); b.frame(9.2, 9.2, 5.7, 8.2, 5)
    b.roof(9.2, 9.2, 8.2, 4.4, TILE, 0.4, 7)
    b.door(-1.8, -4); b.window(1.6, -4, 1.0, w=1.8, h=1.3, shutter=None)
    for x in (-2.9, 0, 2.9): b.window(x, -4.3, 3.9, shutter=BLUE); b.window(x, -4.6, 6.5, shutter=None); b.window(x, 4.3, 3.9, 1, shutter=BLUE)
    b.chimney(2.6, 1.2, 8, 13.4)

def town_b(b):
    """Broad, plastered, with a slate roof and dormers."""
    body(b, 10, 8, 5.8, WHITE); b.box((0, 0, 2.9), (10.2, 8.2, 0.2), PALE)
    b.roof(10, 8, 5.8, 4.2, SLATE, 0.45, 7, gable=WHITE)
    b.door(0, -4, 1.4, 2.3, BLUE)
    for x in (-3.6, -1.9, 1.9, 3.6): b.window(x, -4, 1.1, shutter=GREEN)
    for x in (-3.6, -1.2, 1.2, 3.6): b.window(x, -4, 3.7, shutter=GREEN); b.window(x, 4, 3.7, 1, shutter=GREEN)
    for x in (-2.6, 2.6): b.box((x, -3.0, 6.2), (1.5, 1.8, 1.5), WHITE); b.box((x, -3.0, 7.7), (1.9, 2.2, 0.25), SLATE); b.window(x, -3.9, 6.5, w=0.7, h=0.9, shutter=None)
    b.chimney(-4.0, 0.8, 5.8, 11.0); b.chimney(4.0, 0.8, 5.8, 11.0)

def town_c(b):
    """Tall and narrow, brick, with a stepped gable to the street."""
    brick = (0.55, 0.30, 0.22)
    body(b, 7, 8.4, 9.0, brick); b.roof(7, 8.4, 9.0, 3.8, SLATE, 0.2, 6, gable=brick)
    for i in range(5): b.box((0, -4.25, 9.0 + 0.9 * i), (7.2 - 1.45 * i, 0.5, 0.9), mix(brick, CHAR, 0.12 * (i % 2))); b.box((0, -4.25, 9.85 + 0.9 * i), (7.3 - 1.45 * i, 0.6, 0.12), PALE)
    b.door(1.6, -4.2)
    b.window(-1.5, -4.2, 1.1, w=1.5, h=1.3, shutter=None)
    for z in (3.6, 6.2):
        for x in (-2.1, 0, 2.1): b.window(x, -4.2, z, w=0.7, h=1.4, shutter=None); b.window(x, 4.2, z, 1, w=0.7, h=1.4, shutter=None)
    b.window(0, -4.5, 9.8, w=0.9, h=1.3, shutter=None); b.chimney(2.2, 2.0, 9, 13.6)

def guildhall(b):
    b.box((0, 0, -1), (18.4, 12.4, 1.4), STONE); b.box((0, 1.4, 0.4), (18, 9.2, 4.0), PALE)
    for i in range(7): b.box((-8.6 + 17.2 * i / 6, -5.6, 0.4), (0.8, 0.8, 4.0), PALE)
    b.box((0, 0, 4.4), (18.4, 12.4, 4.6), OCHRE); b.frame(18.4, 12.4, 4.6, 9.0, 8); b.box((0, 0, 4.2), (18.8, 12.8, 0.35), PALE)
    b.roof(18.4, 12.4, 9.0, 6.0, TILE, 0.5, 9)
    for i in range(8): b.window(-8.05 + 16.1 * i / 7, -6.2, 5.6, w=1.0, h=1.9, shutter=None); b.window(-8.05 + 16.1 * i / 7, 6.2, 5.6, 1, w=1.0, h=1.9, shutter=None)
    b.box((0, -4.2, 9.0), (4.2, 4.2, 9.0), PALE); b.box((0, -4.2, 18.0), (4.7, 4.7, 0.4), STONE); b.tube((0, -4.2, 18.4), 3.2, 0, 5.0, 4, SLATE, False, turn=math.pi / 4)
    b.box((0, -6.35, 14.4), (2.4, 0.12, 2.4), WHITE); b.box((0, -6.45, 15.5), (0.14, 0.1, 1.0), IRON); b.box((0.35, -6.45, 15.5), (0.8, 0.1, 0.14), IRON)
    b.door(0, -3.2, 2.6, 3.0)
    for x in (-6, 6): b.box((x, -6.4, 6.0), (1.1, 0.08, 3.0), RED); b.box((x, -6.46, 7.2), (0.6, 0.06, 0.6), GOLD)

def cathedral(b):
    b.box((0, 0, -1), (30.6, 12.6, 1.6), STONE); b.box((0, 0, 0.6), (30, 12, 10.4), PALE); b.roof(30, 12, 11.0, 7.6, SLATE, 0.3, 9, gable=PALE)
    for sg in (-1, 1):
        for i in range(7):
            x = -10 + 24 * i / 6
            b.box((x, sg * 6.4, -1), (1.0, 1.6, 9.6), STONE, taper=0.8)
            if i < 6: b.window(x + 2, sg * 6, 2.6, sg, 1.5, 6.0, None); b.box((x + 2, sg * 6.1, 4.0), (0.9, 0.12, 2.6), b.r.choice((RED, BLUE, GOLD)))
    for y in (-5.0, 5.0):
        b.box((-15.0, y, -1), (6.4, 6.4, 21), PALE); b.box((-15.0, y, 13), (6.8, 6.8, 0.5), STONE); b.box((-15.0, y, 20), (7.0, 7.0, 0.6), STONE)
        for s in (-1, 1): b.window(-15.0, y + s * 3.2, 14.6, s, 1.6, 4.0, None)
        b.window(-18.2, y, 14.6, -1, 1.6, 4.0, None, "x")
        for cx in (-3, 3):
            for cy in (-3, 3): b.tube((-15 + cx, y + cy, 20.6), 0.45, 0, 2.6, 6, SLATE)
        b.tube((-15.0, y, 20.6), 3.7, 0, 12.5, 8, SLATE, False); b.tube((-15.0, y, 32.6), 0.4, 0, 2.6, 6, GOLD)
    b.box((-18.3, 0, 0), (0.5, 3.4, 5.2), STONE); b.box((-18.5, 0, 0), (0.3, 2.4, 4.4), PLANK)
    b.tube((8, 0, 18.0), 1.4, 0, 6.5, 6, SLATE); b.door(3.0, -6.1, 2.0, 3.0)

def keep(b):
    """A castle in the middle of the city."""
    b.box((0, 0, -1), (25, 25, 2.2), STONE)
    for s in (-1, 1):
        b.box((0, s * 11.4, 0), (22, 1.8, 8.0), STONE); b.crenels(-10, 10, s * 12.05, 8.0); b.box((s * 11.4, 0, 0), (1.8, 22, 8.0), STONE); b.crenels(-10, 10, s * 12.05, 8.0, axis="y")
        for t in (-1, 1):
            x, y = s * 11.4, t * 11.4
            b.tube((x, y, -1), 3.0, 2.8, 14.5, 12, STONE); b.tube((x, y, 12.6), 3.3, 3.3, 1.6, 12, mix(STONE, CHAR, 0.1)); b.tube((x, y, 14.2), 3.7, 0, 5.4, 12, BLUE); b.box((x, y, 19.4), (0.1, 0.1, 2.0), TIMBER); b.box((x + 0.7, y, 20.5), (1.4, 0.05, 0.8), RED)
    b.box((0, 1.5, 0), (13.4, 13.4, 19.0), STONE, taper=0.95)
    b.at = Matrix.Translation((0, 1.5, 0)); b.courses(13.3, 13.3, 1, 8, STONE, 60)
    b.box((0, 0, 19.0), (14, 14, 0.7), mix(STONE, CHAR, 0.12))
    for s in (-1, 1): b.crenels(-6.8, 6.8, s * 6.75, 19.7); b.crenels(-6.8, 6.8, s * 6.75, 19.7, axis="y")
    for z in (6, 10.5, 15):
        for x in (-3.4, 0, 3.4):
            for s in (-1, 1): b.window(x, s * 6.52, z, s, 0.7, 1.9, None); b.window(s * 6.52, x, z, s, 0.7, 1.9, None, "x")
    b.box((6.2, 6.2, 19.7), (0.16, 0.16, 7.0), TIMBER); b.box((7.6, 6.2, 25.0), (2.7, 0.06, 1.5), RED)
    b.at = Matrix.Identity(4)
    b.box((0, -12.4, 0), (4.6, 0.3, 5.6), mix(STONE, CHAR, 0.3)); b.box((0, -12.5, 0), (3.4, 0.35, 4.6), TIMBER)
    for x in (-4.6, 4.6): b.box((x, -12.42, 3.2), (1.3, 0.06, 3.6), RED); b.box((x, -12.47, 4.6), (0.7, 0.05, 0.7), GOLD)

def fountain(b):
    b.tube((0, 0, -1), 3.6, 3.6, 1.7, 14, PALE, cap=False); b.tube((0, 0, 0.45), 3.2, 3.2, 0.02, 14, (0.20, 0.45, 0.60))
    b.tube((0, 0, 0), 0.5, 0.35, 2.2, 8, PALE); b.tube((0, 0, 2.0), 0.4, 1.5, 0.4, 12, PALE); b.tube((0, 0, 2.35), 1.3, 1.3, 0.02, 12, (0.20, 0.45, 0.60)); b.tube((0, 0, 2.3), 0.3, 0.2, 1.3, 8, PALE); b.tube((0, 0, 3.6), 0.35, 0, 0.7, 8, GOLD)

def wall(b):
    """One piece of the city wall, 13 m long; the outside is the front."""
    b.box((0, 0, -3), (13.1, 3.6, 4.0), mix(STONE, CHAR, 0.12)); b.box((0, 0, 1.0), (13.1, 3.0, 7.4), STONE); b.courses(13, 3.0, 1, 8, STONE, 44)
    b.box((0, -0.2, 8.4), (13.1, 3.6, 0.5), mix(STONE, WHITE, 0.15))
    b.crenels(-6.5, 6.5, -1.7, 8.9); b.box((0, 1.4, 8.9), (13.1, 0.2, 0.5), STONE)
    for x in (-3.3, 3.3): b.box((x, -1.52, 5), (0.22, 0.1, 1.4), GLASS)

def walltower(b):
    b.tube((0, 0, -3), 4.4, 4.2, 4.4, 12, mix(STONE, CHAR, 0.12)); b.tube((0, 0, 1.4), 3.9, 3.8, 10.8, 12, STONE)
    for _ in range(30):
        a = b.r.uniform(0, 6.28); b.box((3.82 * math.cos(a), 3.82 * math.sin(a), b.r.uniform(1.6, 11)), (0.16, 0.9, 0.42), mix(STONE, b.r.choice((CHAR, WHITE)), 0.16), yaw=a)
    b.tube((0, 0, 12.2), 3.8, 4.5, 1.2, 12, mix(STONE, CHAR, 0.08)); b.tube((0, 0, 13.4), 4.5, 4.5, 0.9, 12, STONE)
    for i in range(10): a = math.tau * i / 10; b.box((4.2 * math.cos(a), 4.2 * math.sin(a), 14.3), (0.5, 1.3, 1.0), STONE, yaw=a)
    for a in (-1.57, -0.8, -2.34): b.box((3.86 * math.cos(a), 3.86 * math.sin(a), 6.5), (0.12, 0.25, 1.6), GLASS, yaw=a)

def walltower_roof(b):
    b.shade = False
    for i in range(6): a = math.tau * i / 6; b.box((3.0 * math.cos(a), 3.0 * math.sin(a), 14.3), (0.26, 0.26, 3.0), TIMBER)
    b.tube((0, 0, 17.2), 4.9, 0, 5.6, 12, BLUE); b.box((0, 0, 22.6), (0.1, 0.1, 2.2), TIMBER); b.box((0.8, 0, 23.8), (1.6, 0.05, 0.9), RED)

def gatehouse(b):
    """The gate, 13 m wide; the way through is 5.6 m wide and 6.4 m high."""
    for x in (-4.65, 4.65):
        b.box((x, 0, -3), (3.7, 5.6, 14.6), STONE); b.tube((x, -2.8, -3), 1.95, 1.85, 15.0, 10, STONE); b.tube((x, -2.8, 12.0), 2.2, 2.2, 0.9, 10, mix(STONE, CHAR, 0.1)); b.tube((x, -2.8, 12.9), 2.6, 0, 3.8, 10, BLUE)
        b.box((x, -4.72, 5), (0.24, 0.12, 1.5), GLASS); b.box((x * 0.63, 0.2, 0), (0.18, 3.0, 6.0), PLANK)
    b.box((0, 0, 6.4), (6.0, 5.6, 5.2), STONE); b.crenels(-6.2, 6.2, -2.55, 11.6); b.crenels(-6.2, 6.2, 2.55, 11.6)
    for i in range(6): b.box((-2.5 + i, -2.4, 5.0), (0.12, 0.12, 1.6), IRON)
    for x in (-1.6, 1.6): b.box((x, -2.86, 7.2), (1.2, 0.06, 3.2), RED); b.box((x, -2.92, 8.6), (0.6, 0.05, 0.6), GOLD)


# ------------------------------------------------------------------------------------------------ ruins

def ruin(w, d, h, stone=False, wood=True, seed=0):
    """What is left of a w × d building of height h: jagged walls, charred if it was not stone, and its rubble."""
    def make(b):
        col = mix(STONE, CHAR, 0.30) if stone else mix(PLASTER, CHAR, 0.80)
        n = max(3, round(w / 1.6)); k = max(3, round(d / 1.6)); keep_h = min(h * 0.55, 7.0)
        b.box((0, 0, -1), (w, d, 1.12), mix(EARTH, CHAR, 0.6))
        for i in range(n):
            for s in (-1, 1):
                z = keep_h * b.r.uniform(0.12, 1.0) * (0.45 + 0.55 * abs(2 * (i + 0.5) / n - 1))
                b.box((-w / 2 + w * (i + 0.5) / n, s * (d / 2 - 0.25), -1), (w / n, 0.5, 1 + z), col, vary=0.2)
        for i in range(k):
            for s in (-1, 1):
                z = keep_h * b.r.uniform(0.12, 1.0) * (0.45 + 0.55 * abs(2 * (i + 0.5) / k - 1))
                b.box((s * (w / 2 - 0.25), -d / 2 + d * (i + 0.5) / k, -1), (0.5, d / k, 1 + z), col, vary=0.2)
        heap = min(1.0, h / 12)
        for _ in range(int(14 + w * d * 0.16)):
            x, y = b.r.gauss(0, w * 0.27), b.r.gauss(0, d * 0.27); s = b.r.uniform(0.4, 1.2) * (0.8 + heap)
            z = max(0.0, heap * 1.8 * (1 - abs(x) / w * 1.6 - abs(y) / d * 1.6))
            b.box((x, y, z - 0.15), (s, s * b.r.uniform(0.6, 1), s * 0.7), mix(STONE if stone else PLASTER, CHAR, b.r.uniform(0.3, 0.8)), b.r.uniform(0, 3), b.r.uniform(-0.5, 0.5), vary=0.2)
        for _ in range(7 if wood else 0):
            x, y = b.r.uniform(-w, w) * 0.3, b.r.uniform(-d, d) * 0.3
            b.box((x, y, 0.1), (0.28, 0.28, min(5.0, h * 0.5) * b.r.uniform(0.5, 1)), CHAR, b.r.uniform(0, 6), b.r.uniform(0.5, 1.25))
    return make


# ------------------------------------------------------------------------------------------------ people

SKIN, HAIR, DARKHAIR = (0.82, 0.62, 0.48), (0.42, 0.26, 0.13), (0.14, 0.09, 0.07)

def person(shirt, legs, skirt=False, apron=None, hat=None, hair=HAIR, sleeve=None, beard=False, skin=SKIN):
    def make(b):
        b.shade = False
        sleeve_c = sleeve or shirt
        # 0 the torso, from the hips to the neck, or a dress to the ankles
        b.mat = 0
        if skirt:
            b.tube((0, 0, 0.16), 0.36, 0.19, 0.84, 10, shirt); b.tube((0, 0, 0.98), 0.165, 0.215, 0.34, 10, shirt); b.tube((0, 0, 1.32), 0.215, 0.10, 0.16, 10, shirt)
            b.tube((0, 0, 0.96), 0.185, 0.175, 0.07, 10, GOLD if hat == "wreath" else TIMBER)
        else:
            b.tube((0, 0, 0.72), 0.25, 0.20, 0.28, 10, shirt); b.tube((0, 0, 0.98), 0.19, 0.25, 0.36, 10, shirt); b.tube((0, 0, 1.34), 0.25, 0.10, 0.15, 10, shirt)
            b.tube((0, 0, 0.94), 0.215, 0.21, 0.08, 10, TIMBER)
        if apron:
            q = [(-0.17, -0.27 if not skirt else -0.35, 0.55), (0.17, -0.27 if not skirt else -0.35, 0.55), (0.14, -0.235, 1.28), (-0.14, -0.235, 1.28)]
            b.face(q, apron); b.face(q[::-1], apron)
        b.tube((0, 0, 1.46), 0.07, 0.07, 0.12, 8, skin)
        # 1 the head, about the neck
        b.mat = 1
        vs = lambda r, z: (0, 0, z, r)
        rings = [(0.075, 0.03), (0.115, 0.08), (0.135, 0.17), (0.125, 0.26), (0.075, 0.32)]
        for (r0, z0), (r1, z1) in zip(rings, rings[1:]): b.tube((0, 0, z0), r0, r1, z1 - z0, 10, skin, cap=False)
        b.box((0, -0.14, 0.14), (0.035, 0.05, 0.06), mix(skin, RED, 0.12))
        for x in (-0.05, 0.05): b.box((x, -0.128, 0.19), (0.028, 0.02, 0.022), DARKHAIR)
        b.box((0, -0.118, 0.095), (0.06, 0.02, 0.014), mix(skin, RED, 0.4))
        if beard: b.box((0, -0.10, 0.0), (0.17, 0.10, 0.11), hair, taper=1.15)
        if hat != "bald": b.at = Matrix.Translation((0, 0.022, 0)); b.tube((0, 0, 0.20), 0.143, 0.125, 0.09, 10, hair, cap=False); b.tube((0, 0, 0.29), 0.125, 0.04, 0.06, 10, hair); b.box((0, 0.07, 0.07), (0.22, 0.13, 0.16), hair); b.at = Matrix.Identity(4)
        if skirt and hat != "scarf": b.box((0, 0.12, -0.42 if hat == "wreath" else -0.05), (0.20, 0.09, 0.62 if hat == "wreath" else 0.25), hair, taper=1.05); 
        if hat == "straw": b.tube((0, 0, 0.27), 0.30, 0.29, 0.025, 12, WHEAT); b.tube((0, 0, 0.28), 0.145, 0.11, 0.12, 10, WHEAT)
        if hat == "cap": b.tube((0, 0.01, 0.25), 0.16, 0.17, 0.05, 10, RED); b.tube((0, 0.01, 0.30), 0.17, 0.06, 0.07, 10, RED)
        if hat == "hood": b.tube((0, 0.03, 0.03), 0.17, 0.155, 0.22, 9, EARTH, cap=False); b.tube((0, 0.03, 0.25), 0.155, 0.03, 0.14, 9, EARTH); b.box((0, -0.125, 0.08), (0.16, 0.05, 0.17), skin)
        if hat == "scarf": b.at = Matrix.Translation((0, 0.02, 0)); b.tube((0, 0.01, 0.20), 0.155, 0.13, 0.11, 10, WHITE); b.tube((0, 0.01, 0.31), 0.13, 0.03, 0.05, 10, WHITE); b.box((0, 0.11, -0.04), (0.20, 0.07, 0.26), WHITE); b.at = Matrix.Identity(4)
        if hat == "wreath":
            for i in range(14): a = math.tau * i / 14; b.box((0.15 * math.cos(a), 0.02 + 0.15 * math.sin(a), 0.255), (0.06, 0.06, 0.055), (GREEN, WHITE, (0.92, 0.55, 0.66), GREEN, GOLD)[i % 5], yaw=a)
        # 2 the arm, about the shoulder; 3 the leg, about the hip
        b.mat = 2
        b.tube((0, 0, -0.30), 0.058, 0.075, 0.33, 7, sleeve_c); b.tube((0, 0, -0.54), 0.042, 0.052, 0.25, 7, skin if not hat == "wreath" else sleeve_c); b.box((0, -0.01, -0.64), (0.06, 0.085, 0.12), skin)
        b.mat = 3
        c = shirt if skirt else legs
        b.tube((0, 0, -0.46), 0.075, 0.10, 0.48, 7, legs); b.tube((0, 0, -0.88), 0.055, 0.075, 0.42, 7, legs); b.box((0, -0.05, -0.95), (0.11, 0.27, 0.10), TIMBER)
    return make


def tools(b):
    """0 hammer, 1 axe, 2 hoe, 3 broom, 4 sack (on the shoulder), 5 basket (before the body): held in the hand at the origin, sticking out ahead (-Y)."""
    b.shade = False
    ahead = Matrix.Rotation(math.pi / 2, 4, "X")
    b.at = ahead; b.mat = 0; b.box((0, 0, -0.1), (0.035, 0.035, 0.5), PLANK); b.box((0, 0, 0.36), (0.09, 0.24, 0.10), IRON)
    b.mat = 1; b.box((0, 0, -0.15), (0.04, 0.04, 0.85), PLANK); b.box((0, -0.12, 0.56), (0.035, 0.26, 0.18), IRON)
    b.mat = 2; b.box((0, 0, -0.5), (0.04, 0.04, 1.7), PLANK); b.box((0, -0.14, 1.12), (0.22, 0.30, 0.04), IRON)
    b.mat = 3; b.box((0, 0, -0.5), (0.04, 0.04, 1.4), PLANK); b.box((0, 0, 0.9), (0.18, 0.12, 0.42), WHEAT, taper=1.6)
    b.at = Matrix.Identity(4); b.mat = 4; b.tube((0, 0.05, -0.28), 0.20, 0.25, 0.30, 9, (0.66, 0.56, 0.40)); b.tube((0, 0.05, 0.02), 0.25, 0.10, 0.25, 9, (0.66, 0.56, 0.40))
    b.mat = 5; b.tube((0, 0, -0.12), 0.20, 0.27, 0.22, 10, THATCH)
    for i in range(9): b.box((b.r.uniform(-0.14, 0.14), b.r.uniform(-0.14, 0.14), 0.08), (0.12, 0.12, 0.11), b.r.choice((RED, GREEN, GOLD)))


def rubble(b): b.shade = False; b.box((0, 0, -0.5), (1.1, 0.8, 1.0), mix(STONE, CHAR, 0.2), taper=0.8)
def beam(b): b.shade = False; b.box((0, 0, -1.4), (0.3, 0.3, 2.8), mix(TIMBER, CHAR, 0.4))


# name, maker, and for the ruin: width, depth, height, stone
BUILDINGS = [("cottage", cottage, 8, 6, 6, 0), ("farmhouse", farmhouse, 11, 7, 7, 0), ("barn", barn, 13, 8.4, 8, 0), ("smithy", smithy, 9, 6, 6, 1), ("inn", inn, 13, 8, 10, 0),
             ("chapel", chapel, 13, 7, 9, 1), ("windmill", windmill, 7, 7, 11, 1), ("stall", stall, 4, 3, 2, 0), ("well", well, 2.6, 2.6, 1.6, 1), ("field", field, 16, 11, 0.3, 0),
             ("altar", altar, 9, 9, 2, 1), ("watchtower", watchtower, 4.6, 4.6, 12, 1), ("town_a", town_a, 8, 8, 12, 0), ("town_b", town_b, 10, 8, 10, 0), ("town_c", town_c, 7, 8.4, 12, 1),
             ("guildhall", guildhall, 18, 12, 14, 1), ("cathedral", cathedral, 30, 13, 17, 1), ("keep", keep, 24, 24, 18, 1), ("fountain", fountain, 7, 7, 1.5, 1), ("wall", wall, 13, 3, 8, 1),
             ("walltower", walltower, 8, 8, 13, 1), ("gatehouse", gatehouse, 13, 6, 11, 1)]
EXTRAS = [("woodpile", woodpile), ("windmill_sails", windmill_sails), ("watchtower_roof", watchtower_roof), ("walltower_roof", walltower_roof), ("stall_b", lambda b: stall(b, BLUE)), ("rubble", rubble), ("beam", beam)]
PEOPLE = [("farmer", person((0.62, 0.52, 0.34), (0.34, 0.27, 0.20), hat="straw")), ("goodwife", person((0.26, 0.36, 0.55), DARKHAIR, True, WHITE, "scarf")),
          ("smith", person((0.40, 0.33, 0.28), (0.22, 0.20, 0.19), apron=(0.30, 0.18, 0.10), hat="bald", beard=True, sleeve=SKIN)), ("merchant", person((0.45, 0.13, 0.22), (0.20, 0.17, 0.25), hat="cap", beard=True, apron=GOLD)),
          ("maid", person((0.30, 0.48, 0.28), DARKHAIR, True, None, None, (0.60, 0.33, 0.12), sleeve=WHITE)), ("labourer", person((0.50, 0.36, 0.24), (0.28, 0.24, 0.22), hat="hood")),
          ("chosen", person((0.95, 0.94, 0.90), WHITE, True, None, "wreath", DARKHAIR)), ("elder", person((0.72, 0.70, 0.66), (0.3, 0.3, 0.3), True, None, None, (0.80, 0.80, 0.78), beard=True))]


def material(name):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out, bsdf, col = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeBsdfPrincipled"), nt.nodes.new("ShaderNodeVertexColor")
    col.layer_name = "Col"
    bsdf.inputs["Roughness"].default_value = 0.9
    bsdf.inputs["Specular IOR Level"].default_value = 0.2
    nt.links.new(col.outputs["Color"], bsdf.inputs["Base Color"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return m


old = bpy.data.collections.get("Game")
if old:
    for o in list(old.objects): bpy.data.objects.remove(o)
    bpy.data.collections.remove(old)
for me in [m for m in bpy.data.meshes if m.users == 0]: bpy.data.meshes.remove(me)
game = bpy.data.collections.new("Game")
bpy.context.scene.collection.children.link(game)
one = [material("Town")]
parts = [material(f"Part{i}") for i in range(6)]
total = 0
def put(name, maker, seed, mats, x, y):
    global total
    b = Build(seed); maker(b)
    o = b.make(name, game, mats); o.location = (x, y, 0)
    t = sum(len(f) - 2 for f in b.f); total += t
    zs = [v[2] for v in b.v]
    print(f"{name:16}{t:6} tris  top {max(zs):.1f}")
x = 0.0
for i, (name, maker, w, d, h, stone) in enumerate(BUILDINGS):
    step = max(w, 8) / 2 + 3; x += step
    put(name, maker, 100 + i, one, x, 0)
    if name != "field": put(name + "_ruin", ruin(w, d, h, bool(stone), h > 3), 200 + i, one, x, 40)
    x += step
for i, (name, maker) in enumerate(EXTRAS): put(name, maker, 300 + i, one, i * 12.0, -40)
for i, (name, maker) in enumerate(PEOPLE): put(name, maker, 400 + i, parts[:4], i * 2.0, -60)
put("tools", tools, 500, parts, 18, -60)
print("total", total)
