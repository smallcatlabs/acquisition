"""Every live ruling, invariant, hard rule and gate stage sorted by what it protects. The sorting is
a reader's judgment (SORT below); the counts and bytes are measured. Run from the root.
A direct on a hazard | B at one remove | C correctness for a user | D the work or the record | E nothing named"""
import re,glob,collections,json
SORT={
'A':'''C14 C34 C35 C38 C79 C120 C155 C7 C127 C164 C83 C112 C132 C225 C226 C227 C31 C224 C237 C144
 C52 C138 C18 C24 C87 C26 C32 C88 C128 C205 C129 C130 C131 C169 C190 C211 C216 C217 C218 C219 C222 C223
 C44 C66 C221 C228 C193 C201 C151 C59 C61''',
'B':'''C1 C2 C4 C12 C46 C47 C110 C10 C84 C82 C133 C134 C123 C50 C51 C210 C135 C136 C13 C207 C140 C156 C168 C232 C233
 C22 C25 C33 C159 C220 C234 C39 C41 C42 C43 C111 C64 C65 C72 C74 C78 C68 C170 C175 C28 C124 C212 C167 C55 C58 C230 C171 C189 C67 C27''',
'D':'''C15 C122 C153 C154 C137 C157 C158 C191 C208 C187 C75 C179 C203 C181 C172 C185 C183 C173 C174 C178 C180 C176 C177 C182 C192 C147''',
'E':'''C71 C73'''}
cls={i:k for k,v in SORT.items() for i in v.split()}
ent={}
for f in ['AGENTS.md']+sorted(glob.glob('decisions/*.md')):
    t=open(f).read(); live=t if f=='AGENTS.md' else t.split('\n## Not doing')[0].split('\n## Retired')[0]
    for m in re.finditer(r'^- \*\*(C\d+) — .*?(?=^- \*\*C|^## |\Z)',live,re.M|re.S): ent[m[1]]=(len(m[0].encode()),f.split('/')[-1][:-3],m[0])
unk=[i for i in cls if i not in ent]; print('sorted but not live:',unk)
n=collections.Counter();b=collections.Counter();area=collections.defaultdict(collections.Counter);np=collections.Counter()
for i,(z,f,txt) in ent.items():
    k=cls.get(i,'C'); n[k]+=1;b[k]+=z;area[f][k]+=1
    if re.search(r'\*Pinned:\*\s*nothing yet',txt): np[k]+=1
T=sum(b.values())
print('live rulings',len(ent),'bytes',T)
for k in 'ABCDE': print(k,n[k],b[k],f'{100*b[k]/T:.0f}%','pinned to nothing:',np[k])
for f,c in area.items(): print(f,dict(c))
print('A with no pin:',[i for i in ent if cls.get(i)=='A' and re.search(r'\*Pinned:\*\s*nothing yet',ent[i][2])])
print('bytes of AGENTS.md',len(open('AGENTS.md','rb').read()),'invariants',len(open('AGENTS.md').read().split('## Invariants')[1].split('## Hard rules')[0].encode()),'hard rules',len(open('AGENTS.md').read().split('## Hard rules')[1].split('## The workspace')[0].encode()))
json.dump({i:cls.get(i,'C') for i in ent},open(__file__.replace('classify.py','classes.json'),'w'),indent=0)
