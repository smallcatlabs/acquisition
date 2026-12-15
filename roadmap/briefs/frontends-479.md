# frontends-479 — A printed command names an account so it runs as printed

## Goal

A command printed for a selected account names it by a selector that
resolves to that account alone. One maker in the store makes it, and a
type of its own carries it to every way, act and verb that names an
account. With two accounts of one name in one world, each such command
runs as printed for that account, where today it is refused as
ambiguous. This is #479's first step and does not close it: a search
answer's requests are its second. A world-scoped answer that selected no
account repeats the selector as typed.

## Inputs

- #479; the design read `audits/accounts-by-id-2026-12/README.md` at
  `71c1e6a6f` (families A to F, section 1); the brief's cold review
  `roadmap/reviews/frontends-479-brief-6aa7ffab2.md`.
- C51 (an account is selected exactly, never by prefix), C121 (an
  account that cannot be picked is refused in the protocol's words),
  C167 (a saved search is the world's), C210 (an account is its id on
  the socket), C122 (a behaviour is pinned once, at the lowest crate),
  C153 (a finding joins a surface that exists).
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`,
  and the same for `Gate (Windows)`.

## Decisions

1. **The maker.** `Index::selector(entry)` sits beside `Index::resolve`.
   It gives the username where resolving the username gives that entry,
   else the id where resolving the id gives that entry, else none. It
   repeats no comparison of the resolver's.
   - A row with none stays in a listing and is offered no retry.
   - An `Account` from `Frontend::account` always has one: the maker's,
     else the selector that resolved it. A call that names none resolves
     only a sole entry, which its username resolves.
   - `every_account`'s accounts read realms and print nothing (C167),
     so they carry the maker's selector or none.
2. **The type** lives in the store's `index.rs` and serializes as the
   same string, so no document changes shape.
   - It has two makers: `Index::selector`, and one for words a person or
     a request typed. The second covers a job's account as the daemon
     reports it.
   - It replaces the string in every `Way` field that names an account;
     in `Verb::FirstPolicy`, `Act::FirstRead` and `Act::ShowPolicy`; and
     in the plan's carried accounts (`Missing`, `Retry`, `Shown`,
     `Several`) and the pricing functions that fill them.
   - A `Fault` that offers a way naming its account carries the selector
     beside its username, and words keep the username. `NoSyncPolicy`'s
     policy-create example is one of these.
3. **`Account::selector()`** is what a command names, and `username()`
   is what words say. `AccountRow::of` sets the maker's value on a
   field that does not serialize. The ambiguous and unknown rows' rule
   in `refusal.rs` reads that field in place of `same_name`, which closes
   the hole where `Alice` beside `Alice#1` is offered as `Alice`.
4. **The sites.** Every hand-spelled CLI and MCP site that hands a
   username to a way, an act or a command hands the selector instead
   (families A, B and C). This changes what a site names, never how it
   is spelled. **Family F:** the web page's saved-search write passes
   the account's id, as the page's refresh routes do.
5. **One site belongs to the second step.** The page's way to a league's
   tabs (`web/page.rs`, a `Way::Tabs` made from the search's
   `TabsPointer.account`) enters through the second maker. It names the
   account as it does today.
6. **Family E** (the login's open by name) stays as it is, said in the
   build's commit; no protocol change.
7. **Tests.**
   - The pin, in `crates/acquisition-store/unit/tests/index.rs`: for
     every entry of each staged index, the maker gives none or a
     selector that resolves to that entry. The staged indexes are two of
     one name, two differing in case, a bare name beside `name#1`, an
     entry with no id, and an id-less `Alice` beside `Alice#1`.
   - The verbs: one table test that runs the production makers of every
     account-naming way, for one of two accounts of one name, and
     resolves each way's account back to that account. Its `match` over
     `Way` has no wildcard, so a new variant must say whether it names
     an account.
   - The CLI's and the MCP's existing "second account known" tests plant
     the second under the same name, with facts of its own, in their own
     files. They run every command path that is not a search answer's,
     and on replay check whose account answered: its id in `--json`, or
     a row only that account holds. The paths:
     - a refusal's way and a receipt's undo;
     - `Act::FirstRead` and the policy-create example;
     - a refresh plan, a price read and a tabs read;
     - the MCP's two-account refusal.
8. **Commits by concern:** the maker and the type, then the sites. A
   producer moves in the same commit as its direct callers, and each
   commit compiles and passes its crates' tests. Land fewer commits only
   where the type forces it, and say so.

## Find first

Each is a candidate list: a hit is in scope where a command, a way or
an offer is made from the value.

- The variants:
  `awk '/^pub enum Way \{/,/^\}/' crates/acquisition-verbs/src/refusal.rs`.
- Their makers and spellers:
  `git grep -nE 'Way::(Again|Tabs|Refresh(Plan|Apply)|Price(Show|Status|Set|Clear)|Policy(Set|Clear|Show)|Submit|RefusedBodies|SavedSearchRun) *\{' -- ':(glob)crates/*/src/**/*.rs'`.
- Account strings, in faults, acts and plan types:
  `git grep -nE '\b(username|account): (&.a )?(Option<)?(String|&.a str)' -- crates/acquisition-verbs/src crates/acquisition-plan/src/pricing.rs`.
- Hand-spelled sites:
  - `git grep -n 'username()' -- ':(glob)crates/*/src/**/*.rs' ':!crates/acquisition-daemon'`
  - `git grep -n 'username.clone()' -- crates/acquisition-verbs/src/refusal.rs crates/acquisition-verbs/src/ways.rs`
  - `git grep -nE 'Act::(FirstRead|ShowPolicy)|first_policy_words|same_name' -- ':(glob)crates/*/src/**/*.rs'`
- The two makers of `Account`:
  `git grep -nE 'fn (account|every_account)\(' -- crates/acquisition-verbs/src/frontend.rs`.
- Rows:
  `git grep -n 'AccountRow::of\|AccountRow {' -- ':(glob)crates/**/*.rs'`.
- Plantings:
  `git grep -n 'record_login(' -- ':(glob)crates/*/tests/**/*.rs' ':!crates/acquisition-client/tests/harness'`.
- Goldens:
  `git grep -l -e ' --account ' -e '"account":' -- crates/acquisition-cli/tests/goldens crates/acquisition-mcp/tests/goldens`.

## Done when

- `git grep -nE 'account: (Option<)?String' -- crates/acquisition-verbs/src/refusal.rs crates/acquisition-plan/src/pricing.rs`
  prints nothing, and the type has two public makers.
- Each test of decision 7 exists and names its cases.
- `git diff --stat <base>.. -- crates/acquisition-search crates/acquisition-protocol crates/acquisition-daemon crates/acquisition-client/tests/harness`
  is empty.
- No golden of a one-account world moved.
- The commits follow decision 8, and one says family E is left as is.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- A search answer's requests: its routes, `next`, `--print-request`,
  the realm-needed offer, and the tabs pointer a page reads. They keep
  naming the account as they do today. They are #479's second step, as
  are the search's own account check and the not-shown offer.
- A world-scoped answer that selected no account (the saved searches'
  list, C167). It repeats the selector as typed, through the second
  maker, and its run with two accounts of one name is refused, offering
  each account by id, as today. Stored searches and the resolver's
  precedence are unchanged.
- Turning hand-spelled lines into ways (#366); any protocol or daemon
  change; family E; a prefix as a selector (C51).
- `crates/acquisition-client/tests/harness/`: its `seeded.rs` writes
  facts by name.

## Rules

`TEMPLATE.md`, and a cold review (C175, what is reviewed).

## Report

`TEMPLATE.md`.
