# An outsider's reading of the product (2026-12-22)

Evidence is from the worktree at `22e44c8d4`, the public release pages,
and the issues file. I did not run the tool. I read no rule, process or
audit text for this, though my harness had loaded `AGENTS.md` before I
began, and issue bodies quote rulings. "The C++ app" is
`acquisition-qt`, by the same owner.

## 1. Summary

1. **Users have one release, and the README describes another.** The
   only download is `v1.0.0-alpha.1` (published 2026-10-22). The README
   gives a section to a desktop window and a tour line to `acq web`;
   neither is in the archive, and the README says so once.
2. **No build gives a player their first item without a terminal.**
   In the released build I expect most to stop at install. In the unreleased window
   they stop after Sign in, at a paragraph naming a terminal command
   whose answer leads to a line of JSON. The owner stopped there too on
   2026-12-22: "I actually wasn't able to figure out if I needed to run
   a command line" (#302).
3. **An agent can go from an empty store to priced items** once a person has
   installed the tool and logged in. Answers are whole documents, refusals carry a next
   request, writes return an undo. This is the best part of the product.
4. **About 4,000 commits since the pre-release have reached no user.**
   On `main` they built the window, `acq web` (about 250 commits, to be
   removed, never released), saved searches, backup, `diagnose` and
   sharper search. 46 of today's 57 CLI reference headings were already
   there. 62% of those commits touch no crate.
5. **No technical blocker holds the second release on the record.** #477
   says the cut is the owner's "feel call" and no other issue holds the
   tag. A list of release steps remains, two not started.
6. **The same owner ships the C++ app to players, in plain words.** Ten
   full releases and five betas since 2026-08-16, with notes such as
   "Refresh any tab that looks empty." The voice exists; this product
   does not use it.
7. **I found no player in the record.** All 604 issues were opened from
   the owner's account. The one comment from anyone else offers a tool
   for comparing MCP schemas. `trigger:user`, the label
   the public bug form applies, is on 85 issues; none was opened by an
   outside user.
8. **What it cared about:** never upsetting GGG, never overstating,
   never losing a write, serving a program. **What it shows little sign
   of:** the first ten minutes, a picture, a guide, a player's words.

## 2. Findings

### Q1. A player, from install to first value

With the released build (README "Install", "Log in", "Before the first
command"; the golden `journey/a_first_session.txt` shows a session on
today's build):

| Step | What is asked | Can a non-terminal player do it? |
| --- | --- | --- |
| Get it | choose one of five archives, `curl` or PowerShell, compare a checksum, unpack, edit `PATH` | **most stop here**; no installer; Windows unsigned, macOS not notarized |
| Log in | `acq auth`, then GGG's page | yes, once a terminal is open |
| Say what to fetch | `acq policy set '{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all",…}}}}}'` | **no** |
| Fetch | plan, apply, plan, apply, apply | only by obeying the printed `next:` line |
| Wait | "a first sync of a few hundred tabs takes most of an hour" | said honestly, and early |
| First value | `acq search 'class=Rings rarity=rare'` | only after learning a query language |

In the golden, six commands stand between login and the first search.

With the window built from `main`: Sign in is a button and opens the
browser. Then, with nothing fetched, the window says
(`crates/acquisition-verbs/src/frontend.rs`, `no_league_held`):

> This store holds no league of items for Newcomer#1. The account's sync
> policy names the leagues to keep, and a refresh of a league it names
> fetches that league's items (`acq refresh --help` says how). The first
> step: a person shows the account's sync policy from a terminal: …

That command answers with a second command, which writes the JSON. In
the C++ guide the same journey is: Authenticate, pick a league, Login.

**A shorter road exists and the message does not name it.** By its
help, `acq refresh --all --league Standard` needs no policy and no
JSON. By the planner's comments (`crates/acquisition-plan/src/lib.rs`,
`select_tabs`) an unlisted league takes two runs. I infer it from text.

After the first fetch the window looks useful to a player: the trade
site's filter names, searches in tabs, By Tab and By Item, a card with
art, a list that updates itself. #424 says the card still shows no
sockets, links or influence, "what a player reads first".

### Q2. An agent, from install to first value

1. Paste six lines of JSON into the host's configuration. A person still
   does the download and the login.
