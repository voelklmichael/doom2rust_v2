#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
[ -z "$PINNED" ] && PINNED=1 exec nice -n 10 taskset -c $(cat ../CPUS 2>/dev/null || echo 0-$(($(nproc) - 1))) "$0" "$@"
# [BOT=bot_i] [LIMIT=seconds] geo.sh MAP REC TIC TICS PLANFILE TAG: resume REC at TIC with a plan; positions every 4 tics in dbg/mMAP/TAG.log
b=dbg/m$1/$6; mkdir -p dbg/m$1
env DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_BOT_MAP=$1 DG_BOT_PLAN=$5 DG_TICS=$(($3+$4)) DG_BOT_REPLAY=$2 DG_BOT_FROM=$3 DG_BOTOUT=$b.txt DG_BOTLOG=$b.log DG_BOT_EVENTS=$b.ev timeout ${LIMIT:-60} nice ./${BOT:-bot_b} -iwad ~/Downloads/DOOM2.WAD > $b.out 2>&1
echo "$6 $(grep -o 'nc: .*' $b.out | cut -c5-200)"; grep -hE '^# [0-9]+ (step|jump)' $b.log | head -8
