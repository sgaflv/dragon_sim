# Pictures of a model from the front, three-quarter, side and back (and close-ups), for review.
# tools/blender/batch.py tools/blender/preview.py OUT='"art/NAME/previews/stage"' [PLY=["a.ply", ...]] [ENGINE='"WORKBENCH"'] [CLOSE=[(x,y,z,r), ...]] [--blend file.blend]
# Without PLY it shows the objects of the collection Game (or every mesh). Size from the bounding box; Blender axes, front -Y.
import os
PLY = globals().get("PLY", [])
ENGINE = globals().get("ENGINE", "WORKBENCH")
CLOSE = globals().get("CLOSE", [])
RES = globals().get("RES", (1280, 800))
POSE = globals().get("POSE", None)       # (action name, frame) to pose the rig
os.makedirs(OUT, exist_ok=True)
sc = bpy.context.scene
if PLY:
    for o in list(sc.objects): bpy.data.objects.remove(o)
for p in PLY:
    bpy.ops.wm.ply_import(filepath=p)
obs = [o for o in (bpy.data.collections["Game"].objects if "Game" in bpy.data.collections else sc.objects) if o.type == "MESH"]
if POSE:
    rig = next(o for o in sc.objects if o.type == "ARMATURE")
    rig.animation_data_create(); rig.animation_data.action = bpy.data.actions[POSE[0]]
    if hasattr(rig.animation_data, "action_slot") and bpy.data.actions[POSE[0]].slots:
        rig.animation_data.action_slot = bpy.data.actions[POSE[0]].slots[0]
    sc.frame_set(POSE[1])
dg = bpy.context.evaluated_depsgraph_get()
pts = [o.evaluated_get(dg).matrix_world @ Vector(c) for o in obs for c in o.evaluated_get(dg).bound_box]
lo = Vector([min(p[i] for p in pts) for i in range(3)]); hi = Vector([max(p[i] for p in pts) for i in range(3)])
mid = (lo + hi) / 2; size = max(hi - lo)
if ENGINE == "WORKBENCH":
    sc.render.engine = "BLENDER_WORKBENCH"
    sh = sc.display.shading
    sh.light = "STUDIO"; sh.color_type = "TEXTURE" if any(o.data.uv_layers for o in obs) and globals().get("TEXTURED", False) else "MATERIAL"
    if not globals().get("TEXTURED", False): sh.color_type = "SINGLE"; sh.single_color = (0.62, 0.52, 0.42)
    sh.show_cavity = True; sh.cavity_type = "BOTH"; sh.show_shadows = True
    sc.display.shading.background_type = "WORLD"
else:
    sc.render.engine = "BLENDER_EEVEE"
    sc.eevee.taa_render_samples = 32
    w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (0.52, 0.64, 0.76, 1); w.node_tree.nodes["Background"].inputs[1].default_value = 0.9
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); sc.collection.objects.link(sun)
    sun.data.energy = 4.0; sun.rotation_euler = (math.radians(50), 0, math.radians(35))
    ground = bpy.data.meshes.new("g"); ground.from_pydata([(-60, -60, 0), (60, -60, 0), (60, 60, 0), (-60, 60, 0)], [], [(0, 1, 2, 3)])
    g = bpy.data.objects.new("ground", ground); sc.collection.objects.link(g)
    gm = bpy.data.materials.new("gm"); gm.use_nodes = True
    gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.25, 0.28, 0.2, 1); ground.materials.append(gm)
sc.render.resolution_x, sc.render.resolution_y = RES
sc.render.film_transparent = False
cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); sc.collection.objects.link(cam); sc.camera = cam
cam.data.lens = 50
def shoot(name, d, target, dist):
    cam.location = target + d.normalized() * dist
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
    sc.render.filepath = os.path.join(OUT, name + ".png")
    bpy.ops.render.render(write_still=True)
dist = size * 1.9
views = {"front": Vector((0, -1, 0.25)), "three_quarter": Vector((0.8, -0.9, 0.55)), "side": Vector((1, 0, 0.12)), "back": Vector((0.15, 1, 0.45)), "top": Vector((0.0, 0.05, 1))}
for n, d in views.items():
    shoot(n, d, mid, dist)
for i, c in enumerate(CLOSE):     # (x, y, z, radius[, dx, dy, dz]): a close-up, by default from the front left
    d = Vector(c[4:7]) if len(c) > 4 else Vector((0.9, -1, 0.35))
    shoot(f"close{i}", d, Vector(c[:3]), c[3] * 3.5)
print("previews in", OUT)
