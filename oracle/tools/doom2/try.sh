#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
# try.sh INDEX MAP [TICS]: one attempt at MAP after run/<INDEX-1>_*, with the level's plan; logs in dbg/
cd dbg; i=$1; m=$2; p=$REPO/oracle/plans/nc_map$(printf %02d $m).txt
prev=../run/$((i-1))_*.json; from=$(python3 -c "import json;print(json.load(open('$(echo $prev)'))['next'])")
[ -f $p ] && export DG_BOT_PLAN=$p; case $m in 15|31) export DG_BOT_SECRET=1;; esac
DG_BOT_REPLAY=$(echo ../run/$((i-1))_*.txt) DG_BOT_FROM=$from DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_TICS=$((from+${3:-20000})) DG_BOT_MAP=$m DG_BOTOUT=a.txt DG_BOTLOG=a.log DG_BOT_EVENTS=a.ev ../${BOT:-bot_b} -iwad ~/Downloads/DOOM2.WAD > a.out 2>&1
grep -E 'alive|left|nc:' a.out; grep -E ' step |jump|NONE' a.log | head
