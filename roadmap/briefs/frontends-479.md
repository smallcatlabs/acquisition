# frontends-479 — A printed command names an account so it runs as printed

## Goal

Every command an answer prints names its account by a selector that
resolves to that account alone, made by one maker in the store and
carried by a type of its own. With two accounts of one name in one
world, each printed command runs as printed, where today it is refused
as ambiguous (#479).

## Inputs

- #479, and the design read `audits/accounts-by-id-2026-12/README.md`
  at `71c1e6a6f`: its families A to F (section 1), its spelling table
  (section 2), its tests (section 4). Its line numbers have drifted.
- C51 (an account is selected exactly, never by prefix), C121 (an
  account that cannot be picked is refused in the protocol's words),
  C210 (an account is its id on the socket), C212 (what a reader keeps
  beside the facts is keyed on the facts alone), C122 (a behaviour is
  pinned once, at the lowest crate), C153 (a finding joins the surface
  that holds it).
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, the same for `Gate (Windows)`.

## Decisions

1. **Spelling.** The username where it resolves to this account alone,
   else the id. An entry with no id is named by its username. Agent-facing
   design (C170, the owner's classes and the rest): this step's own.
2. **The maker.** `Index::selector`, beside `Index::resolve` in the
   store's `index.rs`, defined by calling `resolve` with the username,
   never by repeating its comparison.
3. **The type.** A type of its own in the store's `index.rs` (the plan
   crate links the store), deriving what `Way` needs (`Debug`, `Clone`,
   `PartialEq`, `Eq`) and serializing as the same string, so no
   document's shape changes. Two makers only: `Index::selector`, and one
   for a selector a person or a request typed, which the door resolves
   or refuses as today. A job's account as the daemon reports it (its
   id, C210) enters through the second. Every `Way` field naming an
   account takes it (`Again`, `Submit` and `SavedSearchRun` included),
   and so do the plan crate's carried accounts (`Missing`, `Retry`,
   `Shown`, `Several` in `pricing.rs`) and the pricing functions that
   fill them.
4. **`Account` carries it** (verbs `frontend.rs`), computed where the
   index is in hand (`Frontend::account`, `Frontend::every_account`).
   `Account::selector()` is what a command names, and `username()`
   stays what words say. The ambiguous and unknown rows' rule in
   `refusal.rs` reads the maker's value, which `AccountRow::of` sets
   from the index on a field that does not serialize. `same_name` is
   then no longer read there, which closes the hole where `Alice` beside
   `Alice#1` is offered as `Alice`.
5. **The search's seam (family D).** The opened store says how a
   request names its account. `Account`'s three opens of the facts
   (`facts`, `facts_read`, `open_read_only`) set it on the `Store`
   handle through one helper. The store's `CorpusHeader` carries it
   beside `account_name` on a field that does not serialize. The search
   reads it wherever it writes an account into a request: the resolved
   scope and `account_named` in `answer.rs` (the answer keeps it beside
   `scope.account`, unserialized), and `scoped`'s realm-needed refusal
   in `corpus.rs`, which `error.rs` passes into its offers. It is raised
   at load, before a corpus exists, which is why the value rides on the
   handle. `search_cmd.rs`'s `--print-request` reads it from the corpus.
   Words keep `account_name`. A store opened with none (the search's
   own tests, the daemon) names the account as today, so no load
   function's signature and no search test changes. The value never
   enters a key kept beside the facts (C212).
6. **Family E** (the login's open by name) stays as it is, said in the
   build's commit; no protocol change. **Family F** (the web page's
   saved-search write) passes the account's id, as the page's refresh
   routes do.
7. **Tests.** The pin is one property test in
   `crates/acquisition-store/unit/tests/index.rs`. For every entry of an
   index holding two of one name, two names differing in case, a bare
   name beside `name#1`, and an entry with no id, resolving its selector
   gives that entry. The verbs get one table test over every
   account-naming way, each made for one of a seeded pair and resolved
   back to it. The CLI's and MCP's existing "second account known"
   tests plant their second account under the same name, in their own
   files, through `Index::record_login` and the entry's `facts_path`.
   No new test file, no new world.
8. **Three commits, one step, reviewed as one range:**
   - (i) the maker, the type, `Account::selector`, the verbs' ways and
     the rows' rule;
   - (ii) the CLI's and MCP's hand-spelled sites (family C) and
     families B and F;
   - (iii) the search's seam with its callers.

   Each commit compiles and passes its crates' tests. The full gate
   runs once, on the last tree.

## Find first

- The fields the type replaces:
  `git grep -nE 'account: (Option<)?String' -- crates/acquisition-verbs/src crates/acquisition-plan/src/pricing.rs`.
- Every maker of an account-naming way:
  `git grep -nE 'Way::(Again|Tabs|Refresh(Plan|Apply)|Price(Show|Status|Set|Clear)|Policy(Set|Clear|Show)|Submit|RefusedBodies|SavedSearchRun)\b' -- 'crates/*/src'`.
- The hand-spelled sites:
  - `git grep -n 'account: username.clone()' -- crates/acquisition-verbs/src/refusal.rs`
  - `git grep -n 'username()' -- 'crates/*/src' ':!crates/acquisition-daemon'`
  - `git grep -nE 'Act::(FirstRead|ShowPolicy)|first_policy_words|same_name' -- 'crates/*/src'`
- Where the search fills an account:
  `git grep -nE 'account_name|scope\.account|account_named|offering_realms' -- crates/acquisition-search/src crates/acquisition-cli/src/search_cmd.rs crates/acquisition-cli/src/printed.rs`.
- Every opener of a `Store`:
  `git grep -n 'open_read_only(' -- 'crates/*/src' ':!crates/acquisition-daemon'`.
- Tests that plant a second account:
  `git grep -nE 'record_login\("|second account' -- 'crates/*/tests/*.rs'`.
- Goldens that print an account in a command:
  `git grep -l -e ' --account ' -e '"account":' -- crates/acquisition-cli/tests/goldens crates/acquisition-mcp/tests/goldens`.

## Done when

- `git grep -nE 'account: (Option<)?String' -- crates/acquisition-verbs/src/refusal.rs crates/acquisition-plan/src/pricing.rs`
  prints nothing, and the type has two public makers.
- The store's property test of decision 7 exists and names each of its
  four cases.
- The verbs' table test makes each account-naming way for one of two
  accounts of one name and resolves it back to that account.
- With two accounts of one name, a test runs one printed command of
  each kind as printed:
  - a refusal's way;
  - a receipt's undo;
  - a person's act's line (`Act::FirstRead`);
  - a search route, `next` and `--print-request`;
  - a saved search's run;
  - the MCP's two-account refusal.
- The web page's saved-search write passes the id.
- `git diff --stat <base>.. -- crates/acquisition-search/tests crates/acquisition-protocol crates/acquisition-daemon crates/acquisition-client/tests/harness`
  is empty.
- Every changed golden belongs to a test the step changed, and no
  golden of a one-account world moved.
- Three commits as decision 8. Each names this brief, and the last
  says family E is left as it is.
- `tools/gate.sh` exits 0 on the last commit's tree.

## Not in scope

- Turning hand-spelled lines into ways (#366). A site here changes what
  it names, not how it is spelled.
- Any protocol or daemon change, the login's open by name (family E),
  and a short prefix as a selector (C51).
- `crates/acquisition-client/tests/harness/`: its `seeded.rs` writes
  facts by name and cannot stage two of one name. The tests plant their
  own.

## Rules

`TEMPLATE.md`, and a cold review (C175, what is reviewed) of the
three-commit range.

## Report

`TEMPLATE.md`.
