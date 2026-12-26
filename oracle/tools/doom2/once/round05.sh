#!/bin/bash
cd ~/doom_maps/runs/d2
i=3; for t in 36000 36050 36150 36250; do i=$((i+1)); rm -rf dbg/r$i; mkdir -p dbg/r$i; cp run/[0-3]_* dbg/r$i/
 nice python3 ~/rust/doom2rust_v2-doom2/oracle/tools/episode.py d2 dbg/r$i BOT=$PWD/bot_b W=2 N=18 FROM=4 TO=5 SEG=1000 BEAM=4 SEED=$i RESUME=$PWD/done/map05.txt,$t > dbg/r$i.out 2>&1 & done; wait
for i in 2 3 4 5 6 7; do [ -f dbg/r$i/4_map05.json ] && echo "$(python3 -I -c "import json;print(json.load(open('dbg/r$i/4_map05.json'))['next'])") $i"; done | sort -n | tee dbg/round.txt
k=0; for i in $(head -2 dbg/round.txt | cut -d' ' -f2); do k=$((k+1)); rm -rf imp7w$k
 nice python3 ~/rust/doom2rust_v2-doom2/oracle/tools/improve.py imp7w$k BOT=$PWD/bot_b REC0=$PWD/dbg/r$i/4_map05.txt ONLY=15 W=4 HOURS=0.25 SEED=$i AT=10500,19500 > dbg/imp7w$k.out 2>&1 & done; wait
for k in 1 2; do echo "improved $(python3 best.py imp7w$k 15)"; done
