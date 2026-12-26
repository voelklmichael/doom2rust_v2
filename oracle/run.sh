#!/bin/bash
# Usage: oracle/run.sh play [update]
#        oracle/run.sh <quick|full|superfull|cheat|episodes|playthrough> [c|rust|rust2x|rust3x|rust4x|update|update-sound]
#
#   play   the gameplay of all scenarios but "cheat": the Rust port plays them without drawing the 3D view, which takes less
#          than a minute for 9 hours of game time. The hashes of the state and the sounds must be the same as in the runs
#          with pictures (oracle/<s>.play.sha256; "update" makes them anew). Run it for every change
#   quick  scenario "quick" (first ~900 tics of the recorded run)
#   doom2  the two Doom II scenarios (also part of full)
#   full   scenarios "full" (recorded run: E1M1 to death in E1M2),
#          "saveload" (save, walk, load), "weapons" (idkfa/iddqd, every weapon)
#          "demos" (no input: the three attract-mode demos play) and "ui"
#          (options menu, help screens, automap, HUD toggles, quit prompt),
#          generated ones (oracle/gen.py): "levels" (all 9 maps), "cheats", "finale" (E1M8 boss to
#          episode end), "monsters" (noclip tours killing monsters), "saveload2"; see oracle/README.md
#
#   episodes  whole episodes without cheats on "Hurt me plenty": every monster, every counted item (oracle/BOT.md);
#          40 to 52 minutes of game time each; all three take about 14 minutes with C and 7 with Rust
#   playthrough  all 32 levels of Doom II without cheats on "Hurt me plenty", in three runs (oracle/doom2/README.md);
#          1.5 to 3 hours of game time each: run it only on purpose
#   superfull  "full" and "episodes" together: the whole check, for big changes
#   cheat  frozen godmode runs e1m1_clear .. e3m9_clear (every item, kill and exit of all 27 levels; see
#          oracle/BOT.md). Hours of game time: not part of "full", run them only on purpose
#
# Each scenario oracle/<s>.txt (input script) runs for oracle/<s>.tics tics and
# the per-frame trace (frame hash + reduced game-state hash) is compared by sha256
# with oracle/<s>.sha256, which is generated from the C reference.
#   c       run the C reference (default)
#   rust    run the Rust port; on mismatch show the first diverging frame vs C
#   rust2x  (3x, 4x) run the Rust port with "-scale 2" (3, 4) too: all but the pictures must be the same as without
#   update  regenerate oracle/<s>.sha256 from C
#   update-sound  regenerate oracle/<s>.sound.sha256 from the Rust port
#
# The C reference has no sound trace, so the sound and music commands of the Rust port are compared with an
# earlier version of itself (oracle/<s>.sound.sha256, where there is one).
#
# WAD: $DG_WAD, default the shareware Doom1.WAD from ~/Downloads.
# "doom2_*" scenarios use $DG_WAD2 (default ~/Downloads/DOOM2.WAD) and are skipped without it.
# "full" runs at most once per hour (stamp .oracle-full-stamp); FORCE=1 skips. A few scenarios picked with
# SCEN are not a full run: they neither need nor set the stamp.
# Scenarios run in parallel, $JOBS at a time (default 4).
set -uo pipefail
cd "$(dirname "$0")/.."
root=$PWD
set_=${1:?quick|full|superfull|cheat|episodes|playthrough}
mode=${2:-c}
full="full saveload weapons demos ui levels cheats finale monsters saveload2 doom2_demos doom2_viles"
episodes=$(cd oracle && ls episode?.txt | sed "s/.txt//")
case $set_ in
  quick) scenarios="quick";;
  doom2) scenarios="doom2_demos doom2_viles";;
  full) scenarios=$full;;
  episodes) scenarios=$episodes;;
  playthrough) scenarios="doom2_part2 doom2_part3 doom2_part1";;      # the longest first
  play) scenarios="doom2_part2 doom2_part3 doom2_part1 $episodes quick $full"      # the longest first
    [ "${2:-}" = update ] && mode=play-update || mode=play; JOBS=${JOBS:-6};;
  superfull) scenarios="$episodes $full";;      # the long ones first: they run beside the short ones
  cheat) scenarios=$(cd oracle && ls e?m?_clear.txt | sed "s/.txt//");;
  *) echo "play|quick|full|superfull|cheat|episodes|playthrough" >&2; exit 2;;
