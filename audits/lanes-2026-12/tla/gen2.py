"""gen2.py: writes cfg/<name>.cfg for MCR.tla (Rev.tla, round 2's revised design).
Run: python3 -I gen2.py. The table is the record of every round-2 check."""
BASE = dict(Lanes='{"A", "B"}', Kinds='{"ok", "q", "blk", "f"}', Jobs='<- J2', LaneOf='<- LaneOf2', Flagged='{}',
    RAs='{1, 2}', Cap='3', D='1', SrvMax='2', MaxRetry='1',
    MaxCrash='0', MaxLost='0', MaxJumpF='0', MaxJumpB='0', JF='1', JB='2',
    R1On='TRUE', R2On='TRUE', R2Wide='TRUE', R2Pad='TRUE', ROrder='"every"', Hold='FALSE', HeadHonest='FALSE', Stale='FALSE', HonestRA='FALSE', WayLoss='TRUE', Counters='FALSE', CapC='7')
V = {}
def v(name, over, inv, props='', note=''):
    V[name] = (over, inv, props, note)
REV = {}
HOLD = dict(Hold='TRUE')
C1 = dict(MaxCrash='1', MaxRetry='0', Kinds='{"ok", "q", "blk"}', SrvMax='1')   # closures: a retry adds sends, not orderings
QC1 = dict(MaxCrash='1', Kinds='{"ok", "q", "blk"}', SrvMax='1')
Q4 = 'WireR1 C26Bound BlockedNeverSentAgain SentOnlyRunning FailedPerCrash'
Q4F = 'WireR1 C26Bound BlockedNeverSentAgain SentOnlyRunning'
v('rev_base', {}, 'PRec GNoSendUnder GNoSecondTrial ' + Q4, 'TerminalStays', 'no crash, no loss, no jump')
v('rev_closingonly', dict(ROrder='"closing"', MaxCrash='0'), 'PRec', note='R3 as worded: the file first after a closing answer only')
v('rev_prec_crash', C1, 'PRec', 'TerminalStays')
ONE = dict(Lanes='{"A"}', Jobs='<- J1', LaneOf='<- LaneOf1')
v('rev_prec_crash2', dict(C1, MaxCrash='2', **ONE), 'PRec', note='one lane')
v('rev_prec_crash_jumps', dict(C1, MaxJumpF='1', MaxJumpB='1'), 'PRec')
v('rev_prec_crash_jumps1', dict(C1, MaxJumpF='1', MaxJumpB='1', Lanes='{"A"}', Jobs='<- J1', LaneOf='<- LaneOf1'), 'PRec', note='one lane')
v('rev_prec_loss', dict(C1, MaxCrash='0', MaxLost='1', SrvMax='2'), 'PRec')
v('rev_second_crash_noR2', dict(C1, R2On='FALSE'), 'GNoSecondTrial')
v('rev_closing_crash', dict(C1, ROrder='"closing"'), 'GNoSendUnder GNoSecondTrial', note='R3 as worded, against the ghost')
v('rev_ghost_jumpF', dict(C1, MaxJumpF='1'), 'GNoSendUnder')
v('rev_ghost_jumpB', dict(C1, MaxJumpB='1'), 'GNoSendUnder GNoSecondTrial')
v('rev_prec_crash_hold', dict(C1, **HOLD), 'PRec')
v('rev_q4_crash', QC1, Q4, 'TerminalStays')
v('rev_q4_crash2', dict(MaxCrash='2', **ONE), Q4, 'TerminalStays')
v('rev_q4_crash_small', dict(QC1, RAs='{1}', Cap='2'), Q4, 'TerminalStays', note='one Retry-After length, the cap at the second rung')
v('rev_q4_crash_failed1', QC1, 'FailedPerCrash1')
v('rev_q4_failed_j3', dict(C1, Jobs='<- J3', LaneOf='<- LaneOf3'), 'FailedPerCrash', note='two jobs on A: at most one fails per lane')
v('rev_q4_crash_noR1', dict(QC1, R1On='FALSE'), 'BlockedNeverSentAgain')
v('rev_second_crash', C1, 'GNoSecondTrial')
v('rev_second_crash_hold', dict(C1, **HOLD), 'GNoSecondTrial')
v('rev_second_slow', dict(MaxLost='1', SrvMax='5'), 'GNoSecondTrial', note='a server slower than the shortest closure')
v('rev_second_deadline', dict(MaxLost='1', SrvMax='3', WayLoss='FALSE', MaxRetry='0'), 'GNoSecondTrial', note='the server decides after the deadline; nothing lost on the way')
v('rev_second_deadline_eq', dict(MaxLost='1', SrvMax='1', WayLoss='FALSE', MaxRetry='0'), 'GNoSecondTrial', note='the same, the server decides by the deadline')
v('rev_ghost_longRA_crash', dict(C1, RAs='{1, 3}', Cap='4'), 'GNoSendUnder', note='an answer longer than double the rung')
v('rev_known_crash', C1, 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_crash_hold', dict(C1, **HOLD), 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_crash_hold_asworded', dict(C1, R2Wide='FALSE', R2Pad='FALSE', **HOLD), 'GNoSendUnderK GNoSecondTrialK', note='R2 as worded, with the hold')
v('rev_known_crash_nopad', dict(C1, R2Pad='FALSE'), 'GNoSendUnderK GNoSecondTrialK', note='R2 dated from the start, widened')
v('rev_known_crash_narrow', dict(C1, R2Wide='FALSE', R2Pad='FALSE'), 'GNoSendUnderK GNoSecondTrialK', note='R2 as worded (no widening, no pad)')
v('rev_known_crash_noR2', dict(C1, R2On='FALSE'), 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_crash_longRA', dict(C1, RAs='{1, 3}', Cap='4'), 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_stale', dict(C1, Stale='TRUE'), 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_closing', dict(C1, ROrder='"closing"'), 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_jumpF', dict(C1, MaxJumpF='1'), 'GNoSendUnderK')
v('rev_known_jumpB', dict(C1, MaxJumpB='1'), 'GNoSendUnderK GNoSecondTrialK')
v('rev_known_deadline', dict(MaxLost='1', SrvMax='3', WayLoss='FALSE', MaxRetry='0', Kinds='{"ok", "q", "blk"}'), 'GNoSendUnderK GNoSecondTrialK', note='the server decides after the deadline')
v('rev_stale_crash', dict(C1, Stale='TRUE'), 'GNoSendUnder GNoSecondTrial', note='a crash may undo the last file write')
v('rev_ghost_crash', C1, 'GNoSendUnder')
v('rev_ghost_crash_hold', dict(C1, **HOLD), 'GNoSendUnder')
HON = dict(HeadHonest='TRUE', HonestRA='TRUE')
for K in range(0, 7):
    v(f'rev_costH1_K{K}', dict(C1, **ONE, **HON), f'CostTotal{K}', note='one lane, one crash, the server honest to the end of its restriction')
    v(f'rev_costH2_K{K}', dict(C1, MaxCrash='2', **ONE, **HON), f'CostTotal{K}')
    v(f'rev_costH2L_K{K}', dict(C1, **HON), f'CostTotal{K}', note='two lanes, one crash, honest')
    v(f'rev_cost2L_K{K}', dict(C1), f'CostTotal{K}', note='two lanes, one crash')
    v(f'rev_cost2_K{K}', dict(C1, MaxCrash='2', **ONE), f'CostTotal{K}', note='one lane, two crashes')
    v(f'rev_life2_K{K}', dict(C1, MaxCrash='2', **ONE), f'CostLife{K}' if K < 4 else 'CostLife3')
