# The desktop window: three crates

The window's rules (`acquisition-window`), the listener it is served on (`acquisition-loopback`) and the program with its page (`acquisition-desktop`).

The short answer: **the rules crate and the listener already have the thin first layer the proposal describes.** Their stored tests mostly drive the public function or the socket and check the result against another part of the workspace. There is little to delete in either. **The desktop crate is a partial fit.** Its browser tests are the only tests of about 1,400 lines of page script. About ten of them check one thing, that the page draws what the program answered, and one seeded walk through the page could replace them. The rest hold timing, layout and safety faults that a walk would not reliably find.

One correction to the brief's framing first. "Nearly five lines of test per line of source" counts only the desktop crate's Rust. Its page is 1,368 lines of JavaScript, 349 of CSS and 48 of HTML (`src/page/`), and the browser tests exist to test that. Counted with the page, the source is about 2,780 lines, so the ratio is about 1.7 test lines per source line, not 4.7.

---

## 1. `acquisition-window` (the window's rules)

### Verdict

- **Fit: strong, and mostly in place already.** The crate's boundary is one function: an ask goes into `Window::ask` and a document comes out. Its 44 integration tests drive only that function, over the shared seeded world. They check the answer against the search's own answer and against the trade translation.
- **The number that matters:** about 210 lines of test could go now, about 200 more probably could, about 270 are unknown, and about 4,370 stay. All the removable lines are in tests inside the source files; the `tests/` directory stays nearly whole.
- **Main risk:** a stale answer kept between asks (C206). It looks exactly like a correct answer unless the store moves while the window is open. Only the `c206_` tests make that happen.

### What the first layer would be

The first layer is mostly what exists today, in `tests/`. It is 3,783 lines and 44 tests, and runs in about 17 summed seconds.

- `tests/fold.rs` (9 tests): the form is built from the trade site's capture, and every filter means what `acq search --trade` makes of the same query. This is a differential oracle and pins C209.
- `tests/list.rs` (13 tests): every row the list counts is drawn at its index. The items under each place are the search's own answer for that place. Each test loops over 5 queries × 5 orders × 2 layouts.
- `tests/update.rs` (11), `tests/stats.rs` (6), `tests/kept.rs` (4) and `tests/world.rs` (1): sequences of acts given to `Window::ask`, each judged on the document that comes back.

Two things are missing:

1. **A generated address.** The address is the page's URL fragment: a person's bookmark, and the one input from outside that the page sends unread. Two properties should be held over generated strings and generated states: `State::read` of any string never panics and gives the default state for anything malformed, and reading the address a state writes gives the same state back. This would replace hand-picked cases in `state.rs` (about 60 lines of generator).
2. **Every run of rows at the boundary.** The test in `outline.rs` that tries every starting row and count belongs in `list.rs`, over the real world through `Window::ask`. Today `list.rs` samples 5 runs (about 20 lines added).

### What could go (enumerated)

**Now** (about 211 lines, 6 tests):
- **`src/outline.rs`, all 3 tests (166 lines):**
  - `every_row_the_outline_counts_is_one_row_of_one_stretch`
  - `a_place_is_a_head_and_under_it_open_its_own_items_then_the_places_it_holds`
  - `by_item_the_list_is_one_head_and_every_item_in_one_stretch`

  They reach the private `Outline`, `Segment` and `Stretch`. Their properties are held at the boundary by `list.rs`'s `every_row_the_list_counts_is_drawn_at_its_index_and_any_run_of_rows_is_that_run` and `by_item_the_rows_are_the_leagues_answer_in_its_order_under_one_head`. Move the try-every-run loop to `list.rs` first.
- **`src/columns.rs`, all 3 tests (45 lines):**
  - `the_name_and_the_price_each_order_by_its_word`
  - `a_value_a_site_line_compares_is_headed_by_its_label_and_any_other_by_its_text`, which `list.rs` covers with `a_value_is_headed_by_the_form_line_that_compares_it_else_by_its_text`
  - `a_head_is_its_form_line_else_its_stat_line_else_its_added_entry_else_its_text`. Its own comment says its first case cannot happen with today's tables, so it pins an order of precedence that nobody can observe.

