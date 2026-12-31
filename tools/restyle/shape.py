# Gives the owner's griffon and black dragon a look of our own: changes the shapes, has the textures repainted
# (tools/restyle/paint.py) and exports the game models. The files in art/NAME/ are only read.
#   tools/blender/batch.py tools/restyle/shape.py NAME='"griffin"' --blend art/griffin/griffin.blend        -> assets/models/griffon/
#   tools/blender/batch.py tools/restyle/shape.py NAME='"black_dragon"' --blend art/black_dragon/black_dragon.blend
# Then run tools/compress_textures on the result. New textures are kept in art/NAME/restyled/.
import bmesh, json, os, subprocess, shutil
import numpy as np
from mathutils.bvhtree import BVHTree
OUT = {"griffin": "griffon"}.get(NAME, NAME)
DIR = f"art/{NAME}/restyled"
os.makedirs(DIR, exist_ok=True)
game = bpy.data.collections["Game"].objects
rig = next(o for o in game if o.type == "ARMATURE")
bones = {b.name: (b.head_local.copy(), b.tail_local.copy()) for b in rig.data.bones}
def smooth(a, b, x): t = min(max((x - a) / (b - a), 0), 1); return t * t * (3 - 2 * t)

class Parts:
    """The loose parts of a mesh, seams welded: each a list of vertices, with the bone that moves it most."""
    def __init__(self, ob):
        self.ob, self.bm = ob, bmesh.new(); self.bm.from_mesh(ob.data); bm = self.bm
        self.uv, self.dl = bm.loops.layers.uv[0], bm.verts.layers.deform.active; self.names = [g.name for g in ob.vertex_groups]
        at = {}; bm.verts.ensure_lookup_table(); up = list(range(len(bm.verts)))
        def top(a):
            while up[a] != a: up[a] = up[up[a]]; a = up[a]
            return a
        for v in bm.verts:
            k = tuple(round(c, 5) for c in v.co); w = at.setdefault(k, v.index); up[top(v.index)] = top(w)
        for e in bm.edges: up[top(e.verts[0].index)] = top(e.verts[1].index)
        g = {}
        for v in bm.verts: g.setdefault(top(v.index), []).append(v)
        self.all = list(g.values())
    def bone(self, p):
        s = {}
        for v in p[::max(1, len(p) // 20)]:
            for i, w in v[self.dl].items(): s[self.names[i]] = s.get(self.names[i], 0) + w
        return max(s, key=s.get) if s else ""
    def mid(self, p): return sum((v.co for v in p), Vector()) / len(p)
    def drop(self, parts): bmesh.ops.delete(self.bm, geom=[v for p in parts for v in p], context="VERTS"); 
    def copy(self, p):
        faces = {f for v in p for f in v.link_faces}
        r = bmesh.ops.duplicate(self.bm, geom=list(p) + list({e for f in faces for e in f.edges}) + list(faces))
        return [x for x in r["geom"] if isinstance(x, bmesh.types.BMVert)]
    def bind(self, p, bone):
        i = self.ob.vertex_groups[bone].index
        for v in p: v[self.dl].clear(); v[self.dl][i] = 1.0
    def done(self): self.bm.to_mesh(self.ob.data); self.bm.free(); self.ob.data.update()

def horn(ob, path, radius, bone, material, rings=36, sides=14, ridges=0.0):
    """A horn along a smooth line through `path`, as a new part of `ob`; its UV is (round, along)."""
    P = [Vector(p) for p in path]; P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]; n = len(P) - 3
    def at(t):
        i = min(int(t * n), n - 1); s = t * n - i; a, b, c, d = P[i:i + 4]
        return 0.5 * (2 * b + (c - a) * s + (2 * a - 5 * b + 4 * c - d) * s * s + (3 * b - a - 3 * c + d) * s ** 3)
    vs, fs, uvs = [], [], []; side = None
    for k in range(rings + 1):
        t = k / rings; c = at(t); d = (at(min(t + .01, 1)) - at(max(t - .01, 0))).normalized()
        side = (d.orthogonal() if side is None else side - d * side.dot(d)).normalized(); up = d.cross(side)
        r = radius * (1 - t) ** 0.75 * (1 + ridges * math.cos(t * rings * math.pi)) + 0.004
        for j in range(sides): a = 2 * math.pi * j / sides; vs.append(c + r * (side * math.cos(a) + up * math.sin(a)))
    for k in range(rings):
        for j in range(sides):
            a, b = k * sides + j, k * sides + (j + 1) % sides; fs.append((a, b, b + sides, a + sides)); uvs += [(j / sides, k / rings), ((j + 1) / sides, k / rings), ((j + 1) / sides, (k + 1) / rings), (j / sides, (k + 1) / rings)]
    me = bpy.data.meshes.new("horn"); me.from_pydata(vs, [], fs); me.materials.append(material); lay = me.uv_layers.new(name=ob.data.uv_layers[0].name)
    for i, uv in enumerate(uvs): lay.data[i].uv = uv
    for p in me.polygons: p.use_smooth = True
    h = bpy.data.objects.new("horn", me); bpy.context.scene.collection.objects.link(h)
    h.vertex_groups.new(name=bone).add(range(len(vs)), 1.0, "REPLACE")
    bpy.ops.object.select_all(action="DESELECT"); h.select_set(True); ob.select_set(True); bpy.context.view_layer.objects.active = ob; bpy.ops.object.join()

def plain(name, colour, rough):
    m = bpy.data.materials.new(name); m.use_nodes = True; b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*colour, 1); b.inputs["Roughness"].default_value = rough; return m

