#!/bin/bash
# rebuilt.sh BOT MAP: only the rebuilding half of truth.sh, four at a time
bot=$1; m=$2; mm=$(printf %02d $m); cd m$m; rm -f r.*
export DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_BOT_MAP=$m DG_BOT_PLAN=$HOME/rust/doom2rust_v2-doom2/oracle/plans/nc_map$mm.txt P_DIV=5 P_LEDGE=12 P_HOLD=900 P_KPREF=1 P_LOWHP=35 P_EVADE=0
ls t.[0-9]* | cut -c3- | xargs -P 3 -I{} sh -c "DG_TICS=\$(({}+1)) DG_BOT_REPLAY=a.txt DG_BOT_FROM={} DG_BOTOUT=b{}.txt DG_BOT_STATEOUT=r.{} nice $bot -iwad ~/Downloads/DOOM2.WAD > b.{}.out 2>&1"
