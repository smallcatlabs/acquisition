#!/usr/bin/env python3
"""holders.tsv: what kind of thing each live ruling's own Pinned line names, sorted by the strongest kind.
Kinds are read from the text of the line, so this is what the ruling claims, not a proof that it holds."""
import re,subprocess,collections,os,csv
D=os.path.dirname(os.path.abspath(__file__))
live=set(re.findall(r'^\s*(C\d+)\b',subprocess.run(['python3','-I','tools/bothy.py','list'],capture_output=True,text=True).stdout.split('etired')[0],re.M))
code={r['id']:r for r in csv.DictReader(open(D+'/coding.tsv'),delimiter='\t')}
t='';out=[];area=''
import glob
for f in ['AGENTS.md']+sorted(glob.glob('decisions/*.md')):
    s=open(f).read()
    for m in re.finditer(r'^- \*\*(C\d+) — (.*?)(?=^- \*\*C\d+ — |^#|\Z)',s,re.M|re.S):
        b=re.sub(r'\s+',' ',m.group(2)); p=re.search(r'\*Pinned:\*\s*(.*)$',b); p=p.group(1) if p else ''
        k=[]
        if re.search('nothing yet',p): k.append('nothing')
        if re.search(r'githooks|hook',p): k.append('hook')
        if re.search(r'arch-check|deny.toml|Cargo.toml|cargo tree',p): k.append('edge or lexical check')
        if re.search(r'clippy|unwrap_used|lint',p): k.append('lint')
        if re.search(r'tools/|workflows|nextest',p) and not k: k.append('other tool')
        if re.search(r'compile_fail|type\b|private',p): k.append('type')
        if re.search(r'\.rs|`c\d+_|tests?\b|`[a-z0-9_]{12,}`',p): k.append('test')
        if not p: continue  # a retired line has no Pinned
        out.append((m.group(1),f,'+'.join(k) or 'other',code[m.group(1)]['code'],p[:160]))
out.sort(key=lambda x:int(x[0][1:]))
with open(D+'/holders.tsv','w') as f:
    f.write('id\tfile\tkind\tdecided\tpinned\n'); [f.write('\t'.join(x)+'\n') for x in out]
print(len(out),collections.Counter(x[2] for x in out))
print('nothing, by area',collections.Counter(x[1] for x in out if 'nothing' in x[2]))
print('nothing x coding',collections.Counter(x[3] for x in out if x[2]=='nothing'),'| test-held x coding',collections.Counter(x[3] for x in out if 'test' in x[2]))
print('nothing:',[x[0] for x in out if 'nothing' in x[2]]); print('other:',[(x[0],x[4]) for x in out if x[2]=='other'])
