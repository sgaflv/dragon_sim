# Step 2 of the troops, in Blender: gives the soldiers their own outline and half the detail.
#   tools/blender/run.py tools/troops/restyle_models.py NAME='"archer"'       (after restyle_textures.py archer)
# then `cargo run --release -p compress_textures` and `python3 tools/validate_glb.py`.
# Reads art/_work/NAME/, writes assets/models/troops/NAME.glb. CLEARS THE OPEN FILE: start a new one before.
# - the archer's kettle hat comes off and leaves the hood; the pikeman's and the swordsman's become plain caps, their
#   brims and the spike pressed to the head; the rider's plume goes; puffed sleeves and breeches become narrow;
#   the swordsman carries a round shield;
# - the fingers, closed as in CombatIdle, become part of the hands (54 bones and more become about 24);
# - every mesh has half its triangles; the weapon is a mesh of the body; only the clips the game plays stay.
import bpy, bmesh, math
from mathutils import Vector, Matrix

S = {
    "archer": dict(clips=("Idle", "CombatIdle", "Walk", "Attack_Shoot", "HitReact"), hat="off"),
    "pikeman": dict(clips=("Idle", "CombatIdle", "Walk", "Attack_Thrust", "Attack_Sweep", "HitReact"), hat="cap", weapon="pike",
                    slim={"upperarm": 0.062, "thigh": 0.088, "clavicle": 0.075, "pelvis": 0.0}),
    "swordsman": dict(clips=("Idle", "CombatIdle", "Walk", "Attack_Slash", "Attack_Overhead", "HitReact"), hat="cap", weapon="sword", shield=True),
    "cavalier": dict(clips=("Idle", "CombatIdle", "Walk", "Trot", "Charge_Run", "Attack_Lance", "HitReact"), weapon="lance", plume="off"),
}[NAME]
KEEP = 0.5      # the share of the triangles that stays
FINGERS = ("index", "middle", "ring", "pinky", "thumb")
CAP = 0.112     # the radius of a plain cap (m)

for coll in (bpy.data.objects, bpy.data.meshes, bpy.data.armatures, bpy.data.actions, bpy.data.materials, bpy.data.images):
    for x in list(coll): coll.remove(x)

def load(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path, merge_vertices=True, bone_heuristic="BLENDER")
    new = [o for o in bpy.data.objects if o not in before]
    for o in [o for o in new if o.name.startswith("Icosphere")]:
        bpy.data.objects.remove(o); new.remove(o)
    return new
objs = load(f"art/_work/{NAME}/{NAME}.glb")
rig = next(o for o in objs if o.type == "ARMATURE")
meshes = [o for o in objs if o.type == "MESH"]
bones = rig.data.bones
rest = {b.name: rig.matrix_world @ b.matrix_local for b in bones}
before = sum(len(p.vertices) - 2 for o in meshes for p in o.data.polygons)

def loose(bm):
    seen = set()
    for v in bm.verts:
        if v in seen: continue
        st, part = [v], []; seen.add(v)
        while st:
            a = st.pop(); part.append(a)
            for e in a.link_edges:
                b = e.other_vert(a)
                if b not in seen: seen.add(b); st.append(b)
        yield part

