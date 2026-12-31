# Stage 5 of the dragon: the clips, keyed as plain bone rotations at 30 frames per second, in place.
#   tools/blender/batch.py tools/blender/dragon_clips.py --blend art/dragon/dragon.blend
# Idle     stands with the wings folded upward, breathes, sways the tail slowly      (loop, 4 s)
# Walk     unhurried four-legged walk, feet planted (solved with IK, then baked)      (loop, 1.5 s, 1.64 m/s)
# Fly      wing beats: down-stroke, then an up-stroke with the wing half folded       (loop, 1.2 s)
# Hover    body raised, deep quick strong beats, legs reaching down: taking off and hovering (loop, 0.6 s)
# Flare    wings spread wide and cupped forward, body raised, legs reaching for the ground: braking to land (loop, 1 s)
# Sprint   hard, quick beats with a long sweep from front to back, legs tucked, neck stretched out (loop, 0.87 s)
# Glide    wings spread, small corrections                                            (loop, 2 s)
# Dive     wings swept back, legs tucked                                              (loop, 1 s)
# Breath   neck stretched forward: keys only the neck and head, so the game lays it over any other clip
# The jaw is kept shut in every clip and the head looks straight ahead: the game opens the mouth and turns the head
# itself, on top of the clip. Poses are written for the left side as rotations about armature axes as they are at
# rest (X: the dragon's left, Y: backward, Z: up), each in the bone's own frame; the right side is the mirror image.
# The folded wing is given as directions for its bones instead (FOLD), solved into rotations once.
import json
from math import cos, pi, radians, sin

FPS = 30
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
WALK_PERIOD = 1.5       # seconds a full stride takes
WALK_STRIDE = 1.6       # metres a foot travels on the ground per stride
WALK_DUTY = 0.65        # share of the cycle a foot is on the ground
WALK_LIFT = 0.28        # metres
MOUTH = json.load(open("art/dragon/skeleton.json"))["mouth_open_deg"]
SK = {b["name"]: b for b in json.load(open("art/dragon/skeleton.json"))["bones"]}
NECKS = sorted((n for n in SK if n.startswith("neck")), key=lambda n: int(n[4:]))
FINGERS = ["finger1a.L", "finger2a.L", "finger3a.L", "finger4a.L"]
# the folded wing, like a resting bat or dragon: upper arm up and back, forearm nearly upright so the wrist is the
# highest point, fingers hanging back and down along the body with the membrane between them
FOLD = [("wing_upper.L", (0.45, 0.55, 0.70)), ("wing_fore.L", (0.0, -0.2, 0.98)),
        ("finger1a.L", (0.10, 0.45, -0.89)), ("finger2a.L", (0.12, 0.55, -0.83)), ("finger3a.L", (0.14, 0.62, -0.77)), ("finger4a.L", (0.15, 0.60, -0.79)),
        ("finger1b.L", (0.08, 0.55, -0.83)), ("finger2b.L", (0.10, 0.62, -0.78)), ("finger3b.L", (0.12, 0.66, -0.74)), ("finger4b.L", (0.13, 0.62, -0.77))]

sc = bpy.context.scene
sc.render.fps = FPS
rig = bpy.data.objects["dragon_Rig"]
for o in sc.objects: o.select_set(False)
rig.select_set(True); bpy.context.view_layer.objects.active = rig
REST = {b.name: b.matrix_local.to_3x3() for b in rig.data.bones}
for a in list(bpy.data.actions):
    bpy.data.actions.remove(a)
bpy.ops.object.mode_set(mode="POSE")
if rig.animation_data:
    rig.animation_data.action = None


def rest_pose():
    for pb in rig.pose.bones:
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.location = (0, 0, 0)
    bpy.context.view_layer.update()


def solve_fold():
    """The local rotations that point the wing bones along FOLD, both sides."""
    rest_pose()
    out = {}

    def aim(name, d):
        pb = rig.pose.bones[name]
        bpy.context.view_layer.update()
        q = (pb.tail - pb.head).normalized().rotation_difference(Vector(d).normalized())
        m = pb.matrix.copy()
        r = (q.to_matrix() @ m.to_3x3()).to_4x4()
        r.translation = m.translation
        pb.matrix = r
        bpy.context.view_layer.update()
        out[name] = pb.rotation_quaternion.copy()

    for b, d in FOLD:
        aim(b, d)
        aim(b[:-2] + ".R", (-d[0], d[1], d[2]))
    rest_pose()
    return out


