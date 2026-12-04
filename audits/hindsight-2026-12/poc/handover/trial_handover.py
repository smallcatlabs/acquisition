#!/usr/bin/env python3
"""Trial of the hand-over under kills (roadmap/briefs/hindsight-4-design.md,
doubt 3): many prototype processes against the bucketed mock, some SIGKILLed
and some sent SIGINT while a response is in flight, counted from the mock's
log and from the processes' own.

Scenarios, each in a fresh world and a fresh mock:
  main      ten processes, two kills and two interrupts landed mid-send, in
            the design's arm and in the three control arms (trust-held,
            no-lock, no-pad), the same plan drawn from the same seed
  edge      three processes; the GET that fills the long window is held in
            flight and its sender killed. Built to make trust-held's fault
            show: designed from the analysis, before any run.
  foreign   a prototype run, then a holder that takes the lock and writes its
            pid as the daemon does and sends without touching the hand-over,
            then a prototype run, which must start a lifetime and probe.

Usage: python3 -I trial_handover.py [--seed S] [--runs R] [--edge-runs E] [--keep]
Exit status 1 if any check of the design's arm fails.
"""
import argparse, collections, fcntl, json, os, random, shutil, signal, subprocess, sys, tempfile, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
BIN = os.environ.get('HANDOVER_BIN', os.path.join(HERE, 'target', 'release', 'handover'))
DIV, ROUTE = 20.0, 'stash'
LONG = 300 / DIV                              # the long window, true span
CYCLE = (300 + 60) / DIV + 1 / DIV            # the long window as a padded client waits it
OPEN = urllib.request.build_opener(urllib.request.ProxyHandler({})).open   # loopback, never a proxy
def bnow(): return time.clock_gettime(time.CLOCK_BOOTTIME)

class World:
    def __init__(self, arm, control, seed):
        self.arm, self.control, self.seed = arm, control, seed
        self.jitter = random.Random(seed * 7919 + 1)
        self.dir = tempfile.mkdtemp(prefix=f"handover-{arm.replace(' ', '-')}-{seed}-")
        self.mock = subprocess.Popen([sys.executable, '-I', os.path.join(HERE, 'mock_handover.py'), '0', str(DIV), str(seed)],
                                     stdout=subprocess.PIPE, text=True)
        self.origin = '127.0.0.1:' + self.mock.stdout.readline().split()[1]
        self.procs, self.signals = {}, []

    def ask(self, path):
        with OPEN(f'http://{self.origin}{path}', timeout=10) as r: return json.loads(r.read() or b'{}')

    def start(self, who, n):
        args = [BIN, self.dir, self.origin, str(DIV), who, ROUTE, str(n)] + (['--control', self.control] if self.control else [])
        with open(os.path.join(self.dir, f'{who}.err'), 'w') as err:
            self.procs[who] = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=err)

    def signal_in_flight(self, kind, who, pid, deadline):
        """Send the signal once a GET from `pid` is counted and not yet answered."""
        p = self.procs[who]
        while bnow() < deadline and p.poll() is None:
            if any(e['pid'] == pid and e['extra'] > 0 for e in self.ask('/_inflight')):   # the held one
                time.sleep(self.jitter.uniform(0.05, 0.3))       # the answer is held 0.6 s
                t = bnow(); p.send_signal(signal.SIGKILL if kind == 'kill' else signal.SIGINT)
                self.signals.append({'kind': kind, 'who': who, 'pid': pid, 't': t})
                return True
            time.sleep(0.01)
        return False

    def land(self, kind, who):
        pid = str(self.procs[who].pid)
        self.ask(f'/_delay/{pid}/0.6')
        if not self.signal_in_flight(kind, who, pid, bnow() + 40):
            self.ask(f'/_delay/{pid}/0')
            self.signals.append({'kind': kind, 'who': who, 'pid': pid, 't': None})

    def finish(self, limit=300):
        deadline = bnow() + limit
        while bnow() < deadline and any(p.poll() is None for p in self.procs.values()): time.sleep(0.2)
        self.stuck = [w for w, p in self.procs.items() if p.poll() is None]
        for w in self.stuck: self.procs[w].kill(); self.procs[w].wait()
        self.stats = self.ask('/_stats')
        self.mock.kill(); self.mock.wait()
        self.events = []
        path = os.path.join(self.dir, 'events.log')
        for line in (open(path).read().splitlines() if os.path.exists(path) else []):
            t, pid, who, ev, *kv = line.split(' ')
            self.events.append(dict([x.split('=', 1) for x in kv], t=float(t), pid=pid, who=who, ev=ev))
        self.events.sort(key=lambda e: e['t'])
        self.errs = {w: open(os.path.join(self.dir, f'{w}.err')).read().strip() for w in self.procs}

