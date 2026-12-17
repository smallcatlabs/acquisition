import subprocess, sys, re, time, os
K='/tmp/claude-0/s/785317677639/scratchpad/poc-kernel/crates/acquisition-pacing'
P='/tmp/claude-0/s/785317677639/scratchpad/interlock.pristine.rs'
pristine=open(P).read()
M={
 "I1 own sends not counted": ("            .count() as u32;\n                expiries","            .count() as u32 * 0;\n                expiries"),
 "I2 > for >= on a window's max": ("if base + own >= max {","if base + own > max {"),
 "I3 every heard send taken as inside the report": (".filter(|(_, s)| s.heard.or(s.ended).is_none_or(|t| t >= rep.sent))",".filter(|(_, s)| s.heard.or(s.ended).is_none())"),
 "I4 Ip rules keyed per account": ('"Ip" => "ip".to_string(),','"Ip" => who.clone(),'),
 "I5 no lane rule": ("if self.sends.values().any(|s| open(&s)) {","if false && self.sends.values().any(|s| open(&s)) {"),
 "I6 blind counted sends allowed": ("let Some(quiet) = self.alone.get(route) else { return Err(Veto::Unlearned) };","let Some(quiet) = self.alone.get(route) else { return Ok(()) };"),
 "I7 gap 100 ms": ("GAP: Duration = Duration::from_millis(200)","GAP: Duration = Duration::from_millis(100)"),
 "I8 slack 0": ("SLACK: Duration = Duration::from_millis(100)","SLACK: Duration = Duration::from_millis(0)"),
 "I9 a report expires from its send, not its headers": ("let mut expiries = vec![rep.heard + period + SLACK];","let mut expiries = vec![rep.sent + period + SLACK];"),
 "I10 one blind send per endpoint dropped": ("if self.sends.values().any(|s| s.ended.is_none() && s.endpoint == endpoint) {","if false && self.sends.values().any(|s| s.ended.is_none() && s.endpoint == endpoint) {"),
}
try:
  for name in (sys.argv[1:] or list(M)):
    src=pristine
    for part in name.split('+'):
        a,b=M[[k for k in M if k.startswith(part+' ')][0]]; assert src.count(a)==1,(name,a)
        src=src.replace(a,b)
    open(K+'/src/interlock.rs','w').write(src)
    t=time.time()
    r=subprocess.run(['timeout','900','nice','-n','19','cargo','test','-q','-j','2','--release','--test','main','exhaustive','--','--nocapture'],cwd=K,capture_output=True,text=True)
    out=r.stdout+r.stderr
    ex=[l for l in out.splitlines() if l.startswith('EXH') or 'FAIL' in l and l.startswith('EXH')]
    fail=[l for l in ex if 'FAIL' in l]
    print(f"## {name}\n  exhaustive: {fail[0] if fail else ('NOT CAUGHT' if 'test result: ok' in out else 'other: '+out[-400:])}\n  wall {time.time()-t:.1f}s", flush=True)
    env=dict(os.environ,SIM_COUNT='1',SIM_SEEDS='10000',SIM_INTERLOCK='1')
    r=subprocess.run(['nice','-n','19','cargo','test','-q','-j','2','--test','main','count_violations','--','--nocapture'],cwd=K,env=env,capture_output=True,text=True)
    o=r.stdout+r.stderr
    f=re.search(r'COUNT failures by kind \(first seed\): (.*)',o); u=re.search(r'429s with the server unchanged: (\d+)',o)
    print(f"  sim (correct limiter, interlock on, 10k seeds): {f.group(1) if f else o[-300:]} | 429-unchanged {u.group(1) if u else '?'}", flush=True)
finally:
    open(K+'/src/interlock.rs','w').write(pristine)