def shape(o):
    names = {g.index: g.name for g in o.vertex_groups}
    M = o.matrix_world; I = M.inverted()
    bm = bmesh.new(); bm.from_mesh(o.data); dl = bm.verts.layers.deform.active
    kill = []
    for part in loose(bm):
        w = {}
        for v in part:
            for k, x in v[dl].items(): w[names[k]] = w.get(names[k], 0) + x
        if not w: continue
        top = max(w, key=w.get); P = [M @ v.co for v in part]
        lo, hi = min(p.z for p in P), max(p.z for p in P)
        if S.get("plume") == "off" and top.startswith("plume"): kill += part
        if S.get("hat") and top == "head" and lo > 1.66 and hi > 1.85 and len(part) > 1000:
            if S["hat"] == "off": kill += part; continue
            c = sum(P, Vector()) / len(P)
            for v, p in zip(part, P):
                d = Vector((p.x - c.x, p.y - c.y, 0)); r = d.length
                if r > CAP: p = Vector((c.x, c.y, p.z)) + d * ((CAP + (r - CAP) * 0.10) / r)
                if p.z > 1.86: p.z = 1.86 + (p.z - 1.86) * 0.12
                v.co = I @ p
    for v in bm.verts:      # narrow sleeves and breeches: what stands off the bone is drawn in
        if not S.get("slim") or not v[dl]: continue
        name = names[max(v[dl].items(), key=lambda t: t[1])[0]]
        r0 = S["slim"].get(name.rsplit("_", 1)[0], 0)
        if not r0 or o.data.materials[0].name.endswith("Gear"): continue
        a = rest[name].translation; ax = (rest[name].to_3x3() @ Vector((0, 1, 0))).normalized()
        p = M @ v.co; h = (p - a).dot(ax); foot = a + ax * h; d = p - foot; r = d.length
        if r > r0: v.co = I @ (foot + d * ((r0 + (r - r0) * 0.35) / r))
    bmesh.ops.delete(bm, geom=kill, context="VERTS")
    bm.to_mesh(o.data); bm.free()
for o in meshes: shape(o)
meshes = [o for o in meshes if len(o.data.polygons)]

# the fingers, closed, into the hands
act = bpy.data.actions["CombatIdle"]
rig.animation_data_create()
for t in rig.animation_data.nla_tracks: t.mute = True
rig.animation_data.action = act
if act.slots: rig.animation_data.action_slot = act.slots[0]
bpy.context.scene.frame_set(0); bpy.context.view_layer.update()
is_finger = lambda n: n.startswith(FINGERS)
fold = {}
for b in bones:
    if is_finger(b.name):
        hand = "hand_" + b.name[-1]; W = rig.matrix_world
        fold[b.name] = rest[hand] @ (W @ rig.pose.bones[hand].matrix).inverted() @ (W @ rig.pose.bones[b.name].matrix) @ rest[b.name].inverted()
rig.animation_data.action = None
for o in meshes:
    names = {g.index: g.name for g in o.vertex_groups}; M = o.matrix_world; I = M.inverted()
    if not any(n in fold for n in names.values()): continue
    move = []
    for v in o.data.vertices:
        fs = [(names[g.group], g.weight) for g in v.groups if names[g.group] in fold and g.weight > 0]
        if not fs: continue
        p = M @ v.co; total = sum(w for _, w in fs); all_w = sum(g.weight for g in v.groups) or 1
        q = sum(((fold[n] @ p) * w for n, w in fs), Vector()) / total
        v.co = I @ p.lerp(q, total / all_w); move.append((v.index, "hand_" + fs[0][0][-1], total))
    for i, hand, w in move: (o.vertex_groups.get(hand) or o.vertex_groups.new(name=hand)).add([i], w, "ADD")
    for n in list(names.values()):
        if n in fold: o.vertex_groups.remove(o.vertex_groups[n])

# the weapon: a mesh of the body, held by weapon_r. The importer turned it from Y up to Z up; the bone has Y up.
def bind(o, bone):
    o.vertex_groups.clear(); o.vertex_groups.new(name=bone).add(range(len(o.data.vertices)), 1.0, "REPLACE")
    o.parent = rig; o.matrix_parent_inverse = Matrix(); o.matrix_basis = Matrix()
    o.modifiers.new("Armature", "ARMATURE").object = rig; meshes.append(o)
if S.get("weapon"):
    o = next(x for x in load(f"art/_work/{NAME}/{S['weapon']}.glb") if x.type == "MESH")
    o.data.transform(rig.matrix_world.inverted() @ rest["weapon_r"] @ Matrix.Rotation(-math.pi / 2, 4, "X") @ o.matrix_world); o.data.update()
    bind(o, "weapon_r")
