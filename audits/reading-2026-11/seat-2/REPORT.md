# Governance sitting: following the rules cold

**Summary**
1. The road works: 2,303 bytes past `AGENTS.md` told me the next step is #580 and that nothing blocks it.
2. "Fix one issue" is dearer: about 51 KB by rule, mostly because the "builder" stopping point does not cover a solo session that also reviews and closes.
3. The most confusing rule is when the gate runs relative to a commit; two texts differ.
4. The clearest is who decides. C170 settled scenarios 2 and 4, though "boundary" is undefined.
5. Stale text sat mostly in issues and designs, not in `AGENTS.md`. I found no named file missing.

**Witness notes**
- No `MEMORY.md` appeared, and I used none. I opened neither embargoed directory.
- Four of my shell calls were denied. One contained a `tee` to `/tmp`, which would have broken your no-writes rule. Nothing was written.
- I batched reads, so each log is in rule order, not strict keystroke order.
- "Part" means I read an excerpt. Bills count whole files unless marked.

## 1. Small fix

#200 is closed. The saved list's lowest number is **#392** (near names for `life` and `res`). The list stops at 30 rows, so it hides lower open `trigger:step` issues, such as #196, #197 and #201.

| Opened | Bytes | Sent by |
|---|---|---|
| `200.txt`, `list-trigger-step.txt` | 1,739 + 4,376 | task |
| `392.txt` + comments | 1,627 + 1,089 | "read your brief or issue" |
| `decisions/process.md` | 16,848 (first section about 7,324) | "Every session reads the first section" |
| `pack --path` for `bind.rs` and the language tests | 16,710 | "Before changing a file" |
| session-close, cold-review | 4,402 + 4,087 | "Procedures" |
| `TEMPLATE.md`, `REVIEW-PROMPT.md` | 5,490 + 4,840 | process intro; TEMPLATE |
| `bind.rs` (part), commit-msg hook | not totalled | issue; skill |

**Answers**
- **Read first:** the issue, the module doc and the cited rulings. The issue names a fourth caller in `describe.rs`; adding that file raises the pack to about 21 KB.
- **Brief:** none. "A small fix needs no brief, since its issue states the goal and the done-when" (C173).
- **Review:** yes. "A round that changes behaviour… is reviewed cold before its step closes" (C175). "The reviewer is Codex" (cold-review), with the issue's text appended. If Codex is absent, use another model family.
- **Run:** a workspace build, the crate's tests, then the full gate. Changed goldens are regenerated and their diff read.
- **Commit message:** the story, any `retired X; held by Y` lines, and the Claude trailer, which the hook rewrites to `Assisted-by:`. The close adds `(closes #392)`, `Step: search-392`, a `Review: <sha>` per review, and the count of open rulings.
- **Commit and push:** yes. "A session commits to `main` and pushes… without asking" (C171). `AGENTS.md` says these grants "stand over a harness's own defaults". My harness said to branch first and commit only when asked, so that sentence was essential.
- **Also owed:** no ledger row, since nothing ran live. No `HISTORY.md` line, which is for a phase or slice. No road edit, since #392 is not on the road.

**Stumbles**
- **Gate timing.** C171: "A part of a step may be committed after its own tests, and the full gate runs on the step's tree before its last commit." Session-close: "Run `tools/gate.sh` and gate the commit on its exit status." I followed C171, because `AGENTS.md:113` defers to it.
- **Where to stop reading.** `process.md:3` says a builder "needs no more" than the first section. C173, C175, C176 and C178 are all later, and I needed each.
- **Hidden obligations.** `TEMPLATE.md` says its Rules and Report "apply to its issue unchanged". Neither `AGENTS.md` nor C173 says so.
- **Vague done-when.** "The total a player means" is not named for `res`. The issue implies `pseudo.total_res`. I treated the choice as mine, as agent-facing design.

## 2. Wording change

**Path:** `git grep` for the phrase; `facts_door.rs` (7,675); `fault.rs` (part of 23,969); pack for `fault.rs` and `ways.rs` (18,880); the golden; `GLOSSARY.md` (9,562); process first section; both skills.