def schedule_main(w):
    r = random.Random(w.seed)                        # the plan: the same in every arm for one seed
    first = [r.randint(6, 12) for _ in range(5)]
    actions = ['kill', 'kill', 'int', 'int']; r.shuffle(actions)
    picks = [r.random() for _ in actions]; gaps = [r.uniform(0.5, 4) for _ in actions]
    later = [r.randint(4, 10) for _ in actions]; spare = [r.randint(4, 10) for _ in actions]
    last = r.randint(4, 10); lead = r.uniform(1, 3)
    for k, n in enumerate(first): w.start(f'p{k + 1}', n)
    time.sleep(lead)
    for j, (a, pick, gap, n) in enumerate(zip(actions, picks, gaps, later)):
        done = {s['who'] for s in w.signals}
        live = [x for x, p in w.procs.items() if p.poll() is None and x not in done]
        if not live:                                 # every sender gone: one more, to be the target
            w.start(f'r{j + 1}', spare[j]); live = [f'r{j + 1}']
        w.land(a, live[int(pick * len(live))])
        w.start(f'q{j + 1}', n)
        time.sleep(gap)
    w.start('z1', last)

def schedule_edge(w):
    w.ask('/_delayfill/0.6')
    for k in range(3): w.start(f'e{k + 1}', 15)
    deadline = bnow() + 60
    while bnow() < deadline:
        fill = [e for e in w.ask('/_inflight') if e['fill']]
        if fill:
            who = next(x for x, p in w.procs.items() if str(p.pid) == fill[0]['pid'])
            w.signal_in_flight('kill', who, fill[0]['pid'], deadline)
            break
        time.sleep(0.01)
    else:
        w.signals.append({'kind': 'kill', 'who': None, 'pid': None, 't': None})
    w.start('e4', 5)

def schedule_foreign(w):
    w.start('a', 3); w.procs['a'].wait()
    fd = os.open(os.path.join(w.dir, 'ggg.lock'), os.O_RDWR | os.O_CREAT, 0o644)
    fcntl.flock(fd, fcntl.LOCK_EX)                   # as the daemon's Lock::acquire: flock, truncate, pid
    os.ftruncate(fd, 0); os.pwrite(fd, f'{os.getpid()}\n'.encode(), 0)
    for i in range(5): w.ask(f'/{ROUTE}/foreign/{os.getpid()}/{i}')
    os.close(fd)
    w.start('b', 3)

