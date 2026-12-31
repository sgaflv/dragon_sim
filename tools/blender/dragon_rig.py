# Stage 4 of the dragon: the skeleton and the skin weights.
#   tools/blender/batch.py tools/blender/dragon_rig.py --blend art/dragon/dragon.blend
# Builds dragon_Rig from art/dragon/skeleton.json (the same joints the sculpt was built around), joins the membranes
# into dragon_Body and weights it:
# - every vertex may only follow the bones of its part (stored by the sculpt) and a few neighbours, some of them at a
#   distance penalty, so a thigh never pulls the tail;
# - weight falls with the distance to each bone's segment, then is smoothed over the mesh so joints bend softly;
# - the membranes blend between the arm and finger bones and the back, more softly than the body.
# At most 4 weights per vertex, normalised. Saves the .blend.
import json
import numpy as np

SK = json.load(open("art/dragon/skeleton.json"))
PARTS = ["body", "neck", "head", "jaw", "tail", "fleg", "hleg", "wing"]
SMOOTH = 4            # rounds of smoothing over the mesh
POWER = 4.0           # weight ~ 1 / distance^POWER (body); the membranes use MEMBRANE_POWER
MEMBRANE_POWER = 2.0

sc = bpy.context.scene
game = bpy.data.collections["Game"]
for o in list(game.objects):
    if o.type == "ARMATURE":
        bpy.data.objects.remove(o)
body, mem = bpy.data.objects["dragon_Body"], bpy.data.objects["dragon_Membrane"]


def activate(ob, mode="OBJECT"):
    if bpy.context.object and bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    for o in sc.objects: o.select_set(False)
    ob.select_set(True); bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode=mode)


# --- the armature
arm = bpy.data.armatures.new("dragon_Rig")
rig = bpy.data.objects.new("dragon_Rig", arm); game.objects.link(rig)
activate(rig, "EDIT")
eb = arm.edit_bones
for b in SK["bones"]:
    e = eb.new(b["name"]); e.head = b["head"]; e.tail = b["tail"]
    d = (e.tail - e.head).normalized()
    e.align_roll(Vector((0, -1, 0)) if abs(d.z) > 0.7 else Vector((0, 0, 1)))
for b in SK["bones"]:
    if b["parent"]:
        e = eb[b["name"]]; e.parent = eb[b["parent"]]
        e.use_connect = (e.head - e.parent.tail).length < 1e-4
bpy.ops.object.mode_set(mode="OBJECT")
for b in arm.bones: b.use_deform = True
names = [b["name"] for b in SK["bones"]]

# --- one mesh: the membranes join the body (the game gets a single skinned mesh with two materials)
activate(body)
mem.select_set(True); body.select_set(True); bpy.context.view_layer.objects.active = body
bpy.ops.object.join()
me = body.data
n = len(me.vertices)
co = np.empty(n * 3, np.float32); me.vertices.foreach_get("co", co); co = co.reshape(-1, 3).astype(np.float64)
part = np.empty(n, np.float32); me.attributes["part"].data.foreach_get("value", part); part = part.round().astype(int)
# membrane vertices: those with the membrane material
mat_of_face = np.empty(len(me.polygons), np.int32); me.polygons.foreach_get("material_index", mat_of_face)
mem_index = [i for i, m in enumerate(me.materials) if m and m.name.startswith("dragon_membrane")][0]
loops = np.empty(len(me.loops), np.int32); me.loops.foreach_get("vertex_index", loops)
starts = np.empty(len(me.polygons), np.int32); me.polygons.foreach_get("loop_start", starts)
tot = np.empty(len(me.polygons), np.int32); me.polygons.foreach_get("loop_total", tot)
is_mem = np.zeros(n, bool)
for s, t, m in zip(starts, tot, mat_of_face):
    if m == mem_index: is_mem[loops[s:s + t]] = True

