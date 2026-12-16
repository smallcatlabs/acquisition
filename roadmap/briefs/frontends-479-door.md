# frontends-479-door — The door judges whose request it is, by the index

Issue #479, the first of its two remaining steps. Builder: Opus.

## Goal

Whether a request belongs to the selected account is judged at the
door, by the index. The search's own check, by the name a facts file
holds, is retired. A request that names a renamed account by its name
in the index is then answered, where today the search refuses it.
Nothing is named differently: `prepare` fills the account as today, and
the fault of two accounts of one name stays for `frontends-479-search`.
This step is first: a door that named requests by the index while the
search still checked by the facts' name would refuse every search on a
renamed account. It does not close #479.

## Inputs

- The facts of the search's requests:
  https://github.com/smallcatlabs/acquisition/issues/479#issuecomment-7755403168
  (check each against the tree).
- `roadmap/reviews/frontends-479-search-brief-e0c88048d.md`, the review
  of the brief this one and `frontends-479-search` replace (findings 2,
  4, 6 and 7), and this brief's own,
  `roadmap/reviews/frontends-479-door-brief-043e8183d.md`.
- C46 (no frontend picks an account itself), C47 (a refusal's kind is
  stable), C121 (an account that cannot be picked is refused in the
  protocol's words), C122 (pinned once, at the lowest crate), C154 (a
  test is retired by a commit naming its holder).
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **One function, in the verbs crate** (C46): a method of `Account` in
   `frontend.rs` that takes the request and returns `anyhow::Result`,
   as `saved::request_of` does. It loads the index once and takes the
   account's current entry by `Index::by_id` of `Account::id`.
   - A request that names no account passes.
   - One that names words passes where `Index::resolve` of them gives
     the current entry, or refuses them as `Resolve::Ambiguous` among
     entries that include it: the door's selection did the picking.
     Words ambiguous among other entries alone do not pass.
   - Anything else is `SearchError::Scope` of kind `account_mismatch`,
     in today's sentence, the selected account said by its username.
     The kind is stable (C47), and an agent at the CLI can meet it.
   - Entries are compared within the one loaded index, never with the
     entry the `Account` holds: `AccountEntry`'s equality covers
     `last_login`, which a token refresh writes.
   - Where `by_id` finds no entry, the refusal is `Fault::UnknownAccount`
     naming the id, as `Frontend::account` refuses words the index does
     not hold. An entry with an id never leaves an index (the last
     command below: `record_login` drops only a leftover with none), so
     this is an index file replaced between the door's two reads.
2. **The CLI's door.** `open_as_asked`, which `--request` and `--next`
   both pass through, calls the function on the account it resolved,
   before the corpus is loaded and before a continuation's basis is
   compared. It returns what it returns today, and its rendering of a
   refusal for the submitted envelope stays as it is.
3. **The MCP is not touched.** Its `search` selects the store by the
   request's own account, so it has no second account to compare.
4. **A page calls the same function.** `Web::corpus`, where a page's
   asks of an incoming request meet, takes the account from
   `self.served()?` and calls decision 1's function: one rule at every
   door (C46), read from the index at each ask. `Web::serves`, which
   compares the words a page held at its start, is left as it is and
   judges nothing here: after a rename it would accept the old name,
   which the index may by then give to another account. The desktop
   window takes no request naming an account.
5. **The search's check is retired.** `account_is` and its refusal
   leave `prepare`, and the docs that say the search refuses another
   account's request say the door judges it. The commit carries
   `retired <test>'s account_mismatch assertion; held by <the verbs'
   test>` (C154).
6. **One commit**, or the function with its test first: no commit's
   tree answers a request bound to another account.

## Find first

Each lists candidates; the report says which are in scope.

- The asks. An incoming request is read from a token, a file, a form or
  a tool's arguments; a subquery the frontend builds names no account:
  `git grep -nE 'acquisition_search::answer\(|\banswer\(&|\.corpus\(|\.answer\(&|from_token\(|Asked::read' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-verbs/src crates/acquisition-desktop/src crates/acquisition-window/src`
- The readers of a request's account, the check and its assertion:
  `git grep -nE 'scope\.account|account_is\(|account_mismatch' -- crates/acquisition-search crates/acquisition-cli crates/acquisition-mcp crates/acquisition-verbs`,
  and the page's, read across line breaks:
  `git grep -n -B3 -A3 -w serves -- crates/acquisition-cli/src/web/mod.rs`
- The docs to reword:
  `git grep -nE 'bound to another|selected account differs|receiver holding|another realm or account' -- crates '*.md' ':!roadmap' ':!audits'`
- The tests that run a request or a printed command, to join (C153, a
  finding joins a surface that exists):
  `git grep -nE 'print-request|runs_as_printed|"--request"|"--next"|next=' -- crates/acquisition-cli/tests crates/acquisition-mcp/tests crates/acquisition-verbs/tests ':(glob,exclude)**/goldens/**'`
- What leaves an index, read across line breaks:
  `git grep -n -C3 -w entries -- crates/acquisition-store/src/index.rs`

## Done when

- `git grep -n 'account_is' -- crates/acquisition-search/src` prints
  nothing, `git grep -n '"account_mismatch"' -- ':(glob)crates/*/src/**'`
  prints one line, in the verbs crate, and a commit message carries
  decision 5's line.
- A verbs test, one table over one index, holds decision 1: no account
  named; this account's name; its id; a name it shares with another,
  accepted; the other's id, words no entry matches, and a name two
  other accounts share, each `account_mismatch`; this account's new name after a login renamed it
  since the `Account` was made, accepted; its id gone from the index,
  `unknown_account`.
- A CLI test: an account whose name in the index differs from the name
  its facts hold answers `--request` of a request naming the index's.
- A CLI test: `--account` beside a request naming another account, and
  beside a `--next` token naming it, each exits 1 with kind
  `account_mismatch`; beside one naming a name it shares with a second
  account, the answer's `--json` holds the selected id.
- A web test, on one running page: a `next` naming another account is
  refused as `account_mismatch`; and after the served account is
  renamed and its old name given to another, a request naming the old
  name is refused the same.
- `git show --stat` of each of the step's commits names no golden, no
  reference, and no file under `crates/acquisition-mcp/src`,
  `-protocol`, `-daemon`, `-desktop` or `-window`.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- What a request or a command names the account by: how `prepare`
  fills the outgoing scope, `--print-request` and every printer stay
  as they are (`frontends-479-search`). `prepare`'s realm, membership
  and continuation-basis checks stand.
- `Index::resolve`'s matching and precedence.
- The places pages: their requests are built by the page, name no
  account and do not pass `Web::corpus`.
- `--rebind`, which stays not built; a protocol change; a new MCP
  parameter. Stop and say so if one is needed.

## Rules

`TEMPLATE.md`, and:
- Before the gate, run
  `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets`
  with two seeds, and name both in the report.
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, and write no close.

## Report

`TEMPLATE.md`.