def analyse(w):
    ev, st = w.events, w.stats
    landed, problems = {'kill': [], 'int': []}, []
    for s in w.signals:
        if s['t'] is None:
            problems.append(f"{s['kind']} on {s['who']}: no GET of its came in flight, so no signal was sent"); continue
        mine = [e for e in ev if e['pid'] == s['pid']]
        flight = [g for g in st['gets_log'] if g['pid'] == s['pid'] and g['arrive'] < s['t'] < (g['done'] or 1e18)]
        if not flight:
            problems.append(f"{s['kind']} on {s['who']}: the mock had no GET of its in flight at the signal"); continue
        i = flight[0]['i']
        sent = any(e['ev'] == 'get-sent' and e['i'] == i for e in mine)
        done = [e for e in mine if e['ev'] == 'get-done' and e['i'] == i]
        if s['kind'] == 'kill':
            ok = sent and not done and not any(e['ev'] == 'exit' for e in mine)
        else:
            intr = [e for e in mine if e['ev'] == 'interrupt']
            ok = (sent and done and intr and intr[0]['drained'] == i
                  and s['t'] - 0.01 <= float(intr[0]['at']) <= done[0]['t']
                  and any(e['ev'] == 'exit' and e['how'] == 'interrupted' for e in mine)
                  and not any(e['ev'] == 'get-sent' and e['t'] > done[0]['t'] for e in mine))
        if ok: landed[s['kind']].append(s)
        else: problems.append(f"{s['kind']} on {s['who']} at GET {i}: the process's log does not show it landed mid-send")
    lives = [e for e in ev if e['ev'] == 'lifetime-new']
    # each lifetime after the first is matched to the latest landed kill before it, one to one
    kills_t = sorted(s['t'] for s in landed['kill']); used, unexplained = set(), []
    for e in lives[1:]:
        before = [t for t in kills_t if t < e['t'] and t not in used]
        if before and not any(l['t'] > before[-1] and l['t'] < e['t'] for l in lives): used.add(before[-1])
        else: unexplained.append(f"{e['who']} reason={e['reason']}")
    # after each landed kill, the next sender's first act is a new lifetime
    not_next = []
    for t in kills_t:
        nxt = next((e for e in ev if e['t'] > t and e['ev'] in ('get-sent', 'lifetime-new', 'probe')), None)
        if not (nxt and nxt['ev'] == 'lifetime-new' and nxt['reason'] == 'held'): not_next.append(t)
    served = sorted(g['arrive'] for g in st['gets_log'] if g['code'] == 200)
    worst = max((sum(1 for u in served if t - LONG < u <= t) for t in served), default=0)
    span = served[-1] - served[0] if len(served) > 1 else 0
    bad_exit = [f"{x} rc={p.returncode}" for x, p in w.procs.items()
                if p.returncode != (-9 if any(s['who'] == x for s in landed['kill']) else 0)]
    return dict(arm=w.arm, seed=w.seed, procs=len(w.procs),
                kills_sent=sum(1 for s in w.signals if s['kind'] == 'kill' and s['t']), kills=len(landed['kill']),
                ints_sent=sum(1 for s in w.signals if s['kind'] == 'int' and s['t']), ints=len(landed['int']),
                lifetimes=len(lives), reasons=dict(collections.Counter(e['reason'] for e in lives)),
                probes=sum(1 for e in ev if e['ev'] == 'probe'), heads=st['heads'], gets=st['gets'],
                served=st['served'][ROUTE], violations=st['violations'], worst=worst, inflight=st['max_in_flight'],
                rate=(len(served) - 1) / span if span else 0.0, span=span,
                problems=problems, unexplained=unexplained, not_next=not_next,
                stuck=w.stuck, errs={k: v for k, v in w.errs.items() if v}, bad_exit=bad_exit, events=ev, dir=w.dir)

def checks_design(a):
    """The design's arm of `main` and `edge`: what doubt 3 asks."""
    return [
        ('zero violations at the mock', a['violations'] == 0),
        ('every signal landed mid-send (mock and process logs)', not a['problems'] and a['kills'] == a['kills_sent'] and a['ints'] == a['ints_sent']),
        ('lifetimes = 1 + kills landed', a['lifetimes'] == 1 + a['kills']),
        ('reasons: the first no-handover, every other held', a['reasons'] == ({'no-handover': 1, 'held': a['kills']} if a['kills'] else {'no-handover': 1})),
        ('each later lifetime follows a landed kill, none an interrupt or an exit', not a['unexplained']),
        ("after each kill the next sender's first act is a new lifetime", not a['not_next']),
        ('HEADs at the mock = lifetimes = probes logged', a['heads'] == a['lifetimes'] == a['probes']),
        ('no process stuck, crashed or exiting wrong', not a['stuck'] and not a['errs'] and not a['bad_exit']),
    ]

def checks_foreign(a):
    lives = [e for e in a['events'] if e['ev'] == 'lifetime-new']
    probe_b = [e for e in a['events'] if e['ev'] == 'probe' and e['who'] == 'b']
    long_seen = int(probe_b[0]['state'].split(',')[1].split(':')[0]) if probe_b else -1
    return [
        ('reasons: no-handover, then pid-mismatch', [e['reason'] for e in lives] == ['no-handover', 'pid-mismatch']
         and lives[1]['who'] == 'b'),
        ('HEADs at the mock = 2 = probes logged', a['heads'] == 2 == a['probes']),
        (f"b's probe saw the foreign GETs (long window count {long_seen} >= 8)", long_seen >= 8),
        ('zero violations at the mock', a['violations'] == 0),
        ('no process crashed', not a['errs'] and not a['bad_exit']),
    ]