**Probably** (about 200 lines, 4 tests in `src/state.rs`):
- `a_place_stands_open_by_its_default_flipped_where_a_person_flipped_it`
- `an_edit_of_the_form_lets_go_the_flips_made_under_it_and_keeps_the_rest`
- `a_group_stands_open_where_it_holds_a_text_or_a_person_opened_it`
- `a_head_clicked_orders_then_turns_then_lets_the_items_lie`

These pin the state's methods. At the boundary, `tests/update.rs` holds the same behaviour with `a_toggle_flips_a_place_for_good_or_for_the_filter_in_hand` and `a_group_opened_by_hand_and_one_holding_a_text_are_open_after_a_reload`, and `list.rs` holds it with its order tests. The mutation trial below would confirm this.

**Unknown** (about 270 lines):
- The 5 tests in `src/stats.rs` (106 lines).
- `an_own_line_stands_where_its_heading_says` in `src/form.rs`.

They overlap `tests/stats.rs` and `tests/fold.rs`, but I did not trace each assertion.

### What must stay, and why (the misses)

1. **`tests/kept.rs`:**
   - `c206_a_store_that_moved_is_answered_at_its_new_basis_with_nothing_kept_from_the_old`
   - `c206_the_leagues_offered_are_read_once_a_state_of_the_store_and_again_when_it_moves`
   - the 3 `c206_` tests in `src/kept.rs`, including `c206_a_maker_that_fails_keeps_nothing`

   A cache that serves a stale answer is exactly the fault that hides from a coarse detector. A walk over a store that never moves cannot see it. C206 names `src/kept.rs` in its *Pinned:* line.
2. **`tests/update.rs`, `a_text_an_input_cannot_read_as_its_kind_stops_the_search_naming_that_input`**, and `fold.rs`'s `a_text_a_site_filter_cannot_read_as_its_kind_is_a_refusal_naming_its_input`. A typo in a minimum box that was silently dropped would return *more* items, a wider search that looks valid. Nothing at the boundary flags a list that is too long.
3. **`tests/update.rs`, `an_act_made_on_a_search_not_shown_as_its_turn_comes_is_not_done_and_the_acts_after_it_are`.** An act that lands on the wrong search changes the wrong tab without a sound. This is an ordering rule the page relies on.
4. **In `src/state.rs`:**
   - `c16_a_state_read_from_its_own_address_is_the_state`
   - `an_address_no_build_wrote_opens_the_window_as_new`
   - `an_address_names_only_what_the_tables_hold`
   - `an_address_keeps_the_keys_it_gives_and_makes_new_ones_for_the_rest`, including the case where the key counter is at its maximum (`u32::MAX`)
   - `an_ask_reads_from_the_json_a_page_sends`
   - `an_act_on_a_search_with_no_key_is_malformed`

   These cover outside input (C47: no panic on bad input) and the format of a person's bookmark. The generated-address property would take over most of them, and the edge cases (the key counter at its maximum, a repeated key) stay as listed cases of it.
5. **`src/form.rs`, `a_number_input_reads_one_number_and_anything_else_stands_as_typed`.** It holds the exact way a number is read, which a user relies on.

### Stakes

- The crate reads and never writes. By ruling and by `tools/arch-check.sh` it has no clock, no file access, no listener and no send (C208).
- The worst bug that could go unnoticed is a wrong item list or count: an item missing from a search, or a stale count. A user could underprice an item or miss one. It is undoable, because `acq search` gives the same answer from the terminal.
- No invariant from `AGENTS.md` lives here.

### Diagnosability

Good. The tests are deterministic: a fixed `NOW` and the seeded world written to a temporary directory. A failure prints the query, the order and the run of rows next to a diff of the document against the search's or the translation's answer. The slowest test, `the_finder_lists_what_the_vocabulary_lists_in_its_order`, takes 2.5 s. One detector covers a lot of code (form, fold, outline, columns), but the oracle says *which* rows differ, and an agent can start from there.

