`3ae2deebd^..99f139264` — The brief’s done-when does not fully hold. The removal landed, but the retirement evidence and current-document sweep are incomplete.

### Findings

- **P2 · Shape 10 · `crates/acquisition-cli/tests/search_json.rs:3019`** — The retirement of `a_trade_id_in_the_box_runs_in_the_pages_realm` cites a test that never submits a trade ID. The deleted test exercised both `pc` and `xbox`. The actual surviving ID test at line 3219 exercises only `pc`, so an ID incorrectly defaulting to PC could pass both cited checks. Preserve the non-PC case for the surviving CLI and cite its actual holder. This is client input encountered by console players importing trade IDs.
- **P3 · Shape 10 · `roadmap/briefs/web-removal.md:93`** — The retirement accounting omits individual tests and goldens despite the explicit requirement. For example, `a_league_named_in_another_case_is_the_spelling_held` (`crates/acquisition-search/src/places.rs:1202` before removal) disappears without a retirement entry, and the fourteen web goldens receive one blanket explanation. Additionally, the replacement cited for `an_answer_item_or_place_page_prints_no_command_line_and_no_flag` checks browser APIs and record IDs, neither of which detects `acq search --realm pc`. Identify each retirement and its actual holder, or explicitly identify the property as ending with the pages. This affects reviewers auditing the removal.
- **P3 · Shape 3 · `crates/acquisition-verbs/src/leagues.rs:12`** — Several current comments still describe the removed frontend as a caller. The same omission appears in `fault.rs:542`, `refusal.rs:195`, `words.rs:589`, `crates/acquisition-search/tests/rows.rs:2063` and `crates/acquisition-cli/tests/store_answers.rs:687`. Remove the obsolete caller descriptions or name the surviving caller. Agents reading these modules encounter the misleading descriptions during ordinary maintenance.
- **P3 · Shape 3 · `README.md:5`** — The edited introduction still says the desktop app only shows items, while lines 120–136 describe its working Update and Sign in buttons. Make the introduction reflect those capabilities. Every new reader encounters this discrepancy.

### Cases the brief accepts

- Existing persisted `web` channel values remain readable without migration.
- Desktop parity for saved searches, pasted trade searches and tab selection is deferred.
- The page-write ruling remains without a page test until the desktop acquires that functionality.
- The CLI retains the listener dependency for browser opening during authentication.
- The daemon wire remains unchanged.

### What I did not check

Execution, fixture regeneration, browser behaviour, dependency resolution and the gate’s exit status — **not verified**, as instructed.

I found no production regression in the reviewed account resolution, quote handling, places-query changes or request-routing boundaries.

### Nitpicks

The stale internal comments and missing individual retirement entries are documentation and auditability nitpicks. The missing console-realm coverage concerns a real client input.

### Brief and prompt

The brief’s prescribed grep misses possessive spellings such as `the web's` and standalone backticked `web`. A whole-word search for `web` over current source and documentation would catch those cases.
