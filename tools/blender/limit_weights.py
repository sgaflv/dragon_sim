# Keep the 4 strongest bone influences per vertex and normalise (glTF / engine convention). Run via MCP exec.
res = {}
for ob in [o for o in bpy.data.collections["Game"].objects if o.type == "MESH"]:
    names = {g.index: g.name for g in ob.vertex_groups}
    removed = 0; maxinf = 0
    for v in ob.data.vertices:
        ws = sorted(((g.weight, g.group) for g in v.groups if g.weight > 1e-4), reverse=True)
        keep, drop = ws[:4], ws[4:]
        for _, gi in drop:
            ob.vertex_groups[names[gi]].remove([v.index]); removed += 1
        for _, gi in [(w, g.group) for g in v.groups for w in [g.weight] if w <= 1e-4]:
            ob.vertex_groups[names[gi]].remove([v.index])
        s = sum(w for w, _ in keep)
        for w, gi in keep:
            ob.vertex_groups[names[gi]].add([v.index], w / s, "REPLACE")
        maxinf = max(maxinf, len(keep))
    res[ob.name] = {"removed": removed, "max_influences": maxinf}
res
