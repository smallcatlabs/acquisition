import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# A copy of ../retired_sample.py, re-seeded (5150) and drawing from the 43 retired ids it did not draw; writes retired_sample2.txt here.
"""1e: ten retired rulings drawn with a fixed seed; for each, its last live text, its retired line, and every
comment block at the freeze that names it. Run: python3 -I retired_sample.py [SEED]  -> retired_sample.txt
The judging is by hand, in retired_sheet.tsv."""
import csv, os, re, subprocess, random, sys
E = os.environ["ACQ_REPO"]
G = os.path.join(SHARED, "git")
OUT = os.path.dirname(os.path.abspath(__file__)); EV = os.path.join(OUT, "..", "ruling_events.tsv")
SEED = int(sys.argv[1]) if len(sys.argv) > 1 else 5150
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
ret = sorted([r for r in csv.DictReader(open(os.path.join(G, "rulings.tsv")), delimiter="\t") if r["state_at_freeze"] == "retired"], key=lambda r: int(r["id"][1:]))
first = {"C29","C94","C17","C145","C198","C69","C161","C125","C54","C197"}; draw = random.Random(SEED).sample([r for r in ret if r["id"] not in first], 10)
o = open(os.path.join(OUT, "retired_sample2.txt"), "w")
o.write(f"# {len(ret)} retired at the freeze; seed {SEED}; drawn: {' '.join(r['id'] for r in draw)}\n")
for r in draw:
    i = r["id"]; f = r["file_at_freeze"]
    # last live text: the file at the parent of the commit that retired it (ruling_events.tsv)
    live = ""
    for ev in csv.DictReader(open(EV), delimiter="\t"):
        if i in ev["to_retired"].split():
            t = git("show", f"{ev['hash']}^:{f}")
            m = re.search(r"^- \*\*" + i + r"\b.*?(?=\n- |\n#|\n\n|\Z)", t, re.M | re.S)
            live = m.group(0) if m else "?"
    cur = git("show", f"2db7dc95:{f}")
    m = re.search(r"^- \*\*" + i + r"\b.*?(?=\n- |\n#|\n\n|\Z)", cur, re.M | re.S)
    o.write(f"\n{'='*100}\n{i}  ({f}; retired {r['retired_date']})\nLAST LIVE TEXT:\n{live}\n\nRETIRED LINE:\n{m.group(0) if m else '?'}\n\nCOMMENTS NAMING {i} AT THE FREEZE (outside decisions/, roadmap/, audits/):\n")
    hits = git("grep", "-n", "-E", rf"\b{i}\b", "2db7dc95", "--", ".", ":!decisions", ":!roadmap", ":!audits", ":!HISTORY.md", ":!docs").split("\n")
    for hl in hits:
        if not hl: continue
        _, path, ln, txt = hl.split(":", 3)
        o.write(f"  {path}:{ln}: {txt.strip()[:300]}\n")
    # print the comment block at the first hit of each file that begins with the id
    for hl in hits:
        if not hl: continue
        _, path, ln, txt = hl.split(":", 3)
        if re.search(rf"(//[/!]?|#)\s*{i}\b", txt):
            lines = git("show", f"2db7dc95:{path}").split("\n"); k = int(ln) - 1; j = k
            while j + 1 < len(lines) and re.match(r"\s*(//|#)", lines[j + 1]): j += 1
            o.write(f"\n  --- block at {path}:{ln}\n" + "\n".join("    " + x for x in lines[k:j + 1][:40]) + "\n")
o.close(); print(open(os.path.join(OUT, "retired_sample2.txt")).read()[:200])
