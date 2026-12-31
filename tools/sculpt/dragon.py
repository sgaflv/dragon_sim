#!/usr/bin/env python3
"""The player's dragon: sculpts the body and the wing membranes, and writes the skeleton they are built on.

    python3 tools/sculpt/dragon.py [--h 0.013] [--only-head]

Writes art/dragon/source/dragon_high.ply (body, closed, with mask attributes for the bake),
art/dragon/source/membrane.ply (both wing membranes and the two tail fins, thin sheets) and art/dragon/skeleton.json.
Units metres, Blender axes: Z up, the dragon looks along -Y, +X is its left side (.L).
Every joint the rig uses is defined here once: the sculpt is built around the skeleton, not the other way round.

Design (after the owner's draft, drafts/dragon.jpeg; our own shapes): a slender four-legged dragon with a long
S-shaped neck, a short angular head with a heavy brow and a crown of swept-back spikes, a compact deep chest,
large bat-like wings of four fingers and a long thin tail. About 12.5 m from snout to tail, wingspan about 18 m.
"""
from __future__ import annotations

import argparse, json, os, sys, time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sdf import Box, Chain, Ellipsoid, Field, HalfSpace, Inter, Muscle, RoundCone, Sphere, frame, norm, rot, v, write_ply

OUT = "art/dragon"

# ----------------------------------------------------------------------------- anatomy (left side, x >= 0)

def wing_z(x):
    """Height of the spread wing's plane: it rises outward (a dihedral of about 6 degrees)."""
    return 2.80 + 0.11 * max(x - 0.5, 0.0)


def wp(x, y, dz=0.0):
    return (x, y, wing_z(x) + dz)


def lerp(a, b, t):
    return tuple(np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t)


# spine centre line
PELVIS = (0, 1.00, 2.00)
SPINE1 = (0, 0.20, 1.95)
CHEST = (0, -0.70, 2.02)
# the neck: an S rising from the chest, NECK_STRETCH times the first design's length, resampled to NECK_BONES bones
NECK_STRETCH = 1.5
NECK_BONES = 6
_NECK0 = np.array([(0, -1.80, 2.40), (0, -2.40, 2.98), (0, -2.78, 3.55), (0, -3.10, 3.98), (0, -3.52, 4.22)], float)
_NECK0_R = [0.58, 0.42, 0.33, 0.28, 0.255]


def _neck():
    pts = _NECK0[0] + (_NECK0 - _NECK0[0]) * NECK_STRETCH
    seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(seg)]) / seg.sum()
    u = np.linspace(0, 1, NECK_BONES + 1)
    # a smooth curve through the points (Catmull-Rom in the arc parameter), sampled evenly
    from scipy.interpolate import CubicSpline
    cs = CubicSpline(s, pts, bc_type="natural")
    out = [tuple(float(c) for c in cs(t)) for t in u]
    rad = list(np.interp(u, s, _NECK0_R))
    return out, [float(r) for r in rad]


NECK, NECK_R = _neck()
TAIL = [PELVIS, (0, 1.65, 2.02), (0, 2.40, 1.86), (0, 3.20, 1.58), (0, 4.00, 1.26), (0, 4.80, 0.98),
        (0, 5.60, 0.78), (0, 6.40, 0.64), (0, 7.20, 0.58), (0, 7.95, 0.62), (0, 8.60, 0.74)]
TAIL_R = [0.58, 0.48, 0.38, 0.29, 0.22, 0.165, 0.12, 0.088, 0.062, 0.04, 0.014]

# the head is sculpted in a frame of its own: origin at the top of the neck, looking along -Y, then pitched down
HEAD_PIVOT = NECK[-1]
HEAD_PITCH = 16.0                       # degrees, nose down
HEAD_R = rot(rx=HEAD_PITCH)
HEAD_SIZE = 1.12                        # the head frame is scaled by this
MOUTH_OPEN = 9.0                        # degrees: the mouth is sculpted a little open, so it has an inside
HINGE_L = (0, -0.20, -0.13)            # jaw hinge, head frame
SNOUT_L = (0, -1.06, -0.05)


def hw(p):
    """A point of the head frame in the world."""
    return tuple(np.array(HEAD_PIVOT) + HEAD_SIZE * HEAD_R @ np.array(p, float))


SNOUT, HINGE = hw(SNOUT_L), hw(HINGE_L)
EYE_C, EYE_R = (0.207, -0.502, 0.085), rot(rx=-10, rz=-18)    # the left eye, head frame

# front leg: shoulder, elbow (points back), wrist, ball of the hand, toe tips (the last one is the thumb)
FL = dict(shoulder=(0.62, -1.42, 1.80), elbow=(0.84, -1.02, 1.06), wrist=(0.88, -1.48, 0.36), ball=(0.91, -1.66, 0.13),
          toes=[(0.76, -2.12, 0.06), (0.93, -2.20, 0.06), (1.10, -2.10, 0.06), (0.70, -1.56, 0.16)])
# hind leg: hip, knee (points forward), hock, ball of the foot, toe tips (the last one is the spur behind)
HL = dict(hip=(0.64, 1.10, 1.85), knee=(0.86, 0.48, 1.06), hock=(0.89, 1.18, 0.47), ball=(0.91, 0.84, 0.12),
          toes=[(0.73, 0.32, 0.06), (0.92, 0.24, 0.06), (1.11, 0.33, 0.06), (0.89, 1.17, 0.11)])
