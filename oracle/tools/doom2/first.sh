#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
[ -z "$PINNED" ] && PINNED=1 exec nice -n 10 taskset -c $(cat ../CPUS 2>/dev/null || echo 0-$(($(nproc) - 1))) "$0" "$@"
# first.sh INDEX MAP SEED [PLAN]: one attempt at a new level with random settings, short report
i=$1; m=$2; s=$3; mm=$(printf %02d $m); b=dbg/m$m/a$s; mkdir -p dbg/m$m; prev=$(echo run/$((i-1))_*.txt); from=0; [ -f "$prev" ] && from=$(python3 -I -c "import json;print(json.load(open('${prev%.txt}.json'))['next'])")
V=$(python3 -I -c "
import random; r=random.Random('$m-$s'); S={'P_RLOOK':[140,180,220,260],'P_DIV':[4,5,6,7],'P_LEDGE':[5,7,9,12],'P_HOLD':[200,350,500,700,900],'P_KPREF':[.4,.7,1,1.5,2.5],'P_LOWHP':[35,45,60],'P_DODGE':[10,18,26]}
print(*(f'{k}={r.choice(v)}' for k,v in S.items() if r.random()<.5))")
[ -n "$4" ] && V="$V DG_BOT_PLAN=$4"
REPLAY=(); [ -f "$prev" ] && REPLAY=(DG_BOT_REPLAY=$prev DG_BOT_FROM=$from)
env $V DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_BOT_MAP=$m DG_TICS=$((from+${TICS:-20000})) "${REPLAY[@]}" DG_BOTOUT=$b.txt DG_BOTLOG=$b.log DG_BOT_EVENTS=$b.ev timeout 100 nice ./${BOT:-bot_b} -iwad ~/Downloads/DOOM2.WAD > $b.out 2>&1
echo "$s from=$from $(grep -o 'nc: .*' $b.out | cut -c5-230)"
