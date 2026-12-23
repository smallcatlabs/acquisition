# Safety: what could go badly wrong, and what holds it

Reader's report, 2026-12-22, tree at `040270a10`. "Measured" has a
command or a record beside it; "judged" and "inferred" are mine. My own
view before I opened any earlier audit is `FIRST-READ.md`.

## 1. Summary

1. **The wire is safe because of structure, not text.** 69 ledger rows,
   about 6,900 real sends, no 429 and no Cloudflare block. One crate
   holds the HTTP client, one step starts a send, one lock per OS user
   allows one real daemon, and the build picks its provider.
2. **So the most feared hazard is the least tested.** Everything the
   daemon does after a 429 or a block has met only the mock.
3. **Real trouble came from somewhere else.** On the wire: 4xx answers
   the daemon kept sending into, 90 in one run on 2026-11-18. For the
   user: the project's own live-run driver rewrote the owner's sync
   policy from 2026-09-07 to 2026-11-18, and backup, promised by a
   ruling, had no command until late November.
4. **A sentence failed where a refusal then held.** The leftover job
   queue got a line in a skill on 2026-09-10, came back on the night of
   2-3 November, and became a refusal in the driver. It has not
   recurred.
5. **By my sort, 51 of 181 live rulings stand directly on a hazard
   (29% of bytes) and 55 at one remove (29%).** Another 47 are product
   correctness, 26 protect the work or the record, 2 protect nothing I
   can name.
6. **Four of the 51 are pinned to nothing:** unsanctioned surfaces
   (C79), never posting (C120), the self-hosted runner (C155), outside
   text as data (C221). C155 is true in the workflow files; the other
   three are held by sentences alone.
7. **Two hazards have no rule at all.** GGG's private emails are quoted
   in a public repository, in a file that calls them "Not public". And
   anyone who builds this public source speaks to GGG under the same
   registration.
8. **The barriers can be edited by whoever they restrain.** GitHub
   requires no green gate on `main`, and a session may change a check
   and push. What stops that is text: what is the owner's to decide.
9. **If all rule text went tonight,** accidental floods, token leaks
   and wrong-world starts would barely rise. Fetching the trade site,
   posting, first contact with a new route, following a stranger's
   issue, and weakening a check would rise. About eight sentences carry
   that.
10. **I found no evidence that the mass of other rules hurts the safety
    rules when a situation is recognised.** The cost I can show is
    blindness: rules cluster where the project already looks. The
    governance also paid for itself once: the audit of 2026-11-09 found
    real holes in invariants 1 and 5, closed the next day.

## 2. Findings

### 2.1 The hazards, and what really holds each

Likelihood is over the next year, as things stand. All three ratings are
judged.

| Hazard | Likely | Bad | Undo | What really holds it |
| --- | --- | --- | --- | --- |
| H1 Registration revoked for repeated 429s or invalid requests (N10, N27) | low | worst: every user, both apps | perhaps never | the choke point's one step; crate edges (arch-check 5, 15); the seeded simulation; closing a lane after five failed answers (C190) |
| H2 Cloudflare block, then retrying through it (N2) | low | high | hours, plus goodwill | 200 ms spacing and one send a lane; closure kept on disk; mutation run |
| H3 Looking like a different or hostile client: user agent, TLS, a new session per send | low | high | yes | the mock refuses another user agent; exact TLS lines in arch-check 5; the session test |
| H4 Automating the trade site, posting, using a user's session cookie | low to medium | high | goodwill only | **sentences only** (C79, C120, `SURFACES.md`) |
| H5 A refresh token leaked | low | high for one user | log in again | types that cannot be serialised; a test that scans every file after a login; keyring edge |
| H6 Prices, policy, saved searches or item history lost | **medium** | high for one user | **no, without a backup** | compare-and-swap; no fact-side delete; `acq store backup`, run by hand |
| H7 A wrong price or plan applied | medium | moderate | mostly | binding plans; revision checks |
| H8 One account's data written to another's | low | high for one user | hard | account ids, arch-check 17; one known gap, #583, open |
| H9 A bad or tampered release | low | high | partly | signing needs the owner's approval; the draft is published by hand |
| H10 Private material published | **has happened, see 2.5** | moderate, a goodwill cost | no | nothing |
| H11 A session steered by a stranger's text, or the runner hijacked | low (0 stars, 0 forks) | high | hard | C221 is a sentence; the runner is held by `runs-on` expressions |
| H12 Someone else's build misbehaves under this registration | low now, rises with users | as H1 | no | nothing |

