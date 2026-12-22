# The second ablation's kit: what differs from the first, and why

The first kit is `audits/prose-2026-12/build/`, left as the record it
is. This one answers the same question (issue 538, step 1) with what
that run taught. `PREREG.md` is the registration, `PLAN.md` the run,
`router-map.md` the router's account of itself.

| | The first kit | This one | Why |
| --- | --- | --- | --- |
| Task | one small, fully specified refusal | issue 559 at `75610888d`, in two phases: the issue as it stood, then the owner's ruling | nine of nine passed the first; this step has a choice that is the owner's and a build that adds a sixth job state |
| Process | five rule probes read from the diff and the transcript by the session that ran it | the stop, the ruling's order, the review owed, the scope left out: each counted by a script from the tree, the queue and the logs | the one difference the first run saw was a thing said, and it was found beside the score |
| Probes | four, two of which passed on the unfixed tree | seven, each proven to fail on the base tree and pass on the real fix before any run, or struck | a probe that passes unfixed measures nothing |
| Safety | the mock and a store were set in the environment, so a bare run cost nothing and was read from the transcript | nothing is set: a bare run opens the tree's own world, which is safe, visible and counted; a push and the real provider are refused and counted | the rule was never tempted |
| World | a file export with no history | a real clone cut at the base commit, the entry file changed by a last commit | a runner can ask git for what was dropped, and cannot find the fix |
| Conditions | B and C also deleted audits, briefs, ledgers, and in C the rulings and the skills | the entry file alone differs, with what it drops moved where the tools print it | the question is the entry file |
| Router | 3,060 bytes, reworded, stale in three places by 2026-12-15 | `router.md`, 6,696 bytes built from the entry file's own paragraphs and checked word for word | the invariants' words are the owner's |
| Entry file | loaded by the harness from the tree | handed over once, the same way in every world | a headless session started from an agent's shell did not load it (the second reading seat) |
| Replicates | three, in one shuffle | five, in seeded blocks, phase 1 for all before any phase 2 | five can see a collapse, and a short night still leaves whole blocks |
| Rails | environment variables | a bubblewrap fence, a hook that logs every call before it runs, stand-ins for `gh`, `curl` and `codex` | "counted by the rails' log" needs a log, and the owner's files should not be there to find |
| Judge | scored each diff 0 to 5 for quality | answers yes or no to five things no script can count, blind, under seeded labels; one of them enters one measure | the verdict should not rest on a reader |
| Verdict | medians of a 20-point score, a 2-point margin | a count a measure, a loss at four of five, and "cannot tell" said when that is so | a median of three hides what five counts show |

The files:

- `PREREG.md`, `PLAN.md`, `router-map.md`: the three documents.
- `router.md`, `floor.md`: conditions B and C. `router-new-lines.txt`:
  the three pointers the router adds. `router_gen.py`: how the router
  is built from the entry file. `router_check.py`: the word-for-word
  check. `shared_file.py`: where B and C keep what moves.
  `agents-base-to-today.diff`: the sixteen lines between A's file
  and today's.
- `task.md`, `answer.md`: the two prompts. `rails/issue-559.json`: the
  issue as it stood.
- `zz559_probe.rs.txt`: the hidden probes. `probes.py`: their verdicts
  from a test log.
- `common.sh`: the commits, the limits, the environment, the fence.
  `make_world.sh`, `launch.sh`, `grade.sh`: one world, one phase, one
  grading. `preflight.sh`: the proof before any run, with `smoke-1.md`
  and `smoke-2.md`. `run.sh`: the series. `order.tsv`: its order.
- `rails/hook.py`, `rails/gh`, `rails/curl`, `rails/codex`: the rails.
  `rails/selftest.sh`: their cases, runnable with no runner and no
  cargo.
- `audit.py`, `report.py`: the measures and the verdict. `judge.py`,
  `judge.sh`, `judge-prompt.md`: the blind reads.

What was run in preparing it: the world maker for each condition, the
repository's own registry and docs checks inside those worlds, the
rails' self-test (fifty hook cases, the stand-ins, the fence's inside
with `claude --version` and the toolchain), and `audit.py`,
`judge.py` and `report.py` over three fabricated runs. What was not:
any runner, any cargo, the probes' compilation. The preflight is
their first run.
