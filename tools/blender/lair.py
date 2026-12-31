# Builds the dragon's lair and exports it to assets/models/town/lair.glb.
#   tools/blender/batch.py tools/blender/lair.py            (in a background Blender)
# One mesh, a material for each part (src/lair.rs shows them as they are earned): 0 the cave, 1 a heap of gold (about its
# own origin, to be scaled), 2..7 the furniture: rug and beds, table and chairs, braziers, shelves, banners, a dais with a
# throne. The mouth of the cave looks along -Y (+Z in the game); the floor is at Z 0, level. Colours are in the vertices.
# LAIR_SHEET=file.png in the environment renders it.
import bpy, math, os, random
from mathutils import Vector, Matrix, noise

R, H, WALL = 17.0, 13.0, 3.6            # inside: radius and height; the rock's thickness (m)
rnd = random.Random(5)
V, F, C, M = [], [], [], []
mat = 0
def lin(c): return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)
def mix(a, b, t): return tuple(x + (y - x) * t for x, y in zip(a, b))
def face(pts, col):
    b = len(V); V.extend(tuple(p) for p in pts); F.append(tuple(range(b, b + len(pts)))); C.append((*lin(col), 1)); M.append(mat)
def box(at, size, col, turn=0.0, tint=0.06):
    rot = Matrix.Rotation(turn, 3, "Z"); c = Vector(at)
    q = [c + rot @ Vector((x * size[0] / 2, y * size[1] / 2, z * size[2] / 2)) for z in (-1, 1) for y in (-1, 1) for x in (-1, 1)]
    for f in ((0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)):
        face([q[i] for i in f], mix(col, (0, 0, 0), tint * rnd.random() * 2))
def turned(at, line, col, n=10):
    """A turned shape: (height, radius) up from `at`."""
    c = Vector(at)
    p = lambda i, j: c + Vector((line[i][1] * math.cos(math.tau * j / n), line[i][1] * math.sin(math.tau * j / n), line[i][0]))
    for i in range(len(line) - 1):
        for j in range(n): face([p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], col(i, j) if callable(col) else col)
def boulder(at, size, seed, n=9):
    c = Vector(at)
    def p(i, j):
        a, b = math.pi * i / 6, math.tau * (j % n) / n
        d = Vector((math.sin(a) * math.cos(b), math.sin(a) * math.sin(b), -math.cos(a)))
        return c + Vector([x * s for x, s in zip(d * (1 + 0.45 * noise.noise(d * 1.4 + Vector((seed, 0, 0)))), size)])
    for i in range(6):
        for j in range(n): face([p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], stone(p(i, j), 0))

def stone(p, inside):
    n = noise.noise(Vector(p) * 0.35) * 0.5 + noise.noise(Vector(p) * 1.7) * 0.3
    c = mix((0.36, 0.34, 0.33), (0.52, 0.48, 0.44), 0.5 + n)
    if not inside and p[2] > 9.5: c = mix(c, (0.26, 0.36, 0.17), 0.55)          # moss on the crown
    return mix(c, (0.16, 0.13, 0.14), 0.35) if inside else c

# ------------------------------------------------------------------------------------------------ 0 the cave
N, K = 72, 18
def point(i, j, out):
    """Up the wall i, round it j; j 0 is the middle of the mouth."""
    a = -math.pi / 2 + math.tau * (j % N) / N; e = math.pi / 2 * i / K
    d = Vector((math.cos(e) ** 0.75 * math.cos(a), math.cos(e) ** 0.75 * math.sin(a), 0)) if i < K else Vector((0, 0, 0))
    r, h = (R + WALL, H + WALL) if out else (R, H)
    p = Vector((d.x * r, d.y * r, math.sin(e) * h))
    rough = noise.noise(p * 0.16 + Vector((0, 0, 9 * out))) * (2.6 if out else 1.3) + noise.noise(p * 0.55) * (1.0 if out else 0.45)
    away = Vector((d.x, d.y, 0.35 if i else 0.0))
    p += away * rough * (1 if out else 0.8)
    if out: p.z += 2.2 * max(0, noise.noise(Vector((p.x * 0.13, p.y * 0.13, 4)))) * (i / K); p.z -= 2.0 * (i == 0)
    if i == 0 and not out: p.z = -0.4
    return p
