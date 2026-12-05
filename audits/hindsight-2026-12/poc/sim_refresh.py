#!/usr/bin/env python3
"""SIMULATION (assumed change behaviour, not measured on a real account).

Question: with a fixed request budget per day, how stale is the store under
different ways of choosing which tabs to fetch?

World: 3,400 tabs (the owner's Standard is 3,369 with substashes). One play
session a day touches each tab with its class's probability. A change moves
the tab's item count (and so shows in the one-request listing) with
probability `visible`; otherwise it is silent (a stack size, a craft, a swap).

Policies, each given B tab fetches a day after one listing request:
  listing-order : the stale tabs in the listing's order, cut at B (a full plan stopped early)
  oldest-first  : the best a pure age rule can do: round-robin by fetch age
  count-first   : tabs whose listed count disagrees first, then oldest
  estimated     : count disagreements first, then by the chance the tab changed
                  silently since its fetch, from a per-tab rate learned from
                  what earlier fetches found (Beta posterior), ties by age
Measure, over 120 days after a full sync: of all (tab, day) touches, the share
fetched that same day; and the mean number of tabs whose stored copy is out of
date at the end of a day.
"""
import random, sys, statistics
def run(policy, B, visible, mix, days=120, seed=3):
    rng = random.Random(seed)
    p = []
    for n, prob in mix: p += [prob] * n
    rng.shuffle(p)                      # hot tabs sit anywhere in the listing
    N = len(p)
    dirty_since = [None] * N            # day the oldest unfetched change happened
    count_flag = [False] * N            # listing shows a count the store disagrees with
    last_fetch = [0] * N
    a = [1.0] * N; b = [20.0] * N       # Beta prior on "a fetch finds a silent change": mostly not
    touched_total = caught_total = 0; stale_days = 0
    for day in range(1, days + 1):
        touched = set()
        for i in range(N):
            if rng.random() < p[i]:
                touched.add(i)
                if dirty_since[i] is None: dirty_since[i] = day
                if rng.random() < visible: count_flag[i] = True
        if policy == 'listing-order': order = list(range(N))
        elif policy == 'oldest-first': order = sorted(range(N), key=lambda i: last_fetch[i])
        elif policy == 'count-first': order = sorted(range(N), key=lambda i: (not count_flag[i], last_fetch[i]))
        else:
            def score(i):
                rate = a[i] / (a[i] + b[i]); gap = day - last_fetch[i]
                return (not count_flag[i], -(1 - (1 - rate) ** gap), last_fetch[i])
            order = sorted(range(N), key=score)
        fetched = order[:B]
        for i in fetched:
            found = dirty_since[i] is not None
            if policy == 'estimated':
                if found and not count_flag[i]: a[i] += 1
                elif not found: b[i] += max(1, day - last_fetch[i])
            dirty_since[i] = None; count_flag[i] = False; last_fetch[i] = day
        touched_total += len(touched); caught_total += len(touched & set(fetched))
        stale_days += sum(1 for d in dirty_since if d is not None)
    return caught_total / max(1, touched_total), stale_days / days, touched_total / days
MIXES = {
  'A: 12 hot, 60 warm, 300 cold, 3028 dormant': [(12, .9), (60, .10), (300, .005), (3028, .0002)],
  'B: flatter: 40 hot, 200 warm, 1000 cold, 2160 dormant': [(40, .6), (200, .08), (1000, .01), (2160, .001)],
}
for name, mix in MIXES.items():
    for visible in (0.5, 0.8):
        print(f'\nmix {name} | a change shows in the listed count {int(visible*100)}% of the time')
        print(f'  {"policy":14} | {"B=30/day (one window, ~6 min)":>34} | {"B=300/day (~1 h)":>34}')
        for pol in ('listing-order', 'oldest-first', 'count-first', 'estimated'):
            cells = []
            for B in (30, 300):
                rs = [run(pol, B, visible, mix, seed=s) for s in (1, 2, 3)]
                cells.append(f'same day {100*statistics.mean(r[0] for r in rs):5.1f}% · stale tabs {statistics.mean(r[1] for r in rs):6.1f}')
            print(f'  {pol:14} | {cells[0]:>34} | {cells[1]:>34}')
        print(f'  (tabs touched per day: about {run("oldest-first", 30, visible, mix)[2]:.0f} of {sum(n for n,_ in mix)})')
