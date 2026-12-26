#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
# branch.sh MAP REC FROM PLAN TAG [VAR=val...]: replay REC to FROM, let the bot finish with PLAN
m=$1; rec=$(realpath $2); from=$3; plan=$(realpath $4); mkdir -p br/$5; cd br/$5; shift 5
env "$@" DG_BOT_PLAN=$plan DG_BOT_REPLAY=$rec DG_BOT_FROM=$from DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_TICS=$((from+30000)) DG_BOT_MAP=$m DG_BOTOUT=a.txt DG_BOTLOG=a.log nice ../../${BOT:-bot_b} -iwad ~/Downloads/DOOM2.WAD > a.out 2>&1
echo "$PWD from=$from $(grep -o 'untouched=[0-9]*\|result=[a-z]*\|exit=[0-9]*\|next=[0-9]*\|kills=[0-9/]*\|items=[0-9/]*' a.out | tr '\n' ' ')"
