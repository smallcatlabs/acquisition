f32dcf420^..893d7477a — The brief’s done-when does not fully hold.

## Findings

- **P2 — `crates/acquisition-verbs/src/refreshes.rs:132`, `crates/acquisition-verbs/src/refresh.rs:1419–1444`.** A replacement daemon can advance a resumed refresh without another click. If the original daemon stops and another starts between readings, the window still considers the persisted job its own. Its successful result reaches `go_on`, which submits the next round. The conversion to a found refresh requires the window to have observed the daemon absent long enough first. Preserve the rule that a resumed job cannot authorize another round, including a restart between polls. A real account can meet this during a daemon restart while downloading.

- **P2 — `crates/acquisition-desktop/src/page/update.js:107–109,247`.** The page can silently substitute a newer policy revision for the one a league button was offered at. Start with Standard offered at revision 0, write a narrower Standard policy from another client, and let the idle reading complete without changing the league list. The existing button survives because its comparison omits the revision, but its click sends the new revision from `said.first`. The stale click therefore succeeds instead of conflicting. Bind the revision to the rendered offer and replace that offer when its revision changes. This affects ordinary concurrent use with a terminal or agent.

- **P2 — `crates/acquisition-desktop/src/main.rs:784–791` (shape 7).** The keep refusal discards the verbs’ structured failure document after constructing it. A client posting a stale revision gets `refused.kind` and `refused.words`, losing the conflict’s revision and other structured fields. Preserve the one refusal document required by C168, with window-specific wording supplied through the existing rendering boundary. Every conflicting desktop write meets this case.

- **P2 — `crates/acquisition-desktop/tests/first.rs:94–106` (shape 2).** The browser test establishes that an item follows each named head, but never establishes which item it is. Swapping the items of Dump and StashHoarder would satisfy both checks and the empty-plan assertion. Check known fixture items belonging to each location, such as Empyrean Knot and Alpha’s Howl, in the selected league. This is a missing explicit done-when pin, encountered by the test alone.

- **P3 — `crates/acquisition-verbs/src/first.rs:349`, `README.md:135–136` (shapes 1 and 3).** The offer promises every tab and character even when the existing policy keeps less. The committed narrower-policy test supplies a concrete example, Standard with tabs alone. The click preserves that entry correctly, but the player learns the qualification only after committing to the download. Qualify the promise wherever it appears, including the desktop help. A real account with an existing policy and no fetched facts can meet this.

- **P3 — `crates/acquisition-desktop/tests/window.rs:4080` (shapes 2 and 10).** The assertion labelled “the leagues wrap” checks the document and login pane widths before any league button need exist. The retired test measured the actual chooser’s wrapping, width, containment and scrolling. None of the named replacements holds that layout property for the new first-run chooser. Measure the populated first-run pane in a narrow window or explicitly account for the retired property. This is a test gap affecting narrow windows and long names.

## Cases the brief accepts

- Console character look-ups are omitted to conserve requests against the tightest limit.
- An existing narrower policy remains narrower, even when the player picks that league.
- Refreshes found elsewhere are observed without extending their authorization.
- Closing the window leaves already submitted daemon jobs running.
- Startup refusals, Sign in wording, policy editing and the subsequent blind seat are outside this step.

## What I did not check

Execution, browser behaviour, gate exit statuses and test counts — **not verified**, as requested.

The protocol diff against `602c7bb81` is empty. I found no new direct HTTP path or bypass of the rate-limit choke point.

## Nitpicks

The narrow-window replacement pin is a nitpick in practical severity. The narrower-policy wording is also minor, although its example is a supported account state.

## Brief and review process

The brief should distinguish a daemon restart observed by the window from one completed between readings. Its present wording requires both, while the existing restart test exercises only the former.
