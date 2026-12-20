#!/bin/bash
# Usage: oracle/run.sh <quick|full> [c|rust]
#
# Runs scenario oracle/<name>.txt for oracle/<name>.tics tics against the C
# reference (default) or the Rust port, and compares the per-frame trace
# (frame hash + game-state hash) with the reference.
#
#   oracle/<name>.sha256   committed expected sha256 of the C trace
#   oracle/run.sh <name> update   regenerate it from C
#
# WAD: $DG_WAD, default ~/Downloads/Doom1.WAD (shareware).
# "full" runs at most once per hour (stamp in .oracle-full-stamp); FORCE=1 skips.
set -euo pipefail
cd "$(dirname "$0")/.."
name=${1:?quick|full}
mode=${2:-c}
wad=${DG_WAD:-$HOME/Downloads/Doom1.WAD}
[ -f "$wad" ] || wad=/run/user/1000/doc/2d83d3b0/Downloads/Doom1.WAD
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

if [ "$name" = full ] && [ "$mode" != update ] && [ -z "${FORCE:-}" ] && [ -f .oracle-full-stamp ]; then
  age=$(( $(date +%s) - $(stat -c %Y .oracle-full-stamp) ))
  if [ "$age" -lt 3600 ]; then echo "full oracle ran ${age}s ago; use FORCE=1" >&2; exit 2; fi
fi

run_c() {
  make -s -C doomgeneric/doomgeneric -f Makefile.headless >/dev/null
  DG_TICS=$(cat oracle/$name.tics) DG_INPUT=oracle/$name.txt DG_TRACE=$1 \
    doomgeneric/doomgeneric/doomgeneric_headless -iwad "$wad" -savedir "$out/save" >/dev/null 2>&1
}
run_rust() {
  # cd so rustup picks up rust/rust-toolchain.toml
  (cd rust && cargo build -q --release)
  DG_TICS=$(cat oracle/$name.tics) DG_INPUT=oracle/$name.txt DG_TRACE=$1 \
    rust/target/release/doomgeneric_headless -iwad "$wad" -savedir "$out/save" >/dev/null 2>&1
}

mkdir -p "$out/save"
if [ "$mode" = update ]; then
  run_c "$out/c.txt"; sha256sum < "$out/c.txt" | cut -d' ' -f1 > oracle/$name.sha256
  echo "updated oracle/$name.sha256"; exit 0
fi
if [ "$mode" = rust ]; then run_rust "$out/t.txt"; else run_c "$out/t.txt"; fi
got=$(sha256sum < "$out/t.txt" | cut -d' ' -f1)
if [ "$got" = "$(cat oracle/$name.sha256)" ]; then
  echo "PASS $name ($mode)"
  [ "$name" = full ] && touch .oracle-full-stamp
  exit 0
fi
echo "FAIL $name ($mode)"
if [ "$mode" = rust ]; then
  run_c "$out/c.txt"
  cmp "$out/c.txt" "$out/t.txt" | head -1 || true
  diff <(cat "$out/c.txt") <(cat "$out/t.txt") | head -5
fi
exit 1
