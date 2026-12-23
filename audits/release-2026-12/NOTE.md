# What stands between today and alpha.2

2026-12-23, for the owner. Nothing here was built, tagged or published.

**In short.** Two of the steps left before your "cut it" are now done,
with evidence. One new fault turned up: after an update, the window
refuses to open the old store. I recommend you cut `alpha.2` this week,
after two small repairs, **and tell nobody about it until the window can
do a first download by itself**. Cutting tests what only a real release
can test. Announcing spends a first impression.

Beside this note: `RELEASE-NOTES.md` (the draft a player would read),
`README-CHANGES.md`, `upgrade.sh` (the rehearsal, for each later release
too).

## 1. What is left

From #477's table, checked against `origin/main` at 926c75fcf.

| Step | Whose | Now |
| --- | --- | --- |
| A store made by the `alpha.1` archive, opened by the new build | session | **Done tonight on Linux, one fault** (below) |
| A real refresh on today's sending code | session | **Done by your download** (below) |
| Repairs worth making first: #639, the pre-release mark | session | two small steps |
| A new unsigned release run | session | owed: the last is 40 commits back, and #582 is removing `acq web` now |
| "Cut it" | **you** | decision 1 |
| Version, lockfile, README | session | text drafted |
| Release notes | session | drafted |
| Both gates green on that commit | session | |
| Push the tag, approve signing | **you** | |
| First starts from the draft's archives | **you** | decision 2 |
| Notes into the draft, ledger rows | session | |
| Publish | **you** | |

**The update rehearsal.** `alpha.1`'s own archive made a mock store: 15
tabs, 2 characters, 45 items, two prices, a sync policy. The archive
from run 51144623412 then opened it. All 45 items, both prices and the
policy came through. Three things a person meets:

- **The window ends with an error instead of opening** (#639, filed
  tonight). Any `acq` command that reads the store, or a login, cures it.
  Few meet it now, but after `alpha.2` everyone who uses only the window
  would, at any release that changes the file's format.
- **There is no way back.** `alpha.1` refuses the items afterwards, and
  its price list with them; the policy still reads. The README does not
  say so.
- If `alpha.1`'s background program is still running, reads are refused
  until a login or a stop. It exits by itself after a minute idle.

Not covered: a real keyring, Windows, macOS, a large store.

**The real refresh.** 400 sends, all 200 or 204, none refused. No limit
was passed, no two starts came within 200 ms, and none started while
another on the same limit was unanswered. The daemon had the same
contract number as the rehearsal's archives (`4cae3971dc0d`), and no
commit on `origin/main` since touches the daemon, pacing or transport
crates (`git log 85193bb3a..origin/main -- <crate>`). The live
driver did not run it, so its verifier did not judge it; I read the
journal instead. The ledger row is drafted on this branch.

**It also did part of your Linux first start.** Your old login was not
used, you signed in once, and the next daemon found that login in the
keyring by itself. Logout was not tried.

**Found by reading the release workflow.**

- **`alpha.2` would be published as the latest full release.** The step
  that makes the draft does not mark it a pre-release
  (`grep -n 'gh release create' .github/workflows/release.yml`), and
  `alpha.1` was marked by hand. The README tells people it is one. One
  flag repairs it; until then, tick the box yourself.
