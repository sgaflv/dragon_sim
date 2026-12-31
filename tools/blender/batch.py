#!/usr/bin/env python3
"""Run a Blender script without the MCP bridge, in a Blender of its own in the background:
    tools/blender/batch.py script.py [NAME=python-literal ...] [--lib helpers.py] [--blend file.blend] [--timeout S]
The same arguments as run.py: each NAME=value is prepended as an assignment, NAME=@file.json inserts the file's JSON.
--blend opens that file first (otherwise an empty factory scene). Needs `blender` on the PATH (or $BLENDER).
Runs in this folder, because all paths are relative to it. The exit code is Blender's; a Python error gives 1."""
import json, os, subprocess, sys, tempfile
args = sys.argv[1:]; timeout = 3600; blend = None; lib = ""
if "--timeout" in args: i = args.index("--timeout"); timeout = int(args[i + 1]); del args[i:i + 2]
if "--blend" in args: i = args.index("--blend"); blend = args[i + 1]; del args[i:i + 2]
if "--lib" in args: i = args.index("--lib"); lib = open(args[i + 1]).read() + "\n"; del args[i:i + 2]
pre = "import bpy, math, sys\nfrom mathutils import Matrix, Vector, Quaternion\n"
for a in args[1:]:
    k, val = a.split("=", 1)
    pre += f"{k} = {json.load(open(val[1:]))!r}\n" if val.startswith("@") else f"{k} = {val}\n"
root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as tf:
    tf.write(pre + lib + open(args[0]).read())
cmd = [os.environ.get("BLENDER", "blender"), "-b", *([blend] if blend else ["--factory-startup"]), "--python-exit-code", "1", "--python", tf.name]
try:
    r = subprocess.run(cmd, cwd=root, timeout=timeout)
finally:
    os.unlink(tf.name)
sys.exit(r.returncode)
