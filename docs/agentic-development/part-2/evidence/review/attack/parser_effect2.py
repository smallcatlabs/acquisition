import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Second pass on the parser: (a) build/fix answers counted as 'with a finding' only through
untagged items, read for severity words in any position of a finding's head and for 'Findings: none';
(b) which reviewer family wrote each build/fix answer, from the answer's own head (first 600 chars)."""
import csv, subprocess, re, collections
S = WORK
E = os.environ["ACQ_REPO"]
R = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")
     if r["kind"] == "answer" and r["reviews"] in ("build", "fixes")]
def blob(p): return subprocess.run(["git", "-C", E, "show", f"2db7dc95:{p}"], capture_output=True, text=True).stdout
sev = re.compile(r"^\s*(?:[-*]\s+|\*\*)?\**\s*(?:\d+\.\s*)?\**\s*(Critical|High|Medium|Low)\b", re.I | re.M)
none_re = re.compile(r"Findings:\s*\**\s*none", re.I)
out = []
for r in R:
    ptags = sum(int(r[k]) for k in ("P0", "P1", "P2", "P3"))
    if ptags == 0 and int(r["untagged"]) > 0:
        b = blob(r["path"]); c = collections.Counter(m.group(1).lower() for m in sev.finditer(b))
        out.append((r["path"].split("/")[-1], r["round"], int(r["untagged"]), dict(c), bool(none_re.search(b))))
for o in out: print(*o)
print("untagged-only answers:", len(out), " saying 'Findings: none':", sum(o[4] for o in out),
      " with High/Medium/Critical:", sum(1 for o in out if any(k in o[3] for k in ("high", "medium", "critical"))))
fam = collections.Counter(); famr1 = collections.Counter()
for r in R:
    h = blob(r["path"])[:600]
    f = ("claude-family" if re.search(r"\b(Opus|Sonnet|Fable|Claude|Haiku)\b", h) else
         "codex" if re.search(r"Codex|GPT|gpt-", h) else "unstated")
    fam[f] += 1
    if r["round"] == "1": famr1[f] += 1
print("reviewer family named in the answer's head, build/fix answers:", dict(fam), " round 1:", dict(famr1))
print("table's reviewer column:", collections.Counter(r["reviewer"] or "blank" for r in R))