esac
scenarios=${SCEN:-$scenarios}   # SCEN="levels cheats": run only these scenarios of the set
wad=${DG_WAD:-$HOME/Downloads/Doom1.WAD}
[ -f "$wad" ] || wad=/run/user/1000/doc/2d83d3b0/Downloads/Doom1.WAD
# e2*/e3* scenarios need the registered game: $DG_FULLWAD, default DOOM.WAD from ~/Downloads; skipped without it
fullwad=${DG_FULLWAD:-$HOME/Downloads/DOOM.WAD}
wad_for() { case $1 in e2m*|e3m*|episode2|episode3) echo "$fullwad";; doom2_*) echo "$wad2";; *) echo "$wad";; esac; }
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

if [ "$set_" = full ] && [ -z "${SCEN:-}" ] && [[ "$mode" != update* ]] && [ -z "${FORCE:-}" ] && [ -f .oracle-full-stamp ]; then
  age=$(( $(date +%s) - $(stat -c %Y .oracle-full-stamp) ))
  if [ "$age" -lt 3600 ]; then echo "full oracle ran ${age}s ago; use FORCE=1" >&2; exit 2; fi
fi

[[ "$mode" = play* ]] || make -s -C doomgeneric/doomgeneric -f Makefile.headless >/dev/null 2>&1 || { echo "C build failed" >&2; exit 1; }
if [[ "$mode" = rust* || "$mode" = play* ]] || [ "$mode" = update-sound ]; then
  # cd so rustup picks up rust/rust-toolchain.toml
  (cd rust && cargo build -q --release 2>/dev/null) || { echo "Rust build failed" >&2; exit 1; }
fi

wad2=${DG_WAD2:-$HOME/Downloads/DOOM2.WAD}
[ -f "$wad2" ] || wad2=/run/user/1000/doc/2d83d3b0/Downloads/DOOM2.WAD

# the key script of a scenario
input_for() { case $1 in doom2_part?) ls "$root"/oracle/doom2/"${1#doom2_}"_*.txt;; *) echo "$root/oracle/$1.txt";; esac; }

# run <c|rust|rust2x...> <scenario> <trace file>; runs in a fresh dir: saves/config go to cwd
run() {
  local bin=$root/doomgeneric/doomgeneric/doomgeneric_headless
  local scale=
  [[ "$1" = play* ]] && export DG_NORENDER=1
  [[ "$1" = rust* || "$1" = play* ]] && bin=$root/rust/target/release/doomgeneric_headless
  [[ "$1" = rust?x ]] && scale="-scale ${1:4:1}"
  local d; d=$(mktemp -d -p "$out")
  local start=()      # these runs start on a later map with a pistol and little health
  case $2 in doom2_part2) start=(DG_WARP=12 DG_START_HEALTH=20);; doom2_part3) start=(DG_WARP=21 DG_START_HEALTH=20);; esac
  (cd "$d" && env "${start[@]}" DG_TICS=$(cat "$root/oracle/$2.tics") DG_INPUT="$(input_for "$2")" DG_TRACE=$3 DG_SOUND=$3.sound \
     "$bin" -iwad "$(wad_for "$2")" $scale >/dev/null 2>&1)
}

# frames <scenario> <trace>: the trace to compare. On the tics in oracle/<s>.garbage C draws a pixel from memory behind a
# texture (its colour changes with -mb), so there only the state counts.
frames() {
  if [ -f "oracle/$1.garbage" ]; then awk 'NR == FNR { skip[$1]; next } $1 in skip { $2 = "-" } 1' "oracle/$1.garbage" "$2"
  else cat "$2"; fi
}

