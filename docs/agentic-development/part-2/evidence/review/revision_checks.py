# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Checks made while revising chapter 4 after the outside attack. Run: python3 -I revision_checks.py
Each block prints one reconciliation; the rule is in the comment above it."""
import csv, json, re, collections
S = WORK
R = f"{EVIDENCE}/review"

# 1. The 46 serious marks against the 45 in the period table: which row is not a build or fix answer.
rows = list(csv.DictReader(open(f"{R}/all_p1_since_1109.tsv"), delimiter="\t"))
print("serious marks since 11-09:", len(rows), collections.Counter(r["reviews"] for r in rows))

# 2. Survival without the fix rounds, by subtraction of the fix-round cohort from the all-commit cohort.
#    Approximate: the all-commit rule diffs each commit, the fix-round rule diffs each round's range.
all_lines, all_kept = 91325, 63331      # attack/out_survival_baseline.txt
fix_lines, fix_kept = 13031, 8962       # out_d_summary.txt, rounds 2+
build_lines, build_kept = 53456, 42106  # out_d_summary.txt, round 1
rest = (all_kept - fix_kept) / (all_lines - fix_lines)
print(f"survival at 30 days: all {all_kept/all_lines:.1%}, fix rounds {fix_kept/fix_lines:.1%}, "
      f"all less fix rounds ~{rest:.1%} ({all_lines-fix_lines} lines), builds {build_kept/build_lines:.1%}")

# 3. The owner's typed, unpasted messages in this repository in the range, and those using a review word.
M = [json.loads(l) for l in open(f"{os.environ['ACQ_TRANSCRIPTS']}/owner-messages.jsonl")]
pat = re.compile(r"\b(codex|cold review|cold-review|review(?:s|ed|er|ing)?|finding(?:s)?|P1|P2|nitpick)\b", re.I)
inrange = [m for m in M if m["repository"] == "rust" and m["ts"] >= "2026-10-27T"]
typed = [m for m in inrange if m["kind"] == "typed" and not m["has_paste"]]
rev = [m for m in typed if pat.search(m["text"] or "")]
print("typed unpasted in range:", len(typed), "with a review word:", len(rev),
      "of which before 11-09:", sum(m["ts"] < "2026-11-09" for m in rev))
#    Pasted or relayed messages in range that look like a review answer (P-tags, 'Findings', 'Nitpicks', 'shape n').
looks = re.compile(r"\bP[123]\b|Findings|Not checked|Nitpicks|shape \d")
pasted = [m for m in inrange if m["has_paste"] or m["relayed"]]
print("pasted or relayed in range:", len(pasted), "looking like a review answer:",
      sum(bool(looks.search(m["text"] or "")) for m in pasted))

# 4. Net bytes added to briefs and saved reviews per ISO week (evidence/git/weekly_bytes.tsv).
for r in csv.DictReader(open(f"{SHARED}/git/weekly_bytes.tsv"), delimiter="\t"):
    b = int(r["netbytes_briefs"]) + int(r["netbytes_reviews"])
    print("week", r["iso_week"], f"briefs+reviews {b/1e6:.2f} MB")
