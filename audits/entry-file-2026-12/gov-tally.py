# One letter a finding, in the review's order, read from the commit(s) that answered it.
# B behaviour of the app, daemon or a tool/check; T test, measurement or code structure only; W words only; D declined, accepted as is, or filed unbuilt.
# Briefs: B the brief's build decisions or done-when changed; W wording of the brief; D declined/accepted; U left unread by design.
S={"S01":"W","S02":"BT","S03":"BBBWW","S04":"W","S05":"B","S06":"BBT","S07":"","S08":"BBW","S09":"BBDDD","S10":"W","S11":"TTW","S12":"","S13":"B",
"S14":"BDDBWWW","S15":"BBBBTBTTW","S16":"","S17":"BBDTWWT","S18":"BTW","S19":"WD","S20":"BBW",
"S21":"WBB","S22":"T","S23":"??","S24":"","S25":"W","S26":"TTT","S27":"BBWBTW","S28":"DBTW","S29":"TT","S30":"B",
"S31":"B","S32":"WW","S33":"BBBBBBW","S34":"BBBBBW","S35":"BBBBBBW","S36":"BBWWW","S37":"UU","S38":"BBWW","S39":"BDBBWW","S40":"BBBBBBWWWW"}
from collections import Counter
for name,r in (("builds",range(1,21)),("fix rounds",range(21,31)),("briefs",range(31,41))):
    ks=["S%02d"%i for i in r]; c=Counter("".join(S[k] for k in ks))
    print(name,"reviews",len(ks),"findings",sum(c.values()),dict(c),"with a B",sum("B" in S[k] for k in ks),"clean",sum(S[k]=="" for k in ks),"words only",sum(set(S[k])=={"W"} for k in ks))
