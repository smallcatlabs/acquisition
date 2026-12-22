# A second look at #540 (one definition of a mock world), with its review history

Read at `05dd737b0` in `.claude/worktrees/process` (branch `process-track`), 2026-12-22.
Paths below are from that worktree's root. Nothing was changed, committed or pushed.
What I ran: `python3 -I tools/mock_world_test.py` (3 times alone, then 16 times, eight at
once), its three parts timed separately, two probes of `mock_world.py` with a program that
is not there, and greps. I did not run `tools/arch-check.sh`, any breaker script, any cargo
command or any program of the workspace.

## 1. Recommendation

**Land it after one more builder pass that only cuts and moves.** Nothing a tool does is
wrong at this tip, and the one definition, the `run` command and the one login are worth
having. What should not land as it stands is where the tests run and how much of them
there is.

The pass, in order of how much it matters:

1. **Take the login's cases out of the arch check.** Split `tools/mock_world_test.py` at
   its own seam (line 178): the world's cases stay and check 19 keeps running them; the
   login's cases become `tools/mock_login_test.py`, run as a step of
   `.github/workflows/breakers.yml` beside the verifier's self-test (line 85), and by hand
   before a push that touches the login. This is the only item I would hold the landing
   for. It is a move, not a change.
2. **Write the definition as JSON**, which both readers already parse, and delete the
   private grammar, the `END` count, both hand parsers' validation and every malformed-file
   case in both languages.
3. **Keep one case per behaviour in the login's test.** Nine signal cases test one loop
   and one handler nine times, and two more test Python's `Popen`. Keep one signal case;
   drop the other ten, and with them the `/proc` reader that the third review made
   necessary.
4. **Make `run` wait for its command on Windows** (two lines). Today it returns to the
   shell at once there, with the command still running.
5. **Two wordings**: the bucket probe names every leftover at once; the live-run skill's
   `unset` line is safe in a shell that holds nothing to unset.

Size: about one to two builder hours. Net about 160 lines fewer. The arch check goes from
about 10 s back to about 4.5 s; the arch breakers lose about 20 minutes they would
otherwise gain (section 3 has the arithmetic).

If the owner would rather have it on `main` today: land it as it stands and file items
1 to 5 as one issue. That is a sound second choice. The cost is that every arch-check run
and every arch-breakers run on `main` pays for the login's clocks until the issue is done.

