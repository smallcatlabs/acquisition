"""Every version of files ever under roadmap/reviews and roadmap/briefs, last text of each -> papers/ (tsv: path, first commit, date, text)"""
import subprocess,json
R='.'
g=lambda *a:subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace',check=True).stdout
cur={};out={}
for block in g('log','--reverse','--diff-filter=AM','--format=%x01%h %cs','--name-only','--','roadmap/reviews','roadmap/briefs','spikes/rust-playground/roadmap').split('\x01')[1:]:
    ls=block.strip().split('\n');h,d=ls[0].split()
    for p in ls[1:]:
        if p.endswith('.md') and ('/reviews/' in p or '/briefs/' in p): out[p]=(h,d,out.get(p,(0,0,d))[2])
J=[]
inp=''.join(f"{h}:{p}\n" for p,(h,d,f) in out.items())
r=subprocess.run(['git','-C',R,'cat-file','--batch'],input=inp.encode(),capture_output=True).stdout
i=0
for p,(h,d,f) in out.items():
    e=r.index(b'\n',i);sz=int(r[i:e].split()[2]);t=r[e+1:e+1+sz].decode(errors='replace');i=e+2+sz
    J.append(dict(path=p,commit=h,date=d,first=f,text=t))
json.dump(J,open('papers.json','w'));print(len(J),sum('/reviews/' in x['path'] for x in J))
