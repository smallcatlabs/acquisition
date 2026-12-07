import sys, importlib.util
spec = importlib.util.spec_from_file_location("lines", sys.argv[1]); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
commit = sys.argv[2]
tot={}
for crate in sys.argv[3:]:
    for p in L.files(commit, crate):
        c = L.classes(commit, p)
        pr = c.count("production"); te = c.count("test"); ot=c.count("other")+c.count("data")
        print(f"{pr}\t{te}\t{ot}\t{p}")
