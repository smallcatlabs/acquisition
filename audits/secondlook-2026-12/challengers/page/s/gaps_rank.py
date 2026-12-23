import re
R=[]
for l in open('audits/secondlook-2026-12/readers/gaps/REPORT.md'):
    if re.match(r'\| [WPRCTMIG]\d+ \|',l):
        c=[x.strip() for x in l.strip().strip('|').split(' | ')]
        if len(c)==8: R.append(c)
print(len(R),'rows parsed')
def show(t,f):
    r=[c for c in R if f(c)]; print(f'\n{t}: {len(r)}'); [print('  ',c[0],c[1][:85],'|',c[3][:38],'|',c[5][:44],'|',c[6][:50]) for c in r]
acc=lambda c:bool(re.match(r'(owner|session|reviewer)',c[3]))
show('accepted, never looked at again, still there, met by somebody on record',lambda c:acc(c) and c[4].startswith('none') and c[7].startswith('yes') and not c[6].startswith('nobody'))
show('met by the owner himself',lambda c:re.match(r'(Owner|owner)',c[6]) or 'Owner' in c[6])
show('accepted, still there, met every day or by everyone',lambda c:acc(c) and c[7].startswith('yes') and re.search(r'[Dd]aily|every launch|every call|Everyone',c[5]))
show('a fix chosen or ruled and not built',lambda c:c[3].startswith('ruled'))
