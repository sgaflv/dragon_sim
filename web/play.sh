#!/bin/sh
# Plays the browser version (after web/build.sh) in Chromium or Chrome on Linux, with a profile of its own.
# In a computer with two graphics cards the window and WebGPU must be on the same one, or the device is lost
# ("vkAllocateMemory failed with VK_ERROR_OUT_OF_DEVICE_MEMORY", a black picture): hence the options.
# They come last and so win over those of the system (chromium-flags.conf and the like), which chrome://flags does not.
#   web/play.sh ['?quality=high']      BROWSER=... and PORT=... choose others
set -eu
cd "$(dirname "$0")/.."
port=${PORT:-8081}
browser=${BROWSER:-}
for b in chromium chromium-browser google-chrome google-chrome-stable; do
  [ -n "$browser" ] || browser=$(command -v "$b" || true)
done
[ -n "$browser" ] || { echo "no Chromium or Chrome found: set BROWSER" >&2; exit 1; }
[ -f target/browser/index.html ] || { echo "run web/build.sh first" >&2; exit 1; }
python3 -m http.server -d target/browser --bind 127.0.0.1 "$port" >/dev/null 2>&1 &
server=$!
trap 'kill $server 2>/dev/null || true' EXIT INT TERM
sleep 1
kill -0 $server 2>/dev/null || { echo "port $port is taken: set PORT" >&2; exit 1; }
"$browser" --user-data-dir="$PWD/target/browser-profile" --no-first-run --enable-unsafe-webgpu --ignore-gpu-blocklist --ozone-platform=x11 \
  --use-angle=vulkan --enable-features=Vulkan,VulkanFromANGLE,DefaultANGLEVulkan "http://localhost:$port/${1:-}"
