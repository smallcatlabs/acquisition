#!/usr/bin/env python3
"""The window's bar: the desktop window (`acq-desktop`) timed from outside
its page, judged by the spike's bar, and launched once in a real browser
(`roadmap/briefs/desktop-window-w2b.md`; the bar is
`audits/desktop-2026-11/spike/README.md`, "The bar"). Standard library
alone; it joins no gate stage. Every program it starts is in a mock world
over a clone (C88, a released build's default is the real provider): it never opens the
pristine copy it clones, nor anyone's own store.

    python3 -I tools/window-bar.py run <out.jsonl> [--pristine DIR] [--work DIR]
        [--program PATH] [--scenarios keystrokes,expansions,clicks,scroll]

  One run: a fresh `cp -cR` clone of `<pristine>/store` (default
  `runs/desktop-window/pristine`) under the work folder (default
  `runs/desktop-window/work`, emptied first), `acq-desktop --no-window
  --account 'GERWARIC#7694' --league Standard` over it (default program
  `target/release/acq-desktop`) under `ACQ_PROVIDER=mock ACQ_NO_SPAWN=1
  ACQ_NO_KEYRING=1`, and headless Chrome (`ACQ_TEST_BROWSER`, else the
  Mac's Chrome) at 1280 x 720 on a profile in the work folder. It plays
  the four scenarios as trusted input through the debugging protocol and
  appends one JSON line per scenario to <out.jsonl>. Take it alone on
  the machine (C185, a measurement runs alone): no build, gate or other
  run beside it.

    python3 -I tools/window-bar.py judge <out.jsonl> [--md]

  The bar's lines 1 to 4a over a run's lines, with a table of each kind
  of act: its outcomes, its totals and its split's medians. It exits 1
  where line 2, 3 or 4a misses; where a scenario is missing; where a
  click, an opening, a closing or a jump its scenario played is not
  answered; where a burst's last keystroke is overtaken or unfinished; or
  where a judged frame does not show the document that answered its act.
  Line 1 is reported and never fails the judge.

    python3 -I tools/window-bar.py launch [--pristine DIR] [--work DIR]
        [--program PATH] [--out runs/desktop-window/launch.jsonl]

  The window launched as a person launches it, over a clone: the program
  with no `--no-window`, its `--browser` a script written here that runs
  the Mac's Chrome with a debugging port on a free loopback port. The page
  is reloaded eight times: one pair a quarter of a second apart, one pair
  sent back to back, the rest alone. After each reload or pair, a wait
  over twice the program's grace (`launch::GRACE`, two seconds), and the
  program must still answer an ask. Every page that comes is logged as it
  leaves, and the launch fails closed: each page after the first whose
  script ran must have sent `POST /here` within the grace of the page
  before it leaving. The page is then closed, and the program must end with success
  within five seconds, its browser gone and its profile removed. A Chrome window opens on the screen for under a
  minute. It exits 0 when every check holds, and appends its result as a
  JSON line.

# How an act is timed

A script given to the page before its own (`Page.addScriptToEvaluateOnNewDocument`)
watches it, and no file of the page changes:

- **The acts**: an `input` on a form input (a keystroke), a click on an
  item's row (a click) or on a place's head (an opening or a closing),
  and a scroll of the list, one a frame (a scroll); each is caught in
  the capture phase, before the page's own listener, and its input is
  the event's time stamp: for a scroll, the first `wheel` event since the
  scroll before it. A jump is the scroll position set by this driver, and
  its input is the time the driver set it.
- **The ask that carries an act**: the first `POST /ask` the page sends
  after it, whose acts carry it. A keystroke whose edit a later one
  replaced before the ask was sent (the page merges edits of one input
  waiting side by side) is *overtaken*: no ask carries its text.
- **The end**: the page draws a document in the promise chain that reads
  it; the next frame after that is the first that can show it, and a
  task posted from inside that frame's callback runs once its rendering
  is done, which stamps its end. In that callback, before the frame
  renders, the frame is held against the document: a keystroke's list
  and query, a click's whole card (its name and frame, block by block
  each line's kind and text, where the item lies) and pick, a head's mark and rows, each row in view drawn at its
  index times the row's height with the document's content. Where a later answer is drawn before that frame, the act is
  *overtaken*; where the document refuses the form, *refused*; where no
  frame showed it by the scenario's end, *unfinished*.
- **A scroll** ends at the first frame where the list still stands at
  its place and every row in view is drawn with the content of the
  document that carried it; overtaken where the view moved on first. Its
  ask is the document that first put on the page the row in view that
  came last (the list's rows are watched as they are added and removed,
  so a row the drawer replaces with itself keeps its arrival), where that
  came after the scroll's input; with none, every row in view was there
  before the input, and the scroll was answered from rows the page held,
  with no ask.
- **The split**: before its ask was sent, the ask (to its response's
  last byte, from the browser's resource timing), and after its answer
  (to the frame's end), each instant clipped into the act's own interval,
  so the three are never negative and sum to the total: an ask in flight
  at the input has no *before*, and one whose answer had come before the
  input, though drawn after it, has no *ask* either. `judge` fails a run
  where a split is no such partition.

The probe's own work in a frame callback is timed and reported beside
the runs (`probe_ms`): it is inside the times it measures.
"""

import base64
import json
import os
import re
import shutil
import signal
import socket
import struct
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHROME_MAC = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
ANSWER = 30
W, H = 1280, 720
ACCOUNT = "GERWARIC#7694"
LEAGUE = "Standard"
# the program's grace for a page that has left (`launch::GRACE`)
GRACE = 2.0
MOCK = {"ACQ_PROVIDER": "mock", "ACQ_NO_SPAWN": "1", "ACQ_NO_KEYRING": "1"}

# ---- the probe ----------------------------------------------------------------

