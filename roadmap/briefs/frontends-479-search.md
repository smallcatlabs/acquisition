# frontends-479-search — A search answer names its account by words that pick it alone

Issue #479, its last step. Builder: Opus.

## Goal

Every request and command a search answer hands on names its account
by the index's selector, and the answer's JSON holds that word. With
two accounts of one name in one world each runs as printed for its
account, at the CLI and through the MCP, where today it is refused as
ambiguous. This follows `frontends-479-door`: named first, every search
on a renamed account would be refused by the search's own check. It
closes #479.

## Inputs

- `frontends-479-door`, landed: its brief, and the door's function
  (`git grep -n '"account_mismatch"' -- crates/acquisition-verbs/src`).
- The facts of the search's requests:
  https://github.com/smallcatlabs/acquisition/issues/479#issuecomment-7755403168
  (check each against the tree).
- `roadmap/reviews/frontends-479-search-brief-e0c88048d.md`, findings
  1, 2, 3 and 5.
- C53 (text is a function of the JSON, and the JSON is the contract),
  C153 (a finding joins a surface that exists).
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`,
  and the same for `Gate (Windows)`.

## Decisions

1. **The request carries the naming.** `prepare` keeps the asking
   request's account. Where it names none, it fills the account's id,
   no longer the name the facts hold: a door judges by the index
   (`frontends-479-door`), which may not know that name, and the id
   picks the account alone. Routes, `next` and a continuation's start
   take it from there, and `asked_by` already keeps it in a
   realm-needed offer. *Why:* `answer` takes the corpus and the request
   alone, and a holder shares one corpus.
2. **The answer's JSON holds the word**, as `scope.account.selector`:
   the word the request named the account by, absent where it named
   none. `Answer::account_named` returns it, else what it returns
   today. `TabsPointer.account` stays and no printer changes: the tabs
   command, the `show` command and a row's `price show` line read the
   answer. *Why:* a printer handed the door's selector, or a field
   that does not serialize, would print a word the JSON lacks (C53).
   The key is `selector` because a way calls its own `account`, which
   is this object's name, and the type is `Selector`. The `scope` entry
   of `describe`'s answer section says the key in one clause: an agent
   learns the keys there.
3. **The door's function names the request.** After judging, it sets
   the request's account to `Index::selector` of the current entry, and
   to none where that gives none: no words pick the account alone, and
   the search fills the request as today. It consults no selector made
   earlier.
4. **The doors** call it after the account is opened and before the
   corpus is loaded, since a realm-needed offer is made by the load.
   - `acq search`: every ask. `open_store_and_intent` returns the
     `Opened` it resolved, as `open_as_asked` does. `--print-request`
     prints the account the function set, and fills one as today only
     where it set none.
   - The MCP's `search`: `open_search` returns the `Opened`, and the
     tool calls the function on its account.
5. **The pages and the desktop window are not touched.** A page binds
   nothing, so its requests and tokens name the account by its id
   (decision 1) and come back to the one account it serves. This
   mends what the door step left: a page's own continuation on an
   account renamed since its facts were written was refused. The pages are
   retired when the desktop window refreshes an account (#575). The
   desktop window takes no request that names an account and prints
   no command from an answer.

## Find first

Each lists candidates, and the report says which are in scope.

- The asks, for each door's call. An incoming request is read from a
  token, a file, a form or a tool's arguments; a subquery a frontend
  builds names none and is left:
  `git grep -nE 'acquisition_search::answer\(|\banswer\(&|\.corpus\(|\.answer\(&|from_token\(|Asked::read' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src crates/acquisition-window/src`
- The readers of the name the search fills in and of a request's
  account:
  `git grep -nE 'account_named|pointer\.account|p\.account|scope\.account|^\s*\.account_name' -- crates/acquisition-search crates/acquisition-cli crates/acquisition-mcp`
- The openers and their callers:
  `git grep -nE 'open_(as_asked|store_and_intent|search|priced)\(' -- crates/acquisition-cli/src crates/acquisition-mcp/src`
- The worlds with two accounts of one name, and the tests that run a
  request or a printed command, to join (C153):
  `git grep -nE 'fn seed_twin|fn seed_two\(|"u-twin", false|print-request|runs_as_printed|"--request"|"--next"' -- crates/acquisition-cli/tests crates/acquisition-mcp/tests crates/acquisition-verbs/tests`
- The assertions on an answer's account, then `describe`'s entry for
  the scope with its goldens:
  `git grep -nE '\["scope"\]\["account"\]' -- crates`, and
  `git grep -l 'what was searched' -- crates`

## Done when

- `crates/acquisition-search/tests/answer.rs` asserts that a request
  naming an account keeps that word in a route, `next`, a continuation's
  start, a realm-needed offer, `scope.account.selector` and the tabs
  pointer, and that one naming none has no such key.
- The verbs' table of the door's function asserts the word it sets:
  the username where it picks the account alone, the id where another
  shares the name, none where neither does.
- A CLI test in one world: a route and the tabs command hold the
  index's username; a second account is planted under that name; then
  a route, `next`, a realm-needed offer, the tabs command, the `show`
  command, a row's `price show` line and `--print-request`'s request
  each hold the first's id and, run as printed, answer as it: its id
  in `--json`, or a row only it holds.
- A CLI test: for an account the index and the facts name differently,
  `--print-request` prints the index's name, and that request fed to
  `--request` is answered.
- An MCP test, in one process: a route of a first search holds the
  username; a second account is planted under it; a search by the
  first's id holds the id in each route and `next`, and each, sent back
  as printed, answers as that account.
- A web test: on an account whose name in the index differs from the
  name its facts hold, a page's own `next` is answered.
- A golden or an existing assertion moves only by gaining
  `scope.account.selector` or the `scope` entry's clause, or by an
  id where an unbound request named the facts' name, and the commit
  names each. `CLI-REFERENCE.md` and `MCP-REFERENCE.md` move
  only where they state a size of `describe` that changed.
- `git show --stat` of each of the step's commits names no file under
  `crates/acquisition-protocol`, `-daemon`, `-desktop` or `-window`,
  or under `crates/acquisition-cli/src/web`.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- Any key of the answer but decision 2's.
- `Index::resolve`'s matching and precedence, and the door's judging,
  which stands as `frontends-479-door` left it.
- The places pages: their requests are built by the page, name no
  account and do not pass `Web::corpus`; the search fills them as today.
- `show.rs`'s `not_shown`, which names the id; saved searches, which
  store no account; `--rebind`.
- A protocol change, a new MCP parameter, a change to a tool's schema:
  stop and say so if one is needed.

## Rules

`TEMPLATE.md`, and:
- Before the gate, run
  `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets`
  with two seeds, and name both in the report.
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit and leave `roadmap/README.md`
  alone: the close is the launching session's.

## Report

`TEMPLATE.md`.
