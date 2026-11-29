# desktop-window-g2 — Plumbing moved, not changed

## Goal
Three things the desktop window will need stand where a second
frontend can reach them, and nothing a user or an agent meets has
changed: the loopback listener's guard in a crate of its own (C207,
one guard), the browser-driven check's client in the shared test
harness, and a read-only door for the facts and the intent in the
verbs. It is step G2 of `roadmap/briefs/desktop-window-design.md`
(D10, D11), issue #400. No window is in it.

## Inputs
- C207 (one guard, ruled in #399), C138 (the loopback listener: bind,
  token, Host and Origin, no CORS, POST for writes), C139 (`acq web`
  in the CLI crate), C187 (the browser-driven check), C1 (the
  workspace's edges), C122 (a behaviour pinned once, one shared
  harness), C124 (a reading tool opens the store read-only), C84 (the
  artifact mismatch: a test build's features are the build's), C154
  (the retirement rule), C172 (the models' work: Sonnet may build a
  step that moves code under tests that hold it).
- `crates/acquisition-cli/src/web/mod.rs`, its module doc and the
  functions "Find first" names: what moves. `tools/arch-check.sh`,
  its header and check 5: how an edge is refused, and how a breaker
  case stages one (`tools/arch-check-breakers.sh`).
- CI on `main`: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`
  and the same for `Gate (Windows)`: at `5fe10558`, runs 46210584850
  and 46210584866, both success. A red run since is reported first.

## Decisions
1. **The crate is `acquisition-loopback`, a library.** It links no
   workspace crate, and only `acquisition-cli` links it until the
   window's crate exists. It holds what C138 states and nothing of a
   page: the bind on 127.0.0.1, the token's minting, the guard with
   every header it sets, the content policy, the plain refusals, and
   the browser opener. Every route, page, asset and form of `acq web`
   stays in the CLI crate, and `acq auth` calls the opener where it
   now lives. The crate's API is the builder's; it takes the token and
   the listener's own host and origin as values, never `acq web`'s
   state.
2. **The edges are refused, not held.** `tools/arch-check.sh` gains:
   the crate links no workspace crate; no package but
   `acquisition-cli` links it; the daemon's and the search's lists
   name it. Each new refusal has a breaker case in the commit that
   adds it.
3. **C138's property is pinned in the crate** (C122, the lowest crate
   that holds it): an integration test over a listener serving one
   route of its own, no page of `acq web`. It holds that a wrong
   Host, a wrong Origin and a path without the token are refused, and
   that an answer carries the policy and no CORS header.
   `c138_the_listener_answers_its_own_pages_alone` stays, for what the
   adapter adds. Nothing is retired unless a line of it now only
   repeats the crate's test, and then by C154's line.
4. **The browser client moves to the shared harness** as one file
   under `crates/acquisition-client/tests/harness/`, included by
   `#[path]` as `seeded.rs` is: the debugging-protocol client, a page
   opened, blanked and navigated, and the browser's discovery and
   start. What speaks of `acq web`'s forms stays in the CLI's tests.
   No crate is added (C187), and no test's body changes but its
   imports.
5. **The read-only door.** `Account` gains one opener that gives the
   facts and the intent, both opened read-only (`Store::open_read_only`,
   `Annotations::open_read_only_for`), with a `Fault` for a failure as
   `Account::open` gives. Its test holds three things: reads through
   it leave each database file byte for byte as it was and make none
   (SQLite's `-wal` and `-shm` beside a file it reads are allowed, as
   the store's opener says); a write through either handle is
   refused; a missing file is refused, never made or migrated.
   `facts_read` stays for its callers.
6. **The registry, in the first commit that makes each true.**
   - C1, in `AGENTS.md`: "a frontend links those and the verbs crate
     as it needs them" becomes "a frontend links those, the verbs
     crate and, to serve a page, the listener's crate as it needs
     them".
   - C139's headline: "The web UI is `acq web`, a verb of the CLI
     crate: its routes, pages and assets live in `acquisition-cli`,
     and `web` is a written channel (C65, provenance)." Its ruling
     gains: "Its listener is the listener crate's (C207, one guard)."
   - C187: "through a client the cli crate's tests hold" becomes
     "through a client the shared test harness holds".
   - C207 loses `Unbuilt: #400.`, and its *Pinned:* and C138's name
     the crate's test.
   A row of `decisions/shape-baseline.tsv` an entry now meets is
   removed (`python3 -I tools/bothy.py check` says so).
7. **Feature pins.** The crate's dependencies are ones the CLI
   already declares, at the same features. If the gate's `features`
   stage finds a test build compiling a package otherwise, the pin
   goes in the one block it names, never in the new crate.

## Find first
- `git grep -n 'fn guard(\|fn mint\|fn refused\|fn no_such_page\|const POLICY:\|open_browser' -- crates/acquisition-cli/src/web/mod.rs crates/acquisition-cli/src/auth_cmd.rs`:
  what moves and who calls it.
- `git grep -n 'c138_\|c16_' -- crates/acquisition-cli/tests`: the
  tests that hold the listener and must pass unchanged.
- `git grep -n '^struct Cdp\|^struct Page\|^impl Cdp\|^impl Page' -- crates/acquisition-cli/tests/browser.rs`
  and `git grep -n 'pub fn known_browsers\|pub fn locate_browser\|pub fn start_browser\|pub struct Browser' -- crates`:
  the client and the discovery.
- `git grep -n '#\[path' -- crates/*/tests crates/*/examples`: how a
  harness file is shared.
- `git grep -n 'open_read_only\|pub fn facts_read\|pub fn open(' -- crates/acquisition-verbs crates/acquisition-store/src`:
  the openers.
- `grep -n 'forbid \|only_self \|allow \|no_member ' tools/arch-check.sh`:
  the edge rules to copy, the transport crate's among them.
- `git grep -n 'acquisition-cli\b' -- Cargo.toml tools .github about.toml deny.toml`:
  where a new member may need naming.

## Done when
- `git grep -n 'fn guard(\|fn mint(\|const POLICY:' -- crates/acquisition-cli/src crates/acquisition-loopback`
  names files of `crates/acquisition-loopback` alone.
- Decision 3's test passes, and its name is in C207's *Pinned:*.
- `git diff --stat <base> -- crates/acquisition-cli/tests/goldens crates/acquisition-mcp/tests/goldens CLI-REFERENCE.md MCP-REFERENCE.md`
  is empty, `<base>` the commit before the step's first.
- No assertion of an existing test changed; the commit message of
  each move says which test bodies it touched and that only imports
  and paths moved.
- `tools/arch-check-breakers.sh` exits 0 with decision 2's cases in
  it.
- `git grep -n 'struct Cdp\|fn known_browsers\|fn start_browser' -- crates`
  names one file under `crates/acquisition-client/tests/harness/`
  alone, and the CLI's tests reach it through their harness.
- Decision 5's test passes, its three parts each an assertion.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- The window's crate, its routes, an app-window opener or a Windows
  opener: W2's.
- Any change to what `acq web` serves, its routes, markup, scripts or
  goldens.
- A change to the guard's behaviour, however small; a fault found in
  it is filed.
- The seeded world, `web.rs`'s own seed, or any test's assertions.
- How the store opens or lays out its files, and the facts door
  (#212).

## Rules
`TEMPLATE.md`. A choice of shape with two defensible answers goes to
the launching session as one question, and the rest carries on. The
build is reviewed cold once it is committed (C175: it changes a tool
and the shared harness). After the last push, read both CI gates on
`main`; the report gives each run's id, head and conclusion.

## Report
`TEMPLATE.md`.