PROBE = r"""
(() => {
  'use strict';
  if (window.__bar) return;
  try { performance.setResourceTimingBufferSize(1000000); } catch (e) {}
  const now = () => performance.now();
  const B = window.__bar = {
    acts: [], asks: [], pending: new Set(), flying: 0, scheduled: false,
    unframed: [], rows: new Map(), key: null, count: 0, jump: null, frames: 0,
    probe: [], resolving: 0,
  };
  let n = 0;
  const begin = (act) => {
    act.n = n++;
    act.ask = null;
    act.t_end = null;
    act.outcome = null;
    act.faults = [];
    B.acts.push(act);
    B.pending.add(act);
    return act;
  };
  const end = (act, outcome) => {
    act.outcome = outcome;
    B.pending.delete(act);
  };

  // ---- the acts, caught before the page's listeners
  addEventListener('input', (e) => {
    const el = e.target;
    if (!el || !el.dataset || el.dataset.input === undefined) return;
    if (el.type === 'checkbox' || el.tagName === 'SELECT') return;
    begin({ kind: 'key', input: el.dataset.input, text: el.value, t_input: e.timeStamp });
  }, true);
  addEventListener('click', (e) => {
    const row = e.target && e.target.closest && e.target.closest('#body .row');
    if (!row) return;
    if (row.dataset.place !== undefined) {
      const mark = row.querySelector('.mark');
      begin({ kind: 'toggle', place: row.dataset.place, opens: !!mark && mark.textContent === '▸', t_input: e.timeStamp });
    } else if (row.dataset.id !== undefined) {
      begin({ kind: 'click', id: row.dataset.id, t_input: e.timeStamp });
    }
  }, true);
  // a wheel's scroll is timed from the first wheel event since the last
  // scroll, a jump from when the driver set the position, any other from
  // its scroll event
  addEventListener('wheel', (e) => {
    if (B.wheel === null) B.wheel = e.timeStamp;
  }, { capture: true, passive: true });
  B.wheel = null;
  addEventListener('scroll', (e) => {
    if (!e.target || e.target.id !== 'list') return;
    const jump = B.jump !== null;
    const t = jump ? B.jump : B.wheel !== null ? B.wheel : e.timeStamp;
    begin({ kind: 'scroll', jump, wheel: !jump && B.wheel !== null, place: e.target.scrollTop, t_input: t,
            t_event: e.timeStamp, own: true, f_event: B.frames });
    B.jump = null;
    B.wheel = null;
    schedule();
  }, true);

  // ---- the asks
  // what an ask carries made on a search, each act as the page made it
  const made = (ask) => ask.sent.filter((a) => a && a.on).map((a) => a.on.act);
  const carries = (ask, act) => {
    if (act.kind === 'key') return made(ask).some((a) => a.edit && a.edit.input === act.input && a.edit.text === act.text);
    if (act.kind === 'click') return made(ask).some((a) => a.pick && a.pick.item === act.id);
    if (act.kind === 'toggle') return made(ask).some((a) => a.toggle && a.toggle.place === act.place);
    return false;
  };
  const responses = new WeakMap();
  const unsend = (ask) => {
    for (const act of B.pending) if (act.ask === ask.i) act.ask = null;
  };
  const fetched = window.fetch;
  window.fetch = function (input, init) {
    const url = typeof input === 'string' ? input : (input && input.url) || '';
    if (!/(^|\/)ask$/.test(url)) return fetched.apply(this, arguments);
    const ask = { i: B.asks.length, t_send: now(), sent: [], rows: null, ok: null, t_body: null, frame_end: null };
    try {
      const body = JSON.parse(init.body);
      ask.sent = body.acts || [];
      ask.rows = body.rows || null;
    } catch (e) {}
    B.asks.push(ask);
    B.flying += 1;
    for (const act of [...B.pending]) {
      if (act.kind === 'scroll' || act.ask !== null) continue;
      if (carries(ask, act)) {
        act.ask = ask.i;
      } else if (act.kind === 'key' && made(ask).some((a) => a.edit && a.edit.input === act.input)) {
        act.replaced = true;
        end(act, 'overtaken');
      } else {
        act.faults.push(`ask ${ask.i} does not carry it`);
        act.ask = ask.i;
      }
    }
    return fetched.apply(this, arguments).then((reply) => {
      ask.ok = reply.ok;
      responses.set(reply, ask);
      return reply;
    }, (err) => {
      B.flying -= 1;
      ask.ok = false;
      unsend(ask);
      throw err;
    });
  };
  const json = Response.prototype.json;
  Response.prototype.json = function () {
    const read = json.call(this);
    const ask = responses.get(this);
    if (ask) {
      read.then((doc) => {
        B.flying -= 1;
        ask.t_body = now();
        if (!ask.ok) {
          unsend(ask);
          return;
        }
        ask.doc = doc;
        const drawn = doc.body && doc.body.drawn;
        B.drawing = ask.i;
        if (drawn) {
          if (drawn.list.key !== B.key) {
            B.rows.clear();
            B.key = drawn.list.key;
            B.fresh = true;
          }
          B.count = drawn.list.rows;
          for (const one of drawn.list.drawn) {
            const r = one.head || one.item;
            B.rows.set(r.row, one);
          }
        } else if (doc.body === 'choose') {
          B.rows.clear();
          B.key = null;
          B.count = 0;
          B.fresh = true;
        }
        B.unframed.push(ask);
        schedule();
      }, () => {
        B.flying -= 1;
        unsend(ask);
      });
    }
    return read;
  };

  // ---- when each row came: the list's rows as they are added and removed,
  // so a row's arrival is the document that first put it on the page, and
  // a row the drawer replaced with itself keeps the arrival it had. The
  // records are read after a frame's end is stamped, outside the times.
  B.since = new Map();
  B.batches = [];
  B.drawing = null;
  B.fresh = false;
  document.addEventListener('DOMContentLoaded', () => {
    const body = document.getElementById('body');
    if (!body) return;
    new MutationObserver((records) => {
      B.batches.push({ t: now(), ask: B.drawing, fresh: B.fresh, records });
      B.fresh = false;
    }).observe(body, { childList: true });
  });
  function arrivals() {
    for (const b of B.batches) {
      if (b.fresh) B.since.clear();
      const gone = new Set();
      const came = new Set();
      for (const r of b.records) {
        for (const el of r.removedNodes) if (el.dataset && el.dataset.row !== undefined) gone.add(+el.dataset.row);
        for (const el of r.addedNodes) if (el.dataset && el.dataset.row !== undefined) came.add(+el.dataset.row);
      }
      for (const row of gone) if (!came.has(row)) B.since.delete(row);
      for (const row of came) {
        if (b.fresh || !(gone.has(row) && B.since.has(row))) B.since.set(row, { t: b.t, ask: b.ask });
      }
    }
    B.batches = [];
  }

  // ---- the frames
  const channel = new MessageChannel();
  let ending = [];
  channel.port1.onmessage = () => {
    const t = now();
    for (const [act, outcome] of ending) {
      act.t_end = t;
      end(act, outcome);
    }
    arrivals();
    for (const [act] of ending) {
      if (act.kind !== 'scroll') continue;
      // the rows' supplier: the document whose rows came last among
      // those in view, where they came after the scroll's input; with
      // none, every row in view was on the page before it, and it was held
      let last = null;
      for (let row = act.view[0]; row <= act.view[1]; row += 1) {
        const came = B.since.get(row);
        if (came && (last === null || came.t > last.t)) last = came;
      }
      if (last && last.t > act.t_input) act.ask = last.ask;
      else if (act.first_frame) act.held = true;
      else act.faults.push('its rows were on the page before its input, though not in its own frame');
      delete act.view;
    }
    ending = [];
    B.resolving -= 1;
    if ([...B.pending].some((act) => act.kind === 'scroll')) schedule();
  };
  function schedule() {
    if (B.scheduled) return;
    B.scheduled = true;
    requestAnimationFrame(frame);
  }

  const $ = (id) => document.getElementById(id);
  function view() {
    const list = $('list');
    const h = parseFloat(getComputedStyle(list).getPropertyValue('--row')) || 22;
    const height = Math.max(h, list.clientHeight - $('heads').offsetHeight);
    const first = Math.floor(list.scrollTop / h);
    const shown = Math.ceil((list.scrollTop + height) / h) - first;
    return { first, last: Math.min(first + shown, B.count) - 1, h };
  }
  function drawnRows(v) {
    const at = new Map();
    for (const el of $('body').children) {
      if (el.dataset.row === undefined) continue;
      const row = +el.dataset.row;
      if (row >= v.first && row <= v.last) at.set(row, el);
    }
    return at;
  }
  // a row element against the row a document carried: its index, place,
  // its texts
  function differs(el, one, h) {
    const r = one.head || one.item;
    if (el.offsetTop !== r.row * h) return `row ${r.row} drawn at ${el.offsetTop}, not ${r.row * h}`;
    if (one.head) {
      const t = [el.dataset.place || '', el.querySelector('.name').textContent, el.querySelector('.count').textContent];
      const w = [one.head.place, one.head.name, String(one.head.count)];
      if (t.join('\u0001') !== w.join('\u0001')) return `head ${r.row} shows ${JSON.stringify(t)}, not ${JSON.stringify(w)}`;
      const mark = one.head.open === true ? '▾' : one.head.open === false ? '▸' : '';
      if (el.querySelector('.mark').textContent !== mark) return `head ${r.row}'s mark is not ${mark}`;
    } else {
      if (el.dataset.id !== one.item.id) return `row ${r.row} is ${el.dataset.id}, not ${one.item.id}`;
      const cells = Array.from(el.children, (c) => c.textContent);
      if (cells.join('\u0001') !== one.item.cells.join('\u0001')) return `row ${r.row}'s cells differ`;
    }
    return null;
  }
  // every row in view drawn, each as the rows held under the list's key
  // say; with `doc`, the rows it carried there too
  function viewFaults(doc) {
    const v = view();
    const at = drawnRows(v);
    const carried = new Map();
    if (doc) for (const one of doc.body.drawn.list.drawn) carried.set((one.head || one.item).row, one);
    let missing = 0;
    const faults = [];
    for (let row = v.first; row <= v.last; row += 1) {
      const el = at.get(row);
      const one = carried.get(row) || B.rows.get(row);
      if (!el) { missing += 1; continue; }
      if (!one) { faults.push(`row ${row} is drawn and no document carried it`); continue; }
      const d = differs(el, one, v.h);
      if (d) faults.push(d);
    }
    return { missing, faults, first: v.first, last: v.last };
  }
  function shows(act, doc) {
    const drawn = doc.body && doc.body.drawn;
    if (doc.body && doc.body.refused) {
      const words = $('form').querySelector('.refusal p');
      if (!words || words.textContent !== doc.body.refused.error.message) act.faults.push('the refusal\'s words are not drawn');
      return 'refused';
    }
    if (!drawn) {
      act.faults.push('the document has no list');
      return 'answered';
    }
    if ($('query').textContent !== drawn.query) act.faults.push(`the status says ${JSON.stringify($('query').textContent)}, not ${JSON.stringify(drawn.query)}`);
    const v = viewFaults(doc);
    if (v.missing) act.faults.push(`${v.missing} rows in view are not drawn`);
    act.faults.push(...v.faults);
    if (act.kind === 'click') {
      if (drawn.pick !== act.id) act.faults.push(`the pick is ${drawn.pick}, not ${act.id}`);
      // the card drawn whole against the document's: its name, its
      // frame, block by block each line's kind and text, and where the
      // item lies
      const card = $('card');
      const shown = JSON.stringify([
        Array.from(card.querySelectorAll('.name'), (e) => e.textContent),
        card.dataset.frame ?? null,
        Array.from(card.querySelectorAll('.block'), (b) => Array.from(b.children, (p) => [p.dataset.kind, p.textContent])),
        card.querySelector('.lies') ? card.querySelector('.lies').textContent : null]);
      const meant = drawn.card && JSON.stringify([drawn.card.name, drawn.card.frame ?? null,
        drawn.card.blocks.map((block) => block.lines.map((line) => [line.kind, line.text])), drawn.card.lies]);
      if (shown !== meant) act.faults.push('the card drawn is not the card of the item clicked');
      const el = $('body').querySelector(`.row.item[data-id="${CSS.escape(act.id)}"]`);
      if (el && !el.classList.contains('picked')) act.faults.push('the row clicked is not marked picked');
    } else if (act.kind === 'toggle') {
      const one = drawn.list.drawn.find((o) => o.head && o.head.place === act.place);
      if (!one) act.faults.push('the document carries no head of the place');
      else if (one.head.open !== act.opens) act.faults.push(`the place is ${one.head.open ? 'open' : 'closed'}, not ${act.opens ? 'open' : 'closed'}`);
    }
    return 'answered';
  }

  function frame() {
    const t0 = now();
    B.scheduled = false;
    B.frames += 1;
    const draws = B.unframed;
    B.unframed = [];
    const last = draws[draws.length - 1];
    const later = new Set(draws.slice(0, -1).map((a) => a.i));
    for (const act of [...B.pending]) {
      if (act.kind === 'scroll') {
        const own = act.own;
        act.own = false;
        const list = $('list');
        if (Math.abs(list.scrollTop - act.place) >= 1) {
          act.t_end = null;
          end(act, 'overtaken');
          continue;
        }
        const v = viewFaults(null);
        if (own) act.missing = v.missing;
        if (v.missing) continue;
        act.faults.push(...v.faults);
        act.f_end = B.frames;
        act.view = [v.first, v.last];
        act.first_frame = own;
        ending.push([act, 'answered']);
        B.pending.delete(act);
        continue;
      }
      if (act.ask === null) continue;
      if (later.has(act.ask)) {
        end(act, 'overtaken');
        act.overtaken_by = last.i;
        continue;
      }
      if (last && act.ask === last.i) {
        const outcome = shows(act, last.doc);
        ending.push([act, outcome]);
        B.pending.delete(act);
      }
    }
    for (const ask of draws) ask.doc = null;
    B.probe.push(now() - t0);
    B.resolving += 1;
    channel.port2.postMessage(0);
  }

  // nothing in flight, nothing waiting, no frame to come
  B.idle = () => B.flying === 0 && B.pending.size === 0 && !B.scheduled && B.unframed.length === 0 && B.resolving === 0;
  // what a scenario's acts read out, closed: what is still pending is
  // unfinished
  B.take = (from) => {
    for (const act of [...B.pending]) {
      if (act.n >= from) end(act, 'unfinished');
    }
    const entries = performance.getEntriesByType('resource')
      .filter((e) => /\/ask$/.test(e.name))
      .map((e) => ({ start: e.startTime, end: e.responseEnd }));
    return {
      acts: B.acts.filter((a) => a.n >= from).map((a) => { const c = Object.assign({}, a); delete c.own; return c; }),
      asks: B.asks.map((a) => ({ i: a.i, t_send: a.t_send, t_body: a.t_body, ok: a.ok, sent: a.sent.length })),
      entries,
      probe: B.probe.splice(0),
    };
  };
})();
"""

