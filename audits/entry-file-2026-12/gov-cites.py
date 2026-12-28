import subprocess,re,collections
g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True).stdout
log=[x.split("\x00") for x in g("log","--since=2026-10-19","--format=%h%x00%as%x00%s%x00%b%x01").split("\x01") if "\0" in x]
print("commits since 2026-10-19",len(log))
ids="C1 C2 C4 C12 C14 C15 C34 C35 C38 C46 C47 C48 C79 C110 C120 C122 C153 C154 C170 C171 C179 C203 C181 C172 C185 C183 C221 C189 C228 C173 C174 C178 C180 C175 C176 C177 C182 C192 P1 P2 P3 P4 P5 P6".split()
import glob
rev=subprocess.run(["git","log","--all-match","--diff-filter=A","--format=","-p","--","roadmap/reviews"],capture_output=True,text=True,errors="replace").stdout
for i in ids:
    n=[x for x in log if re.search(r"\b"+i+r"\b",x[2]+"\n"+x[3])]
    code=subprocess.run(["git","grep","-lw",i,"--","crates","tools",".githooks",".github"],capture_output=True,text=True).stdout.split()
    r=len(re.findall(r"^\+.*\b"+i+r"\b",rev,re.M))
    print(i,"commits",len(n),"codefiles",len(code),"reviewlines",r)
