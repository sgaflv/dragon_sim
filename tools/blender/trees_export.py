# Exports every tree of trees.py (collection Game) to assets/models/trees/NAME.glb, one file per mesh, standing at the origin.
#   tools/blender/run.py tools/blender/trees_export.py     (after trees.py, in the same Blender)
# In each file mesh 0 has primitive 0 = bark and 1 = leaves (NAME_far: only 0, both together); src/terrain.rs loads them by these numbers.
import bpy, json
view = bpy.context.view_layer
for o in list(bpy.data.collections["Game"].objects):
    for x in bpy.context.scene.objects: x.select_set(x == o)
    view.objects.active = o
    place = o.location.copy()
    o.location = (0, 0, 0)
    view.update()
    try:
        bpy.ops.export_scene.gltf(filepath=f"assets/models/trees/{o.name}.glb", use_selection=True, export_format="GLB", export_yup=True,
            export_vertex_color="MATERIAL", export_tangents=False, export_skins=False, export_animations=False, export_cameras=False, export_lights=False, export_extras=False)
    finally:
        o.location = place
    print("exported", o.name)