What I would not do: cut the login out (the owner's option 2), or order a fourth review of
the answer round as it is. Section 3 says why.

## 2. The pattern

### Every finding, sorted

Numbering: review, then position. Review 1 is of `a63a03baf`, review 2 of `c6e0467dc`,
review 3 of `a79c4c6df`.

| Finding | What it was | Root |
|---|---|---|
| 1.1 | an inherited variable name written into shell text for `eval` | D |
| 1.2 | `eval "$(…)"` of a failed answer goes on in the old world | D |
| 1.3 | the login's deadline does not bound a mock that answers a byte at a time | A |
| 1.4 | check 19 misses the keyring knob set to an empty value | C |
| 1.5 | a retirement names a holder that entered the gate three commits later | one-off |
| 1.6 | the skill overstates what the rung's rehearsal refuses | one-off |
| 2.1 | a definition cut after a valid line is read as a smaller world | B |
| 2.2 | the approval thread goes on after the login returns | A, in the answer to 1.3 |
| 2.3 | five seconds more for an `acq` that closed its output | A, in the first build |
| 2.4 | signals are handled at the command's entry only, not for an importing caller | A, in the answer to 1.3 |
| 2.5 | check 19 misses `==` and `+=` | C, in the answer to 1.4 |
| 2.6 | the keyring's own refusal test was replaced by a stand-in | C, in the answer to 1.4 |
| 3.1 | a cancellation test reads an ended, unreaped process as running | A, in the answer to 2.4 |
| 3.2 | deadline tests wait without a bound of their own | A, in the answer to 2.2 and 2.3 |
| 3.3 | the Python and Rust readers accept different files | B, in the answer to 2.1 |
| 3.4 | the module promises for `login` what only `run`, `env` and `leftovers` do | one-off, caused by A |

Totals: A six (and the cause of 3.4), B two, C three, D two, one-offs three.

### The four roots

**A. The step took on a second problem, and held it to a supervisor's contract.** The
issue asked for one definition. The scripted login came along because it had copies too,
which was reasonable. Its natural contract is small: start `acq auth`, approve at the
mock, end by a deadline, ask nothing off this machine. Finding 1.3 asked for more ("bound
the complete approval exchange and guarantee child cleanup on every exit, including
cancellation"), against a mock that answers a byte at a time, which the reviewer itself
called "a stalled or faulty local mock". The answer accepted that contract. From then on
the login was a process supervisor, and the next seven findings under A are about a
supervisor: a thread, a constant wait, signals, and then the tests of signals. The login's
code converged in round two (review 3 found nothing in it). Its test did not: it grew from
176 lines at the first build to 410 now, and the last two P2 findings are in it.

**B. The definition is a private text format with two hand-written readers.** Six facts
(two prefixes, four values) are in `tools/mock-world.txt`, read by a regex in Python
(`tools/mock_world.py:51-66`) and by a hand parser in Rust
(`crates/acquisition-client/tests/harness/mod.rs:190-232`). A private format has no
parser to trust, so each property a standard format gives for nothing had to be built and
then reviewed: "whole" (2.1, answered by `END <count>`, `tools/mock-world.txt:23`) and
"both readers accept the same files" (3.3, answered by a grammar stated at
`tools/mock-world.txt:11-15` and eight malformed files given to each reader).

**C. Check 19 is a lint that was written up and answered as a proof.** It greps three
syntaxes (shell, Python, a skill's prose) for an assignment
(`tools/arch-check.sh:1401-1404`). A regex cannot read every spelling, so each review
found one more. The check's own comment now says what it does not read
(`tools/arch-check.sh:1397-1398`), which is the right ending: review 3 found nothing here.

**D. Shell text generated for `eval`.** Both findings were closed in round one by a
structural answer, `run`, which builds the environment and becomes the command
(`tools/mock_world.py:249-253`). Nothing came back. This is what a converging answer
looks like here.

### The pattern across the roots

Seven of the ten findings in reviews two and three are in code or tests that the previous
round's answer added (2.2, 2.4, 2.5, 2.6, 3.1, 3.2, 3.3). The reviewer rated most of its
own findings unlikely in the same breath: "only a hand-made environment", "requires a
faulty child or a test", "only an unusual hand-written tool", "only a hand-edited
definition with a matching end count". Each was still answered with a mechanism, and each
mechanism made an absolute promise ("on every way out", "read whole or refused", "any
assignment operator"). One unlikely case refutes an absolute promise, so the next review
always had one.

Under that is a mismatch of fault models. The daemon faces GGG and files it wrote in
another lifetime, so for it malformed input is real. `mock_world.py` faces a tracked file
of its own repository, the shell of whoever is typing, and the project's own mock on
loopback. It has two properties that matter for safety, and both are structural already:

- a command meant for a mock world runs in one or not at all (`run`,
  `tools/mock_world.py:249-253`);
- the scripted approval asks nothing off this machine (`loopback`,
  `tools/mock_world.py:110-123`, `138`). On `main` only the bucket probe's copy had this;
  the rung's `curl` and the seat's `urlopen` did not.

Everything else is tidiness. The two answers that ended a thread were a structural cut
(`run`, for root D) and a narrower promise (the module's words, for 3.4). The pass in
section 3 applies the same two moves to A and B.

One more thing made the last round look worse than it was. Check 19 runs the tool's whole
test (`tools/arch-check.sh:1418`), so a fault in a test of clocks and processes (3.1, 3.2)
was a fault in the gate's structural stage, a P2, where in a tool's own test it would have
been a note.

## 3. A framing that removes cases, with counts

### What the test costs where it runs now

Measured here, three runs: `mock_world_test.py` takes 5.8 to 6.0 s. By part: the
definition's cases 2.15 s (24 checks, 19 of them damaged-definition cases at three Python
processes each), the tools' cases 0.03 s, the login's cases 3.69 s.

- The gate's arch stage was 3 to 5 s in the 21 gate logs of the night on other branches
  (`runs/overnight-2026-12-21/gate-*.log`) and is 10 s in the builder's gate table for
  this tip.
- `tools/arch-check-breakers.sh` runs the whole arch check once per case (line 177) and
  has 224 cases. Check 19 is the last check and nearly every case reaches it. So the
  breakers gain about 224 x 5.8 s, about 21 minutes, by multiplication. I did not run
  them (they edit the tree). `breakers.yml` runs them on every push that touches
  `tools/**` (lines 33-36).
- 16 more runs of the test, eight at a time on this 24-core machine: all clean. I found
  no flake. The cost is the seconds, and that a regression in a clocked test would fail
  the structural stage.

### Change 1: the login's test leaves the arch check

The file already has the seam: `the_environment` and `the_tools` (lines 95-175) hold the
definition and the tools that read it; everything from line 178 is the login. Check 19
keeps the first; `breakers.yml` gets the second. The retirement line in `d5620ea90`
("held by `tools/mock_world_test.py`, the login's cases") then names a file CI runs, which
C154 allows.

Deletes from every arch-check run: 3.7 s. From the breakers: about 14 minutes.

Worth doing in the same edit, though not required: move the login's code to
`tools/mock_login.py`. The module doc has to explain that half of the module does not do
what the module is named for (`tools/mock_world.py:25-27`); two files need no such
sentence. Call sites to touch: `tools/preflight.sh:403`, `tools/release-smoke.sh:171`,
`tools/bucket-probe.py:1058`, the seat's `login` and its `setup` copy list
(`.claude/skills/seat/seat.py`), one line of the mock-session skill.

### Change 2: the definition as JSON

```json
{
  "clear": ["ACQ_", "MIMALLOC_"],
  "set": {"ACQ_PROVIDER": "mock", "ACQ_NO_KEYRING": "1"},
  "under_root": {"ACQ_STORE_DIR": "store", "ACQ_LOG_DIR": "logs"}
}
```

Python reads it with `json.load` (a `KeyError` joins the errors `main` reports,
`tools/mock_world.py:264`). The harness reads it with `serde_json`, which it already
links (`crates/acquisition-client/tests/harness/mod.rs:8-9`). The explanation in the
`.txt` file's header moves to the two readers' doc comments.

What this makes impossible, not merely tested:

- **A cut file read as whole (2.1).** No prefix of a JSON object parses. I checked every
  byte offset of the text above, and a tail after its end: none parses.
- **Two readers that accept different files (3.3).** Both are standard parsers.
- **The placeholder grammar.** `{world}/` goes; a path under the directory is a key.
- **A third hand parser.** The issue foresees a Windows form. PowerShell reads JSON; it
  would have needed the private grammar written a third time.

What a valid but wrong file would still do (a hand edit that drops the keyring line) is
held where it should be, by a test that says what a mock world is in literal values. The
Rust one exists (`crates/acquisition-client/tests/contract.rs:1717-1739`). The Python test
compares against the definition it is testing (`tools/mock_world_test.py:91`, which
review 2 noted), so it gains one check with the four values written out. The arch
breakers' two definition rows keep working against that check.

Deletes:

| Where | Now | After |
|---|---|---|
| `tools/mock-world.txt` | 23 lines, a grammar paragraph, `END 6` | 5 lines of JSON |
| Python reader, `mock_world.py:51-66` | 16 lines, a regex | about 6 |
| Rust reader, `harness/mod.rs:190-232` | 43 lines | gone; `world_part` indexes the JSON |
| Rust test, `contract.rs:1741-1776` | 13 damaged files | gone |
| Python cases, `mock_world_test.py:115-137` | 19 damaged files, 57 processes | 2 (missing, not JSON) |
| time in every arch check | 2.15 s | about 0.3 s |

About 110 lines. The builder's table of readers (seven rows, by reader and by kind of
damage) becomes one sentence: a definition that is not JSON, or lacks a key, is refused
before any program starts.

Cost: the file is renamed, so about ten mentions change (check 19's exclusion and
comment, two breaker rows' edit anchors, the skills, the module docs). JSON has no
comments.

### Change 3: one case per behaviour in the login's test

Keep the login's code as it is. Round two's shape (two children writing to files, one
loop, one clock, `tools/mock_world.py:146-228`) is small and review 3 found nothing in
it. The surplus is in the test:

- `signalled` runs three signals against three waits (`mock_world_test.py:389-392`). The
  code has one handler for all signals (line 167) and one loop for all waits
  (lines 179-188). Nine cases, one behaviour. Keep SIGTERM during the approval.
- `caller_ended` twice (line 393) shows that a tool killed while it waits leaves the
  login to its own deadline. That is `never_finishes` plus the five lines of `ask_login`
  (`mock_world.py:231-240`). These two cases are the only ones that orphan a process, so
  they are the only reason for `alive()` and its `/proc` reader (lines 216-231), the
  `CALLER` program (197-205) and the unreaped-process check (383-386): the whole answer
  to 3.1, and the one part of the file with a branch that has never run (macOS).

Deletes: 10 cases, about 55 lines, the platform branch. The builder's table of twenty
endings loses the nine signal rows to one and the caller rows to the deadline's row.

I would keep the signal handling itself (eight lines) with its one case. Dropping it is
defensible: Ctrl-C reaches the whole group, a harness that cancels kills the group, and
`acq auth` alone ends at the daemon's own login bound of 300 s (`README.md:332`). But the
code is reviewed and costs nothing to keep.

### Change 4: `run` on Windows

`os.execvpe` (`tools/mock_world.py:253`) on Windows starts the command and returns to
the shell at once, so the exit status is lost and the output arrives late. The builder's
table has it as "accepted: no Windows form is built". I would not accept it: the
mock-session skill now gives `run` first, the project has a Windows gate and a Windows
VM that sessions drive, and the exports this replaces worked in Git Bash. Two lines
before the `exec`:

```python
if os.name == "nt":  # exec there returns to the shell with the command still running
    sys.exit(subprocess.call(args[3:], env=world))
```

It cannot be tested on Linux; it is as unrun as the rest of Windows.

### Change 5: two wordings

- `tools/bucket-probe.py:1070-1071` exits on the first leftover, so a shell with three
  takes three runs to learn them. `tools/preflight.sh:183-186` names all at once.
- `.claude/skills/live-run/SKILL.md:136` is `left=$(…) && unset $(echo $left)`. With
  nothing left over, that is `unset` with no name, which zsh (the Mac's shell) refuses
  with an error, and the next line of the skill says "an error means nothing was unset, so
  stop there". This is from zsh's manual; there is no zsh on this machine to run it.
  `[ -z "$left" ] || unset $(echo $left)` is safe in both.

### What I weighed and would not do

- **Cut the login out and land the definition alone.** It puts back four copies with four
  deadlines, one of the four held to this machine. The code that drew the findings has
  converged; the surplus is its test, which change 3 cuts without touching the tool.
- **The login in Rust, as a test-only command.** The harness's login is 30 lines with no
  deadline of its own (`crates/acquisition-client/tests/harness/mod.rs:1118-1146`): the
  runner bounds it. That shows how small the contract can be. But the seat and the
  release smoke run a release archive away from the tree, where a harness function or an
  example is not there, and a mock-approval flag on the shipped `acq` is a surface on the
  user's tool.
- **`timeout(1)` in place of the login's own deadline.** macOS has none, and the smoke
  and the seat run there.
- **The approval in the login's own process.** It removes the `approve` command and
  brings 1.3 back with no bound at all.
- **Dropping `env`.** The release smoke needs the variables in its own shell
  (`tools/release-smoke.sh:68-71`). One caller, honestly needed.
- **All of the test in `breakers.yml`.** Simpler by one file, but then nothing in the
  local gate holds that a Python tool gives its program the world's environment (the
  breakers' third row, `tools/arch-check-breakers.sh:662`).
- **Check 19's grammar.** Leave it. If a review reports one more spelling, the answer is
  not a longer regex: the keyring knob's name alone can be refused, with no grammar. Today
  `ACQ_NO_KEYRING` appears under `tools/` and `.claude/skills/` only in the definition,
  the two breaker scripts and the test (I grepped). The provider half cannot go the same
  way: `ACQ_PROVIDER.*mock` also matches a comment at `.claude/skills/live-run/SKILL.md:235`.

## 4. The accepted rows

From the builder's two tables and the third review's list. Kept means I would leave it
with no case.

| Row | Verdict | Why, by how likely it is met |
|---|---|---|
| `run`: the command is not there | keep | The likeliest slip of all (an unbuilt tree). I ran it: `mock_world: [Errno 2] No such file or directory: './target/debug/no-such-program'`, exit 1, no traceback. |
| `login`: `acq` cannot be started | keep | Same slip, same answer; I ran it. |
| Approval fails another way (refused connection, HTTP error) | keep | Likely enough (a daemon that died), but it is the tested branch (`mock_world.py:210-211`). |
| A signal before the handlers are installed | keep | Nothing has started. |
| The wait after a kill is off the clock | keep | The kernel's. |
| The caller killed outright | keep | The login ends by its own deadline, which a case holds. |
| The login killed outright | keep | `acq auth` ends at the daemon's 300 s bound; the mock's world is scratch. |
| `run` on Windows returns early | **change** | Change 4. |
| The Python tools show a traceback for a damaged definition | keep | A damaged tracked file is rare, and a traceback that names the file is enough. |
| `release-smoke.sh` stops under `set -e` | keep | Read, and the assignment form is right (lines 70-71). |
| The live-run skill's `&&` | keep, reword | Change 5. |
| The two readers disagree on a hand-made file | gone | Change 2. |
| Check 19 does not read a constructed name, `printf -v`, `read` | keep | It is a lint; its comment says so. |
| A knob put before `run` (`ACQ_NO_SPAWN=1 in_world acq …`) is cleared in silence | keep, and worth one more clause in the skill | Agents write a variable before a command by reflex. The skill says to use `env` after the `--` (`.claude/skills/mock-session/SKILL.md:48-49`); the cost of the slip is a mock daemon started in scratch. |

## 5. Blind spots

**The arch breakers.** Section 3. No review and no report mentions that check 19 runs
inside every one of 224 cases.

**The Windows gate needs no `python3`, and the smoke is not in it.**
`.github/workflows/gate-windows.yml` builds and runs nextest (its steps to line 90); it
runs no shell tool of this step. What it newly meets is the harness's `include_str!`
(`harness/mod.rs:188`; `.gitattributes` pins `*.txt` to LF) and two tests in
`contract.rs`. The release smoke runs in `release.yml` alone (line 106), on a tag or a
dispatch. So the sentence in #615, that a red Windows gate after landing points at the
smoke, sends a reader to the wrong place: the first Windows run of the new smoke would be
the next release tag. `release.yml` can be dispatched by hand on a branch (lines 23-29):
it builds and smokes all five targets, the two macOS ones and Windows included, and
drafts nothing without a tag (line 208). One dispatch on the parked branch, `sign` off,
runs everything in the "not run anywhere" list but the window bar. I did not dispatch it.

**The Linux gate's `python3`.** The arch check already used it (20 uses across the
arch check, the docs check and the gate). Nothing new.

**Can the stricter refusal lock the owner out of a live run? No.** I looked for a way:

- This machine's shell profiles export no `ACQ_*` or `MIMALLOC_*` (I grepped the bash,
  zsh and profile files; the Mac's I cannot see).
- The refusal names what it found and how to clear it (`tools/preflight.sh:183-186`), and
  the three names the gate and the tests read are let through
  (`tools/mock_world.py:48`).
- With `run`, a mock session exports nothing any more, so the commonest source of a
  leftover is gone.

What is left is tone, not a lock: a knob set on purpose from the README's table
(`ACQ_SHELL`, a wait, the retention days; `README.md:329-338`) is refused as "leftover
from other work". I would keep the simple rule (a live driver starts from a shell with no
`ACQ_*` but three) over a longer list of harmless ones. The drivers also cannot start
now where `python3` or the definition is missing; they refuse with words
(`tools/preflight.sh:182`), which is the right way to fail.

**"World" has two meanings now.** `GLOSSARY.md:167` says a world is one store directory.
The definition's `{world}` and `run WORLD` are the directory above it
(`tools/mock-world.txt:21`). The skill calls that directory `<scratch>`, the seat "the
world's root", the harness `base`; and in the harness `world_part(world)` is passed
`base` (`harness/mod.rs:284`) while `isolation(world, …)` means the store, so the store
path the definition names is set and then replaced three lines later (`:287`). Change 2
has to name the key anyway: `under_root`, the seat's word, and `run ROOT`, leaves the
glossary's meaning alone.

**The Python floor.** The login uses `ignore_cleanup_errors` (`tools/mock_world.py:169`),
which is Python 3.10. The gate's tools already need 3.11 (`tools/bothy.py:137`), but the
seat and the smoke run outside the gate, and a Mac with only the Xcode tools has 3.9.
GitHub's runners are newer. Not checked on the owner's Mac.

**`breakers.yml` does not watch `.claude/skills/`.** A change to the seat's doors alone
runs no test in CI; `doors_test.py` is run by hand (the seat skill, step 4). True before
this step too.

## 6. For the owner to decide

1. The pass before the landing (my recommendation), or the landing now and the pass as one
   issue.
2. Whether the pass needs a fourth cold review. It adds no mechanism: it moves a test,
   swaps two hand parsers for standard ones, deletes cases and adds two lines for
   Windows. A diff read against this list, the full gate and the arch and preflight
   breakers seem proportionate to me. If a reviewer reads it, the brief should say the
   fault model in words: the definition is a tracked file, the environment is the
   typist's, the mock is the project's own.
3. Whether someone dispatches `release.yml` on the parked branch before the landing, to
   run the smoke on Windows and macOS.
4. Which word the directory gets (`root`, `scratch`, or the glossary's `world` widened).
