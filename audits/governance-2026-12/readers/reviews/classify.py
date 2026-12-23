#!/usr/bin/env python3
"""Hand classification of every finding in the 58 sampled reviews (sample.tsv), read whole by the reader.
Per finding: CLASS+flags. Build/fix reviews:  A product behaviour, B internal shape, C a test, D text, E process tools
(checks, hooks, workflows, measuring scripts). A carries who meets it: U ordinary use, R rare but real state,
H hand-made/contrived state; g = touches what GGG receives.
Brief reviews (the object is always a brief's text): lower-case letter = what the BUILT thing would have got wrong:
a product behaviour, b internal/can't build as drawn, c a done-when or test too weak, e process/measurement, t wording, commands, counts.
Fix rounds add origin: y = in what the previous fix wrote or left incomplete, s = sibling left standing, p = older, missed by an earlier round.
Answer after ':' x code changed, k tool/check changed, t test only, d text only, n not taken/filed."""
import csv,collections,os,datetime
here=os.path.dirname(os.path.abspath(__file__))
C="""4b-sitting-d1bca992 AU:x AR:x AU:x B:x D:d
1e-1f074d5a E:k E:k
1b-fixes-484fce3b Ds:d Ey:n Ey:n
2f-a-fixes-2-7edfae9d AHs:x
t5-r1-brief-5154fd1d c:d t:d
t5-r6-brief-854ae961 e:d e:d e:d t:d c:d t:d t:d t:d
151-stuck-verdict-82ac4f4c AR:x E:k
transport-seam-design-74423db0 c:d e:d c:d t:d t:d
2g-r3-fixes-fcb4dc87
words-fixes-ee0b6397 ARp:x AUs:x Dy:d
155-subject-block-brief-263ab9db a:d a:d a:d c:d a:d c:d t:d c:d
156-facts-blocks-brief-aa2e6f88 a:d a:d a:d a:d c:d c:d t:d t:d
99-web-leftovers-49a74010 AR:x C:t
seat-issues-a-a5e6b58c AU:x AR:x B:x
4-full-1-saved-fixes-c0fb7673 AHy:x
56-list-paging-fixes-d9be0d31 Cy:t
4-full-1-step6-driver-brief-024fc05f e:d e:d t:d t:d
4-full-1-step6-driver-brief-5b74928b c:d e:d b:d e:d e:d t:d
governance-tools-1-4ea724fc
daemon-209-44139af6 AR:x AR:x AH:x C:t AH:x D:d
frontends-211-fixes-1aa813be
frontends-246-fixes-9e997518 ARy:n AUs:n AUy:n
4-full-1-form-source-brief-fc653771 b:d b:d c:d c:d
4-full-1-step6-plan-jobs-brief-82b66b49 a:d a:d a:d a:d a:d a:d t:d t:d
frontends-304-fff1881b D:d
store-279-23370554 AU:x
4-full-1-step6-places-fixes-298d689b Ds:d
4-full-1-form-editor-fixes-310862a4 AUy:x AHy:x Cy:t
next-a3-brief-33586b6f e:d e:d t:d t:d t:d
gate-four-rulings-brief-622672d1 e:d e:d e:d t:d t:d t:d t:d
desktop-window-w2-e352cc51 AU:x
web-308-203bc655
4-full-1-form-place-fixes-f209f717
desktop-window-w2b-fixes-23526a56 Ey:k Ey:k
desktop-window-w4a-brief-0d5de3d1 c:d a:d a:d c:d e:d
desktop-window-seat1-brief-93c282da a:d a:d c:d a:d t:d t:d
frontends-419-449e1264
desktop-window-w4b-33f0c2e9
desktop-window-w4a-fixes-17e838c6
process-460-fixes-65d6d2db Ey:k Dy:d Ds:d
listing-brief-bea2d34e a:d b:d a:d c:d a:d c:d a:d t:d t:d
corpus-layout-design-brief-b0907d80a a:d a:d b:d e:d e:d t:d t:d t:d
values-2-0455dd03 AH:x AR:x AR:x D:d C:t
layout-2-6f2f21356
trade-rows-fixes-7196902e ARy:x Ds:d
lanes-2a-fixes-a6be39c7f ARgy:n ARy:x Cy:t Ds:d
frontends-479-door-brief-043e8183d a:d c:d c:d t:d t:d t:d
frontends-479-search-brief-e0c88048d a:d a:d a:d b:d c:d t:d t:d
breakers-592-ee9ac2f1 E:k E:k D:d D:d D:d
frontends-479-door-502fed24f AH:x C:t
desktop-578-window-fixes-c01ff1cb1 ARy:x Cy:t Cy:t
frontends-479-fixes-280a320a3 ARs:x AUs:x AUy:x AHy:x Cy:t
policy-630-first-brief-afb89796d a:d a:d a:d a:d a:d a:d c:d c:d c:d a:d t:d t:d t:d
daemon-618-brief-464ce9e13 a:d a:d c:d a:d a:d c:d c:d t:d t:d t:d
daemon-618-6e0fd2c26 AU:x AR:x AR:x AU:x AH:x
process-540-d003e5f6d E:k E:k E:k E:k E:k D:d
process-537-fixes-a5ac215cd Ey:k Ey:k Ep:k
process-537-fixes-abec5feb7 Ey:k Ey:k Ey:k"""
P={}
for l in C.splitlines(): a=l.split(); P[a[0]+".md"]=[x.split(":") for x in a[1:]]
rows=list(csv.DictReader(open(here+"/sample.tsv"),delimiter="\t")); assert {r["file"] for r in rows}==set(P),({r["file"] for r in rows}^set(P))
T=collections.defaultdict(collections.Counter); reach=collections.Counter(); org=collections.Counter(); ans=collections.Counter(); org2=collections.Counter()
for r in rows:
    half="W43-45" if r["week"]<="2026-W45" else "W46-49" if r["week"]<="2026-W49" else "W50-52"
    kind="brief" if r["stratum"]=="brief" or "-design-" in r["file"] else "build"   # a design paper filed without -brief is a brief
    for c,a in P[r["file"]]:
        T[kind,half][c[0]]+=1; T[kind,"all"][c[0]]+=1; ans[kind,c[0],a]+=1
        if kind=="build" and c[0]=="A": reach[c[1]]+=1
        if r["stratum"]=="fix": org[c[-1]]+=1
    if not P[r["file"]]: T[kind,half]["none(reviews)"]+=1; T[kind,"all"]["none(reviews)"]+=1
for k in sorted(T): n=sum(v for x,v in T[k].items() if len(x)==1); print(k,n,{x:(v,round(100*v/n)) if len(x)==1 else v for x,v in sorted(T[k].items())})
print("who meets an A finding:",dict(reach)); print("origin of fix-round findings:",dict(org)); print("answers:",{" ".join(k):v for k,v in sorted(ans.items())})
