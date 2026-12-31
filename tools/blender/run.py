#!/usr/bin/env python3
"""Run a Blender script through the MCP bridge: tools/blender/run.py script.py [NAME=python-literal ...] [--lib helpers.py] [--timeout S]
Each NAME=value is prepended as an assignment; NAME=@file.json inserts the file's JSON as a Python literal."""
import json, os, subprocess, sys, tempfile
args = sys.argv[1:]; timeout = 900
if "--timeout" in args: i = args.index("--timeout"); timeout = int(args[i + 1]); del args[i:i + 2]
lib = ""
if "--lib" in args: i = args.index("--lib"); lib = open(args[i + 1]).read() + "\n"; del args[i:i + 2]
pre = "import math\nfrom mathutils import Matrix, Vector, Quaternion\n"
for a in args[1:]:
    k, val = a.split("=", 1)
    pre += f"{k} = {json.load(open(val[1:]))!r}\n" if val.startswith("@") else f"{k} = {val}\n"
req = json.dumps({"code": pre + lib + open(args[0]).read(), "timeout_s": timeout, "label": os.path.basename(args[0])})
with tempfile.NamedTemporaryFile("w", suffix=".json") as tf:                    # a file: a single argument may not exceed 128 KiB
    tf.write(req); tf.flush()
    r = subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "mcp.py"), "exec", "@" + tf.name], capture_output=True, text=True)
print((r.stdout + r.stderr)[-6000:]); sys.exit(r.returncode)
