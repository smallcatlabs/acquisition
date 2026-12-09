"""gen3c.py (from gen3b.py): writes cfg/<name>.cfg for MCR3.tla (R3.tla, round 3: the brief at
fb71c8a02). Run: python3 -I gen3.py. The table is the record of every round-3 check."""
BASE = dict(Lanes='{"A", "B"}', Jobs='<- J2', LaneOf='<- LaneOf2', Flagged='{}',
    Kinds='{"ok", "q", "blk", "f", "none"}', RAs='{1, 2}', Cap='3', D='1', SrvMax='1',
    MaxRetry='0', MaxCrash='1', RunLen='2', MaxBad='99',
    SameRung='TRUE', HeadMark='TRUE', DoubleCount='TRUE', HeadJoinsRun='TRUE', WaitRow='TRUE',
    HeadHonest='FALSE', HonestRA='FALSE', CountCost='FALSE', Counters='FALSE', CapC='7', Ghost='FALSE', Reclose='TRUE', CountAny='FALSE', FailRunning='TRUE', GGGOnly='FALSE')
ONE = dict(Lanes='{"A"}', Jobs='<- J1', LaneOf='<- LaneOf1')
HON = dict(HeadHonest='TRUE', HonestRA='TRUE')
V = {}
def v(name, over, inv='', props='', spec='Spec', note=''):
    V[name] = (over, inv, props, spec, note)

Q4 = 'WireR1 C26Bound BlockedNeverSentAgain SentOnlyRunning FailedPerLane'
LOOP = dict(ONE, Kinds='{"f", "none"}')
v('r3c_prec_c1', {}, 'PRec')
v('r3c_prec_c2_one', dict(MaxCrash='2', **ONE), 'PRec')
for c in (1, 2, 3, 4):
    v(f'r3c_loop_c{c}', dict(LOOP, MaxCrash=str(c)), 'LoopBound', note='expected to break')
v('r3c_loop_c3_all', dict(ONE, MaxCrash='3'), 'LoopBound')
v('r3c_head_life', dict(ONE, MaxCrash='3', Kinds='{"ok", "q", "f", "none"}'), 'HeadPerLife')
v('r3c_head_life_two', dict(MaxCrash='2', Kinds='{"ok", "q", "f", "none"}'), 'HeadPerLife')
v('r3c_w_head_block', dict(ONE, MaxCrash='0'), 'HeadPerLife', note='witness: a block leaves the route unopened, a second HEAD')
v('r3c_q4_c2_one', dict(Jobs='<- J2A', LaneOf='<- LaneOf2A', Lanes='{"A"}', MaxCrash='2', MaxRetry='1', Counters='TRUE'), Q4, 'TerminalStays')
v('r3c_q4_c1_small', dict(Jobs='<- J3', LaneOf='<- LaneOf3', MaxRetry='1', RAs='{1}', Cap='2', Kinds='{"ok", "q", "f", "none"}', Counters='TRUE'), Q4, 'TerminalStays')
v('r3c_live_one', dict(ONE, MaxBad='3', MaxCrash='2'), props='Served', spec='LiveSpec')
v('r3c_live_jobs2', dict(LOOP, Jobs='<- J2A', LaneOf='<- LaneOf2A', Kinds='{"ok", "f", "none"}', MaxBad='3', MaxCrash='2'), props='Served', spec='LiveSpec')
v('r3c_live_two', dict(MaxBad='2', MaxCrash='1'), props='Served', spec='LiveSpec')
v('r3c_w_runclose', dict(LOOP, MaxCrash='0'), 'ReachRunClose')
v('r3c_w_cleanmark', dict(MaxCrash='0'), 'ReachCleanMark')
for K in range(0, 7):
    v(f'r3c_cost_1L1C_K{K}', dict(ONE, CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}')
    v(f'r3c_cost_1L2C_K{K}', dict(ONE, MaxCrash='2', CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}')
for K in range(0, 7):
    for m in ('r3b', 'r3c'):
        v(f'{m}_gcost_1L1C_K{K}', dict(ONE, CountCost='TRUE', Counters='TRUE', Ghost='TRUE', GGGOnly='TRUE', **HON), f'CostTotal{K}', note='GGG closures only')
        v(f'{m}_gcost_1L2C_K{K}', dict(ONE, MaxCrash='2', CountCost='TRUE', Counters='TRUE', Ghost='TRUE', GGGOnly='TRUE', **HON), f'CostTotal{K}')
for K in range(0, 7):
    v(f'r3b_cost_1L1C_K{K}', dict(ONE, CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}', note='MCR3b')
    v(f'r3b_cost_1L2C_K{K}', dict(ONE, MaxCrash='2', CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}', note='MCR3b')
import os
for name, (over, inv, props, spec, note) in V.items():
    c = dict(BASE); c.update(over)
    L = [f'\\* {name}: {note}' if note else f'\\* {name}', 'CONSTANTS']
    for k, val in c.items():
        L.append(f'  {k} {val}' if val.startswith('<-') else f'  {k} = {val}')
    L += ['VIEW view', f'SPECIFICATION {spec}']
    if inv: L.append(f'INVARIANTS {inv}')
    if props: L.append(f'PROPERTIES {props}')
    open(f'cfg/{name}.cfg', 'w').write('\n'.join(L) + '\n')
print(len(V))
