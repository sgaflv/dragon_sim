"""Small signed-distance-field sculpting engine (numpy + scikit-image marching cubes).

A model is an ordered list of operations (union / subtract / intersect with a smoothing radius k)
applied to a dense grid. Each primitive is only evaluated inside its own bounding box (+ k),
so hundreds of anatomical primitives stay cheap. Units: metres. Blender convention: Z up, front -Y.

Symmetric models are evaluated on the x >= 0 half and mirrored.
"""
from __future__ import annotations

import numpy as np

# ----------------------------------------------------------------------------- math helpers

def v(*a):
    return np.asarray(a if len(a) > 1 else a[0], dtype=np.float64)


def norm(a):
    a = np.asarray(a, dtype=np.float64)
    return a / np.linalg.norm(a)


def frame(axis, up=(0, -1, 0)):
    """Orthonormal frame (columns x', y', z') with z' along axis and x' as close to `up` as possible."""
    z = norm(axis)
    up = np.asarray(up, dtype=np.float64)
    x = up - np.dot(up, z) * z
    if np.linalg.norm(x) < 1e-6:
        x = np.cross(z, [1.0, 0, 0])
        if np.linalg.norm(x) < 1e-6:
            x = np.cross(z, [0, 1.0, 0])
    x = norm(x)
    y = np.cross(z, x)
    return np.stack([x, y, z], axis=1)


def rot(rx=0.0, ry=0.0, rz=0.0):
    """Rotation matrix from XYZ Euler angles in degrees."""
    rx, ry, rz = np.radians([rx, ry, rz])
    cx, sx, cy, sy, cz, sz = np.cos(rx), np.sin(rx), np.cos(ry), np.sin(ry), np.cos(rz), np.sin(rz)
    X = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    Y = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Z = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return Z @ Y @ X

# ----------------------------------------------------------------------------- primitives
# Each primitive: .bounds() -> (min3, max3); .dist(P) with P (...,3) float32 -> (...) distances.

class Ellipsoid:
    def __init__(self, c, r, R=None):
        self.c = v(c); self.r = v(r); self.R = np.eye(3) if R is None else np.asarray(R, float)

    def bounds(self):
        ext = np.abs(self.R) @ self.r
        return self.c - ext, self.c + ext

    def dist(self, P):
        q = (P - self.c.astype(np.float32)) @ self.R.astype(np.float32)
        r = self.r.astype(np.float32)
        k0 = np.linalg.norm(q / r, axis=-1)
        k1 = np.linalg.norm(q / (r * r), axis=-1)
        return k0 * (k0 - 1.0) / np.maximum(k1, 1e-9)


def Sphere(c, r):
    return Ellipsoid(c, (r, r, r))


def Muscle(a, b, w, d, up=(0, -1, 0), extend=0.0, shift=0.0):
    """Ellipsoid spanning segment a->b (plus `extend` on both ends); w = radius along `up` side axis...
    w: radius along the frame x' (towards `up`), d: radius along y'. shift moves it along x'."""
    a, b = v(a), v(b)
    R = frame(b - a, up)
    c = (a + b) / 2 + R[:, 0] * shift
    L = np.linalg.norm(b - a) / 2 + extend
    return Ellipsoid(c, (w, d, L), R)


class RoundCone:
    """Capsule with radius r1 at a and r2 at b (exact SDF, iq)."""
    def __init__(self, a, b, r1, r2=None):
        self.a = v(a); self.b = v(b); self.r1 = float(r1); self.r2 = float(r1 if r2 is None else r2)

    def bounds(self):
        r = max(self.r1, self.r2)
        return np.minimum(self.a, self.b) - r, np.maximum(self.a, self.b) + r

    def dist(self, P):
        # Linear-radius capsule: robust in float32 (the exact round-cone formula is unstable for short segments).
        a = self.a.astype(np.float32); ba = (self.b - self.a).astype(np.float32)
        pa = P - a
        h = np.clip((pa @ ba) / float(ba @ ba), 0.0, 1.0)
        return np.linalg.norm(pa - h[..., None] * ba, axis=-1) - (self.r1 + (self.r2 - self.r1) * h)


