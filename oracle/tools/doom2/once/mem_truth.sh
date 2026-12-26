#!/bin/bash
# truth.sh BOT MAP PREV FROM: uninterrupted run with memory snapshots every 1000 tics, then the memory rebuilt from its recording at the same tics
bot=$1; m=$2; prev=$3; from=$4; mm=$(printf %02d $m); d=m$m; rm -rf $d; mkdir $d; cd $d
E="DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_BOT_MAP=$m DG_BOT_PLAN=$HOME/rust/doom2rust_v2-doom2/oracle/plans/nc_map$mm.txt P_DIV=5 P_LEDGE=12 P_HOLD=900 P_KPREF=1 P_LOWHP=35 P_EVADE=0"
env $E DG_TICS=$((from+17000)) DG_BOT_REPLAY=$prev DG_BOT_FROM=$from DG_BOTOUT=a.txt DG_BOTLOG=a.log DG_BOT_STATEOUT=t DG_BOT_STATEEVERY=1000 nice $bot -iwad ~/Downloads/DOOM2.WAD > a.out 2>&1
grep -o 'nc: .*' a.out | cut -c1-170
[ -n "$ONLYTRUTH" ] && exit; for s in t.[0-9]*; do t=${s#t.}
 env $E DG_TICS=$((t+1)) DG_BOT_REPLAY=$PWD/a.txt DG_BOT_FROM=$t DG_BOTOUT=b.txt DG_BOT_STATEOUT=r.$t nice $bot -iwad ~/Downloads/DOOM2.WAD > b.$t.out 2>&1
done