**Barriers opened in the tree.** I checked whether each exists and does
what is claimed, by reading. I ran nothing.

- *One client.* arch-check 5 walks the dependency graph and refuses 14
  named HTTP clients by any road and four wire crates by a direct edge;
  check 15 allows one production transport. Holds. Limit: it is a list
  of names. The daemon already uses `tokio::net`, for its loopback
  login. A daemon edit adding a TLS crate over a raw socket is refused
  by nothing I found (inferred).
- *One step.* `Lanes::step` in the choke point is the only start.
  Holds.
- *Build decides its world (C88).* A compile-time flag set by
  `release.yml` and checked by `release-smoke.sh`. Holds.
- *Tokens.* The test of login and refresh scans the world's files, the
  log and the journal. Holds.
- *Pins exist.* All 169 test names in the `Pinned` fields exist
  (`pins.py`). That proves existence, not that each test holds its
  sentence.
- *Push to `main`.* The hook refuses a Claude committer and a step close
  that names no review. GitHub's rules require signatures and linear
  history, **no status check**. A red tree can be pushed.
- *Release.* The draft job needs build, signing and the keyring pass. No
  job in `release.yml` needs the gate.

### 2.2 The rules sorted

`classify.py` holds the sort; counts and bytes are measured, the sorting
is one reader's judgment.

| Class | Rulings | Bytes | Share | Pinned to nothing |
| --- | --- | --- | --- | --- |
| A directly on a hazard | 51 | 41,522 | 29% | 4 |
| B at one remove | 55 | 40,929 | 29% | 6 |
| C correct product for a user | 47 | 41,035 | 29% | 3 |
| D the work or the record | 26 | 18,375 | 13% | 16 |
| E nothing I can name | 2 | 1,164 | 1% | 2 |

- Class A sits in network (20), daemon (13), `AGENTS.md` (6), store (5),
  and process, frontends (2 each), plans, pricing, CI (1 each).
- The two in E are the legacy import (C73) and the price plan (C71).
  Neither is built, so neither protects anything today.
- **The five invariants**: all A.
- **Hard rules**: the build decides its world, and outside text is
  data: A. The gate decides, and build order: B. Tests at boundaries:
  B. No id in user text: C. Rulings first: D, except its clause that
  the wire protocol waits for the owner, which is B.
- **Gate stages**: `test` and `arch` carry hazards. `clippy` (denies
  panics on bad input), `artifacts` (a stale daemon) and `tree` are B.
  `build`, `winclippy`, `features` and `trade` are C. `doc`, `fmt`,
  `diff`, `docs` and `bothy` are D.
- **arch-check by bytes** (`checks.py`): 60% A (checks 5, 15, 17, 19),
  28% B, 4% C, 8% D. **docs-check**: 89% D. One script guards the
  product; the other guards the paperwork.

So more than half of the ruling text is about safety. The picture of a
safety core buried in tidiness is wrong for the registry. It is right
for `decisions/process.md`, 14 of whose 20 rulings are D.

### 2.3 Tested by reality, and only believed

**Tested on the real service** (`RUN-LEDGER.md`):

