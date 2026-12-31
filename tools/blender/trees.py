# Builds the trees of the game, each at three levels of detail: NAME (close by), NAME_mid and NAME_far.
# More kinds come from these in the game itself, by tint and size (KINDS in src/terrain.rs).
#   tools/blender/run.py tools/blender/trees.py            (through the MCP bridge)
#   tools/blender/batch.py tools/blender/trees.py          (in a background Blender)
# Every tree is one mesh with two materials, in this order: 0 bark (trunk and branches), 1 leaves (the far level has
# only one, for bark and leaves together: a far tree is then a single thing to draw). The game burns a
# tree by hiding the leaves and blackening the bark, so the branches must look right without leaves.
# The colours are vertex colours (no textures). The origin is at the foot; the trunk goes 0.8 m into the ground for slopes.
# The same seed gives the same tree. Replaces the collection Game.
import bpy, math, random
from mathutils import Vector, noise

UP = Vector((0, 0, 1))


def lin(c): return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)
def mix(a, b, t): return tuple(x + (y - x) * t for x, y in zip(a, b))
def clamp(v, lo=0.0, hi=1.0): return max(lo, min(hi, v))
def polar(a, r, z): return Vector((math.cos(a) * r, math.sin(a) * r, z))


class Build:
    """Faces as a soup: every face brings its own corners, normals and colours."""
    def __init__(self, seed, level=0):
        self.level = level
        self.v, self.f, self.n, self.c, self.uv, self.m = [], [], [], [], [], []
        self.r = random.Random(seed)

    def face(self, pts, nors, cols, mat, uvs=None):
        i = len(self.v)
        self.v += [tuple(p) for p in pts]
        self.f.append(tuple(range(i, i + len(pts))))
        self.n += [tuple(n.normalized()) for n in nors]
        self.c += [(*lin([clamp(x) for x in c]), 1.0) for c in cols]
        self.uv += uvs or [(0, 0), (1, 0), (1, 1), (0, 1)][:len(pts)]
        self.m.append(mat)

    def tube(self, pts, radii, sides, colour):
        """A branch along pts; colour(point, around 0..1) gives the bark's colour."""
        rings, side = [], None
        if self.level == 1: sides = max(3, sides // 2)
        for i, p in enumerate(pts):
            d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
            side = (side - d * side.dot(d)).normalized() if side else d.cross(Vector((0.3, 1, 0.1))).normalized()
            o = d.cross(side)
            rings.append([(p + (side * math.cos(a) + o * math.sin(a)) * radii[i], side * math.cos(a) + o * math.sin(a))
                          for a in (math.tau * k / sides for k in range(sides))])
        for i in range(len(rings) - 1):
            for k in range(sides):
                q = [rings[i][k], rings[i][(k + 1) % sides], rings[i + 1][(k + 1) % sides], rings[i + 1][k]]
                u = [(k / sides, i), ((k + 1) / sides, i), ((k + 1) / sides, i + 1), (k / sides, i + 1)]
                self.face([a[0] for a in q], [a[1] for a in q], [colour(a[0], w[0] % 1.0) for a, w in zip(q, u)], 0, u)

    def limb(self, a, b, r0, r1, sides, colour, sag=0.0, steps=4):
        """A crooked branch from a to b, bowed up (sag < 0) or down."""
        l = (b - a).length
        if self.level == 1: steps = min(steps, 2)
        pts = [a.lerp(b, i / steps) - UP * sag * math.sin(math.pi * i / steps) * l
               + Vector([self.r.uniform(-1, 1) for _ in range(3)]) * l * 0.035 * (0 < i < steps) for i in range(steps + 1)]
        self.tube(pts, [r0 + (r1 - r0) * i / steps for i in range(steps + 1)], sides, colour)
        return pts

    def make(self, name, coll, mats):
        me = bpy.data.meshes.new(name)
        me.from_pydata(self.v, [], self.f)
        for m in mats: me.materials.append(m)
        me.polygons.foreach_set("material_index", self.m)
        me.polygons.foreach_set("use_smooth", [True] * len(self.f))
        uv = me.uv_layers.new(name="UVMap")
        uv.data.foreach_set("uv", [x for u in self.uv for x in u])
        col = me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER")
        col.data.foreach_set("color", [x for c in self.c for x in c])
        me.normals_split_custom_set(self.n)
        me.update()
        o = bpy.data.objects.new(name, me)
        coll.objects.link(o)
        return o


def ico(sub):
    """Unit icosphere: directions and faces."""
    t = (1 + 5 ** 0.5) / 2
    vs = [Vector(p).normalized() for p in [(-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0), (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t), (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1)]]
    fs = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    for _ in range(sub):
        mid, out = {}, []
        def m(a, b):
            k = (min(a, b), max(a, b))
            if k not in mid:
                mid[k] = len(vs); vs.append((vs[a] + vs[b]).normalized())
            return mid[k]
        for a, b, c in fs:
            ab, bc, ca = m(a, b), m(b, c), m(c, a)
            out += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
        fs = out
    return vs, fs


ICO = {0: ico(0), 1: ico(1)}


class Crown:
    """Leaves in clumps: (centre, radii). Dark lumps inside, many single leaf sprays on them for a ragged outline."""
    def __init__(self, clumps, dark, light, accent=None):
        self.clumps = clumps
        self.dark, self.light, self.accent = dark, light, accent or light
        self.lo = min(c.z - r.z for c, r in clumps); self.hi = max(c.z + r.z for c, r in clumps)
        self.mid = sum((c for c, _ in clumps), Vector()) / len(clumps)

    def inside(self, p, skip, k=0.86):
        for j, (c, r) in enumerate(self.clumps):
            if j != skip:
                d = p - c
                if (d.x / r.x) ** 2 + (d.y / r.y) ** 2 + (d.z / r.z) ** 2 < k * k: return True
        return False

    def tone(self, p, up, jitter=0.0):
        """Light at the top and outside, dark below: baked shade."""
        h = (p.z - self.lo) / (self.hi - self.lo)
        t = clamp(0.10 + 0.42 * h + 0.34 * up + jitter)
        return mix(self.dark, self.light, t)

    def lumps(self, b, sub, size, bright=0.0):
        vs, fs = ICO[sub]
        if b.level == 1: (vs, fs), size = ICO[0], size * 1.12
        for j, (c, r) in enumerate(self.clumps):
            pts = []
            for d in vs:
                k = size * (1 + 0.22 * noise.noise(d * 1.7 + c * 0.9))
                pts.append(c + Vector((d.x * r.x, d.y * r.y, d.z * r.z)) * k)
            for f in fs:
                if all(self.inside(pts[i], j, 0.8) for i in f): continue
                nor = [(vs[i] * 0.7 + (pts[i] - self.mid).normalized() * 0.3) for i in f]
                self_c = [self.tone(pts[i], vs[i].z, bright) for i in f]
                b.face([pts[i] for i in f], nor, self_c, 1)

    def sprays(self, b, per_m2, size, long=1.6, droop=0.0):
        if b.level == 1: per_m2, size = per_m2 * 0.15, size * 2.1
        for j, (c, r) in enumerate(self.clumps):
            area = 4 * math.pi * ((r.x * r.y) ** 1.6 / 3 + 2 * (r.x * r.z) ** 1.6 / 3) ** (1 / 1.6)
            for _ in range(int(area * per_m2)):
                d = Vector([b.r.gauss(0, 1) for _ in range(3)]).normalized()
                p = c + Vector((d.x * r.x, d.y * r.y, d.z * r.z)) * b.r.uniform(0.88, 1.10)
                if self.inside(p, j, 0.95): continue
                n = (d + Vector([b.r.uniform(-0.75, 0.75) for _ in range(3)])).normalized()
                t = n.cross(Vector([b.r.gauss(0, 1) for _ in range(3)])).normalized()
                t = (t + d * 0.35 - UP * droop).normalized()
                s = t.cross(n).normalized()
                l = size * b.r.uniform(0.7, 1.35); w = l / long
                fold = n * -0.18 * l
                pts = [p - t * l * 0.5, p + s * w * 0.5 + fold, p + t * l * 0.6 + fold * 0.5, p - s * w * 0.5 + fold]
                j2 = b.r.uniform(-0.16, 0.24)
                col = self.tone(p, d.z, j2)
                if b.r.random() < 0.10: col = mix(col, self.accent, 0.6)
                nn = (d * 0.75 + (p - self.mid).normalized() * 0.35 + n * 0.25)
                b.face(pts, [nn] * 4, [mix(col, self.dark, 0.35)] + [col] * 3, 1)


def bark(base, dark, rough=1.0):
    def c(p, a):
        v = 0.5 + 0.5 * noise.noise(Vector((p.x * 3.0, p.y * 3.0, p.z * 0.9)) * rough + Vector((a * 5, 0, 0)))
        return mix(dark, base, v * clamp(0.55 + p.z * 0.15))
    return c


def trunk(b, top, r, colour, sides=8, lean=0.0, steps=7, tip=0.25, flare=1.7):
    """The trunk's centre line, from under the ground to z = top."""
    zs = [-0.8, 0.0, 0.35, 0.9] + [0.9 + (top - 0.9) * (i / steps) for i in range(1, steps + 1)]
    ph = b.r.uniform(0, 6.28)
    if b.level == 1: steps = 4
    pts = [Vector((lean * (max(z, 0) / top) ** 1.6 * top + 0.02 * top * math.sin(z * 0.6 + ph) * clamp(z / 3), 0.015 * top * math.sin(z * 0.8 + ph * 2) * clamp(z / 3), z)) for z in zs]
    rad = [r * (1 - (1 - tip) * max(z, 0) / top + (flare - 1) * math.exp(-max(z, -0.25) / 0.42)) for z in zs]
    b.tube(pts, rad, sides, colour)
    return pts


def at(pts, z):
    for a, c in zip(pts, pts[1:]):
        if a.z <= z <= c.z: return a.lerp(c, (z - a.z) / max(c.z - a.z, 1e-6))
    return pts[-1].copy()


def limbs(b, line, crown, r, colour, low, rise=0.45, twigs=2):
    """One branch from the trunk to every clump, with twigs, so nothing floats and the bare tree looks like one."""
    if b.level == 1: twigs = 0
    for c, rad in crown.clumps:
        out = Vector((c.x, c.y, 0)).length
        z = clamp(c.z - out * rise - 0.6, low, line[-1].z)
        a = at(line, z)
        if (c - a).length < 0.5: continue
        pts = b.limb(a, c, r * b.r.uniform(0.8, 1.1), r * 0.25, 5, colour, sag=0.07)
        for _ in range(twigs):
            d = Vector([b.r.uniform(-1, 1), b.r.uniform(-1, 1), b.r.uniform(-0.1, 1)]).normalized()
            s = pts[b.r.choice([2, 3])]
            b.limb(s, s + Vector((d.x * rad.x, d.y * rad.y, d.z * rad.z)) * 0.95, r * 0.35, r * 0.08, 3, colour, steps=2)


def far_trunk(b, top, r, colour):
    b.tube([Vector((0, 0, -0.8)), Vector((0, 0, top))], [r * 1.2, r * 0.6], 4, colour)


# ------------------------------------------------------------------------------------------------ the kinds

def broadleaf(clumps, dark, light, accent, wood, top, r, low, spray, far_clumps, lean=0.0, twigs=2, rise=0.45, limb=0.42, droop=0.0, tip=0.3):
    """A maker of trees with leaf clumps."""
    def make(b, far):
        cr = Crown(clumps(random.Random(b.r.random())), dark, light, accent)
        if far:
            far_trunk(b, top * 0.8, r * 1.1, wood)
            Crown(far_clumps, dark, light).lumps(b, 1, 1.06, -0.12)
            return
        line = trunk(b, top, r, wood, lean=lean, tip=tip)
        limbs(b, line, cr, r * limb, wood, low, rise, twigs)
        cr.lumps(b, 1, 0.84, -0.22)
        cr.sprays(b, *spray, droop=droop)
    return make


def V(*a): return Vector(a)


def oak_clumps(r):
    out = [(V(0, 0, 9.6), V(2.5, 2.4, 1.9))]
    for k in range(7):
        a = math.tau * k / 7 + r.uniform(-0.25, 0.25); s = r.uniform(1.8, 2.4)
        out.append((polar(a, r.uniform(3.5, 4.4), r.uniform(5.6, 7.2)), V(s, s, s * 0.74)))
    for k in range(5):
        a = math.tau * k / 5 + 0.4 + r.uniform(-0.3, 0.3); s = r.uniform(1.8, 2.2)
        out.append((polar(a, r.uniform(1.8, 2.4), r.uniform(8.0, 9.2)), V(s, s, s * 0.78)))
    return out


def maple_clumps(r):
    out = [(V(0, 0, 10.4), V(1.6, 1.6, 1.6)), (V(0, 0, 7.4), V(2.4, 2.4, 2.2))]
    for z, n, rr, s0 in ((5.0, 6, 2.6, 1.6), (7.3, 6, 2.3, 1.55), (9.1, 4, 1.3, 1.35)):
        for k in range(n):
            a = math.tau * k / n + z + r.uniform(-0.25, 0.25); s = s0 * r.uniform(0.9, 1.12)
            out.append((polar(a, rr * r.uniform(0.9, 1.1), z + r.uniform(-0.4, 0.4)), V(s, s, s * 0.9)))
    return out


def birch_clumps(r):
    out = [(V(0.2, 0, 12.0), V(0.8, 0.8, 1.2))]
    for k in range(13):
        h = k / 12; a = k * 2.4 + r.uniform(-0.3, 0.3)
        s = (1.25 - 0.45 * h) * r.uniform(0.85, 1.15)
        out.append((polar(a, (1.75 - 1.1 * h) * r.uniform(0.85, 1.15), 4.6 + 6.6 * h), V(s, s, s * 0.95)))
    return out


def poplar_clumps(r):
    out = []
    for k in range(15):
        h = k / 14; a = k * 2.4
        w = 1.25 * math.sin(math.pi * (0.16 + 0.76 * h)) ** 0.7
        out.append((polar(a, 0.55 * w, 2.6 + 13.4 * h), V(w * 0.95, w * 0.95, 1.7 - 0.3 * h)))
    return out


def birch_bark(p, a):
    if p.z < 0.5: return (0.20, 0.17, 0.15)
    band = noise.noise(Vector((a * 4, p.z * 3.1, p.x)))
    return (0.16, 0.14, 0.13) if band > 0.22 else mix((0.72, 0.70, 0.66), (0.88, 0.87, 0.83), clamp(0.5 + band))


OAK, GREY, BROWN = bark((0.36, 0.27, 0.19), (0.17, 0.12, 0.08)), bark((0.42, 0.39, 0.34), (0.22, 0.19, 0.16)), bark((0.33, 0.23, 0.16), (0.16, 0.11, 0.08))

oak = broadleaf(oak_clumps, (0.055, 0.13, 0.04), (0.30, 0.44, 0.13), (0.42, 0.48, 0.16), OAK, 8.6, 0.62, 2.6, (4.8, 0.70),
                [(V(0, 0, 8.9), V(3.5, 3.5, 2.5)), (V(3.0, 1.4, 6.5), V(2.9, 2.9, 2.0)), (V(-2.9, 1.7, 6.6), V(2.9, 2.9, 2.0)), (V(0.2, -3.2, 6.4), V(3.0, 2.8, 2.0))], twigs=3)
maple = broadleaf(maple_clumps, (0.30, 0.07, 0.03), (0.86, 0.38, 0.08), (0.93, 0.62, 0.14), GREY, 9.6, 0.36, 2.6, (7.5, 0.56),
                  [(V(0, 0, 5.8), V(3.9, 3.9, 2.6)), (V(0.2, 0, 8.9), V(2.6, 2.6, 2.8))], rise=0.8, limb=0.36)
birch = broadleaf(birch_clumps, (0.12, 0.20, 0.05), (0.50, 0.60, 0.19), (0.68, 0.66, 0.22), birch_bark, 11.8, 0.21, 3.2, (12.0, 0.40),
                  [(V(0, 0, 6.2), V(2.4, 2.4, 2.5)), (V(0.1, 0, 9.8), V(1.6, 1.6, 2.9))], lean=0.03, rise=0.9, limb=0.36, droop=0.5, tip=0.2)
poplar = broadleaf(poplar_clumps, (0.06, 0.15, 0.05), (0.27, 0.43, 0.15), (0.40, 0.52, 0.20), GREY, 14.5, 0.34, 1.8, (8.0, 0.50),
                   [(V(0, 0, 6.6), V(1.6, 1.6, 4.8)), (V(0, 0, 12.0), V(1.25, 1.25, 5.2))], rise=1.8, limb=0.3, twigs=1, droop=-0.8)


def spruce(b, far, dark=(0.03, 0.09, 0.055), light=(0.13, 0.27, 0.13), tip=(0.24, 0.38, 0.17), snow=0.0):
    def dusted(c, t): return mix(c, (0.90, 0.93, 0.97), clamp(t) * snow)
    mid = b.level == 1
    H = 17.0
    if far:
        far_trunk(b, 5.0, 0.36, BROWN)
        for i in range(5):
            h = i / 5; z0 = 1.7 + 13.6 * h; z1 = z0 + 5.2 - 1.6 * h; r = 3.3 * (1 - h) ** 0.85 + 0.35
            if i == 4: z1 = H
            for k in range(7):
                a, c = math.tau * k / 7 + i, math.tau * (k + 1) / 7 + i
                m = (a + c) / 2
                b.face([polar(a, r, z0), polar(c, r, z0), V(0, 0, z1)], [polar(a, 1, 0.45), polar(c, 1, 0.45), polar(m, 1, 0.45)],
                       [mix(dark, light, 0.55 + 0.25 * h)] * 2 + [dusted(mix(dark, light, 0.12 + 0.3 * h), 1.2)], 1)
        return
    line = trunk(b, H - 0.4, 0.34, BROWN, sides=7, tip=0.08)
    tiers = 13 if mid else 21
    for i in range(tiers):
        h = i / (tiers - 1); z = 2.0 + (H - 3.0) * h ** 0.94
        reach = 3.5 * (1 - h) ** 0.80 + 0.40
        n = round((8 if mid else 11) - 4 * h)
        for k in range(n):
            a = math.tau * (k + 0.5 * (i % 2)) / n + b.r.uniform(-0.16, 0.16)
            l = reach * b.r.uniform(0.82, 1.12); s = polar(a + math.pi / 2, 1, 0); o = polar(a, 1, 0)
            zz = z + b.r.uniform(-0.22, 0.22)
            w = (0.36 + 0.16 * l) * (1.6 if mid else 1.0) * b.r.uniform(0.9, 1.15)
            def rib(t): return at(line, zz) + o * l * t + UP * (l * (0.10 * t - 0.42 * t * t + 0.10 * t ** 4))   # out, then hanging, the tip lifted
            if i % 2 == 0 and k % 2 == 0 and h < 0.9 and not mid:
                b.tube([rib(0), rib(0.45), rib(0.8)], [0.06 + 0.01 * l, 0.045, 0.01], 3, BROWN)
            j = b.r.uniform(-0.12, 0.14)
            # a frond: a spine with three pairs of side sprays hanging from it, saw-edged
            for q in range(2 if mid else 3):
                t0, t1 = (0.06 + 0.42 * q, 0.55 + 0.45 * q) if mid else (0.06 + 0.28 * q, 0.42 + 0.29 * q)
                p0, p1 = rib(t0), rib(t1)
                ww = w * (1.0, 1.15, 0.72)[q]
                for sg in (-1, 1):
                    e = rib(t1 + 0.07) + s * sg * ww * b.r.uniform(0.9, 1.15) - UP * ww * b.r.uniform(0.30, 0.55)
                    nn = o * 0.55 + UP * 0.75 + s * sg * 0.30
                    c0, c1 = mix(dark, light, clamp(t0 * 0.8 + j + 0.12 * h)), mix(dark, light, clamp(t1 * 0.9 + j + 0.15 * h))
                    c0, c1 = dusted(c0, 0.75 + j), dusted(c1, 0.95 + j)
                    ce = mix(mix(dark, light, clamp(0.45 + 0.5 * t1 + j)), tip, 0.30 * t1)
                    tri = [(p0, c0), (e, ce), (p1, c1)] if sg < 0 else [(p0, c0), (p1, c1), (e, ce)]
                    b.face([x[0] for x in tri], [nn] * 3, [x[1] for x in tri], 1)
    # a dark core, so that no light falls through the middle
    for k in range(7):
        a, c = math.tau * k / 7, math.tau * (k + 1) / 7
        b.face([polar(a, 1.5, 2.3), polar(c, 1.5, 2.3), V(0, 0, H - 1.2)], [polar(a, 1, 0.3), polar(c, 1, 0.3), polar(a, 1, 0.3)], [dark] * 3, 1)
    for k in range(5):
        a, c = math.tau * k / 5, math.tau * (k + 1) / 5
        b.face([polar(a, 0.22, H - 1.5), polar(c, 0.22, H - 1.5), V(0, 0, H + 0.3)], [polar(a, 1, 0.4), polar(c, 1, 0.4), UP], [light, light, dusted(tip, 1)], 1)


def snow_spruce(b, far): spruce(b, far, (0.04, 0.10, 0.07), (0.13, 0.25, 0.15), snow=0.88)


def pine_bark(p, a):
    return mix(BROWN(p, a), (0.62, 0.34, 0.17), clamp((p.z - 4.0) / 5.0) * 0.75)


def pine_clumps(r):
    out = [(V(0.5, 0.1, 14.2), V(1.9, 1.8, 0.95))]
    for k in range(9):
        h = k / 8; a = k * 2.4 + r.uniform(-0.3, 0.3); s = r.uniform(1.35, 1.75) * (1.12 - 0.2 * h)
        out.append((polar(a, (3.1 - 1.7 * h) * r.uniform(0.85, 1.15), 8.6 + 4.9 * h), V(s, s, s * 0.46)))
    return out


pine = broadleaf(pine_clumps, (0.045, 0.12, 0.075), (0.23, 0.38, 0.19), (0.34, 0.46, 0.22), pine_bark, 13.8, 0.40, 7.2, (7.5, 0.62, 3.4),
                 [(V(0.3, 0, 13.4), V(2.5, 2.5, 1.3)), (V(1.8, 1.0, 10.8), V(2.6, 2.4, 1.0)), (V(-1.9, -0.7, 10.2), V(2.6, 2.4, 1.0))], lean=0.03, rise=0.25, limb=0.32, tip=0.35)


def willow(b, far):
    dark, light, acc = (0.12, 0.19, 0.06), (0.47, 0.56, 0.22), (0.60, 0.64, 0.28)
    if far:
        far_trunk(b, 6.0, 0.6, GREY)
        Crown([(V(0, 0, 7.0), V(4.0, 4.0, 2.8)), (V(0, 0, 4.5), V(4.5, 4.5, 3.1))], dark, light).lumps(b, 1, 1.0, -0.12)
        return
    clumps = [(V(0, 0, 8.4), V(2.4, 2.4, 1.5))]
    for k in range(7):
        a = math.tau * k / 7 + b.r.uniform(-0.2, 0.2); s = b.r.uniform(1.5, 1.9)
        clumps.append((polar(a, b.r.uniform(2.3, 2.9), b.r.uniform(6.6, 7.7)), V(s, s, s * 0.72)))
    cr = Crown(clumps, dark, light, acc); cr.lo = 1.0
    line = trunk(b, 6.4, 0.58, GREY, lean=0.05, tip=0.45)
    limbs(b, line, cr, 0.24, GREY, 2.2, 0.8, 2)
    cr.lumps(b, 1, 0.84, -0.22)
    cr.sprays(b, 6.5, 0.60, 2.4, droop=0.9)
    # curtains of hanging twigs: narrow ribbons, leaves in two widths
    mid = b.level == 1
    for k in range(100 if mid else 430):
        a = b.r.uniform(0, math.tau); r = 4.5 * b.r.uniform(0.35, 1.0) ** 0.5
        top = 8.8 - 0.105 * r * r - b.r.uniform(0.0, 1.0)
        l = (top - b.r.uniform(0.7, 2.6)) * (0.55 + 0.45 * r / 4.5)
        o, s = polar(a, 1, 0), polar(a + math.pi / 2 + b.r.uniform(-0.7, 0.7), 1, 0)
        w = b.r.uniform(0.07, 0.15) * (2.6 if mid else 1.0); j = b.r.uniform(-0.38, 0.30); ph = b.r.uniform(0, 6)
        def p(t): return polar(a, r, top) + o * (0.75 * math.sin(t * 1.8) - 0.35) - UP * l * t + s * 0.16 * math.sin(ph + 5 * t)
        ws = [0.4, 1.0, 0.75, 1.0, 0.0]
        for i in range(4):
            t0, t1 = i / 4, (i + 1) / 4
            c0, c1 = [mix(dark, light, clamp(0.98 - 0.45 * t + j + 0.25 * (r / 4.5 - 0.6))) for t in (t0, t1)]
            pts = [p(t0) - s * w * ws[i], p(t0) + s * w * ws[i], p(t1) + s * w * ws[i + 1], p(t1) - s * w * ws[i + 1]]
            nn = o * 0.8 + UP * 0.45 + s * 0.5 * math.sin(ph)
            b.face(pts if ws[i + 1] else pts[:3], [nn] * (4 if ws[i + 1] else 3), [c0, c0, c1, c1][:4 if ws[i + 1] else 3], 1)


def dead(b, far):
    """No leaves at all: a storm-broken grey tree. (Its leaf part is a little moss, so that every tree has both parts.)"""
    wood = bark((0.50, 0.46, 0.40), (0.24, 0.21, 0.18))
    moss = (0.24, 0.29, 0.12)
    n = 5 if far else 8
    if far: far_trunk(b, 8.6, 0.42, wood)
    else: line = trunk(b, 8.8, 0.46, wood, lean=0.07, tip=0.16, flare=2.0)
    for k in range(n):
        a = k * 2.4 + 0.5; z = 3.0 + 5.2 * k / (n - 1); l = 3.5 - 0.27 * z + b.r.uniform(-0.3, 0.5)
        s = V(0, 0, z) if far else at(line, z)
        e = s + polar(a, l, l * b.r.uniform(0.45, 0.95))
        if far:
            b.tube([s, e], [0.15, 0.03], 3, wood); continue
        pts = b.limb(s, e, 0.19 - 0.012 * z, 0.03, 5, wood, sag=0.10)
        for q in range(0 if b.level == 1 else 4):
            f = pts[1 + q % 3]; d = polar(a + b.r.choice([-1, 1]) * b.r.uniform(0.5, 1.2), 1, b.r.uniform(0.2, 1.1)).normalized()
            m = f + d * l * b.r.uniform(0.28, 0.5)
            b.limb(f, m, 0.055, 0.012, 3, wood, steps=2)
    for k in range(4 if b.level else 26):
        a = b.r.uniform(0, 6.28); z = b.r.uniform(0.0, 1.5); r = 0.50 + 0.35 * clamp(0.5 - z)
        p = polar(a, r, z); s = polar(a + math.pi / 2, 1, 0) * b.r.uniform(0.10, 0.22); o = polar(a, 1, 0.3)
        b.face([p - s, p - UP * 0.18, p + s, p + UP * 0.22], [o] * 4, [mix(moss, (0.12, 0.15, 0.06), b.r.random())] * 4, 1)


def beech_clumps(r):
    out = [(V(0, 0, 15.2), V(1.9, 1.9, 1.8)), (V(0, 0, 9.5), V(2.8, 2.8, 3.4))]
    for z, n, rr, s0 in ((5.8, 6, 3.0, 1.8), (8.7, 7, 3.4, 1.9), (11.6, 6, 2.8, 1.85), (13.8, 4, 1.6, 1.6)):
        for k in range(n):
            a = math.tau * k / n + z + r.uniform(-0.25, 0.25); s = s0 * r.uniform(0.9, 1.15)
            out.append((polar(a, rr * r.uniform(0.9, 1.1), z + r.uniform(-0.6, 0.6)), V(s, s, s * 0.85)))
    return out


def cherry_clumps(r):
    out = [(V(0, 0, 6.4), V(1.9, 1.9, 1.1))]
    for k in range(8):
        a = math.tau * k / 8 + r.uniform(-0.25, 0.25); s = r.uniform(1.25, 1.65)
        out.append((polar(a, r.uniform(2.3, 3.2), r.uniform(4.2, 5.7)), V(s, s, s * 0.70)))
    return out


def rowan_clumps(r):
    out = [(V(0, 0, 7.4), V(1.1, 1.1, 1.2))]
    for k in range(9):
        a = k * 2.4 + r.uniform(-0.3, 0.3); h = k / 8; s = r.uniform(0.95, 1.25)
        out.append((polar(a, 1.7 - 0.9 * h, 3.4 + 3.4 * h), V(s, s, s * 0.9)))
    return out


def umbrella_clumps(r):
    out = [(V(0, 0, 11.6), V(2.6, 2.6, 0.95))]
    for k in range(8):
        a = math.tau * k / 8 + r.uniform(-0.2, 0.2); s = r.uniform(1.7, 2.1)
        out.append((polar(a, r.uniform(3.2, 4.0), r.uniform(10.3, 11.0)), V(s, s, s * 0.42)))
    return out


def bush_clumps(r):
    out = [(V(0, 0, 1.25), V(1.0, 1.0, 0.85))]
    for k in range(5):
        a = math.tau * k / 5 + r.uniform(-0.3, 0.3); s = r.uniform(0.65, 0.95)
        out.append((polar(a, r.uniform(0.75, 1.1), r.uniform(0.5, 0.85)), V(s, s, s * 0.85)))
    return out


DARKWOOD = bark((0.27, 0.18, 0.16), (0.13, 0.09, 0.08))
beech = broadleaf(beech_clumps, (0.07, 0.17, 0.045), (0.36, 0.52, 0.17), (0.46, 0.56, 0.20), GREY, 14.2, 0.50, 3.4, (3.6, 0.74),
                  [(V(0, 0, 7.6), V(4.6, 4.6, 3.6)), (V(0.3, 0, 12.6), V(3.5, 3.5, 4.0))], rise=0.9, limb=0.34, twigs=1)
cherry = broadleaf(cherry_clumps, (0.55, 0.25, 0.34), (0.97, 0.76, 0.82), (1.0, 0.92, 0.93), DARKWOOD, 5.6, 0.32, 1.6, (8.5, 0.42),
                   [(V(0, 0, 5.3), V(4.1, 4.1, 1.9))], lean=0.08, rise=0.5, limb=0.45)
rowan = broadleaf(rowan_clumps, (0.07, 0.15, 0.05), (0.33, 0.45, 0.16), (0.95, 0.10, 0.04), GREY, 7.0, 0.20, 1.6, (9.0, 0.42),
                  [(V(0, 0, 4.4), V(2.4, 2.4, 2.0)), (V(0, 0, 6.9), V(1.6, 1.6, 1.8))], rise=0.9, limb=0.4)
umbrella = broadleaf(umbrella_clumps, (0.05, 0.13, 0.06), (0.28, 0.42, 0.18), (0.38, 0.50, 0.22), pine_bark, 11.0, 0.42, 6.6, (5.6, 0.66, 3.0),
                     [(V(0, 0, 11.0), V(5.3, 5.3, 1.5))], lean=0.05, rise=0.95, limb=0.36, tip=0.45)
bush = broadleaf(bush_clumps, (0.06, 0.14, 0.04), (0.31, 0.45, 0.14), (0.44, 0.52, 0.18), BROWN, 1.3, 0.07, 0.15, (9.0, 0.36),
                 [(V(0, 0, 0.85), V(1.75, 1.75, 1.15))], rise=0.5, limb=0.6, twigs=1)

KINDS = [("spruce", spruce, 11), ("pine", pine, 23), ("oak", oak, 31), ("birch", birch, 47), ("maple", maple, 53), ("poplar", poplar, 61), ("willow", willow, 71), ("dead", dead, 83),
         ("beech", beech, 91), ("cherry", cherry, 97), ("rowan", rowan, 101), ("umbrella", umbrella, 107), ("snow_spruce", snow_spruce, 11), ("bush", bush, 113)]


def material(name, rough):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out, bsdf, col = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeBsdfPrincipled"), nt.nodes.new("ShaderNodeVertexColor")
    col.layer_name = "Col"
    out.location, col.location = (300, 0), (-250, 0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Specular IOR Level"].default_value = 0.2
    nt.links.new(col.outputs["Color"], bsdf.inputs["Base Color"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    m.use_backface_culling = False
    return m


old = bpy.data.collections.get("Game")
if old:
    for o in list(old.objects): bpy.data.objects.remove(o)
    bpy.data.collections.remove(old)
for me in [m for m in bpy.data.meshes if m.users == 0]: bpy.data.meshes.remove(me)
game = bpy.data.collections.new("Game")
bpy.context.scene.collection.children.link(game)
mats = [material("Tree_Bark", 0.95), material("Tree_Leaves", 0.85)]
for i, (name, make, seed) in enumerate(KINDS):
    for level, end in enumerate(("", "_mid", "_far")):
        b = Build(seed, level)
        make(b, level == 2)
        if level == 2: b.m = [1] * len(b.m)
        o = b.make(name + end, game, mats)
        o.location = (i * 13.0, 30.0 * level, 0)      # laid out side by side; the export puts each at the origin
        tris = [sum(len(f) - 2 for f, m in zip(b.f, b.m) if m == k) for k in (0, 1)]
        print(f"{o.name:16} bark {tris[0]:5} leaves {tris[1]:5} tris  size {o.dimensions.x:.1f} x {o.dimensions.y:.1f}, {o.dimensions.z - 0.8:.1f} m high")