### Churn and lock

Over the last 3 months, which is the crate's whole life (first commit 2026-11-28):

- Source (inline tests included): +7,849 / −1,735 lines.
- `tests/`: +4,337 / −554 lines.

Almost every commit adds a feature with its tests, so tests are rarely rewritten. One commit dragged the window's tests along with a change elsewhere: `6cbd9ad38` (changed wording of the translation's notes) touched `tests/stats.rs` (+112 / −45) with no change to the window's source. That is the cost of a differential oracle, and it is cheap. I found no case of a small internal change forcing a large rewrite of the tests. The internal tests in `outline.rs`, `columns.rs` and `state.rs` are the ones that would lock if those types were reshaped.

### The trial that would settle it

Run `cargo mutants` over `crates/acquisition-window/src/{outline,columns,state,stats}.rs` twice: once judged by `tests/` alone, and once with the inline tests as well. Any fault caught only by an inline test marks that test as one to keep, or to rewrite at the boundary. Every inline test whose catches are all repeated by `tests/` can go. With an incremental build per fault and about 5 s of tests, this is roughly 300 faults, or one overnight run.

### What was read, sampled and not opened

- **Read whole:** `src/lib.rs`, `tests/main.rs`, the inline tests of `outline.rs` and `columns.rs`, the helpers at the top of `tests/fold.rs` and the first test there, the head of `tests/list.rs` with its first test, the head of `tests/world.rs`.
- **Sampled:** `tests/update.rs` (two tests), `src/state.rs` (lines 1150–1300).
- **Listed by name only:** every other test.
- **Source not read:** `form.rs`, `stats.rs`, `window.rs`, `document.rs`.

---

## 2. `acquisition-loopback` (the listener)

### Verdict

- **Fit: already in the target shape. Keep it dense, because this is a security boundary.**
- **The number that matters:** 0 lines to remove. The crate has 211 test lines and 3 tests, and they run in 0 s.
- **Main risk:** a gap in the guard's table. Any page the user visits can reach this port, and the desktop's `POST /update` causes requests to GGG under the user's account.

### What the first layer would be

It exists already. `c138_the_guard_refuses_another_host_origin_or_a_path_without_the_token` is one table of 15 requests, sent as raw HTTP over a real socket to routes the test mounts. Each row checks the status, the body, the 4 security headers, and that no CORS header comes back. A failure names the method, path, Host and headers of the row.

The structure carries the rest:

- `Routes` never hands out its inner router, so no frontend can mount a route outside the token or serve without the guard.
- `tools/arch-check.sh` refuses any frontend that binds or serves a listener of its own, and any crate other than `acq` and the desktop program that links this one.

### What could go

Nothing. `brave_on_linux_is_known_as_its_binary_never_its_script` (5 lines) checks one constant, but it is the regression test for #322, a browser left running, and it costs nothing.

### What must stay, and why (the misses)

The whole table stays: the token, the Host, the Origin (`null` and an `https` origin among them), a preflight request, and the headers on every refusal. Faults it would catch that nothing coarser sees:

- A guard that admits `localhost:<port>`, which opens the door to DNS rebinding.
- An Origin check that lets `null` through.
- A refusal that comes back without the content policy.

Three cases are missing and should be added **as rows of the same table**, not as new tests:

- A request with no Host header.
- `[::1]:<port>` and `127.0.0.1` without a port.
- A host with a different case or a trailing dot.