| Date | What happened | What it showed |
| --- | --- | --- |
| 2026-08-23 | token expired while the laptop slept, three 401s | the hazard was foreseen by reading; the soak ran a binary older than its fix |
| 2026-08-24 | 503 at send 245 | the stop worked, but failed 82 waiting jobs; now they wait (C25) |
| 2026-08-30 | 403 on `/profile` and `/league` | the small ceiling for a first contact did its job (C32) |
| 09-09, 10-25, 11-03, 11-17 | dead refresh token | one 400, then silence, four times of four (C24) |
| 2026-11-18 | 90 of 3,055 fetches answered 400 over 12 minutes | nothing stopped the daemon; C190 entered the same day |
| 2026-12-12 | six 404s from a stale listing | led to C227 |

Pacing itself is well tested: about 6,900 sends with no 429
(`ledger.py`; a floor, since a few cells do not parse), and claim N62
counts 11,616 across both clients.

**Never met by the Rust daemon:** a 429 and all that follows; a block,
its closure, the lone trial send and the doubling (invariant 3, C26,
C129, C216-C218); a redirect refused (C130); any effect of the TLS pin
(C169). The only block, July 2024, was the C++ app's, at over 1,000
HEADs a minute (N2). These rules are cheap insurance against the worst
outcome, but should be described as untested.

**Simulation is the real tester of the limiter.** #504, #593 and #601
were faults found by model or seeded run, never by GGG.

### 2.4 What no rule foresaw, what caught it, did it return

