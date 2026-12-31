#!/usr/bin/env python3
"""Minimal stdio MCP client for the rust-blender-mcp server (same server Claude Code's `blender` MCP uses).

Usage: mcp.py <tool> '<json args>' [--img-dir DIR]   (args may also be @file.json)
Prints text content; saves image content to DIR (default ./art/_mcp) and prints their paths.
"""
import base64, json, os, subprocess, sys, time

def main():
    tool, args = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "{}"
    img_dir = "art/_mcp"
    if "--img-dir" in sys.argv:
        img_dir = sys.argv[sys.argv.index("--img-dir") + 1]
    if args.startswith("@"):
        args = open(args[1:]).read()
    args = json.loads(args)
    p = subprocess.Popen([os.path.expanduser("~/.local/bin/blender-mcp-remote"), "serve"],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    def send(o): p.stdin.write(json.dumps(o) + "\n"); p.stdin.flush()
    def recv(i):
        for line in p.stdout:
            d = json.loads(line)
            if d.get("id") == i: return d
    send({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "dragon-sim-cli", "version": "1"}}})
    recv(1)
    send({"jsonrpc": "2.0", "method": "notifications/initialized"})
    send({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": tool, "arguments": args}})
    d = recv(2)
    p.stdin.close(); p.terminate()
    if "error" in d:
        print("MCP ERROR:", json.dumps(d["error"])); sys.exit(1)
    res = d["result"]
    os.makedirs(img_dir, exist_ok=True)
    for c in res.get("content", []):
        if c["type"] == "text": print(c["text"])
        elif c["type"] == "image":
            ext = c.get("mimeType", "image/png").split("/")[-1]
            fn = os.path.join(img_dir, f"{tool}_{time.strftime('%H%M%S')}_{int(time.time()*1000)%1000:03d}.{ext}")
            open(fn, "wb").write(base64.b64decode(c["data"])); print("IMAGE:", fn)
    if res.get("isError"): sys.exit(2)

main()
