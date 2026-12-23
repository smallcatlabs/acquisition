# days open (UTC dates, to 2026-12-23) and steps closed since the issue's full createdAt, on the worktree HEAD and on main
import json,subprocess,datetime,re
W='.'
d=json.load(open('../data/open-issues.json'))
road=re.findall(r'^- #(\d+)',open('./roadmap/README.md').read(),re.M)
def n(s,ref): return len(subprocess.run(['git','-C',W,'log',ref,'--since='+s,'--grep=^Step: ','--oneline'],capture_output=True,text=True).stdout.splitlines())
for i in sorted(d,key=lambda i:i['number']):
    if any(l['name']=='trigger:step' for l in i['labels']):
        c=i['createdAt'];print(i['number'],c,(datetime.date(2026,12,23)-datetime.date.fromisoformat(c[:10])).days,n(c,'HEAD'),n(c,'main'),'ROAD %d'%(road.index(str(i['number']))+1) if str(i['number']) in road else '-')