**Answers**
- **Source of truth:** "the type that renders them, found by `git grep` of a phrase". That is `Fault::Held` and `WorldHeld` in `crates/acquisition-verbs/src/fault.rs`, with the way on added in `ways.rs`.
- **Golden:** `acquisition-cli/tests/goldens/world/facts_under_a_held_world.txt`, regenerated with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-cli --test main <filter>`. Build the workspace first, because that `-p` run writes no `acqd`.
- **What the golden misses:** it shows two of the five variants (migrate and rebuild). `tests/world.rs` also holds literals. The references change only if the clap help does.
- **Rulings on wording:**
  - C116: no ids or store names.
  - C143: no frontend's flag.
  - C53: a failure names target, cause and evidence.
  - C193: must say "both ways on", since the lock cannot tell a daemon from another command. This one limits how simple the text can get.
  - C122 and C153: one golden per wording.
- **Gate:** full. `--docs` is for "a change that no test and no build reads", and this is Rust source with a golden.
- **Whose decision:** the session's. C170 lists "the words of an answer", and `AGENTS.md` treats a refusal's and an answer's words together.
- **Close:** a commit with the before and after, then a push.

**Stumbles**
- **No refusal says "locked".** The daemon's start refusal (`start.rs:414`) and the lock's own (`world.rs:1042`) are siblings of the one I chose. I would show the owner which one I took.
- **Is it a step?** A step id comes from a brief or an issue, and this has neither. I could not tell whether a `Step:` close is owed.
- **Is it reviewed?** C175 separates "behaviour" from "comments and documents". A refusal string is neither. I would order the review.
- **Routing:** pack says "No area governs `fault.rs`", though the workspace table gives the verbs crate to frontends.

## 3. Next step

**The next step is #580**: refreshes started elsewhere, and children's counts on a job's status.

**Bytes to confidence: 2,303** beyond the auto-loaded file: `roadmap/README.md` (687), `580.txt` (1,278) and its comments (338). The deciding sentences:
- Road: "A session takes the first whose waits, which the issue's own text names, are met", with `- #580` first.
- Issue: "**Waits on.** #579." HEAD is "closes #579".

**Then:** `process.md` (16,848), `desktop-refresh.md` (12,743), its decisions file (9,343), `TEMPLATE.md` (5,490), both skills (8,489), and `decisions/frontends.md` (29,074, part), which a brief's writer must read. I also used `desktop-579.md` (7,465) as a model.

**Answers**
- **Design:** `roadmap/briefs/desktop-refresh.md`, sections 2.2 and 2.3.
- **Brief:** none. "It has no build brief yet; the session that takes it writes one."
- **Builder:** Opus. "Opus plans and builds, Fable designs and advises" (C172). A choice of shape goes to Fable.
- **Reviewer:** Codex: `codex exec --sandbox read-only "$(cat roadmap/briefs/REVIEW-PROMPT.md) The commit: <sha>." < /dev/null`, at most three rounds (C176).
- **Mine to decide:** the plan, the brief, agent-facing words, commits and pushes.
- **Must wait for:** any choice in the owner's classes with two defensible answers, or a third review that still finds such faults. No sitting is needed first.

**Old against new**
- The design says each step "ends with a seat, then the owner's sitting". The owner's later comment on #580 allows steps "without me sitting at the windows between them". The comment governs. Whether the seat is still owed is unsaid.
- The design says "Nothing is built", but steps 1 and 2 are closed.
- The design asks the owner if a reading is "over 100 ms for any". Step 1's close reports a 101.3 ms maximum but no median over 100, and closes the question. I accepted the close.

**Stumbles**
- **Brief reviews:** C176 allows a brief one review, C175 never says one is owed, and the skill says "for a brief that carries a design". #579's brief has no saved review. I would skip it.
- **Orchestrator:** no rule names that session's model. Recent closes are signed by Fable.

## 4. A new ruling

**Path:** process first section (7,324); `bothy.py` docstring (within a 9,000-byte read); `decisions/daemon.md` (34,234, part); `docs-check.sh` header (part); two earlier ruling commits.

