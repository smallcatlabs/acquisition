import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""All 53 retired rulings: share of the last live *Why:*'s word 3-grams (lower-cased, punctuation stripped,
code spans kept as words) found in the text of the files bothy `show` names as holders, at the freeze.
A mechanical proxy for 'the reason moved with the rule', not a judgement of meaning.
Also: whether the first holder line `show` lists falls within 30 lines before the best-matching place.
python3 -I why_overlap_all.py > why_overlap_all.tsv"""
import subprocess, os, re, csv
E = os.environ["ACQ_REPO"]
D = os.path.dirname(os.path.abspath(__file__)); G = os.path.join(SHARED, "git")
ev = list(csv.DictReader(open(os.path.join(D, "..", "ruling_events.tsv")), delimiter="\t"))
files = {r["id"]: r["file_at_freeze"] for r in csv.DictReader(open(os.path.join(G, "rulings.tsv")), delimiter="\t")}
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
norm = lambda s: re.findall(r"[a-z0-9_]+", s.lower())
print("id\twhy_words\tshare_3grams_at_holders\tbest_line\tfirst_listed_line\tfirst_listed_is_reason")
for e in ev:
    for i in e["to_retired"].split():
        t = git("show", f"{e['hash']}^:{files[i]}")
        m = re.search(r"^- \*\*" + i + r"\b.*?(?=\n- |\n#|\n\n|\Z)", t, re.M | re.S)
        w = re.search(r"\*Why:\*(.*?)(\*Pinned:\*|$)", m.group(0), re.S) if m else None
        if not w: print(f"{i}\t0\tNA\t\t\t"); continue
        words = norm(w.group(1)); grams = {tuple(words[k:k+3]) for k in range(len(words) - 2)}
        sh = subprocess.run(["python3", "-I", "tools/bothy.py", "show", i], cwd=E, capture_output=True, text=True).stdout
        holders = []
        for line in sh.splitlines():
            mm = re.match(r"Held by (\S+): (.*)", line)
            if mm: holders.append((mm.group(1), [int(x) for x in re.findall(r"line (\d+)", mm.group(2))]))
        best = (0, None); found = set()
        for path, lns in holders:
            src = git("show", f"2db7dc95:{path}").split("\n")
            for k in range(len(src)):
                win = norm(" ".join(src[k:k+12])); wg = {tuple(win[j:j+3]) for j in range(len(win) - 2)}
                hit = grams & wg; found |= hit
                if len(hit) > best[0]: best = (len(hit), f"{path}:{k+1}")
        first = f"{holders[0][0]}:{holders[0][1][0]}" if holders and holders[0][1] else ""
        fr = ""
        if best[1] and first:
            bp, bl = best[1].rsplit(":", 1); fp, fl = first.rsplit(":", 1)
            fr = "yes" if bp == fp and abs(int(bl) - int(fl)) <= 30 else "no"
        print(f"{i}\t{len(words)}\t{len(found)/max(1,len(grams)):.2f}\t{best[1]}\t{first}\t{fr}")
