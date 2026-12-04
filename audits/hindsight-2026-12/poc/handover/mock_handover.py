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
  - a second policy for a second route, `league`: 10:20:60, 30:60:120, with
    windows unlike stash's (the buckets are still 5 s and 60 s by position);
  - every GET and every HEAD is logged: who, pid, index, arrival, and the
    instant its answer was written (`done`); violations are counted a policy;
  - GET /_delay/<pid>/<secs>: the next GET from that pid is answered that much
    later, so a signal can land while it is in flight (`any` for a pid: the
    next GET from anyone);
  - GET /_delayfill/<secs>: the next GET that brings the last (long) rule's
    count to its maximum is answered that much later, and marked `fill`;
  - GET /_inflight: the GETs and token requests counted and not yet answered;
  - GET /_block: from the next request of any kind on (GET, HEAD, token), every
    request is answered 403 with `cf-mitigated: challenge` and no rate-limit
    headers (N28), and logged; `after_block` counts the requests that arrived
    after the first block answer's;
  - --token-ttl T (seconds, real; 0 turns tokens off, as the first trial ran):
    POST /oauth/token/<who>/<pid> takes `refresh_token=<r>`. The current
    refresh token is rotated: a new access token that expires T later and a
    new refresh token; the presented one is spent. A spent one presented is
    400 `invalid_grant` and counted `spent_presented`; one never issued,
    `unknown_presented`. A GET or HEAD without a live access token is 401 and
    counted `bad_access`. A superseded access token stays live until its own
    expiry unless --revoke-old-access. The token endpoint's own rate limit
    (N33) is not modelled.
  - GET /_delaytoken/<secs>: the next token request is answered that much
    later, after its rotation is committed (a refresh in flight when the
    sender dies);
