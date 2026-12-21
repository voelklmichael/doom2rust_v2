#!/bin/bash
# oracle/probe.sh <scenario> [c|rust]: run one scenario in a scratch dir with DG_EVENTS/DG_POS/DG_DUMP
# (authoring aid). Outputs in $PROBE (default /tmp/probe): ev.txt pos.txt trace.txt last.ppm
set -u
cd "$(dirname "$0")/.."; root=$PWD
P=${PROBE:-/tmp/probe}; rm -rf "$P/cwd"; mkdir -p "$P/cwd"; cd "$P/cwd"
bin=$root/doomgeneric/doomgeneric/doomgeneric_headless
[ "${2:-c}" = rust ] && bin=$root/rust/target/release/doomgeneric_headless
wad=${DG_WAD:-$HOME/Downloads/Doom1.WAD}
DG_TICS=${DG_TICS:-$(cat $root/oracle/$1.tics)} DG_INPUT=$root/oracle/$1.txt DG_EVENTS=$P/ev.txt DG_POS=$P/pos.txt \
  DG_DUMP=$P/last.ppm DG_TRACE=$P/trace.txt "$bin" -iwad "$wad" | tail -1
