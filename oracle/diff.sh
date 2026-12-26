#!/bin/bash
# oracle/diff.sh <scenario> [commit]: the first frame of a scenario that differs from an older version (default: origin/main).
# Builds that version in rust/target/reference. With DG_NORENDER=1 only the states are compared, which is much faster.
set -euo pipefail
cd "$(dirname "$0")/.."; root=$PWD
s=${1:?scenario}; commit=$(git rev-parse "${2:-origin/main}")
wad=${DG_WAD:-$HOME/Downloads/Doom1.WAD}
input=$root/oracle/$s.txt
case $s in
  e2m*|e3m*|episode2|episode3) wad=${DG_FULLWAD:-$HOME/Downloads/DOOM.WAD};;
  doom2_*) wad=${DG_WAD2:-$HOME/Downloads/DOOM2.WAD};;
esac
case $s in
  doom2_part?) input=$(ls "$root"/oracle/doom2/"${s#doom2_}"_*.txt);;&
  doom2_part2) export DG_WARP=12 DG_START_HEALTH=20;;
  doom2_part3) export DG_WARP=21 DG_START_HEALTH=20;;
esac
ref=$root/rust/target/reference; mkdir -p "$ref/src"
rm -rf "$ref/src/rust"; git archive "$commit" rust | tar x -C "$ref/src"
(cd rust && cargo build -q --release)
(cd "$ref/src/rust" && CARGO_TARGET_DIR=$ref/target cargo build -q --release)
out=$(mktemp -d); trap 'rm -rf "$out"' EXIT
run() { # <old|new> <binary>
  mkdir "$out/$1.d"; cd "$out/$1.d"
  DG_TICS=$(cat "$root/oracle/$s.tics") DG_INPUT=$input DG_TRACE=$out/$1 DG_SOUND=$out/$1.sound "$2" -iwad "$wad" >/dev/null
}
(run old "$(find "$ref/target/release" -maxdepth 1 -name '*headless' -type f)") & (run new "$root/rust/target/release/doom-headless") & wait
for what in "" .sound; do
  if cmp -s "$out/old$what" "$out/new$what"; then echo "same ${what:-frames}"; continue; fi
  echo "first difference of ${what:-the frames (tic, picture, state)}, old and new:"
  diff "$out/old$what" "$out/new$what" | grep '^[<>]' | awk '{ if (!n[$1]++) print }' || true
done