- Nothing compares the tag with the version (known, #477). Same step.
- That draft step has never run, and signing has never signed
  `acq-desktop`. Only a tag, or a signed run you approve, tests them.

## 2. What a first outside user hits, in order

From the player study's walk, the open issues and tonight's runs.
"Small" means one step with nothing for you to rule.

| | They meet | Small? |
| --- | --- | --- |
| 1 | macOS refuses a browser download; Windows warns | no: notarizing and signing are yours |
| 2 | An `alpha.1` user's window ends with an error | **yes**, #639 |
| 3 | A Path of Exile 2 player signs in expecting a stash | a sentence before sign-in, once you answer the player study's decision 8 |
| 4 | **After sign-in, no way on without a terminal** | no: the study's steps 1 to 4 |
| 5 | The paragraph there names a command that shows another command | **yes**: print the commands themselves |
| 6 | That command says Standard; the player edits settings by hand | goes with 4 |
| 7 | "Choose a league first" stays in red after they chose | **yes**, #637 |
| 8 | Every tab shows 0 under "No item matches this search" | **yes**: "not updated yet" |
| 9 | Update must be clicked until a sentence stops asking | no: decision 3 there |
| 10 | Waiting shows a job number and a long id, never that GGG sets the pace | the wording is decision 5 there |
| 11 | Update keeps waiting if the background program dies | on the road, #588 |
| 12 | Signed out: the refusal names an id, not their name | no: #589, partly the wire |
| 13 | `acq auth logout` does nothing when nothing runs | on the road, #621 |
| 14 | Reporting a bug needs `acq diagnose` in a terminal | not filed: a design |

Numbers 4 and 9 are what the notes must say outright, and the draft
does. It gives four commands, since that is the shortest path I found
that leaves Update working. I ran the terminal ones on the mock at
`1149a1881`, for both games; I did not run them on Windows, where older
shells may break the quotes. The notes give a way round, tried on Linux.

Who they are: `alpha.1`'s archives were downloaded 29 times in two
months, 14 of them for Windows
(`gh release view v1.0.0-alpha.1 --json assets`). I found no issue
opened by anyone but you.

## 3. What the journal teaches about GGG

Less than the brief expected. The Path of Exile 2 character limits were
already recorded (N41, September) and read the same. Three things are
added to existing claims, and no new number is needed:

- **The two games' counters are separate.** N41 inferred it from the
  names; tonight each Path of Exile 1 counter started at zero while the
  Path of Exile 2 one was still counting.
- **How GGG counts a hit (N62)** explains all 383 stash and character
  reports. The rival "rounded up" reading fails again. Tonight cannot
  tell it from a sliding window, because the limiter waits the full time.
- All eight limits read as recorded: nothing moved with GGG's change of
  December 18.

Counts: `python3 -I tools/bucket-probe.py read <the journal>`, and
`journal.py` beside this note for the sends, gaps and waits; the journal is `runs/overnight-2026-12-22/download/sends.jsonl`.

## 4. Your decisions, in order

1. **When do you cut `alpha.2`, and who hears of it?** Today a new
   player must type settings into a terminal to see a first item.
   - *Cut this week, tell nobody (recommended).* After #639 and the
     pre-release mark. It tests signing, the drafting step and three
     systems' keyrings, and gives `alpha.1`'s users the window. The few
     who find it read honest notes. Announce when the player study's
     steps 1 to 4 are in. Cost: two releases' worth of your first starts.
   - *Wait for those steps, then cut and announce.* One release, a good
     first impression. Cost: they need your rulings and four builds, and
     the release machinery stays untried meanwhile.
   - *Cut and announce now,* the governance study's reasoning: outsiders
     see what nobody inside can. Cost: the first thing they will report
     is the terminal, which we know.
2. **Which first starts must you do before publishing?** #477 lists
   three systems.
   - *Windows in full, with Sign in and Update from the window, and the
     Mac's signed programs and logout (recommended).* Windows is half
     the downloads and has the least real use; tonight did most of
     Linux, though with a build of the tree and not the archive.
   - *All three.* Safest; one more sitting for a logout.
   - *The Mac alone,* as only its programs change after the smoke.
     Leaves the window's sign-in on Windows to a stranger.

## 5. Not checked

- The window in a real browser from the release archive: I saw it serve
  its address, not its page. The study's walk used a build of the tree.
- A double-click. The code asks Windows for no hidden console, so I
  expect a black window beside the app; nobody has recorded one.
- That the draft step works. I read it, and `gh`'s help.
- The notes' cures for #588 and #621: read, not tried.
- The documents check passes on this branch; no gate ran.