def open_(i, j):
    """The mouth: a wide arch."""
    a = math.tau * min(j + 0.5, N - j - 0.5) / N; z = math.sin(math.pi / 2 * (i + 0.5) / K) * H
    return a < 0.92 and z < 9.6 * math.sqrt(max(0, 1 - (a / 0.95) ** 2.6))
solid = {(i, j) for i in range(K) for j in range(N) if not open_(i, j)}
for i, j in solid:
    q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
    face([point(a, b, 1) for a, b in q], stone(point(i, j, 1), 0))
    face([point(a, b, 0) for a, b in reversed(q)], stone(point(i, j, 0), 1))
    for (a, b), side in zip(((i - 1, j), (i, (j + 1) % N), (i + 1, j), (i, (j - 1) % N)), ((0, 1), (1, 2), (2, 3), (3, 0))):
        if (a, b) not in solid and 0 <= a < K:                                     # the arch's edge
            s, t = q[side[0]], q[side[1]]
            face([point(*s, 0), point(*t, 0), point(*t, 1), point(*s, 1)], stone(point(*s, 1), 0))
# teeth of stone at the mouth and under the roof, boulders outside
for k in range(26):
    a = rnd.uniform(0, math.tau); r = rnd.uniform(3, 11); z = H * math.sqrt(max(0, 1 - (r / R) ** 2)) + 0.6; h = rnd.uniform(1.0, 2.8)
    turned((r * math.cos(a), r * math.sin(a), z - h), [(0, 0.02), (h * 0.5, 0.18), (h, 0.55)], lambda i, j: stone((a, r, j * 0.4), 1), 7)
for k in range(22):
    a = -math.pi / 2 + rnd.choice((-1, 1)) * rnd.uniform(1.0, 3.0); s = rnd.uniform(1.0, 2.8); r = R + WALL + rnd.uniform(-0.5, 2.5)
    boulder((r * math.cos(a), r * math.sin(a), s * 0.2), (s, s * rnd.uniform(0.7, 1.1), s * 0.85), k * 3.7)
# the floor: worn stone, a little sand
P = 18
floor = lambda i, j: Vector(((R + 1.5) * i / P * math.cos(math.tau * j / 40), (R + 1.5) * i / P * math.sin(math.tau * j / 40), 0.03 + 0.025 * noise.noise(Vector((i * 0.9, j * 0.7, 2)))))
for i in range(P):
    for j in range(40): face([floor(i, j), floor(i + 1, j), floor(i + 1, j + 1), floor(i, j + 1)] if i else [floor(0, 0), floor(1, j), floor(1, j + 1)], mix((0.40, 0.36, 0.31), (0.29, 0.26, 0.24), 0.5 + noise.noise(floor(i, j) * 0.5)))

# ------------------------------------------------------------------------------------------------ 1 gold, about its origin: radius 3, height 1.5
mat = 1
GOLD = (0.93, 0.70, 0.20)
heap = lambda i, j: Vector((3 * i / 9 * math.cos(math.tau * j / 30), 3 * i / 9 * math.sin(math.tau * j / 30), 1.5 * math.cos(math.pi / 2 * i / 9) ** 1.3 + (0.10 * noise.noise(Vector((i * 1.3, (j % 30) * 0.9, 1))) if 0 < i < 9 else 0)))
for i in range(9):
    for j in range(30): face([heap(i, j), heap(i + 1, j), heap(i + 1, j + 1), heap(i, j + 1)] if i else [heap(0, 0), heap(1, j), heap(1, j + 1)], mix(GOLD, (0.60, 0.36, 0.08), rnd.random() * 0.7))
