# Stage 2 of the dragon: the game mesh with UVs, from the sculpt.
#   python3 tools/sculpt/dragon.py && tools/blender/batch.py tools/blender/dragon_mesh.py
# Writes art/dragon/dragon.blend with the collections Source (dragon_high: the sculpt, the bake source)
# and Game (dragon_Body: the body reduced to TRIS triangles, dragon_Membrane: both wings, as sculpted).
# The part attribute (which bones a vertex may follow) is carried over from the sculpt by nearest vertex.
import bmesh
from mathutils.kdtree import KDTree
import numpy as np

TRIS = globals().get("TRIS", 62000)            # body triangles in the game
BLEND = "art/dragon/dragon.blend"

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene


def collection(name):
    c = bpy.data.collections.new(name); sc.collection.children.link(c); return c


def take(ob, col):
    for c in ob.users_collection: c.objects.unlink(ob)
    col.objects.link(ob)


def activate(ob):
    for o in sc.objects: o.select_set(False)
    ob.select_set(True); bpy.context.view_layer.objects.active = ob


src, game = collection("Source"), collection("Game")
bpy.ops.wm.ply_import(filepath="art/dragon/source/dragon_high.ply")
high = bpy.context.selected_objects[0]; high.name = high.data.name = "dragon_high"; take(high, src)
for p in high.data.polygons: p.use_smooth = True
print("high:", len(high.data.polygons), "triangles")

# --- body: a reduced copy
body = high.copy(); body.data = high.data.copy(); body.name = body.data.name = "dragon_Body"; game.objects.link(body)
for c in list(body.users_collection):
    if c != game: c.objects.unlink(body)
activate(body)
m = body.modifiers.new("dec", "DECIMATE"); m.decimate_type = "COLLAPSE"; m.ratio = TRIS / len(high.data.polygons)
m.use_symmetry = True; m.symmetry_axis = "X"
bpy.ops.object.modifier_apply(modifier="dec")
for a in [a.name for a in body.data.attributes if a.name in ("horn", "tooth", "eye", "pupil", "claw", "belly", "plate", "mouth", "part")]:
    body.data.attributes.remove(body.data.attributes[a])
# part ids: from the nearest sculpt vertex
hv = np.empty(len(high.data.vertices) * 3, np.float32); high.data.vertices.foreach_get("co", hv); hv = hv.reshape(-1, 3)
hp = np.empty(len(high.data.vertices), np.float32); high.data.attributes["part"].data.foreach_get("value", hp)
kd = KDTree(len(hv))
for i, co in enumerate(hv): kd.insert(co, i)
kd.balance()
bv = np.empty(len(body.data.vertices) * 3, np.float32); body.data.vertices.foreach_get("co", bv); bv = bv.reshape(-1, 3)
part = np.array([hp[kd.find(co)[1]] for co in bv], np.float32)
body.data.attributes.new("part", "FLOAT", "POINT").data.foreach_set("value", part)
print("body:", len(body.data.polygons), "triangles,", len(body.data.vertices), "vertices")
# UVs: angle-based islands, packed
bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.002, area_weight=0.6, scale_to_bounds=False)
bpy.ops.uv.pack_islands(margin=0.002, rotate=True, shape_method="CONCAVE")
bpy.ops.object.mode_set(mode="OBJECT")

# --- membranes: thin closed sheets, UVs from above (both wings share one texture; the tail fins, behind
#     TAIL_FIN_FROM, have a corner of it)
TAIL_FIN_FROM = 6.0
bpy.ops.wm.ply_import(filepath="art/dragon/source/membrane.ply")
mem = bpy.context.selected_objects[0]; mem.name = mem.data.name = "dragon_Membrane"; take(mem, game)
bm = bmesh.new(); bm.from_mesh(mem.data)
uv = bm.loops.layers.uv.new("UVMap")
for f in bm.faces:
    f.smooth = True
    for l in f.loops:
        x, y = abs(l.vert.co.x), l.vert.co.y
        if y > TAIL_FIN_FROM:       # the tail fins: a free corner of the same texture, at the same scale
            l[uv].uv = (x / 9.2 + 0.02, (y - 6.8) / 9.2 + 0.70)
        else:
            l[uv].uv = ((x - 0.15) / 9.2, (y + 1.95) / 9.2)
bm.to_mesh(mem.data); bm.free()
mem.data.attributes.new("part", "FLOAT", "POINT").data.foreach_set("value", np.full(len(mem.data.vertices), 7.0, np.float32))
print("membrane:", len(mem.data.polygons), "faces")
bpy.ops.wm.save_as_mainfile(filepath=BLEND)
print("saved", BLEND)