# --- which bones a vertex may follow: (bone, penalty in metres)
def side(name, s): return name.replace(".L", s) if name.endswith(".L") else name
fingers = [f"finger{i}{ab}.L" for i in range(1, 5) for ab in "ab"]
NECK_BONES = sorted((b["name"] for b in SK["bones"] if b["name"].startswith("neck")), key=lambda n: int(n[4:]))
ALLOW = {
    "body": [("pelvis", 0), ("spine", 0), ("chest", 0), ("neck1", 0.05), ("tail1", 0.05), ("tail2", 0.15),
             ("upperarm.L", 0.30), ("thigh.L", 0.30), ("wing_upper.L", 0.25)],
    "neck": [("chest", 0.05)] + [(n, 0) for n in NECK_BONES] + [("head", 0.08)],
    "head": [("head", 0), (NECK_BONES[-1], 0.12)],
    "jaw": [("jaw", 0), ("head", 0.10)],
    "tail": [("pelvis", 0.05)] + [(f"tail{i}", 0) for i in range(1, 11)],
    "fleg": [("upperarm.L", 0), ("forearm.L", 0), ("hand.L", 0), ("fingers.L", 0), ("chest", 0.25)],
    "hleg": [("thigh.L", 0), ("shin.L", 0), ("foot.L", 0), ("toes.L", 0), ("pelvis", 0.25), ("tail1", 0.40)],
    "wing": [("wing_upper.L", 0), ("wing_fore.L", 0)] + [(f, 0) for f in fingers] + [("chest", 0.20)],
    "membrane": [("wing_upper.L", 0), ("wing_fore.L", 0)] + [(f, 0) for f in fingers] + [("chest", 0), ("spine", 0), ("pelvis", 0)],
    "tailfin": [("tail8", 0.1), ("tail9", 0), ("tail10", 0)],
}
TAIL_FIN_FROM = 6.0     # membrane vertices behind this (y) are the tail fins
# bone segments in armature space (the rig sits at the origin)
seg = {b["name"]: (np.array(b["head"]), np.array(b["tail"])) for b in SK["bones"]}


def seg_dist(P, a, b):
    ab = b - a
    t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)
    return np.linalg.norm(P - a - t[:, None] * ab, axis=1)


bi = {nm: i for i, nm in enumerate(names)}
W = np.zeros((n, len(names)))
for key, allowed in ALLOW.items():
    for s in (".L", ".R"):
        if key in ("membrane", "tailfin"):
            fin = co[:, 1] > TAIL_FIN_FROM
            sel = is_mem & (fin if key == "tailfin" else ~fin) & ((co[:, 0] >= 0) == (s == ".L"))
            power = MEMBRANE_POWER
        else:
            sel = ~is_mem & (part == PARTS.index(key)) & ((co[:, 0] >= 0) == (s == ".L"))
            power = POWER
        idx = np.where(sel)[0]
        if len(idx) == 0:
            continue
        P = co[idx]
        for bone, pen in allowed:
            nm = side(bone, s)
            d = seg_dist(P, *seg[nm]) + pen
            W[idx, bi[nm]] += 1.0 / (d ** power + 1e-6)
W /= W.sum(1, keepdims=True)

# --- smoothing over the mesh's edges (body and membranes are not connected, so they stay apart)
ev = np.empty(len(me.edges) * 2, np.int32); me.edges.foreach_get("vertices", ev); ev = ev.reshape(-1, 2)
deg = np.bincount(ev.ravel(), minlength=n).astype(float)
for _ in range(SMOOTH):
    acc = np.zeros_like(W)
    np.add.at(acc, ev[:, 0], W[ev[:, 1]]); np.add.at(acc, ev[:, 1], W[ev[:, 0]])
    W = 0.5 * W + 0.5 * acc / np.maximum(deg, 1)[:, None]
# keep the 4 strongest, normalised
top = np.argsort(-W, axis=1)[:, :4]
keep = np.zeros_like(W); rows = np.arange(n)[:, None]
keep[rows, top] = W[rows, top]
keep[keep < 0.01] = 0
keep /= keep.sum(1, keepdims=True)

for g in list(body.vertex_groups): body.vertex_groups.remove(g)
for j, nm in enumerate(names):
    vs = np.where(keep[:, j] > 0)[0]
    g = body.vertex_groups.new(name=nm)
    for w in np.unique(np.round(keep[vs, j], 3)):
        g.add([int(v) for v in vs[np.round(keep[vs, j], 3) == w]], float(w), "REPLACE")
for m in list(body.modifiers): body.modifiers.remove(m)
mod = body.modifiers.new("rig", "ARMATURE"); mod.object = rig
body.parent = rig
print("rig:", len(names), "bones;", n, "vertices,", int(is_mem.sum()), "of them membrane; influences:",
      np.bincount((keep > 0).sum(1)).tolist())
bpy.ops.wm.save_mainfile()
print("saved", bpy.data.filepath)
