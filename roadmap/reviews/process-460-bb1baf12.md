Reviewer: Claude Fable 5.2, the author's own model family (C177), read-only at `bb1baf12`, at the owner's word.

## Conclusion

The step is done, and was done at the first review. Both issues were met then. Every finding since is about wording and a test fixture that the step or its fixes added beyond what the issues asked. The reviewing converged on the step and diverged on the fixes.

Make one small change that deletes the cause of the last finding, run the breakers once, and push with no fourth review. Separately, treat C214 as a trial with a measured end: its main instruction cannot be checked, and I expect it to be bypassed quietly.

## 1. What happened across the rounds

Nine findings, five threads:

| Thread | Round 1 | Round 2 | Round 3 | State |
| --- | --- | --- | --- | --- |
| A. What the pruner is told about "Next" | Could drop an open item. Fix 1 put the rule in the skill, which the closer reads, not the pruner. | Rule not in the handoff. Fix 2 moved it into C214 and deleted the skill's copy. | Confirmed | Closed, by merging |
| B. Order of commit, gate and skipped-checks report | Conflicting order. Fix 1 numbered the steps. | A sentence in section 1 still disagreed. Fix 2 reworded it. | Confirmed | Closed |
| C. The cap breaker's fixture | Does not test the boundary. Fix 1 padded from the road's current size. | On an over-cap road that writes without end. Fix 2 cut or padded the road. | The cut can split a character. | Open |
| D. A comment wider than its evidence | Removed. | | | Closed in one round, by removal |
| E. A line count in fix 2's message | | | Says 8 lines shorter; the diff says 5. | Words only |

- **Where the faulted lines came from** (`git blame`): faults in the build itself went 4, 2, 0 across the rounds. Faults made by a fix went 0, 1, 2.
- **What closed threads:** removing or merging something (D at once; A and B at the second try). Thread C is the one where each fix added mechanism.
- **Thread C's rule was never applied.** The first review named it: "use fixed inputs of 6,000 and 6,001 bytes". Both fixes kept building the fixture from whatever road is on disk and patched the input the reviewer had just named. That is the prompt's own shape 2.

## 2. The patterns