def Capsule(a, b, r):
    return RoundCone(a, b, r, r)


class Chain:
    """Smooth tube through points with per-point radii (a union of round cones)."""
    def __init__(self, pts, radii):
        self.parts = [RoundCone(pts[i], pts[i + 1], radii[i], radii[i + 1]) for i in range(len(pts) - 1)]

    def bounds(self):
        bs = [p.bounds() for p in self.parts]
        return np.min([b[0] for b in bs], 0), np.max([b[1] for b in bs], 0)

    def dist(self, P):
        d = self.parts[0].dist(P)
        for p in self.parts[1:]:
            d = np.minimum(d, p.dist(P))
        return d


class Box:
    """Rounded box, half extents h, rounding rr, rotation R."""
    def __init__(self, c, h, R=None, rr=0.0):
        self.c = v(c); self.h = v(h); self.R = np.eye(3) if R is None else np.asarray(R, float); self.rr = rr

    def bounds(self):
        ext = np.abs(self.R) @ (self.h + self.rr)
        return self.c - ext, self.c + ext

    def dist(self, P):
        q = np.abs((P - self.c.astype(np.float32)) @ self.R.astype(np.float32)) - self.h.astype(np.float32)
        return np.linalg.norm(np.maximum(q, 0), axis=-1) + np.minimum(q.max(-1), 0) - self.rr


class HalfSpace:
    """Everything on the side of the plane opposite to normal n (n points outward = empty side)."""
    def __init__(self, p, n, box):
        self.p = v(p); self.n = norm(n); self.box = (v(box[0]), v(box[1]))

    def bounds(self):
        return self.box

    def dist(self, P):
        return (P - self.p.astype(np.float32)) @ self.n.astype(np.float32)

# ----------------------------------------------------------------------------- smooth booleans

def smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0.0, 1.0)
    return b * (1 - h) + a * h - k * h * (1 - h)


def smax(a, b, k):
    return -smin(-a, -b, k)

# ----------------------------------------------------------------------------- field

