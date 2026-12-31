# Stage 3 of the dragon: textures, baked from the sculpt onto the game mesh.
#   tools/blender/batch.py tools/blender/dragon_bake.py --lib tools/blender/material_lib.py --blend art/dragon/dragon.blend [SIZE=4096]
# Bakes base colour, normal (+Y), and ORM (R occlusion, G roughness, B metallic) into art/dragon/textures/,
# then gives the game objects their final materials and saves the .blend.
# Colours (after the owner's draft): blue scales, sky blue on the flanks to cobalt on the back, ivory belly plates,
# pale blue-white horns and spines, slate claws, gold eyes; pale icy membranes with darker veins.
import os
import numpy as np

SIZE = globals().get("SIZE", 4096)           # body textures
SCALES = 24.0                                # scale cells per metre
MSIZE = globals().get("MSIZE", 2048)         # membrane textures
TEX = "art/dragon/textures"
os.makedirs(TEX, exist_ok=True)
sc = bpy.context.scene
sc.render.engine = "CYCLES"; sc.cycles.device = "CPU"; sc.cycles.samples = 1
sc.render.bake.margin = 8
high, body, mem = bpy.data.objects["dragon_high"], bpy.data.objects["dragon_Body"], bpy.data.objects["dragon_Membrane"]


def lin(r, g, b):
    """sRGB 0..1 to linear (the node colours are linear)."""
    f = lambda c: c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return (f(r), f(g), f(b))


def attr(nt, name):
    return N(nt, "ShaderNodeAttribute", attribute_name=name).outputs["Fac"]


def scale_material():
    """The bake source on the sculpt: everything comes from position, normal and the sculpt's masks."""
    m, nt, bsdf = new_mat("dragon_bake_src")
    vec = coords(nt)
    # scales: cells about 4 cm, with soft, slightly darker seams
    vor = N(nt, "ShaderNodeTexVoronoi", feature="DISTANCE_TO_EDGE"); vor.inputs["Scale"].default_value = SCALES
    L(nt, vec, vor.inputs["Vector"])
    edge = maprange(nt, vor.outputs["Distance"], 0.0, 0.09)                 # 0 at a cell edge, 1 inside
    cell = N(nt, "ShaderNodeTexVoronoi", feature="F1"); cell.inputs["Scale"].default_value = SCALES
    L(nt, vec, cell.inputs["Vector"])
    cellv = sepxyz(nt, cell.outputs["Color"])[0]                            # a random value per scale
    wash = noise(nt, vec, 0.9, detail=3.0, rough=0.5)                       # large soft patches, like a watercolour wash
    # back and flanks: cobalt on top, sky blue low on the sides
    nz = sepxyz(nt, N(nt, "ShaderNodeNewGeometry").outputs["Normal"])[2]
    top = maprange(nt, nz, -0.3, 0.85)
    sky, cobalt, deep = lin(0.42, 0.66, 0.86), lin(0.14, 0.30, 0.64), lin(0.08, 0.16, 0.42)
    col = mix(nt, top, sky, cobalt)
    col = mix(nt, maprange(nt, wash, 0.35, 0.75), col, mix(nt, top, lin(0.55, 0.76, 0.92), deep))
    col = mix(nt, math(nt, "MULTIPLY", cellv, 0.35), col, lin(0.70, 0.84, 0.95))     # some scales paler
    col = mix(nt, math(nt, "MULTIPLY", math(nt, "SUBTRACT", 1.0, edge), 0.55), col, lin(0.08, 0.17, 0.40))   # seams
    # belly plates: ivory, with blue-grey grooves
    belly, plate = attr(nt, "belly"), attr(nt, "plate")
    pl = mix(nt, maprange(nt, plate, 0.0, 0.35), lin(0.52, 0.58, 0.66), lin(0.93, 0.91, 0.84))
    pl = mix(nt, math(nt, "MULTIPLY", noise(nt, vec, 6.0, detail=4.0), 0.25), pl, lin(0.80, 0.82, 0.84))
    col = mix(nt, maprange(nt, belly, 0.15, 0.6), col, pl)
    # horn, claws, teeth, eyes, mouth
    horn = attr(nt, "horn")
    hcol = mix(nt, noise(nt, vec, 9.0, detail=5.0), lin(0.70, 0.78, 0.88), lin(0.88, 0.92, 0.96))
    col = mix(nt, maprange(nt, horn, 0.2, 0.8), col, hcol)
    col = mix(nt, maprange(nt, attr(nt, "claw"), 0.2, 0.8), col, lin(0.16, 0.19, 0.25))
    col = mix(nt, maprange(nt, attr(nt, "mouth"), 0.2, 0.8), col, lin(0.42, 0.16, 0.22))
    col = mix(nt, maprange(nt, attr(nt, "tooth"), 0.2, 0.8), col, lin(0.94, 0.92, 0.84))
    eye = attr(nt, "eye")
    iris = mix(nt, noise(nt, vec, 60.0, detail=3.0), lin(0.98, 0.80, 0.30), lin(0.85, 0.50, 0.12))
    col = mix(nt, maprange(nt, eye, 0.2, 0.8), col, iris)
    col = mix(nt, maprange(nt, attr(nt, "pupil"), 0.3, 0.7), col, lin(0.04, 0.03, 0.03))
    L(nt, col, bsdf.inputs["Base Color"])
    # roughness: scales a little glossy, plates matte, horn and teeth smooth, eyes wet
    rough = math(nt, "ADD", 0.42, math(nt, "MULTIPLY", cellv, 0.12))
    rough = mix_f(nt, maprange(nt, belly, 0.15, 0.6), rough, 0.58)
    for name, r in (("horn", 0.32), ("claw", 0.28), ("tooth", 0.25), ("mouth", 0.35), ("eye", 0.06)):
        rough = mix_f(nt, maprange(nt, attr(nt, name), 0.2, 0.8), rough, r)
    L(nt, rough, bsdf.inputs["Roughness"])
    # relief: scale seams on the skin only (not on plates, horn, teeth or eyes)
    smooth_parts = math(nt, "MAXIMUM", math(nt, "MAXIMUM", maprange(nt, belly, 0.2, 0.6), horn), math(nt, "MAXIMUM", attr(nt, "tooth"), eye))
    h = math(nt, "MULTIPLY", edge, math(nt, "SUBTRACT", 1.0, smooth_parts, clamp=True))
    bump(nt, bsdf, h, 0.45, 0.004)
    return m


