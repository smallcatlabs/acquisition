# Notes on process-rebuilt.md

Hashes are commit MESSAGES read with `git show -s` / `git log` without `-p`.

## Sources per rule

- C170: c543b5da (today's widening: "how the work is governed", the list it covers, gate stages and review counts left with him); b2cd41a8 (the class list); 6062ff90 (session owns the registry's words; he rules meaning); 9a67168b (delegated choice "filed for him, closed"); 8e04545a ("one clear answer"); TEMPLATE.md:46 (agent-facing design is the step's).
- C171: 10c63514 + issue #336 (push gated, part commits after own tests); e42d6bfa (series on one yes, plain-words line at each close); 8bd924bb (owner's push grant); briefs next-b2.md:138, tree-answers.md:156 (builder commits/pushes, close is orchestrator's); 7795a78f ("push alone, refused push reported").
- C179: 9a67168b (closed delegated issue, `Taken under delegation:` title, question names its test); AGENTS.md:174; cold-review SKILL.md:82-84.
- C203: 5b226d70; audits/meta-2026-11/README.md:152-189.
- C172: 70a6d65c (Opus/Fable, design vs planning); c6df41f2 (Sonnet); 613520ca (Fable may build).
- C185: 70a6d65c; brief glosses (desktop-window-design.md:129, next-a3.md:70).
- C181: only HISTORY/audit glosses ("dates are advisory", 8bd924bb; an audit table's gloss "a milestone date never cuts engineering").
- C183: issue #229 body; 7795a78f; meta README ("a rule about the work belongs" in a skill, C183).
- C173: GLOSSARY.md:147; TEMPLATE.md:6; account-id-design.md:4 and simpler-daemon.md:101 (design brief ruled by the owner); 8e04545a (owner-named issue is its own step; also roadmap/README.md "Next" foot).
- C174: TEMPLATE.md; BRIEF-REVIEW-PROMPT.md:9; 8bd924bb.
- Reading trial (no id): 5ab5f9c6; AGENTS.md "The workspace"; roadmap/README.md "Now".
- C175: cold-review SKILL.md description; AGENTS.md "Procedures"; 6062ff90 and 7795a78f (documents-only rounds take none; "unless prose moved across many files"); meta README §3 ("the review of each fix round" stays); REVIEW-PROMPT.md (report withheld).
- C176: e5efab99, 7ecbd1b1, d66411d1, issue #418.
- C177: cold-review SKILL.md §2-3; 8bd924bb (BRIEF-REVIEW-PROMPT so no review is steered by its author).
- C178: session-close SKILL.md §3; GLOSSARY.md:54; close commits 59b7a930, 47623554, 7795a78f.
- C180: tools/docs-check.sh check 1; roadmap/README.md head and "Next"; 8bd924bb (59,270 B).
- C214: 2d33d3b8, 41831a68, session-close SKILL.md §3, docs-check.sh:47.
- C182: 5a7e43c5, 649e80ca, .githooks/pre-push header, session-close §5, REVIEW-CHECKLIST.md:9.
- C192: 9a67168b; tools/bothy.py docstring rule 6.
- C189: 882d7a66; live-run SKILL.md:15; RUN-LEDGER.md:6.
- Commit-message rule (no id): session-close SKILL.md §2; TEMPLATE.md Rules.
- Not doing: docs-check.sh:10 and b7fccaa4 (no byte budget but the road); e5efab99 ("the parked line on a gate check that counts reviews"); 7795a78f ("the process 'Not doing' line on a cross-session skill").
- Retired: 51f2e4f9 (the seven retirement lines); the hooks' and scripts' own comments.

## Easy / inferred / suspected

- Easy (said plainly in a skill, hook, check or the template): C174, C177, C178, C180, C214, the retired seven, C182's "reason at the check", C189.
- Inferred from commit messages (the owner's quoted rulings and the amendments' summaries): C170, C171, C172, C176, C179, C203, C183, C192, C175's scope.
- Suspected but not pinned: C181 (only a gloss seen); C185's exact clauses; C173's "design brief ruled by the owner" (two briefs gloss it so); C189's area (no other area file lists it, and #385 is labelled area:process, so I put it here); the "Not doing" triggers' wording; whether the process file also carries the commit-message hygiene rules, the brief's 8,000-byte size (one audit gloss "the brief stays under 8,000 B (C174)"), or who orchestrates vs builds. Section order follows 5ab5f9c6 ("Every session" first: C170, C171, C179, C181, C172, C185, C183; the hook/gate rulings last), but "The rules themselves" as a heading is from 9a67168b.

## Contradictions seen

- C174's size: an audit gloss puts a brief under 8,000 bytes (C174), while docs-check.sh and b7fccaa4 say no document but the road has a byte budget. Possibly a written limit with no check; left out.
- C175 on fix rounds: the cold-review skill says whether a fix round is reviewed is C175's to say, and several fix rounds were reviewed; 7795a78f and 6062ff90 skipped review for documents-only rounds. I stated both.
- The roadmap/README.md says a session reads `decisions/process.md` before work, while AGENTS.md (5ab5f9c6's trial) has a builder read only its brief and cited rulings; the two are reconciled by "orders work" vs "builder".
- 8e04545a notes #228's close trailer `governance-seat` fits neither id form the session-close skill states.
- governance-2026-12 audit (untracked, today) says C214 is a trial to be counted after ten closes; 59b7a930 says C214 is pinned by nothing yet. Not contradictory but the entry may or may not call itself a trial.

## Hard-rule exposure

I never opened decisions/process.md, ran bothy, or read the forbidden reviews/briefs/governance-2026-11 drafts. Incidental exposure: one grep over roadmap/reviews and audits printed two partial headlines from audits/retire-2026-11 report tables ("### C181 — A milestone's date is advisory, and"; "### C183 — A rule about how the project") and a few one-line class glosses (C172, C173, C177, C181, C183). I then listed and avoided those files (audits/retire-2026-11/reports/first/process.md and siblings). Commit messages read (allowed) summarise amended clauses, notably for C170, C171, C176, C179, C192, C214.
