# pacing-2 — A model of GGG's rate limiting, written from the claims alone

The second step of #594, and a blind one: its worth is that its
author has not read the limiter. The owner's word is in
`pacing-1.md`.

## Goal

`crates/acquisition-pacing/tests/model/` holds a small deterministic
model of the server side of GGG's rate limiting: given a world and a
request arriving at an instant, it answers with a status and the
headers GGG would send, and it can say what it would have refused.
Every rule in it cites the numbered claim it comes from. pacing-3's
simulation judges the limiter against it, so a belief the limiter and
its tests share cannot hide there.

## What you read, and what you do not

Read: this brief, `roadmap/briefs/TEMPLATE.md`, `AGENTS.md`,
`docs/design/network-ground-truth.md` (and the trade appendix beside
it only if a claim sends you there), and
`crates/acquisition-pacing/Cargo.toml`.

Read nothing else under `crates/`, and nothing under `audits/`,
`tools/`, `decisions/network.md`, `roadmap/` or the git history of
those paths. They hold the limiter, an earlier model, a mock and the
rulings that state the limiter's reading. If you find you need one
of them, stop and say what for. Your report lists every file you
opened.

## Inputs

- The claims: `grep -n '^\*\*N[0-9]' docs/design/network-ground-truth.md`
  lists them. Which ones say how the server counts, reports, restricts
  and names its policies is your reading; this brief names none.
- C122 (one test binary a crate): the model is a module of the
  crate's one integration-test binary, `tests/main.rs`, which you
  create if it is not there. C15 (no runtime). C47 does not bind
  test code.
- No CI input: the step adds test code that nothing else calls yet.

## Decisions

1. **No clock, no randomness, no I/O.** Time is a whole number of
   milliseconds the caller passes. Whatever the claims leave to chance
   (where a bucket starts, say) is a field of the world.
2. **The state is a value.** `Server` is `Clone + Eq + Hash`, with
   ordered maps, so a search can keep visited states.
3. **It speaks in header strings**, in GGG's spelling and letter
   case, built from your reading of the grammar and from no parser.
4. **The interface is fixed here**, so the driver can be written
   beside you. Names may change where the claims' words are better;
   the report says which.

```rust
pub type Ms = i64;
pub enum Method { Head, Get, Post }
pub struct Request<'a> { pub method: Method, pub route: &'a str,
                         pub account: Option<&'a str>, pub at: Ms }
pub struct Answer { pub status: u16, pub headers: Vec<(String, String)> }

impl Server {
    pub fn new(world: World) -> Server;
    /// The request arrives at `req.at`, never earlier than the last.
    pub fn request(&mut self, req: Request) -> Answer;
    /// Would a counted request on this route arriving at `at` be
    /// refused? Asks; changes nothing.
    pub fn would_refuse(&self, route: &str, account: Option<&str>, at: Ms) -> bool;
    /// The counters a request on this route counts against.
    pub fn counters(&self, route: &str, account: Option<&str>) -> Vec<CounterId>;
    /// A hit by someone else on the same account or address.
    pub fn foreign_hit(&mut self, counter: &CounterId, at: Ms);
    /// The server changes a policy's rules, or moves a route to
    /// another policy, between two requests.
    pub fn reshape(&mut self, policy: &str, rules: Vec<Rule>, at: Ms);
    pub fn remap(&mut self, route: &str, policy: &str, at: Ms);
}
```

   `World`, `Rule` and `CounterId` are yours: a world names its
   policies, their rules and windows, which route is under which
   policy, and each knob your reading needs, each knob citing its
   claim and defaulting to what the claim observed.
5. **A claim you cannot model, or that two readings fit, is listed**
   in the module's doc with both readings, and the model takes the
   one that refuses more.
6. **Its own tests use the document's recorded examples**: where a
   claim quotes headers GGG sent, a test feeds the model the requests
   that claim describes and compares the strings.

## Find first

- `grep -n '^\*\*N[0-9]' docs/design/network-ground-truth.md`: the
  claims, to choose from.
- `grep -n -i -E 'x-rate-limit|retry-after' docs/design/network-ground-truth.md`:
  the recorded header examples for decision 6.

## Done when

- The commit touches only `crates/acquisition-pacing/tests/` and,
  where a build needs it, `crates/acquisition-pacing/Cargo.toml`'s
  `[[test]]` entry.
- Each public function and each rule inside `request` cites a claim
  by number in a comment, and the module doc lists the claims used
  and decision 5's list.
- `git grep -n -E 'acquisition_pacing|use crate::' -- crates/acquisition-pacing/tests/model`
  shows no use of the crate under test.
- `cargo nextest run -p acquisition-pacing` passes, and the model's
  tests run in under a second (the message gives the time).
- The gate is green on the step's tree.

## Not in scope

- A driver, a generator, a checker or any call into the limiter:
  pacing-3.
- Cloudflare's answers and anything about who a block stops.
- Matching the mock or the limiter. A difference from either is a
  finding for pacing-3, never a reason to change the model.

## Rules

`TEMPLATE.md`, but for its "read the rulings the file cites" rule,
which "What you read" replaces. This machine runs as root: the gate
is run through the wrapper the launch names.

## Report

`TEMPLATE.md`, and the list of files opened.
