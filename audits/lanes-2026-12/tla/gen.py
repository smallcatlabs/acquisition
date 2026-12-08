"""gen.py: writes cfg/<name>.cfg, each a variant of the baseline (cfg/base.cfg's
constants). Run: python3 -I gen.py. The table VARIANTS is the record of every
check: name -> (constants overridden, invariants, properties, spec, comment)."""
import os
BASE = dict(
    Lanes='{"A", "B"}', Jobs='<- J2', LaneOf='<- LaneOf2', Flagged='{}',
    MaxRung='1', RunLen='2', MaxRetry='1', MaxCrash='0', MaxLoss='0',
    MaxBad='6', MaxCancel='0',
    Kinds='{"ok", "q", "blk", "f", "cf", "u", "none"}',
    StaleKinds='{"ok", "q", "blk", "f", "cf", "u", "none"}',
    BudgetKinds='{"q", "blk", "f", "cf", "u", "none"}',
    GSingleTrial='TRUE', GOnlyTrial='TRUE', GAllClosures='TRUE', GDisk='TRUE',
    GOneInFlight='TRUE', AtomicPickSend='TRUE', RecheckAtSend='FALSE',
    WriteOrder='"free"', WriteAhead='"no"', CrashStartCloses='FALSE', RestoreFailsAfterCrash='FALSE',
    HeadRunJoins='FALSE', Head401FailsJob='TRUE', Cap='4', Mutant='"none"')
Q2 = 'NoSendUnderClosure NoSecondTrial'
Q4 = 'SentOnlyRunning BlockedNeverSentAgain C26Bound ExtraBound WireBound'
ALLINV = 'TypeOK ' + Q2 + ' ' + Q4 + ' NoJobVanishes'
PROPS = 'OnlyTrialChanges TerminalStays'
CRASH = dict(MaxCrash='1')
REMEDY = dict(WriteAhead='"worst"', CrashStartCloses='TRUE', WriteOrder='"closureFirst"')
V = {}
def v(name, over, inv=ALLINV, props=PROPS, spec='Spec', note=''):
    V[name] = (over, inv, props, spec, note)

# --- the design as read, no crash
v('base', {}, ALLINV + ' WireNoCrash', note='design, no crash')
v('flagged', dict(Flagged='{"B"}'), ALLINV + ' WireNoCrash', note='design, lane B takes no HEAD')
v('jobs3', dict(Jobs='<- J3', LaneOf='<- LaneOf3', MaxCancel='1'), ALLINV + ' WireNoCrash', note='three jobs, a cancel')
# --- rule 5's three events
v('ev3_nocheck', dict(AtomicPickSend='FALSE'), 'NoSendUnderClosure', note='write, then send, no check at send')
v('ev3_recheck', dict(AtomicPickSend='FALSE', RecheckAtSend='TRUE'), ALLINV + ' WireNoCrash', note='write, then send, checked again, revert')
# --- crashes, the design as read
v('crash_under', CRASH, 'NoSendUnderClosure')
v('crash_under_okstale', dict(CRASH, StaleKinds='{"ok"}'), 'NoSendUnderClosure', note='answers lost to a crash are 2xx: only the write windows')
v('crash_second', CRASH, 'NoSecondTrial')
v('crash_blocked', CRASH, 'BlockedNeverSentAgain')
v('crash_c26', dict(CRASH, StaleKinds='{"ok"}'), 'C26Bound')
ONE = dict(Lanes='{"A"}', Jobs='<- J1', LaneOf='<- LaneOf1')
SMALLK = dict(Kinds='{"ok", "q", "blk", "none"}', StaleKinds='{"ok", "q", "blk"}', MaxBad='3')
v('crash_wire', dict(CRASH, **SMALLK), 'TypeOK ExtraBound WireBound SentOnlyRunning NoJobVanishes', props='TerminalStays', note='two lanes, four answer kinds')
v('crash_wire_nocrashbound', CRASH, 'WireNoCrash')
v('crash2_wire', dict(ONE, MaxCrash='2', MaxBad='4'), 'TypeOK ExtraBound WireBound SentOnlyRunning NoJobVanishes', props='TerminalStays', note='one lane, one job, two crashes, every kind')
v('crash2_wire_tight', dict(ONE, MaxCrash='2', MaxBad='4'), 'WireTight', note='is 1 + MaxRetry + crashes reached?')
v('crash_flagged_wire', dict(CRASH, **SMALLK, Flagged='{"A", "B"}'), 'TypeOK ExtraBound WireBound SentOnlyRunning WireNoCrash', props='TerminalStays')
# --- remedies
v('crash_remedy', dict(CRASH, **REMEDY), Q2)
v('crash_remedy_blocked', dict(CRASH, **REMEDY), 'BlockedNeverSentAgain')
v('crash_remedy2_blocked', dict(CRASH, **REMEDY, RestoreFailsAfterCrash='TRUE'), 'BlockedNeverSentAgain C26Bound')
v('crash_remedy2_all', dict(CRASH, **REMEDY, RestoreFailsAfterCrash='TRUE'), ALLINV)
v('crash_remedy_c26', dict(CRASH, **REMEDY), 'C26Bound')
v('crash2_remedy', dict(REMEDY, MaxCrash='2'), Q2)
v('crash_wa_rung', dict(CRASH, WriteAhead='"rung"', CrashStartCloses='TRUE', WriteOrder='"closureFirst"'), Q2)
v('crash_noWA', dict(CRASH, WriteAhead='"no"', CrashStartCloses='TRUE', WriteOrder='"closureFirst"'), Q2)
v('crash_noCSC', dict(CRASH, WriteAhead='"worst"', CrashStartCloses='FALSE', RestoreFailsAfterCrash='FALSE', WriteOrder='"closureFirst"'), Q2)
v('crash_jobFirst', dict(CRASH, WriteAhead='"worst"', CrashStartCloses='TRUE', WriteOrder='"jobFirst"'), Q2)
v('crash_free', dict(CRASH, WriteAhead='"worst"', CrashStartCloses='TRUE', WriteOrder='"free"'), Q2)
# --- the unreadable file (ruling 6)
for k in (1, 2, 3):
    v(f'loss2_K{k}', dict(MaxCrash='1', MaxLoss='1'), f'LossBound{k}', props='', note='two lanes')
    v(f'loss3_K{k}', dict(Lanes='{"A", "B", "C"}', Jobs='<- J3', LaneOf='<- LaneOf3L', MaxCrash='0', MaxLoss='1', MaxBad='4'), f'LossBound{k}', props='', note='three lanes')
