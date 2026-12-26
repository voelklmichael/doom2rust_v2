#!/bin/bash
# resume.sh TAG BOT TIC [VAR=..]: resume done/map05.txt at TIC and let the bot finish; one line of result
tag=$1; bot=$2; t=$3; shift 3; mkdir -p rs; b=rs/${tag}_$t
env DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_BOT_MAP=5 DG_BOT_PLAN=$HOME/rust/doom2rust_v2-doom2/oracle/plans/nc_map05.txt P_DIV=5 P_LEDGE=12 P_HOLD=900 P_KPREF=1 P_LOWHP=35 P_EVADE=0 "$@" DG_TICS=$((t+14000)) DG_BOT_REPLAY=../../done/map05.txt DG_BOT_FROM=$t DG_BOTOUT=$b.txt DG_BOTLOG=$b.log nice $bot -iwad ~/Downloads/DOOM2.WAD > $b.out 2>&1
echo "$t $tag $(grep -o 'untouched=[0-9]*\|result=[a-z]*\|next=[0-9]*\|kills=[0-9/]*\|items=[0-9/]*\|health=[0-9-]*' $b.out | tr '\n' ' ')"
