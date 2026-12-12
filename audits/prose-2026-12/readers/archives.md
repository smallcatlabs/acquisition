# Reader 1 (Opus): archive containers — condensed hand-back, 2026-12-11 (HEAD 3119af47a)

Scripts: scratchpad/archive/{size,refs,sim,noise,noise2,briefs,nis}.py

## Size
| Container | files | bytes | last commit Oct/Nov/Dec |
|---|---|---|---|
| roadmap/briefs | 229 | 2,973,764 | 80/103/46 |
| roadmap/reviews | 779 | 2,553,670 | 179/463/137 |
| audits (md) | 297 | 4,012,634 | 66/194/37 |
| audits (non-md) | 1,236 | 17,692,519 | 52/145/1039 |
| STATE-* ×2, LEDGER, LANG-RETRO, GUI-NOTES, TEST-SHAPE, TIME-SEAM | 7 | 353,436 | Oct/Nov |
| HISTORY, RUN-LEDGER, SEAT-LEDGER | 3 | 97,574 | Dec |
| search ledgers ×4 | 4 | 158,438 | Oct/Nov |

Set's markdown 10.15 MB; with audits' non-md 27.8 MB in ~2,555 files, of a 97.7 MB / 3,288-file tracked tree. Last week added 191,830 lines to audits/lanes-2026-12 alone. audits non-md: desktop .jsonl transcripts 7.5 MB; lanes .trace 4.55 MB, .txt 1.49 MB, 717 TLA+ files that NO tool, workflow or Cargo file runs. No images tracked anywhere. search/*/data (48 MB) is read by tests via include_str! and is outside the set.

## References in
| Target | exec/code | live governing text | archive-only | open issues citing |
|---|---|---|---|---|
| briefs | 5 | 10 | 701 | 23 |
| reviews | 4 | 8 | 267 | 10 |
| audits | 3 | 12 (+3 ground truth) | 216 | 42 |
| STATE/LANG-RETRO/GUI-NOTES/TEST-SHAPE/TIME-SEAM | 0 | 0 | 35/5/46/35/44 | 1/0/2/2/0 |
| roadmap/LEDGER | 0 | 2 | 51 | 0 |
| HISTORY | 2 | 8 | 40 | 0 |
| RUN-LEDGER | 12 | 8 (+10) | 52 | 2 |
| SEAT-LEDGER | 2 | 3 | 17 | 0 |
| search ledgers | 63 | 7 | 72 | 2 |
71 of 124 open issues cite an archive path.

What breaks on deletion: no Rust reads the set. The gate's own checks do: docs-check stage 6 (119 backticked .md names: search/LEDGER ×40, brief names ×31 incl. 19 in web.rs/browser.rs, RUN-LEDGER ×10, MEASUREMENTS ×8, HISTORY ×8, DIGEST ×7…), bothy check (21 registry paths), cold-review skill (cats the two prompts; counts rounds by `ls roadmap/reviews`), docs-check-breakers (writes roadmap/reviews/zz-breaker.md).

Load-bearing subset: briefs → TEMPLATE, REVIEW-PROMPT, BRIEF-REVIEW-PROMPT + briefs of open road items (#528 lanes-design, lanes-1c; #447 account-id-design, keyring-id*; #484 values-2; #43 43-prune-ruling; #318 seat-web-form-stat-bound; #457 hindsight-4-design). reviews → none by content. audits → 5 files decisions/ cites, 2 lanes files ground truth cites as a claim's Record, whole-review-2026-11/NEXT.md (backlog for #366 #368 #473 #474), seat record dirs.

No search-hiding config exists (.ignore, .rgignore, ripgreprc, settings deny): none.

## Search noise (git grep -c -w, 25 terms)
Median archive share: 31% overall; 62% for ruling ids (C176 92%, C153 95%, C175 94%, C34 71%, C85 62%, C122 61%; C222 8%), 22% symbols, 0% wording. Hit lines: archive 995, code 940, live 56. Output bytes: `git grep -w C153` 81 KB, 79 KB from 110 archive files; C122 141 KB, 108 KB archive.

## Unshipped work in briefs (25 sampled)
15 of 25 have a Step: close. Three live commitments would be orphaned by deletion:
1. roadmap/briefs/lanes-design.md "The rules" 5 and 6 (crash = an answer of nothing; the token at send): owner-ruled, recorded NOWHERE else.
2. keyring-id.md: the unbuilt brief for #447 (second on the road), holding a drafted ruling entry.
3. "A table of declared limits" (lanes-design, Not in scope): no issue.
Single files: STATE ×2, roadmap/LEDGER, TIME-SEAM, LANG-RETRO superseded; GUI-NOTES largely (but §6.3 backs #202); TEST-SHAPE NOT superseded (#142, #143 on the road cite §2/§3).

## Rules that write into these containers
AGENTS.md:190,192,194 · process C173 (design brief), C177 (review "saved whole… committed before the round that answers it"; docs-check.sh:64 "kept there for good") · process.md:43 Not doing: deleting reviews/briefs "not until a reader is slowed by them" · cold-review SKILL:55–61 · session-close:84 (HISTORY line) · live-run:22,242 · seat:17,113 · research-track:26.

## Verdicts
- reviews/: DELETE at each step's close, cited `path` at `sha`; count rounds from git. Against: 10 open issues cite; C177 "kept for good".
- briefs/: KEEP template+prompts+open-step briefs; delete the rest at close (rewrite ~25 code citations to `at <commit>`). Against: a design brief holds owner rulings before they are registered.
- audits/: KEEP ~9 named files + seat records while open; delete the rest incl. 17.7 MB non-md. Against: 42 open issues cite; the TLA model is the lanes design's only machine check though nothing runs it.
- STATE, roadmap/LEDGER, LANG-RETRO, TIME-SEAM, GUI-NOTES: DELETE (repoint #100 #202 #95). TEST-SHAPE: keep until #142/#143 close.
- HISTORY: either. RUN-LEDGER: KEEP (only committed trace of live runs; runs/ is gitignored). SEAT-LEDGER, search ledgers: KEEP.

Git recovers all content; what gets harder is FINDING: `git log -S<phrase>` took 5.8 s over 6,739 commits and needs a phrase you already know; by path 0.27 s. process.md:43's trigger ("a reader is slowed") is met for ruling-id searches. "Delete it all" fails as stated: ~140 gate failures to rewrite first, two skills and a breaker read the dirs, some briefs are live inputs. What works: retire-at-close with `at <commit>` citations and a short keep list.
