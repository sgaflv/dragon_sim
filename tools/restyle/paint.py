"""Repaints the textures of the griffon or the black dragon for tools/restyle/shape.py, which calls it.
Every texel knows where on the body it lies, so the patterns run over the seams of the texture. The fine detail (scales, barbs
of the feathers, hair) is kept from the old picture: only the colours are new."""
import json, sys
from multiprocessing import Process
import numpy as np
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter
Image.MAX_IMAGE_PIXELS = None
NAME = sys.argv[1]; DIR, OLD = f"art/{NAME}/restyled", f"art/{NAME}/textures"
BONES = json.load(open(f"{DIR}/bones.json"))
rgb = lambda *c: np.array(c, np.float32)
def ss(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def mix(a, b, t): return a + (b - a) * (t[..., None] if np.ndim(t) else t)
def load(n): return np.asarray(Image.open(f"{OLD}/{n}.png").convert("RGB"), np.float32)
def save(n, a): Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).save(f"{DIR}/{n}.png"); print("painted", n)

def noise(p, size, seed=0):
    """Smooth noise in space, about -1..1; `size` is that of its blobs."""
    q = p / size; i = np.floor(q).astype(np.int64); f = q - i; f = f * f * (3 - 2 * f); out = np.zeros(p.shape[:-1], np.float32)
    for k in range(8):
        o = np.array([k & 1, k >> 1 & 1, k >> 2 & 1]); j = i + o
        h = (j[..., 0] * 73856093 ^ j[..., 1] * 19349663 ^ j[..., 2] * 83492791 ^ seed * 2654435761) & 0xffffffff; h = (h ^ h >> 15) * 2246822519 & 0xffffffff; h = (h ^ h >> 13) & 0xffff
        out += np.prod(np.where(o, f, 1 - f), -1) * (h / 32767.5 - 1)
    return out
