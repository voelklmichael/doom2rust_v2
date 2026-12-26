#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
# redo.sh INDEX MAP: search MAP after run/<INDEX-1>, improve it, keep the faster, verify
i=$1; m=$2; mm=$(printf %02d $m); f=run/${i}_map$mm
rm -f $f.json; "$TOOLS/level.sh" $i $m > dbg/lvl.out 2>&1; tail -2 dbg/lvl.out | cut -c1-260
[ -f $f.json ] || exit 1
rm -rf imp$m; nice python3 $REPO/oracle/tools/improve.py imp$m BOT=$PWD/${BOT:-bot_b} REC0=$f.txt ONLY=$((10+m)) W=7 HOURS=0.15 > dbg/imp.out 2>&1
read b n < <(python3 "$TOOLS/best.py" imp$m $((10+m))); cp $b.txt done/map$mm.txt; cp done/map$mm.txt $f.txt; echo "{\"next\": \"$n\"}" > $f.json
echo "improvements: $(grep -c ' -> ' dbg/imp.out), next level starts at $n"; "$TOOLS/check.sh" $m done/map$mm.txt