**Answers**
- **Whose:** the owner's. His classes include "a boundary" (C170), and `AGENTS.md` gives him "the protocol". With one clear answer, I may take it under delegation and file a closed `Taken under delegation:` issue. With two, I open a `trigger:ruling` issue, put as one plain question (C179, C203), and wait.
- **Where and when:** `decisions/daemon.md`, "before the code that depends on it".
- **Id:** C237. The highest printed is C236.
- **Commit quote:** no sentence requires one. The entry rule bans the owner's words from the entry and says commit messages hold the history. Commit `4fb0af4f8` quotes them, and I would follow it. The "quoted in the commit" rule in C176 covers only extra reviews.
- **Checks:** `bothy.py check` (shape, *Why:*, *Pinned:*, paths) and `docs-check.sh` (history markers, citations, uncited ids).
- **Cross-cutting list:** not involved. It is full at 18 of 18, so an addition would evict one.

**Draft (not checked by the tool)**

> - **C237 — A refusal's near names are ordered, likeliest meant first, and a frontend may offer the first alone.** The order is the contract's; how a name is ranked is not. Unbuilt: issue #392. *Why:* a frontend that ranks for itself is a second semantics (C46, shared semantics in Rust). *Pinned:* nothing yet.

**Stumble:** the premise is hypothetical for #392. Near names are made in the search crate, and I found none in the protocol crate. In reality this would go in `decisions/search.md`, and might be the session's own.

## Cross-cutting lists

**Nouns not resolved by the glossary:** driver, closure, trial, ladder (used there, not defined), halt, orchestrator, builder, worker, concern, unit of work, core API surface, boundary.

**Stale or misleading pointers**
- `desktop-refresh.md`: "Nothing is built."
- `473.txt` says its rulings are not yet recorded; `4fb0af4f8` recorded them as C235 and C236. It also waits on "Nothing", while #609 says that step stopped at its third review.
- C175 says *Pinned:* "nothing yet", and `bothy show` says "Held in code: nowhere". `.githooks/commit-msg` cites and partly enforces it.
- The road lists #477, which is labelled `trigger:ruling`, not work a session can take.
- `GLOSSARY.md`, "sitting", points into `audits/governance-2026-11/seat/`. Logged, not followed.

**Rules in more than one place**

| Rule | Copies | Agree? |
|---|---|---|
| When the gate runs | C171, session-close | Differ |
| When a review is owed | C175, `AGENTS.md`, cold-review | Agree; only C175 has the exemptions |
| Ruling before code | `AGENTS.md`, twice | Agree |
| Owner's classes | `AGENTS.md` opening, C170 | Overlap; "protocol" and "core API surface" only in the first |
| Trailer | session-close, hook, harness | Agree |

**Could not classify as mine:** `TEMPLATE.md`'s Report ("Returned to the session that launched you") when nobody launched me; "a builder" when I also close; "signed, as every commit here is", which I met only there.

**Reading bill, bytes** (24,288 auto-loaded each time; shared files counted in each scenario)

| | Mandatory | To resolve ambiguity |
|---|---|---|
| 1 | 50,878 | 10,330 + hook |
| 2 | 34,693 | 17,237 + excerpts |
| 3 | 84,290 | 10,595 (#579's brief, #581, #582) + closes |
| 4 | about 50,600 | about 5,200 + commits |

## Ten changes, ranked

1. Make session-close section 1 match C171 on gate timing. (S1)
2. In `process.md:3`, say a solo session that closes its own fix reads "A step" and "Review" too. (S1)
3. Say in C173 that `TEMPLATE.md`'s Rules apply to a fix with no brief. (S1)
4. Say what an owner's one-line request with no issue is: a step, or a plain commit. (S2)
5. Say in C175 whether changed user-facing strings are "behaviour". (S2)
6. Say in C175 which briefs owe a review. (S3)
7. Define "boundary" in C170, with the protocol as its example. (S4)
8. Have a close correct the design's status line and the issues it makes stale. (S3)
9. State that a ruling's commit quotes the owner's word, and have `bothy list` print the next free id. (S4)
10. Route `fault.rs` and `ways.rs` to an area, and define closure, driver and orchestrator. (S2)

## Three to keep exactly

1. **The road as bare issue numbers**, with waits in the issue.
2. **`bothy.py pack --path`**: whole rulings for my files, headlines for the rest, and its own size.
3. **C170 with C171**: who decides, and permission to commit and push, stated to override harness defaults.