# ---- the debugging protocol ---------------------------------------------------


def deadline_left(deadline, what):
    left = deadline - time.monotonic()
    if left <= 0:
        raise TimeoutError(f"{what}: the deadline passed")
    return left


def http_json(port, path, deadline):
    s = socket.create_connection(("127.0.0.1", int(port)), timeout=deadline_left(deadline, path))
    try:
        s.sendall(f"GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n".encode())
        data = b""
        while True:
            s.settimeout(deadline_left(deadline, path))
            chunk = s.recv(65536)
            if not chunk:
                break
            data += chunk
            head, _, body = data.partition(b"\r\n\r\n")
            length = [int(h.split(b":")[1]) for h in head.split(b"\r\n") if h.lower().startswith(b"content-length:")]
            if length and len(body) >= length[0]:
                break
        return json.loads(data.partition(b"\r\n\r\n")[2])
    finally:
        s.close()


class Socket:
    """One websocket to a debugging target: text frames, masked out."""

    def __init__(self, url):
        hostport, path = url.split("://", 1)[1].split("/", 1)
        host, port = hostport.rsplit(":", 1)
        self.s = socket.create_connection((host, int(port)), timeout=ANSWER)
        key = base64.b64encode(os.urandom(16)).decode()
        self.s.sendall(
            (f"GET /{path} HTTP/1.1\r\nHost: {hostport}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
             f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n").encode())
        head = b""
        while b"\r\n\r\n" not in head:
            head += self.s.recv(1)
        if b" 101 " not in head.split(b"\r\n")[0]:
            raise RuntimeError(head.decode(errors="replace"))
        self.next = 0

    def _exact(self, n, deadline):
        out = b""
        while len(out) < n:
            self.s.settimeout(deadline_left(deadline, "a debugging call"))
            chunk = self.s.recv(n - len(out))
            if not chunk:
                raise RuntimeError("the target closed its socket")
            out += chunk
        return out

    def _send(self, obj, deadline):
        data = json.dumps(obj).encode()
        mask = os.urandom(4)
        n = len(data)
        if n < 126:
            head = struct.pack("!BB", 0x81, 0x80 | n)
        elif n < 65536:
            head = struct.pack("!BBH", 0x81, 0x80 | 126, n)
        else:
            head = struct.pack("!BBQ", 0x81, 0x80 | 127, n)
        self.s.settimeout(deadline_left(deadline, "a debugging call"))
        self.s.sendall(head + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data)))

    def _receive(self, deadline):
        message = b""
        while True:
            b0, b1 = self._exact(2, deadline)
            n = b1 & 0x7F
            if n == 126:
                (n,) = struct.unpack("!H", self._exact(2, deadline))
            elif n == 127:
                (n,) = struct.unpack("!Q", self._exact(8, deadline))
            payload = self._exact(n, deadline)
            if b0 & 0x0F in (0x9, 0xA):
                continue
            message += payload
            if b0 & 0x80:
                return json.loads(message)

    def call(self, method, **params):
        deadline = time.monotonic() + ANSWER
        self.next += 1
        mine = self.next
        self._send({"id": mine, "method": method, "params": params}, deadline)
        while True:
            reply = self._receive(deadline)
            if reply.get("id") == mine:
                if "error" in reply:
                    raise RuntimeError(f"{method}: {reply['error']}")
                return reply.get("result", {})

    def post(self, method, **params):
        """A call sent without waiting for its reply, which a later call
        reads past."""
        self.next += 1
        self._send({"id": self.next, "method": method, "params": params}, time.monotonic() + ANSWER)

    def js(self, expression):
        r = self.call("Runtime.evaluate", expression=expression, returnByValue=True, awaitPromise=True)
        if "exceptionDetails" in r:
            raise RuntimeError(json.dumps(r["exceptionDetails"])[:2000])
        return r["result"].get("value")

    def until(self, expression, what, limit=ANSWER):
        """Wait for `expression` to hold; an evaluation a navigation cuts
        short is tried again."""
        end = time.monotonic() + limit
        while True:
            try:
                if self.js(expression):
                    return
            except RuntimeError:
                pass
            deadline_left(end, what)
            time.sleep(0.05)