# wing, spread flat: shoulder, elbow, wrist, then four fingers (knuckle, tip), leading one first
WING = dict(shoulder=wp(0.48, -1.30), elbow=wp(2.35, -1.02, 0.05), wrist=wp(3.90, -1.32),
            f=[(wp(6.10, -1.10), wp(9.00, -0.55)), (wp(5.85, 0.10), wp(8.20, 1.45)),
               (wp(5.20, 0.95), wp(6.80, 3.05)), (wp(4.55, 1.30), wp(4.90, 3.65))],
            thumb=wp(4.05, -1.70, -0.05))
WING_ROOT_TRAIL = wp(0.36, 1.45)        # where the membrane meets the back, behind


def skeleton():
    """Deform bones: name, head, tail, parent. Left limbs end in .L; the .R ones are mirrored copies."""
    b = [("root", (0, 0, 0), (0, -0.8, 0), None),
         ("pelvis", PELVIS, SPINE1, "root"),
         ("spine", SPINE1, CHEST, "pelvis"),
         ("chest", CHEST, NECK[0], "spine")]
    names = [f"neck{i + 1}" for i in range(NECK_BONES)]
    for i, n in enumerate(names):
        b.append((n, NECK[i], NECK[i + 1], "chest" if i == 0 else names[i - 1]))
    b.append(("head", HEAD_PIVOT, SNOUT, names[-1]))
    chin = np.array(HINGE_L) + rot(rx=MOUTH_OPEN) @ np.array([0, -0.80, -0.08])
    b.append(("jaw", HINGE, hw(chin), "head"))
    for i in range(len(TAIL) - 1):
        b.append((f"tail{i + 1}", TAIL[i], TAIL[i + 1], "pelvis" if i == 0 else f"tail{i}"))
    toe_mid = tuple(np.mean(FL["toes"][:3], 0))
    b += [("upperarm.L", FL["shoulder"], FL["elbow"], "chest"), ("forearm.L", FL["elbow"], FL["wrist"], "upperarm.L"),
          ("hand.L", FL["wrist"], FL["ball"], "forearm.L"), ("fingers.L", FL["ball"], toe_mid, "hand.L")]
    toe_mid = tuple(np.mean(HL["toes"][:3], 0))
    b += [("thigh.L", HL["hip"], HL["knee"], "pelvis"), ("shin.L", HL["knee"], HL["hock"], "thigh.L"),
          ("foot.L", HL["hock"], HL["ball"], "shin.L"), ("toes.L", HL["ball"], toe_mid, "foot.L")]
    w = WING
    b += [("wing_upper.L", w["shoulder"], w["elbow"], "chest"), ("wing_fore.L", w["elbow"], w["wrist"], "wing_upper.L")]
    for i, (k, t) in enumerate(w["f"], 1):
        b += [(f"finger{i}a.L", w["wrist"], k, "wing_fore.L"), (f"finger{i}b.L", k, t, f"finger{i}a.L")]
    out = []
    for n, h, t, p in b:
        out.append(dict(name=n, head=[float(c) for c in h], tail=[float(c) for c in t], parent=p))
        if n.endswith(".L"):
            out.append(dict(name=n[:-2] + ".R", head=[-float(h[0]), *map(float, h[1:])], tail=[-float(t[0]), *map(float, t[1:])],
                            parent=p[:-2] + ".R" if p.endswith(".L") else p))
    return out

# ----------------------------------------------------------------------------- helpers

# Part ids, stored per vertex: the weights only mix bones of a part and its neighbours.
PARTS = ["body", "neck", "head", "jaw", "tail", "fleg", "hleg", "wing"]


class Xform:
    """A primitive moved into place: world = o + s * R @ local (exact for distance fields)."""
    def __init__(self, prim, o, R=None, s=1.0):
        self.p = prim; self.o = v(o); self.R = np.eye(3) if R is None else np.asarray(R, float); self.s = s

    def bounds(self):
        lo, hi = self.p.bounds()
        cs = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
        w = self.o + self.s * cs @ self.R.T
        return w.min(0), w.max(0)

    def dist(self, P):
        local = ((P - self.o.astype(np.float32)) @ self.R.astype(np.float32)) / np.float32(self.s)
        return self.p.dist(local) * np.float32(self.s)


class Tagged:
    def __init__(self):
        self.prims = []     # (part, kind, prim); kind: skin, horn, tooth, eye, claw
        self.wedge = None   # the mouth cut

    def __call__(self, part, prim, kind="skin"):
        self.prims.append((part, kind, prim))
        return prim


def plane_xy(a, b, outward):
    """A vertical plane through the points a, b (x, y); returns (point, normal) with the normal turned to `outward`."""
    a, b = np.array(a, float), np.array(b, float)
    d = b - a; n = np.array([d[1], -d[0]]); n /= np.linalg.norm(n)
    if np.dot(n, outward) < 0: n = -n
    return (a[0], a[1], 0.0), (n[0], n[1], 0.0)


def plane_yz(a, b, up):
    """A plane across the head through the points a, b (y, z), normal turned to `up` (in y, z)."""
    a, b = np.array(a, float), np.array(b, float)
    d = b - a; n = np.array([-d[1], d[0]]); n /= np.linalg.norm(n)
    if np.dot(n, up) < 0: n = -n
    return (0.0, a[0], a[1]), (0.0, n[0], n[1])

# ----------------------------------------------------------------------------- head (head frame)