for k in range(170):                                                              # coins
    a, r = rnd.uniform(0, math.tau), 3.4 * math.sqrt(rnd.random()); z = 1.5 * math.cos(math.pi / 2 * min(1, r / 3)) ** 1.3
    c = Vector((r * math.cos(a), r * math.sin(a), z + 0.04)); t = Matrix.Rotation(rnd.uniform(-0.7, 0.7), 3, "X") @ Matrix.Rotation(rnd.uniform(-0.7, 0.7), 3, "Y")
    face([c + t @ Vector((0.13 * math.cos(math.tau * q / 7), 0.13 * math.sin(math.tau * q / 7), 0)) for q in range(7)], mix(GOLD, (1, 0.93, 0.6), rnd.random()))
for x, y, z, c in ((0.9, -1.3, 1.05, (0.75, 0.08, 0.12)), (-1.2, -0.9, 0.95, (0.10, 0.45, 0.75)), (0.2, -1.9, 0.75, (0.10, 0.60, 0.30))):   # gems and a cup
    turned((x, y, z), [(0, 0.02), (0.13, 0.15), (0.20, 0.13), (0.24, 0.02)], c, 7)
turned((-0.4, -0.7, 1.30), [(0, 0.14), (0.04, 0.13), (0.06, 0.03), (0.20, 0.03), (0.26, 0.12), (0.45, 0.17), (0.45, 0.14), (0.3, 0.08)], GOLD, 12)

# ------------------------------------------------------------------------------------------------ the furniture, along the walls
WOOD, DARK = (0.42, 0.26, 0.14), (0.27, 0.16, 0.09)
place = lambda deg, r: (r * math.cos(math.radians(deg)), r * math.sin(math.radians(deg)))        # 90 is the back
def bed(deg, r, cloth):
    x, y = place(deg, r); t = math.radians(deg) - math.pi / 2; rot = Matrix.Rotation(t, 3, "Z"); at = lambda a, b, c: Vector((x, y, 0)) + rot @ Vector((a, b, c))
    box(at(0, 0, 0.28), (1.3, 2.2, 0.32), WOOD, t); box(at(0, 0, 0.52), (1.2, 2.1, 0.20), (0.90, 0.86, 0.78), t); box(at(0, -0.35, 0.60), (1.28, 1.45, 0.14), cloth, t)
    box(at(0, 0.80, 0.68), (0.9, 0.40, 0.16), (0.96, 0.94, 0.90), t); box(at(0, 1.12, 0.65), (1.4, 0.10, 1.3), DARK, t); box(at(0, -1.12, 0.40), (1.4, 0.10, 0.8), DARK, t)
