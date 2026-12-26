#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
[ -z "$PINNED" ] && PINNED=1 exec nice -n 10 taskset -c $(cat ../CPUS 2>/dev/null || echo 0-$(($(nproc) - 1))) "$0" "$@"
# window.sh MAP REC HOURS OUT from,to [from,to ...]: improve REC in several parts of the level at once (2 workers each)
m=$1; rec=$(realpath $2); h=$3; o=$4; shift 4; i=0
for w in "$@"; do i=$((i+1)); nice python3 $REPO/oracle/tools/improve.py $o$i BOT=$PWD/${BOT:-bot_b} REC0=$rec ONLY=$((10+m)) W=2 HOURS=$h SEED=$o$i AT=$w > dbg/$o$i.out 2>&1 & done; wait
for k in $(seq $i); do echo "$o$k $(python3 "$TOOLS/best.py" $o$k $((10+m)))"; done
