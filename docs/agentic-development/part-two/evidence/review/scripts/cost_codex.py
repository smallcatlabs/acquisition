# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Cost: duration of the outside reviewer's sessions on this machine (inventory only; Mac sessions absent)."""
import csv, statistics, collections
S = WORK
R = [r for r in csv.DictReader(open(f"{os.environ['ACQ_TRANSCRIPTS']}/codex-sessions.tsv"), delimiter="\t") if r["duplicate_id"] != "yes"]
def kind(p):
    if p.startswith("You are the outside reviewer of one committed step"): return "build/fix review"
    if p.startswith("You are the outside reviewer of a brief"): return "brief review"
    return "other"
groups = collections.defaultdict(list)
for r in R:
    proj = r["project"]
    groups[(proj, r["originator"], kind(r["prompt_200"]))].append(float(r["duration_min"]))
print("project\toriginator\tkind\tn\tmedian_min\tp25\tp75\tmax\tsum_h")
for k, v in sorted(groups.items()):
    v.sort()
    q = statistics.quantiles(v, n=4) if len(v) >= 4 else [v[0], statistics.median(v), v[-1]]
    print(f"{k[0]}\t{k[1]}\t{k[2]}\t{len(v)}\t{statistics.median(v):.1f}\t{q[0]:.1f}\t{q[2]:.1f}\t{max(v):.1f}\t{sum(v)/60:.1f}")
