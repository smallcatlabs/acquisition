#!/usr/bin/env python3
"""A stand-in for GGG's rate limiting, stricter than the project's own mock in
one respect: it counts in hidden time buckets (ground truth N11-N13), so a
client that does not pad by the bucket is caught.

Policies are GGG's observed ones (N23) with every time divided by DIV:
  stash-request-limit      15:10:60, 30:300:300   buckets 5 s / 60 s
  character-request-limit   5:10:60, 30:300:300
Also: a token endpoint whose refresh tokens ROTATE on every grant (a reused
refresh token is `invalid_grant`, counted), HEAD answers free with headers,
and the largest number of requests ever in flight at once is recorded.
GET /_stats returns what it saw.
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
stats = {'served': {k: 0 for k in POL}, 'violations': 0, 'max_in_flight': 0, 'heads': 0,
         'token_grants': 0, 'invalid_grant': 0, 'unauthorized': 0, 'log': []}
in_flight = 0
tokens = {'refresh': 'r0', 'access': 'a0', 'access_until': 0.0, 'gen': 0}
ACCESS_TTL = 36000 / DIV / 60           # 10 h scaled further so refreshes happen in a short run
rng = random.Random(1)

def counted(pol, i, now):
    _, period, _ = POL[pol][1][i]
    b = BUCKET[i] / DIV; p = period / DIV
    return sum(1 for t in hits[pol] if (t // b) * b + b > now - p)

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
    def _headers(self, pol, now, states=None):
        name, rules = POL[pol]
        st = states or [counted(pol, i, now) for i in range(len(rules))]
        rem = max(0.0, restricted[pol] - now)
        return {'X-Rate-Limit-Policy': name, 'X-Rate-Limit-Rules': 'Account',
                'X-Rate-Limit-Account': ','.join(f'{m}:{p}:{r}' for m, p, r in rules),
                'X-Rate-Limit-Account-State': ','.join(f'{s}:{p}:{int(rem * DIV + 0.999)}' for s, (m, p, r) in zip(st, rules))}
    def do_HEAD(self):
        pol = self.path.strip('/').split('/')[0]
        with lock:
            stats['heads'] += 1
            h = self._headers(pol, time.monotonic())
        self._send(204, h)
    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); body = self.rfile.read(n).decode()
        with lock:
            if body.strip() != tokens['refresh']:
                stats['invalid_grant'] += 1
                return self._send(400, body=b'{"error":"invalid_grant"}')
            tokens['gen'] += 1; stats['token_grants'] += 1
            tokens['refresh'] = f"r{tokens['gen']}"; tokens['access'] = f"a{tokens['gen']}"
            tokens['access_until'] = time.monotonic() + ACCESS_TTL
            out = json.dumps({'access_token': tokens['access'], 'refresh_token': tokens['refresh'], 'expires_in': ACCESS_TTL}).encode()
        time.sleep(0.02)
        self._send(200, body=out)
    def do_GET(self):
        global in_flight
        if self.path == '/_stats':
            with lock: return self._send(200, body=json.dumps(stats).encode())
        pol = self.path.strip('/').split('/')[0]
        with lock:
            in_flight += 1; stats['max_in_flight'] = max(stats['max_in_flight'], in_flight)
            now = time.monotonic()
            if self.headers.get('Authorization') != 'Bearer ' + tokens['access'] or now > tokens['access_until']:
                stats['unauthorized'] += 1; code, h = 401, {}
            elif now < restricted[pol]:
                stats['violations'] += 1; code = 429
                h = self._headers(pol, now); h['Retry-After'] = str(int((restricted[pol] - now) * DIV + 0.999))
            else:
                over = None
                for i, (m, p, r) in enumerate(POL[pol][1]):
                    if counted(pol, i, now) >= m: over = (i, r)
                if over:
                    stats['violations'] += 1; restricted[pol] = now + over[1] / DIV; code = 429
                    h = self._headers(pol, now); h['Retry-After'] = str(over[1])
                else:
                    hits[pol].append(now); stats['served'][pol] += 1; code = 200
                    h = self._headers(pol, now)
                    stats['log'].append([round(now, 3), pol, self.headers.get('User-Agent', '')])
        time.sleep(rng.uniform(0.02, 0.08))      # the wire
        try: self._send(code, h)
        except Exception: pass
        with lock: in_flight -= 1

srv = ThreadingHTTPServer(('127.0.0.1', int(sys.argv[1])), H)
srv.daemon_threads = True
print('ready', flush=True)
srv.serve_forever()