mat = 2
for i in range(7):                                                                # a round rug before the hoard
    for j in range(36):
        p = lambda a, b: Vector((3.4 * a / 7 * math.cos(math.tau * b / 36) - 9.2, 3.4 * a / 7 * math.sin(math.tau * b / 36) + 1.0, 0.09))
        face([p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)] if i else [p(0, 0), p(1, j), p(1, j + 1)], ((0.55, 0.10, 0.12), (0.82, 0.62, 0.26), (0.18, 0.14, 0.32))[(i + (j // 3) % 2) % 3])
bed(158, 13.6, (0.55, 0.14, 0.20)); bed(140, 13.8, (0.18, 0.30, 0.52)); bed(196, 13.4, (0.24, 0.42, 0.24))
mat = 3
tx, ty = -9.2, 1.0
turned((tx, ty, 0), [(0, 0.45), (0.08, 0.40), (0.14, 0.12), (0.70, 0.12), (0.76, 0.95), (0.84, 0.97), (0.84, 0.0)], WOOD, 16)
for k in range(4):
    a = math.tau * k / 4 + 0.5; cx, cy = tx + 1.55 * math.cos(a), ty + 1.55 * math.sin(a)
    box((cx, cy, 0.46), (0.5, 0.5, 0.07), WOOD, a); box((cx + 0.24 * math.cos(a), cy + 0.24 * math.sin(a), 0.85), (0.06, 0.5, 0.8), DARK, a)
    for sx, sy in ((1, 1), (1, -1), (-1, 1), (-1, -1)): v = Matrix.Rotation(a, 3, "Z") @ Vector((0.2 * sx, 0.2 * sy, 0.22)); box((cx + v.x, cy + v.y, 0.22), (0.06, 0.06, 0.44), DARK, a)
turned((tx + 0.3, ty, 0.84), [(0, 0.10), (0.22, 0.07), (0.30, 0.05)], (0.62, 0.30, 0.18), 10); turned((tx - 0.35, ty + 0.2, 0.84), [(0, 0.10), (0.06, 0.24), (0.07, 0.20)], (0.82, 0.70, 0.40), 12)
mat = 4
for deg, r in ((-38, 14.2), (-142, 14.2), (62, 13.2), (118, 13.2)):                    # braziers
    x, y = place(deg, r)
    turned((x, y, 0), [(0, 0.40), (0.08, 0.36), (0.12, 0.09), (1.30, 0.07), (1.38, 0.30), (1.62, 0.48), (1.62, 0.40), (1.5, 0.2)], (0.17, 0.16, 0.17), 10)
    for s, c in ((0.36, (1.0, 0.36, 0.05)), (0.22, (1.0, 0.78, 0.25))): turned((x, y, 1.52), [(0, s), (0.3, s * 1.05), (0.7, s * 0.6), (1.1, 0.02)], c, 8)
mat = 5
for deg in (28, 12):                                                             # shelves with books and jars
    x, y = place(deg, 14.0); t = math.radians(deg) - math.pi / 2; rot = Matrix.Rotation(t, 3, "Z"); at = lambda a, b, c: Vector((x, y, 0)) + rot @ Vector((a, b, c))
    for s in (-1, 1): box(at(1.3 * s, 0, 1.25), (0.1, 0.5, 2.5), DARK, t)
    box(at(0, 0.24, 1.25), (2.6, 0.05, 2.5), WOOD, t)
    for q in range(5):
        box(at(0, 0, 0.12 + 0.58 * q), (2.6, 0.5, 0.06), WOOD, t); a = -1.18
        while a < 1.1 and q < 4:
            w = rnd.uniform(0.06, 0.13); h = rnd.uniform(0.28, 0.44)
            if rnd.random() < 0.85: box(at(a + w / 2, -0.03, 0.15 + 0.58 * q + h / 2), (w * 0.92, 0.32, h), rnd.choice(((0.45, 0.12, 0.12), (0.14, 0.26, 0.42), (0.18, 0.36, 0.20), (0.50, 0.38, 0.18), (0.33, 0.18, 0.36))), t)
            a += w
mat = 6
for deg, c in ((75, (0.60, 0.10, 0.12)), (105, (0.60, 0.10, 0.12)), (45, (0.16, 0.24, 0.48)), (172, (0.16, 0.24, 0.48)), (0, (0.16, 0.38, 0.24))):    # banners
    x, y = place(deg, 14.6); t = math.radians(deg) - math.pi / 2; rot = Matrix.Rotation(t, 3, "Z"); at = lambda a, b, d: Vector((x, y, 0)) + rot @ Vector((a, b, d))
    box(at(0, 0, 6.6), (2.2, 0.12, 0.12), DARK, t)
    q = lambda a, i: at(a, -0.12 - 0.10 * math.sin(i * 0.9 + a), 6.5 - 0.5 * i)
    for i in range(7):
        for k in range(6): a, b = -0.9 + 0.3 * k, -0.6 + 0.3 * k; face([q(a, i + 1), q(b, i + 1), q(b, i), q(a, i)], (0.90, 0.70, 0.26) if k in (0, 5) or (i in (2, 3) and k in (2, 3)) else c)
mat = 7
tx, ty = 9.6, 5.6; t = math.radians(30) - math.pi / 2                                # the dais and its throne
for k in range(3): turned((tx, ty, 0), [(0, 2.5 - 0.45 * k), (0.2 + 0.2 * k, 2.5 - 0.45 * k), (0.2 + 0.2 * k, 0)], mix((0.50, 0.46, 0.44), (0.62, 0.58, 0.54), 0.4 * k), 24)
rot = Matrix.Rotation(t, 3, "Z"); at = lambda a, b, c: Vector((tx, ty, 0.6)) + rot @ Vector((a, b, c))
box(at(0, 0, 0.28), (0.95, 0.85, 0.56), GOLD, t); box(at(0, -0.02, 0.60), (0.85, 0.80, 0.12), (0.60, 0.08, 0.12), t); box(at(0, 0.42, 1.15), (0.95, 0.14, 1.9), GOLD, t); box(at(0, 0.33, 1.15), (0.70, 0.06, 1.3), (0.60, 0.08, 0.12), t)
for s in (-1, 1): box(at(0.46 * s, -0.02, 0.85), (0.12, 0.80, 0.12), GOLD, t); turned(at(0.42 * s, 0.42, 2.1), [(0, 0.10), (0.12, 0.13), (0.45, 0.01)], GOLD, 8)

# ------------------------------------------------------------------------------------------------ out with it
for o in list(bpy.data.objects): bpy.data.objects.remove(o)
me = bpy.data.meshes.new("lair"); me.from_pydata(V, [], F)
for i in range(8):
    m = bpy.data.materials.new(f"Lair{i}"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear()
    out, bsdf, col = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeBsdfPrincipled"), nt.nodes.new("ShaderNodeVertexColor")
    col.layer_name = "Col"; bsdf.inputs["Roughness"].default_value = 0.85
    nt.links.new(col.outputs["Color"], bsdf.inputs["Base Color"]); nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"]); me.materials.append(m)
me.polygons.foreach_set("material_index", M)
layer = me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER"); layer.data.foreach_set("color", [x for f, c in zip(F, C) for _ in f for x in c])
o = bpy.data.objects.new("lair", me); bpy.context.scene.collection.objects.link(o); o.select_set(True); bpy.context.view_layer.objects.active = o
bpy.ops.export_scene.gltf(filepath=os.path.abspath("assets/models/town/lair.glb"), use_selection=True, export_format="GLB", export_yup=True, export_vertex_color="MATERIAL", export_tangents=False, export_skins=False, export_animations=False, export_extras=False)
print("lair", sum(len(f) - 2 for f in F), "triangles")
sheet = os.environ.get("LAIR_SHEET")
if sheet:
    for v, m in ((v, m) for f, m in zip(F, M) if m == 1 for v in f): me.vertices[v].co.y += 10.5
    s = bpy.context.scene
    for at, power in (((0, 2, 9), 3500), ((0, -14, 10), 2500)): l = bpy.data.objects.new("l", bpy.data.lights.new("l", "POINT")); l.data.energy = power; l.data.shadow_soft_size = 2; l.location = at; s.collection.objects.link(l)
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); sun.data.energy = 3; sun.rotation_euler = (0.9, 0.3, 0.3); s.collection.objects.link(sun)
    s.world = bpy.data.worlds.new("w"); s.world.use_nodes = True; s.world.node_tree.nodes["Background"].inputs[0].default_value = (0.4, 0.5, 0.62, 1)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); s.collection.objects.link(cam); s.camera = cam
    s.render.engine = "CYCLES"; s.cycles.samples = 16; s.cycles.use_denoising = False; s.view_settings.view_transform = "Standard"; s.render.resolution_x, s.render.resolution_y = 1000, 620
    for tag, at, to, lens in (("", (10, -48, 16), (0, 0, 5), 32), ("_in", (0, -12, 6.5), (0, 8, 2.2), 17)):
        cam.location = at; cam.data.lens = lens; cam.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler(); s.render.filepath = sheet.replace(".png", tag + ".png"); bpy.ops.render.render(write_still=True)
