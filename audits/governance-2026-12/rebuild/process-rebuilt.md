# Decisions — process

How the work is run: who decides, how a step is briefed, built, reviewed, committed, pushed and closed, and where state and rules live. Every session reads "Every session"; a session that orders or closes work reads the rest.

## Every session

- **C170 — The owner decides his classes; a session owns how the work is governed outside them, and tells him what changed.** His classes: an invariant, a boundary, scope, the gate's stages, who decides, how many reviews a thing gets, and anything that touches his real store or the live API. The session's: the registry's form and every entry's words, what is read before work, where state is kept, how a step runs, and agent-facing design. A choice with one clear answer, taken under his delegation, is filed for him closed. *Why:* the session is the system's producer and consumer; he rules what a ruling means, not its words.
- **C171 — A session commits to `main` and pushes when the full gate exits 0 on the tree it pushes.** A part of a step may commit after its own tests; the full gate runs before the step's last commit and the push. A series the owner approved runs to its end on that one approval; a session comes back early only for a decision in his classes or a stopped step. Each close says in plain words, asking nothing, what a player or an agent can now do, what was added and what was removed. A builder commits and pushes; the close is the orchestrating session's. A push the harness refuses is reported, not forced. *Why:* what the gate judges is what is pushed, and an ask to continue cost him more than it caught.
- **C179 — What needs the owner reaches him as an open issue labelled `trigger:ruling`, and nowhere else.** A decision taken under delegation is filed closed, its title starting `Taken under delegation:`; he reopens it to reverse it. A question about what the code does names the test that shows it, written first where none exists. A finding that would change what a ruling means goes to the queue before it is built. *Why:* settled decisions stood open beside the ones that needed his thought.
- **C203 — A decision reaches him as one plain question at a time, with the options really weighed.** It says in words about the app, the game or the player what each answer costs and buys, what the session recommends and the simplest thing it considered, then names the test or ruling it rests on. *Why:* single plain questions were answered in minutes; lists waited for weeks.
- **C172 — Opus plans and builds; Fable designs and advises.** Design is choosing a shape where more than one is defensible; planning is how a chosen shape lands. A plan or build that turns up a choice of shape sends that one choice to Fable, and the rest carries on. Sonnet may build a step that moves code under tests that already hold it, or fills a table whose own test judges each row. Fable may build a step whose first shape later work builds on.
- **C185 — Builds run one at a time in one tree, none while the owner sits at the machine, and a measurement runs alone on it.** *Why:* concurrent load makes a timing a guess and a shared tree breaks the gate.
- **C181 — A milestone's date is advisory: it never cuts engineering.** (unsure of wording)
- **C183 — A rule about how the project runs lives in the tree, which governs over an agent's private memory.** Memory holds only tool and harness traps, pointers outside the tree and the owner's preferences with his words and date; never project state. A rule learned is written to the tree, at its home. *Why:* memory rules were invisible to other sessions and contradicted the tree.

## A step

- **C173 — A step is six moves: an issue or brief, the build, the gate, the commits, the review and the close.** A small fix needs no brief; its issue serves. A brief that carries a design is reviewed and then ruled by the owner before anything is built. An issue the owner names is its own step.
- **C174 — A brief carries rules and commands, never their output.** Its sections are `roadmap/briefs/TEMPLATE.md`'s: goal, inputs (each ruling glossed, the last push's CI), decisions, find-first commands, checkable done-when lines, not in scope, rules, report. The builder's report gives the hits; a done-when line is checkable from the commit alone. *Why:* a brief that carried the tree's state went stale before it was built.
- (no id found) A builder reads its brief or issue, the module doc and the rulings its files cite; the session writing the brief reads the area's whole file and names what the builder must hold. This is a trial.

## Review

- **C175 — A committed round that changes behaviour, a tool, the gate, a workflow or the shared test harness is reviewed cold, and so is a brief.** Each fix round is reviewed too. A round of documents alone takes none, unless it moves or cuts prose across many files. The reviewer reads the commit against its brief or issue, never the builder's report.
- **C176 — A build with its fix rounds gets at most three reviews, and a brief one.** A third build round that still finds faults which change what gets built stops the step for the owner. A brief's findings are answered and the build's review is the check. A fix made under an issue of its own is a build of its own. A review past these counts is the owner's word, quoted in the commit that saves it. *Why:* brief reviews did not converge, and build reviews found what no brief review could.
- **C177 — The reviewer is outside the author's model family and gets a standing prompt and the artifact, nothing of the author's account; its answer is saved whole in its own commit before the round that answers it.** Codex, read-only, on the owner's account, by default; `REVIEW-PROMPT.md` for a build, `BRIEF-REVIEW-PROMPT.md` for a brief. *Why:* a prompt the author writes steers the review.

## The close and the road

- **C178 — A step's close is one commit that is its record.** It reads the done-when against the tree, answers what the builder raised, lists each `retired X; held by Y` line and what the step pinned, says how many rulings wait on the owner, closes the step's issues, and ends with a `Step: <id>` trailer. *Why:* `git log --grep='^Step: '` replaces a ledger file.
- **C180 — `roadmap/README.md` holds only what is now, what is next in order and what waits on the owner, and each close rewrites it.** It holds no history. A session takes the first "Next" item whose waits are met, without a planning session. It fails the gate over its 6,000-byte cap. *Why:* an append-only road grew to 59 KB around one sentence that said what to do next.
- **C214 — A close writes the road whole; where it is then over its cap, a second commit of the same push prunes it.** The prune is made by a fresh agent given the file, the cap and this entry alone: done and stale items first, whole items only, no line that stays shortened and no open "Next" item removed; its message lists each item that left and its home. Where nothing can leave, the owner is asked what is not next. *Why:* a road cut before its commit loses what was cut from every record.

## The rules themselves

- **C182 — A fault that can recur becomes a check, a test, a hook or a type before it becomes a written rule.** A check's reason is the comment on the check, and it takes no entry. `REVIEW-CHECKLIST.md` takes no new row; a fault that comes back strengthens its holding test. A phase close retires process text a type, a check or a ruling now holds.
- **C192 — A registry entry states a property; its mechanism is the doc comment on the code that holds it.** An entry over the shape's limits sheds mechanism when next amended; a second property takes a new id.
- **C189 — A live run answers a question about the wire and takes the rails, a driver and a `RUN-LEDGER.md` row; the owner's own use of the tool is no live run.** (unsure this is a process entry)
- (no id found) A commit from an agent's shell carries the story in its message, one concern per commit, sizes and counts measured after the last edit.

## Not doing (unsure of each wording)

- A byte budget on any document but the road, `AGENTS.md` and an entry included: not until the entry shape and the cross-cutting count stop holding them.
- A gate check that counts reviews: not until a review past an artifact's count lands without the owner's word.
- A skill for harness traps across sessions: they stay in memory.

## Retired

- C184 (the commit trailer): `.githooks/commit-msg`. C186 (no Claude committer on `main`): `.githooks/pre-push`. C196 (the gate builds the docs), C197 (the artifacts stage): `tools/gate.sh`. C198 (the gate checks the generated tables): `tools/trade-check.sh`. C199 (one Keychain job run twice): `.github/workflows/keyring-macos.yml`. C200 (an excluded mutant's line): `tools/arch-check.sh`.
