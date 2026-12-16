# frontends-479-search — A search answer's requests name the account they were answered for

## Goal

Every request and command a search answer hands on names its account
by the index's selector, so with two accounts of one name in one world
each runs as printed for its account, at the CLI and through the MCP.
Whether a request belongs to the selected account is judged at the door
by the index; today the search judges it by the name a facts file
holds, and so refuses a renamed account. This is #479's second step and
closes it.

## Inputs

- #479's last comment (check its facts against the tree); the first
  step's brief `roadmap/briefs/frontends-479.md`, its review
  `roadmap/reviews/frontends-479-brief-6aa7ffab2.md` (findings 2, 3 and
  7 are this step's) and its close, `git show -s 2bd931e3e`.
- C46 (no frontend picks an account itself), C47 (malformed input is a
  structured error with a stable kind), C122 (a behaviour is pinned
  once, at the lowest crate), C153 (a finding joins a surface that
  exists), C154 (a test is retired by a commit naming its holder).
- `decisions/frontends.md`, "Not doing", on `acq web`'s pages: a fault
  in what a page does today is fixed, and nothing is added.
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`,
  and the same for `Gate (Windows)`.

## Decisions

1. **The request carries the naming.** A door sets
   `request.scope.account` to the selector before it asks, the corpus
   load included: a realm-needed offer is made there, and `asked_by`
   keeps an account the request names. `prepare` keeps the asking
   request's account and falls back to the facts' name, else the id,
   only where it names none. *Why:* `answer` takes the corpus and the
   request alone, and a holder shares one corpus. The tests that assert
   the filled-in account stand.
2. **A printer takes its door's selector.** `TabsPointer.account` and
   `Answer::account_named` leave the search crate; the tabs pointer
   gives the realm and the league. Each printer that spelled an account
   from the answer takes the selector decision 3's function returned:
   the tabs command, the `show` command, a row's `price show` line, and
   the page's `Way::Tabs` in place of `Selector::typed`. The compiler
   lists the sites. A route and `next` are whole requests and keep
   decision 1's rule. Ruled out: a field of the answer that does not
   serialize, which gives the text a word the JSON lacks (C53, text is
   a function of the JSON; `tabs_pointer`'s doc says so of itself); and
   a new key in the answer's JSON, which moves every search golden for
   a word the door already has. A printer with no door's selector in
   reach is reported, and no carrier is invented.
3. **One door function, in the verbs crate** (C46): a method of
   `Account` in `frontend.rs` that takes the request and reads the
   index as it stands.
   - Where the request names an account, `Index::resolve` of its words
     gives this account's entry, or refuses them as `Resolve::Ambiguous`
     among entries that include it: the door's selection did the
     picking. Anything else is `SearchError::Scope` of kind
     `account_mismatch`, in today's sentence, the selected account
     said by its username. The kind is stable (C47), and an agent at
     the CLI can meet it.
   - It then sets the request's account to `Index::selector` of the
     entry `Index::by_id` finds for this account, else the selector the
     account holds, and returns that selector.
   - Entries are compared as `Index::selector` compares them; no
     comparison of the resolver's is repeated.
4. **The doors** call it after the account is resolved and before the
   corpus is loaded: each ask of `acq search` (the first command below),
   the MCP's `search`, and `acq web` in `Web::corpus`, where its asking
   paths meet. `--print-request` prints what the function set and stops
   reading the corpus's name. The MCP selects by the request's account
   alone, so there the function only names. A page must call it: once
   the search no longer checks, it would answer a token bound to
   another account.
5. **A long-lived surface.** The function reads the index at each ask,
   one small file on a path that already opens the account's files, so
   a page's requests are named as the index stands and the page gains
   no mechanism of its own. What a surface made from the selector it
   resolved at its start stands (the desktop window's empty-store
   sentence, a page's refusal words): no index read is on those paths,
   and such a command gone stale after a later login is refused naming
   each account by its own words.
6. **The search's check is retired.** `account_is` and its refusal
   leave `prepare`, and the docs that say the search refuses another
   account's request say the door judges it. The commit carries a
   `retired X; held by Y` line (C154) for the `account_mismatch`
   assertion, held by the verbs' test, and one for the tabs pointer's
   account in the search's tests, held by the CLI's test.
7. **Commits:** the function with its test; then the search's change,
   every door's call and the retirement together, so no commit's tree
   answers a request bound to another account.

## Find first

- The sites that ask the search, for each door's call:
  `git grep -nE '\banswer\(&|\.corpus\(|\.answer\(&|from_token\(' -- ':(glob)crates/*/src/**/*.rs' ':!crates/acquisition-search' ':!crates/acquisition-daemon'`
- The readers of the name the search fills in, and of the two names
  that leave:
  `git grep -nE 'account_named|tabs_pointer|TabsPointer|pointer\.account|account_is\(|\.account_name' -- crates/acquisition-search crates/acquisition-cli`
- The search tests on the account, the retiring assertion among them:
  `git grep -nE '"account"|account_mismatch' -- crates/acquisition-search/tests`
- The docs to reword:
  `git grep -nE 'bound to another|receiver (whose|holding)|another realm or account' -- crates`
- The worlds with two accounts of one name:
  `git grep -nE 'fn seed_twin|fn seed_two\(|"u-twin", false' -- crates`
- The tests that run a printed command, to join (C153):
  `git grep -n 'runs_as_printed' -- crates`

## Done when

- `crates/acquisition-search/tests/answer.rs` asserts that a request
  naming an account keeps that word in a route, `next`, a continuation's
  start and a realm-needed offer.
- `git grep -nE 'account_named|account_is\(' -- crates/acquisition-search/src`
  prints nothing,
  `awk '/^pub struct TabsPointer/,/^}/' crates/acquisition-search/src/answer.rs`
  prints no `account`, and a commit message carries decision 6's lines.
- A verbs test, one table, holds decision 3: no account named, this
  account's name, its id, a name it shares with another, the other's
  id, and words no entry matches. After each case accepted, the
  request's account resolves to this account alone.
- A CLI test in a world of two accounts of one name runs as printed,
  for one of them, a route, `next`, a realm-needed offer, the tabs
  command, the `show` command, a row's `price show` line and
  `--print-request`'s request fed to `--request`, and checks whose
  account answered: its id in `--json`, or a row only it holds.
- The CLI pins that `--account` beside a request naming the other
  account exits 1 with kind `account_mismatch`, and that a request
  printed for an account the index and the facts name differently is
  answered.
- An MCP test, in one process: a search while the name picks one
  account, a second planted under that name, a search by the first's
  id. Each route and `next` of the second answer names the id and, sent
  back as printed, answers as that account.
- A web test: a `next` naming another account is refused as
  `account_mismatch`.
- A golden moves only in the word an account is named by, and the
  commit names each.
- `git diff --stat <base>.. -- crates/acquisition-protocol crates/acquisition-daemon CLI-REFERENCE.md MCP-REFERENCE.md`
  is empty.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- A protocol change, a new MCP parameter, a change to a published tool
  schema or to the answer's JSON keys: stop and say so if one is needed.
- `--rebind`, which stays not built; `show.rs`'s `not_shown`, which
  names the id and so picks one account; saved searches, which store no
  account; anything else on a page or in the desktop window.

## Rules

`TEMPLATE.md`, and:
- The builder is Opus.
- Before the gate, run
  `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets`
  with two seeds, and name both in the report.
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit and leave `roadmap/README.md`
  alone: the close is the launching session's.

## Report

`TEMPLATE.md`.
