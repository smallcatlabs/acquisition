I've finished reading the tree and am writing up the report now; here it is.

# Governance sitting, cold

**Summary**
1. The core path is good: "may I commit?", "do I need a brief?" and "what is next?" each have one citable answer.
2. #200 is closed, so I used #392, the lowest number in `list-trigger-step.txt`. That list stops at 30 rows and hides lower open ones, such as #30.
3. The worst stumble is in scenario 3: #580, the next step, asks for something C233 as written forbids, and nothing says so.
4. The next worst is `pack --path`: for the file that holds the refusal text, it leaves out the rulings on wording.
5. "Builder", "worker" and "session" are never mapped to a session the owner starts with one line.

**Conditions:** AGENTS.md was not in my context, so I read it from disk but count it as auto-loaded. No MEMORY.md index appeared. Three commands were denied; I got what I needed another way. Files I read in part are counted at full size and marked †.

## 1. Small fix (#392)

**Path**

| File | Bytes | Sent by |
|---|---|---|
| AGENTS.md + CLAUDE.md | 24,288 | auto |
| `200.txt`, `list-trigger-step.txt` | 1,739 + 4,376 | the task |
| `392.txt` | 1,627 | AGENTS, "read your brief or issue" |
| `392.comments.txt` | 1,089 | my guess |
| `decisions/process.md` | 16,848 | AGENTS (first section, 7,325); session-close (the rest) |
| `pack --path bind.rs language.toml` | 15,464 | AGENTS, "Before changing a file" |
| session-close, cold-review | 4,402 + 4,087 | AGENTS, "Procedures" |
| `TEMPLATE.md`, `REVIEW-PROMPT.md` | 5,490 + 4,840 | process.md's intro; TEMPLATE |

**Answers**
- **Read first:** the issue, the module doc and the cited rulings, through `pack`.
- **Brief:** none. "A small fix needs no brief, since its issue states the goal and the done-when" (C173).
- **Review:** yes. "A round that changes behaviour… is reviewed cold before its step closes" (C175). It is run by "a model outside the author's family" and "the session that made the commit launches it" (C177), so Codex, with the issue text appended.
- **Run:** the full gate. "The full gate runs on the step's tree before its last commit" (C171).
- **Message:** the story, any `retired X; held by Y` lines and the Claude trailer. The close adds `Step: search-392`, `Review: <sha>`, `(closes #392)` and the count of open rulings (session-close §3).
- **Commit and push:** yes, "straight to `main` with no branch" (C171). My harness says to commit only when asked and branch first; AGENTS settles it: "whose grants stand over a harness's own defaults".
- **Ledger or HISTORY:** neither. Ledgers are for live runs and seats; HISTORY is "one line per slice". #392 is not on the road, so there is no line to delete.

**Stumbles**
- `process.md:3` says "a builder needs no more of it" than the first section. Session-close sends the same person to C178 and C180, and C173 and C175 also sit outside it.
- `TEMPLATE.md` says its Rules and Report "apply to its issue unchanged", but AGENTS never sends a no-brief worker there.
- That Report is "returned to the session that launched you". The owner launched me, so I could not tell whether I owe it.
- No rule says to read issue comments.

**Bill:** auto 24,288; mandatory 42,428; in practice 17,534; **total 84,250**, source code excluded.

## 2. Wording of the locked-store refusal

**Path:** process.md 16,848; `pack` on `fault.rs` and `facts_door.rs` 16,164; both skills 8,489; `fault.rs` 23,969†; `facts_door.rs` 7,675; `gate.sh` header 18,867†; the golden 1,871.

**Answers**
- **Source of truth:** AGENTS says "the type that renders them, found by `git grep` of a phrase". No user-facing store refusal I found says "locked", so I had to guess the phrase. Candidates:
  - `acquisition-verbs/src/fault.rs:243` and `:427`, my choice.
  - The way on, spelled separately in `acquisition-cli/src/terminal.rs:124`, `acquisition-mcp/src/told.rs:92` and `acquisition-desktop/src/main.rs:208`.
  - A hand-kept copy of the words in the daemon's `start.rs:414`.
  - The intent file's "is busy" text, in `annotations.rs` near line 664.