def head(add, cut, T):
    """add(part, prim, k, kind) and cut(prim, k) take primitives in the head frame."""
    BIG = (v(-1, -1.420, -0.8), v(1, 0.6, 0.8))
    # cranium: a broad back of the skull
    add("head", Ellipsoid((0, -0.26, 0.03), (0.25, 0.34, 0.22)), 0.0)
    add("head", Ellipsoid((0, -0.10, -0.02), (0.22, 0.22, 0.20)), 0.08)
    # muzzle: a tapering wedge with flat sides and a flat bridge, edges rounded by the blend
    p, n = plane_xy((0.215, -0.40), (0.09, -1.063), (1, 0))
    top_p, top_n = plane_yz((-0.400, 0.20), (-1.080, 0.025), (0.000, 1))
    muzzle = Inter(Chain([(0, -0.36, 0.02), (0, -0.723, -0.02), (0, -1.046, -0.05)], [0.22, 0.155, 0.095]),
                   HalfSpace(p, n, BIG), HalfSpace(top_p, top_n, BIG), k=0.045)
    add("head", muzzle, 0.10)
    add("head", Ellipsoid((0, -0.99, -0.045), (0.07, 0.11, 0.07)), 0.04)          # nose pad, a little hooked
    add("head", Ellipsoid((0.045, -0.987, 0.02), (0.035, 0.085, 0.035)), 0.03)    # nostril rims
    cut(Ellipsoid((0.06, -1.03, 0.012), (0.016, 0.028, 0.013), rot(rz=-20)), 0.01)
    add("head", Chain([(0, -0.910, 0.035), (0, -0.587, 0.15), (0, -0.40, 0.21)], [0.03, 0.035, 0.03]), 0.05)  # bridge ridge
    # brow: a heavy ridge over the eye, running back into the crown
    add("head", Chain([(0.125, -0.655, 0.105), (0.215, -0.502, 0.175), (0.245, -0.32, 0.20), (0.235, -0.10, 0.17)],
                      [0.035, 0.055, 0.058, 0.045]), 0.05)
    # eye under the brow, slanted
    cut(Ellipsoid((0.235, -0.502, 0.085), (0.05, 0.105, 0.05), EYE_R), 0.015)
    add("head", Ellipsoid(EYE_C, (0.042, 0.080, 0.040), EYE_R), 0.006, "eye")
    # cheekbone, from under the eye back to the hinge, and the jaw muscle behind it
    add("head", Chain([(0.17, -0.655, -0.03), (0.235, -0.468, 0.0), (0.27, -0.25, -0.03), (0.25, -0.12, -0.10)],
                      [0.03, 0.05, 0.055, 0.05]), 0.05)
    add("head", Ellipsoid((0.19, -0.16, -0.16), (0.075, 0.15, 0.12)), 0.06)
    # lower jaw: narrow and angular, opened about the hinge
    J = rot(rx=MOUTH_OPEN)
    hx = np.array(HINGE_L)
    jp, jn = plane_xy((0.19, -0.30), (0.07, -0.995), (1, 0))
    jbot_p, jbot_n = plane_yz((-0.250, -0.42), (-0.978, -0.255), (0.000, -1))
    jaw = Inter(Chain([(0, -0.24, -0.26), (0, -0.638, -0.22), (0, -0.978, -0.17)], [0.18, 0.125, 0.08]),
                HalfSpace(jp, jn, BIG), HalfSpace(jbot_p, jbot_n, BIG), k=0.035)
    jaw_open = lambda prim: Xform(Xform(prim, -hx), hx, J)        # rotate about the hinge
    add("jaw", jaw_open(jaw), 0.06)
    add("jaw", jaw_open(Ellipsoid((0.15, -0.26, -0.30), (0.055, 0.16, 0.08), rot(rx=-15))), 0.05)   # angle of the jaw
    add("jaw", jaw_open(Ellipsoid((0, -0.935, -0.13), (0.07, 0.09, 0.06))), 0.04)   # chin
    # the mouth: a wedge between the palate and the top of the jaw
    pal_n = norm((0, 0.03, 1.0))
    jaw_n = J @ pal_n
    BOX = (v(-0.4, -1.250, -0.6), v(0.4, 0.2, 0.4))
    wedge = Inter(HalfSpace(hx + (0, 0, 0.01), pal_n, BOX), HalfSpace(hx - (0, 0, 0.01), -jaw_n, BOX),
                  HalfSpace(hx + (0, -0.02, 0), (0, 1, 0), BOX), Box((0, -0.655, -0.1), (0.205, 0.8, 0.5)), k=0.03)
    cut(wedge, 0.03)
    T.wedge = Xform(wedge, HEAD_PIVOT, HEAD_R, HEAD_SIZE)
    # teeth along both rims, the lower ones between the upper ones
    gap = lambda y: (hx[1] - y) * np.tan(np.radians(MOUTH_OPEN))
    for i in range(9):
        t = i / 8
        y = -0.36 - 0.60 * t
        x = 0.172 - 0.08 * t
        z = hx[2] + 0.01 + (y - hx[1]) * (-pal_n[1] / pal_n[2])
        L = 0.30 * gap(y) + 0.022 + (0.035 if i == 6 else 0.0)            # one longer fang a side
        add("head", RoundCone((x, y, z + 0.03), (x - 0.008, y - 0.012, z - L), 0.016 + 0.005 * (i == 6), 0.003), 0.006, "tooth")
        if i < 8:
            y2 = y - 0.045
            q = hx + J @ np.array([0, y2 - hx[1], 0.0])
            L = 0.25 * gap(y2) + 0.02
            xj = 0.85 * (0.19 + (0.07 - 0.19) * np.clip((-y2 - 0.30) / 0.695, 0, 1)) - 0.015   # inside the jaw's side plane
            add("jaw", RoundCone((xj, q[1], q[2] - 0.03), (xj - 0.004, q[1] - 0.008, q[2] + L), 0.014, 0.003), 0.006, "tooth")
    # crown: a fan of long spikes from the back of the skull, sweeping back and up
    for i, phi in enumerate(np.radians([12, 32, 52, 72, 94])):
        base = np.array([0.05 + 0.18 * np.sin(phi), -0.16 + 0.04 * i, 0.03 + 0.19 * np.cos(phi)])
        out = np.array([np.sin(phi) * 0.55, 1.0, np.cos(phi) * 0.45 + 0.25]); out /= np.linalg.norm(out)
        L = [0.85, 0.78, 0.66, 0.52, 0.38][i]
        lift = np.array([0, 0, 0.10 + 0.05 * (i < 2)])
        pts = [base - out * 0.05, base + out * L * 0.35 + lift * 0.3, base + out * L * 0.7 + lift * 0.8, base + out * L + lift * 1.3]
        r0 = [0.06, 0.055, 0.048, 0.04, 0.035][i]
        add("head", Chain(pts, [r0, r0 * 0.7, r0 * 0.4, 0.006]), 0.035, "horn")
    # small spikes at the back of the jaw and on the cheek
    for base, d, L in (((0.22, -0.16, -0.22), (0.35, 1.0, -0.45), 0.24), ((0.27, -0.30, -0.02), (0.6, 1.0, 0.1), 0.18)):
        base = np.array(base); d = np.array(d) / np.linalg.norm(d)
        add("jaw" if base[2] < -0.1 else "head", Chain([base - d * 0.03, base + d * L * 0.5, base + d * L], [0.035, 0.02, 0.005]), 0.025, "horn")

