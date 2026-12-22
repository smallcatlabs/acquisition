# The last read of #540's pass, against the look that asked for it

Read at `52b2a5005` in `.claude/worktrees/process`, the pass being `0a1a72e6c..52b2a5005`
(four commits after the saved look). Paths are from that worktree's root. I changed
nothing. What I ran: both test files three times each, `mock_world.py` alone in a scratch
folder with its definition missing and with one mistyped, and the Windows branch of `run`
taken on Linux by naming the system `nt`. I did not run the arch check, a breaker script,
cargo, or any program of the workspace; the gate's and the breakers' results are the
builder's.

## Verdict

**Land it.** The pass did what the look asked, added one small mechanism the owner asked
for and one exemption my own change caused, and I found nothing that should hold it. One
clause in the mock-session skill is worth adding (section 5); it can ride the landing or
the close and is no condition.

## 1. The five changes

| Change | Done as meant? | Where |
|---|---|---|
| 1. The login's test leaves the arch check | Yes. The login's code was not moved, which I had marked optional; the reason given (one more import and one more file for the seat's door to copy) is sound. | `tools/mock_login_test.py` (227 lines, 10 cases); `.github/workflows/breakers.yml:87-92`; check 19 runs the world's test alone, `tools/arch-check.sh:1419` |
| 2. The definition as JSON | Yes, with `under_scratch` where I wrote `under_root`. Better: the glossary already says a mock world is "made under scratch" (`GLOSSARY.md:168-169`), so the word was there. | `tools/mock-world.json:1-5`; Python reader `tools/mock_world.py:58-66`; Rust reader `crates/acquisition-client/tests/harness/mod.rs:189-215`; the four values written out, `tools/mock_world_test.py:84-89`; two damaged files, `:90-102` |
| 3. One case a behaviour in the login's test | Yes. SIGTERM during the approval is the case kept (`tools/mock_login_test.py:202-210`). `gone()` asks the signal alone (`:126-137`), which is right now: the login reaps its own children and the test reaps the login, so nothing is left unreaped to misread. | as cited |
| 4. `run` waits on Windows | Yes. | `tools/mock_world.py:253-254` |
| 5. The two wordings | Yes. | `tools/bucket-probe.py:1070-1072`; `.claude/skills/live-run/SKILL.md:136` |

Measured here: the world's test 0.41 s (three runs, 10 checks each), where the whole test
was 5.8 s; the login's test 3.2 s (three runs, 10 checks each), once per breakers run and
no longer once per arch-check case. The builder's 4.7 s for the arch check fits.

Two things I checked by running, since their cases were retired:

- **A definition that is missing.** `run`, `env` and `leftovers` each print
  `mock_world: [Errno 2] No such file or directory: '…/mock-world.json'`, exit 1, and
  start nothing. The retirement's "accepted" is right.
- **The Windows branch.** With the system named `nt` on Linux, `run` started the command
  in the world, waited, and returned its exit (7). The branch is sound as code; Windows
  itself is unrun.

## 2. Did the pass add a mechanism or a claim it should not have?

**The interpreter search in the smoke (`tools/release-smoke.sh:53-58`): no, it is
proportionate.** The pattern I named was a mechanism built for a case its own finder rated
unlikely, carrying an absolute promise. This is neither. Whether `python3` is a Python 3 in
Git Bash on the Windows image is unknown here rather than unlikely, the first place it would
be learned is a release tag, and the search promises only what it does: six lines at the
top that pick one name or stop in one sentence. It tries the name instead of looking it up,
which is the right probe for the Windows alias. The sentence in
`.github/workflows/release.yml:11` is a claim about GitHub's images that nothing here ran;
the search is what makes it safe to be wrong about.

**The second exemption in check 19 (`tools/arch-check.sh:1405`): accept it.** It is the
cost of my change 2. A test that says what a mock world is has to write the values, and a
lint that greps for the values has to leave that test out. The header says so
(`tools/arch-check.sh:111-112`). The exemptions are six paths now for a rule of one line;
that is the lint's nature, not a new promise.

**One thing of the old pattern's kind is still there, and should be left alone.** The two
readers do not refuse the same wrong-typed file. I gave `mock_world.py` a definition whose
`clear` is the string `"ACQ_"`, not a list: Python read it as four one-letter prefixes and
cleared every variable beginning with `A`, `C`, `Q` or `_`, while `MIMALLOC_ZZ` got
through; `serde_json` would refuse the same file. This is finding 3.3 in small. The answer
is not type checks in Python. The world's test fails on that file (a leftover reaches the
program), so a wrong edit of the tracked file is named in the gate, which is all the
commit message claims.

## 3. `./target/debug/acq` without `.exe` on Windows

**Probably not real; leave it, with one line where the close lists what is unrun on
Windows.**

Under `exec` the C runtime tried `.exe` itself. Under `subprocess` the name goes to
Windows as the first word of a command line, and Windows appends `.exe` to a name with no
extension. Microsoft's page says it does not do so when the name has a path; common use
says it does (a virtual environment's `Scripts/python` is started this way everywhere). I
could not run it.

`shutil.which` is not a clean two-line answer. In this machine's Python (3.15, read from
its source) it applies the Windows extensions to a name with a directory part; in versions
before 3.12, from memory, it returns nothing for such a name unless the file exists as
written. So `shutil.which(name) or name` would work on some Pythons and do nothing on
others, and it would be as unrun as what it guards: a mechanism for an unverified case,
which is the pattern.

When someone is next on the Windows VM, one command settles it with no build:
`python -I tools/mock_world.py run X -- C:/Windows/System32/whoami` (a path, forward
slashes, no `.exe`).

## 4. Would anything stop the landing?

Nothing. What is left, by how likely it is to be met:

- **Windows and macOS are still unrun** (the smoke on both, `run`'s Windows branch). The
  search lowers the smoke's risk; a hand dispatch of `release.yml` on the branch or on
  `main` is still the way to learn before a tag. Likely to matter once, at the first
  release after this.
- **The commit's four "accepted" retirements have no holder** (`583c2c632`: a missing
  definition; SIGINT and SIGHUP on the handler's list; `ask_login` left alone when
  interrupted; the unreaped process). C154 as written has no such form: without a holder
  the test is kept and an issue filed. These are promises given up on purpose, which is a
  different act from retiring a test whose property still holds, and the first of them I
  ran. The close should say they were given up on the owner's approval of the pass, so the
  record does not read as a retirement without a holder. A matter of words in the close.

Nitpicks, to accept:

- `gone()` in the login's test raises (file missing or empty) where the fake `acq` was
  ended before it wrote its number (`tools/mock_login_test.py:130-131`). Only the
  half-second case on a very slow machine could meet it, and the run is red either way.
- The two doc comments that describe what the retired cases showed are now untested
  (`tools/mock_world.py:158-161`, `:232-235`). They say what the code does; leave them.
- The harness still names the store under the scratch directory and replaces it three
  lines later (`crates/acquisition-client/tests/harness/mod.rs:240-243`). Harmless.

## 5. The clause about a variable typed before `run`

**Yes, one clause.** `ACQ_NO_SPAWN=1 in_world acq …` is how anyone types a knob, and
`run` clears it in silence, as it must. The cost is not the daemon that starts in
scratch: it is an agent that sets `ACQ_MOCK_DEGRADED_HEAD=1` that way, sees ordinary
behaviour, and concludes something about the mock from a run that never had the knob.
After the sentence at `.claude/skills/mock-session/SKILL.md:38-39`:

> Typed before `in_world` it is cleared with the rest, and nothing says so.

Words only; `tools/gate.sh --docs` is enough for it.
