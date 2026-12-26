#!/usr/bin/env python3
"""Give the Doom II runs every CPU thread that nothing else needs. Changes only affinity and niceness of
our own processes (bots, episode.py, improve.py and their scripts below runs/d2, d2b, d2c)."""
import os, re, time
RUNS = os.path.expanduser('~/doom_maps/runs/')
OURS = re.compile(re.escape(RUNS) + r'd2[bc]?(/|$)')
N = os.cpu_count(); HZ = os.sysconf('SC_CLK_TCK'); MIN = N; me = os.getpid(); uid = os.getuid()

def procs():
    out = {}
    for p in filter(str.isdigit, os.listdir('/proc')):
        try:
            if int(p) == me or os.stat(f'/proc/{p}').st_uid != uid: continue
            st = open(f'/proc/{p}/stat').read(); name = st[st.index('(') + 1:st.rindex(')')]; f = st[st.rindex(')') + 2:].split()
            if not (name.startswith('bot') or name.startswith('python') or name in ('bash', 'taskset', 'timeout')): continue
            cmd = open(f'/proc/{p}/cmdline').read().replace('\0', ' ')
            work = (name.startswith('bot') or 'episode.py' in cmd or 'improve.py' in cmd or re.search(r'(cont\w*|full\w*|round|window|check|geo\w*|first)\.sh', cmd))
            if work and (OURS.match(os.readlink(f'/proc/{p}/cwd')) or OURS.search(cmd)): out[int(p)] = int(f[11]) + int(f[12])
        except (OSError, ValueError): pass
    return out

def cpus():
    r = {}          # per thread: total, idle, nice (= our runs), everything else
    for l in open('/proc/stat'):
        if re.match(r'cpu\d', l): f = l.split(); v = list(map(int, f[1:9])); r[int(f[0][3:])] = (sum(v), v[3] + v[4], v[1])
    return r

last = None
while True:
    c0 = cpus(); time.sleep(4); c1 = cpus(); b = procs()
    tot = {c: max(1, c1[c][0] - c0[c][0]) for c in c1}
    idle = {c: (c1[c][1] - c0[c][1]) / tot[c] for c in c1}; ours = {c: (c1[c][2] - c0[c][2]) / tot[c] for c in c1}
    other = {c: max(0, 1 - idle[c] - ours[c]) for c in c1}; others = sum(other.values())
    n = N          # all threads (user request 2026-12-26); niceness 10+ lets everything else go first
    s = set(sorted(range(N), key=lambda c: (other[c] - (0.3 if last and c in last else 0), c))[:n])
    for p in b:
        try:
            for t in os.listdir(f'/proc/{p}/task'):      # every thread: a pool's workers pass their own setting on to the bots
                t = int(t)
                if os.sched_getaffinity(t) != s: os.sched_setaffinity(t, s)
                if os.getpriority(os.PRIO_PROCESS, t) < 10: os.setpriority(os.PRIO_PROCESS, t, 10)
        except OSError: pass
    last = s
    with open(RUNS + 'CPUS.tmp', 'w') as f: f.write(','.join(map(str, sorted(s))) + '\n')
    os.replace(RUNS + 'CPUS.tmp', RUNS + 'CPUS')
    with open(RUNS + 'CPU_NOW', 'w') as f: f.write(f'{time.strftime("%H:%M:%S")} threads={n} ours={sum(ours.values()):.1f} others={others:.1f} idle={sum(idle.values()):.1f} processes={len(b)}\n')
    time.sleep(16)