# --- guard removals (design otherwise; no crash unless the guard is about crashes)
v('g_single', dict(GSingleTrial='FALSE', GOneInFlight='FALSE'), Q2)
v('g_single_1f', dict(GSingleTrial='FALSE'), Q2)
v('g_onlytrial', dict(GOnlyTrial='FALSE'), Q2)
v('g_all', dict(GAllClosures='FALSE'), Q2)
v('g_disk', dict(GDisk='FALSE', MaxCrash='1', StaleKinds='{"ok"}'), Q2)
v('g_disk_remedy', dict(REMEDY, GDisk='FALSE', MaxCrash='1'), Q2)
v('g_oneinflight', dict(GOneInFlight='FALSE'), ALLINV, props=PROPS)
v('g_oneinflight_j3', dict(GOneInFlight='FALSE', Jobs='<- J3', LaneOf='<- LaneOf3'), ALLINV, props=PROPS)
v('g_oneinflight_crash_remedy', dict(REMEDY, GOneInFlight='FALSE', Jobs='<- J3', LaneOf='<- LaneOf3', MaxCrash='1'), Q2)
v('g_onlytrial_effect', dict(GOnlyTrial='FALSE'), Q2, props='')
v('g_single_effect', dict(GSingleTrial='FALSE'), 'NoSendUnderClosure', props='')
v('g_disk_clean', dict(GDisk='FALSE'), Q2, props='', note='clean exits at the cap only, no crash')
v('w_exit', {}, 'ReachExitRestart', props='', note='a clean exit at the cap and a start reading a closure')
# --- reachability witnesses (each must be violated)
v('w_single', {}, 'ReachSingleTrial', props='')
v('w_onlytrial', {}, 'ReachOnlyTrial', props='')
v('w_all', {}, 'ReachAllClosures', props='')
v('w_disk', dict(MaxCrash='1'), 'ReachDisk', props='')
v('w_oneinflight', dict(GOneInFlight='FALSE', Jobs='<- J3', LaneOf='<- LaneOf3'), 'ReachOneInFlight', props='')
v('w_recheck', dict(AtomicPickSend='FALSE', RecheckAtSend='TRUE'), 'ReachRecheck', props='')
# --- round 2, part A
v('r2_crash2_wire_headroom', dict(ONE, MaxCrash='2', MaxBad='4', Cap='6'), 'TypeOK ExtraBound WireBound SentOnlyRunning', props='TerminalStays', note='A1: counter headroom (Cap 6 > the bound 4)')
v('r2_crash2_wire_headroom_tight', dict(ONE, MaxCrash='2', MaxBad='4', Cap='6'), 'WireTight')
v('r2_attack4_on', dict(Jobs='<- J3', LaneOf='<- LaneOf3', Flagged='{"A"}', MaxLoss='1', MaxCrash='0'), 'LossBound2', props='', note='A2: attacker section 4, one in flight per lane')
v('r2_attack4_off', dict(Jobs='<- J3', LaneOf='<- LaneOf3', Flagged='{"A"}', MaxLoss='1', MaxCrash='0', GOneInFlight='FALSE'), 'LossBound2', props='', note='A2: the same, guard removed')
v('r2_ev3_recheck_crash', dict(AtomicPickSend='FALSE', RecheckAtSend='TRUE', MaxCrash='1', Kinds='{"ok", "q", "blk", "none"}', StaleKinds='{"ok", "q", "blk"}', MaxBad='3'), 'TypeOK SentOnlyRunning ExtraBound WireBound', props='TerminalStays', note='A4: three events with a crash, as-now restore')
v('r2_live_sf', dict(MaxBad='99', Cap='3'), '', props='Served', spec='LiveSpecSF', note='A5: per-lane 2xx by strong fairness, failures unbounded')
v('r2_live_sf_blocks', dict(MaxBad='2', Cap='3', BudgetKinds='{"blk", "cf"}'), '', props='Served', spec='LiveSpecSF', note='A5: finitely many blocks, 2xx per lane by strong fairness, other failures unbounded')
v('r2_live_sf_blocks_crash', dict(MaxBad='2', Cap='3', MaxCrash='1', BudgetKinds='{"blk", "cf"}'), '', props='Served', spec='LiveSpecSF')
v('r2_live_sf_crash', dict(MaxBad='99', Cap='3', MaxCrash='1'), '', props='Served', spec='LiveSpecSF')
v('r2_w_run', {}, 'ReachRun', props='', note='is a run closure reached (two jobs, one per lane)')
v('r2_w_run_jobs3', dict(Jobs='<- J3', LaneOf='<- LaneOf3', MaxCancel='0'), 'ReachRun', props='')
v('r2_w_run_headjoins', dict(HeadRunJoins='TRUE'), 'ReachRun', props='')
# --- mutations: each must break the property named
v('m_norunningwrite', dict(Mutant='"noRunningWrite"'), 'SentOnlyRunning', props='')
v('m_uncountedretry', dict(Mutant='"uncountedRetry"'), 'ExtraBound', props='')
v('m_extraretry', dict(Mutant='"extraRetry"'), 'WireBound', props='')
v('m_replaydone', dict(Mutant='"replayDone"', MaxCrash='1'), 'TypeOK', props='TerminalStays')
# --- liveness (question 3): finite bad answers, finite crashes
LIVE = dict(MaxBad='2', Cap='3')
v('live', dict(LIVE), '', props='Served', spec='LiveSpec')
v('live_crash', dict(LIVE, MaxCrash='1'), '', props='Served', spec='LiveSpec')
v('live_flagged_crash', dict(LIVE, MaxCrash='1', Flagged='{"B"}'), '', props='Served', spec='LiveSpec')
v('live_remedy_crash', dict(LIVE, **REMEDY, MaxCrash='1'), '', props='Served', spec='LiveSpec')
v('live_rung2', dict(LIVE, MaxRung='2'), '', props='Served', spec='LiveSpec')
v('live_norestart', dict(LIVE), '', props='Served', spec='LiveSpecNoRestart')
v('live_notime', dict(LIVE), '', props='Served', spec='LiveSpecNoTime')
v('live_noanswer', dict(LIVE), '', props='Served', spec='LiveSpecNoAnswer')
v('live_bad_unbounded', dict(LIVE, MaxBad='99'), '', props='Served', spec='LiveSpec')
v('live_head401_fails', dict(LIVE, MaxBad='99', Head401FailsJob='TRUE', Kinds='{"ok", "u"}'), '', props='Served', spec='LiveSpec')
v('live_head401_keeps', dict(LIVE, MaxBad='99', Head401FailsJob='FALSE', Kinds='{"ok", "u"}'), '', props='Served', spec='LiveSpec')

os.makedirs('cfg', exist_ok=True)
for name, (over, inv, props, spec, note) in V.items():
    c = dict(BASE); c.update(over)
    lines = [f'\\* {name}: {note}' if note else f'\\* {name}', 'CONSTANTS']
    for k, val in c.items():
        lines.append(f'  {k} {val}' if val.startswith('<-') else f'  {k} = {val}')
    lines.append('VIEW view')
    lines.append(f'SPECIFICATION {spec}')
    if inv: lines.append(f'INVARIANTS {inv}')
    if props: lines.append(f'PROPERTIES {props}')
    open(f'cfg/{name}.cfg', 'w').write('\n'.join(lines) + '\n')
print(' '.join(V))
