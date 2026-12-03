#!/usr/bin/env python3
"""Time the existing release `acq search`, process start to exit (the project's
own M3 method), over the synthetic worlds. Mock provider, no daemon contact."""
import os, subprocess, time, statistics, json, sys, resource
T = os.environ.get('HINDSIGHT_DIR', os.path.expanduser('~/.cache/acq-investigation')) + '/target-orig/release/acq'
W = os.environ.get('HINDSIGHT_DIR', os.path.expanduser('~/.cache/acq-investigation')) + '/worlds'
QUERIES = [
    ('empty query (load only)', []),
    ('line("# to maximum Life" arg1>=90)', ['"# to maximum Life">=90']),
    ('pseudo.total_ele_res>=80', ['pseudo.total_ele_res>=80']),
    ('rarity=rare ilvl>=84', ['rarity=rare ilvl>=84']),
    ('text~"explo(de|sion)s?"', ['text~"explo(de|sion)s?"']),
    ('--count class', ['--count', 'class']),
]
out = {}
for n in sys.argv[1:]:
    env = dict(os.environ, ACQ_PROVIDER='mock', ACQ_NO_SPAWN='1', ACQ_NO_KEYRING='1',
               ACQ_STORE_DIR=f'{W}/w{n}', ACQ_LOG_DIR=os.environ.get('HINDSIGHT_DIR', os.path.expanduser('~/.cache/acq-investigation')) + '/logs')
    env.pop('ACQ_GGG', None)
    for name, args in QUERIES:
        cmd = [T, '--json', 'search', '--realm', 'pc', '--limit', '10'] + args
        ts, total = [], None
        for i in range(8):
            t = time.perf_counter()
            r = subprocess.run(cmd, env=env, capture_output=True)
            ts.append((time.perf_counter() - t) * 1000)
            if r.returncode != 0:
                print('FAILED', name, r.stdout[:300], r.stderr[:300]); break
            if total is None:
                j = json.loads(r.stdout)
                total = j.get('total', j.get('view', {}))
                total = total if isinstance(total, (int, dict)) else str(total)[:60]
        # peak RSS of one run
        r = subprocess.run(['/usr/bin/time', '-f', '%M', *cmd], env=env, capture_output=True)
        rss = int(r.stderr.strip().splitlines()[-1]) / 1024
        warm = sorted(ts[1:])
        out[(n, name)] = (ts[0], statistics.median(warm), rss, total)
        tt = total if isinstance(total, int) else json.dumps(total)[:70]
        print(f'{n:>7} | {name:38} | first {ts[0]:7.0f} ms | warm median {statistics.median(warm):7.0f} ms | peak RSS {rss:6.0f} MB | total {tt}')
