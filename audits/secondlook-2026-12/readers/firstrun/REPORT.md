# firstrun: can "how far a new player gets" be a number a script prints?

**Yes, for a mock world, with one written-in choice at the terminal.** Two scripts print it, both repeatable tonight.
Binaries: `runs/overnight-2026-12-22/bin` (built at `1149a1881`). Run both from this folder.

| Path | Command | Tonight |
| --- | --- | --- |
| Window, clicks alone | `python3 window_walk.py NEWDIR` | stops after **2 clicks**, signed in, **0 items** |
| Terminal | `./walk.sh NEWDIR` | an item after **11 commands**, 13 characters composed, 17 requests, 4.6 s; **the answers alone stop at command 4** |

**The line for the owner's page:**
"How far a new player gets in the window by clicking: 2 clicks, signed in, 0 items; then it sends them to a terminal. `python3 window_walk.py NEWDIR | grep 'CLICKS ALONE STOP'`"

## 1. The terminal's path

From an empty world, default mock account (`ExileTester`), league Standard. Whole text: `run1/transcript.txt`.

1. `acq` (composed, 3 characters). Prints the help: every verb. No "start here".
2. `acq search` (composed, 10). "Error: no account is listed in … — log in with `acq auth`". **Names a next step.**
3. `acq auth` (handed). One click in the browser. "logged in as ExileTester". **Names no next step.**
4. `acq search` (repeated). "scope … 0 items · 0 locations fetched … no location list seen / total 0 matches", exit 0. **Names no next step. The answers alone stop here.** `acq tabs` and bare `acq refresh`, tried by hand, are refused with no whole command to run either.
5. `acq refresh --plan`, found in the help of step 1 (in the line about `policy`). "Error: no sync policy is set for ExileTester — declare one first, e.g. `acq policy set …`". **Names a next step.**
6. `acq policy set --account ExileTester --if-revision 0 '{"version":3,…"Standard"…}'` (handed whole). "sync policy written (revision 1) — preview the work with `acq refresh --plan …`". **Names one.**
7. `acq refresh --plan --account … --league Standard` (handed). "2 requests: list stashes, list characters … next: acq refresh --apply …". **Names one.**
8. `acq refresh --apply …` (handed). "changed: no items … next: `acq refresh --plan …` — 9 requests more are planned now". **Names one.**
9. `acq refresh --plan …` (handed). "9 requests: fetch 7 tabs … next: acq refresh --apply …". **Names one.**
10. `acq refresh --apply …` (handed). "changed: +30 added at 6 locations". Names one: plan again.
11. `acq search` (repeated). "total 30 matches", ten rows. **First item.**

Two commands more (plan, apply) bring the last 19 items, 49 in all, and "left: nothing".

**Composed: 13 characters.** The study's "150 characters typed" are printed whole for Standard, so I count 0; the study counts them as typed because a player in another league edits the line. In that case the script counts the edited name and `acq leagues`, which lists the names: `./walk.sh NEWDIR Rehearsal` prints 33 composed.

### The script's three outputs

The numbered lines were identical in all three (`run1.out`, `run2.out`, `run3.out`). The totals, the same each time:

```
reached an item:        yes, 30 shown by acq search
commands run:           11   (and 1 click in the browser)
characters composed:    13   ('acq' 3, 'acq search' 10)
requests to the mock:   17   (GET 12, HEAD 4, POST 1)
seconds:                4.6
answers alone stop at:  step 4, `acq search` (after 'acq auth'): the answer names no next step
walk stopped at:        nowhere
```

The run in `Rehearsal` (`runR.out`) ends "reached an item: NO" with exit 1: that mock league is empty by design (`mockggg.rs`: "empty on its first morning"). It shows the script can report a stop; it is no fault of the tool.

### What is judged, not measured, in walk.sh

- The first two commands (`acq`, `acq search`) are my model of a person. So is going back to the goal when an answer names nothing.
- Step 5 is **written into the script**: a person has to pick `acq refresh --plan` out of the long help. The script checks that the help prints it. "Answers alone stop at" does not depend on this choice.
- The next step is the first backticked `acq …` in the answer, or its `next:` line. If the wording's form changes, the number moves though the path has not.
- Repeats count as commands, not as characters. Seconds are the machine's; no person reads or thinks in them.
- Sign-in is approved by script (`acq auth --no-browser` underneath).

A side route, tried by hand: `acq refresh --all --league Standard` is refused, but hands over a whole command with the realm. That command lists the tabs, fetches no item, and names no next step.

## 2. The window's path

Driven in headless Brave, seen, not read. Run twice with the same result (`win1.out`, `win2.out`; pictures in `win1/`, `win2/`).

| State | Controls | What leads on |
| --- | --- | --- |
| Empty | 1: Sign in | Sign in |
| Sign-in begun | the link is plain text, not clickable, under `--no-window` | the browser's page (1 click) |
| **Signed in, nothing fetched** | 20, none disabled: league chooser (empty), view, search tab and its ×, +, Update, Sign in, Tab, Name, Query, ten filter groups | **nothing** |

**2 clicks, one of them in the browser.** I clicked 19 of the 20, each from a fresh load. None offered a league or an item. Update answers "Update refreshes the league the window stands in: choose a league first", and the chooser offers none. The 20th, Sign in, I did not click there: from the source it begins another login. The filters inside the opened groups were not clicked one by one.

