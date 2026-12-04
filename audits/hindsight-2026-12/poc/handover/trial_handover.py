#!/usr/bin/env python3
"""Trial of the hand-over under kills (roadmap/briefs/hindsight-4-design.md,
doubt 3): many prototype processes against the bucketed mock, some SIGKILLed
and some sent SIGINT at points the trial proves they reached, counted from the
mock's log and from the processes' own.

Scenarios, each in a fresh world and a fresh mock. The first three are the
first trial's, unchanged; the rest add the block, the rotating token, a second
route and a kill inside the lock before `held`.

  main         ten processes, two kills and two interrupts landed mid-send, in
               the design's arm and in the three control arms (trust-held,
               no-lock, no-pad), the same plan drawn from the same seed
  edge         three processes; the GET that fills the long window is held in
               flight and its sender killed (control: trust-held)
  foreign      a prototype run, then a holder that takes the lock and writes its
               pid as the daemon does and sends without touching the hand-over,
               then a prototype run, which must start a lifetime and probe
  block-live   P1. Tokens on. A kill mid-send, then the mock blocks; the
               receiver of the first block answer lives. Then processes started
               after it, one killed holding the lock. Prediction: 0 requests
               after the first block answer. (control: no-mark-check)
  block-gap    P2. The receiver of the first block answer is paused after the
               answer and before the mark, and killed there. Prediction:
               exactly 1 request after it, by the next sender, which finds
               `held`, starts a lifetime and writes the mark; then 0.
  tokens       P3. Tokens on, access tokens expiring every TTL, routes mixed;
               kills mid-GET, in the lock before anything is read, before
               `held`, and an interrupt mid-GET. Prediction: 0 spent tokens presented, 0
               requests with a bad access token.
  tokens-quiet P3. Six processes at once, no kill. (control: no-reread)
  token-gap    P4. A process paused after a granted refresh and before the
               save, killed there. Prediction: exactly 1 spent token presented,
               by the next sender, which writes `login-required`; after it 0
               token requests, 0 GETs, 0 HEADs.
  token-flight P4, the same loss reached another way: the refresh is held in
               flight at the mock, after it has rotated, and its sender killed.
  routes       P5. Two routes (stash, league) with different windows, processes
               mixing them; two kills and an interrupt mid-send. Prediction: 0
               violations on either route; each lifetime probes each route it
               uses once. (control: shared-state)
  lockgap      P6. Kills after the lock is taken and before `held` is written,
               at its two ends (`after-lock`, `before-held`). Prediction: the
               next sender inherits the clean hand-over: no new lifetime, no
               probe, no violation. (control: pid-at-take, the first prototype's
               order, our pid written into the lock file as it is taken)
  revoke       Reported, not checked: tokens-quiet against a mock that revokes
               the superseded access token at each refresh.

Usage: python3 -I trial_handover.py [--seed S] [--runs R] [--edge-runs E]
                                    [--new-runs N] [--only NAME,...] [--jobs J] [--keep] [--no-build]
In the new scenarios a kill or interrupt mid-GET is aimed at whichever process
sends the next GET (the lock is not fair, and a process picked in advance can
miss the deadline); in main and edge it is aimed as the first trial aimed it.
Builds the prototype first (cargo --offline, target dir
~/.cache/acq-investigation/target-poc) unless --no-build or HANDOVER_BIN.
Exit status 1 if any check of a design arm fails or any control arm fails to
fail.
"""
import argparse, collections, fcntl, json, os, random, shutil, signal, subprocess, sys, tempfile, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
TARGET = os.path.expanduser('~/.cache/acq-investigation/target-poc')
BIN = os.environ.get('HANDOVER_BIN', os.path.join(TARGET, 'release', 'handover'))
DIV, ROUTE = 20.0, 'stash'
TTL, MARGIN = 2.0, 0.5                        # access token life and the refresh margin, real seconds
LONG = 300 / DIV                              # the long window, true span
CYCLE = (300 + 60) / DIV + 1 / DIV            # the long window as a padded client waits it
OPEN = urllib.request.build_opener(urllib.request.ProxyHandler({})).open   # loopback, never a proxy
EXIT = {'normal': 0, 'interrupted': 0, 'blocked': 3, 'login-required': 4}
def bnow(): return time.clock_gettime(time.CLOCK_BOOTTIME)
def boot_id(): return open('/proc/sys/kernel/random/boot_id').read().strip()

