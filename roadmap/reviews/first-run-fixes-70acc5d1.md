70acc5d12 — The fix round’s done-when does not fully hold. The stale-offer fix lacks an independent regression pin.

## Findings

- **P2 — `crates/acquisition-desktop/tests/first.rs:285–318` (shapes 1, 2).** The browser test changes both the revision and the displayed policy description, so removing `revision` from the redraw comparison and restoring the old click handler would still pass. Have another client write a policy for Hardcore while Standard remains visually unchanged, then check that the old button is replaced and the new button posts the offered revision. The test also claims to click the replacement but never does. Ordinary concurrent use can produce this input. The production fix appears correct.
- **P3 — `crates/acquisition-desktop/tests/first.rs:268–282` (shapes 2, 10).** The replacement layout test checks horizontal containment and wrapping but leaves vertical scrolling untested. A chooser with `overflow: hidden` and enough leagues to put the last button below the pane could pass. Populate it beyond its height and establish that the last offer can be reached by scrolling. This affects narrow windows with many leagues.
- **P3 — `crates/acquisition-desktop/src/main.rs:391` (shape 3).** `Bar::refused` still documents the removed `words` field. A maintainer following that comment would read a missing field from every refusal. Name `error` and the additional structured fields of a refused keep.

## Cases the brief accepts

- Existing narrower policies stay narrower, with their scope now shown before the click.
- Console character look-ups remain omitted to conserve requests.
- Refreshes found elsewhere are observed without extending their authorization.
- Closing the window leaves submitted daemon jobs running.
- The commit explicitly declines the restart finding and explains why continuation of the window’s own authorized refresh is safe. That satisfies the fix-round reporting requirement, although the original brief excludes this behavior.
- Startup refusals, Sign in wording, policy editing and the blind seat remain outside this round.

## What I did not check

Execution, browser behavior, gate statuses and test counts — **not verified**, as requested.

I found no new HTTP path or bypass of the daemon’s rate-limit choke point.

## Nitpicks

The stale field comment and the missing vertical-scroll assertion are nitpicks in practical severity.

## Brief and review process

The brief should distinguish a refresh whose daemon absence ended the window’s watch from one whose daemon was replaced while the watch remained open.