# ----------------------------------------------------------------------------- body

def build(h, only_head=False):
    lo, hi = (-1, HEAD_PIVOT[1] - 1.75, -0.05), (9.45, 9.0, HEAD_PIVOT[2] + 1.15)
    if only_head:
        lo, hi = (-1, HEAD_PIVOT[1] - 1.75, HEAD_PIVOT[2] - 2.2), (1.2, HEAD_PIVOT[1] + 1.4, HEAD_PIVOT[2] + 1.15)
    F = Field(lo, hi, h)
    T = Tagged()
    # pad: ellipsoid distances are only estimates, so blends are evaluated with a margin (no creases at box edges)
    add = lambda part, prim, k, kind="skin", pad=0.0: F.add(T(part, prim, kind), k, max(pad, 1.5 * k + 0.04))
    head(lambda part, prim, k, kind="skin": add(part, Xform(prim, HEAD_PIVOT, HEAD_R, HEAD_SIZE), k * HEAD_SIZE, kind),
         lambda prim, k: F.cut(Xform(prim, HEAD_PIVOT, HEAD_R, HEAD_SIZE), k * HEAD_SIZE), T)
    # --- neck: slender, with a throat that carries the belly plates up to the chin
    add("neck", Chain(NECK, NECK_R), 0.12)
    q1, q2, q3 = NECK[NECK_BONES // 3], NECK[NECK_BONES // 2], NECK[(3 * NECK_BONES) // 4]
    add("neck", Muscle(NECK[0], q2, 0.20, 0.26, up=(0, 0, -1), shift=0.14), 0.16)
    add("neck", Muscle(q2, hw((0, -0.05, -0.10)), 0.13, 0.18, up=(0, 0, -1), shift=0.06), 0.10)
    add("neck", Muscle(NECK[0], q3, 0.12, 0.25, up=(1, 0, 0), shift=0.05), 0.10)               # side muscle
    if not only_head:
        body(F, T, add)
    # --- dorsal spines: a mane down the neck, then smaller ones along the back and the tail
    neck_path = [(p[1], p[2], r) for p, r in zip(NECK[::-1], NECK_R[::-1])]
    neck_path[0] = (neck_path[0][0] + 0.12, neck_path[0][1], neck_path[0][2] * 0.95)   # stop short of the skull
    path = neck_path + [(-1.25, 2.05, 0.88), (-0.10, 1.92, 0.70), (1.00, 1.98, 0.62)] + [(p[1], p[2], r) for p, r in zip(TAIL[1:], TAIL_R[1:])]
    ys = np.array([p[0] for p in path])
    y_top = HEAD_PIVOT[1] + 0.22
    stations = list(np.linspace(y_top, -1.55, 13)) + list(np.linspace(1.0, 8.3, 20))
    for y in stations:
        if only_head and y > HEAD_PIVOT[1] + 1.3:
            continue
        zc = np.interp(y, ys, [p[1] for p in path]); r = np.interp(y, ys, [p[2] for p in path])
        yt = HEAD_PIVOT[1]
        hgt = float(np.interp(y, [yt, yt + 0.6 * (-1.6 - yt), -1.6, 1.0, 3.0, 6.0, 8.3], [0.26, 0.34, 0.30, 0.20, 0.22, 0.13, 0.06]))
        base = 0.04 + 0.10 * hgt
        # on the S of the neck the top is where the line's normal points up
        i = np.searchsorted(ys, y); i = min(max(i, 1), len(ys) - 1)
        tang = np.array([ys[i] - ys[i - 1], path[i][1] - path[i - 1][1]]); tang /= np.linalg.norm(tang)
        up = np.array([-tang[1], tang[0]])
        if up[1] < 0: up = -up
        top = np.array([y, zc]) + up * r * 0.93
        tip = top + up * hgt + tang * hgt * 0.8
        add(part_at(y), RoundCone((0, top[0] - up[0] * 0.04, top[1] - up[1] * 0.04), (0, tip[0], tip[1]), base, 0.005), 0.025, "horn")
    return F, T


def body(F, T, add):
    # --- torso: a deep chest, a narrower waist, hips
    add("body", Ellipsoid((0, -1.25, 2.02), (0.74, 1.00, 0.88), rot(rx=-8)), 0.30)
    add("body", Ellipsoid((0, -0.15, 1.95), (0.66, 1.05, 0.70)), 0.30)
    add("body", Ellipsoid((0, 1.00, 2.00), (0.62, 0.80, 0.62)), 0.30)
    add("body", Ellipsoid((0, -1.05, 1.42), (0.52, 0.80, 0.40)), 0.25)                     # breast keel
    add("body", Ellipsoid((0.36, -1.20, 2.55), (0.30, 0.50, 0.30), rot(rz=-10)), 0.20)     # wing shoulders on the back
    add("body", Muscle((0.40, -1.9, 2.0), (0.55, -1.1, 1.55), 0.10, 0.30, up=(1, 0, 0)), 0.22)  # pectoral
    # --- tail
    add("tail", Chain(TAIL, TAIL_R), 0.30)
    # --- front leg
    fl = FL
    add("fleg", Muscle((0.50, -1.55, 2.30), fl["elbow"], 0.20, 0.30, up=(1, 0, 0), shift=0.05), 0.22)
    add("fleg", Muscle(fl["shoulder"], fl["elbow"], 0.30, 0.28, up=(0, 1, 0)), 0.14)
    add("fleg", Muscle(fl["shoulder"], lerp(fl["shoulder"], fl["elbow"], 0.7), 0.12, 0.22, up=(0, -1, 0), shift=0.10), 0.08)
    add("fleg", RoundCone(fl["elbow"], fl["wrist"], 0.21, 0.14), 0.07)
    add("fleg", Muscle(fl["elbow"], lerp(fl["elbow"], fl["wrist"], 0.6), 0.10, 0.21, up=(0, -1, 0), shift=0.06), 0.06)
    add("fleg", RoundCone(fl["wrist"], fl["ball"], 0.145, 0.125), 0.05)
    claws(F, T, "fleg", fl["ball"], fl["toes"], 0.095)
    # --- hind leg: a big thigh, a lean shin
    hl = HL
    add("hleg", Muscle((0.52, 1.35, 2.05), hl["knee"], 0.28, 0.42, up=(1, 0, 0)), 0.25)
    add("hleg", Muscle(hl["hip"], hl["knee"], 0.34, 0.36, up=(0, -1, 0)), 0.16)
    add("hleg", RoundCone(hl["knee"], hl["hock"], 0.22, 0.14), 0.07)
    add("hleg", Muscle(hl["knee"], lerp(hl["knee"], hl["hock"], 0.6), 0.11, 0.19, up=(0, 1, 0), shift=0.06), 0.05)
    add("hleg", RoundCone(hl["hock"], hl["ball"], 0.14, 0.125), 0.05)
    claws(F, T, "hleg", hl["ball"], hl["toes"], 0.10)
    # --- wing arm and fingers (the membrane is a separate sheet)
    w = WING
    add("wing", RoundCone(w["shoulder"], w["elbow"], 0.20, 0.13), 0.14)
    add("wing", Muscle(w["shoulder"], lerp(w["shoulder"], w["elbow"], 0.55), 0.10, 0.22, up=(0, 0, 1)), 0.10)
    add("wing", RoundCone(w["elbow"], w["wrist"], 0.12, 0.085), 0.05)
    add("wing", Sphere(w["wrist"], 0.11), 0.05)
    add("wing", RoundCone(w["wrist"], w["thumb"], 0.065, 0.04), 0.03)
    tip = (w["thumb"][0] + 0.02, w["thumb"][1] - 0.18, w["thumb"][2] - 0.10)
    add("wing", Chain([w["thumb"], lerp(w["thumb"], tip, 0.6), tip], [0.04, 0.025, 0.004]), 0.015, "claw")
    for k, t in w["f"]:
        add("wing", Chain([w["wrist"], k, t], [0.075, 0.048, 0.014]), 0.03)
        add("wing", Sphere(k, 0.058), 0.03)


def part_at(y):
    return "neck" if y < -1.8 else "body" if y < 1.6 else "tail"


def claws(F, T, part, ball, tips, r):
    """Toes from the ball of the foot to each tip, each ending in a long hooked talon. The last toe is the thumb."""
    ball = np.array(ball)
    for i, tip in enumerate(tips):
        tip = np.array(tip, float)
        knuckle = ball + (tip - ball) * 0.55 + (0, 0, 0.05)
        rr = r * (0.75 if i == len(tips) - 1 else 1.0)
        F.add(T(part, Chain([ball + (0, 0, 0.02), knuckle, tip + (0, 0, 0.035)], [rr, rr * 0.8, rr * 0.55])), 0.04, 0.1)
        d = tip - ball; d[2] = 0; d = d / np.linalg.norm(d)
        c0 = tip + (0, 0, 0.04)
        F.add(T(part, Chain([c0, c0 + d * 0.11 + (0, 0, 0.01), c0 + d * 0.21 + (0, 0, -0.06)], [rr * 0.5, rr * 0.3, 0.004]), "claw"), 0.012)

# ----------------------------------------------------------------------------- membrane

MEMBRANE_THICKNESS = 0.03               # metres


def membrane(spacing=0.15):
    """Both wing membranes as thin closed sheets in the wing plane (top, bottom and a rim), with points on every
    finger so that the sheet bends with the bones. Also returns each vertex's distance to the nearest bone."""
    from matplotlib.path import Path
    from scipy.spatial import Delaunay, cKDTree
    w = WING
    sh, el, wr = w["shoulder"], w["elbow"], w["wrist"]
    xy = lambda p: np.array(p[:2], float)

    def seg(a, b, n):
        return [a + (b - a) * t for t in np.linspace(0, 1, n)[1:]]

    def scallop(a, b, depth, n):
        """Trailing edge between two tips, curving in toward the wrist."""
        mid = (a + b) / 2; inward = xy(wr) - mid; inward /= np.linalg.norm(inward)
        return [a + (b - a) * t + inward * depth * np.linalg.norm(b - a) * 4 * t * (1 - t) for t in np.linspace(0, 1, n)[1:]]
    lead0 = np.array([0.40, -1.62])
    k1, t1 = xy(w["f"][0][0]), xy(w["f"][0][1])
    outline = [lead0] + seg(lead0, xy(wr) + (0.05, -0.17), 18) + seg(xy(wr) + (0.05, -0.17), k1, 14) + seg(k1, t1, 18)
    tips = [xy(t) for _, t in w["f"]] + [xy(WING_ROOT_TRAIL)]
    for j, (a, b) in enumerate(zip(tips[:-1], tips[1:])):
        last = j == len(tips) - 2
        outline += scallop(a, b, 0.10 if last else 0.24, int(np.linalg.norm(b - a) / 0.12) + 4)
    outline += seg(xy(WING_ROOT_TRAIL), np.array([0.28, -1.35]), 22)
    outline = np.array(outline)
    # interior: a jittered hexagonal grid, plus points along each bone
    rng = np.random.default_rng(7)
    gx, gy = np.meshgrid(np.arange(0.2, 9.2, spacing), np.arange(-1.9, 3.8, spacing * 0.866))
    gx = gx + (np.arange(gx.shape[0])[:, None] % 2) * spacing / 2
    grid = np.column_stack([gx.ravel(), gy.ravel()]) + rng.normal(0, spacing * 0.08, (gx.size, 2))
    path = Path(outline)
    grid = grid[path.contains_points(grid, radius=-spacing * 0.45)]
    bones = [(sh, el), (el, wr)] + [(wr, k) for k, _ in w["f"]] + [(k, t) for k, t in w["f"]]
    on_bone = []
    for a, b in bones:
        a2, b2 = xy(a), xy(b); n = max(2, int(np.linalg.norm(b2 - a2) / (spacing * 0.8)))
        on_bone += [a2 + (b2 - a2) * t for t in np.linspace(0, 1, n + 1)]
    on_bone = np.array(on_bone)
    on_bone = on_bone[path.contains_points(on_bone, radius=-0.02)]
    keep = cKDTree(np.vstack([on_bone, outline])).query(grid)[0] > spacing * 0.45
    pts = np.vstack([outline, on_bone, grid[keep]])
    tri = Delaunay(pts).simplices
    tri = tri[path.contains_points(pts[tri].mean(1))]
    V = np.column_stack([pts, [wing_z(p[0]) for p in pts]])
    bd = np.full(len(pts), 9.0)                                    # distance to the nearest bone, for the bake
    for a, b in bones:
        a2, b2 = xy(a), xy(b); ab = b2 - a2
        t = np.clip(((pts - a2) @ ab) / (ab @ ab), 0, 1)
        bd = np.minimum(bd, np.linalg.norm(pts - a2 - t[:, None] * ab, axis=1))
    bd = np.minimum(bd, np.linalg.norm(outline[None, :, :] - pts[:, None, :], axis=2).min(1) * 2.5)   # edges count too
    # every triangle faces up (+Z); unused points (doubles on the outline) are dropped
    e1 = V[tri[:, 1]] - V[tri[:, 0]]; e2 = V[tri[:, 2]] - V[tri[:, 0]]
    down = np.cross(e1, e2)[:, 2] < 0
    tri[down] = tri[down][:, ::-1]
    used = np.unique(tri); remap = np.full(len(V), -1); remap[used] = np.arange(len(used))
    V, bd, tri = V[used], bd[used], remap[tri]
    # thickness: a top sheet, a bottom sheet facing down, and a rim along the boundary edges
    n = len(V); h = MEMBRANE_THICKNESS / 2
    edges = np.vstack([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]])
    key = np.sort(edges, axis=1)
    _, inv, cnt = np.unique(key, axis=0, return_inverse=True, return_counts=True)
    boundary = edges[cnt[inv.ravel()] == 1]                   # oriented as in their (upward) triangle
    a, b = boundary[:, 0], boundary[:, 1]
    rim = np.vstack([np.column_stack([b, a, a + n]), np.column_stack([b, a + n, b + n])])
    Vs = np.vstack([V + (0, 0, h), V - (0, 0, h)])
    Fs = np.vstack([tri, tri[:, ::-1] + n, rim])
    Vr = Vs * (-1, 1, 1)                    # the right wing: mirrored, so the faces are flipped to keep them outward
    F_ = np.vstack([Fs, Fs[:, ::-1] + len(Vs)])
    bd2 = np.concatenate([bd, bd])
    return np.vstack([Vs, Vr]).astype(np.float32), F_.astype(np.int32), np.concatenate([bd2, bd2]).astype(np.float32)