class World:
    def __init__(self, arm, control, seed, tokens=False, revoke=False):
        self.arm, self.control, self.seed, self.tokens = arm, control, seed, tokens
        self.jitter = random.Random(seed * 7919 + 1)
        self.dir = tempfile.mkdtemp(prefix=f"handover-{arm.replace(' ', '-')}-{seed}-")
        extra = (['--token-ttl', str(TTL)] if tokens else []) + (['--revoke-old-access'] if revoke else [])
        self.mock = subprocess.Popen([sys.executable, '-I', os.path.join(HERE, 'mock_handover.py'), '0', str(DIV), str(seed)] + extra,
                                     stdout=subprocess.PIPE, text=True)
        self.origin = '127.0.0.1:' + self.mock.stdout.readline().split()[1]
        if tokens:   # the keyring's item as a login left it: the mock's first refresh token, the access token spent
            with open(os.path.join(self.dir, 'token'), 'w') as f: f.write(f'item v1\naccess none\nrefresh r0\nboot {boot_id()}\nexpires 0\n')
        self.procs, self.signals, self.seen = {}, [], 0

    def ask(self, path):
        with OPEN(f'http://{self.origin}{path}', timeout=10) as r: return json.loads(r.read() or b'{}')

    def start(self, who, n, routes=ROUTE, pause=None):
        args = [BIN, self.dir, self.origin, str(DIV), who, routes, str(n)] + (['--control', self.control] if self.control else []) \
            + (['--tokens', str(MARGIN)] if self.tokens else [])
        env = dict(os.environ, HANDOVER_TRIAL_PAUSE=pause) if pause else None
        with open(os.path.join(self.dir, f'{who}.err'), 'w') as err:
            self.procs[who] = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=err, env=env)

    def live(self, exclude=()):
        return [x for x, p in self.procs.items() if p.poll() is None and x not in exclude]

    def signal_in_flight(self, kind, who, pid, deadline):
        """Send the signal once a GET from `pid` is counted and not yet answered."""
        p = self.procs[who]
        while bnow() < deadline and p.poll() is None:
            if any(e['pid'] == pid and e['extra'] > 0 and e.get('kind') == 'get' for e in self.ask('/_inflight')):   # the held one
                time.sleep(self.jitter.uniform(0.05, 0.3))       # the answer is held 0.6 s
                t = bnow(); p.send_signal(signal.SIGKILL if kind == 'kill' else signal.SIGINT)
                self.signals.append({'kind': kind, 'who': who, 'pid': pid, 't': t, 'point': 'mid-get'})
                return True
            time.sleep(0.01)
        return False

    def land(self, kind, who):
        pid = str(self.procs[who].pid)
        self.ask(f'/_delay/{pid}/0.6')
        if not self.signal_in_flight(kind, who, pid, bnow() + 40):
            self.ask(f'/_delay/{pid}/0')
            self.signals.append({'kind': kind, 'who': who, 'pid': pid, 't': None, 'point': 'mid-get'})

    def land_any(self, kind):
        """As `land`, aimed at whichever process sends the next GET: the lock is not
        fair, and a process picked in advance can wait longer than the deadline."""
        self.ask('/_delay/any/0.6')
        deadline = bnow() + 40
        while bnow() < deadline:
            held = [e for e in self.ask('/_inflight') if e.get('kind') == 'get' and e['extra'] > 0]
            if held:
                who = next(x for x, p in self.procs.items() if str(p.pid) == held[0]['pid'])
                if self.signal_in_flight(kind, who, held[0]['pid'], deadline): return
                break
            time.sleep(0.01)
        self.ask('/_delay/any/0')
        self.signals.append({'kind': kind, 'who': None, 'pid': None, 't': None, 'point': 'mid-get'})

    def arm_pause(self, point):
        open(os.path.join(self.dir, f'trial-arm.{point}'), 'w').close()

    def new_events(self):
        path = os.path.join(self.dir, 'events.log')
        if not os.path.exists(path): return []
        with open(path) as f: f.seek(self.seen); text = f.read()
        text = text[:text.rfind('\n') + 1]; self.seen += len(text.encode())
        return [l.split(' ') for l in text.splitlines()]

    def kill_at_pause(self, point, deadline):
        """Wait for a process to log that it paused at `point`, then SIGKILL it."""
        while bnow() < deadline:
            for l in self.new_events():
                if l[3] == 'pause' and l[4] == f'point={point}':
                    who = l[2]; time.sleep(self.jitter.uniform(0.05, 0.3))
                    t = bnow(); self.procs[who].send_signal(signal.SIGKILL)
                    self.signals.append({'kind': 'kill', 'who': who, 'pid': l[1], 't': t, 'point': point})
                    return who
            time.sleep(0.01)
        self.signals.append({'kind': 'kill', 'who': None, 'pid': None, 't': None, 'point': point})
        try: os.unlink(os.path.join(self.dir, f'trial-arm.{point}'))
        except FileNotFoundError: pass

    def kill_now(self, who):
        """A kill wherever the process is: not proved to land anywhere in particular."""
        p = self.procs[who]
        if p.poll() is None:
            t = bnow(); p.send_signal(signal.SIGKILL)
            self.signals.append({'kind': 'kill', 'who': who, 'pid': str(p.pid), 't': t, 'point': 'anywhere'})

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

# ---------------------------------------------------------------- the first trial's scenarios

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
        w.signals.append({'kind': 'kill', 'who': None, 'pid': None, 't': None, 'point': 'mid-get'})
    w.start('e4', 5)

def schedule_foreign(w):
    w.start('a', 3); w.procs['a'].wait()
    fd = os.open(os.path.join(w.dir, 'ggg.lock'), os.O_RDWR | os.O_CREAT, 0o644)
    fcntl.flock(fd, fcntl.LOCK_EX)                   # as the daemon's Lock::acquire: flock, truncate, pid
    os.ftruncate(fd, 0); os.pwrite(fd, f'{os.getpid()}\n'.encode(), 0)
    for i in range(5): w.ask(f'/{ROUTE}/foreign/{os.getpid()}/{i}')
    os.close(fd)
    w.start('b', 3)