- **The review can only add.** It checks new prose for consistency and hunts edge inputs, and every fix is new prose. `audits/whole-review-2026-11/reports/design-theses.md:96` already says a finding becomes a rule plus a pin, "so it can only add".
- **The procedure under review has never been run.** Threads A and B are readings of a hypothetical close. This step pruned first and closed second (`464caa44`, then `59b7a930`), the reverse of the order the skill now numbers. The project's own principle is that a procedure becomes a skill after it has run twice.
- **A reviewer of one commit against two issues cannot see cost.** The road lost 880 bytes. Standing rule and tool text elsewhere gained 1,764. The reviews are 5,859 bytes, the ten commit messages 15,843, and seven issues were opened (#463 to #469). The prune's message quotes in full the four items its own diff shows deleted. This step is an instance of what the investigation measured.
- **Speed.** The reflog and the Codex logs put the whole step inside 15 minutes. Each review ran 29 to 49 seconds, and each fix was committed two to three and a half minutes after its review finished. A fix written at that pace is the nearest patch.
- **Thread A guarded a rule the pruner already had.** The pruner is handed the road, and `roadmap/README.md:27-29` states that a "Next" item leaves only when its step closes or the owner strikes it. The first real pruner took none. C214's clause is a second copy.
- **One commit rode along.** `7beb9933` changes an `AGENTS.md` rule neither issue asks for, so no reviewer could judge it against a brief.

## 3. The design

**Sound, keep:**
- The prune and the cap back at 6,000 (#459).
- C214's first sentence.
- The refusal's new words in `tools/docs-check.sh`. This is the only part a session meets whether or not it has read a rule.

**Weak, and raised by nobody:**
- **The trigger is invisible.** "Written whole, with no thought for its cap" (`.claude/skills/session-close/SKILL.md:71`) instructs a state of mind. Going over now costs a second commit, a fresh agent and perhaps a question to the owner. Trimming 60 bytes before the commit costs nothing and leaves no trace, which is the very harm #460 describes. I re-measured: of 107 commits to the road since 2026-11-20, 38 landed within 100 bytes of the cap.
- **The closer can still shorten other sessions' lines.** It rewrites "Next" at every close (C180), so it can do this as an ordinary rewrite.
- **The prune stops just under the cap** (5,923), so the next close is over again. "Next" is 3,279 of the road's 5,818 bytes and protected, and only about 1,800 bytes can be pruned at all. After that, each overage holds a push for a question to the owner about a byte count.
- **"Given a home first" keeps everything.** It turned five road lines into five new issues. The prune's diff is already the record #460 asked for, and the owner said today that keeping everything cannot continue.

I would not reword C214 now. He ruled it today, and new wording invites new rounds. Judge it by use (section 5).

## 4. The open finding

It is true, and nobody will meet it.

- **Reproduced** in a scratch clone: a road whose 6,000th byte falls inside an em dash makes `tools/docs-check.sh` crash on decoding.
- **Who can meet it:** someone running the breakers by hand while the road is over its cap, with a multi-byte character exactly on byte 6,000 or 6,001. CI cannot: it runs them at `.github/workflows/gate-linux.yml:215` on a pushed tree the cap has already passed. The road holds one such character (line 32).
- **The real over-cap road** (6,698 bytes, at `03cfe56c`) passes the fixture at both sizes.
- **Cost if met:** a loud false failure in a hand-run tool that restores the file.

By the cold-review skill's sizing rule this is "not taken". By the prompt's own grades it is P3, not the P2 it was given.

There is, though, a change smaller than the current code that ends thread C. Replace `tools/docs-check-breakers.sh:110`, and drop the comment on line 109, so the fixture writes the whole file as fixed bytes:

`pad_state_to() { head -c "$1" /dev/zero | tr '\0' x >roadmap/README.md; }`

In the scratch clone, `tools/docs-check.sh` exits 0 on 6,000 such bytes and refuses 6,001. The fixture then reads nothing from the road, so this family of finding cannot return.

## 5. Stopping, and what to do now

A criterion he can apply again:

1. The review's first line says the brief's done-when holds.
2. Trace each finding of the latest round to the commit that wrote the faulted line. When all are in fix-round material and none is P1, the step is done: the review is now measuring the fixing.
3. Dispose of what remains by the sizing rule, preferring a removal. A removal that one run verifies needs no review; an added mechanism does.

Here, (1) has held since round 1 and (2) holds at round 3: both findings sit on lines `41831a68` wrote. C176 also stops a step only for faults "that change what gets built", and neither round-3 finding does. Asking him was still right.

**Recommendation: one change, then push.**
- Make the one-line change above and run `tools/docs-check-breakers.sh` once on that tree.
- In that commit's message, name finding E as not taken: a commit message is not rewritten, and the count was 5.
- No fourth review. The change removes rather than adds, and one run verifies it.
- Give C214 a measured end. After the next ten closes, count from git how many took two commits and how many landed within 100 bytes under the cap in one. If almost none took two, the rule is being bypassed and should retire, leaving the refusal's words.

If it does retire, the lasting fix is probably a road that lists issue numbers in order and does not hold their text. That is an idea, not part of this step.

## Checked and inferred

**Checked myself:**
- All ten diffs, the three reviews and both issues.
- The byte counts, the reflog and the Codex log times.
- `tools/docs-check.sh` and `python3 -I tools/bothy.py check` exit 0 on the tree.
- The fixture experiments, run with `tools/docs-check.sh` alone in a scratch clone, since removed. I did not run the breakers, so the one-line change needs the author's run.

**Inferred:**
- That sessions will trim before committing.
- That a pruner would honour the road's own "Next" rule.

**Not verified:** the author's statements that the gate and the breakers ran.
