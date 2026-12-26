#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
[ -z "$PINNED" ] && PINNED=1 exec nice -n 10 taskset -c $(cat ../CPUS 2>/dev/null || echo 0-$(($(nproc) - 1))) "$0" "$@"
# full.sh INDEX MAP TAG HOURS SEED [SEED ..]: search a whole level with several seeds (2 workers each), improve the two fastest (4 workers each)
i=$1; m=$2; mm=$(printf %02d $m); g=$3; h=$4; shift 4; T=$REPO/oracle/tools
for s in "$@"; do d=dbg/$g$s; mkdir -p $d; cp run/*_map* $d/ 2>/dev/null
 nice python3 $T/episode.py d2 $d BOT=$PWD/${BOT:-bot_b} W=2 N=18 FROM=$i TO=$((i+1)) SEG=1000 BEAM=4 SEED=$g$s > $d.out 2>&1 & done; wait
for s in "$@"; do f=dbg/$g$s/${i}_map$mm.json; [ -f $f ] && echo "$(python3 -I -c "import json;print(json.load(open('$f'))['next'])") $s"; done | sort -n | tee dbg/$g.txt
for s in $(head -2 dbg/$g.txt | cut -d' ' -f2); do nice python3 $T/improve.py imp_$g$s BOT=$PWD/${BOT:-bot_b} REC0=$PWD/dbg/$g$s/${i}_map$mm.txt ONLY=$((10+m)) W=4 HOURS=$h SEED=$s > dbg/imp_$g$s.out 2>&1 & done; wait
for s in $(head -2 dbg/$g.txt | cut -d' ' -f2); do echo "improved $(python3 "$TOOLS/best.py" imp_$g$s $((10+m)))"; done