def prove_midsend(w, s, ev, st):
    """A signal sent with one of the process's GETs held in flight: did it land there?"""
    mine = [e for e in ev if e['pid'] == s['pid']]
    flight = [g for g in st['gets_log'] if g['pid'] == s['pid'] and g['arrive'] < s['t'] < (g['done'] or 1e18)]
    if not flight: return f"{s['kind']} on {s['who']}: the mock had no GET of its in flight at the signal"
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
    return None if ok else f"{s['kind']} on {s['who']} at GET {i}: the process's log does not show it landed mid-send"

def analyse(w):
    ev, st = w.events, w.stats
    landed, problems = {'kill': [], 'int': []}, []
    for s in w.signals:
        if s['t'] is None:
            problems.append(f"{s['kind']} on {s['who']}: no GET of its came in flight, so no signal was sent"); continue
        why = prove_midsend(w, s, ev, st)
        if why: problems.append(why)
        else: landed[s['kind']].append(s)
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
    return dict(arm=w.arm, control=w.control, seed=w.seed, procs=len(w.procs),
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

# ---------------------------------------------------------------- the new scenarios

def first_procs(w, r, k, n_lo, n_hi, pause=None, routes=None):
    for j in range(k):
        w.start(f'p{j + 1}', r.randint(n_lo, n_hi), routes=routes[j % len(routes)] if routes else ROUTE, pause=pause)

def wait_for(pred, limit, step=0.02):
    deadline = bnow() + limit
    while bnow() < deadline:
        if pred(): return True
        time.sleep(step)
    return False

def schedule_block_live(w):
    r = random.Random(w.seed)
    first_procs(w, r, 5, 20, 30)
    time.sleep(r.uniform(1, 3))
    w.land_any('kill')                                                       # a lifetime ends before the block
    w.start('q1', r.randint(6, 10))
    time.sleep(r.uniform(0.5, 2))
    w.ask('/_block')
    wait_for(lambda: w.ask('/_stats')['blocked'] >= 1, 20, 0.05)
    wait_for(lambda: os.path.exists(os.path.join(w.dir, 'block')), 3)
    w.start('q2', 5, pause='after-lock:3'); w.start('q3', 5, pause='after-lock:3')
    w.arm_pause('after-lock'); w.kill_at_pause('after-lock', bnow() + 40)    # killed holding the lock, after the block
    time.sleep(r.uniform(0.2, 1))
    live = w.live()
    if live: w.kill_now(live[int(r.random() * len(live))])
    w.start('q4', 5)

def schedule_block_gap(w):
    r = random.Random(w.seed)
    first_procs(w, r, 5, 20, 30, pause='block-unmarked:4')
    time.sleep(r.uniform(1, 3))
    w.arm_pause('block-unmarked'); w.ask('/_block')
    w.kill_at_pause('block-unmarked', bnow() + 40)
    time.sleep(0.3)
    w.start('q1', 5); w.start('q2', 5)
    time.sleep(r.uniform(0.5, 1.5))
    live = w.live()
    if live: w.kill_now(live[int(r.random() * len(live))])

def schedule_tokens(w):
    r = random.Random(w.seed)
    pause = 'after-lock:3,before-held:3'
    first_procs(w, r, 5, 8, 14, pause=pause, routes=PATTERNS)
    actions = ['kill', 'kill', 'after-lock', 'before-held', 'int']; r.shuffle(actions)
    time.sleep(r.uniform(1, 3))
    for j, a in enumerate(actions):
        done = {s['who'] for s in w.signals}
        if a in ('kill', 'int'):
            if not w.live(done): w.start(f'r{j + 1}', r.randint(4, 10), pause=pause)
            w.land_any(a)
        else:
            if not w.live(done): w.start(f'r{j + 1}', r.randint(4, 10), pause=pause)
            w.arm_pause(a); w.kill_at_pause(a, bnow() + 40)
        w.start(f'q{j + 1}', r.randint(4, 10), pause=pause)
        time.sleep(r.uniform(0.5, 3))
    w.start('z1', r.randint(4, 10))

def schedule_tokens_quiet(w):
    r = random.Random(w.seed)
    first_procs(w, r, 6, 10, 14, routes=PATTERNS)

def schedule_token_gap(w):
    r = random.Random(w.seed)
    first_procs(w, r, 5, 20, 30, pause='token-unsaved:4')
    time.sleep(r.uniform(2, 5))
    w.arm_pause('token-unsaved'); w.kill_at_pause('token-unsaved', bnow() + 40)
    time.sleep(0.3)
    w.start('q1', 5)

def schedule_token_flight(w):
    r = random.Random(w.seed)
    first_procs(w, r, 5, 20, 30)
    time.sleep(r.uniform(2, 5))
    w.ask('/_delaytoken/0.8')
    deadline = bnow() + 40
    while bnow() < deadline:
        held = [e for e in w.ask('/_inflight') if e.get('kind') == 'token' and e['extra'] > 0]
        if held:
            who = next(x for x, p in w.procs.items() if str(p.pid) == held[0]['pid'])
            time.sleep(w.jitter.uniform(0.05, 0.3))
            t = bnow(); w.procs[who].send_signal(signal.SIGKILL)
            w.signals.append({'kind': 'kill', 'who': who, 'pid': held[0]['pid'], 't': t, 'point': 'token-flight'}); break
        time.sleep(0.01)
    else:
        w.signals.append({'kind': 'kill', 'who': None, 'pid': None, 't': None, 'point': 'token-flight'})
    time.sleep(0.3)
    w.start('q1', 5)

PATTERNS = ['stash,league', 'league', 'stash', 'league,league,stash', 'stash,stash,league']

def schedule_routes(w):
    r = random.Random(w.seed)
    first_procs(w, r, 5, 15, 25, routes=PATTERNS)
    actions = ['kill', 'kill', 'int']; r.shuffle(actions)
    time.sleep(r.uniform(1, 3))
    for j, a in enumerate(actions):
        if not w.live({s['who'] for s in w.signals}): w.start(f'r{j + 1}', r.randint(6, 10), routes=r.choice(PATTERNS))
        w.land_any(a)
        w.start(f'q{j + 1}', r.randint(6, 12), routes=r.choice(PATTERNS))
        time.sleep(r.uniform(0.5, 3))
    w.start('z1', r.randint(6, 10), routes='league,stash')

def schedule_lockgap(w):
    r = random.Random(w.seed)
    pause = 'after-lock:3,before-held:3'
    first_procs(w, r, 5, 12, 18, pause=pause)
    points = ['after-lock', 'before-held']; r.shuffle(points); points += ['before-held', 'before-held']
    time.sleep(r.uniform(1.5, 3))
    for j, point in enumerate(points):
        if not w.live(): w.start(f'r{j + 1}', r.randint(6, 10), pause=pause)
        w.arm_pause(point); w.kill_at_pause(point, bnow() + 40)
        w.start(f'q{j + 1}', r.randint(4, 8), pause=pause)
        time.sleep(r.uniform(1, 3))
    w.start('z1', r.randint(4, 8))

def prove_pause(w, s, ev, st):
    """A kill sent to a process that logged a pause at `point`: did it die there?"""
    mine = [e for e in ev if e['pid'] == s['pid']]
    p = [e for e in mine if e['ev'] == 'pause' and e['point'] == s['point']]
    if len(p) != 1: return f"kill at {s['point']} on {s['who']}: {len(p)} pauses logged there"
    p = p[0]
    if not (p['t'] < s['t'] < p['t'] + float(p['secs'])): return f"kill at {s['point']} on {s['who']}: not inside the pause"
    if any(e['t'] > p['t'] for e in mine): return f"kill at {s['point']} on {s['who']}: the process logged after its pause"
    if w.procs[s['who']].returncode != -9: return f"kill at {s['point']} on {s['who']}: rc {w.procs[s['who']].returncode}"
    reqs = [g['arrive'] for g in st['gets_log'] if g['pid'] == s['pid']] + [h['t'] for h in st['heads_log'] if h['pid'] == s['pid']] \
        + [k['arrive'] for k in st['token_log'] if k['pid'] == s['pid']] + [b['t'] for b in st['block_log'] if b['pid'] == s['pid']]
    if any(t > p['t'] for t in reqs): return f"kill at {s['point']} on {s['who']}: the mock had a request of its after the pause"
    before = [e for e in mine if e['t'] < p['t']]
    last = before[-1]['ev'] if before else None
    if s['point'] == 'block-unmarked':
        if last != 'block-answer': return f"kill at block-unmarked on {s['who']}: the pause did not follow a block answer"
        if not any(b['pid'] == s['pid'] and b['done'] and b['done'] <= s['t'] for b in st['block_log']):
            return f"kill at block-unmarked on {s['who']}: the mock wrote no block answer to it before the kill"
    if s['point'] == 'token-unsaved':
        if not (last == 'refresh-done' and before[-1]['status'] == '200'): return f"kill at token-unsaved on {s['who']}: the pause did not follow a granted refresh"
        if not any(k['pid'] == s['pid'] and k['result'] == 'granted' and k['done'] and k['done'] <= s['t'] for k in st['token_log']):
            return f"kill at token-unsaved on {s['who']}: the mock granted it nothing before the kill"
    return None

def prove_token_flight(w, s, ev, st):
    mine = [e for e in ev if e['pid'] == s['pid']]
    flight = [k for k in st['token_log'] if k['pid'] == s['pid'] and k['arrive'] < s['t'] < (k['done'] or 1e18)]
    if not flight or flight[0]['result'] != 'granted': return f"kill on {s['who']}: no granted refresh of its in flight at the mock"
    if not any(e['ev'] == 'refresh-sent' for e in mine) or any(e['ev'] in ('refresh-done', 'refresh-saved', 'exit') for e in mine):
        return f"kill on {s['who']}: the process's log does not show it died with the refresh in flight"
    if w.procs[s['who']].returncode != -9: return f"kill on {s['who']}: rc {w.procs[s['who']].returncode}"
    return None

def analyse2(w):
    ev, st = w.events, w.stats
    landed, problems, unproved = [], [], []
    for s in w.signals:
        if s['t'] is None:
            problems.append(f"{s['kind']} at {s['point']}: the point was never reached, so no signal was sent"); continue
        if s['point'] == 'anywhere': unproved.append(s); continue
        why = (prove_midsend(w, s, ev, st) if s['point'] == 'mid-get' else
               prove_token_flight(w, s, ev, st) if s['point'] == 'token-flight' else prove_pause(w, s, ev, st))
        if why: problems.append(why)
        else: landed.append(s)
    killed = {s['who'] for s in w.signals if s['kind'] == 'kill' and s['t']}
    bad_exit = []
    for x, p in w.procs.items():
        exits = [e for e in ev if e['who'] == x and e['ev'] == 'exit']
        want = EXIT.get(exits[0]['how']) if exits else (-9 if x in killed else 'an exit line')
        if p.returncode != want: bad_exit.append(f'{x} rc={p.returncode} wanted {want}')
    lives = [e for e in ev if e['ev'] == 'lifetime-new']
    probes = [e for e in ev if e['ev'] == 'probe']
    count = lambda kind, point: sum(1 for s in landed if s['kind'] == kind and s['point'] == point)
    return dict(arm=w.arm, control=w.control, seed=w.seed, procs=len(w.procs), events=ev, stats=st, dir=w.dir,
                signals_sent=sum(1 for s in w.signals if s['t'] and s['point'] != 'anywhere'), landed=landed, unproved=len(unproved),
                kills=sum(1 for s in landed if s['kind'] == 'kill'), ints=sum(1 for s in landed if s['kind'] == 'int'),
                midget_kills=count('kill', 'mid-get'), gap_kills={pt: count('kill', pt) for pt in ('after-lock', 'before-held', 'block-unmarked', 'token-unsaved', 'token-flight')},
                lifetimes=len(lives), reasons=dict(collections.Counter(e['reason'] for e in lives)), lives=lives,
                probes=len(probes), heads=st['heads'], gets=st['gets'], served=sum(st['served'].values()),
                violations=st['violations'], violations_by={k: v for k, v in st['violations_by'].items() if k in ('stash', 'league')},
                token_requests=st['token_requests'], grants=st['token_grants'], spent=st['spent_presented'], unknown=st['unknown_presented'],
                bad_access=st['bad_access'], blocked=st['blocked'], after_block=st['after_block'],
                block_kinds=[{'GET': 'GET', 'HEAD': 'probe', 'POST': 'refresh'}[b['kind']] for b in st['block_log']], inflight=st['max_in_flight'],
                problems=problems, stuck=w.stuck, errs={k: v for k, v in w.errs.items() if v}, bad_exit=bad_exit)

def ok_run(a):
    return [('every signal proved to land where it was aimed', not a['problems']),
            ('no process stuck, crashed or exiting other than its log says', not a['stuck'] and not a['errs'] and not a['bad_exit'])]

def ok_tokens(a):
    return [('0 spent refresh tokens presented', a['spent'] == 0), ('0 unknown refresh tokens presented', a['unknown'] == 0),
            ('0 GETs or HEADs with a bad access token', a['bad_access'] == 0)]

def lives_follow_midget_kills(a):
    """Lifetimes = 1 + kills mid-GET, every later one `held` and the next act after such a kill."""
    ev = a['events']; kt = sorted(s['t'] for s in a['landed'] if s['kind'] == 'kill' and s['point'] == 'mid-get')
    nxt = [next((e for e in ev if e['t'] > t and e['ev'] in ('get-sent', 'lifetime-new', 'probe', 'refresh-sent')), None) for t in kt]
    return [('lifetimes = 1 + kills mid-GET', a['lifetimes'] == 1 + len(kt)),
            ('reasons: the first no-handover, every other held', a['reasons'] == ({'no-handover': 1, 'held': len(kt)} if kt else {'no-handover': 1})),
            ("after each kill mid-GET the next sender's first act is a new lifetime", all(n and n['ev'] == 'lifetime-new' and n['reason'] == 'held' for n in nxt))]

def probes_per_route(a):
    """Each (lifetime, route) a GET used was probed exactly once, before its first GET; no other probe."""
    ev = a['events']; life_of = {}
    for e in ev:   # a lifetime's id is in its probes and GETs
        if e['ev'] in ('probe', 'get-sent'): life_of.setdefault((e['life'], e['route']), []).append(e)
    bad = []
    for (life, route), es in life_of.items():
        ps = [e for e in es if e['ev'] == 'probe']; gs = [e for e in es if e['ev'] == 'get-sent']
        if len(ps) != 1: bad.append(f'{len(ps)} probes on {route} in lifetime {life}')
        elif gs and ps[0]['t'] > gs[0]['t']: bad.append(f'a GET on {route} before its probe in lifetime {life}')
    pairs = sum(1 for es in life_of.values() if any(e['ev'] == 'probe' for e in es))
    return bad, pairs

def checks_block_live(a):
    st, ev = a['stats'], a['events']
    first = st['block_log'][0]['pid'] if st['block_log'] else None
    rec = [e for e in ev if e['pid'] == first]
    lived = any(e['ev'] == 'block-marked' for e in rec) and any(e['ev'] == 'exit' and e['how'] == 'blocked' for e in rec)
    return ok_run(a) + ok_tokens(a) + [
        ('the mock blocked, and a kill mid-GET and a kill holding the lock after the block both landed',
         a['blocked'] >= 1 and a['midget_kills'] == 1 and a['gap_kills']['after-lock'] == 1),
        ('the receiver of the first block answer lived, wrote the mark and stopped', lived),
        (f"P1: 0 requests after the first block answer (saw {a['after_block']})", a['after_block'] == 0),
        ('zero violations at the mock', a['violations'] == 0)]

def checks_block_gap(a):
    st, ev = a['stats'], a['events']
    killed = next((s for s in a['landed'] if s['point'] == 'block-unmarked'), None)
    after = st['block_log'][1:]
    nxt_ok = False
    if killed and len(after) == 1:
        x = after[0]['pid']; mine = [e for e in ev if e['pid'] == x and e['t'] > killed['t']]
        life = next((e for e in mine if e['ev'] == 'lifetime-new'), None)
        nxt_ok = (after[0]['t'] > killed['t'] and life is not None and life['reason'] == 'held' and life.get('handover-pid') == killed['pid']
                  and any(e['ev'] == 'block-marked' for e in mine))
    return ok_run(a) + ok_tokens(a) + [
        ('the kill landed between the block answer and the mark', killed is not None),
        (f"P2: exactly 1 request after the first block answer (saw {a['after_block']})", a['after_block'] == 1),
        ("that request is the next sender's, which found `held`, started a lifetime and wrote the mark", nxt_ok),
        ('zero violations at the mock', a['violations'] == 0)]

def checks_tokens(a):
    return ok_run(a) + ok_tokens(a) + lives_follow_midget_kills(a) + [
        ('kills landed mid-GET (2), after the lock (1), before held (1), an interrupt mid-GET (1)',
         a['midget_kills'] == 2 and a['gap_kills']['after-lock'] == 1 and a['gap_kills']['before-held'] == 1 and a['ints'] == 1),
        (f"refreshes were exercised ({a['grants']} grants >= 3)", a['grants'] >= 3),
        ('nobody wrote login-required', not any(e['ev'] == 'login-required' for e in a['events'])),
        ('zero violations at the mock', a['violations'] == 0)]

def checks_tokens_quiet(a):
    return ok_run(a) + ok_tokens(a) + [(f"refreshes were exercised ({a['grants']} grants >= 3)", a['grants'] >= 3),
                                       ('zero violations at the mock', a['violations'] == 0)]

def checks_token_loss(a, point):
    st, ev = a['stats'], a['events']
    killed = next((s for s in a['landed'] if s['point'] == point), None)
    spent = [k for k in st['token_log'] if k['result'] == 'spent']
    good = False
    if killed and len(spent) == 1:
        sp = spent[0]
        later = lambda ts: sum(1 for t in ts if t > sp['arrive'])
        after = (later(k['arrive'] for k in st['token_log']) + later(g['arrive'] for g in st['gets_log'])
                 + later(h['t'] for h in st['heads_log']) + later(b['t'] for b in st['block_log']))
        wrote = any(e['pid'] == sp['pid'] and e['ev'] == 'login-required' for e in ev)
        good = sp['pid'] != killed['pid'] and sp['arrive'] > killed['t'] and wrote and after == 0
    return ok_run(a) + [
        (f'the kill landed at {point}', killed is not None),
        (f"P4: exactly 1 spent token presented (saw {a['spent']}), 0 unknown", a['spent'] == 1 and a['unknown'] == 0),
        ('by the next sender, which wrote login-required; then 0 token requests, 0 GETs, 0 HEADs', good),
        ('0 GETs or HEADs with a bad access token', a['bad_access'] == 0),
        ('zero violations at the mock', a['violations'] == 0)]

def checks_routes(a):
    bad, pairs = probes_per_route(a)
    return ok_run(a) + ok_tokens(a) + lives_follow_midget_kills(a) + [
        ('two kills and an interrupt landed mid-GET', a['midget_kills'] == 2 and a['ints'] == 1),
        (f"P5: 0 violations on either route {a['violations_by']}", a['violations'] == 0),
        ('P5: each lifetime probed each route it used once, before its first GET there, and no route twice' + (f" ({'; '.join(bad[:3])})" if bad else ''), not bad),
        (f"HEADs at the mock = probes logged = (lifetime, route) pairs ({a['heads']}, {a['probes']}, {pairs})", a['heads'] == a['probes'] == pairs)]

def checks_lockgap(a):
    return ok_run(a) + ok_tokens(a) + [
        ('kills landed after the lock (1) and before held (3)', a['gap_kills']['after-lock'] == 1 and a['gap_kills']['before-held'] == 3),
        (f"P6: one lifetime only, the first (saw {a['reasons']})", a['reasons'] == {'no-handover': 1}),
        (f"P6: one probe (HEADs {a['heads']}, probes {a['probes']})", a['heads'] == a['probes'] == 1),
        ('P6: zero violations at the mock', a['violations'] == 0)]

# A control arm fails as expected when this holds of its runs.
def any_design_check_fails(checks):
    return lambda rs: (all(any(not ok for _, ok in checks(a)) for a in rs), 'a design check failed in every run')

CONTROLS = {
    ('main', 'trust-held'): any_design_check_fails(checks_design),
    ('main', 'no-lock'): any_design_check_fails(checks_design),
    ('main', 'no-pad'): lambda rs: (sum(a['violations'] for a in rs) > 0, 'violations > 0 over its runs'),
    ('edge', 'trust-held'): lambda rs: (sum(a['violations'] for a in rs) > 0, 'violations > 0 over its runs'),
    ('block-live', 'no-mark-check'): lambda rs: (all(a['after_block'] >= 2 for a in rs), 'requests after the first block answer >= 2 in every run'),
    ('tokens-quiet', 'no-reread'): lambda rs: (all(a['spent'] >= 1 for a in rs), 'spent tokens presented >= 1 in every run'),
    ('routes', 'shared-state'): lambda rs: (all(any(not ok for n, ok in checks_routes(a) if n.startswith('P5')) for a in rs), 'a P5 check failed in every run'),
    ('lockgap', 'pid-at-take'): lambda rs: (all(a['reasons'].get('pid-mismatch', 0) >= 1 for a in rs), 'a lifetime started as pid-mismatch in every run'),
}

# name: (schedule, tokens, design checks or None for reported only, analysis, controls)
SCEN = {
    'main': (schedule_main, False, checks_design, analyse, ['trust-held', 'no-lock', 'no-pad']),
    'edge': (schedule_edge, False, checks_design, analyse, ['trust-held']),
    'foreign': (schedule_foreign, False, checks_foreign, analyse, []),
    'block-live': (schedule_block_live, True, checks_block_live, analyse2, ['no-mark-check']),
    'block-gap': (schedule_block_gap, True, checks_block_gap, analyse2, []),
    'tokens': (schedule_tokens, True, checks_tokens, analyse2, []),
    'tokens-quiet': (schedule_tokens_quiet, True, checks_tokens_quiet, analyse2, ['no-reread']),
    'token-gap': (schedule_token_gap, True, lambda a: checks_token_loss(a, 'token-unsaved'), analyse2, []),
    'token-flight': (schedule_token_flight, True, lambda a: checks_token_loss(a, 'token-flight'), analyse2, []),
    'routes': (schedule_routes, True, checks_routes, analyse2, ['shared-state']),
    'lockgap': (schedule_lockgap, True, checks_lockgap, analyse2, ['pid-at-take']),
    'revoke': (schedule_tokens_quiet, True, None, analyse2, []),
}

def run(name, control, seed):
    schedule, tokens, _, an, _ = SCEN[name]
    w = World(f'{name} {control}' if control else name, control, seed, tokens=tokens, revoke=(name == 'revoke'))
    w.scenario = name
    try:
        schedule(w); w.finish()
    except BaseException:
        w.mock.kill(); [p.kill() for p in w.procs.values()]; raise
    a = an(w); a['scenario'] = name
    return a

def line(a):
    if 'stats' not in a:
        return (f"{a['arm']:<18} seed {a['seed']:<7} procs {a['procs']:>2}  kills {a['kills']}/{a['kills_sent']}  ints {a['ints']}/{a['ints_sent']}"
                f"  lifetimes {a['lifetimes']:>2}  HEADs {a['heads']:>2}  probes {a['probes']:>2}  GETs {a['gets']:>3} served {a['served']:>3}"
                f"  violations {a['violations']:>2}  most-in-flight {a['inflight']}  worst-15s {a['worst']:>2}/30  {a['rate']:.2f}/s over {a['span']:.0f}s  reasons {a['reasons']}")
    gk = ' '.join(f'{k}:{v}' for k, v in a['gap_kills'].items() if v)
    return (f"{a['arm']:<26} seed {a['seed']:<7} procs {a['procs']:>2}  proved {len(a['landed'])}/{a['signals_sent']} (kills mid-GET {a['midget_kills']}"
            f"{' ' + gk if gk else ''}, ints {a['ints']}) unproved kills {a['unproved']}  lifetimes {a['lifetimes']:>2}  HEADs {a['heads']:>2}  probes {a['probes']:>2}"
            f"  GETs {a['gets']:>3} served {a['served']:>3}  violations {a['violations']} {a['violations_by']}  token reqs {a['token_requests']}"
            f" grants {a['grants']} spent {a['spent']} unknown {a['unknown']} bad-access {a['bad_access']}  blocked {a['blocked']} after-block {a['after_block']}"
            f"{' ' + str(a['block_kinds']) if a['block_kinds'] else ''}"
            f"  reasons {a['reasons']}")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--seed', type=int, default=random.SystemRandom().randrange(10**6))
    ap.add_argument('--runs', type=int, default=3); ap.add_argument('--edge-runs', type=int, default=3)
    ap.add_argument('--new-runs', type=int, default=2, help='runs of each new scenario and its controls')
    ap.add_argument('--only', default='', help='comma-separated scenario names')
    ap.add_argument('--jobs', type=int, default=8); ap.add_argument('--keep', action='store_true')
    ap.add_argument('--no-build', action='store_true')
    o = ap.parse_args()
    t0 = time.monotonic()
    if not o.no_build and 'HANDOVER_BIN' not in os.environ:
        subprocess.run(['cargo', 'build', '--release', '--offline', '--quiet', '--manifest-path', os.path.join(HERE, 'Cargo.toml'),
                        '--target-dir', TARGET], check=True)
    if not os.path.exists(BIN): sys.exit(f'no binary at {BIN}')
    only = set(filter(None, o.only.split(',')))
    if only - set(SCEN): sys.exit(f'unknown scenario: {only - set(SCEN)}')
    print(f'seed {o.seed}  (rerun: python3 -I {sys.argv[0]} --seed {o.seed} --runs {o.runs} --edge-runs {o.edge_runs} --new-runs {o.new_runs}'
          + (f' --only {o.only}' if o.only else '') + ')')
    print(f'time divided by {DIV:g}; a padded client sustains {30 / CYCLE:.2f}/s on stash after its first burst of 30; access tokens live {TTL:g} s, refreshed {MARGIN:g} s before\n', flush=True)
    jobs = []
    for k, (name, (_, _, _, _, controls)) in enumerate(SCEN.items()):
        if only and name not in only: continue
        runs = o.runs if name == 'main' else o.edge_runs if name == 'edge' else 1 if name in ('foreign', 'revoke') else o.new_runs
        base = o.seed + (0 if name == 'main' else 1000 if name == 'edge' else 2000 if name == 'foreign' else 1000 * (k + 1))
        jobs += [(name, c, base + j) for j in range(runs) for c in [None] + controls]
    with ThreadPoolExecutor(o.jobs) as pool:   # each world its own dir and mock
        results = list(pool.map(lambda j: run(*j), jobs))
    failed = []
    for a in results:
        print(line(a))
        notes = a['problems'] + [f"lifetime that follows no landed kill: {u}" for u in a.get('unexplained', []) if a['arm'] != 'foreign'] \
            + [f'stuck: {a["stuck"]}'] * bool(a['stuck']) + [f'stderr {k}: {v[:300]}' for k, v in a['errs'].items()] + [f'exit: {x}' for x in a['bad_exit']]
        for p in notes[:6]: print(f'    note: {p}')
        if len(notes) > 6: print(f'    note: ... and {len(notes) - 6} more')
        checks = SCEN[a['scenario']][2]
        cs = checks(a) if checks else []
        bad = [n for n, ok in cs if not ok]
        if a['control'] is None and cs:
            print(f"    {'PASS' if not bad else 'FAIL'}: " + ('; '.join(bad) if bad else f'{len(cs)} checks'))
            if bad: failed.append(f"{a['arm']} seed {a['seed']}")
        elif a['control'] is not None and cs:
            print(f"    control; design checks failing: {'; '.join(bad) if bad else 'none'}")
        if (not bad or a['control'] is not None) and not o.keep: shutil.rmtree(a['dir'], ignore_errors=True)
        else: print(f"    world kept: {a['dir']}")
    print('\ncontrol arms (each must fail):')
    for (name, control), expect in CONTROLS.items():
        rs = [a for a in results if a['scenario'] == name and a['control'] == control]
        if not rs: continue
        ok, what = expect(rs)
        print(f"  {name + ' ' + control:<26} {'FAILED AS IT MUST' if ok else 'DID NOT FAIL'}: {what}")
        if not ok: failed.append(f'control {name} {control} did not fail')
    print('\nper arm, summed over its runs:')
    print(f"{'arm':<26} runs procs proved kills ints lifetimes HEADs  GETs served violations spent bad-access after-block")
    for name in dict.fromkeys(a['arm'] for a in results):
        rs = [a for a in results if a['arm'] == name]
        s = lambda k: sum(a.get(k, 0) for a in rs)
        proved = sum(len(a['landed']) if 'landed' in a else a['kills'] + a['ints'] for a in rs)
        sent = sum(a['signals_sent'] if 'landed' in a else a['kills_sent'] + a['ints_sent'] for a in rs)
        print(f"{name:<26} {len(rs):>4} {s('procs'):>5} {proved:>3}/{sent:<3} {s('kills'):>4} {s('ints'):>4} {s('lifetimes'):>9} {s('heads'):>5} {s('gets'):>5} {s('served'):>6}"
              f" {s('violations'):>10} {s('spent'):>5} {s('bad_access'):>10} {s('after_block'):>11}   violations per run {[a['violations'] for a in rs]}")
    print(f'\nwall time {time.monotonic() - t0:.0f} s')
    print('RESULT:', 'FAIL: ' + '; '.join(failed) if failed else 'PASS', '(design arms checked; each control arm must fail)')
    sys.exit(1 if failed else 0)

main()