class Field:
    def __init__(self, lo, hi, h, mirror_x=True, empty=0.25):
        self.h = h
        self.mirror = mirror_x
        lo = np.array(lo, float); hi = np.array(hi, float)
        if mirror_x:
            lo[0] = 0.0
        self.lo = lo
        self.n = np.ceil((hi - lo) / h).astype(int) + 1
        self.axes = [(lo[i] + np.arange(self.n[i]) * h).astype(np.float32) for i in range(3)]
        self.D = np.full(self.n, empty, dtype=np.float32)
        self.ops = 0

    def _slices(self, bmin, bmax, pad):
        sl = []
        for i in range(3):
            i0 = int(np.floor((bmin[i] - pad - self.lo[i]) / self.h))
            i1 = int(np.ceil((bmax[i] + pad - self.lo[i]) / self.h)) + 1
            i0 = max(i0, 0); i1 = min(i1, self.n[i])
            if i1 <= i0:
                return None
            sl.append(slice(i0, i1))
        return tuple(sl)

    def apply(self, prim, op="union", k=0.0, pad=0.0):
        bmin, bmax = prim.bounds()
        sl = self._slices(bmin, bmax, max(k, pad) + 2 * self.h if op != "intersect" else 1e9)
        if sl is None:
            return
        X, Y, Z = np.meshgrid(self.axes[0][sl[0]], self.axes[1][sl[1]], self.axes[2][sl[2]], indexing="ij")
        P = np.stack([X, Y, Z], -1)
        d = prim.dist(P).astype(np.float32)
        cur = self.D[sl]
        if op == "union":
            self.D[sl] = smin(cur, d, k)
        elif op == "subtract":
            self.D[sl] = smax(cur, -d, k)
        elif op == "intersect":
            self.D[sl] = smax(cur, d, k)
        else:
            raise ValueError(op)
        self.ops += 1

    def add(self, prim, k=0.0, pad=0.0):
        """pad: evaluate farther out than k needs, for a part that wide blends follow (outside its box the field is just `empty`)."""
        self.apply(prim, "union", k, pad)

    def cut(self, prim, k=0.0):
        self.apply(prim, "subtract", k)

    def full(self):
        if not self.mirror:
            return self.D, self.lo
        D = np.concatenate([self.D[:0:-1], self.D], axis=0)
        lo = self.lo.copy(); lo[0] = -self.axes[0][-1]
        return D, lo

    def mesh(self, smooth_iters=6):
        from skimage import measure
        D, lo = self.full()
        Dp = np.pad(D, 1, constant_values=1.0)
        verts, faces, _, _ = measure.marching_cubes(Dp, 0.0, spacing=(self.h,) * 3)
        verts = verts + (lo - self.h)
        # skimage winding with a field negative inside already gives outward normals (checked: positive volume)
        if smooth_iters:
            import trimesh
            m = trimesh.Trimesh(verts, faces, process=True)
            parts = m.split(only_watertight=False)
            if len(parts) > 1:  # drop enclosed voids (inward winding -> negative volume) and tiny slivers
                m = trimesh.util.concatenate([q for q in parts if len(q.faces) >= 40 and q.volume > 0])
            trimesh.smoothing.filter_taubin(m, lamb=0.5, nu=-0.53, iterations=smooth_iters)
            verts, faces = np.asarray(m.vertices), np.asarray(m.faces)
        return verts.astype(np.float32), faces.astype(np.int32)

# ----------------------------------------------------------------------------- io

def write_ply(path, verts, faces, **attributes):
    """attributes: name = one float per vertex; Blender imports them as attributes of the mesh."""
    import os
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "wb") as f:
        f.write((f"ply\nformat binary_little_endian 1.0\nelement vertex {len(verts)}\n"
                 "property float x\nproperty float y\nproperty float z\n" + "".join(f"property float {n}\n" for n in attributes) +
                 f"element face {len(faces)}\nproperty list uchar int vertex_indices\nend_header\n").encode())
        f.write(np.ascontiguousarray(np.column_stack([verts, *attributes.values()]), dtype="<f4").tobytes())
        fa = np.empty(len(faces), dtype=[("n", "u1"), ("i", "<i4", 3)])
        fa["n"] = 3; fa["i"] = faces
        f.write(fa.tobytes())


# ----------------------------------------------------------------------------- relief (displacement) layer
# Fine anatomy is applied after meshing as smooth displacement along vertex normals:
# Bump = anisotropic gaussian (+height), Groove = gaussian of the distance to a polyline (-depth).
# Features given for the +x side are mirrored with |x| when mirror=True.

class Bump:
    def __init__(self, c, r, h, R=None):
        self.c = v(c); self.r = v(r); self.h = h; self.R = np.eye(3) if R is None else np.asarray(R, float)

    def eval(self, P):
        q = (P - self.c) @ self.R / self.r
        return self.h * np.exp(-(q * q).sum(-1))


def MuscleBump(a, b, w, d, h, up=(0, -1, 0)):
    a, b = v(a), v(b)
    R = frame(b - a, up)
    return Bump((a + b) / 2, (w, d, np.linalg.norm(b - a) / 2), h, R)


class Groove:
    def __init__(self, pts, width, depth):
        self.p = [v(q) for q in pts]; self.w = width; self.d = depth

    def eval(self, P):
        dmin = np.full(len(P), 1e9)
        for a, b in zip(self.p[:-1], self.p[1:]):
            ba = b - a
            h = np.clip(((P - a) @ ba) / (ba @ ba), 0, 1)
            dmin = np.minimum(dmin, np.linalg.norm(P - a - h[:, None] * ba, axis=1))
        return -self.d * np.exp(-(dmin / self.w) ** 2)


