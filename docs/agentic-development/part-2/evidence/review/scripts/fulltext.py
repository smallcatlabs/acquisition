import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Recover each sampled finding's whole text from its review file at the freeze: the paragraph
(up to the next blank line) that contains the first 60 characters of findings.tsv's text_240.
Also return the answer's first line (the reviewer's verdict)."""
import csv, subprocess, sys, re
E = os.environ["ACQ_REPO"]
S = WORK
F = list(csv.DictReader(open(f"{SHARED}/steps/findings.tsv"), delimiter="\t"))
import collections
ordc = collections.Counter(); text = {}
for f in F:
    ordc[f["review_path"]] += 1
    text[f["review_path"].split("/")[-1][:-3] + "#" + str(ordc[f["review_path"]])] = f["text_240"]
_cache = {}
def blob(path):
    if path not in _cache:
        _cache[path] = subprocess.run(["git", "-C", E, "show", f"HEAD:{path}"], capture_output=True, text=True).stdout
    return _cache[path]
def norm(s):
    return re.sub(r"\s+", " ", s)
def full(fid, path):
    b = blob(path)
    paras = re.split(r"\n\s*\n", b)
    key = norm(text[fid])[:60]
    for p in paras:
        if key in norm(p):
            # a paragraph may hold several bullets; keep from the bullet that holds the key
            lines = p.split("\n"); out = []; on = False
            for ln in lines:
                if not on and key[:60] in norm(ln):
                    on = True
                elif on and re.match(r"^\s{0,3}([-*]|\d+\.)\s", ln) and re.search(r"P[0-3]", ln[:40]):
                    break
                if on: out.append(ln)
            return "\n".join(out) if out else p
    return text[fid] + " [TRUNCATED: paragraph not found]"
def verdict(path):
    b = blob(path).strip().split("\n")
    for ln in b:
        if ln.strip() and not ln.startswith("#") and not ln.lower().startswith("codex,"):
            return ln.strip()
    return ""
if __name__ == "__main__":
    for row in csv.DictReader(open(sys.argv[1]), delimiter="\t"):
        print("=" * 8, row["fid"], row["priority"], "round", row["round"], row["added_date"])
        print(full(row["fid"], row["review_path"]))
