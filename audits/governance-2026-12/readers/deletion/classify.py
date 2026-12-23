"""Commits since a date, split by what they touch. Usage: classify.py [since] [until]
product  = crates/, search/ code? (Rust + schema + Cargo), or spikes/*/crates
gov      = AGENTS.md CLAUDE.md decisions/ REVIEW-CHECKLIST HISTORY GLOSSARY TESTING-NOTES roadmap/ .claude/ .githooks/
           .github/ ledgers, gate/docs/arch/bothy/road/trade checks and breakers, SURFACES, CONTRIBUTING, notes/, STATUS etc.
audit    = audits/ ; other = the rest (README, docs/design, search/ research, tools for trade)"""
import subprocess,sys,collections,re
since=sys.argv[1] if len(sys.argv)>1 else "2026-08-16"
until=sys.argv[2] if len(sys.argv)>2 else "2027-01-01"
G=re.compile(r"^(spikes/rust-playground/)?(AGENTS|CLAUDE|REVIEW-CHECKLIST|HISTORY|GLOSSARY|TESTING-NOTES|SURFACES|CONTRIBUTING|RUN-LEDGER|SEAT-LEDGER|DECISIONS|STATUS|PLAN|LEDGER)[^/]*\.md$|^(spikes/rust-playground/)?(decisions|roadmap|notes|\.claude|\.githooks|\.github|\.codex)/|^(spikes/rust-playground/)?tools/(gate|docs-check|arch-check|bothy|road|trade-check|githooks|committer|mutants-compare|preflight-breakers|tracer-rung-breakers|sign-acqd-breakers)|^\.cargo/mutants")
P=re.compile(r"^(spikes/rust-playground/)?crates/|^(spikes/rust-playground/)?Cargo")
log=subprocess.run(["git","log","--reverse","--no-merges",f"--since={since}",f"--until={until}","--format=%x01%h%x02%ad%x02%s","--date=short","--numstat"],capture_output=True,text=True).stdout
mon=collections.defaultdict(collections.Counter); lines=collections.defaultdict(collections.Counter)
for c in log.split("\x01")[1:]:
    h,*fs=c.strip().split("\n"); sha,d,s=h.split("\x02"); k=set(); m=d[:7]
    for f in fs:
        if not f.strip(): continue
        a,b,p=f.split("\t",2)
        t="gov" if G.match(p) else "product" if P.match(p) else "audit" if p.startswith("audits/") else "other"
        k.add(t); 
        if a!="-": lines[m][t]+=int(a)+int(b)
    mon[m]["+".join(sorted(k)) or "empty"]+=1
for m in sorted(mon):
    t=sum(mon[m].values()); go=mon[m]["gov"]; ng=sum(v for k,v in mon[m].items() if "product" not in k)
    print(m,"commits",t,"gov-only",go,f"{go/t:.0%}","no-product",ng,f"{ng/t:.0%}",dict(mon[m]),"churn",dict(lines[m]))