FOLD_Q = solve_fold()


def mirror(axis):
    return axis if isinstance(axis, str) else (axis[0], -axis[1], -axis[2])


def quat(bone, rots):
    """rots: [(axis, degrees), ...] applied in order, axes as at rest; ("fold", _) is the bone's folded rotation."""
    q = Quaternion()
    inv = REST[bone].inverted()
    for axis, deg in rots:
        if axis == "fold":
            q = FOLD_Q[bone] @ q
        else:
            q = Quaternion((inv @ Vector(axis)).normalized(), radians(deg)) @ q
    return q


def expand(spec):
    """Left-side bones (.L) get a mirrored .R twin."""
    out = {}
    for bone, rots in spec.items():
        out[bone] = rots
        if bone.endswith(".L"):
            out[bone[:-2] + ".R"] = [(mirror(a), d) for a, d in rots]
    return out


def merge(*specs):
    out = {}
    for s in specs:
        for b, r in s.items():
            out[b] = out.get(b, []) + r
    return out


def key(frame, spec, root=(0, 0, 0), root_rot=(), only=False):
    """Key every bone at `frame`: those in spec rotated, the others at rest (unless only)."""
    spec = expand(spec)
    if root_rot:
        spec["root"] = list(root_rot)
    for pb in rig.pose.bones:
        if pb.name.startswith("ik_"):
            continue
        if only and pb.name not in spec:
            continue
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = quat(pb.name, spec.get(pb.name, []))
        pb.keyframe_insert("rotation_quaternion", frame=frame)
    if not only:
        r = rig.pose.bones["root"]
        r.location = REST["root"].inverted() @ Vector(root)
        r.keyframe_insert("location", frame=frame)


def new_action(name, frames):
    a = bpy.data.actions.new(name); a.use_fake_user = True
    rig.animation_data_create(); rig.animation_data.action = a
    if a.slots and hasattr(rig.animation_data, "action_slot"):
        rig.animation_data.action_slot = a.slots[0]
    sc.frame_start, sc.frame_end = 0, frames
    return a


def wave(t, phase=0.0):
    return sin(2 * pi * (t - phase))


def neck(*bends, extra_head=0.0):
    """A neck pose from bends given at evenly spaced points (degrees about X), spread over all neck bones;
    the last value is the head's."""
    *along, head = bends
    n = len(NECKS)
    cum = [0.0]
    for b in along:
        cum.append(cum[-1] + b)

    def at(u):
        x = u * len(along)
        i = min(int(x), len(along) - 1)
        return cum[i] + (cum[i + 1] - cum[i]) * (x - i)
    out = {}
    for i, name in enumerate(NECKS):
        out[name] = [(X, at((i + 1) / n) - at(i / n))]
    out["head"] = [(X, head + extra_head)]
    return out


# ------------------------------------------------------------------------------------------------ poses

JAW_SHUT = {"jaw": [(X, -MOUTH)]}


def folded(breath=0.0):
    s = {"wing_upper.L": [("fold", 0), (Z, breath)], "wing_fore.L": [("fold", 0)]}
    for f in FINGERS:
        s[f] = [("fold", 0)]
        s[f.replace("a.L", "b.L")] = [("fold", 0)]
    return s


FLIGHT_NECK = (34, 26, 10, -20, -16)


def flight_body(t, neck_bends=FLIGHT_NECK, legs=1.0):
    s = neck(*neck_bends)
    s.update({"thigh.L": [(X, 62 * legs)], "shin.L": [(X, 25 * legs)], "foot.L": [(X, 40 * legs)], "toes.L": [(X, 20 * legs)],
              "upperarm.L": [(X, 35 * legs)], "forearm.L": [(X, -70 * legs)], "hand.L": [(X, -40 * legs)], "fingers.L": [(X, -25 * legs)]})
    for i in range(1, 11):
        s[f"tail{i}"] = [(X, 6 if i == 1 else 4 if i < 5 else 0), (Z, 3 * wave(t, i * 0.08))]
    return s


