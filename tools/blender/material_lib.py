# Node helpers for procedural bake-source materials; prepend with: tools/blender/run.py script.py --lib tools/blender/material_lib.py
def new_mat(name):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs[0], out.inputs[0])
    bsdf.inputs["Emission Strength"].default_value = 0.0
    return m, nt, bsdf

def N(nt, kind, **props):
    n = nt.nodes.new(kind)
    for k, val in props.items():
        if k in n.inputs:
            n.inputs[k].default_value = val
        else:
            setattr(n, k, val)
    return n

def L(nt, a, b):
    nt.links.new(a, b)

def coords(nt, scale=(1, 1, 1), absx=False):
    tc = N(nt, "ShaderNodeTexCoord")
    vec = tc.outputs["Object"]
    if absx:   # mirror-symmetric patterns
        sep = N(nt, "ShaderNodeSeparateXYZ"); L(nt, vec, sep.inputs[0])
        ab = N(nt, "ShaderNodeMath", operation="ABSOLUTE"); L(nt, sep.outputs[0], ab.inputs[0])
        com = N(nt, "ShaderNodeCombineXYZ"); L(nt, ab.outputs[0], com.inputs[0]); L(nt, sep.outputs[1], com.inputs[1]); L(nt, sep.outputs[2], com.inputs[2])
        vec = com.outputs[0]
    if scale != (1, 1, 1):
        mp = N(nt, "ShaderNodeMapping"); mp.inputs["Scale"].default_value = scale; L(nt, vec, mp.inputs[0]); vec = mp.outputs[0]
    return vec

def noise(nt, vec, scale, detail=6.0, rough=0.55, dist=0.0):
    n = N(nt, "ShaderNodeTexNoise", noise_dimensions="3D")
    n.inputs["Scale"].default_value = scale; n.inputs["Detail"].default_value = detail
    n.inputs["Roughness"].default_value = rough; n.inputs["Distortion"].default_value = dist
    L(nt, vec, n.inputs["Vector"]); return n.outputs["Fac"]

def ramp(nt, fac, stops):
    r = N(nt, "ShaderNodeValToRGB")
    els = r.color_ramp.elements
    while len(els) > len(stops): els.remove(els[-1])
    while len(els) < len(stops): els.new(0.5)
    for e, (p, c) in zip(els, stops):
        e.position = p; e.color = (*c, 1) if len(c) == 3 else c
    L(nt, fac, r.inputs[0]); return r.outputs[0]

def mix(nt, fac, a, b, blend="MIX"):
    m = N(nt, "ShaderNodeMix", data_type="RGBA", blend_type=blend)
    if isinstance(fac, float): m.inputs[0].default_value = fac
    else: L(nt, fac, m.inputs[0])
    for i, x in ((6, a), (7, b)):
        if isinstance(x, tuple): m.inputs[i].default_value = (*x, 1)
        else: L(nt, x, m.inputs[i])
    return m.outputs[2]

def math(nt, op, a, b=None, clamp=False):
    m = N(nt, "ShaderNodeMath", operation=op, use_clamp=clamp)
    for i, x in ((0, a), (1, b)):
        if x is None: continue
        if isinstance(x, (int, float)): m.inputs[i].default_value = x
        else: L(nt, x, m.inputs[i])
    return m.outputs[0]

def maprange(nt, x, a, b, c=0.0, d=1.0, smooth=True):
    m = N(nt, "ShaderNodeMapRange", interpolation_type="SMOOTHSTEP" if smooth else "LINEAR")
    L(nt, x, m.inputs[0]); m.inputs[1].default_value = a; m.inputs[2].default_value = b
    m.inputs[3].default_value = c; m.inputs[4].default_value = d; return m.outputs[0]

def dist_to(nt, p, absx=True):
    vec = coords(nt, absx=absx)
    vm = N(nt, "ShaderNodeVectorMath", operation="DISTANCE"); L(nt, vec, vm.inputs[0]); vm.inputs[1].default_value = p
    return vm.outputs["Value"]

def zcoord(nt):
    sep = N(nt, "ShaderNodeSeparateXYZ"); L(nt, coords(nt), sep.inputs[0]); return sep.outputs[2]

def bump(nt, bsdf, height, strength, distance):
    b = N(nt, "ShaderNodeBump"); b.inputs["Strength"].default_value = strength; b.inputs["Distance"].default_value = distance
    L(nt, height, b.inputs["Height"]); L(nt, b.outputs[0], bsdf.inputs["Normal"]); return b

def metallic(nt, bsdf, value_socket_or_float):
    if isinstance(value_socket_or_float, float):
        bsdf.inputs["Metallic"].default_value = value_socket_or_float
        bsdf.inputs["Emission Color"].default_value = (value_socket_or_float,) * 3 + (1,)
    else:
        L(nt, value_socket_or_float, bsdf.inputs["Metallic"]); L(nt, value_socket_or_float, bsdf.inputs["Emission Color"])

def setmat(m, *objs):
    for n in objs: d = bpy.data.objects[n].data; d.materials.clear(); d.materials.append(m)
def geo_point(nt, a, b): return maprange(nt, N(nt, "ShaderNodeNewGeometry").outputs["Pointiness"], a, b)
def sepxyz(nt, vec): s = N(nt, "ShaderNodeSeparateXYZ"); L(nt, vec, s.inputs[0]); return s.outputs
def voro(nt, vec, scale, feature="F1", rnd=1.0):
    n = N(nt, "ShaderNodeTexVoronoi", feature=feature); n.inputs["Scale"].default_value = scale; n.inputs["Randomness"].default_value = rnd
    L(nt, vec, n.inputs["Vector"]); return n.outputs["Distance"]
M_ = lambda nt, a, b: math(nt, "MULTIPLY", a, b)