2. The first turn is about 45 KB over MCP, 15 KB at the CLI (golden
   `counted_tasks.txt`, task 0). The language in full is over 150 KB; an
   index and patterns cut that down.
3. `set_sync_policy`, `refresh_plan`, `apply_plan`, `job_status`, then
   `search`, `price_set`, `shop_render`.
4. The mock (`ACQ_PROVIDER=mock`) lets a developer try all of it with no
   account. That is generous and rare.

Friction visible in the text: tool descriptions are packed clauses
("Refused offline if the stored policy revision moved since the plan");
tabs and prices go by opaque id; `leagues` requires an argument whose
only legal value is `true` (#390). An agent copes with all of it.

What it still cannot do: say what an item is worth, post a shop, or
choose tabs by type or name in the policy (#635, the owner's own request
of 2026-12-22: 300 and more ids for his Standard).

### Q3. When each capability arrived

From `arrivals.sh` (first commit holding each reference heading),
`HISTORY.md` and commit subjects. The references begin 2026-10-12, so
earlier dates rest on subjects. Dates are commits on `main`, not
availability to a user.

| Date | A user could name |
| --- | --- |
| 08-16 to 08-21 | a daemon and CLI; real GGG mode; stash tabs, refresh, cancel |
| 08-30 | several accounts; the first MCP server |
| 09-01 to 09-03 | plan offline, then apply |
| 09-06, 09-07 | price status, list, show, set, clear; forum shop pages |
| 09-12 | Linux keyring |
| 09-20, 09-21 | `acq search`, `acq show`; counts and sums |
| 10-10 | search, describe and show over MCP |
| 10-14, 10-15 | Windows; the three-platform slice closes |
| 10-16 | a trade site search URL run on your own stash |
| 10-18 | pricing and shop over MCP |
| **10-22** | **`v1.0.0-alpha.1` published** |
| 10-25 | `acq web` (ruled 12-15 to be removed) |
| 10-27 | `acq diagnose` |
| 10-31 | commands printed for the shell you declare |
| 11-04 | stored league list with start dates |
| 11-07 | saved searches, all frontends but the window |
| 11-11 | chosen values shown on result rows |
| 11-27, 11-28 | backup and restore; search within named tabs |
| 11-29 to 12-01 | the desktop window, stat finder, search tabs, card |
| 12-07 | weighted sums as a sort or column |
| 12-15 | a million items: slowest search 910 ms to 68 (`HISTORY.md`) |
| 12-16 | the window's Update button and Stop |
| 12-21, 12-22 | the list redraws itself; Sign in; policy said in words; a bare command takes the policy's league |

### Q4. The pre-release, and the two months since

**At the pre-release** a user had login, planned refresh, offline
search, trade site URLs, hand prices, shop pages, 25 MCP tools and five
platform archives. That is most of today's verbs.

**Since then, for someone who only downloads: nothing.** There has been
no second release (`gh release list`). On `main`: the rows above from
10-25 on, and 31 MCP tools for 25.

**Why, from what I can see.** #477 records the owner on 2026-12-12:
"alpha.2 has no real trigger. at this point, i think i will make a cut
feel call at some point soon." Earlier issues show things placed before
alpha.2 one after another (#256, #222, #447, #316, #309), each
reasonable: with no users a shape can change freely, "and after a
release it is a compatibility question" (#293). I infer a loop: having
no users makes delay cheap, and delay keeps there being no users.

An unsigned rehearsal passed on 2026-12-22 on all five archives. #477
still lists a store-upgrade test and a bounded live refresh, neither
started, then the tag, signing and first starts.

**The cost of waiting is real.** The README on `main` now misleads a
downloader, and #477 says an alpha.1 login is disregarded on upgrade,
with no way back, and "The README says neither."

### Q5. Against the C++ app

Its state is taken from its guide at `db07b63de` (2026-08-28) and its
release notes of 2026-12-22 and 23.

**Its users can, and this cannot yet:**

- install from a setup package, and be told of an update;
- log in, pick a league and see items without a terminal;
- set a price in the window, on one item or several;
- post and update forum shops, by hand or automatically (declined here
  on purpose);
- refresh ticked tabs, or on a timer, from the window;
- see currency totals with their own ratios, and export wealth over time
  as CSV (here `--count base --sum stack` gives counts);
- copy an item for Path of Building, or upload its picture;
- read a user guide of eight short pages, and find the
  author on Discord.

**This can, and I find no sign that one can:**

- be driven by an agent or a script, with every answer as JSON;
- run a trade site search URL against your own stash;
- show what a refresh will cost before it is sent, and cap it;
- search every league at once, with counts, sums and weighted sorts;
- show removed items and what changed between fetches;
- save searches outside the window and run them from any account;
- say what it does not know: tabs never fetched, clauses not run.

Both now cover PoE2 characters and no PoE2 stash. The README's "Path of
Exile 2 follows at its launch" reads as stale: the C++ notes already
speak of PoE2 1.0.0.

### Q6. Whose words are these?

**A player would understand:** "No item matches this search." "Choose a
league:" "The rate limit is the clock." "you paste them". The shop's
`Stash1 is the tab "~price 3 chaos"`. The form's labels, which are the
trade site's.

**A player would not:**

- `class=Rings  1 matched · 14 failed · 34 undecided`, a table of term
  counts under a search;
- `basis store … · snapshot 19 · facts v11 · derivation 13 · notes v2`,
  the last line of every search answer;
- "left: nothing — every covered entry is fresh";
- "wire: 2–6 sends; plus first-contact HEADs and token refresh if
  needed";
- "The login completes only once its own profile job lands the account
  uuid", the first line of help for logging in;
- `--rebind   Not built, waiting for a consumer that asks`, in help.

`words.py` counts it. "daemon" stands 64 times in the README, "league"
46, "price" 21, "stash" 11, "click" 3. The C++ README and guide say "daemon" never and "click"
13 times. `acq --help` as the reference prints it is 14 KB. The README
doubled between the release and now, from 14.9 to 30.0 KB. A count of
words shows vocabulary, not comprehension.

The words are exact and honest, and written for a reader who has all of
them in mind already. The owner said of the window that its text "is
probably only comprehensible to you and me" (#582). He also said he is
not much concerned, because text is "easy to reshape or translate
later". I disagree in part: "policy", "plan" and "place" are the
product's concepts, and the JSON step is structure, not wording.

### Q7. What the product says it cared about

- **GGG's goodwill.** Pacing, quotes and closures reach every surface.
- **Not lying.** Every total says what was never fetched; a translated
  search says PARTIAL and names each clause it did not run.
- **Not losing a write.** Revisions, undo, backup.
- **Programs as readers.** `--json` everywhere, exit codes, offers.
- **Privacy.** Local data, keyring, a `diagnose` that redacts.

Little or no sign of: onboarding, screenshots (the README has none), a
guide in a player's words, accessibility beyond labels and keys,
translation, a changelog. `HISTORY.md` is a history of work, not of what
a user gained.

### Q8. The two numbers

`git rev-list --count --since=2026-08-16 HEAD` gives **5,358**.
`git log --grep='^Step: ' --oneline | wc -l` gives **242**. Since the
pre-release tag there are 4,037 commits (3,810 by date from 10-22), so
the brief's "roughly 3,000" is low.

`effort.sh`, commits since the tag, merges out, rows overlapping:

| Commits | Touch |
| ---: | --- |
| 4,035 | anything |
| 2,493 (62%) | nothing under `crates/` |
| 1,271 (31%) | a crate, outside its test folders |
| 418 | the daemon |
| 258 (6%) | the README or either reference |
| 126 | the window's two crates |

A commit count is not effort: the commits are small, and commits outside
the crates include game-data research and records. It does show where
attention went. The window, the one surface for most players, sits in 3%
of the commits.

**What it bought me as a user:** by October, a sound engine. Since then,
on `main`, precision and a window I cannot download.

**What I would have asked for instead:** alpha.2 in November with
whatever stood; "Sign in, pick a league, Fetch" before live redraw or a
million items; one page with pictures.

**What I am glad they did:** the care with GGG's limits, which protects
my account too; answers that admit gaps; the trade URL import; undo; the
mock; keeping the C++ app alive and well.

### Q9. Who was in the room

**In the room:** an AI agent at a terminal, first. The owner, second, as
an expert in his own store with hundreds of tabs, several accounts and
three platforms. A strict reviewer, third: many sentences read as the
answer to an objection ("the one exception is a quote, which the plan
bounds on its own at 5 s and notes").

**Not in the room:** a new player; a C++ user moving over (nothing I
found carries their prices across, or says so); a PoE2 player, though
the owner puts them at about ten times PoE1's (#302); anyone who says
"buyout" or "dump tab" rather than "target" and "container".

There were stand-ins. Issue texts name blind agents sat at the tool
(`trigger:seat`, 49 issues), and #182 has the owner saying on 2026-11-07
that the pages' text "means little to a player". An agent that reads
everything patiently does not reveal what a person will not read.

## 3. What surprised me

- **A whole user interface came and went between releases.** `acq web`:
  first commit 2026-10-25, about 29,000 lines today with tests and
  goldens (`git ls-files … | xargs wc -l`), ruled out 2026-12-15. No
  download ever held it. The README still gives it a long tour line.
- **The C++ app got PoE2 support out** on 2026-12-23 (UTC), about 15
  hours after 0.18.12, while the rewrite waited for a feel call. The
  C++ repository took 1,395 commits since 2026-08-16 (GitHub's commit
  API) to this one's 5,358, and it is the one users see move.
- **The study's brief says the owner first sat at the window as a user
  on 2026-12-22.** #419 records him sitting at `acq-desktop` on
  2026-11-30. The later one may be the first from an empty computer,
  which is the sitting that found the wall, 23 days after the window
  existed.
- **Demand is tiny and unmeasured.** The alpha's archives total 29
  downloads, the owner's and CI's among them (#496 says so of 25). Zero
  stars, one discussion, his own welcome. The files of C++ v0.18.11
  alone show 80.

## 4. What my lens cannot see

- Whether the tool works as described: I ran nothing. Text and goldens
  come from the mock and from tests.
- Private contact. Players may talk to the owner on Discord; downloads
  are not people.
- Why commits outside the crates were needed, and what faults they
  prevented. A user cannot see an outage that did not happen.
- Whether the owner wants users now. The README's note says several
  months more. If the alpha is meant for him and his agents, findings 1,
  2 and 5 weigh less, and the README's length weighs more.
- My reading of "a player" is one reader's judgement, not a test.

## 5. Cases to test a proposal against

My lens may not read rules, so these are product surfaces and the
practices visible through them, not rulings.

**Should have gone, or changed, and did not**

1. *JSON as the first step.* `acq policy set '<json>'`, in the reference
   since its start (2026-10-12) and in alpha.1's README. The owner chose
   "The sync policy" as a page on 2026-11-20 (#302, still open). Would
   the proposal have moved it ahead of the window's live redraw
   (2026-12-21)?
2. *An unbuilt option in help.* `--rebind`, "Not built, waiting for a
   consumer that asks", printed since at least 2026-10-12.
3. *The README's Install section with no release behind it.* Since
   2026-12-07 (#471) it has carried a bridge sentence for an alpha.2
   with no date. Would the proposal make an unreleased claim expire?
4. *"No trigger" for a release.* #477, 2026-12-07 to today.

**Left**

1. `acq demo`, removed 2026-12-02.
2. `acq daemon reset-tripwire`, removed 2026-12-09 with the tripwire.
3. The main account (`acq accounts main`, `main_account_set`), in the
   references on 2026-11-11 only, backed out the same day (#246).
4. `acq store import`, gone after 2026-11-20.
   In all four, having no users made removal free.

**Look dead and carry weight**

1. *The mock provider.* It looks like test scaffolding. It is the only
   way to try the tool without an account, and the owner's sitting of
   2026-12-22, which found the wall, was held in it.
2. *`acq refresh --all`.* Alpha.1's help said this kind "retires once
   nothing submits it". It is now the one route I can find to a first
   fetch without JSON.
3. *The C++ app.* It looks superseded. It is where this project's users,
   feedback and plain writing are.

`acq diagnose` is a near miss: the bug form requires it, and no outside
report has used it yet.

## 6. What I would do (mine, optional)

1. Cut alpha.2 now, finishing #477's list, with notes in the voice of
   the C++ app's.
2. Make the window's empty state a league list and a Fetch button. Write
   the policy behind it and never show the word.
3. Split the README: one page for a player, one for an agent, the knobs
   elsewhere.
4. Put one PoE player who is not the owner at the window, and watch
   without helping. Do it before building the next feature.
5. Tie releases to the calendar, not to a feeling. Let a step's close
   say what a user can now do, or say "nothing".
