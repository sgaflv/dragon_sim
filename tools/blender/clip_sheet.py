# Contact sheet of every clip: each row one clip, a few frames across, seen from the front-left and above.
#   tools/blender/batch.py tools/blender/clip_sheet.py --blend art/dragon/dragon.blend OUT='"art/dragon/previews/clips"'
OUT = globals().get("OUT", "art/dragon/previews/clips")
COLS = globals().get("COLS", 4)
VIEW = globals().get("VIEW", (-1.0, -1.2, 0.7))   # direction from the dragon to the camera
import os
sc = bpy.context.scene
rig = bpy.data.objects["dragon_Rig"]
for c in bpy.data.collections:
    if c.name != "Game": c.hide_render = True
sc.render.engine = "BLENDER_WORKBENCH"
sc.display.shading.light = "STUDIO"; sc.display.shading.color_type = "MATERIAL"
sc.display.shading.show_shadows = True
sc.render.resolution_x, sc.render.resolution_y = 480, 360
cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); sc.collection.objects.link(cam); sc.camera = cam
cam.data.lens = 35
target = Vector((0, 1.5, 2.0)); d = Vector(VIEW).normalized()
cam.location = target + d * 26
cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
os.makedirs(OUT, exist_ok=True)
for a in sorted(bpy.data.actions, key=lambda a: a.name):
    rig.animation_data.action = a
    if a.slots: rig.animation_data.action_slot = a.slots[0]
    lo, hi = (int(x) for x in a.frame_range)
    for i in range(COLS):
        f = lo + (hi - lo) * i // COLS
        sc.frame_set(f)
        sc.render.filepath = f"{OUT}/{a.name}_{i}.png"
        bpy.ops.render.render(write_still=True)
print("sheet done")