def tail_sway(t, amp=1.5, grow=0.35, lag=0.06):
    """A slow, heavy sway: small at the root, growing to the tip, the wave running down the tail."""
    return {f"tail{i}": [(Z, (amp + i * grow) * wave(t, i * lag))] for i in range(1, 11)}


def clip_idle():
    n = 120; new_action("Idle", n)
    for f in range(n + 1):
        t = f / n
        s = merge(folded(1.2 * wave(t)), JAW_SHUT, tail_sway(t, 1.2, 0.4, 0.05),
                  {"spine": [(X, 1.0 * wave(t))], "chest": [(X, -1.0 * wave(t))]},
                  neck(-2 * wave(t), 0, 1.5 * wave(t), 0, 0, 1.0 * wave(t, 0.25)))
        key(f, s, root=(0, 0, 0.012 * wave(t)))


def clip_fly():
    n = 36; new_action("Fly", n)
    for f in range(n + 1):
        t = f / n
        up = max(0.0, wave(t, 0.5))                   # 0 on the down-stroke, rises on the up-stroke
        # a paddle: forward and up at the top (t = 0), down and back through the power stroke, folded at the elbow
        # and wrist on the way back up
        s = {"wing_upper.L": [(Y, -42 * cos(2 * pi * t)), (Z, -14 * cos(2 * pi * t) + 2)],
             "wing_fore.L": [(Y, -14 * cos(2 * pi * (t - 0.08))), (Z, -32 * up)]}
        for i, fg in enumerate(FINGERS):
            s[fg] = [(Y, -10 * cos(2 * pi * (t - 0.15))), (Z, (22 + 4 * i) * up)]
            s[fg.replace("a.L", "b.L")] = [(Y, -6 * cos(2 * pi * (t - 0.22)))]
        nb = FLIGHT_NECK
        s = merge(s, flight_body(t, (nb[0] + 3 * cos(2 * pi * t), *nb[1:4], nb[4] - 3 * cos(2 * pi * t))), JAW_SHUT)
        key(f, s, root=(0, 0, -0.22 * cos(2 * pi * t)))


def clip_hover():
    """Deep, strong beats with the body raised, as when braking to land or lifting off: the wings sweep far forward
    on the down-stroke and fold high on the way up; the legs hang forward, reaching for the ground."""
    n = 18; new_action("Hover", n)
    for f in range(n + 1):
        t = f / n
        c = cos(2 * pi * t)
        up = max(0.0, wave(t, 0.5))
        s = {"wing_upper.L": [(Y, -55 * c), (Z, -28 * c - 6)],
             "wing_fore.L": [(Y, -18 * cos(2 * pi * (t - 0.08))), (Z, -45 * up)]}
        for i, fg in enumerate(FINGERS):
            s[fg] = [(Y, -14 * cos(2 * pi * (t - 0.15))), (Z, (28 + 5 * i) * up)]
            s[fg.replace("a.L", "b.L")] = [(Y, -8 * cos(2 * pi * (t - 0.22)))]
        # the body is pitched up 35°, so the neck bends forward to keep the head level
        s = merge(s, neck(48, 26, 6, -16, -22), JAW_SHUT,
                  {"thigh.L": [(X, -30)], "shin.L": [(X, 35)], "foot.L": [(X, -25)], "toes.L": [(X, 10)],
                   "upperarm.L": [(X, -20)], "forearm.L": [(X, -15)], "hand.L": [(X, -10)], "fingers.L": [(X, 15)]},
                  {f"tail{i}": [(X, -4 if i < 4 else -2), (Z, 2 * wave(t, i * 0.08))] for i in range(1, 11)})
        key(f, s, root=(0, 0, -0.35 * c), root_rot=[(X, -35)])


