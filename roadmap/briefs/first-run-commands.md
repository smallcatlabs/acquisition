# first-run-commands — keep a league whole, and refresh it to the end

## Goal
Two commands exist that a click in the window will be: `acq policy keep`
adds a league, all of it, to the sync policy, and `acq refresh --apply
--to-end` downloads until nothing is left to send. The window's step
(`first-run.md`) is built on them. Nothing in the window changes here.

## Inputs
- #658: the shape, and the owner's "simplest thing that works", with few
  details held in tests or rulings.
- The ruling commit 602c7bb81: C232 (a click is a command) names both.
- `proto/first-run` is evidence of the shape and a place to read how a
  thing was done, never accepted code: what is built is the properties
  below, and each one the prototype breaks is marked. Read its verbs
  `first.rs` and `refresh.rs` and the CLI's `plan_cmd.rs`, and
  `git log proto/first-run..main -- <path>` for what moved since.
- On `main`: `Account::set_policy` (`frontend.rs`), the policy's one
  writer; `put_sync_policy_over` (`acquisition-plan`), which replaces a
  named realm whole; `Opened::applying` and `Round` (`refresh.rs`);
  `onward.rs` and `receipt.rs`, where offers are made.
- Rulings to hold: C46 (shared semantics in Rust), C35 and C52 (intent
  under compare-and-swap, no blind replace), C38 and C111 (an apply sends
  a subset of its plan, each request once), C44 (a policy edited since
  refuses the plan), C27 (a client that goes leaves its jobs running),
  C238 (a next step has one home, and an offer runs as printed), C149
  (one JSON object, its lists counted), C116 (no id in user-facing text),
  C122 (pin once, at the lowest crate), C153 (a finding joins an existing
  surface).
- CI at the brief: for 189ec9e9d, the last push, Gate (Linux)
  51373664469 success and Gate (Windows) 51373664122 in progress;
  Breakers 51299178321 success. None is red.

## Decisions
**`acq policy keep --realm R --league L [--if-revision N]`**
- It keeps everything: every tab where `Family::Stashes.accepts` the
  realm, every character, fetched again past one day. Both places are
  required: a league being added is held nowhere to be settled from.
- **It writes only over the revision it read.** The realm is written
  whole, so the value is built from one read and put at that read's
  revision; an `--if-revision` that is not that revision is refused
  before any write. The prototype puts a value built from revision 4 over
  a 5 it never read, and loses the league 5 added.
- **A league already named stands as it is.** No write; the answer says
  so, with the row that stands, and is a success. An entry narrower than
  all is somebody's choice.
- **A keep refused for its revision offers the keep again**, at the
  revision that stands, never a `policy set`. The prototype lets
  `set_policy` offer the value it was handed, whose realm is the older
  one. Over a policy this build cannot read, a keep writes nothing and
  offers no whole write.

**`acq refresh --apply --to-end`**
- It plans again as each apply lands and sends each request once in its
  run, so it ends however short the policy's age is.
- **Only what the run submitted counts as sent by it.** A request another
  job holds is not the run's. The prototype counts the whole plan.
- It stops where a plan holds nothing unsent, or at the first apply that
  submits nothing (another job holds its requests) or does not succeed.
- It refuses a plan file, a selection and `--max-requests`.
- `--json` is one object: each apply's document in `rounds`, a count of
  them beside it, the realm and the league. Only the last offers what is
  left. The exit is the last's.
- **What is sent and what is left is one rule in the verbs, with two
  callers**: the CLI, which waits, and `Round`, which is read. `Round`'s
  form lands here, unused by the window until its step, so that one step
  holds the rule and its tests. It advances only where it was begun to go
  to the end; a round found, or one round alone, never does. The reading
  that finds a success submits the next round on the connection it read
  on. Stop, by the job of any of its rounds, ends the whole refresh.

**The MCP gets neither.** `set_sync_policy` calls the same writer and
names the revision. The MCP has no bare apply, only `refresh_plan` then
`apply_plan`, whose review between rounds `--to-end` would remove.

**No change to the protocol crate.** If one proves needed, stop: it is
the owner's to answer.

## Find first
- `git grep -n 'PolicySet' -- crates`: the variants, the matches that
  need an arm for a keep's offer, and the constructors that need none.
  Class each.
- `git grep -nE '\.round\(|apply_to_land' -- 'crates/*/src/*'`: the
  callers of what grows.
- `git grep -n 'const SPELLED' -- crates`: the table that classes each
  command spelled by hand.
- `git grep -n 'async fn a_stopped_round' -- crates`: the Stop test to
  extend.

## Done when
- Verbs tests hold of a keep: the realm's other leagues and a league
  already named stay as they stood; poe2 keeps no tabs; a revision other
  than the one read is refused and writes nothing; the refusal's offer
  runs and loses nothing.
- One verbs test holds of a run: over a mock league whose first round
  reveals more to send (a map or unique tab's pages), under a
  `max_age_seconds` of 0, it goes on, it ends, and the send journal shows
  each of its GETs once.
- A verbs test holds that only what was submitted counts: with the daemon
  at its send ceiling and another job holding one request of the plan,
  the run submits the rest, and the rule still says one is unsent. The
  held job failing before the next plan is not staged: it needs a second
  daemon.
- The existing Stop test also stops a later round by an earlier round's
  job.
- The CLI's tests hold only parsing and its refusals, the JSON's shape
  with the count against the array's length, and the exit.
- `CLI-REFERENCE.md` is regenerated, the README's tour has a line for
  each command, and the module docs of the files changed say what is
  built.
- C232's look-up sentence no longer calls the two commands unbuilt. Its
  other words, and C168's and C233's, stay marked for the window's step.
- `git diff 602c7bb81 -- crates/acquisition-protocol` is empty.
- The gate is green on the step's tree.

## Not in scope
- The window, its Update, and the README's "The window": `first-run.md`.
- #658 stays open and on the road; the window's step closes it.
- A choice of kinds (#635).

## Rules
`TEMPLATE.md`.

## Report
`TEMPLATE.md`, and what of the prototype was not taken, with the reason.
