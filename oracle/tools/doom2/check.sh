#!/bin/bash
TOOLS=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$TOOLS/../../.." && pwd); set -a; [ -f part.env ] && . ./part.env; set +a      # run it from the folder of the part
[ -z "$PINNED" ] && PINNED=1 exec nice -n 10 taskset -c $(cat ../CPUS 2>/dev/null || echo 0-$(($(nproc) - 1))) "$0" "$@"
# check.sh MAP RECORDING: replay in the plain game and in the bot; the two must walk the same way; path map of the level to path_MAPnn.png
n=$(printf MAP%02d $1); rec=$(realpath $2); mkdir -p chk; t=$(($(tail -1 $rec | cut -d' ' -f1)+300))
(cd chk && DG_NORENDER=1 DG_TICS=$t DG_INPUT=$rec DG_POS=pos.txt $REPO/doomgeneric/doomgeneric/doomgeneric_headless -iwad ~/Downloads/DOOM2.WAD >run.out 2>&1
 DG_NORENDER=1 DG_TICS=$t DG_BOT_REPLAY=$rec DG_BOT_FROM=$t DG_BOT_EVENTS=ev.txt ../${BOT:-bot_b} -iwad ~/Downloads/DOOM2.WAD >bot.out 2>&1)
python3 -I - $1 "$TOOLS" <<'PY'
import sys,subprocess,os
m=int(sys.argv[1]); P={int(w[0]):w for w in map(str.split,open('chk/pos.txt'))}; E=[l.split() for l in open('chk/ev.txt')]
lv=[(int(w[0]),int(w[2])) for w in E if w[1]=='level']; i=[k for k,(t,l) in enumerate(lv) if l==10+m][0]; a=lv[i][0]; b=lv[i+1][0] if i+1<len(lv) else max(P)
bad=[w for w in E if w[1]=='pos' and int(w[0]) in P and (w[2],w[3])!=(P[int(w[0])][1],P[int(w[0])][2])]
print('replay mismatch from tic '+bad[0][0] if bad else 'replay in the plain game matches', '| level', a, b, 'levels', [(t,l-10) for t,l in lv])
last=[P[t] for t in P if a<=t<b][-1]; print('end: tic x y angle health kills items secrets', last)
s=(b-a)/35; n=2 if s<90 else 4; cuts=','.join(str(int(s*k/n)) for k in range(1,n))
subprocess.run(['python3',sys.argv[2]+'/pathmap.py',os.path.expanduser('~/Downloads/DOOM2.WAD'),'MAP%02d'%m,'chk/pos.txt','chk/ev.txt',str(a),str(b),'path_MAP%02d.png'%m,cuts],check=True)
PY
