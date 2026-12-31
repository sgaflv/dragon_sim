#!/usr/bin/env python3
"""Independent structural validation of a character GLB (no Blender needed).

Checks: GLB container, self-contained buffers/images, triangle count, bounds (Y-up, metres), materials
and texture colour roles, skins (single root joint, <= 4 influences, normalised weights, valid joint
indices), animations (names, durations, loop seam), and reports everything as JSON.
Usage: python3 tools/validate_glb.py assets/models/NAME/NAME.glb [--json report.json]
Exit code 1 if any hard check fails."""
import json, struct, sys
import numpy as np

CT = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
NC = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def load(path):
    b = open(path, "rb").read()
    magic, ver, length = struct.unpack_from("<4sII", b, 0)
    assert magic == b"glTF" and ver == 2 and length == len(b), "bad GLB header"
    off, js, bin_ = 12, None, None
    while off < len(b):
        clen, ctype = struct.unpack_from("<I4s", b, off)
        chunk = b[off + 8: off + 8 + clen]
        if ctype == b"JSON": js = json.loads(chunk)
        elif ctype == b"BIN\x00": bin_ = chunk
        off += 8 + clen
    return js, bin_, len(b)


def accessor(js, bin_, i):
    a = js["accessors"][i]; bv = js["bufferViews"][a["bufferView"]]
    dt = np.dtype(CT[a["componentType"]]); n = NC[a["type"]]
    start = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
    stride = bv.get("byteStride", dt.itemsize * n)
    if stride == dt.itemsize * n:
        arr = np.frombuffer(bin_, dt, a["count"] * n, start).reshape(a["count"], n)
    else:
        raw = np.frombuffer(bin_, np.uint8, stride * (a["count"] - 1) + dt.itemsize * n, start)
        arr = np.stack([np.frombuffer(raw[k * stride: k * stride + dt.itemsize * n].tobytes(), dt) for k in range(a["count"])])
    if a.get("normalized"):
        arr = arr.astype(np.float32) / np.iinfo(dt).max
    return arr


