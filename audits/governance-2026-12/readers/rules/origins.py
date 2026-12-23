#!/usr/bin/env python3
"""The kind of event that bore each ruling, labelled by hand from its first commit's message
(the pre-registry bullet's commit where rules.py traces one) and the issue it names.
event: live    a live run or an owner's real use showed it
       review  a cold review, or the owner's review, of a build or a brief
       audit   a planned look at the whole: scan, census, audit, triage of the open issues
       seat    a blind agent at the tool
       fault   a fault met in building, a test or CI
       design  written with a planned feature's design, before its code
       session a choice made while building, with no other event named
       owner   the owner raised it himself, with none of the above named
word:  owner     his words or his acceptance are quoted or stated in the commit
       session   the commit says delegation, or claims the choice as its own
       unstated  neither
usage: origins.py <dir with rules.tsv>  -> origins.tsv and two tables on stdout"""
import csv,sys,collections
L={}
def s(ids,e,w):
    for i in ids.split():
        for k in ([i] if "-" not in i else [f"C{n}" for n in range(int(i.split("-")[0][1:]),int(i.split("-")[1][1:])+1)]): 
            assert k not in L,k; L[k]=(e,w)
s("C1 C2 C3 C4 C5 C8 C9 C11 C15 C16 C17 C33","design","unstated")   # the founding document, 2026-08-16
s("C10 C12 C13","design","owner"); s("C18 C20 C23 C26 C27 C7","session","unstated")
s("C19","live","unstated"); s("C21 C22","design","unstated"); s("C24","fault","unstated"); s("C25","live","unstated"); s("C6","design","unstated")
s("C28 C29","design","unstated"); s("C30","live","unstated"); s("C31","design","unstated"); s("C32","live","owner")
s("C34 C35 C36 C38 C39 C40 C41 C42 C45 C46 C47 C48","design","owner"); s("C37","live","owner"); s("C43 C44","design","unstated")
s("C14","owner","owner"); s("C49 C50 C51","design","owner"); s("C52","session","session"); s("C53","live","owner"); s("C54","review","owner")
s("C55 C56 C58 C59 C60 C61 C62","design","owner"); s("C57","live","owner"); s("C63","design","unstated")
s("C64-C79","design","owner"); s("C80 C81","review","owner"); s("C82 C83 C84 C85","design","owner"); s("C86","fault","unstated")
s("C87 C88","audit","owner"); s("C89-C104","design","owner"); s("C105 C106","audit","owner"); s("C107","design","owner"); s("C108","design","owner")
s("C109","session","owner"); s("C110","audit","owner"); s("C111","seat","owner"); s("C112 C113 C114","design","owner"); s("C115-C119","seat","owner")
s("C120","audit","owner"); s("C121","design","owner"); s("C122 C123 C125 C126","design","owner"); s("C124","live","owner")
s("C127 C128","audit","session"); s("C129-C135","audit","owner"); s("C136","review","session"); s("C137","fault","owner")
s("C138 C139 C140","design","owner"); s("C141","design","session"); s("C142","live","session"); s("C143","live","session")
s("C144 C145","audit","owner"); s("C146","seat","session"); s("C147","audit","session"); s("C148","design","owner"); s("C149","design","owner")
s("C150","audit","owner"); s("C151","audit","owner"); s("C152","review","owner"); s("C153 C154","audit","owner"); s("C155","owner","owner")
s("C156","review","owner"); s("C157 C158 C159 C161","design","owner"); s("C160","fault","owner"); s("C162 C163","seat","owner"); s("C164 C165","seat","owner")
s("C166","review","owner"); s("C167 C168","design","owner"); s("C169","audit","owner"); s("C170-C184","audit","owner"); s("C185","owner","owner")
s("C186","owner","owner"); s("C187a","live","owner"); s("C187b","design","owner"); s("C188","live","owner"); s("C189","live","owner"); s("C190","live","owner")
s("C191","owner","owner"); s("C192","audit","owner"); s("C193","audit","owner"); s("C194 C195","design","owner"); s("C196","fault","owner"); s("C197 C198 C199","audit","owner"); s("C200","fault","owner")
s("C201","audit","owner"); s("C202","design","owner"); s("C203","audit","owner"); s("C204 C206 C207","design","owner"); s("C205","live","session"); s("C208","design","session")
s("C209","design","owner"); s("C210 C211","review","owner"); s("C212","design","session"); s("C213","session","session"); s("C214","owner","owner"); s("C215","design","session")
s("C216 C217","design","owner"); s("C218","design","session"); s("C219 C220 C222 C223 C225 C226","design","owner"); s("C221","owner","owner"); s("C224","review","owner")
s("C227","live","session"); s("C228 C229","owner","owner"); s("C230","design","owner"); s("C231","live","owner"); s("C232 C233","design","owner"); s("C234","design","owner"); s("C235 C236","owner","owner"); s("C237","review","owner")
d=sys.argv[1]
rows=[r for r in csv.DictReader(open(d+"/rules.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE) if r["kind"]=="ruling"]
assert {r["key"] for r in rows}==set(L),({r["key"] for r in rows}^set(L))
with open(d+"/origins.tsv","w") as f:
    f.write("key\tborn\tarea\tevent\tword\tfate\theadline\n")
    for r in rows: f.write("\t".join([r["key"],r["born"],r["area"],*L[r["key"]],r["fate"],r["headline"][:120]])+"\n")
def era(b): return "to 09-30" if b<"2026-10-01" else "Oct" if b<"2026-11-01" else "Nov" if b<"2026-12-01" else "Dec"
for j,n in((0,"event"),(1,"word")):
    t=collections.Counter((L[r["key"]][j],era(r["born"])) for r in rows); E=["to 09-30","Oct","Nov","Dec"]
    print("\n"+n.ljust(10),*[e.rjust(9) for e in E],"    total")
    for k in sorted({a for a,_ in t},key=lambda k:-sum(t[k,e] for e in E)): print(k.ljust(10),*[str(t[k,e]).rjust(9) for e in E],str(sum(t[k,e] for e in E)).rjust(9))
x=collections.Counter(L[r["key"]][0] for r in rows if r["fate"]=="retired"); print("\nretired by event",dict(x))