# check <scenario>: one scenario in the current mode; false if it diverges from the C reference
check() {
  local s=$1
  case $s in doom2_*) [ -f "$wad2" ] || { echo "SKIP $s (no DOOM2.WAD)"; return 0; };; esac
  [ -f "$(wad_for "$s")" ] || { echo "SKIP $s (no $(wad_for "$s"))"; return 0; }
  if [[ "$mode" = play* ]]; then
    run "$mode" "$s" "$out/$s.t"
    local hash; hash=$(cut -d' ' -f1,3 "$out/$s.t" | sha256sum | cut -d' ' -f1)
    if [ "$mode" = play-update ]; then echo "$hash" > "oracle/$s.play.sha256"; echo "updated oracle/$s.play.sha256"; return 0; fi
    if [ "$hash" != "$(cat "oracle/$s.play.sha256")" ]; then echo "FAIL $s ($mode): another state"; return 1; fi
    if [ "$(sha256sum < "$out/$s.t.sound" | cut -d' ' -f1)" != "$(cat "oracle/$s.sound.sha256")" ]; then
      echo "FAIL $s ($mode): same states, but other sounds"; return 1
    fi
    echo "PASS $s ($mode)"; return 0
  fi
  if [ "$mode" = update ]; then
    run c "$s" "$out/$s.c"; frames "$s" "$out/$s.c" | sha256sum | cut -d' ' -f1 > "oracle/$s.sha256"
    echo "updated oracle/$s.sha256"; return 0
  fi
  if [ "$mode" = update-sound ]; then
    run rust "$s" "$out/$s.t"; sha256sum < "$out/$s.t.sound" | cut -d' ' -f1 > "oracle/$s.sound.sha256"
    echo "updated oracle/$s.sound.sha256 ($(wc -l < "$out/$s.t.sound") commands)"; return 0
  fi
  if [[ "$mode" = rust?x ]]; then
    run rust "$s" "$out/$s.1" & run "$mode" "$s" "$out/$s.2"; wait $!
    # the tic and the hash of the state, without the hash of the picture
    if [ -s "$out/$s.1" ] && cmp <(cut -d' ' -f1,3 "$out/$s.1") <(cut -d' ' -f1,3 "$out/$s.2") &&
       cmp "$out/$s.1.sound" "$out/$s.2.sound"; then echo "PASS $s ($mode)"; return 0; fi
    echo "FAIL $s ($mode)"; return 1
  fi
  run "$mode" "$s" "$out/$s.t"
  if [ "$(frames "$s" "$out/$s.t" | sha256sum | cut -d' ' -f1)" = "$(cat oracle/$s.sha256)" ]; then
    if [ "$mode" = rust ] && [ -f "oracle/$s.sound.sha256" ] &&
       [ "$(sha256sum < "$out/$s.t.sound" | cut -d' ' -f1)" != "$(cat "oracle/$s.sound.sha256")" ]; then
      echo "FAIL $s ($mode): same frames, but other sounds"; return 1
    fi
    echo "PASS $s ($mode)"; return 0
  fi
  echo "FAIL $s ($mode)"
  if [ "$mode" = rust ]; then
    run c "$s" "$out/$s.c"
    diff <(frames "$s" "$out/$s.c") <(frames "$s" "$out/$s.t") | head -4 | sed 's/^/  /'
    echo "  first differing frame line: $(cmp "$out/$s.c" "$out/$s.t" 2>&1 | grep -o 'line [0-9]*')"
  fi
  return 1
}

rc=0
for s in $scenarios; do
  while [ "$(jobs -rp | wc -l)" -ge "${JOBS:-4}" ]; do wait -n; done
  { check "$s" || touch "$out/failed"; } &
done
wait
[ ! -e "$out/failed" ] || rc=1
[ "$rc" = 0 ] && [[ "$set_" = *full ]] && [ -z "${SCEN:-}" ] && [[ "$mode" = c || "$mode" = rust ]] && touch .oracle-full-stamp
exit $rc