def mix_f(nt, fac, a, b):
    """Float mix: a where fac = 0, b where fac = 1."""
    m = N(nt, "ShaderNodeMix", data_type="FLOAT")
    L(nt, fac, m.inputs[0])
    for i, x in ((2, a), (3, b)):
        if isinstance(x, (int, float)): m.inputs[i].default_value = x
        else: L(nt, x, m.inputs[i])
    return m.outputs[0]


def membrane_material():
    """Pale icy membrane, darker toward the bones and in veins; it is its own bake source."""
    m, nt, bsdf = new_mat("dragon_membrane_src")
    vec = coords(nt, absx=True)
    wash = noise(nt, vec, 0.6, detail=4.0, rough=0.6)
    col = mix(nt, maprange(nt, wash, 0.3, 0.7), lin(0.86, 0.92, 0.96), lin(0.66, 0.78, 0.90))
    near_bone = maprange(nt, attr(nt, "bone_dist"), 0.03, 0.55)          # 0 at a bone, 1 away from it
    col = mix(nt, math(nt, "SUBTRACT", 1.0, near_bone), col, lin(0.30, 0.48, 0.74))
    veins = N(nt, "ShaderNodeTexVoronoi", feature="DISTANCE_TO_EDGE"); veins.inputs["Scale"].default_value = 1.6
    veins.inputs["Randomness"].default_value = 0.9
    vn = noise(nt, vec, 3.0, detail=2.0)
    warp = N(nt, "ShaderNodeVectorMath", operation="ADD"); L(nt, vec, warp.inputs[0]); L(nt, vn, warp.inputs[1])
    L(nt, warp.outputs[0], veins.inputs["Vector"])
    vein = maprange(nt, veins.outputs["Distance"], 0.0, 0.012)
    col = mix(nt, math(nt, "MULTIPLY", math(nt, "SUBTRACT", 1.0, vein), 0.35), col, lin(0.45, 0.60, 0.80))
    L(nt, col, bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.6
    bump(nt, bsdf, math(nt, "ADD", vein, math(nt, "MULTIPLY", noise(nt, vec, 18.0, detail=3.0), 0.5)), 0.35, 0.004)
    return m


def image(name, size, data):
    im = bpy.data.images.get(name) or bpy.data.images.new(name, size, size, alpha=False)
    im.colorspace_settings.name = "Non-Color" if data else "sRGB"
    return im


def target(mat, im):
    """The image the next bake writes into: an active, unconnected image node in the receiving material."""
    nt = mat.node_tree
    n = nt.nodes.get("bake_target") or nt.nodes.new("ShaderNodeTexImage")
    n.name = "bake_target"; n.image = im
    for x in nt.nodes: x.select = False
    n.select = True; nt.nodes.active = n


def activate(*sel, active):
    for o in sc.objects: o.select_set(False)
    for o in sel: o.select_set(True)
    bpy.context.view_layer.objects.active = active


def bake(kind, **kw):
    import time
    t = time.time()
    bpy.ops.object.bake(type=kind, **kw)
    print(f"  bake {kind}: {time.time() - t:.0f} s")


def pixels(im):
    a = np.empty(im.size[0] * im.size[1] * 4, np.float32); im.pixels.foreach_get(a); return a.reshape(-1, 4)


def save(im, path):
    im.filepath_raw = path; im.file_format = "PNG"; im.save()


def bake_set(receiver, recv_mat, size, prefix, from_high):
    """Base colour, normal, roughness and occlusion into four images; ORM packed from the last two."""
    ims = {k: image(f"{prefix}_{k}", size, k != "base") for k in ("base", "normal", "rough", "ao")}
    if from_high:
        activate(high, receiver, active=receiver)
        kw = dict(use_selected_to_active=True, cage_extrusion=0.03, max_ray_distance=0.10)
    else:
        activate(receiver, active=receiver)
        kw = {}
    target(recv_mat, ims["base"]); bake("DIFFUSE", pass_filter={"COLOR"}, **kw)
    target(recv_mat, ims["normal"]); bake("NORMAL", normal_space="TANGENT", **kw)
    target(recv_mat, ims["rough"]); bake("ROUGHNESS", **kw)
    if from_high:
        sc.cycles.samples = 24
        target(recv_mat, ims["ao"]); bake("AO", **kw)
        sc.cycles.samples = 1
        ao = pixels(ims["ao"])[:, 0]
    else:
        ao = np.ones(size * size, np.float32)
    rough = pixels(ims["rough"])[:, 0]
    orm = image(f"{prefix}_orm", size, True)
    orm.pixels.foreach_set(np.column_stack([ao, rough, np.zeros_like(ao), np.ones_like(ao)]).ravel())
    out = {}
    for k, im in (("base", ims["base"]), ("normal", ims["normal"]), ("orm", orm)):
        out[k] = f"{TEX}/{prefix}_{k}.png"; save(im, out[k])
    for k in ("rough", "ao"):
        bpy.data.images.remove(ims[k])
    return out


def game_material(name, files, double_sided=False):
    """Principled BSDF fed by the baked maps, with occlusion for the glTF exporter."""
    m, nt, bsdf = new_mat(name)
    def tex(path, data):
        n = nt.nodes.new("ShaderNodeTexImage"); n.image = bpy.data.images.load(path, check_existing=True)
        n.image.colorspace_settings.name = "Non-Color" if data else "sRGB"; return n
    b = tex(files["base"], False); L(nt, b.outputs["Color"], bsdf.inputs["Base Color"])
    nm = tex(files["normal"], True); nn = N(nt, "ShaderNodeNormalMap"); L(nt, nm.outputs["Color"], nn.inputs["Color"]); L(nt, nn.outputs[0], bsdf.inputs["Normal"])
    o = tex(files["orm"], True); s = N(nt, "ShaderNodeSeparateColor")
    L(nt, o.outputs["Color"], s.inputs[0]); L(nt, s.outputs[1], bsdf.inputs["Roughness"]); L(nt, s.outputs[2], bsdf.inputs["Metallic"])
    g = bpy.data.node_groups.get("glTF Material Output")
    if g is None:
        g = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
        g.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    gn = nt.nodes.new("ShaderNodeGroup"); gn.node_tree = g; L(nt, s.outputs[0], gn.inputs["Occlusion"])
    m.use_backface_culling = not double_sided
    return m


src = scale_material()
high.data.materials.clear(); high.data.materials.append(src)
recv = bpy.data.materials.new("dragon_receive"); recv.use_nodes = True
body.data.materials.clear(); body.data.materials.append(recv)
print("body maps:")
files = bake_set(body, recv, SIZE, "dragon_body", True)
body.data.materials.clear(); body.data.materials.append(game_material("dragon_body", files))
msrc = membrane_material()
mem.data.materials.clear(); mem.data.materials.append(msrc)
print("membrane maps:")
mfiles = bake_set(mem, msrc, MSIZE, "dragon_membrane", False)
mem.data.materials.clear(); mem.data.materials.append(game_material("dragon_membrane", mfiles, double_sided=True))
bpy.ops.wm.save_mainfile()
print("saved", bpy.data.filepath)