def black_dragon():
    me = bpy.data.objects["SM_Body"].data  # as built, not as posed
    body = BVHTree.FromPolygons([v.co for v in me.vertices], [f.vertices[:] for f in me.polygons])
    # the mane along the sides of the neck and the spearhead go; the spines along the back become low, broad plates
    p = Parts(bpy.data.objects["SM_Limbs"]); gone = []
    for part in p.all:
        b, c = p.bone(part), p.mid(part)
        if b == "tail_10" or b.startswith("neck") and abs(c.x) > 0.15: gone.append(part)
        elif abs(c.x) < 0.08 and len(part) < 1000:
            for v in part:
                s = body.find_nearest(v.co)[0]; v.co = s + (v.co - s) * 0.5; v.co.x *= 2.6
    p.drop(gone); p.done()
    # all the swept horns and the spikes of cheeks, chin and nose go
    p = Parts(bpy.data.objects["SM_Head"]); gone = []
    for part in p.all:
        lo, hi = [Vector(f(v.co[i] for v in part) for i in range(3)) for f in (min, max)]; c = p.mid(part); long = (hi - lo).length
        skull = len(part) > 4000; eye = 95 < len(part) < 110 and long < 0.5 and c.z > 9.6; tongue = abs(c.x) < 0.05 and hi.y - lo.y > 1.5 and len(part) < 1000
        tooth = long < 0.62 and -7 < c.y < -5.15 and hi.z < 9.5 and c.z > 8.55
        if not (skull or eye or tongue or tooth): gone.append(part)
    print("head parts gone", len(gone), "of", len(p.all)); p.drop(gone); p.done()
    dark = plain("M_Dragon_Horn", (0.028, 0.024, 0.021), 0.42); head, limbs = bpy.data.objects["SM_Head"], bpy.data.objects["SM_Limbs"]
    for s in (1, -1):
        horn(head, [(s * .38, -4.55, 9.95), (s * 1.05, -3.95, 10.3), (s * 1.72, -4.05, 10.55), (s * 2.05, -4.95, 10.75), (s * 1.85, -6.0, 11.15)], .36, "head", dark, 48, 16, 0.045)
        horn(head, [(s * .5, -4.45, 9.3), (s * .98, -4.0, 9.15), (s * 1.3, -4.35, 8.95), (s * 1.32, -5.05, 8.85)], .19, "head", dark, 28, 12, 0.04)
        # the tail ends in a pair of crossed spikes on each side
        for y, l, r in ((14.6, 1.45, .13), (15.35, 1.15, .105)):
            z = body.find_nearest(Vector((0, y, 2)))[0].z - 0.12
            horn(limbs, [(0, y, z), (s * .5 * l, y + .18 * l, z + .22 * l), (s * l, y + .62 * l, z + .3 * l)], r, "tail_10", dark, 14, 10)