def clip_flare():
    """The wings held wide, raised a little and swept forward, the fingers curled down to cup the air; a slight
    quiver; the body pitched up 30° and the legs forward to meet the ground."""
    n = 30; new_action("Flare", n)
    for f in range(n + 1):
        t = f / n
        q = wave(t)
        s = {"wing_upper.L": [(Y, -14 + 1.5 * q), (Z, -22)], "wing_fore.L": [(Z, -8), (Y, -2 * wave(t, 0.1))]}
        for i, fg in enumerate(FINGERS):
            s[fg] = [(Y, 10 + 2 * i + 1.5 * wave(t, 0.15 + i * 0.05)), (Z, -4)]
            s[fg.replace("a.L", "b.L")] = [(Y, 8 + 1.0 * wave(t, 0.25))]
        s = merge(s, neck(42, 24, 6, -16, -20), JAW_SHUT,
                  {"thigh.L": [(X, -35)], "shin.L": [(X, 38)], "foot.L": [(X, -25)], "toes.L": [(X, 12)],
                   "upperarm.L": [(X, -28)], "forearm.L": [(X, -10)], "hand.L": [(X, -8)], "fingers.L": [(X, 15)]},
                  {f"tail{i}": [(X, -5 if i < 4 else -2), (Z, 1.5 * wave(t, i * 0.08))] for i in range(1, 11)})
        key(f, s, root=(0, 0, 0.05 * q), root_rot=[(X, -30)])


def clip_sprint():
    """Full acceleration: like Fly, quicker and harder, a long paddle stroke (forward and up at the top, driving down
    and back, the elbows and wrists folded on the way up); the head and neck stretched forward, the body level."""
    n = 26; new_action("Sprint", n)
    for f in range(n + 1):
        t = f / n
        up = max(0.0, wave(t, 0.5))
        s = {"wing_upper.L": [(Y, -48 * cos(2 * pi * t)), (Z, -30 * cos(2 * pi * t) + 4)],
             "wing_fore.L": [(Y, -16 * cos(2 * pi * (t - 0.08))), (Z, -40 * up)]}
        for i, fg in enumerate(FINGERS):
            s[fg] = [(Y, -12 * cos(2 * pi * (t - 0.15))), (Z, (26 + 4 * i) * up + 6)]
            s[fg.replace("a.L", "b.L")] = [(Y, -7 * cos(2 * pi * (t - 0.22)))]
        s = merge(s, flight_body(t, (12, 8, 3, -6, -6)), JAW_SHUT, {"thigh.L": [(X, 12)], "shin.L": [(X, 12)], "upperarm.L": [(X, 12)]})
        key(f, s, root=(0, 0, -0.28 * cos(2 * pi * t)))


def clip_glide():
    n = 60; new_action("Glide", n)
    for f in range(n + 1):
        t = f / n
        s = {"wing_upper.L": [(Y, -(6 + 2 * wave(t)))], "wing_fore.L": [(Y, -2 * wave(t, 0.1))]}
        for fg in FINGERS:
            s[fg] = [(Y, -3 * wave(t, 0.2))]
        s = merge(s, flight_body(t), JAW_SHUT)
        key(f, s, root=(0, 0, 0.05 * wave(t)))


def clip_dive():
    n = 30; new_action("Dive", n)
    for f in range(n + 1):
        t = f / n
        s = {"wing_upper.L": [(Y, -15 + 1.5 * wave(2 * t)), (Z, 45)], "wing_fore.L": [(Z, -60)]}
        for i, fg in enumerate(FINGERS):
            s[fg] = [(Z, 50 + 5 * i)]
        s = merge(s, flight_body(t, (40, 28, 12, -26, -14)), JAW_SHUT,
                  {"thigh.L": [(X, 10)], "shin.L": [(X, 10)], "upperarm.L": [(X, 10)]})
        key(f, s)


def clip_breath():
    n = 30; new_action("Breath", n)
    for f in range(n + 1):
        t = f / n
        s = neck(30, 20, 4, -18, -24)
        s["head"].append((Z, 1.5 * wave(3 * t)))
        key(f, s, only=True)