def cloud(p, size, seed=0): return (noise(p, size, seed) + 0.5 * noise(p, size / 2.1, seed + 1) + 0.25 * noise(p, size / 4.3, seed + 2)) / 1.3
def spots(p, size, seed=0):
    """Distance to the nearest of points strewn in space (in `size`s), and a number of its own for each."""
    q = p / size; i = np.floor(q).astype(np.int64); best = np.full(p.shape[:-1], 9.0, np.float32); own = np.zeros_like(best)
    for k in range(27):
        j = i + np.array([k % 3 - 1, k // 3 % 3 - 1, k // 9 - 1]); c = np.empty(p.shape, np.float32)
        for a in range(3):
            h = (j[..., 0] * 73856093 ^ j[..., 1] * 19349663 ^ j[..., 2] * 83492791 ^ (seed + a) * 2654435761) & 0xffffffff; h = (h ^ h >> 15) * 2246822519 & 0xffffffff; c[..., a] = ((h ^ h >> 13) & 0xffff) / 65535
        d = np.linalg.norm(q - j - 0.5 - (c - 0.5) * 0.7, axis=-1); near = d < best; best = np.where(near, d, best); own = np.where(near, c[..., 0], own)
    return best, own

class Map:
    """For each texel of one mesh's texture: its place and normal on the body and the bone there."""
    def __init__(self, mesh, w, h, mats=None):
        d = np.load(f"{DIR}/{mesh}.npz"); face = np.full((h, w), -1, np.int32); bar = np.zeros((h, w, 3), np.float32)
        for t in range(len(d["tri"])):
            if mats is not None and d["mat"][t] not in mats: continue
            u = d["uv"][t] * [w, -h] + [0, h] - 0.5; lo = np.maximum(np.floor(u.min(0)).astype(int), 0); hi = np.minimum(np.ceil(u.max(0)).astype(int) + 1, [w, h])
            if (hi <= lo).any(): continue
            e1, e2 = u[1] - u[0], u[2] - u[0]; det = e1[0] * e2[1] - e1[1] * e2[0]
            if abs(det) < 1e-9: continue
            x, y = np.meshgrid(np.arange(lo[0], hi[0]) - u[0][0], np.arange(lo[1], hi[1]) - u[0][1])
            b, c = (x * e2[1] - y * e2[0]) / det, (y * e1[0] - x * e1[1]) / det; a = 1 - b - c; ins = (a > -.02) & (b > -.02) & (c > -.02)
            s = np.s_[lo[1]:hi[1], lo[0]:hi[0]]; face[s][ins] = t; bar[s][ins] = np.stack([a, b, c], -1)[ins]
        # the margin round each piece takes the nearest place
        i = distance_transform_edt(face < 0, return_distances=False, return_indices=True); face, bar = face[tuple(i)], bar[tuple(i)]
        v = d["tri"][face]; self.p = (d["co"][v] * bar[..., None]).sum(2).astype(np.float32); self.n = (d["no"][v] * bar[..., None]).sum(2).astype(np.float32); self.bone = d["bone"][v[..., 0]]
    def on(self, *names): return np.char.startswith(self.bone, names[0]) if len(names) == 1 else np.any([np.char.startswith(self.bone, n) for n in names], 0)

def detail(old, mask, size, most=2.2):
    """The fine light and dark of the old picture within `mask`, about 1 in the middle."""
    l = old.mean(-1) + 2; m = mask.astype(np.float32); s = gaussian_filter(l * m, size) / np.maximum(gaussian_filter(m, size), 1e-3); return np.clip(l / np.maximum(s, 1), 1 / most, most)

ASH, COAL, BONE, HORN = rgb(104, 100, 96), rgb(43, 41, 42), rgb(186, 178, 160), rgb(54, 48, 43)
def dragon_body():
    # ---- body: coal on the back, ash on the flanks, broken pale bands, plates of bone
    old = load("T_Dragon_Body_BC"); m = Map("SM_Body", old.shape[1] // 2, old.shape[0] // 2); p = m.p;  # the patterns at half size: they are soft
    twice = lambda a: a.repeat(2, 0).repeat(2, 1); plate = ss(18, 45, old[..., 0] - old[..., 2])
    bands = ss(0.35, 0.7, np.sin(p[..., 1] * 3.1 + 1.6 * noise(p, 1.6, 5) + 0.9 * p[..., 2] * (p[..., 1] < -1)) + 0.55 * cloud(p, 0.8, 9)) * ss(-0.55, 0.3, noise(p, 2.3, 21) + 0.25)
    side = ss(0.75, -0.35, m.n[..., 2] + 0.35 * cloud(p, 1.1, 3)); skin = mix(COAL, ASH, side * 0.75); skin = mix(skin, BONE * 0.82, bands * (0.35 + 0.4 * side))
    skin = skin * (1 + 0.16 * cloud(p, 0.35, 31))[..., None]
    feet = ss(1.3, 0.35, p[..., 2]) * (p[..., 1] < 4); skin = mix(skin, COAL * 0.8, feet * 0.8)
    under = BONE * (0.92 + 0.12 * cloud(p, 0.5, 40))[..., None]
    new = mix(twice(skin) * detail(old, plate < .5, 14)[..., None], twice(under) * detail(old, plate > .5, 14, 1.8)[..., None], plate); save("T_Dragon_Body_BC", new)
def dragon_head():
    # ---- head: a pale mask like a skull over dark skin, pale yellow-green eyes
    old = load("T_Dragon_Head_BC"); h, w = old.shape[:2]; m = Map("SM_Head", w, h, (0, 1)); p = m.p; r, g, b = old[..., 0], old[..., 1], old[..., 2]
    red = (r > 150) & (g < 125) & (b < 90) | (r > 190) & (g < 170) & (b < 110); mouth = ss(18, 40, r - g) * ~red; pale = ss(95, 130, old.mean(-1)) * (1 - mouth) * ~red
    ed = np.linalg.norm(np.stack([np.abs(p[..., 0]) - 0.37, p[..., 1] + 5.4, p[..., 2] - 9.78], -1), axis=-1); eyes = ed < 0.24
    top = ss(-0.15, 0.45, m.n[..., 2] + 0.3 * cloud(p, 0.5, 7)); mask = np.clip(top + 0.55 * ss(-6.0, -6.8, p[..., 1]), 0, 1) * ss(0.28, 0.46, ed) * ss(-3.6, -4.6, p[..., 1])
    skin = mix(COAL, BONE * 0.92, mask * 0.9) * detail(old, pale + mouth + red < .5, 9)[..., None]
    new = mix(skin, old * rgb(.62, .5, .52), mouth); new = mix(new, old * rgb(.93, .9, .8), pale)
    v = np.clip(old.max(-1) / 245, 0, 1) ** 1.3; new = np.where((eyes | red)[..., None], mix(rgb(8, 9, 4), rgb(214, 226, 118), v * ss(20, 120, r)), new); save("T_Dragon_Head_BC", new)
def dragon_limbs():
    # ---- plates and claws of dark horn, arms of the wings in ash
    old = load("T_Dragon_Limbs_BC"); m = Map("SM_Limbs", old.shape[1], old.shape[0]); p = m.p; grey = ss(60, 100, old.mean(-1))
    arm = mix(COAL * 1.1, ASH * 1.05, ss(-0.4, 0.5, cloud(p, 0.9, 4)) * 0.8) * detail(old, grey < .5, 8)[..., None]; hard = HORN * (1 + 0.3 * cloud(p, 0.3, 8))[..., None] * detail(old, grey > .5, 8)[..., None]
    save("T_Dragon_Limbs_BC", mix(arm, hard, grey))
def dragon_wings():
    # ---- wings: smoke, paler and dusty to the edge, with an eye on each
    old = load("T_Dragon_Wing_BC"); h, w = old.shape[:2]; m = Map("SM_Wings", w, h); p = m.p.copy(); p[..., 0] = np.abs(p[..., 0]); edge = 1 - (np.arange(h) + .5)[:, None] / h * np.ones((1, w), np.float32)
    a, b = [np.array(BONES[n][0]) * .35 + np.array(BONES[n][1]) * .65 for n in ("f1_1_l", "f2_1_l")]; c = (a + b) / 2; q = np.stack([p[..., 0] - c[0], p[..., 2] - c[2]], -1); d = np.linalg.norm(q * [.82, 1.12], axis=-1) * (1 + 0.16 * noise(p, 1.1, 2) + 0.06 * noise(p, 0.3, 3))
    smoke = mix(rgb(50, 46, 46), rgb(84, 77, 72), ss(-0.5, 0.6, cloud(p, 1.7, 11))); dust = rgb(168, 156, 134)
    wave = np.sin(edge * 26 + 2.2 * noise(p, 1.5, 6)); new = mix(smoke, dust, ss(0.45, 1.05, edge + 0.22 * cloud(p, 1.0, 14)) * 0.85); new = mix(new, dust * 0.9, ss(0.55, 0.95, wave) * 0.28 * ss(0.15, 0.6, edge))
    fibre = np.clip(old.mean(-1) / np.maximum(gaussian_filter(old.mean(-1), 5), 1), .6, 1.4); R = 1.45
    # the eye: soft rings, no two alike
    for r1, col, much in ((R * 1.2, rgb(34, 30, 30), .8), (R, rgb(166, 152, 122), .75), (R * .78, rgb(36, 31, 30), .9), (R * .58, rgb(140, 96, 44), .85), (R * .36, rgb(16, 14, 15), .95)): new = mix(new, col, ss(r1 + .16, r1 - .16, d) * much)
    glint = np.linalg.norm(q - [-.18, .22], axis=-1); new = mix(new, rgb(190, 182, 160), ss(.2, .06, glint) * .7); save("T_Dragon_Wing_BC", new * fibre[..., None])

def griffin():
    SLATE, WHITE, SILVER, INK = rgb(74, 80, 92), rgb(232, 229, 220), rgb(182, 178, 170), rgb(34, 35, 40)
    # ---- body: spotted grey fur behind, pale down before, a dark beak, legs of slate, eyes of amber
    old = load("T_Griffin_Body_BC"); h, w = old.shape[:2]; m = Map("SM_Body", w, h); p = m.p; r, g, b = old[..., 0], old[..., 1], old[..., 2]
    blue = b - r > 30; red = (r - g > 60) & (g < 110); beak = (np.minimum(r, g) > 150) & (r - b > 60) & (p[..., 1] < -.44); dark = old.max(-1) < 75
    face = (p[..., 1] < -.44) & (p[..., 2] > 1.5)
    y, z = p[..., 1], p[..., 2]; tail = m.on("tail_"); legs = m.on("upper_", "lower_", "fpaw", "ftoe", "fback") & (z < .85); arm = m.on("wing")
    fur = mix(SILVER, WHITE, ss(.25, -.6, m.n[..., 2])); d, own = spots(p, .115, 3); d = d + .1 * noise(p, .03, 4)
    ring = ss(.20, .27, d) * ss(.47, .40, d) * ss(-.75, -.3, noise(p, .045, 8)); solid = ss(.30, .22, d); small = ss(.62, .5, z)
    mark = np.where(small > .5, solid, np.maximum(ring, .35 * ss(.4, .2, d))) * ss(.9, .4, -m.n[..., 2]); fur = mix(fur, INK * 1.3, mark * .85 * ss(.38, .62, y))
    T = [np.array(BONES[f"tail_{k}"][0]) for k in range(1, 9)] + [np.array(BONES["tail_8"][1])]; near = np.argmin([np.linalg.norm(p - t, axis=-1) for t in T], 0) if tail.any() else 0
    s = np.zeros((h, w), np.float32)
    for k in range(8):
        a, e = T[k], T[k + 1] - T[k]; u = ((p - a) @ (e / (e @ e))).clip(0, 1); q = np.linalg.norm(p - a - u[..., None] * e, axis=-1); s = np.where((near == k) | (near == k + 1), np.where(q < .2, k + u, s), s)
    fur = np.where(tail[..., None], mix(fur, INK * 1.2, ss(.1, .5, np.sin(s * 2 * np.pi * 1.4) + .3 * noise(p, .04, 6)) * .85), fur)
    down = mix(rgb(190, 188, 184), WHITE, ss(1.25, 1.5, z)); new = np.where((y > .45)[..., None], fur, mix(down, fur, ss(.3, .45, y)))
    new = np.where(arm[..., None], SLATE * 1.15, new); new = np.where(legs[..., None], mix(rgb(70, 76, 88), rgb(108, 112, 120), ss(.1, .7, z)), new)
    eye = np.linalg.norm(np.stack([np.abs(p[..., 0]) - .08, y + .49, z - 1.84], -1), axis=-1)
    new = mix(new, INK, (ss(.095, .06, eye) + ss(.05, .035, np.abs(z - 1.84 + .1 * (y + .49))) * (y > -.55) * (y < -.2) * (z > 1.6)).clip(0, 1) * ~beak)
    new = new * detail(old, ~(blue | red | beak | dark), 7)[..., None]
    horn = mix(rgb(120, 122, 126), rgb(40, 41, 46), ss(-.52, -.66, y)) * detail(old, beak, 9)[..., None]; new = np.where((beak | face & ~blue & ~red & ~dark & (y < -.57))[..., None], horn, new)
    new = np.where((red & face)[..., None], old * rgb(.8, .7, .75), new); v = old.max(-1) / 255
    new = np.where((dark & ~blue & ((z < .12) | face))[..., None], old * .9, new); ball = eye < .047
    new = np.where((blue | ball)[..., None], mix(rgb(10, 8, 6), rgb(244, 158, 30), ss(.25, .8, v)), new); save("T_Griffin_Body_BC", new)
    # ---- feathers: eight kinds side by side, two of each; the root is at the bottom, the tip at the top
    old = load("T_Griffin_Feather_BC"); h, w = old.shape[:2]; new = np.empty_like(old); l = old.mean(-1)
    for row in range(2):
        for k in range(8):
            s = np.s_[row * h // 2:(row + 1) * h // 2, k * w // 8:(k + 1) * w // 8]; o = l[s]; H, W = o.shape; v = 1 - (np.arange(H) + .5)[:, None] / H * np.ones((1, W)); u = (np.arange(W) + .5)[None] / W * 2 - 1
            q = np.stack([u * np.ones((H, 1)) * .6, v * 4, np.full((H, W), k * 9. + row * 5)], -1).astype(np.float32); n = noise(q, .5, 3); fine = np.clip(o / np.maximum(gaussian_filter(o, 26), 1), .6, 1.5); shaft = np.exp(-(u * 26) ** 2); rim = ss(.55, .95, np.abs(u) + .12 * n)
            bar = lambda at, wide: ss(wide + .02, wide - .02, np.abs(v - at + .03 * np.abs(u) + .012 * n))
            c = np.ones((H, W, 3), np.float32)
            if k == 0: c = mix(c * rgb(44, 47, 56), WHITE * .95, (bar(.5, .055) + ss(.93, .97, v + .02 * n)).clip(0, 1))                          # flight feathers: one white bar, white tip
            elif k == 1: c = mix(c * rgb(66, 71, 83), WHITE * .88, (bar(.42, .035) + bar(.62, .035) + bar(.82, .035) + ss(.93, .97, v)).clip(0, 1) * .9)
            elif k == 2: c = mix(c * rgb(86, 92, 104), rgb(196, 198, 200), np.maximum(ss(.8, .97, v + .06 * n), rim * ss(.2, .6, v)) * .85)          # coverts, edged with light
            elif k == 3: c = mix(c * rgb(104, 109, 119), rgb(214, 214, 212), np.maximum(ss(.75, .95, v + .06 * n), rim) * .8)
            elif k == 4: c = mix(c * rgb(206, 203, 196), rgb(98, 102, 112), ss(.16, .04, np.abs(u)) * ss(.35, .6, v) * ss(1., .85, v) * .8)          # breast: a dark streak
            elif k == 5: c = mix(c * INK, rgb(66, 66, 74), rim * .6)                                                                             # mask, beard, tufts
            elif k == 6: c = mix(c * WHITE, rgb(206, 200, 188), ss(.5, .1, v) * .8)
            else: c = mix(c * rgb(60, 64, 75), WHITE * .95, (bar(.45, .05) + bar(.66, .05) + ss(.88, .94, v + .02 * n)).clip(0, 1))              # the fan of the tail
            new[s] = c * fine[..., None] * (1 - .25 * shaft * (c.mean(-1) > 120))[..., None] * (.92 if row else 1.)
    save("T_Griffin_Feather_BC", new)

if __name__ == "__main__":
    jobs = {"griffin": [griffin], "black_dragon": [dragon_body, dragon_head, dragon_limbs, dragon_wings]}[NAME]
    ps = [Process(target=j) for j in jobs]
    for q in ps: q.start()
    for q in ps: q.join()
    sys.exit(any(q.exitcode for q in ps))
