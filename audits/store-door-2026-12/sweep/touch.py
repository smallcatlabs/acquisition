import sys, re, subprocess, importlib.util
spec = importlib.util.spec_from_file_location("items", sys.argv[1]); I = importlib.util.module_from_spec(spec); spec.loader.exec_module(I)
pat = re.compile(sys.argv[2])
for path in sys.argv[3:]:
    text = subprocess.run(["git","show",f"HEAD:{path}"],capture_output=True,text=True,check=True).stdout
    lines = text.split("\n")
    its = I.items(text)
    # leaf items: fns, or items with no children
    for s,e,d,k,nm in its:
        if k in ("impl","mod","trait"): continue
        body = "\n".join(lines[s-1:e])
        hits = len(pat.findall(body))
        if hits:
            print(f"{path}\t{s}\t{e}\t{e-s+1}\t{hits}\t{k} {nm}")