def griffin():
    p = Parts(bpy.data.objects["SM_Feathers"]); names = p.names; CELL = 0.125
    def v_of(v): return v.link_loops[0][p.uv].uv.y % 0.5
    def frame(part):
        s = sorted(part, key=v_of); k = max(2, len(s) // 6); a, b = p.mid(s[:k]), p.mid(s[-k:]); return a, (b - a)
    def stretch(part, k, turn=None, to=None, thin=1.0):
        a, d = frame(part); n = d.normalized()
        for v in part:
            q = v.co - a; along = n * q.dot(n); q = along * k + (q - along) * thin
            v.co = (to if to is not None else a) + (turn @ q if turn else q)
    def column(part, i):
        for l in {l for v in part for l in v.link_loops}: l[p.uv].uv.x = l[p.uv].uv.x % CELL + i * CELL
    eye = Vector((0.08, -0.49, 1.84)); gone, plume, tuft = [], None, []
    for part in p.all:
        b, c = p.bone(part), p.mid(part); ax = Vector((abs(c.x), c.y, c.z))
        if b == "crest": tuft.append(part); column(part, 5)
        elif b == "jaw": stretch(part, 2.3, thin=0.8); column(part, 5)                                    # the beard
        elif b == "head": column(part, 5 if abs(ax.z - (eye.z - 0.10 * (c.y - eye.y))) < 0.045 and c.y < -0.2 and abs(c.x) > 0.03 else 6)  # the mask
        elif b == "neck_02": column(part, 6)
        elif b == "neck_01" and c.z > 1.36: column(part, 6)
        elif b in ("spine_02", "chest", "neck_01") and c.y > 0.18 and c.z > 1.2: column(part, 2)            # the back
        elif b == "tail_8": gone.append(part)
        elif b.startswith(("fan_p1", "fan_p2")) or b.startswith("wing_03") and len(part) == 18:
            stretch(part, 1.38 if len(part) == 36 else 1.2)
            if len(part) == 36 and b == "fan_p2_l": plume = plume or part
        elif b.startswith("fan"): stretch(part, 1.22 if len(part) >= 27 else 1.1)
    # two tufts like horns
    for i, part in enumerate(sorted(tuft, key=lambda q: p.mid(q).x)):
        s = -1 if i < len(tuft) / 2 else 1; k = (i % (len(tuft) // 2)) / (len(tuft) / 2 - 1)
        a, d = frame(part); want = Vector((s * (0.42 + 0.12 * k), 0.95 - 0.35 * k, 0.75 + 0.15 * k)).normalized()
        stretch(part, 1.15 + 0.35 * math.sin(k * math.pi), d.normalized().rotation_difference(want), Vector((s * (0.07 + 0.012 * k), -0.40 + 0.05 * k, 1.875)), 0.8)
    # the tail ends in a fan of long feathers, short ones over its root
    root, tip = bones["tail_8"][0], bones["tail_8"][1]; d = (tip - bones["tail_7"][0]).normalized(); wide = Vector((1, 0, 0)); face = d.cross(wide).normalized()
    a, pd = frame(plume); pn = pd.normalized(); w = max((v.co - a - pn * (v.co - a).dot(pn) for v in plume), key=lambda q: q.length).normalized(); pf = pn.cross(w)
    src = Matrix((w, pn, pf)).transposed()
    for ring, (count, spread, length, col) in enumerate(((9, 0.72, 0.62, 7), (8, 0.55, 0.36, 2))):
        for i in range(count):
            t = 2 * i / (count - 1) - 1; ang = t * spread; dn = d * math.cos(ang) + wide * math.sin(ang); wn = wide * math.cos(ang) - d * math.sin(ang)
            dst = Matrix((wn, dn, wn.cross(dn))).transposed(); q = p.copy(plume); k = length * (1 - 0.12 * t * t) / pd.length
            for v in q:
                o = src.inverted() @ (v.co - a); o.x *= 0.95 if ring == 0 else 0.7; o.y *= k; o.z *= 0.5
                v.co = root + d * (0.02 - 0.03 * ring) + face * (0.012 * ring + 0.004 * (i % 2)) + dst @ o
            p.bind(q, "tail_8"); column(q, col)
            if ring == 1:
                r = p.copy(q)
                for v in r: v.co -= face * 0.03
    p.drop(gone); p.done()
    # a slimmer beak with a deeper hook, a heavier tail
    ob = bpy.data.objects["SM_Body"]; me = ob.data; g = {x.index: x.name for x in ob.vertex_groups}; nor = [v.normal.copy() for v in me.vertices]
    for v in me.vertices:
        c = v.co
        if c.y < -0.48 and c.z > 1.45:
            t = smooth(-0.50, -0.62, c.y); c.x *= 1 - 0.25 * t; c.z = 1.735 + (c.z - 1.735) * (1 - 0.16 * t) - 0.05 * smooth(-0.66, -0.80, c.y); c.y -= 0.03 * t
        w = sum(x.weight for x in v.groups if g[x.group].startswith("tail_") and g[x.group] != "tail_1")
        if w > 0: v.co += nor[v.index] * 0.022 * w

{"griffin": griffin, "black_dragon": black_dragon}[NAME]()

# ---- what the painter needs: for every triangle where it lies in the texture and in space
for o in game:
    if o.type != "MESH": continue
    me = o.data; me.calc_loop_triangles(); n = len(me.vertices); g = [x.name for x in o.vertex_groups]
    co = np.empty(n * 3); me.vertices.foreach_get("co", co); no = np.empty(n * 3); me.vertices.foreach_get("normal", no)
    bone = np.array([g[max(v.groups, key=lambda x: x.weight).group] if v.groups else "" for v in me.vertices])
    lt = np.array([t.loops[:] for t in me.loop_triangles]); vt = np.array([t.vertices[:] for t in me.loop_triangles]); mt = np.array([t.material_index for t in me.loop_triangles])
    uv = np.empty(len(me.loops) * 2); me.uv_layers[0].data.foreach_get("uv", uv)
    np.savez(f"{DIR}/{o.name}.npz", co=co.reshape(-1, 3), no=no.reshape(-1, 3), bone=bone, uv=uv.reshape(-1, 2)[lt], tri=vt, mat=mt)
json.dump({k: [list(a), list(b)] for k, (a, b) in bones.items()}, open(f"{DIR}/bones.json", "w"))
env = {k: v for k, v in os.environ.items() if not k.startswith("PYTHON")}
subprocess.run([shutil.which("python3"), "tools/restyle/paint.py", NAME], check=True, env=env)
for f in os.listdir(DIR):
    if f.endswith(".npz") or f == "bones.json": os.unlink(f"{DIR}/{f}")
for i in bpy.data.images:
    f = os.path.basename(i.filepath); here = next((p for p in (f"{DIR}/{f}", f"art/{NAME}/textures/{f}") if f and os.path.exists(p)), None)
    if here: i.filepath = os.path.abspath(here); i.reload()
if "SAVE" in globals(): bpy.ops.wm.save_as_mainfile(filepath=SAVE, copy=True)
opts = json.load(open("tools/blender/export_glb.json"))["options"]
os.makedirs(f"assets/models/{OUT}", exist_ok=True)
for o in bpy.context.scene.objects: o.select_set(o.name in game)
bpy.context.view_layer.objects.active = rig
bpy.ops.export_scene.gltf(filepath=f"assets/models/{OUT}/{OUT}.glb", use_selection=True, **opts)
