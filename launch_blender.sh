#!/bin/sh
# Start Blender with the MCP bridge and save the active token to token.txt.
# Usage: ./launch_blender.sh [file.blend]
# BMCP_TCP_LISTEN overrides the listen address (default: this machine only).
set -eu

listen="${BMCP_TCP_LISTEN:-127.0.0.1:19876}"
instances="$HOME/.local/share/rust-blender-mcp/instances"
token_file="$(dirname "$0")/token.txt"

# Only accept an instance file written after this point, never one from an old launch.
marker="$(mktemp)"
trap 'rm -f "$marker"' EXIT

rust-blender-mcp launch --tcp-listen "$listen" "$@"

tries=0
while [ "$tries" -lt 30 ]; do
    new="$(find "$instances" -name '*.json' -newer "$marker" 2>/dev/null | head -n 1)"
    if [ -n "$new" ] && grep -q '"tcp": *"' "$new"; then
        cp "$new" "$token_file"
        chmod 600 "$token_file"
        echo "Blender MCP is listening on $listen; token saved. Reconnect 'blender' with /mcp in Claude Code."
        exit 0
    fi
    tries=$((tries + 1))
    sleep 1
done

echo "No new Blender instance listening on TCP after 30 s (is $listen already in use?); token.txt not changed." >&2
exit 1