def main(path, out=None):
    js, bin_, size = load(path)
    errs, warn, rep = [], [], {"file": path, "bytes": size}
    # self-contained
    for buf in js.get("buffers", []):
        if "uri" in buf: errs.append("external buffer " + buf["uri"])
    imgs = []
    for im in js.get("images", []):
        if "uri" in im: errs.append("external image " + im["uri"])
        bv = js["bufferViews"][im["bufferView"]]
        data = bin_[bv.get("byteOffset", 0): bv.get("byteOffset", 0) + bv["byteLength"]]
        w = h = None
        if data[:8] == b"\x89PNG\r\n\x1a\n": w, h = struct.unpack(">II", data[16:24])
        imgs.append({"name": im.get("name"), "mime": im.get("mimeType"), "size": [w, h], "kB": bv["byteLength"] // 1024})
    rep["images"] = imgs
    # colour roles: which textures are used as baseColor (sRGB) vs data (linear)
    roles = {}
    for m in js.get("materials", []):
        pbr = m.get("pbrMetallicRoughness", {})
        for key, tex in (("baseColor", pbr.get("baseColorTexture")), ("metallicRoughness", pbr.get("metallicRoughnessTexture")),
                         ("normal", m.get("normalTexture")), ("occlusion", m.get("occlusionTexture"))):
            if tex is not None:
                src = js["textures"][tex["index"]]["source"]
                roles.setdefault(src, set()).add(key)
    for src, r in roles.items():
        if "baseColor" in r and len(r) > 1: errs.append(f"image {src} used as colour and data")
    rep["materials"] = [{"name": m.get("name"),
                         "maps": [k for k in ("baseColorTexture", "metallicRoughnessTexture") if k in m.get("pbrMetallicRoughness", {})]
                                 + [k for k in ("normalTexture", "occlusionTexture", "emissiveTexture") if k in m],
                         "metallic": m.get("pbrMetallicRoughness", {}).get("metallicFactor", 1.0),
                         "roughness": m.get("pbrMetallicRoughness", {}).get("roughnessFactor", 1.0),
                         "doubleSided": m.get("doubleSided", False), "alphaMode": m.get("alphaMode", "OPAQUE")}
                        for m in js.get("materials", [])]
    # meshes
    tris, lo, hi, meshes = 0, np.full(3, 1e9), np.full(3, -1e9), []
    for mi, me in enumerate(js["meshes"]):
        mt = 0
        for p in me["primitives"]:
            if p.get("mode", 4) != 4: errs.append(f"mesh {me.get('name')} non-triangle primitive")
            pos = accessor(js, bin_, p["attributes"]["POSITION"])
            n = js["accessors"][p["indices"]]["count"] // 3 if "indices" in p else len(pos) // 3
            mt += n
            lo = np.minimum(lo, pos.min(0)); hi = np.maximum(hi, pos.max(0))
            at = p["attributes"]
            if "JOINTS_1" in at: errs.append(f"mesh {me.get('name')} has >4 influences (JOINTS_1)")
            for need in ("NORMAL", "TEXCOORD_0"):
                if need not in at: errs.append(f"mesh {me.get('name')} missing {need}")
            if "TANGENT" not in at: warn.append(f"mesh {me.get('name')} has no TANGENT")
            if "WEIGHTS_0" in at:
                wts = accessor(js, bin_, at["WEIGHTS_0"]).astype(np.float64)
                s = wts.sum(1)
                if np.abs(s - 1).max() > 0.01: errs.append(f"mesh {me.get('name')} weights not normalised (max dev {np.abs(s-1).max():.3f})")
                jts = accessor(js, bin_, at["JOINTS_0"])
                rep.setdefault("max_joint_index", 0); rep["max_joint_index"] = max(rep["max_joint_index"], int(jts.max()))
                infl = (wts > 1e-4).sum(1)
                rep.setdefault("influences_histogram", {})
                for k, c in zip(*np.unique(infl, return_counts=True)):
                    rep["influences_histogram"][int(k)] = rep["influences_histogram"].get(int(k), 0) + int(c)
            if "material" not in p: errs.append(f"mesh {me.get('name')} primitive without material")
        meshes.append({"name": me.get("name"), "tris": int(mt), "primitives": len(me["primitives"])})
        tris += mt
    rep["meshes"] = meshes; rep["triangles"] = int(tris)
    rep["bounds_min"] = lo.round(3).tolist(); rep["bounds_max"] = hi.round(3).tolist()
    rep["height_y"] = round(float(hi[1] - lo[1]), 3)
    # skins
    nodes = js["nodes"]
    parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}
    skins = []
    for sk in js.get("skins", []):
        joints = sk["joints"]; js_set = set(joints)
        roots = [j for j in joints if parent.get(j) not in js_set]
        skins.append({"joints": len(joints), "root_joints": [nodes[j].get("name") for j in roots]})
        if len(roots) != 1: errs.append(f"skin has {len(roots)} root joints")
        if rep.get("max_joint_index", 0) >= len(joints): errs.append("JOINTS_0 index out of range")
    rep["skins"] = skins
    scene_roots = js["scenes"][js.get("scene", 0)]["nodes"]
    rep["scene_root_nodes"] = [nodes[i].get("name") for i in scene_roots]
    # animations
    anims = []
    for an in js.get("animations", []):
        t0, t1, seam = 1e9, -1e9, 0.0
        for ch in an["channels"]:
            smp = an["samplers"][ch["sampler"]]
            t = accessor(js, bin_, smp["input"])[:, 0]; v = accessor(js, bin_, smp["output"]).astype(np.float64)
            t0, t1 = min(t0, t.min()), max(t1, t.max())
            if smp.get("interpolation", "LINEAR") == "CUBICSPLINE": v = v.reshape(len(t), 3, -1)[:, 1]
            if len(v) > 1:
                d = v[-1] - v[0]
                if ch["target"]["path"] == "rotation" and np.dot(v[-1], v[0]) < 0: d = v[-1] + v[0]
                seam = max(seam, float(np.abs(d).max()))
        anims.append({"name": an.get("name"), "channels": len(an["channels"]), "start": round(float(t0), 4),
                      "duration_s": round(float(t1 - t0), 4), "loop_seam_max_delta": round(seam, 6)})
    rep["animations"] = anims
    if not any((a["name"] or "").lower().startswith("idle") for a in anims): errs.append("no idle animation")
    rep["extensions_used"] = js.get("extensionsUsed", []); rep["extensions_required"] = js.get("extensionsRequired", [])
    rep["errors"] = errs; rep["warnings"] = warn
    s = json.dumps(rep, indent=1)
    print(s)
    if out: open(out, "w").write(s)
    return 1 if errs else 0


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--json") + 1] if "--json" in sys.argv else None
    sys.exit(main(sys.argv[1], out))
