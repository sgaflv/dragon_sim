#!/bin/sh
# Builds the game for the browser into target/browser: a folder that any web server can offer (with --whole it can be moved elsewhere).
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli --version <that of wasm-bindgen in Cargo.lock> --locked
# Then:  python3 -m http.server -d target/browser 8080    and open http://localhost:8080
set -eu
cd "$(dirname "$0")/.."
cargo build --profile web --target wasm32-unknown-unknown
out=target/browser
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir "$out" --out-name dragon_sim target/wasm32-unknown-unknown/web/dragon_sim.wasm
cp web/index.html "$out/"
rm -rf "$out/assets" # an earlier copy, or only the link
if [ "${1:-}" = --whole ]; then
  cp -r assets "$out/assets" # 159 MB, to be put on a server
else
  ln -s ../../assets "$out/assets"
fi
ls -lhL "$out"
