#!/usr/bin/env python3
"""The bucketed mock of ../mock_ggg.py, copied for the hand-over trial and
changed only as that trial needs (the original stays as the old trial ran it).

Kept: counting in hidden time buckets (N11-N13), the observed policies with
every time divided by DIV, a 429 and a restriction on going over, a violation
counted for each, HEADs answered with the full header set and never counted
(N24), the state header post-increment (N25).

Changed:
  - time is CLOCK_BOOTTIME, the clock the prototype's processes and the trial
    read, so a signal's instant compares with an arrival's;
  - no token endpoint and no bearer check (the trial is about the limiter);
  - every GET and every HEAD is logged: who, pid, index, arrival, and the
    instant its answer was written (`done`);
  - GET /_delay/<pid>/<secs>: the next GET from that pid is answered that much
    later, so a signal can land while it is in flight;
  - GET /_delayfill/<secs>: the next GET that brings the last (long) rule's
    count to its maximum is answered that much later, and marked `fill`;
  - GET /_inflight: the GETs counted and not yet answered.
GET paths are /<policy>/<who>/<pid>/<i>; GET /_stats returns everything.
"""
import json, sys, threading, time, random
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
DIV = float(sys.argv[2]) if len(sys.argv) > 2 else 20.0
POL = {
    'stash':     ('stash-request-limit',     [(15, 10, 60), (30, 300, 300)]),
    'character': ('character-request-limit', [(5, 10, 60),  (30, 300, 300)]),
}
BUCKET = [5.0, 60.0]
lock = threading.Lock()
hits = {k: [] for k in POL}             # per policy: arrival times
restricted = {k: 0.0 for k in POL}
stats = {'served': {k: 0 for k in POL}, 'violations': 0, 'heads': 0, 'gets': 0, 'max_in_flight': 0}
gets, heads, inflight = [], [], {}
delay_pid, delay_fill = {}, [0.0]
in_flight = 0
rng = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)

def now(): return time.clock_gettime(time.CLOCK_BOOTTIME)

def counted(pol, i, t):
    _, period, _ = POL[pol][1][i]
    b = BUCKET[i] / DIV; p = period / DIV
    return sum(1 for h in hits[pol] if (h // b) * b + b > t - p)

class H(BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def log_message(self, *a): pass
    def _send(self, code, headers=None, body=b'{}'):
        self.send_response(code)
        for k, v in (headers or {}).items(): self.send_header(k, v)
        self.send_header('Content-Length', str(len(body) if self.command != 'HEAD' else 0))
        self.send_header('Connection', 'close')
        self.end_headers()
        if self.command != 'HEAD': self.wfile.write(body)
    def _headers(self, pol, t):
        name, rules = POL[pol]
        st = [counted(pol, i, t) for i in range(len(rules))]
        rem = max(0.0, restricted[pol] - t)
        return {'X-Rate-Limit-Policy': name, 'X-Rate-Limit-Rules': 'Account',
                'X-Rate-Limit-Account': ','.join(f'{m}:{p}:{r}' for m, p, r in rules),
                'X-Rate-Limit-Account-State': ','.join(f'{s}:{p}:{int(rem * DIV + 0.999)}' for s, (m, p, r) in zip(st, rules))}
    def do_HEAD(self):
        parts = self.path.strip('/').split('/')
        with lock:
            t = now(); stats['heads'] += 1
            heads.append({'t': t, 'pol': parts[0], 'who': parts[1], 'pid': parts[2]})
            h = self._headers(parts[0], t)
        self._send(204, h)
    def do_GET(self):
        global in_flight
        parts = self.path.strip('/').split('/')
        if parts[0] == '_stats':
            with lock: return self._send(200, body=json.dumps(dict(stats, gets_log=gets, heads_log=heads)).encode())
        if parts[0] == '_inflight':
            with lock: return self._send(200, body=json.dumps(list(inflight.values())).encode())
        if parts[0] == '_delay':
            with lock: delay_pid[parts[1]] = float(parts[2])
            return self._send(200)
        if parts[0] == '_delayfill':
            with lock: delay_fill[0] = float(parts[1])
            return self._send(200)
        pol, who, pid, i = parts
        with lock:
            in_flight += 1; stats['max_in_flight'] = max(stats['max_in_flight'], in_flight)
            t = now(); stats['gets'] += 1
            e = {'arrive': t, 'done': None, 'pol': pol, 'who': who, 'pid': pid, 'i': i, 'fill': False}
            if t < restricted[pol]:
                stats['violations'] += 1; code = 429
                h = self._headers(pol, t); h['Retry-After'] = str(int((restricted[pol] - t) * DIV + 0.999))
            else:
                over = None
                for k, (m, p, r) in enumerate(POL[pol][1]):
                    if counted(pol, k, t) >= m: over = (k, r)
                if over:
                    stats['violations'] += 1; restricted[pol] = t + over[1] / DIV; code = 429
                    h = self._headers(pol, t); h['Retry-After'] = str(over[1])
                else:
                    hits[pol].append(t); stats['served'][pol] += 1; code = 200
                    h = self._headers(pol, t)
                    last = len(POL[pol][1]) - 1
                    if delay_fill[0] and counted(pol, last, t) == POL[pol][1][last][0]:
                        e['fill'] = True
            extra = delay_pid.pop(pid, 0.0)
            if e['fill']: extra += delay_fill[0]; delay_fill[0] = 0.0
            e['code'] = code; e['extra'] = extra
            gets.append(e); inflight[id(e)] = e
            wire = rng.uniform(0.02, 0.08)
        time.sleep(wire + extra)                 # the wire, and any delay asked for
        with lock:
            e['done'] = now(); inflight.pop(id(e), None)
        try: self._send(code, h)
        except Exception: pass
        with lock: in_flight -= 1

srv = ThreadingHTTPServer(('127.0.0.1', int(sys.argv[1])), H)
srv.daemon_threads = True
print('ready', srv.server_address[1], flush=True)   # port 0 asks the OS for one
srv.serve_forever()