if S.get("shield"):
    bm = bmesh.new(); n = 20
    rings = [(0.0, 0.075), (0.055, 0.07), (0.06, 0.03), (0.27, 0.0), (0.30, 0.0), (0.30, -0.025), (0.0, -0.01)]     # radius, height
    for r, h in rings:
        for i in range(n): a = math.tau * i / n; bm.verts.new((r * math.cos(a), r * math.sin(a), h))
    bm.verts.ensure_lookup_table()
    for k in range(len(rings) - 1):
        for i in range(n):
            j = (i + 1) % n; bm.faces.new([bm.verts[k * n + i], bm.verts[(k + 1) * n + i], bm.verts[(k + 1) * n + j], bm.verts[k * n + j]])
    for i, f in enumerate(bm.faces): f.material_index = 1 if i < 2 * n or 3 * n <= i < 5 * n else 0
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    me = bpy.data.meshes.new("Shield"); bm.to_mesh(me); bm.free(); me.uv_layers.new(name="UVMap")
    for name, col, rough, metal in (("ShieldWood", (0.16, 0.05, 0.025, 1), 0.8, 0.0), ("ShieldIron", (0.22, 0.22, 0.23, 1), 0.5, 1.0)):
        m = bpy.data.materials.new(name); m.use_nodes = True; b = m.node_tree.nodes["Principled BSDF"]
        b.inputs["Base Color"].default_value = col; b.inputs["Roughness"].default_value = rough; b.inputs["Metallic"].default_value = metal
        me.materials.append(m)
    o = bpy.data.objects.new("Shield", me); bpy.context.scene.collection.objects.link(o)
    arm, hand = rest["lowerarm_l"].translation, rest["hand_l"].translation
    along = (hand - arm).normalized(); out = Vector((1, 0, 0)); out = (out - along * out.dot(along)).normalized()
    m = Matrix((along.cross(out), along, out)).transposed().to_4x4(); m.translation = arm.lerp(hand, 0.6) + out * 0.085
    me.transform(rig.matrix_world.inverted() @ m)
    bind(o, "lowerarm_l")

# half the triangles
for o in meshes:
    if o.name.startswith("Shield") or len(o.data.polygons) < 300: continue
    for m in [m for m in o.modifiers if m.type == "ARMATURE"]: o.modifiers.remove(m)
    d = o.modifiers.new("Half", "DECIMATE"); d.ratio = KEEP
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(dg), preserve_all_data_layers=True, depsgraph=dg)
    o.modifiers.clear(); o.data = me
    o.modifiers.new("Armature", "ARMATURE").object = rig

# bones without weights and clips without use
bpy.context.view_layer.objects.active = rig; rig.select_set(True)
bpy.ops.object.mode_set(mode="EDIT")
for b in list(rig.data.edit_bones):
    if is_finger(b.name) or (S.get("plume") == "off" and b.name.startswith("plume")): rig.data.edit_bones.remove(b)
bpy.ops.object.mode_set(mode="OBJECT")
for t in list(rig.animation_data.nla_tracks):
    rig.animation_data.nla_tracks.remove(t)
for a in list(bpy.data.actions):
    if a.name not in S["clips"]: bpy.data.actions.remove(a)
for a in bpy.data.actions:
    t = rig.animation_data.nla_tracks.new(); t.name = a.name; s = t.strips.new(a.name, 0, a)
    if a.slots: s.action_slot = a.slots[0]
rig.name = "Rig"
bpy.ops.export_scene.gltf(filepath=f"assets/models/troops/{NAME}.glb", export_format="GLB", export_yup=True, export_skins=True, export_animations=True,
    export_animation_mode="NLA_TRACKS", export_force_sampling=True, export_optimize_animation_size=True, export_tangents=True, export_image_format="AUTO", export_def_bones=False, export_apply=False)
print(NAME, "triangles", before, "->", sum(len(p.vertices) - 2 for o in meshes for p in o.data.polygons), "bones", len(rig.data.bones), [a.name for a in bpy.data.actions])
