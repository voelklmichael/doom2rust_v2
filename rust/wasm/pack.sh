#!/bin/bash
# Zips the finer pictures and models that the game uses, for the page: wasm/pack.sh <textures folder> <out.zip>
set -euo pipefail
[ $# = 2 ] || { echo "usage: $0 <textures folder> <out.zip>" >&2; exit 1; }
out=$(realpath -m "$2")
cd "$1"
folders=()
for folder in textures flats sprites models weapons props; do
  [ -d "$folder" ] && folders+=("$folder")
done
[ ${#folders[@]} != 0 ] || { echo "$1: nothing to pack" >&2; exit 1; }
rm -f "$out"
zip -q -r "$out" "${folders[@]}" -i '*.rgba' '*.model' '*.mesh'
ls -lh "$out"