The sentence that sends the person away (76 words): "This store holds no league of items for ExileTester. … **The first step: a person shows the account's sync policy from a terminal:** `… acq policy --account ExileTester`, whose answer is the policy stored, which names its leagues, or where none is stored the line that writes a first one."

Going on: **4 terminal commands**, each handed by the one before (policy, policy set, plan, apply). The notice stands unchanged through the first three; after the fourth the chooser offers Standard. Then choose it (2 clicks, 4 so far): "No item matches this search." Update (5th click): 30 items. Update (6th): 49.
This re-derives the study's counts: once out of the window, 3 or 4 commands, 3 rounds.

Not seen: the real app window. Without `--no-window` the program opens the sign-in page itself (`main.rs` module doc, read).

## 3. Is it the same on `main`?

**No step of either path changes** (likely; read, not built).

- `origin/main` (`926c75fcf`): no commit under `crates/` since `1149a1881`; both commits are the road's.
- Unpushed `main` (`99f139264`): six commits under `crates/`. Four touch only test files (`git show --stat`: `b77855710`, `316f93a35`, `3ae2deebd`, `2ac709f99`); `31e5e2925` and `99f139264` remove `acq web` and what only it used.
- What a person sees: the `web` entry leaves the help of step 1 (`git diff 1149a1881..main -- CLI-REFERENCE.md` shows only that removal). `acq refresh --plan` is still in the help.
- The nearest code: `verbs/src/refresh.rs` drops a variant whose sentence stays the same, and `window/src/outline.rs` calls a simplified function. I read neither as changing an answer.
- The desktop's `src` differs by one comment.

Rerunning both scripts with `main`'s binaries would settle it: `WALK_BIN` names them for walk.sh; window_walk.py has the path in `BIN`.

## 4. What the script cannot see

Every record below is the owner's own hand and account. **I found no record of anyone else's first run.**

| A real first run | Walked? | Record |
| --- | --- | --- |
| GGG's real sign-in page | **Yes, by the owner, from the terminal.** No record from the window's button | `RUN-LEDGER.md` 2026-10-15, Windows and Linux first contact (approved after 58 s and 33 s); 2026-11-17 (login by hand). What the page shows is not described |
| Keyring prompt, macOS | **Yes, but not a new user's.** 3 prompts, and the first command never landed | `RUN-LEDGER.md` 2026-10-15 step 5 (also 2026-09-12). The row says a fresh install's items are trusted by the `acqd` that made them; I found no run showing it |
| Keyring, Windows and Linux | **Yes**, saved and restored; no prompt mentioned | `RUN-LEDGER.md` 2026-10-15, both first-contact rows |
| An installer | **There is none** (README: "there are no installers") | Unpacking an archive was done on macOS, Windows and Linux, 2026-10-15, with `1.0.0-beta.1`. No SmartScreen dialog that day; macOS fetched with `gh`, so not quarantined. A macOS browser download: no record found |
| First start on Windows, terminal | **Yes, to 346 items** on a fresh store, in 3 cycles | `RUN-LEDGER.md` 2026-10-15, Windows tracer row. A policy naming four tabs, not a newcomer's walk |
| First start on macOS, terminal | **Only over an existing store** | `RUN-LEDGER.md` 2026-10-15, archive's first start |
| The window on Windows or macOS | **It opens; no first run.** Windows: a seeded mock world, no daemon | `audits/desktop-2026-11/window/README.md`, "The launch on Windows" (2026-12-02) |
| Getting the window at all | **Not possible from a release today** | README, Install: the `alpha.1` archives hold no `acq-desktop`; it "arrive[s] with `alpha.2`" |
| Hundreds of tabs under GGG's limit | **Yes, tonight, from the terminal**, on an account already set up | `download/sends.jsonl`: 291 Standard tab reads, 05:15:09 to 06:07:42 UTC, **52.5 minutes**, 15 in the first minute. The window over such an update: no record found |

`SEAT-LEDGER.md`: the two desktop-window seats (2026-12-01) sat over the owner's collection with no daemon, so neither is a first run. For the release seats I read only parts of one report: its store was filled too.

## Confidence

- The counts, and where each path stops: **sure** (terminal 3 runs, window 2).
- "Nothing leads on" in the window: **sure** for the 19 controls clicked, **likely** for the rest.
- `main` unchanged: **likely**. Section 4's "no record found": **likely**, from searches of the ledgers and `audits/`, not a full reading.

## Not read or not done

- The owner's sitting: only the comment on #302 and `DEPARTMENTS.md`. The study's two readers' reports and the governance study: not opened.
- No other account name, realm or PoE2 league walked. The released `alpha.1` binary was not walked.
- The six commits' test changes were not read. The hand-tried side commands of section 1 left no saved output; their worlds are deleted.

Nothing was sent to GGG. Every daemon, window and browser I started has ended; `pgrep` shows no `acqd` and no `acq-desktop`. The ones that belonged to others ended on their own; I stopped only mine.

## A pattern (mine)

Both paths fail at the same point: just after signing in. From there the terminal's answers are silent and the window's answer is a paragraph. From the first refusal that prints the policy line, every answer hands over the next command whole.