# ----------------------------------------------------------------------------- tail fins

# a small wing on each side of the tail tip, flat like the tail's own plane: it steers in flight. Outline of the
# left one in (x, y): the root runs along the tail from FIN_ROOT[0] to FIN_ROOT[1], the leading edge sweeps out to
# FIN_TIP, the trailing edge comes back in through FIN_BACK.
FIN_ROOT = (7.0, 8.55)
FIN_TIP = (0.95, 7.85)
FIN_BACK = (0.42, 8.45)


def _tail_at(y):
    ys = [p[1] for p in TAIL]
    return float(np.interp(y, ys, [p[2] for p in TAIL])), float(np.interp(y, ys, TAIL_R))


def tail_fins(spacing=0.07):
    """Both tail fins as thin closed sheets, like the wing membranes; with each vertex's distance to the fin's rays."""
    from matplotlib.path import Path
    from scipy.spatial import Delaunay, cKDTree
    root = lambda y: _tail_at(y)[1] * 0.6
    y0, y1 = FIN_ROOT
    tip, back = np.array(FIN_TIP), np.array(FIN_BACK)
    start, end = np.array([root(y0), y0]), np.array([root(y1), y1])
    def curve(a, b, bulge, n):
        d = b - a; nrm = np.array([d[1], -d[0]]) / np.linalg.norm(d)
        return [a + d * t + nrm * bulge * 4 * t * (1 - t) for t in np.linspace(0, 1, n)[1:]]
    outline = [start] + curve(start, tip, 0.12, 16) + curve(tip, back, -0.10, 10) + curve(back, end, -0.04, 8)
    outline += [np.array([root(y), y]) for y in np.linspace(y1, y0, 16)[1:-1]]
    outline = np.array(outline)
    path = Path(outline)
    gx, gy = np.meshgrid(np.arange(0.0, 1.1, spacing), np.arange(y0, y1, spacing * 0.866))
    gx = gx + (np.arange(gx.shape[0])[:, None] % 2) * spacing / 2
    grid = np.column_stack([gx.ravel(), gy.ravel()])
    grid = grid[path.contains_points(grid, radius=-spacing * 0.45)]
    grid = grid[cKDTree(outline).query(grid)[0] > spacing * 0.45]
    pts = np.vstack([outline, grid])
    tri = Delaunay(pts).simplices
    tri = tri[path.contains_points(pts[tri].mean(1))]
    V = np.column_stack([pts, [_tail_at(p[1])[0] + 0.03 * p[0] for p in pts]])
    rays = [(np.array([root(7.5), 7.5]), tip), (np.array([root(8.1), 8.1]), back)]
    bd = np.full(len(pts), 9.0)
    for a, b in rays:
        ab = b - a; t = np.clip(((pts - a) @ ab) / (ab @ ab), 0, 1)
        bd = np.minimum(bd, np.linalg.norm(pts - a - t[:, None] * ab, axis=1))
    bd = np.minimum(bd, np.linalg.norm(outline[None, :, :] - pts[:, None, :], axis=2).min(1) * 2.5)
    e1 = V[tri[:, 1]] - V[tri[:, 0]]; e2 = V[tri[:, 2]] - V[tri[:, 0]]
    down = np.cross(e1, e2)[:, 2] < 0
    tri[down] = tri[down][:, ::-1]
    used = np.unique(tri); remap = np.full(len(V), -1); remap[used] = np.arange(len(used))
    V, bd, tri = V[used], bd[used], remap[tri]
    n = len(V); h = MEMBRANE_THICKNESS / 2
    edges = np.vstack([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]])
    key = np.sort(edges, axis=1)
    _, inv, cnt = np.unique(key, axis=0, return_inverse=True, return_counts=True)
    boundary = edges[cnt[inv.ravel()] == 1]
    a, b = boundary[:, 0], boundary[:, 1]
    rim = np.vstack([np.column_stack([b, a, a + n]), np.column_stack([b, a + n, b + n])])
    Vs = np.vstack([V + (0, 0, h), V - (0, 0, h)])
    Fs = np.vstack([tri, tri[:, ::-1] + n, rim])
    Vr = Vs * (-1, 1, 1)
    F_ = np.vstack([Fs, Fs[:, ::-1] + len(Vs)])
    bd2 = np.concatenate([bd, bd])
    return np.vstack([Vs, Vr]).astype(np.float32), F_.astype(np.int32), np.concatenate([bd2, bd2]).astype(np.float32)