- **Golden:** `goldens/world/facts_under_a_held_world.txt`, regenerated with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-cli --test main facts_under_a_held`, reading the diff. The facts it must hold are literals in `world.rs:735` and `:753`, edited by hand; `acquisition-verbs/tests/daemon.rs:3164` holds another. If the help in `cli.rs:861` and `:894` changes, `CLI-REFERENCE.md` regenerates too.
- **Rulings on wording:** C193 (say both ways on), C116 (no ids or store names), C143 (no frontend's flag in shared text), C53 (a failure names target, cause and evidence), C122 and C153 (one golden).
- **Gate:** full. `--docs` serves "a change that no test and no build reads".
- **Who decides:** the session. "The words of an answer" are its own, "recorded in the commit that builds it" (C170). Dropping one of the two ways on would change C193, which is the owner's.
- **Close:** the message, any retirement lines and a review, on my reading.

**Stumbles**
- `pack` answered "No area governs `fault.rs`" and omitted C143 and C53. I found them by listing `frontends.md`. The crate's `lib.rs` names the area; the file's own doc does not.
- C175 does not say whether a refusal's words are "behaviour".
- An oral request has no issue or brief, so session-close's step-id rule gives it no id.
- The `--test main` recipe fails for the verbs crate, whose test binaries are `daemon` and `documents`. Commit 0ff551b35 records someone else hitting this.

**Bill:** auto 24,288; mandatory 41,501; in practice 52,382; **total 118,171**.

## 3. The next step

**Path:** `roadmap/README.md` 687; `580.txt` 1,278; `580.comments.txt` 338; process.md 16,848; `desktop-refresh.md` 12,743; TEMPLATE 5,490; cold-review 4,087; `frontends.md` 29,074†; `desktop-refresh-decisions.md` 9,343†; GLOSSARY 9,562; open rulings list 1,184.

**The next step is #580**, refreshes started elsewhere shown in the desktop window. I could say so after **26,253 bytes** plus one `git log`.
- "A session takes the first whose waits… are met" (`roadmap/README.md`).
- "- #580", the first line under "Next".
- "**Waits on.** #579", which HEAD's subject closes.

**Answers**
- **Design:** `roadmap/briefs/desktop-refresh.md`, sections 2.2, 2.3 and 4 (step 3).
- **Brief:** none; "the session that takes it writes one".
- **Builder:** "Opus plans and builds" (C172). A choice of shape goes to Fable.
- **Reviewer:** `codex exec --sandbox read-only "$(cat roadmap/briefs/REVIEW-PROMPT.md) The commit: <sha>." < /dev/null`, at most three rounds for a build and one for a brief (C176).
- **Mine to decide:** the brief, the internals and the agent-facing words.
- **To wait for:** no sitting before the build. The conflict with C233 below needs settling first.

**Older text against newer**
- **C233 against #580.** C233: the window "asks the daemon nothing while it watches no refresh", and "only a person's click opens the use door". #580 shows a refresh "when its first tab lands, when the window opens"; design §2.2 does that by "one observation". The ruling governs, so C233 must be amended before the code, as a `trigger:ruling` issue or under delegation.
- **Sittings.** Design §4: each step "ends with a seat, then the owner's sitting". The owner's later comment on #580 waives the sittings between steps, so it governs. It does not mention the seat. Plain `gh issue view` would not have shown it.
- **The 100 ms line.** Design: "Over 100 ms for any… the owner is asked". #578's close reports 101.3 ms at the largest and passes on medians. I accept that, but the design never said median.
- `desktop-refresh.md:5` still says "Nothing is built"; steps 1 and 2 are.

**Not done:** TEMPLATE wants the last push's CI runs, and nothing saved shows them.

**Bill:** auto 24,288; mandatory 70,207; in practice 20,427; **total 114,922**.

## 4. A new ruling

**Path:** process.md 16,848; `bothy.py` docstring 7,943; `bothy.py list` 40,148; `daemon.md` 34,234†.

**Answers**
- **Whose:** the owner's. He "holds the boundaries: the invariants, the protocol…" (AGENTS); his classes include "a boundary" (C170). With "one clear answer" I may take it under delegation and file it closed, titled `Taken under delegation:` (C170, C179). With two defensible answers it waits.
- **Where, and which id:** `decisions/daemon.md`, by the workspace table. The highest id is C236, so C237. It is new, not an amendment: "A second property takes a new id" (C192).
- **When:** "before the code that depends on it".
- **What the commit must quote:** I found no sentence that says. Entry rule 5 bans the owner's words from the entry and says commit messages hold the history, so I would quote him there.
- **Checks:** `bothy.py check` (shape, *Why:*, *Pinned:*, references) and `docs-check.sh` (history markers, citations, the cross-cutting count). `--docs` runs both.
- **Cross-cutting list:** not involved. It is at its cap of 18, so an entry there would push another out.

**Draft.** This is a stand-in, since #392's suggestions never cross the daemon protocol:

> - **C237 — The ways on a refusal carries are ordered best first, and a frontend shows them in that order.** A frontend neither sorts them nor picks among them. One that shows fewer keeps the first and says how many it left out. Unbuilt (#392). *Why:* a second ranking in a frontend is a second semantics (C46, shared semantics in Rust). *Pinned:* nothing yet.

**Stumbles**
- AGENTS gives the owner "every ruling"; C170 gives a session "this registry's form and its entries". I followed C170.
- Finding the next id means printing 40 KB, which my harness truncated.
- `list` cannot see ids taken on a parked branch.

**Bill:** auto 24,288; mandatory 64,939; in practice 34,234; **total 123,461**.

## Cross-cutting lists

**Nouns GLOSSARY.md does not define**
- closure (invariant 3), choke point (invariant 1), ladder (only mentioned, under "rail").
- driver (C228), corpus (C98), orchestrator (#392), "a hole" (#473).
- "Use door" (C233): the glossary's word is "connect policy".

**Stale or misfitting pointers**
- `desktop-refresh.md:5`, "Nothing is built".
- `--test main`, for the verbs crate.
- `origin/HEAD` is `process-track`, and my harness calls that the main branch; AGENTS says `main`.
- GLOSSARY points to `audits/governance-2026-11/seat/`; logged, not followed.

**Rules stated more than once**
- Agree: when a review is owed (AGENTS, C175, cold-review); golden regeneration (AGENTS, C122, GLOSSARY); the trailer (session-close, the hook).
- Differ: how much of process.md a builder reads (`process.md:3` against session-close and TEMPLATE); who holds rulings (AGENTS against C170).

**Rules I could not classify**
- TEMPLATE's Report, for a session the owner started.
- C175, for wording-only code changes.
- C173's "step", for an oral request.
- Whether a build brief under a reviewed design needs its own review.
- "Test-shape group" appears only in the glossary, and "this road" in none of the instruction files I searched. Neither cost me anything.

## Ten changes, ranked

1. Have an issue or design name each ruling it must amend (#580 and C233).
2. Make `pack` fall back to the crate's `lib.rs` area when a file names none (C143 missed).
3. Say `gh issue view --comments` wherever an issue is to be read (the sitting waiver).
4. Map the roles: a session the owner starts on an issue is builder, orderer of reviews and closer.
5. Replace "a builder needs no more of it" with the rulings a closing builder needs.
6. Point AGENTS at TEMPLATE's Rules for work with no brief.
7. State in C175 whether user-facing wording is behaviour.
8. Print the next free id in one line, and name that command in AGENTS.
9. Reconcile "every ruling" with C170, and say where the owner's word is quoted.
10. Give oral requests a step id, and correct the `--test main` recipe.

## Three things to keep exactly

1. **The road as bare issue numbers.** 687 bytes gave the next step.
2. **C170 and C171 with AGENTS' "stand over a harness's own defaults".** They settled a direct conflict with my harness in one sentence.
3. **`pack --path`, with glossed ids.** For `bind.rs` it gave every cited ruling in one call, readable without lookups.