for K in range(0, 5):
    v(f'rev_cost1_K{K}', dict(C1, **ONE), f'CostTotal{K}', note='one lane, one crash')
    v(f'rev_cost1h_K{K}', dict(C1, HeadHonest='TRUE', **ONE), f'CostTotal{K}', note='one lane, one crash, a HEAD answers 429 in a restriction')
    v(f'rev_cost1hold_K{K}', dict(C1, **ONE, **HOLD), f'CostTotal{K}', note='one lane, one crash, the hold')
    v(f'rev_cost2hold_K{K}', dict(C1, MaxCrash='2', **ONE, **HOLD), f'CostTotal{K}', note='one lane, two crashes, the hold')
for K in range(0, 4):
    v(f'rev_cost_K{K}', C1, f'CostTotal{K}')
    v(f'rev_cost_hold_K{K}', dict(C1, **HOLD), f'CostTotal{K}')
CNT = ('Cost', 'Wire', 'C26')
import os
for name, (over, inv, props, note) in V.items():
    c = dict(BASE); c.update(over)
    if any(x in inv for x in CNT) or 'FailedPerCrash' in inv: c['Counters'] = 'TRUE'
    c['CountCost'] = 'TRUE' if 'Cost' in inv else 'FALSE'
    L = [f'\\* {name}: {note}' if note else f'\\* {name}', 'CONSTANTS']
    for k, val in c.items():
        L.append(f'  {k} {val}' if val.startswith('<-') else f'  {k} = {val}')
    L += ['VIEW view', 'SPECIFICATION Spec', f'INVARIANTS {inv}']
    if props: L.append(f'PROPERTIES {props}')
    open(f'cfg/{name}.cfg', 'w').write('\n'.join(L) + '\n')
print(' '.join(V))
