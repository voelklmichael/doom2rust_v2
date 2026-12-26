#!/bin/bash
# one.sh PLAN TIC SEED: resume done/map05.txt at TIC with a plan and random settings; result and when the launcher was reached
cd ~/doom_maps/runs/d2; p=$1; t=$2; s=$3; mkdir -p dbg/one; b=dbg/one/${p}_${t}_$s
V=$(python3 -I -c "
import random; r=random.Random('$t-$s'); S={'P_RLOOK':[140,180,220,260],'P_DIV':[4,5,6,7],'P_LEDGE':[5,7,9,12],'P_HOLD':[200,350,500,700,900],'P_KPREF':[.4,.7,1,1.5,2.5],'P_LOWHP':[35,45,60],'P_DODGE':[10,18,26],'P_NEARK':[300,700,1500]}
print(*(f'{k}={r.choice(v)}' for k,v in S.items() if r.random()<.5))")
env $V DG_BOT_NOCHEAT=1 DG_BOT_FAST=1 DG_BOT_KILL=1 DG_NORENDER=1 DG_BOT_MAP=5 DG_BOT_PLAN=dbg/plans/$p.txt DG_TICS=34000 DG_BOT_REPLAY=done/map05.txt DG_BOT_FROM=$t DG_BOTOUT=$b.txt DG_BOT_EVENTS=$b.ev timeout 60 nice ./bot_b -iwad ~/Downloads/DOOM2.WAD > $b.out 2>&1
l=$(awk "\$2==\"pos\" && \$1>=26670 {t=int((\$1-26670)/35); if ((\$3-592)^2<2500 && (\$4-352)^2<1300 && !a) a=t; if ((\$3+136)^2<2500 && (\$4+272)^2<1300 && !b) b=t} END{print a+0\"/\"b+0}" $b.ev)
echo "$p $t $s north/west=${l:-never} $(grep -o 'nc: .*' $b.out | grep -o 'untouched=[0-9]*\|result=[a-z]*\|next=[0-9]*\|kills=[0-9/]*\|exit=[0-9]*' | tr '\n' ' ')"