`browser_opener` is held by `the_default_browser_is_opened_by_a_program_handed_the_address_whole`: on Windows, `cmd start` cut the address at the first `&` (#408). Keep it.

### Stakes

The token and the Host/Origin check are all that stops another website from POSTing `update`. That would start a refresh, which means requests to GGG through the daemon. The rate limiter and the rule that a plan may only send what it lists (C38) bound the damage, but the rate-limit standing is the project's most valuable asset. A broken guard would go unnoticed: nothing a user sees changes. Whatever traffic it allowed could not be taken back.

### Diagnosability

Excellent: about 330 lines of source under a table whose rows name themselves, and it runs in 0 s.

### Churn and lock

The crate has had 5 commits, all since 2026-11-28: source +374 / −24, tests +211 / −0. Nothing in its tests pins how it is built.

### The trial that would settle it

Add `crates/acquisition-loopback/src/lib.rs` to `.cargo/mutants.toml`. Today the weekly mutation run does not cover it. Expect about 40 faults and minutes of running. Every fault it misses becomes a row in the table. Note too that `acquisition-cli/tests/web.rs`, `c138_the_listener_answers_its_own_pages_alone`, repeats this table for `acq web`. That copy goes when the `acq web` pages are retired (the "Not doing" line in `decisions/frontends.md`).

### What was read

Both files, whole.

---

## 3. `acquisition-desktop` (`acq-desktop`, the program and its page)

### Verdict

- **Fit: partial.**
- **The number that matters:** about 1,200 lines in about 10 browser tests could become one seeded walk through the page. About 2,500 test lines must stay. How much time the walk would save is unknown.
- **Main risk:** the page script's timing rules (one ask in flight, text never rewritten while a person types, no older answer drawn). They break only when one particular request is held at one particular moment, and a random walk that does not hold requests misses them silently.

### What the first layer would be

The program's boundary is a process: `acq-desktop --no-window` serving nine routes under the token, and a page in a headless Chromium. Its tests are 4,771 lines in 6 files:

| File | Lines | Tests | What runs |
| --- | --- | --- | --- |
| `tests/window.rs` | 3,431 | 29 | 24 page-behaviour tests and 5 tests of the browser harness itself, all with Chromium |
| `tests/update.rs` | 350 | 6 | the refresh routes against a real `acqd` and the mock GGG; no browser |
| `tests/launch.rs` | 386 | 3 | a stand-in browser script; no Chromium |
| `tests/served.rs` | 252 | 2 | HTTP requests and a scan of the world's files; no browser |
| `tests/harness/mod.rs` | 342 | 0 | the test harness |
| `tests/main.rs` | 10 | 0 | ties the files into one test binary |

There are also 3 tests inside the source (53 lines). The page tests rest on one oracle: what the page draws (rows, card, tabs) is compared with what `POST /ask` answers for the address the page holds. That makes a generic detector possible:

- **One seeded walk.** From a seed, pick acts among the page's controls: click a place's head, type in an input, use the arrow keys and Enter, scroll, choose a league, add, switch or close a search, pick in a finder, reload. After each act, wait until the page settles. Then check that the page's rows, card and tabs equal the `/ask` answer for its address, and that the page logged no error. The seed and the list of acts are printed on failure. Size: about 300 lines, one or two browser runs. It reuses the existing oracle helpers (`in_view`, `answered`, `card_answered`, `tabs_answered`).

### What could go (enumerated, subject to the trial)

These are the tests in `tests/window.rs` whose whole check is "the page draws what `/ask` answers" (about 1,200 lines). The walk replaces them:

- `the_rows_in_view_are_those_the_window_answers`
- `a_reload_draws_the_same_search_and_pick_and_the_rows_at_the_pick`
- `a_heads_click_toggles_it_and_the_keys_move_the_pick_into_view`
- `a_group_opens_at_its_heading_and_a_site_filter_draws_the_rows_the_window_answers`
- `a_league_chosen_from_the_chooser_draws_the_rows_that_fill_the_view`
- `a_stat_is_picked_by_the_finder_bounded_grouped_and_kept_through_a_reload`
- `a_column_is_added_by_the_heads_finder_kept_through_a_reload_and_removed_by_its_control`
- `what_the_list_leaves_out_is_said_over_it_and_gone_with_the_line`
- `a_searchs_tab_is_reached_shown_and_named_by_the_keys`
- most of `searches_are_added_switched_named_and_closed_by_their_tabs_and_kept_through_a_reload`. Its rename by double-click, Enter and Escape is keyboard detail that needs a scripted case.

Nothing in `update.rs`, `launch.rs` or `served.rs` goes.

### What must stay, and why (the misses)

**Timing in the page script.** These tests hold a request on purpose to create the moment the fault needs. A walk without holds does not reach that moment.

- `text_typed_while_an_ask_is_held_is_never_rewritten`
- `an_answer_the_page_cannot_draw_does_not_strand_the_text_typed_meanwhile`
- `a_heading_keeps_the_focus_and_an_input_typed_in_outlives_its_groups_closing_answer`
- `a_finders_later_ask_stands_escape_empties_it_and_an_entry_that_cannot_be_picked_adds_nothing`
- `a_switch_of_search_lets_go_all_the_page_held_of_the_one_before`
- `keys_typed_as_a_search_is_added_stay_out_of_the_new_search`
- `a_click_refreshes_the_league_shown_and_no_older_answer_of_the_round_is_drawn`

**Things only the user's eyes would catch.** These have no oracle to compare against:

- `the_document_never_scrolls_and_each_pane_does`
- `a_cell_cut_short_shows_its_whole_text_as_its_tooltip`
- `a_picked_items_card_draws_its_blocks_by_kind_and_its_art_once_loaded`, which also checks that no request reaches GGG's image server (C140)
- `the_refresh_draws_the_rounds_lines_and_its_button_is_stop_while_the_round_is_open`
- `a_login_alone_opens_the_window_saying_what_the_store_holds_and_the_first_step`

**Security.** `the_hostile_names_are_drawn_as_their_own_characters`: a tab name or note holding `<script>` must be drawn as text. A page that ran it would hand the token to that script, and with it `POST /update`, which starts requests to GGG. `served.rs`'s `each_served_script_owns_one_thing` backs this up: a scan with no browser for `innerHTML`, browser storage and cookies, and a check that only `ask.js` makes requests.

**Things that must never happen.** No walk of the page can see these:

- `served.rs`, `the_world_is_as_it_was_before_the_window_read_it`: every file of the store, the user's intent (C35) included, is unchanged byte for byte after the window has run.
- `update.rs`, `a_window_never_clicked_reaches_no_daemon`: no daemon contact, and so no request to GGG, without a click (C232 and C233 name it).
- `update.rs`, `stop_refuses_a_refresh_of_another_account`: a page cannot cancel a job it did not start.
- `update.rs`, `a_click_in_a_window_from_before_an_update_says_so_and_reaches_no_daemon`.

**The program's lifetime.** `launch.rs`, all 3 tests: a window that never closes, a browser left running out of sight (#322), a browser profile left behind. These are rare paths that are hard to see from outside, and the risk is a hidden process on the user's machine.

**The detector's own trust.** The 5 harness tests in `window.rs`:

- `a_page_that_threw_fails_its_test_as_the_test_ends`
- `a_page_that_cannot_load_its_own_asset_ends_its_wait_at_once_naming_it`
- `an_ask_sent_at_once_after_a_hold_is_asked_for_is_held`
- `a_hold_asked_of_a_page_not_opened_to_hold_is_refused`
- `a_test_cannot_switch_the_interception_on_itself`

They prove that the first layer itself cannot pass falsely. The walk depends on them.

### What the page's own script has for tests

The page's 1,368 lines of JavaScript (`ask.js` 234, `draw.js` 724, `find.js` 147, `listen.js` 163, `update.js` 100) have no unit tests. That is by ruling: C187 calls for a check driven by a browser, and "Not doing" refuses Node or a bundler in the gate. Their only tests are the 24 page tests above and the lexical scan in `served.rs`. The script holds real logic: the order of asks, edits that merge, Try again, an older finder answer retired, rows drawn only near the view. So the browser tests here are not a slow copy of the rules crate's tests. They are the only detector for this code. **What they hold that the rules crate cannot:** how acts are ordered and merged on their way to `/ask`; the focus and the text selection; rows placed at index × row height in the scrolled list; the layout; markup kept from running; the art requests; and the timer of the Update button.

### Stakes

- The program opens the store read-only and writes nothing. The test that leaves the world byte for byte unchanged is what proves that for the user's intent, which cannot be fetched back from anywhere.
- Update starts real requests to GGG through the daemon. The daemon's choke point protects GGG whatever the page does, but if the page clicked Update by itself, or another site could reach the routes, the result would be unrequested traffic under the user's account.
- Worst unnoticed and not undoable: a lost annotation, or traffic. Worst unnoticed and undoable: a mis-drawn list, which a reload or `acq search` corrects.

### Diagnosability

Good where the oracle applies: a failure prints the page's rows next to `/ask`'s. The harness fails a test whose page threw an error, with the page's own words. A wait that stands too long says what it waited for and what the page threw. An asset that failed to load is named. Holds make the timing tests deterministic by construction. A seeded walk would add the seed and its list of acts. Its failures would point at a whole sequence rather than one named rule, so an agent would shrink the sequence before reading the script.

### Churn and lock

The crate is three weeks old (first commit 2026-11-29): source +3,340 / −512 lines (page files included), tests +5,421 / −650 lines.

- Feature commits carry 1.5 to 4 times their size in test lines: `99e70227c` Update (+297 source / +615 test), `907467639` card (+60 / +268), `394781f53` browser end (+42 / +150).
- The test-only churn is the browser harness: `ce7508103` (+119 / −126), `8a0ba5653` (+67 / −12), `2c2bf2e1c` (+102 / −47 against 28 lines of source).
- No test in this crate reaches anything private. The lock is to the page's DOM: its ids, classes and `Drawer.view()`. A change to the markup touches every page test that reads it by selector.

### Time

The crate sums 115 s over 43 tests, the largest share per line of source in the workspace.

- **Launch tests:** much of their time is the program's own fixed timers. `GRACE` is 2 s; `ASKED` is 5 s. `the_window_ends_when_its_page_has_gone_and_not_at_a_reload` (9.6 s) sleeps 1.2 + 1.2 + 4 s and then waits for the browser to end. `a_browser_that_does_not_end_when_asked_is_ended_all_the_same` (7.1 s) waits out `ASKED`. Fewer runs would not shorten these. Shorter timers for tests would, at the price of a setting kept only for tests.
- **Refresh tests:** the two in `window.rs` (5.9 s and 9.3 s) run a real `acqd` against the mock.
- **Page tests:** each starts a world with a 1,200-item tab, the program and a Chromium. How much of each test is start-up and how much is the scenario is **unknown**; per-test timings beyond the slowest five would settle it. If start-up is most of it, one walk replacing ten tests saves roughly ten start-ups. If not, the walk is about as slow as the tests it replaces.

### The trial that would settle it

1. **Plant faults in the page script by hand**, since cargo-mutants does not mutate JavaScript. Plant about 20 in a scratch branch, for example:
   - let a second ask fly while one is in flight
   - write an input's text while an edit of it waits
   - add 1 to the row's top position
   - draw an older finder answer
   - drop the `textContent` escaping
   - fire Update on page load

   Run them against (a) the current 24 page tests and (b) a prototype of the seeded walk (about 300 lines) together with the tests listed as "must stay". If (b) catches what (a) catches, the ten oracle tests go.
2. **In the same run, record per-test timings** to see how much of each page test is start-up.

About two days of work.

### What was read, sampled and not opened

- **Read whole:** `src/main.rs`, `tests/served.rs`, `tests/main.rs`, `src/page.rs` (head), the headers of the five page scripts, `tests/window.rs` lines 1–360, 590–870 and 1960–2200, the docs of `tests/launch.rs` and `tests/update.rs`, and the tests `a_window_never_clicked_reaches_no_daemon` and `a_click_in_a_window_from_before_an_update_says_so_and_reaches_no_daemon`.
- **Sampled:** `src/launch.rs`, `tests/harness/mod.rs`.
- **By name only:** the other page tests in `window.rs`.
- **Not opened:** the bodies of `draw.js`, `listen.js`, `find.js`, `update.js` and `page.css`; the shared browser harness `acquisition-client/tests/harness/browser.rs` (1,017 lines).
