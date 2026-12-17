import subprocess, sys, re, time, os
K='/tmp/claude-0/s/785317677639/scratchpad/poc-kernel/crates/acquisition-pacing'
P='/tmp/claude-0/s/785317677639/scratchpad/limiter.pristine.rs'
pristine=open(P).read()
M = {
 "M1 ignore sends-since in the wait": [("let count = st.hits.saturating_add(since);\n            if let (_, Some(frees))","let count = st.hits;\n            if let (_, Some(frees))")],
 "M2 off-by-one on a window's max": [("    if count < limit.max_hits {\n        (count, None)","    if count <= limit.max_hits {\n        (count, None)")],
 "M3 drop REPORT_MARGIN": [("Duration = Duration::from_millis(100);","Duration = Duration::from_millis(0);")],
 "M4 spacing 199 ms": [("SPACING: Duration = Duration::from_millis(200)","SPACING: Duration = Duration::from_millis(199)")],
 "M5 ignore a lower reported count": [("                    state.policy = policy;\n","""                    let mut policy = policy;
                    for (new, old) in policy.rules.iter_mut().zip(&state.policy.rules) {
                        for (n, o) in new.state.iter_mut().zip(&old.state) {
                            n.hits = n.hits.max(o.hits);
                        }
                    }
                    state.policy = policy;
""")],
 "M6 count HEADs": [("if counted && let Some(state) = self.policies.get_mut(&lane)","if let Some(state) = self.policies.get_mut(&lane)")],
 "M7 busy by the lane a send started on, not its route's lane now": [(".any(|send| self.lane_of(&send.endpoint) == lane)",".any(|send| send.lane == lane)")],
 "M8 headerless answer treated as uncounted": [("                    since.answered = true;\n                    state.pacing_basis = state.pacing_basis.max(now);\n","                    since.answered = true;\n")],
 "M8b headerless answer dropped from the count": [("                    since.answered = true;\n                    state.pacing_basis = state.pacing_basis.max(now);\n","                    let _ = since;\n                    state.since.retain(|s| s.id != id);\n")],
 "M9 an older report replaces a newer": [("                if id > state.report {","                if id != state.report {")],
 "M10 no busy rule": [(".any(|send| self.lane_of(&send.endpoint) == lane)",".any(|_| false)")],
 "M11 after the window's period, unanswered not counted": [("        return if unanswered < limit.max_hits {\n            (unanswered, None)","        return if 0 < limit.max_hits {\n            (0, None)")],
 "M13 Ip rules keyed per account": [("let all_account = !policy.rules.is_empty() && policy.rules.iter().all(|r| r.name == \"Account\");","let all_account = !policy.rules.is_empty();")],
 "M14 a 2xx route's report not followed when the policy name changes": [("        let key = policy_state_key(&policy, split_endpoint_key(endpoint).1);\n","        let key = established.clone().unwrap_or_else(|| policy_state_key(&policy, split_endpoint_key(endpoint).1));\n")],
 "M12 report dated at handoff not headers (pacing basis = report's send)": [("                    state.headers_at = now;\n                    state.pacing_basis = now;","                    state.headers_at = now;\n                    state.pacing_basis = now - Duration::from_millis(1500);")],
}
which = sys.argv[1:] or list(M)
for name in which:
    src=pristine
    for a,b in M[name]:
        assert src.count(a)>=1, (name,a)
        src=src.replace(a,b,1)
    open(K+'/src/limiter.rs','w').write(src)
    if os.environ.get('MODE')=='spec':
        t=time.time()
        r=subprocess.run(['timeout','300','nice','-n','19','cargo','test','-q','-j','2','-p','acquisition-daemon','--lib','ratelimit::spec'],cwd=K,capture_output=True,text=True)
        out=r.stdout+r.stderr
        if 'could not compile' in out:
            print(f'## {name}\n  spec: DOES NOT COMPILE', flush=True); continue
        failed=sorted(set(re.findall(r'^---- ratelimit::spec::(\w+) stdout', out, re.M)))
        res=re.search(r'test result: \w+\. (\d+) passed; (\d+) failed', out)
        if r.returncode==124: print(f'## {name}\n  spec: HUNG (killed at 300 s; tests finished before the hang are not reported)', flush=True); continue
        print(f"## {name}\n  spec.rs: {res.group(2) if res else '?'} of 78 failed: {failed}\n  wall incl. build {time.time()-t:.1f}s", flush=True)
        continue
    env=dict(os.environ, SIM_SEEDS=os.environ.get('SEEDS','100000'))
    t=time.time()
    r=subprocess.run(['nice','-n','19','cargo','test','-q','-j','2','--test','main'],cwd=K,env=env,capture_output=True,text=True)
    out=r.stdout+r.stderr
    if 'error[' in out or 'error:' in out and 'could not compile' in out:
        print(f'## {name}\n  DOES NOT COMPILE'); continue
    first=re.search(r"first failure after (\d+) seeds, ([^:]+):\n(seed \d+: [^\n]*)",out)
    tl=[l.split('::')[1].split(' ')[0] for l in out.splitlines() if l.startswith('---- timelines::')]
    print(f"## {name}\n  sim: {first.group(3) + ' | after '+first.group(1)+' seeds, '+first.group(2) if first else 'NOT CAUGHT (all seeds pass)' if 'simulation' not in out.split('failures:')[-1] else 'other'}\n  timelines failing: {tl}\n  wall incl. build {time.time()-t:.1f}s", flush=True)
open(K+'/src/limiter.rs','w').write(pristine)
