#!/bin/sh
# A screen and a graphics card for tests, without root: unpacks Xvfb and Mesa's software Vulkan (lavapipe) from the
# Ubuntu packages into $SYSROOT (default ~/.local/opt/sysroot) and writes $SYSROOT/env.sh. Then:
#   . ~/.local/opt/sysroot/env.sh && start_xvfb
#   BEVY_ASSET_ROOT=$PWD ./target/release/dragon_sim --textures low --capture captures
# Needs apt-get (Ubuntu 24.04) and user namespaces (Xvfb runs a fixed /usr/bin/xkbcomp, put there by an overlay).
set -eu
SYSROOT="${SYSROOT:-$HOME/.local/opt/sysroot}"
mkdir -p "$SYSROOT/debs"
cd "$SYSROOT/debs"
apt-get download xvfb xserver-common libxfont2 libfontenc1 x11-xkb-utils xkb-data libxkbfile1 libunwind8 \
    mesa-vulkan-drivers libllvm20 libxcb-shm0 libxshmfence1 libdrm-amdgpu1 libvulkan1 \
    libxkbcommon0 libxkbcommon-x11-0 libxcb-xkb1 libxcursor1 libxrandr2
for d in *.deb; do dpkg -x "$d" "$SYSROOT"; done
icd="$SYSROOT/usr/share/vulkan/icd.d/lvp_icd.json"
python3 -c "import json,sys; p=sys.argv[1]; d=json.load(open(p)); d['ICD']['library_path']=sys.argv[2]; json.dump(d, open(p,'w'), indent=1)" \
    "$icd" "$SYSROOT/usr/lib/x86_64-linux-gnu/libvulkan_lvp.so"
cat > "$SYSROOT/env.sh" <<ENV
# Software rendering without a screen: source this, then start_xvfb.
export S=$SYSROOT
export LD_LIBRARY_PATH=\$S/usr/lib/x86_64-linux-gnu:\$S/lib/x86_64-linux-gnu
export VK_DRIVER_FILES=\$S/usr/share/vulkan/icd.d/lvp_icd.json
export DISPLAY=:99
start_xvfb() {
    pgrep -x Xvfb >/dev/null && return
    (unshare -rm sh -c "mount -t overlay overlay -o lowerdir=\$S/usr/bin:/usr/bin /usr/bin && exec \$S/usr/bin/Xvfb :99 -screen 0 1600x900x24 -nolisten tcp -xkbdir \$S/usr/share/X11/xkb" >"\${TMPDIR:-/tmp}/xvfb99.log" 2>&1 &)
    sleep 3
}
ENV
echo "ready: . $SYSROOT/env.sh && start_xvfb"
