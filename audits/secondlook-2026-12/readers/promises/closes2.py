# closes since each duty was in force: which do it, which do not
import subprocess,re
raw=subprocess.run(['git','log','--reverse','--grep=^Step: ','--format=%h%x00%cs%x00%s%x00%B%x01'],capture_output=True,text=True).stdout
R=[r.strip('\n').split('\x00') for r in raw.split('\x01') if r.strip()]
def T(name,since,pat,show=6,flags=re.I|re.S):
    s=[r for r in R if r[1]>=since]; ok=[r for r in s if re.search(pat,r[3],flags)]
    miss=[r for r in s if r not in ok]
    print(f'{name}: {len(ok)} of {len(s)} since {since}; missing e.g. '+', '.join(f'{r[0]} {r[1]}' for r in miss[-show:]))
T('open rulings count',"2026-11-20",r"trigger:ruling|ruling issues?|(open|owner's) (rulings?|decisions?)|(rulings?|decisions?|questions?)\b[^.]{0,60}\b(open|waits?|wait for him|owner)|(no|none|one|two|three|four|five|six|seven|\d+)\s+(is |are )?(open|wait)")
T('open rulings count, strict',"2026-11-20",r"trigger:ruling")
T('retired beside pinned',"2026-11-09",r"\bretire(d|s|ment)?\b")
T('names a review or says none',"2026-11-09",r"roadmap/reviews/|Review: [0-9a-f]{7}|No review:|cold review|no review")
T('Review:/No review: trailer',"2026-12-22",r"^(Review: [0-9a-f]{7}|No review:)",flags=re.M)
T('player/agent can now',"2026-11-25",r"(can now|now can|what (a|an) (player|agent|person|user))")
T('comes down question',"2026-12-22",r"comes? down|came down|put up to prove|nothing (was )?put up")
T('left open/not done',"2026-11-09",r"left (open|for)|not done here|known and left|what is left")
