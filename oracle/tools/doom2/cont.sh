#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
[ -z "$PINNED" ] && PINNED=1 exec nice -n 10 taskset -c $(cat ../CPUS 2>/dev/null || echo 0-$(($(nproc) - 1))) "$0" "$@"
# [BOT=bot_i] [W=workers] cont.sh INDEX MAP TAG HOURS REC:TIC [REC:TIC ..]: finish a level from these points (2 workers each), improve the two fastest (4 workers each)
i=$1; m=$2; mm=$(printf %02d $m); g=$3; h=$4; shift 4; n=0; T=$REPO/oracle/tools
for p in "$@"; do n=$((n+1)); d=dbg/$g$n; mkdir -p $d; cp run/*_map* $d/ 2>/dev/null
 nice python3 $T/episode.py d2 $d BOT=$PWD/${BOT:-bot_b} W=${W:-2} N=18 FROM=$i TO=$((i+1)) SEG=1000 BEAM=4 STALE=6 SEED=$g$n RESUME=$PWD/${p%:*},${p#*:} > $d.out 2>&1 & done; wait
for k in $(seq $n); do f=dbg/$g$k/${i}_map$mm.json; [ -f $f ] && echo "$(python3 -I -c "import json;print(json.load(open('$f'))['next'])") $k"; done | sort -n | tee dbg/$g.txt
for k in $(head -2 dbg/$g.txt | cut -d' ' -f2); do nice python3 $T/improve.py imp_$g$k BOT=$PWD/${BOT:-bot_b} REC0=$PWD/dbg/$g$k/${i}_map$mm.txt ONLY=$((10+m)) W=4 HOURS=$h SEED=$k > dbg/imp_$g$k.out 2>&1 & done; wait
for k in $(head -2 dbg/$g.txt | cut -d' ' -f2); do echo "improved $(python3 "$TOOLS/best.py" imp_$g$k $((10+m)))"; done