GET paths are /<policy>/<who>/<pid>/<i>; GET /_stats returns everything.
"""
import argparse, json, threading, time, random
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
ap = argparse.ArgumentParser()
ap.add_argument('port', type=int); ap.add_argument('div', type=float, nargs='?', default=20.0)
ap.add_argument('seed', type=int, nargs='?', default=1)
ap.add_argument('--token-ttl', type=float, default=0.0); ap.add_argument('--revoke-old-access', action='store_true')
o = ap.parse_args()
DIV = o.div
POL = {
    'stash':     ('stash-request-limit',     [(15, 10, 60), (30, 300, 300)]),
    'character': ('character-request-limit', [(5, 10, 60),  (30, 300, 300)]),
    'league':    ('league-request-limit',    [(10, 20, 60), (30, 60, 120)]),
}
BUCKET = [5.0, 60.0]
lock = threading.Lock()
hits = {k: [] for k in POL}             # per policy: arrival times
restricted = {k: 0.0 for k in POL}
stats = {'served': {k: 0 for k in POL}, 'violations': 0, 'violations_by': {k: 0 for k in POL}, 'heads': 0, 'gets': 0,
         'max_in_flight': 0, 'token_requests': 0, 'token_grants': 0, 'spent_presented': 0, 'unknown_presented': 0,
         'bad_access': 0, 'blocked': 0, 'first_block': None, 'after_block': 0}
gets, heads, toks, blocks, inflight = [], [], [], [], {}
delay_pid, delay_fill, delay_token = {}, [0.0], [0.0]
block_armed = [False]
in_flight = 0
tokens = {'gen': 0, 'refresh': 'r0', 'spent': set(), 'access': {}}   # access token -> expiry
rng = random.Random(o.seed)

def now(): return time.clock_gettime(time.CLOCK_BOOTTIME)

def counted(pol, i, t):
    _, period, _ = POL[pol][1][i]
    b = BUCKET[i] / DIV; p = period / DIV
    return sum(1 for h in hits[pol] if (h // b) * b + b > t - p)

def blocked(kind, path, t):
    """Under the lock: whether this request meets the block, and its log."""
    if not block_armed[0]: return False
    parts = path.strip('/').split('/')
    stats['blocked'] += 1
    if stats['first_block'] is None: stats['first_block'] = t
    else: stats['after_block'] += 1
    blocks.append({'t': t, 'kind': kind, 'path': path, 'pid': parts[3] if kind == 'POST' else parts[2], 'done': None})
    return True

def access_ok(h, t):
    a = (h.get('Authorization') or '').removeprefix('Bearer ')
    return o.token_ttl <= 0 or t < tokens['access'].get(a, 0.0)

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
    def _block(self):
        time.sleep(rng.uniform(0.02, 0.08))
        with lock: blocks[-1]['done'] = now()
        try: self._send(403, {'cf-mitigated': 'challenge', 'Server': 'cloudflare'}, b'<html>Just a moment...</html>')
        except Exception: pass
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
            if blocked('HEAD', self.path, t): b = True
            else:
                b = False
                ok = access_ok(self.headers, t)
                if not ok: stats['bad_access'] += 1
                heads.append({'t': t, 'pol': parts[0], 'who': parts[1], 'pid': parts[2], 'code': 204 if ok else 401})
                h = self._headers(parts[0], t) if ok else {}
        if b: return self._block()
        self._send(204 if ok else 401, h)
    def do_POST(self):
        parts = self.path.strip('/').split('/')
        n = int(self.headers.get('Content-Length', 0)); body = self.rfile.read(n).decode()
        if parts[:2] != ['oauth', 'token'] or o.token_ttl <= 0: return self._send(404)
        presented = dict(kv.split('=', 1) for kv in body.split('&') if '=' in kv).get('refresh_token', '')
        with lock:
            t = now(); stats['token_requests'] += 1
            if blocked('POST', self.path, t): b = True
            else:
                b = False
                e = {'arrive': t, 'done': None, 'kind': 'token', 'who': parts[2], 'pid': parts[3], 'presented': presented}
                if presented == tokens['refresh']:
                    tokens['spent'].add(presented); tokens['gen'] += 1; g = tokens['gen']
                    tokens['refresh'] = f'r{g}'
                    if o.revoke_old_access: tokens['access'].clear()
                    tokens['access'][f'a{g}'] = t + o.token_ttl
                    stats['token_grants'] += 1; e['result'] = 'granted'; e['got'] = f'r{g}'
                    code, out = 200, json.dumps({'access_token': f'a{g}', 'refresh_token': f'r{g}', 'expires_in': o.token_ttl,
                                                 'token_type': 'bearer'}).encode()
                else:
                    which = 'spent' if presented in tokens['spent'] else 'unknown'
                    stats[f'{which}_presented'] += 1; e['result'] = which
                    code, out = 400, b'{"error":"invalid_grant"}'
                e['extra'] = delay_token[0]; delay_token[0] = 0.0
                toks.append(e); inflight[id(e)] = e
        if b: return self._block()
        time.sleep(rng.uniform(0.02, 0.08) + e['extra'])
        with lock: e['done'] = now(); inflight.pop(id(e), None)
        try: self._send(code, {'Content-Type': 'application/json'}, out)
        except Exception: pass
    def do_GET(self):
        global in_flight
        parts = self.path.strip('/').split('/')
        if parts[0] == '_stats':
            with lock: return self._send(200, body=json.dumps(dict(stats, gets_log=gets, heads_log=heads, token_log=toks, block_log=blocks)).encode())
        if parts[0] == '_inflight':
            with lock: return self._send(200, body=json.dumps(list(inflight.values())).encode())
        if parts[0] == '_delay':
            with lock: delay_pid[parts[1]] = float(parts[2])
            return self._send(200)
        if parts[0] == '_delayfill':
            with lock: delay_fill[0] = float(parts[1])
            return self._send(200)
        if parts[0] == '_delaytoken':
            with lock: delay_token[0] = float(parts[1])
            return self._send(200)
        if parts[0] == '_block':
            with lock: block_armed[0] = True
            return self._send(200)
        pol, who, pid, i = parts
        with lock:
            t = now(); stats['gets'] += 1
            if blocked('GET', self.path, t): b = True
            else:
                b = False
                in_flight += 1; stats['max_in_flight'] = max(stats['max_in_flight'], in_flight)
                e = {'arrive': t, 'done': None, 'pol': pol, 'who': who, 'pid': pid, 'i': i, 'fill': False, 'kind': 'get'}
                if not access_ok(self.headers, t):
                    stats['bad_access'] += 1; code, h = 401, {}
                elif t < restricted[pol]:
                    stats['violations'] += 1; stats['violations_by'][pol] += 1; code = 429
                    h = self._headers(pol, t); h['Retry-After'] = str(int((restricted[pol] - t) * DIV + 0.999))
                else:
                    over = None
                    for k, (m, p, r) in enumerate(POL[pol][1]):
                        if counted(pol, k, t) >= m: over = (k, r)
                    if over:
                        stats['violations'] += 1; stats['violations_by'][pol] += 1
                        restricted[pol] = t + over[1] / DIV; code = 429
                        h = self._headers(pol, t); h['Retry-After'] = str(over[1])
                    else:
                        hits[pol].append(t); stats['served'][pol] += 1; code = 200
                        h = self._headers(pol, t)
                        last = len(POL[pol][1]) - 1
                        if delay_fill[0] and counted(pol, last, t) == POL[pol][1][last][0]:
                            e['fill'] = True
                extra = delay_pid.pop(pid, 0.0) or delay_pid.pop('any', 0.0)
                if e['fill']: extra += delay_fill[0]; delay_fill[0] = 0.0
                e['code'] = code; e['extra'] = extra
                gets.append(e); inflight[id(e)] = e
                wire = rng.uniform(0.02, 0.08)
        if b: return self._block()
        time.sleep(wire + extra)                 # the wire, and any delay asked for
        with lock:
            e['done'] = now(); inflight.pop(id(e), None)
        try: self._send(code, h)
        except Exception: pass
        with lock: in_flight -= 1

srv = ThreadingHTTPServer(('127.0.0.1', o.port), H)
srv.daemon_threads = True
print('ready', srv.server_address[1], flush=True)   # port 0 asks the OS for one
srv.serve_forever()