def clip_walk():
    """FK for the body, IK targets for the feet; the legs are then baked into plain rotations."""
    n = int(WALK_PERIOD * FPS)
    bpy.ops.object.mode_set(mode="EDIT")
    eb = rig.data.edit_bones
    legs = {"front": ("hand", FL_BALL), "hind": ("foot", HL_BALL)}
    for s, sx in (("L", 1), ("R", -1)):
        for kind, (end, ball) in legs.items():
            e = eb.new(f"ik_{kind}.{s}"); e.head = Vector((ball[0] * sx, ball[1], ball[2])); e.tail = e.head + Vector((0, 0, 0.3))
            e.parent = eb["root"]; e.use_deform = False
    bpy.ops.object.mode_set(mode="POSE")
    for s in "LR":
        for kind, (end, _) in legs.items():
            c = rig.pose.bones[f"{end}.{s}"].constraints.new("IK")
            c.target = rig; c.subtarget = f"ik_{kind}.{s}"; c.chain_count = 3; c.use_tail = True
    for b in rig.data.bones:
        if b.name.startswith("ik_"):
            REST[b.name] = b.matrix_local.to_3x3()
    new_action("Walk", n)
    phase = {"ik_hind.L": 0.0, "ik_front.L": 0.25, "ik_hind.R": 0.5, "ik_front.R": 0.75}
    for f in range(n + 1):
        t = f / n
        s = merge(folded(), JAW_SHUT, tail_sway(t, 1.5, 0.3, 0.07),
                  {"spine": [(Y, 2 * wave(t))], "chest": [(Y, -1.5 * wave(t))]},
                  neck(-1.5 * wave(t), 0, 2 * wave(t, 0.1), 0, 0, 1.5 * wave(2 * t)))
        key(f, s, root=(0, 0, 0.04 * cos(4 * pi * t)))
        for b, ph in phase.items():
            p = (t + ph) % 1.0
            if p < WALK_DUTY:                                   # on the ground, moving back
                y, z = -WALK_STRIDE / 2 + WALK_STRIDE * p / WALK_DUTY, 0.0
            else:                                               # lifted and carried forward
                q = (p - WALK_DUTY) / (1 - WALK_DUTY)
                y, z = WALK_STRIDE / 2 - WALK_STRIDE * (0.5 - 0.5 * cos(pi * q)), WALK_LIFT * sin(pi * q)
            pb = rig.pose.bones[b]
            pb.location = REST[b].inverted() @ Vector((0, y, z))
            pb.keyframe_insert("location", frame=f)
    # bake the legs, then the IK goes
    for pb in rig.pose.bones:
        on = any(pb.name.startswith(p) for p in ("thigh", "shin", "foot", "upperarm", "forearm", "hand"))
        if hasattr(pb, "select"):
            pb.select = on
        else:
            pb.bone.select = on
    bpy.ops.nla.bake(frame_start=0, frame_end=n, step=1, only_selected=True, visual_keying=True, clear_constraints=True,
                     use_current_action=True, bake_types={"POSE"}, channel_types={"ROTATION"})
    act = rig.animation_data.action
    from bpy_extras import anim_utils
    bag = anim_utils.action_get_channelbag_for_slot(act, rig.animation_data.action_slot)
    for fc in [fc for fc in bag.fcurves if '"ik_' in fc.data_path]:
        bag.fcurves.remove(fc)
    bpy.ops.object.mode_set(mode="EDIT")
    for e in [e for e in rig.data.edit_bones if e.name.startswith("ik_")]:
        rig.data.edit_bones.remove(e)
    bpy.ops.object.mode_set(mode="POSE")


FL_BALL, HL_BALL = SK["hand.L"]["tail"], SK["foot.L"]["tail"]
clip_walk()          # first: its IK is gone before the other clips are keyed
for c in (clip_idle, clip_fly, clip_hover, clip_flare, clip_sprint, clip_glide, clip_dive, clip_breath):
    c()
rig.animation_data.action = bpy.data.actions["Idle"]
if hasattr(rig.animation_data, "action_slot"):
    rig.animation_data.action_slot = bpy.data.actions["Idle"].slots[0]
bpy.ops.object.mode_set(mode="OBJECT")
print("clips:", [(a.name, tuple(int(x) for x in a.frame_range)) for a in bpy.data.actions])
bpy.ops.wm.save_mainfile()
print("saved", bpy.data.filepath)
