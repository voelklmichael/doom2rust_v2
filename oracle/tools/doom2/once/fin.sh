#!/bin/bash
# fin.sh TAG "PLAN1" T1 "PLAN2": run PLAN1 from m17_c1@262990, then PLAN2 from T1 tics after its last step is done
set -f; cd ~/doom_maps/runs/d2b; t=$1; echo "$2" > dbg/plans/$t-1.txt; echo "$4" > dbg/plans/$t-2.txt
BOT=bot_i dbg/geo.sh 17 $PWD/base/m17_c1.txt 262990 2600 $PWD/dbg/plans/$t-1.txt $t-1 </dev/null >/dev/null 2>&1
e=$(grep -E 'step ([0-9]|1[0-9]) done' dbg/m17/$t-1.log | tail -1 | awk '{print $2}'); e=$((e+$3))
BOT=bot_i dbg/geo.sh 17 $PWD/dbg/m17/$t-1.txt $e 3000 $PWD/dbg/plans/$t-2.txt $t-2 </dev/null >/dev/null 2>&1
