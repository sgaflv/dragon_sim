# Export a model's game objects to assets/models/NAME/NAME.glb with the options in tools/blender/export_glb.json.
#   tools/blender/batch.py tools/blender/export.py NAME='"dragon"' --blend art/NAME/NAME.blend
# Exports the objects of the collection Game (meshes and, once there is one, the rig). Then run compress_textures.
import json, os
opts = json.load(open("tools/blender/export_glb.json"))["options"]
path = f"assets/models/{NAME}/{NAME}.glb"
os.makedirs(os.path.dirname(path), exist_ok=True)
game = bpy.data.collections["Game"].objects
for o in bpy.context.scene.objects: o.select_set(o.name in game)
bpy.context.view_layer.objects.active = game[0]
if not any(o.type == "ARMATURE" for o in game):
    opts = dict(opts, export_skins=False, export_animations=False)
bpy.ops.export_scene.gltf(filepath=path, use_selection=True, **opts)
print("exported", path, [o.name for o in game])