def apply_relief(verts, faces, features, mirror=True, smooth_iters=2):
    import trimesh
    m = trimesh.Trimesh(verts, faces, process=False)
    N = np.asarray(m.vertex_normals)
    P = np.asarray(verts, dtype=np.float64).copy()
    if mirror:
        P[:, 0] = np.abs(P[:, 0])
    disp = np.zeros(len(P))
    for f in features:
        disp += f.eval(P)
    m.vertices = np.asarray(verts, dtype=np.float64) + N * disp[:, None]
    if smooth_iters:
        trimesh.smoothing.filter_taubin(m, lamb=0.5, nu=-0.53, iterations=smooth_iters)
    return np.asarray(m.vertices, dtype=np.float32), np.asarray(m.faces, dtype=np.int32)


class Group:
    """Hard union of several primitives (so they do not melt into each other), blended as one into the field."""
    def __init__(self, prims):
        self.prims = prims

    def bounds(self):
        bs = [p.bounds() for p in self.prims]
        return np.min([b[0] for b in bs], 0), np.max([b[1] for b in bs], 0)

    def dist(self, P):
        d = self.prims[0].dist(P)
        for p in self.prims[1:]:
            d = np.minimum(d, p.dist(P))
        return d


class Torus:
    """Torus with centre c, ring radius R, tube radius r, axis = ring normal."""
    def __init__(self, c, R, r, axis):
        self.c = v(c); self.R = R; self.r = r; self.Rm = frame(axis)

    def bounds(self):
        e = self.R + self.r
        return self.c - e, self.c + e

    def dist(self, P):
        q = (P - self.c.astype(np.float32)) @ self.Rm.astype(np.float32)
        xy = np.sqrt(q[..., 0] ** 2 + q[..., 1] ** 2) - self.R
        return np.sqrt(xy ** 2 + q[..., 2] ** 2) - self.r


class GridSDF:
    """Wraps a precomputed full-grid distance field (e.g. the body) for trilinear lookups and offset shells."""
    def __init__(self, D, lo, h):
        self.D = D; self.lo = np.asarray(lo, np.float32); self.h = h

    def sample(self, P):
        from scipy.ndimage import map_coordinates
        idx = ((P - self.lo) / self.h).reshape(-1, 3).T
        return map_coordinates(self.D, idx, order=1, mode="nearest").reshape(P.shape[:-1])


class Shell:
    """Shell of thickness th at distance off outside a GridSDF surface, limited to a region primitive (intersection)."""
    def __init__(self, g, off, th, region, k=0.004):
        self.g = g; self.off = off; self.th = th; self.region = region; self.k = k

    def bounds(self):
        return self.region.bounds()

    def dist(self, P):
        d = np.abs(self.g.sample(P) - self.off - self.th / 2) - self.th / 2
        return smax(d, self.region.dist(P), self.k)


class Slab:
    """|n.(p - p0)| <= h, limited to a bounding box (for bounds)."""
    def __init__(self, p0, n, h, box):
        self.p0 = v(p0); self.n = norm(n); self.h = h; self.box = (v(box[0]), v(box[1]))

    def bounds(self):
        return self.box

    def dist(self, P):
        return np.abs((P - self.p0.astype(np.float32)) @ self.n.astype(np.float32)) - self.h


class Inter:
    """Intersection of primitives (bounds = intersection of their boxes)."""
    def __init__(self, *prims, k=0.0):
        self.prims = prims; self.k = k

    def bounds(self):
        bs = [p.bounds() for p in self.prims]
        return np.max([q[0] for q in bs], 0), np.min([q[1] for q in bs], 0)

    def dist(self, P):
        d = self.prims[0].dist(P)
        for p in self.prims[1:]:
            d = smax(d, p.dist(P), self.k)
        return d