def chrome():
    named = os.environ.get("ACQ_TEST_BROWSER")
    if named:
        return named
    if os.path.isfile(CHROME_MAC):
        return CHROME_MAC
    sys.exit("window-bar: no Chrome at its Mac path: name one by ACQ_TEST_BROWSER")


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def clone(pristine, work):
    """A fresh clone of the pristine copy's store under `work`, by `cp -cR`:
    the pristine copy itself is never opened by a program."""
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    store = os.path.join(work, "store")
    subprocess.run(["cp", "-cR", os.path.join(pristine, "store"), store], check=True)
    return store


def start_program(program, store, more):
    env = dict(os.environ, **MOCK, ACQ_STORE_DIR=store)
    proc = subprocess.Popen(
        [program, "--account", ACCOUNT, "--league", LEAGUE, *more],
        env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    url = proc.stdout.readline().strip()
    if not url.startswith("http://127.0.0.1:"):
        proc.kill()
        raise RuntimeError(f"the program said no URL: {url!r} {proc.stderr.read()[:2000]}")
    return proc, url


def end_program(proc):
    if proc.poll() is None:
        proc.send_signal(signal.SIGINT)
        try:
            proc.wait(10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True).stdout.strip()


def sha256(path):
    import hashlib
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def beside(*ours):
    """What else runs that would load a measurement: builds, gates, tests,
    other windows or daemons; not this tool, nor the program it measures."""
    out = subprocess.run(["pgrep", "-fl", r"cargo|rustc|gate\.sh|nextest|acq-desktop|acqd|window-bar"],
                         capture_output=True, text=True).stdout
    mine = {str(os.getpid()), *(str(p) for p in ours)}
    return [line for line in out.splitlines() if line.split(" ", 1)[0] not in mine]


# ---- input --------------------------------------------------------------------


def key(ws, ch):
    """One character typed: a key down carrying its text, then up."""
    if ch == "\b":
        args = dict(key="Backspace", code="Backspace", windowsVirtualKeyCode=8)
        ws.call("Input.dispatchKeyEvent", type="rawKeyDown", **args)
        ws.call("Input.dispatchKeyEvent", type="keyUp", **args)
        return
    ws.call("Input.dispatchKeyEvent", type="keyDown", text=ch, key=ch, unmodifiedText=ch)
    ws.call("Input.dispatchKeyEvent", type="keyUp", key=ch)


def click(ws, x, y):
    ws.call("Input.dispatchMouseEvent", type="mouseMoved", x=x, y=y)
    for t in ("mousePressed", "mouseReleased"):
        ws.call("Input.dispatchMouseEvent", type=t, x=x, y=y, button="left", clickCount=1)


def wheel(ws, x, y, dy):
    """A wheel's notch, sent without waiting: a steady wheel keeps its own
    pace, whatever the browser's acknowledgement takes."""
    ws.post("Input.dispatchMouseEvent", type="mouseWheel", x=x, y=y, deltaX=0, deltaY=dy)


def idle(ws, limit=30.0):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if ws.js("window.__bar.idle()"):
            return True
        time.sleep(0.05)
    return False


def input_box(ws, name):
    """The centre of the form's input `name`, brought into its pane's view."""
    sel = json.dumps(f'[data-input="{name}"]')
    return ws.js(f"(() => {{ const e = document.querySelector({sel}); e.scrollIntoView({{block: 'nearest'}});"
                 " const r = e.getBoundingClientRect(); return {x: r.x + r.width / 2, y: r.y + r.height / 2}; })()")


def type_into(ws, name, text, gap):
    b = input_box(ws, name)
    click(ws, b["x"], b["y"])
    for ch in text:
        key(ws, ch)
        time.sleep(gap)
    idle(ws)
    time.sleep(0.5)


def clear(ws, name, gap=0.12):
    sel = json.dumps(f'[data-input="{name}"]')
    n = ws.js(f"document.querySelector({sel}).value.length")
    b = input_box(ws, name)
    click(ws, b["x"], b["y"])
    ws.js(f"(() => {{ const e = document.querySelector({sel}); e.setSelectionRange(e.value.length, e.value.length); }})()")
    for _ in range(n):
        key(ws, "\b")
        time.sleep(gap)
    idle(ws)
    time.sleep(0.5)


def rows(ws, which):
    """The rows drawn wholly in the list's view, top to bottom: `place`
    heads (with their mark) or `item` rows, each with where to click."""
    return ws.js(
        "(() => { const l = document.getElementById('list'); const top = l.getBoundingClientRect().top"
        " + document.getElementById('heads').offsetHeight; const bottom = l.getBoundingClientRect().bottom;"
        f" return [...document.querySelectorAll('#body .row.{which}')]"
        ".map((e) => { const r = e.getBoundingClientRect(); const m = e.querySelector('.mark');"
        " return {x: r.x + 60, y: r.y + r.height / 2, top: r.top, bottom: r.bottom, row: +e.dataset.row,"
        " place: e.dataset.place, id: e.dataset.id, mark: m ? m.textContent : null}; })"
        ".filter((p) => p.top >= top && p.bottom <= bottom).sort((a, b) => a.y - b.y); })()")


# ---- the scenarios --------------------------------------------------------------


def keystrokes(ws):
    """Typing into the form at a person's pace, and fast; each text then
    cleared."""
    for name, text, gap in [
        ("name", "tabula", 0.15),
        ("name", "chaos orb", 0.06),
        ("tab", "dump", 0.15),
        ("query", "pseudo.total_life>=70", 0.10),
        ("query", "rarity=unique ilvl>=80", 0.10),
    ]:
        type_into(ws, name, text, gap)
        clear(ws, name)
    return {}


def expansions(ws):
    """With no query, the closed heads in view opened one at a time, six,
    each then closed; twice."""
    ws.js("document.getElementById('list').scrollTop = 0")
    idle(ws)
    time.sleep(0.5)
    played = {"opens": 0, "closes": 0}
    for _ in range(2):
        for _ in range(6):
            closed = [h for h in rows(ws, "place") if h["place"] is not None and h["mark"] == "▸"]
            if not closed:
                break
            pick = closed[min(len(closed) - 1, 2)]
            click(ws, pick["x"], pick["y"])
            played["opens"] += 1
            idle(ws)
            time.sleep(0.6)
        for _ in range(6):
            opened = [h for h in rows(ws, "place") if h["place"] is not None and h["mark"] == "▾"]
            if not opened:
                break
            click(ws, opened[0]["x"], opened[0]["y"])
            played["closes"] += 1
            idle(ws)
            time.sleep(0.6)
    return {"played": played}


def clicks(ws):
    """The query `rarity=unique` typed, then ten items in view clicked,
    600 ms apart; the query then cleared."""
    type_into(ws, "query", "rarity=unique", 0.0)
    played = {"clicks": 0}
    for k in range(10):
        items = rows(ws, "item")
        if not items:
            break
        pick = items[min(len(items) - 1, 3 + k * 2)]
        click(ws, pick["x"], pick["y"])
        played["clicks"] += 1
        idle(ws)
        time.sleep(0.6)
    clear(ws, "query", 0.0)
    return {"played": played}


def scroll(ws):
    """By Item over the league, the largest list: a second and a half at
    rest, a wheel of 25 px every 1/60 s for 10 s (1,500 px a second), then
    ten jumps of the scroll position to fractions of the list, as dragging
    the thumb, each held until the page is idle."""
    ws.js("(() => { const m = document.getElementById('by'); m.value = 'item'; m.dispatchEvent(new Event('change')); })()")
    idle(ws)
    time.sleep(1)
    ws.js("document.getElementById('list').scrollTop = 0")
    idle(ws)
    rows_listed = ws.js("window.__bar.count")
    b = ws.js("(() => { const r = document.getElementById('list').getBoundingClientRect();"
              " return {x: r.x + r.width / 2, y: r.y + r.height / 2}; })()")
    ws.call("Input.dispatchMouseEvent", type="mouseMoved", x=b["x"], y=b["y"])
    time.sleep(1.5)
    wheel_from = ws.js("window.__bar.acts.length")
    start = time.monotonic()
    notches = 0
    while notches < 600:
        wheel(ws, b["x"], b["y"], 25)
        notches += 1
        time.sleep(max(0.0, start + notches / 60 - time.monotonic()))
    wheeled = time.monotonic() - start
    idle(ws)
    travelled = ws.js("document.getElementById('list').scrollTop")
    time.sleep(0.5)
    wheel_to = ws.js("window.__bar.acts.length")
    jumps = 0
    for f in (0.5, 0.1, 0.9, 0.25, 1, 0.75, 0.37, 0.61, 0.83, 0):
        ws.js("(() => { const l = document.getElementById('list'); window.__bar.jump = performance.now();"
              f" l.scrollTop = Math.round((l.scrollHeight - l.clientHeight) * {f}); }})()")
        jumps += 1
        idle(ws)
        time.sleep(0.5)
    jumps_to = ws.js("window.__bar.acts.length")
    ws.js("(() => { window.__bar.jump = null; const m = document.getElementById('by'); m.value = 'tab';"
          " m.dispatchEvent(new Event('change')); })()")
    idle(ws)
    return {"played": {"jumps": jumps}, "rows": rows_listed, "wheel": [wheel_from, wheel_to], "jumps": [wheel_to, jumps_to],
            "wheeled": {"notches": notches, "seconds": wheeled, "px": travelled}}


SCENARIOS = {"keystrokes": keystrokes, "expansions": expansions, "clicks": clicks, "scroll": scroll}


def split(acts, asks, entries):
    """Each act's total and its split: before its ask, the ask, after its
    answer; an act answered from rows held has the whole as after."""
    # each ask's resource entry: the one that started at its send
    ends = {}
    for ask in asks:
        near = [e for e in entries if abs(e["start"] - ask["t_send"]) < 5]
        if near:
            ends[ask["i"]] = min(near, key=lambda e: abs(e["start"] - ask["t_send"]))["end"]
    for a in acts:
        if a["t_end"] is None:
            continue
        a["total"] = a["t_end"] - a["t_input"]
        if a.get("held") or a["ask"] is None:
            a["before"], a["ask_ms"], a["after"] = 0.0, 0.0, a["total"]
            continue
        sent = asks[a["ask"]]["t_send"]
        last = ends.get(a["ask"])
        if last is None:
            a["faults"].append("no resource timing for its ask")
            continue
        # each instant clipped into the act's own interval, so the three
        # parts are never negative and sum to the total, and how the ask
        # stood at the input read from the same instants: sent after it,
        # in flight, or answered and not yet drawn
        start = min(max(sent, a["t_input"]), a["t_end"])
        landed = min(max(last, start), a["t_end"])
        a["before"] = start - a["t_input"]
        a["ask_ms"] = landed - start
        a["after"] = a["t_end"] - landed
        a["asked"] = "after" if sent >= a["t_input"] else "in flight" if last > a["t_input"] else "landed"


def rounded(value):
    """Times to the hundredth of a millisecond: the browser's clock is
    coarser."""
    if isinstance(value, float):
        return round(value, 2)
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    if isinstance(value, list):
        return [rounded(v) for v in value]
    return value


def run(args):
    out = args.pop(0)
    opts = options(args, ["--pristine", "--work", "--program", "--scenarios"])
    pristine = opts.get("--pristine", os.path.join(ROOT, "runs/desktop-window/pristine"))
    work = os.path.abspath(opts.get("--work", os.path.join(ROOT, "runs/desktop-window/work")))
    program = opts.get("--program", os.path.join(ROOT, "target/release/acq-desktop"))
    wanted = opts.get("--scenarios", ",".join(SCENARIOS)).split(",")
    others = beside()
    if others:
        print("window-bar: these run beside the measurement, which is then not alone:\n  " + "\n  ".join(others),
              file=sys.stderr)
    store = clone(pristine, work)
    profile = os.path.join(work, "profile")
    os.makedirs(profile)
    meta = {
        "commit": git("rev-parse", "HEAD"),
        "product_commit": git("log", "-1", "--format=%H", "--", "crates", "Cargo.lock", "Cargo.toml"),
        "dirty": git("status", "--porcelain", "--", "crates", "Cargo.lock", "Cargo.toml") != "",
        "program_sha256": sha256(program),
        "load_before": os.getloadavg(),
        "beside_before": others,
    }
    proc, url = start_program(program, store, ["--no-window"])
    browser = subprocess.Popen(
        [chrome(), "--headless=new", f"--user-data-dir={profile}", "--remote-debugging-port=0",
         f"--window-size={W},{H}", "--no-first-run", "--no-default-browser-check",
         "--disable-background-networking", "--disable-component-update", "--disable-sync",
         "--disable-extensions", "--metrics-recording-only", "about:blank"],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        deadline = time.monotonic() + 2 * ANSWER
        port_file = os.path.join(profile, "DevToolsActivePort")
        while not (os.path.exists(port_file) and open(port_file).read().strip()):
            deadline_left(deadline, "the browser's port file")
            time.sleep(0.1)
        port = open(port_file).read().split()[0]
        meta["browser"] = http_json(port, "/json/version", deadline).get("Browser")
        page = next(t for t in http_json(port, "/json/list", deadline) if t["type"] == "page")
        ws = Socket(page["webSocketDebuggerUrl"])
        ws.call("Emulation.setDeviceMetricsOverride", width=W, height=H, deviceScaleFactor=1, mobile=False)
        ws.call("Page.enable")
        ws.call("Page.addScriptToEvaluateOnNewDocument", source=PROBE)
        ws.call("Page.navigate", url=url)
        ws.until("!!(window.__bar && window.__bar.asks.length && window.__bar.idle()"
                 " && document.getElementById('league').options.length > 0)", "the window's first view")
        meta["page"] = ws.js("({ua: navigator.userAgent, w: innerWidth, h: innerHeight, dpr: devicePixelRatio})")
        for name in wanted:
            time.sleep(0.5)
            before = ws.js("window.__bar.acts.length")
            started = time.time()
            extra = SCENARIOS[name](ws) or {}
            idle(ws)
            time.sleep(0.3)
            taken = ws.js(f"window.__bar.take({before})")
            split(taken["acts"], taken["asks"], taken["entries"])
            line = {"scenario": name, "started": started, "meta": meta, "acts": taken["acts"],
                    "asks": len(taken["asks"]), "probe_ms": taken["probe"], **extra,
                    "load_after": os.getloadavg(), "beside_after": beside(proc.pid)}
            with open(out, "a") as sink:
                sink.write(json.dumps(rounded(line)) + "\n")
            print(name, len(taken["acts"]), "acts", flush=True)
        meta["load_after"] = os.getloadavg()
    finally:
        browser.terminate()
        try:
            browser.wait(10)
        except subprocess.TimeoutExpired:
            browser.kill()
        end_program(proc)
    after = beside()
    if after:
        print("window-bar: these ran beside the measurement at its end:\n  " + "\n  ".join(after), file=sys.stderr)
    print(f"load averages {meta['load_before']} before, {meta.get('load_after')} after; program {proc.returncode}")


# ---- the judge -------------------------------------------------------------------


def pct(xs, p):
    if not xs:
        return None
    xs = sorted(xs)
    k = min(len(xs) - 1, max(0, round(p / 100 * (len(xs) - 1))))
    return xs[k]


def fmt(v):
    return "" if v is None else f"{v:.0f}" if v >= 10 else f"{v:.1f}"


# the kinds of act each scenario plays and judges
JUDGED = {"keystrokes": ("key",), "expansions": ("toggle",), "clicks": ("click", "key"), "scroll": ("scroll", "jump")}
NAMES = {"key": "keystroke", "click": "click", "toggle": "opening or closing", "scroll": "scroll",
         "jump": "jump"}


def judge(args):
    path = args[0]
    lines = [json.loads(line) for line in open(path) if line.strip()]
    by = {d["scenario"]: d for d in lines}
    fails = []
    for s in JUDGED:
        if s not in by:
            fails.append(f"the scenario {s} is missing")
    acts = []
    for d in lines:
        for a in d["acts"]:
            a["scenario"] = d["scenario"]
            if a["kind"] == "scroll" and a.get("jump"):
                a["kind"] = "jump"
        if d["scenario"] == "scroll":
            # the wheel's scrolls and the jumps alone: not the scrolls that
            # set the list up before them or follow its view's change
            (w0, w1), (j0, j1) = d["wheel"], d["jumps"]
            d["acts"] = [a for a in d["acts"] if (a["kind"] == "scroll" and w0 <= a["n"] < w1)
                         or (a["kind"] == "jump" and j0 <= a["n"] < j1) or a["kind"] not in ("scroll", "jump")]
        acts += d["acts"]
    out = []
    if lines:
        m = lines[0]["meta"]
        out.append(f"Commit {m['commit'][:8]} (product {m['product_commit'][:8]}{', dirty' if m['dirty'] else ''}),"
                   f" {m.get('browser')}, viewport {m['page']['w']} x {m['page']['h']},"
                   f" load {' '.join(f'{x:.2f}' for x in m['load_before'])} before and"
                   f" {' '.join(f'{x:.2f}' for x in lines[-1].get('load_after', []))} after.")
        others = m["beside_before"] + [p for d in lines for p in d.get("beside_after", [])]
        out.append("Beside it: " + ("; ".join(sorted(set(others))) if others else
                                    "no build, gate, test, other window or daemon, at its start or a scenario's end."))
        probe = [p for d in lines for p in d.get("probe_ms", [])]
        out.append(f"The probe's work in a frame: median {fmt(pct(probe, 50))} ms, worst {fmt(max(probe) if probe else None)} ms,"
                   f" over {len(probe)} frames.")
        out.append("")
    out.append("| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms |"
               " before | ask | after |")
    out.append("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    kinds = {}
    for a in acts:
        if a["kind"] in JUDGED[a["scenario"]]:
            kinds.setdefault(a["kind"], []).append(a)
    for kind in ("key", "click", "toggle", "scroll", "jump"):
        xs = kinds.get(kind, [])
        ans = [a for a in xs if a["outcome"] == "answered" and "total" in a]
        tot = [a["total"] for a in ans]
        med = lambda f: pct([a[f] for a in ans if f in a], 50)
        count = lambda o: sum(a["outcome"] == o for a in xs)
        out.append(f"| {NAMES[kind]} | {len(ans)} | {sum(bool(a.get('held')) for a in ans)} | {count('refused')} |"
                   f" {count('overtaken')} | {count('unfinished')} | {fmt(pct(tot, 50))} | {fmt(pct(tot, 90))} |"
                   f" {fmt(max(tot) if tot else None)} | {fmt(med('before'))} | {fmt(med('ask_ms'))} | {fmt(med('after'))} |")
    keyed = kinds.get("key", [])
    scrolled = [a for a in kinds.get("scroll", []) if a["outcome"] == "answered"]
    out.append("")
    out.append(f"Keystrokes: {sum(a['outcome'] == 'answered' for a in keyed)} answered;"
               f" {sum(bool(a.get('replaced')) for a in keyed)} replaced by a later edit before their ask was sent"
               f" (overtaken, not judged); {sum(a['outcome'] == 'overtaken' and not a.get('replaced') for a in keyed)}"
               f" overtaken by a later answer.")
    asked = lambda how: sum(a.get("asked") == how for a in scrolled)
    out.append(f"Scrolls of the wheel: {len(scrolled)} answered; {sum(bool(a.get('held')) for a in scrolled)} from rows"
               f" held; {asked('in flight')} on an ask in flight at their input; {asked('landed')} on an answer"
               f" come before their input and drawn after it; {asked('after')} on an ask sent after it.")
    bar = []

    def line(name, xs, within, all_within, share=0.9, fails_judge=True):
        tot = [a["total"] for a in xs if a["outcome"] == "answered" and "total" in a]
        if not tot:
            bar.append(f"- {name}: no act answered: not judged")
            if fails_judge:
                fails.append(f"{name}: no act answered")
            return
        ok = sum(t <= within for t in tot) / len(tot) >= share and max(tot) <= all_within
        bar.append(f"- {name}: {sum(t <= within for t in tot)} of {len(tot)} within {within} ms, worst {max(tot):.0f} ms"
                   f" (every one within {all_within} ms asked): {'holds' if ok else 'MISSES'}")
        if not ok and fails_judge:
            fails.append(f"{name} misses")

    keys = sorted(kinds.get("key", []), key=lambda a: a["t_input"])
    last = [a for i, a in enumerate(keys) if i + 1 == len(keys) or keys[i + 1]["t_input"] - a["t_input"] > 500]
    line("1a. The last keystroke of a burst to its list", last, 350, 700, fails_judge=False)
    line("1b. Every answered keystroke to its list", keys, 700, 700, share=1.0, fails_judge=False)
    line("2. A click to the opened item", kinds.get("click", []), 100, 200)
    line("3. A place opened or closed to its rows", kinds.get("toggle", []), 100, 200)
    line("4a. A scroll to the rows of its place", kinds.get("scroll", []) + kinds.get("jump", []), 100, 250)
    if "scroll" in by:
        # the wheel's pace, and the frames it drew with rows in view not
        # yet drawn: reported, not judged
        d = by["scroll"]
        wh = d.get("wheeled", {})
        wheel = sorted([a for a in kinds.get("scroll", [])], key=lambda a: a["t_event"])
        blank, run, longest = 0, None, 0.0
        for a in wheel:
            if a.get("missing"):
                blank += 1
                run = a["t_event"] if run is None else run
            elif run is not None:
                longest, run = max(longest, a["t_event"] - run), None
        bar.append(f"- The wheel: {wh.get('notches')} notches of 25 px in {wh.get('seconds', 0):.2f} s, the list"
                   f" {wh.get('px')} px down; {blank} of its {len(wheel)} scrolls drew rows in view not yet drawn,"
                   f" the longest such stretch {longest:.0f} ms (not judged)")
    for a in last:
        if a["outcome"] in ("overtaken", "unfinished"):
            fails.append(f"a burst's last keystroke ({a['input']} {a['text']!r}) is {a['outcome']}")
    for s, kinds_played in (("clicks", ("click",)), ("expansions", ("toggle",)), ("scroll", ("jump",))):
        if s not in by:
            continue
        played = sum(by[s].get("played", {}).values())
        xs = [a for a in acts if a["scenario"] == s and a["kind"] in kinds_played]
        if len(xs) != played:
            fails.append(f"{s} played {played} and the page saw {len(xs)}")
        for a in xs:
            if a["outcome"] != "answered":
                fails.append(f"a {NAMES[a['kind']]} of {s} is {a['outcome']}")
    for a in acts:
        parts = [a.get(k) for k in ("before", "ask_ms", "after")]
        if "total" in a and None not in parts and (min(parts) < 0 or abs(sum(parts) - a["total"]) > 0.05):
            fails.append(f"a {NAMES[a['kind']]} of {a['scenario']} has a split that is no partition of its"
                         f" {a['total']:.1f} ms: {parts}")
    for a in acts:
        if a["faults"] and a["outcome"] in ("answered", "refused"):
            fails.append(f"a {NAMES[a['kind']]} of {a['scenario']} ({a['outcome']}): {'; '.join(a['faults'][:3])}")
    print("\n".join(out + [""] + bar))
    if fails:
        print("\nThe judge fails:\n- " + "\n- ".join(fails[:40]) + (f"\n- and {len(fails) - 40} more" if len(fails) > 40 else ""))
        sys.exit(1)
    print("\nThe judge passes.")


# ---- the launch ---------------------------------------------------------------------


def alive(pid):
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True


def launch(args):
    opts = options(args, ["--pristine", "--work", "--program", "--out"])
    pristine = opts.get("--pristine", os.path.join(ROOT, "runs/desktop-window/pristine"))
    work = os.path.abspath(opts.get("--work", os.path.join(ROOT, "runs/desktop-window/launch")))
    program = opts.get("--program", os.path.join(ROOT, "target/release/acq-desktop"))
    out = opts.get("--out", os.path.join(ROOT, "runs/desktop-window/launch.jsonl"))
    store = clone(pristine, work)
    port = free_port()
    pid_file = os.path.join(work, "browser.pid")
    script = os.path.join(work, "browser.sh")
    with open(script, "w") as f:
        f.write("#!/bin/sh\n"
                f"echo $$ > '{pid_file}'\n"
                f"exec '{chrome()}' --remote-debugging-port={port} \"$@\"\n")
    os.chmod(script, 0o755)
    result = {"commit": git("rev-parse", "HEAD"), "program_sha256": sha256(program), "checks": []}
    checks = result["checks"]

    def check(ok, words):
        checks.append({"ok": bool(ok), "check": words})
        print(("ok    " if ok else "FAIL  ") + words, flush=True)
        return ok

    proc, url = start_program(program, store, ["--browser", script])
    root = url.split("#", 1)[0]
    browser_pid = None
    try:
        deadline = time.monotonic() + ANSWER
        page = None
        while page is None:
            deadline_left(deadline, "the window's page in the browser")
            try:
                targets = http_json(port, "/json/list", deadline)
                page = next((t for t in targets if t["type"] == "page" and t["url"].startswith(root)), None)
            except OSError:
                pass
            if page is None:
                time.sleep(0.2)
        result["browser"] = http_json(port, "/json/version", deadline).get("Browser")
        browser_pid = int(open(pid_file).read().strip())
        ws = Socket(page["webSocketDebuggerUrl"])
        drawn = "document.getElementById('league').options.length > 0 && !document.getElementById('list').hidden"
        ws.until(drawn, "the window's first view")
        check(True, f"the window opened in {result['browser']}")
        answers = ("fetch('ask', {method: 'POST', headers: {'Content-Type': 'application/json'},"
                   " body: JSON.stringify({address: '', acts: [], rows: {at: {row: 0}, count: 1}})})"
                   ".then((r) => r.status)")
        # the gap the grace must cover: from a page's leave to the next
        # page's `POST /here`. A script given to every page before its own
        # notes when the page sends `here` (its `sendBeacon` wrapped, so the
        # send is seen whether or not the request completes), and as the
        # page leaves records it into the tab's session storage (the
        # launch's own profile, which the page never reads): when its
        # navigation began, whether its own script ran, when it sent
        # `here`, and when it left. So every page that came is counted,
        # whichever reload made it, and the launch fails closed: a page
        # after the first whose script ran and sent no `here`, or whose
        # gap reaches the grace, fails it.
        page = ("{origin: performance.timeOrigin, ran: typeof Asker !== 'undefined',"
                " here: window.__here === undefined ? null : window.__here}")
        mark = ("(() => { const send = navigator.sendBeacon.bind(navigator);"
                " navigator.sendBeacon = (url, data) => { if (/(^|\\/)here$/.test(String(url)) && window.__here"
                " === undefined) window.__here = performance.now(); return send(url, data); };"
                " addEventListener('pagehide', () => { const log = JSON.parse(sessionStorage.getItem('__pages')"
                f" || '[]'); log.push(Object.assign({page}, {{left: Date.now()}}));"
                " sessionStorage.setItem('__pages', JSON.stringify(log)); }); })(); true")
        ws.call("Page.enable")
        ws.call("Page.addScriptToEvaluateOnNewDocument", source=mark)
        ws.js(mark)
        # the eight reloads, by what follows each: a new page drawn, a wait
        # over twice the grace and an ask; or at once, after a quarter of a
        # second or after nothing, the next reload, making a pair
        after = ["wait", "wait", 0.25, "wait", 0.0, "wait", "wait", "wait"]
        pairs = {4: " (the second of a pair a quarter of a second apart)",
                 6: " (the second of a pair sent back to back)"}
        origin = ws.js("performance.timeOrigin")
        for k, then in enumerate(after, 1):
            ws.call("Page.reload")
            if then != "wait":
                time.sleep(then)
                continue
            ws.until(f"performance.timeOrigin !== {json.dumps(origin)} && document.readyState === 'complete'"
                     f" && {drawn}", f"a new page drawn after reload {k}")
            time.sleep(2 * GRACE + 0.5)
            origin = ws.js("performance.timeOrigin")
            status = ws.js(answers)
            check(proc.poll() is None and status == 200,
                  f"reload {k}{pairs.get(k, '')}: a new page drew, and {2 * GRACE + 0.5:.1f} s on the program still"
                  f" answers an ask ({status})")
        pages = sorted(json.loads(ws.js("sessionStorage.getItem('__pages') || '[]'")) + [ws.js(f"({page})")],
                       key=lambda p: p["origin"])
        result["pages"] = pages
        gaps, leaves, cut, silent = [], [], 0, 0
        for before, came in zip(pages, pages[1:]):
            leaves.append(before["left"] - came["origin"])
            if not came["ran"]:
                cut += 1
            elif came["here"] is None:
                silent += 1
            else:
                gaps.append(came["origin"] + came["here"] - before["left"])
        check(gaps and not silent and max(gaps) < GRACE * 1000,
              f"{len(pages)} pages came; each of the {len(gaps)} after the first whose script ran sent `here`"
              f" {min(gaps, default=0):.1f} to {max(gaps, default=0):.1f} ms after the page before it left, each leave"
              f" {min(leaves, default=0):.1f} to {max(leaves, default=0):.1f} ms after the next page's navigation"
              f" began; {silent} whose script ran sent none; {cut} cut short before their script ran")
        profile = os.path.join(os.environ.get("TMPDIR", "/tmp"), f"acq-desktop-{proc.pid}")
        check(os.path.isdir(profile), f"the program's browser profile is {profile}")
        closed = time.monotonic()
        # the page closes as a person closes its window: no reply comes
        ws.post("Page.close")
        try:
            proc.wait(5)
        except subprocess.TimeoutExpired:
            pass
        took = time.monotonic() - closed
        check(proc.returncode == 0, f"the page closed, the program ended with status {proc.returncode} in {took:.2f} s")
        gone_by = time.monotonic() + max(0.0, 5 - took)
        while alive(browser_pid) and time.monotonic() < gone_by:
            time.sleep(0.1)
        check(not alive(browser_pid), "its browser is gone")
        helpers = subprocess.run(["pgrep", "-f", f"remote-debugging-port={port}"], capture_output=True, text=True).stdout.split()
        check(not helpers, f"no process of its browser is left{'' if not helpers else ': ' + ' '.join(helpers)}")
        check(not os.path.exists(profile), "its profile is removed")
    except Exception as e:
        check(False, f"the launch broke: {e}")
    finally:
        if proc.poll() is None:
            end_program(proc)
        if browser_pid and alive(browser_pid):
            os.kill(browser_pid, signal.SIGKILL)
        for pid in subprocess.run(["pgrep", "-f", f"remote-debugging-port={port}"], capture_output=True,
                                  text=True).stdout.split():
            os.kill(int(pid), signal.SIGKILL)
        result["stderr"] = proc.stderr.read()[-2000:] if proc.stderr else ""
    result["ok"] = all(c["ok"] for c in checks)
    with open(out, "a") as sink:
        sink.write(json.dumps({"launched": time.time(), **result}) + "\n")
    print("the launch holds" if result["ok"] else "the launch FAILS")
    sys.exit(0 if result["ok"] else 1)


def options(args, known):
    opts = {}
    while args:
        flag = args.pop(0)
        if flag not in known or not args:
            sys.exit(f"window-bar: {flag}: the flags are {', '.join(known)}, each with a value")
        opts[flag] = args.pop(0)
    return opts


def main():
    commands = {"run": run, "judge": judge, "launch": launch}
    if len(sys.argv) < 2 or sys.argv[1] not in commands or (sys.argv[1] != "launch" and len(sys.argv) < 3):
        sys.exit(__doc__.split("# How")[0])
    commands[sys.argv[1]](sys.argv[2:])


if __name__ == "__main__":
    main()
