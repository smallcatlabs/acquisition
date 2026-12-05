#!/usr/bin/env python3
"""Whole-process timing of the projection PoC, start to exit, same method as tools/ask-times.py."""
import os, subprocess, time, statistics, sys, json
P=os.environ.get('HINDSIGHT_DIR', os.path.expanduser('~/.cache/acq-investigation')) + '/target-poc/release/proj'
W=os.environ.get('HINDSIGHT_DIR', os.path.expanduser('~/.cache/acq-investigation')) + '/worlds'
TOT=os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../crates/acquisition-search/reference/totals-v6.toml')
for n in sys.argv[1:]:
    F=f'{W}/w{n}/mock/Bench_0001.db'; C=f'{W}/proj-{n}.db'
    for f in (C, C+'-wal', C+'-shm'):
        subprocess.run(['rm','-f',f])
    t=time.perf_counter(); subprocess.run([P,'query',F,C,'all',TOT],capture_output=True)
    print(f'{n:>7} | first ask ever (builds every segment)    | {(time.perf_counter()-t)*1000:7.0f} ms')
    for q in ['all','life90','eleres80','rare84','regex']:
        cmd=[P,'query',F,C,q,TOT,'rows']
        ts=[]
        for i in range(12):
            t=time.perf_counter(); r=subprocess.run(cmd,capture_output=True); ts.append((time.perf_counter()-t)*1000)
        m=json.loads(r.stdout.splitlines()[0])['matched']
        r=subprocess.run(['/usr/bin/time','-f','%M',*cmd],capture_output=True)
        rss=int(r.stderr.strip().splitlines()[-1])/1024
        print(f'{n:>7} | {q:38} | median {statistics.median(ts[1:]):7.1f} ms | peak RSS {rss:6.1f} MB | matched {m}')
    r=subprocess.run([P,'touch',F,C,'x'],capture_output=True,text=True); print(f'{n:>7} | incremental: {r.stdout.strip()}')