# ----------------------------------------------------------------------------- attributes

def attributes(verts, faces, T):
    """Per vertex: the part it belongs to and masks the bake material reads."""
    import trimesh
    Nrm = np.asarray(trimesh.Trimesh(verts, faces, process=False).vertex_normals)
    P = verts.astype(np.float64).copy(); P[:, 0] = np.abs(P[:, 0])
    P32 = P.astype(np.float32)
    n = len(P)
    best = np.full(n, 1e9); part = np.zeros(n); kinds = {k: np.full(n, 1e9) for k in ("horn", "tooth", "eye", "claw")}
    for pname, kind, prim in T.prims:
        lo, hi = prim.bounds()
        sel = np.where(np.all((P > lo - 0.08) & (P < hi + 0.08), axis=1))[0]
        if len(sel) == 0:
            continue
        d = prim.dist(P32[sel]).astype(np.float64)
        better = d < best[sel]
        best[sel[better]] = d[better]; part[sel[better]] = PARTS.index(pname)
        if kind in kinds:
            kinds[kind][sel] = np.minimum(kinds[kind][sel], d)
    sm = lambda x, a, b: np.clip((x - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((x - a) / (b - a), 0, 1))
    soft = lambda d, w: 1 - sm(d, 0.0, w)
    lo, hi = T.wedge.bounds()
    near = np.all((P > lo) & (P < hi), axis=1)
    wd = np.full(n, 1e9); wd[near] = np.abs(T.wedge.dist(P32[near]))
    # the inside of the mouth faces up (jaw) or down (palate), the lips face out
    mouth = soft(wd, 0.02) * (1 - sm(np.abs(Nrm[:, 0]), 0.45, 0.75)) * (1 - soft(kinds["tooth"], 0.006))
    # the pupil: a vertical slit in the eye's own frame
    local = ((P - np.array(HEAD_PIVOT)) @ HEAD_R) / HEAD_SIZE
    e = (local - np.array(EYE_C)) @ EYE_R
    eye = soft(kinds["eye"], 0.004)
    pupil = eye * (1 - sm(np.abs(e[:, 1]) / (0.010 + 0.006 * (1 - np.clip(np.abs(e[:, 2]) / 0.04, 0, 1))), 0.8, 1.2))
    return dict(part=part, horn=soft(kinds["horn"], 0.01), tooth=soft(kinds["tooth"], 0.006), eye=eye, pupil=pupil,
                claw=soft(kinds["claw"], 0.008), mouth=mouth)

# ----------------------------------------------------------------------------- belly plates

def centre_line():
    """The centre line from the throat to the tail tip, with the body's radius along it."""
    pts = [hw((0, -0.30, -0.22)), hw((0, 0.0, -0.18))] + NECK[::-1] + [(0, -1.25, 2.02), (0, -0.15, 1.95)] + TAIL
    rad = [0.10, 0.16] + NECK_R[::-1] + [0.80, 0.70] + TAIL_R
    return np.array(pts, float), np.array(rad, float)


def plates(verts, part):
    """The belly: the side of the body away from the back, measured around the centre line (so the throat of the
    upright neck counts too). Returns the mask, a displacement that cuts grooves between the plates, and the plate
    phase (0 at a groove, 1 in the middle of a plate) for the bake. Plates are about 0.32 body radii long."""
    C, R = centre_line()
    P = verts.astype(np.float64)
    seglen = np.linalg.norm(np.diff(C, axis=0), axis=1)
    count = np.concatenate([[0], np.cumsum(seglen / (0.32 * (R[:-1] + R[1:]) / 2))])
    sel = np.where(np.isin(part, [0, 1, 2, 3, 4]))[0]
    Q = P[sel]
    best = np.full(len(Q), 1e9); s_at = np.zeros(len(Q)); r_at = np.ones(len(Q)); cosv = np.zeros(len(Q))
    for i in range(len(C) - 1):
        a, b = C[i], C[i + 1]; ab = b - a
        t = np.clip(((Q - a) @ ab) / (ab @ ab), 0, 1)
        foot = a + t[:, None] * ab
        d = np.linalg.norm(Q - foot, axis=1)
        better = d < best
        tan = ab / np.linalg.norm(ab)
        ventral = np.array([0, tan[2], -tan[1]])                      # the tangent turned toward the belly
        radial = (Q - foot) / np.maximum(d, 1e-9)[:, None]
        best[better] = d[better]
        s_at[better] = count[i] + t[better] * (count[i + 1] - count[i])
        r_at[better] = R[i] + t[better] * (R[i + 1] - R[i])
        cosv[better] = (radial @ ventral)[better]
    sm = lambda x, a, b: np.clip((x - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((x - a) / (b - a), 0, 1))
    mask = sm(cosv, 0.50, 0.72) * (best < r_at * 1.6 + 0.15)
    phase = np.abs(s_at - np.round(s_at))                             # 0 at a groove, 0.5 in the middle of a plate
    groove = np.exp(-(phase / 0.07) ** 2)
    belly = np.zeros(len(P)); belly[sel] = mask
    disp = np.zeros(len(P)); disp[sel] = -0.025 * r_at * groove * mask
    ph = np.zeros(len(P)); ph[sel] = phase * 2
    return belly, disp, ph.astype(np.float32)

# ----------------------------------------------------------------------------- main

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--h", type=float, default=0.013, help="grid step in metres")
    ap.add_argument("--only-head", action="store_true", help="just the head and neck, for quick looks")
    a = ap.parse_args()
    os.makedirs(f"{OUT}/source", exist_ok=True)
    t0 = time.time()
    json.dump(dict(bones=skeleton(), mouth_open_deg=MOUTH_OPEN), open(f"{OUT}/skeleton.json", "w"), indent=1)
    if not a.only_head:
        V, Fm, bd = membrane()
        Vt, Ft, bt = tail_fins()
        V, Fm, bd = np.vstack([V, Vt]), np.vstack([Fm, Ft + len(V)]), np.concatenate([bd, bt])
        write_ply(f"{OUT}/source/membrane.ply", V, Fm, bone_dist=bd)
        print(f"membrane: {len(Fm)} triangles")
    F, T = build(a.h, a.only_head)
    print(f"field {tuple(int(x) for x in F.n)}, {F.ops} operations, {time.time() - t0:.0f} s")
    verts, faces = F.mesh(smooth_iters=6)
    print(f"mesh: {len(faces)} triangles, {time.time() - t0:.0f} s")
    at = attributes(verts, faces, T)
    import trimesh
    at["belly"], disp, at["plate"] = plates(verts, at["part"])
    N = np.asarray(trimesh.Trimesh(verts, faces, process=False).vertex_normals)
    verts = (verts + N * disp[:, None]).astype(np.float32)
    name = "head_test" if a.only_head else "dragon_high"
    write_ply(f"{OUT}/source/{name}.ply", verts, faces, **{k: x.astype(np.float32) for k, x in at.items()})
    print(f"bounds {verts.min(0).round(2)} .. {verts.max(0).round(2)}; done in {time.time() - t0:.0f} s")


if __name__ == "__main__":
    main()
