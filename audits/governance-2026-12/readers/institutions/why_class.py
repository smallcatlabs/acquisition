#!/usr/bin/env python3
"""One reader's class for the *Why:* of each of the 181 live rulings on 2026-12-22, read from the entry alone.
H a harm or fault the Why says happened; I a harm it foresees; C a cost somebody bore (time, attention, bytes, money);
X an outside fact (GGG, the law, a platform); S a shape preferred (a definition, a principle, a capability, a wish).
python3 -I why_class.py  -> tables by area and by month of birth."""
import csv,collections,os
K={"H":"C154 C10 C83 C137 C157 C134 C225 C226 C227 C50 C224 C237 C144 C148 C149 C115 C116 C143 C146 C162 C156 C235 C236 C87 C129 C159 C211 C216 C218 C234 C179 C189 C174 C180 C175 C176 C182 C192 C103 C117 C194 C151",
"I":"C34 C35 C47 C48 C79 C155 C127 C164 C85 C112 C132 C147 C158 C82 C133 C231 C233 C210 C136 C52 C121 C138 C191 C207 C168 C187 C232 C24 C25 C32 C33 C128 C130 C131 C169 C190 C217 C220 C40 C41 C42 C64 C65 C66 C68 C72 C185 C183 C221 C177 C98 C106 C204 C28 C30 C55 C108 C124 C193 C201 C230 C167 C59 C61",
"C":"C122 C153 C135 C53 C213 C170 C171 C203 C172 C228 C178 C229 C212",
"X":"C4 C14 C110 C31 C18 C26 C205 C219 C222 C223 C58",
"S":"C1 C2 C12 C15 C38 C46 C120 C3 C7 C8 C9 C84 C27 C123 C51 C11 C13 C16 C139 C202 C206 C208 C209 C140 C22 C88 C150 C39 C43 C44 C111 C67 C71 C73 C74 C75 C78 C181 C173 C89 C97 C215 C100 C101 C102 C107 C63 C99 C113 C114 C195"}
c={i:k for k,v in K.items() for i in v.split()}
A=collections.defaultdict(collections.Counter);M=collections.defaultdict(collections.Counter);miss=[]
for r in csv.DictReader(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"lifecycle.tsv")),delimiter="\t",quoting=csv.QUOTE_NONE):
    if r["status"]!="live": continue
    k=c.pop(r["id"],None)
    if not k: miss.append(r["id"]); continue
    A[r["area"].split("/")[-1]][k]+=1; M[r["born"][:7]][k]+=1
print("unclassed",miss,"not live",sorted(c))
for T in (A,M):
    print("\t"+"\t".join("HICXS")+"\tall")
    tot=collections.Counter()
    for a in sorted(T): print(a+"\t"+"\t".join(str(T[a][k]) for k in "HICXS")+"\t"+str(sum(T[a].values()))); tot+=T[a]
    print("all\t"+"\t".join(str(tot[k]) for k in "HICXS")+"\t"+str(sum(tot.values())))
