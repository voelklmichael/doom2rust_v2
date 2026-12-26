#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
# level.sh INDEX MAP [extra episode.py args]: record level MAP (INDEX-th of the play order) after run/<INDEX-1>_*
i=$1; shift 2
nice python3 $REPO/oracle/tools/episode.py d2 run BOT=$PWD/${BOT:-bot_b} W=6 N=18 FROM=$i TO=$((i+1)) SEG=1500 BEAM=4 "$@"
