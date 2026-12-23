#!/usr/bin/env python3
"""The tree at HEAD: where each ruling id stands today. Writes tree.tsv and prints totals.
A Rust test = `fn` under an attribute containing `test`; its span is its attributes+docs to the
closing brace at its own indentation (the tree is rustfmt-formatted). A "test citing" is the id in the
span; a file-header or module-level citation in a test file counts apart (test_file_line)."""
import re,subprocess,collections,os,csv
D=os.path.dirname(os.path.abspath(__file__))
ID=re.compile(r'\bC(\d{1,3})\b|(?<![A-Za-z0-9])c(\d{1,3})_')
def ids(t): return {'C%d'%int(m.group(1) or m.group(2)) for m in ID.finditer(t) if 1<=int(m.group(1) or m.group(2))<=237}
files=subprocess.run(['git','ls-files'],capture_output=True,text=True).stdout.split('\n')
tab=collections.defaultdict(collections.Counter); where=collections.defaultdict(list)
ntests=0; tests_with=0
def is_testfile(f): return '/tests/' in f or f.split('/')[-1].startswith('test')
for f in files:
    if not f or f.startswith(('audits/','roadmap/reviews')) or f.endswith(('.json','.lock','.jsonl','.tsv','.csv','.png')): 
        continue
    try: L=open(f,encoding='utf-8').read().split('\n')
    except Exception: continue
    if f.endswith('.rs'):
        used=set(); tf=is_testfile(f)
        for i,l in enumerate(L):
            m=re.match(r'(\s*)(pub |async |const )*(pub(\(\w+\))? )?(async )?fn (\w+)',l)
            if not m: continue
            j=i-1; att=False
            while j>=0 and re.match(r'\s*(///|#\[|//|\)\]|[^\s].*\)\]$)',L[j]):
                if re.match(r'\s*#\[.*test',L[j]): att=True
                j-=1
            if not att: continue
            ind=m.group(1); k=i
            while k<len(L) and L[k]!=ind+'}' : k+=1
            ntests+=1; txt='\n'.join(L[j+1:k+1]); used.update(range(j+1,k+1))
            r=ids(txt); tests_with+=bool(r)
            nm=ids(m.group(6)+' ')|ids(m.group(6))
            for x in r: tab[x]['test_fn']+=1; where[x].append(f+'::'+m.group(6))
            for x in nm: tab[x]['test_named']+=1
        intest=tf
        for i,l in enumerate(L):
            if not tf and re.match(r'#\[cfg\(test\)\]',l): 
                if i+1<len(L) and not L[i+1].rstrip().endswith(';'): intest=True
            if i in used: continue
            for x in ids(l):
                tab[x]['test_other_line' if intest else ('src_comment' if '//' in l else 'src_string')]+=1
    else:
        for l in L:
            r=ids(l)
            if not r: continue
            if f.startswith('decisions/') or f=='AGENTS.md':
                m=re.match(r'- \*\*C(\d+) ',l); own='C'+m.group(1) if m else None
                for x in r:
                    if x!=own: tab[x]['registry_xref']+=1
            elif f.startswith('.claude/skills'): c='skill'
            elif f.startswith(('tools/','.githooks/','.github/','.cargo','.config')) or f.endswith('.toml'): c='tool_line'
            elif f.startswith('roadmap/'): c='road_brief'
            else: c='doc'
            if not(f.startswith('decisions/') or f=='AGENTS.md'):
                for x in r: tab[x][c]+=1
cols=['test_named','test_fn','test_other_line','src_comment','src_string','tool_line','skill','registry_xref','road_brief','doc']
if __name__=='__main__':
    with open(D+'/tree.tsv','w') as o:
        w=csv.writer(o,delimiter='\t'); w.writerow(['id']+cols)
        for n in range(1,238): w.writerow(['C%d'%n]+[tab['C%d'%n][c] for c in cols])
    print('tests',ntests,'tests citing any id',tests_with)
    print({c:sum(tab[x][c] for x in tab) for c in cols})
