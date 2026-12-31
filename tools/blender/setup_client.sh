#!/bin/sh
# Install the client for the Blender MCP bridge in this container (Blender itself runs on the host).
# Run it after a container rebuild or when the bridge version changes; safe to repeat. Needs cargo and token.txt.
# Then reconnect 'blender' with /mcp in Claude Code.
set -eu
project="$(cd "$(dirname "$0")/../.." && pwd)"
wrapper="$HOME/.local/bin/blender-mcp-remote"
client="$HOME/.cargo/bin/rust-blender-mcp"
[ -f "$project/token.txt" ] || { echo "No token.txt: run ./launch_blender.sh on the host first." >&2; exit 1; }

# Same version as the bridge on the host.
version="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["bridge_version"])' "$project/token.txt")"
if [ "$("$client" --version 2>/dev/null || true)" != "rust-blender-mcp $version" ]; then
    cargo install rust-blender-mcp --version "$version" --locked --force
fi

mkdir -p "$(dirname "$wrapper")"
{
    cat <<'E'
#!/bin/sh
# Written by tools/blender/setup_client.sh. Client for the Blender MCP bridge on the host.
# Reads the current token on every start: $BMCP_TOKEN_FILE, else ./token.txt, else the project's.
set -eu
f="${BMCP_TOKEN_FILE:-$PWD/token.txt}"
E
    echo "[ -f \"\$f\" ] || f='$project/token.txt'"
    cat <<'E'
BMCP_TOKEN="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' "$f")"
export BMCP_TOKEN
exec "$HOME/.cargo/bin/rust-blender-mcp" --connect "${BMCP_CONNECT:-127.0.0.1:19876}" "$@"
E
} > "$wrapper"
chmod 755 "$wrapper"

if timeout 20 "$wrapper" --read-only call '"Ping"'; then
    echo "Blender answers. Reconnect 'blender' with /mcp in Claude Code."
else
    echo "Client installed, but Blender does not answer: is it running on the host, and is token.txt current?" >&2
    exit 1
fi
