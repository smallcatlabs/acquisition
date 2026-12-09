"""gen3b.py (from gen3.py): writes cfg/<name>.cfg for MCR3.tla (R3.tla, round 3: the brief at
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
v('r3b_prec_c1', {}, 'PRec')
v('r3b_prec_c2_one', dict(MaxCrash='2', **ONE), 'PRec')
for c in (1, 2, 3, 4):
    v(f'r3b_loop_c{c}', dict(LOOP, MaxCrash=str(c)), 'LoopBound')
v('r3b_loop_c3_all', dict(ONE, MaxCrash='3'), 'LoopBound', note='every kind')
v('r3b_loop_c3_two', dict(Kinds='{"f", "none"}', MaxCrash='3'), 'LoopBound', note='two lanes')
v('r3b_loop_c3_jobs2', dict(LOOP, Jobs='<- J2A', LaneOf='<- LaneOf2A', MaxCrash='3'), 'LoopBound')
v('r3b_w_loop', dict(LOOP, MaxCrash='2'), 'ReachLoopEdge', note='witness')
v('r3b_w_runclose', dict(LOOP, MaxCrash='0'), 'ReachRunClose', note='witness')
v('r3b_w_cleanmark', dict(MaxCrash='0'), 'ReachCleanMark', note='R3-F1 witness, two lanes')
v('r3b_w_cleanmark_c1', dict(MaxCrash='1'), 'ReachCleanMark', note='R3-F1 witness, two lanes, one crash')
v('r3b_q4_c2_one', dict(Jobs='<- J2A', LaneOf='<- LaneOf2A', Lanes='{"A"}', MaxCrash='2', MaxRetry='1', Counters='TRUE'), Q4, 'TerminalStays')
v('r3b_q4_c1_small', dict(Jobs='<- J3', LaneOf='<- LaneOf3', MaxRetry='1', RAs='{1}', Cap='2', Kinds='{"ok", "q", "f", "none"}', Counters='TRUE'), Q4, 'TerminalStays')
v('r3b_live_one', dict(ONE, MaxBad='3', MaxCrash='2'), props='Served', spec='LiveSpec')
v('r3b_live_jobs2', dict(LOOP, Jobs='<- J2A', LaneOf='<- LaneOf2A', Kinds='{"ok", "f", "none"}', MaxBad='3', MaxCrash='2'), props='Served', spec='LiveSpec')
v('r3b_live_two', dict(MaxBad='2', MaxCrash='1'), props='Served', spec='LiveSpec')
# 6: a row found running goes back to waiting instead of failing
v('r3b_nofail_prec_c1', dict(FailRunning='FALSE'), 'PRec')
v('r3b_nofail_prec_c2_one', dict(MaxCrash='2', FailRunning='FALSE', **ONE), 'PRec')
v('r3b_nofail_loop_c3_all', dict(ONE, MaxCrash='3', FailRunning='FALSE'), 'LoopBound')
v('r3b_nofail_loop_c3_jobs2', dict(LOOP, Jobs='<- J2A', LaneOf='<- LaneOf2A', MaxCrash='3', FailRunning='FALSE'), 'LoopBound')
v('r3b_nofail_q4', dict(Jobs='<- J2A', LaneOf='<- LaneOf2A', Lanes='{"A"}', MaxCrash='2', MaxRetry='1', Counters='TRUE', FailRunning='FALSE'), 'WireR1 BlockedNeverSentAgain', note='expected to break')
# 5: the crash between the answer's file write and the outcome row
v('r3b_w_lostrow', dict(ONE, MaxCrash='1', Kinds='{"ok"}'), 'ReachLostRow', note='witness: a 2xx on file, its row found running')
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
