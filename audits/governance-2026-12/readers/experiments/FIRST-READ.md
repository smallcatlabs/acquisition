# First read: the self-studies, before any of their conclusions

Written 2026-12-22 from `git log` subjects, directory names, issue
titles and `scripts/series.py` alone. Commit subjects in this
repository often state the conclusion, so I am not blind to those. The
question given is the one the subject or title states; "?" where the
name alone does not say.

## A. Studies of how the project works (governance, text, tests, method)

| Date | Study | Where | Question as named |
|---|---|---|---|
| 2026-08-09..15 | rate-limit spike audits and "post-mortem" hardening rules (4218efc53, da... "final audit reopening" 7da2e0f8d) | spikes/rate-limit-core | is the slice closed? |
| 2026-09-02 | notes 07-09, reflections after the tracers and "settling the record" (74b3dddbb) | brainstorming-notes | where does knowledge live? |
| 2026-09-11 | narrative audit after the daemon split; open-findings census, note 19 (872223310, 71b3c525a) | brainstorming-notes | what text is stale, what is unresolved? |
| 2026-10-12 | rehome: parks, contradictions, tests read (62f8dfc7b, 4a4e3dd75, 55fddd173) | audits/rehome-2026-10 | what do the documents contradict; what turns each test red? |
| 2026-10-19 | seven-audit assessment (a987d02fc) | roadmap/STATE-2026-10-19.md | where is the project after the alpha? |
| 2026-10-20 | governance reset, phase 1 (7470a3b8b..cc6012db3) | roadmap/governance (deleted) | which text goes? |
| 2026-10-26 | second assessment (3249c5ad7) | roadmap/STATE-2026-10-26.md | ? |
| 2026-10-26, 12-07 | the agentic-development case study, two parts | branch report/agentic-development | how did it go? |
| 2026-10-29 | test shape, t1-t5 (#137..#141) | roadmap/TEST-SHAPE.md | what stops tests growing? |
| 2026-11-01 | time-seam retrospective (4eb55bc71) | roadmap/reviews (deleted) | why did it take so many rounds? |
| 2026-11-09 | language retrospective (5f3ad0d19) | roadmap/ | was Rust right? |
| 2026-11-09 | semantic-model read (00f392989) | audits/semantic-model-2026-11 | where do code and registry part? |
| 2026-11-09 | governance audit and rebuild (2ab1bd044, 8bd924bb6), sitting #228 | audits/governance-2026-11 | what does the process cost and hold? can a cold agent work from it? |
| 2026-11-20 | assessment at 6.5 (41684e4cc) | audits/assessment-6-5 | what could be removed? |
| 2026-11-24 | whole review (945143997..5b96edc03) | audits/whole-review-2026-11 | all of it |
| 2026-11-25 | meta review (40604e6eb) | audits/meta-2026-11 | is the method right? |
| 2026-11-26 | reading audit (9cdfd33d6) and seat-2 | audits/reading-2026-11 | what does an agent read before it edits? |
| 2026-11-27 | registry census (e82f3253c) | audits/retire-2026-11 | which rulings can retire? |
| 2026-12-02 | re-measure of the rebuild, #220 (42710b6ac) | close commit | did the rebuild do what it said? |
| 2026-12-06 | governance investigation, two cold rewrites (1cebbcc71, 60737547e) | audits/governance-2026-12 | what is the smallest text? |
| 2026-12-10 | architecture investigation | memory note only; file said lost | ? |
| 2026-12-11 | prose audit, two ablations (17c030bca) | audits/prose-2026-12 | what text earns its place? |
| 2026-12-17/18 | test cost, with the interlock (54 commits) | branch test-cost | why do tests cost so much? |
| 2026-12-22 | second ablation, "it cannot tell" (9ff1b54ee) | branch ablation-track | does the router's text change a build? |
| 2026-12-22 | reading sitting run again, twice (5c662b763) | reading-2026-11/seat-2.. | did the reading rule hold? |
| 2026-12-22 | worlds trial, 34 planted faults | branch worlds-trial | can tests be data? |
| 2026-12-22 | this study, and the player study (study/player) | | |

## B. Studies of the design

search stage-5 audit (2026-09-18), relicense (10-12), hindsight
(12-02..05), simpler daemon (12-05), store as door (12-06), lanes
(12-08), corpus layout and memory (12-12..15), accounts by id (12-10),
apply memory (12-08).

## C. Seats (a blind agent at the tool)

rehome (10-13), trade and re-sit (10-17/18), release (10-19),
readiness (10-27), league (11-01), answer-facts (11-04), web (11-07),
web-step6 (11-19), web-form (11-23), desktop (12-01).

## What the raw series says before I read anyone

`tables/series.tsv` (every first-parent commit since 2026-08-16):

- CONTEXT.md went 80,910 bytes (09-01) to 14,281 (09-08); it then
  grew to 18,296 and was folded away on 10-20.
- `decisions/` was cut 10-20 (92,272 on 10-13 to 69,831) and reached
  95,215 one week later. It was cut again on 11-27 (145,270 on 11-24
  to 133,372 on 12-01) and reached 147,151 in one week and 175,336 in
  three and a half, its largest ever.
- AGENTS.md has only risen since 10-13: 7,573 to 24,445.
- The road fell 57,579 to 4,173 on 11-09, then to 693 on 12-06, and
  stayed. Briefs and reviews reached about 5.9 MB before 12-22 took
  them out.
- The checks and their breakers never fell.

## My guesses, to be tested

1. The clean-ups that hold changed the form so growth had nowhere to
   go (the road); the ones that regrow deleted text and left the door.
2. Studies ask "what can go" of text and seldom "who is this for".
3. The ablations will turn out too small to answer.
4. Most studies are read by the session that ordered them, and no
   control ever ran beside a clean-up.