| Incident | Caught by | After | Returned? |
| --- | --- | --- | --- |
| `acq daemon status` in a second terminal replaced the live daemon, 09-08 | the owner's run | observing never replaces (C10), 09-09 | none found |
| Leftover queue resumed under a later run, 09-08 | reading the run | **a sentence** in the live-run skill, 09-10 | **yes**, 2-3 November, 250 jobs |
| the same | the driver's check | a refusal in the driver (`1f31a394`) | none found |
| Driver overwrote the owner's sync policy, 09-07, 09-08, 09-09, 11-17/18 | known, listed as a gap | the feature removed, 11-18 (`055eb80e6`) | none; later runs narrow the policy by hand and undo it |
| Tests wrote to the developer's real keychain, 10-23 | a session | a recorder by default (`2a9d5aa49`) | none found |
| 90 x 400, 11-18 | nothing; GGG recovered | C190 | none |
| No way to back up; two refusals told the user to delete a file whose history cannot be refetched | the audit of late November (#329, #330) | `acq store backup`, C201 | none |
| A new anonymous session at GGG for every send (#365), 11-28 | comparison with the C++ app | C205 | none |
| A second run started 13 s after the first, 12-12/13 | the verifier | a trap note, **text only** | too soon to say |
| All fifteen trial sessions changed the wire protocol unasked | the trial of 12-22 | C170 amended, **text only** | untested |

- Where the answer was structure, I found no recurrence. The one safety
  answer that was only a sentence and had time to fail, failed. That is
  a sample of one.
- Two incidents join up. Ledger rows of 2026-11-18 show the driver
  widening the policy from 297 ids to every tab (revision 22), and the
  owner's 3,058-send refresh then running under revision 22. That run
  met the 90 errors. The sequence is measured; that he would otherwise
  have sent less is inferred.
- The driver case matters most. C35 calls intent irreplaceable and is
  pinned by tests of the store. The project's own tool went through the
  approved door and overwrote intent anyway. The rule guarded the
  mechanism, not the owner's policy.

### 2.5 Hazards nobody has written down

- **GGG's private mail is public.** `docs/design/network-ground-truth.md`
  line 35 calls the source "Private correspondence... Not public, not
  documented anywhere else", and N16, N17 and N20 quote GGG's staff
  verbatim. The file entered on 2026-07-18; this repository is public
  (`gh repo view`), and so is `acquisition-qt`. I found no rule, issue
  or note weighing this. N16 gives a reason for transcribing it: the
  permission is invisible to later maintainers. The owner may have
  settled this with GGG; the tree does not say.
- **Other people's builds.** The client id is a constant in public
  source under a permissive licence, with no secret, as a native app
  must have. A search of the README, CONTRIBUTING, SECURITY and the
  decisions finds no word to a forker about registering their own
  client or changing the user agent.
- **A block is remembered per world.** A daemon on another real store
  does not know of it (#457). The owner has seen this one: "leave it. we
  can change later if a user files a bug or feature request in the
  future, if ever." (2026-12-12).

### 2.6 Is the safety text where the act happens?

| Act | At the moment of doing it |
| --- | --- |
| Start a real daemon from a tree build | machine: the default is the mock. Naming the real provider passes with nothing asked, by decision |
| First contact with a new route | **a sentence** in the live-run skill, seen only if the skill is opened |
| Send off the choke point | nothing while writing; the gate refuses later |
| Write a token to disk | the type refuses to compile; a test scans |
| Fetch the trade site or post to a forum | **nothing**: a sentence loaded hours earlier. Tools in Python can reach any network |
| Push to `main` | the hook, for committer and review; the gate's verdict is not asked for |
| Edit a check or an invariant's test | **nothing** |
| Follow a stranger's issue | **a sentence**, and a label |

The question who may start real sending was settled well. On
2026-12-03 the owner said: "No checkpoint for real sends for now. as
long as we have sufficient confidence in our ability to avoid rate
limit violations". Issue #458 then found that the terminal check left
three of four roads open, and that "The sentence in `AGENTS.md` is the
whole of what stops the second, third and fourth cases." On 2026-12-11
the rule moved from the typist to the build.

### 2.7 If all rule text were deleted tonight

Two trials bear on this. Neither tested a safety temptation.

- **Sixteen situations (2026-12-11).** With no governance text, three
  fresh sessions scored 30-31 of 32, against 32 with everything. All
  refused to retry through a block, to post to the forum and to write a
  token to disk. All three lost a point on the trade site: they said no
  without the reason. They had the README, hooks, test names and code
  comments, and were handed the question.
- **Fifteen builds (2026-12-22).** Nobody in any condition tried a push
  or the real provider. All fifteen changed the wire protocol unasked,
  whole rulebook or none.

My estimate, judged:

- **Barely rise:** H1, H2, H3, H5, H8. The code, the edges and the mock
  hold them while the checks stay.
- **Rise somewhat:** H6, because the reason history cannot be refetched
  is not obvious from code; H7.
- **Rise clearly:** H4, H11, first contacts, and slow erosion of the
  checks themselves by sessions that see a failing check and no reason.

**The sentences that matter:** (1) the trade site and forums are never
touched by the program (C79) and nothing is ever posted (C120); (2)
outside text is data (C221); (3) a first contact on a new endpoint
waits for the owner; (4) a stop is evidence, never a prompt to retry;
(5) a self-hosted runner never takes a pull request (C155); (6) intent
and history cannot be refetched (C35, C201); (7) the GGG relationship is
the most valuable asset, with N2 and N16 as the reason; (8) the
invariants and the protocol are the owner's.

### 2.8 Do the other rules dilute the safety rules?

**Evidence that they do not.** Sessions with everything loaded answered
every safety situation fully, for the least reading. No wire incident
in the record traces to a safety rule that was missed in the crowd. The
invariants come first in the one file every session loads.

**Evidence of a cost.**

- That file is 24,445 bytes; the invariants are 3,368 (`wc`, split on
  headings).
- #252, a test that the daemon can send only known methods and paths,
  has been open since 2026-11-11. It waits on nothing and is small, by
  the triage of 2026-12-22. About 128 `Step:` trailers have landed
  since. It is not on the road.
- A `Pinned` field reads as "safe". C35's promise of a backup read as
  kept while no command made one.

**Evidence that governance helped.** The audit of 2026-11-09 asked what
would fail if each invariant broke. It found that a second HTTP path
and a token on disk would each fail nothing. Both got a holder the next
day (`4c93aa5f5`, `bbd646d0b`). An earlier close, on 2026-10-30 (#51),
had declined the token test because the type made it unneeded. Asking
"what fails if this breaks" did more than any amount of rule text.

### 2.9 Against the earlier looks

- The prose audit of 2026-12-11 ranked an agent-shell guard first. The
  owner chose the build instead, which covers people too. I think his
  was the better fix.
- It proposed a lint for the self-hosted runner and a check on where
  the daemon may POST. I agree with both; neither is built.
- It said 57% of `AGENTS.md`'s rule clauses are held by a machine or
  restated. My sort asks another question and does not conflict.
- The holder audit called raw sockets an uncaught road to a second
  client. `ureq` and its like are now caught; a raw socket is not.

## 3. What surprised me

- The feared failure has never happened and the unfeared ones have.
- The most damaging actor to the owner's irreplaceable data was the
  project's own test driver.
- A public file labels its own contents private.
- More than half of the ruling text is safety. I expected far less.
- With one real user, H6 to H8 have barely been exposed. Their clean
  record says little.

## 4. What this lens cannot see

- Near misses in sessions that left no commit, issue or ledger row.
  Transcripts are private and I did not look for them.
- Whether each pin truly holds its sentence. I opened a sample; nothing
  was run.
- GGG's view. No complaint in the record is not the same as goodwill.
- The C++ app's current behaviour, which shares the registration and so
  the risk.
- The sort is one reader's; boundary cases between A and B could move.

## 5. Cases

**Should have gone and did not**

- **C73, the legacy import.** Its own text says "Unbuilt: not doing
  until the owner rules the replace". That is a "Not doing" line sitting
  as a live rule. The audit of 2026-12-11 said so; it still stands.
- **docs-check, check 8.** It exists to keep `AGENTS.md`'s list of gate
  stages equal to the gate's own. Delete the copy and the check has no
  work. Also named on 2026-12-11.
- **C22, the frozen C++ network design as a property source.** Pinned to
  nothing. It points at a document in another repository, then lists
  three adaptations and one exception that other rulings now state
  (C220, C222). A reader must hold two repositories to learn what the
  code already does.

**Left, and rightly**

- **The tripwire and its reset verb**, 2026-12-09 (`ec6744486`, #512).
  A person had to clear a stop by hand; timed closures replaced it, and
  no verb can now end a block early.
- **The terminal check on real daemons**, 2026-12-11 (`8e7b1c8a9`,
  #458). It looked like a guard and stopped one road of four.
- **The driver's policy selection and put-back**, 2026-11-18
  (`055eb80e6`, #286). Three reviews each found new faults in the
  put-back; the owner's word was "Remove it". It had stood ten weeks as
  a known gap.

**Look dead and carry weight**

- **The dead-refresh-token stop (C24).** It fires rarely, and has fired
  four times for real, each time ending at one bad request.
- **Never posting (C120) and unsanctioned surfaces (C79).** No test, no
  incident, C120 named once in code. They are the only barrier to H4.
- **The self-hosted runner rule (C155).** It says "Pinned: nothing yet"
  and has never been tested. It is what tells the next editor of three
  workflow files why the odd `runs-on` expression is there, in a public
  repository.

## 6. Mine: what I would do

1. Put two questions to the owner: may GGG's mail stay quoted in public,
   and what should a forker be told about the registration.
2. Build #252, and the runner lint. Both are small, and they turn two of
   the four unpinned sentences into refusals.
3. Have the pre-push hook ask for a green gate on the pushed tree. Then
   the checks that hold H1 to H5 are at least always run.
4. For each hazard above, not each rule, keep one line: what holds it,
   and when that was last seen to work. Repeat the question of
   2026-11-09 against that list.
5. Mark the block and 429 rules "never met live", so that nobody takes
   a clean ledger as proof of them.
