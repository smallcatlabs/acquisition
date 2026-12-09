"""gen3.py: writes cfg/<name>.cfg for MCR3.tla (R3.tla, round 3: the brief at
fb71c8a02). Run: python3 -I gen3.py. The table is the record of every round-3 check."""
BASE = dict(Lanes='{"A", "B"}', Jobs='<- J2', LaneOf='<- LaneOf2', Flagged='{}',
    Kinds='{"ok", "q", "blk", "f", "none"}', RAs='{1, 2}', Cap='3', D='1', SrvMax='1',
    MaxRetry='0', MaxCrash='1', RunLen='2', MaxBad='99',
    SameRung='TRUE', HeadMark='TRUE', DoubleCount='TRUE', HeadJoinsRun='TRUE', WaitRow='TRUE',
    HeadHonest='FALSE', HonestRA='FALSE', CountCost='FALSE', Counters='FALSE', CapC='7', Ghost='FALSE', Reclose='TRUE', CountAny='FALSE')
ONE = dict(Lanes='{"A"}', Jobs='<- J1', LaneOf='<- LaneOf1')
HON = dict(HeadHonest='TRUE', HonestRA='TRUE')
V = {}
def v(name, over, inv='', props='', spec='Spec', note=''):
    V[name] = (over, inv, props, spec, note)

# A. P-rec
v('r3_prec_c0', dict(MaxCrash='0'), 'PRec LoopBound', 'TerminalStays')
v('r3_prec_c1', {}, 'PRec')
v('r3_prec_c2', dict(MaxCrash='2'), 'PRec')
v('r3_prec_c2_small', dict(MaxCrash='2', RAs='{1}', Cap='2'), 'PRec', note='two lanes, two crashes, one Retry-After length, cap at the second rung')
v('r3_prec_c2_one', dict(MaxCrash='2', **ONE), 'PRec')
# B. the crash loop: one lane, the network silent or failing, crashes anywhere
LOOP = dict(ONE, Kinds='{"f", "none"}')
for c in (1, 2, 3, 4):
    v(f'r3_loop_c{c}', dict(LOOP, MaxCrash=str(c)), 'LoopBound')
v('r3_loop_c3_two', dict(Kinds='{"f", "none"}', MaxCrash='3'), 'LoopBound', note='two lanes')
v('r3_loop_c3_all', dict(ONE, MaxCrash='3'), 'LoopBound', note='every kind')
v('r3_loop_c3_jobs2', dict(LOOP, Jobs='<- J2A', LaneOf='<- LaneOf2A', MaxCrash='3'), 'LoopBound', note='two jobs on A')
v('r3_w_loop', dict(LOOP, MaxCrash='2'), 'ReachLoopEdge', note='witness: the loop edge reached')
v('r3_w_runclose', dict(LOOP, MaxCrash='0'), 'ReachRunClose', note='witness: a run closure reached')
v('r3_noreclose_loop_c3', dict(ONE, MaxCrash='3', Reclose='FALSE'), 'LoopBound', note="N4's re-close removed")
v('r3_noreclose_loop_c3_q', dict(ONE, MaxCrash='3', Reclose='FALSE', Kinds='{"q", "none"}'), 'LoopBound')
v('r3_w_cleanmark', dict(MaxCrash='0'), 'ReachCleanMark', note='witness: a mark left at a clean exit')
v('r3_w_cleanmark_one', dict(ONE, MaxCrash='0'), 'ReachCleanMark')
v('r3_single_count_loop_c3', dict(ONE, MaxCrash='3', DoubleCount='FALSE'), 'LoopBound', note='a marked GET trial counted once')
# E. the HEAD's mark removed
for c in (2, 3):
    v(f'r3_nomark_loop_c{c}', dict(LOOP, MaxCrash=str(c), HeadMark='FALSE'), 'LoopBound')
v('r3_nomark_prec', dict(HeadMark='FALSE'), 'PRec')
# C. same rung or next: P-cost K, honest server
for K in range(0, 7):
    for rung, sr in (('same', 'TRUE'), ('next', 'FALSE')):
        v(f'r3_cost_{rung}_1L1C_K{K}', dict(ONE, SameRung=sr, CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}')
        v(f'r3_cost_{rung}_1L2C_K{K}', dict(ONE, SameRung=sr, MaxCrash='2', CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}')
        v(f'r3_cost_{rung}_2L1C_K{K}', dict(SameRung=sr, CountCost='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}')
for K in range(0, 7):
    for rung, sr in (('same', 'TRUE'), ('next', 'FALSE')):
        v(f'r3_any_{rung}_1L1C_K{K}', dict(ONE, SameRung=sr, CountCost='TRUE', CountAny='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}', note='every send under the ghost')
        v(f'r3_any_{rung}_1L2C_K{K}', dict(ONE, SameRung=sr, MaxCrash='2', CountCost='TRUE', CountAny='TRUE', Counters='TRUE', Ghost='TRUE', **HON), f'CostTotal{K}')
for rung, sr in (('same', 'TRUE'), ('next', 'FALSE')):
    v(f'r3_loop_{rung}_c3', dict(LOOP, MaxCrash='3', SameRung=sr), 'LoopBound')
# D. jobs, R-F9's mend
Q4 = 'WireR1 C26Bound BlockedNeverSentAgain SentOnlyRunning FailedPerLane'
v('r3_q4_c1', dict(Jobs='<- J3', LaneOf='<- LaneOf3', MaxRetry='1', Counters='TRUE'), Q4, 'TerminalStays')
v('r3_q4_c2_one', dict(Jobs='<- J2A', LaneOf='<- LaneOf2A', Lanes='{"A"}', MaxCrash='2', MaxRetry='1', Counters='TRUE'), Q4, 'TerminalStays')
v('r3_q4_c1_nowait', dict(Jobs='<- J3', LaneOf='<- LaneOf3', WaitRow='FALSE'), 'FailedPerLane', note='the mend removed')
v('r3_q4_c1_small', dict(Jobs='<- J3', LaneOf='<- LaneOf3', MaxRetry='1', RAs='{1}', Cap='2', Kinds='{"ok", "q", "f", "none"}'), Q4, 'TerminalStays', note='two lanes, no block, one Retry-After length')
v('r3_mut_prec', dict(MaxCrash='0', RAs='{1}', Cap='2'), 'PRec', note='mutation (MCR3m): a send ignores the every-lane closure')
# F. liveness: finitely many answers other than a 2xx (MaxBad), finitely many crashes
v('r3_live_one', dict(ONE, MaxBad='3', MaxCrash='2'), props='Served', spec='LiveSpec')
v('r3_live_jobs2', dict(LOOP, Jobs='<- J2A', LaneOf='<- LaneOf2A', Kinds='{"ok", "f", "none"}', MaxBad='3', MaxCrash='2'), props='Served', spec='LiveSpec')
v('r3_live_two', dict(MaxBad='2', MaxCrash='1'), props='Served', spec='LiveSpec')
v('r3_live_unbounded', dict(ONE, MaxBad='99', MaxCrash='0'), props='Served', spec='LiveSpec', note='no 2xx promised')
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