def run(arm, control, seed, schedule):
    w = World(arm, control, seed)
    try:
        schedule(w); w.finish()
    except BaseException:
        w.mock.kill(); [p.kill() for p in w.procs.values()]; raise
    return analyse(w)

def line(a):
    return (f"{a['arm']:<18} seed {a['seed']:<7} procs {a['procs']:>2}  kills {a['kills']}/{a['kills_sent']}  ints {a['ints']}/{a['ints_sent']}"
            f"  lifetimes {a['lifetimes']:>2}  HEADs {a['heads']:>2}  probes {a['probes']:>2}  GETs {a['gets']:>3} served {a['served']:>3}"
            f"  violations {a['violations']:>2}  most-in-flight {a['inflight']}  worst-15s {a['worst']:>2}/30  {a['rate']:.2f}/s over {a['span']:.0f}s  reasons {a['reasons']}")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--seed', type=int, default=random.SystemRandom().randrange(10**6))
    ap.add_argument('--runs', type=int, default=3); ap.add_argument('--edge-runs', type=int, default=3)
    ap.add_argument('--keep', action='store_true')
    o = ap.parse_args()
    if not os.path.exists(BIN): sys.exit(f'no binary at {BIN}: cargo build --release --manifest-path {HERE}/Cargo.toml')
    print(f'seed {o.seed}  (rerun: python3 -I {sys.argv[0]} --seed {o.seed} --runs {o.runs} --edge-runs {o.edge_runs})')
    print(f'time divided by {DIV:g}; a padded client sustains {30 / CYCLE:.2f}/s after its first burst of 30\n', flush=True)
    arms = [('main', None), ('main trust-held', 'trust-held'), ('main no-lock', 'no-lock'), ('main no-pad', 'no-pad')]
    jobs = [(name, c, o.seed + k, schedule_main) for k in range(o.runs) for name, c in arms]
    jobs += [(name, c, o.seed + 1000 + k, schedule_edge) for k in range(o.edge_runs) for name, c in [('edge', None), ('edge trust-held', 'trust-held')]]
    jobs += [('foreign', None, o.seed + 2000, schedule_foreign)]
    with ThreadPoolExecutor(4) as pool:   # one seed's four arms at once, each its own world and mock
        results = list(pool.map(lambda j: run(*j), jobs))
    failed = False
    for a in results:
        print(line(a))
        notes = a['problems'] + [f"lifetime that follows no landed kill: {u}" for u in a['unexplained'] if a['arm'] != 'foreign'] \
            + [f'stuck: {a["stuck"]}'] * bool(a['stuck']) + [f'stderr {k}: {v[:300]}' for k, v in a['errs'].items()] + [f'exit: {x}' for x in a['bad_exit']]
        for p in notes[:6]: print(f'    note: {p}')
        if len(notes) > 6: print(f'    note: ... and {len(notes) - 6} more')
        cs = checks_design(a) if a['arm'] in ('main', 'edge') else checks_foreign(a) if a['arm'] == 'foreign' else []
        bad = [n for n, ok in cs if not ok]
        if cs: print(f"    {'PASS' if not bad else 'FAIL'}: " + ('; '.join(bad) if bad else f'{len(cs)} checks'))
        failed |= bool(bad)
        if not bad and not o.keep: shutil.rmtree(a['dir'], ignore_errors=True)
        else: print(f"    world kept: {a['dir']}")
    print('\nper arm, summed over its runs:')
    print(f"{'arm':<18} runs procs kills ints lifetimes HEADs  GETs served violations")
    for name in dict.fromkeys(a['arm'] for a in results):
        rs = [a for a in results if a['arm'] == name]
        s = lambda k: sum(a[k] for a in rs)
        print(f"{name:<18} {len(rs):>4} {s('procs'):>5} {s('kills'):>5} {s('ints'):>4} {s('lifetimes'):>9} {s('heads'):>5} {s('gets'):>5} {s('served'):>6} {s('violations'):>10}"
              f"   violations per run {[a['violations'] for a in rs]}")
    print('\nRESULT:', 'FAIL' if failed else 'PASS', '(checks run on main, edge and foreign; the control arms are reported, not checked)')
    sys.exit(1 if failed else 0)

main()
