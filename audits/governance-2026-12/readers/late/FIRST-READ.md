# First read, before any earlier look under `audits/` or another branch

Written from `git log`, the two ledgers, `HISTORY.md`, the registry,
the seat skill and the 604 issues, before opening any file under
`audits/`.

1. The brief's premise needs narrowing. The owner did not first sit at
   the desktop window on 2026-12-22. He sat at the prototype on
   2026-11-27, at the window for "about a minute" on 2026-11-29, and
   again on 2026-11-30, each time over his own full store. What was new
   on 2026-12-22 was the state of the world: a new account and an empty
   computer.
2. What he met there was on the record at least four times before:
   #189 (2026-11-08, a blind seat, for `acq web`: "stuck on day one"),
   #302 (2026-11-21), #480 (2026-12-07, answered with a sentence naming
   a terminal command), #585's comment and #589 (2026-12-16), and the
   close of #581 itself, eight hours or so before the sitting ("the
   policy is still set at a terminal"). So this looks like a late
   decision to act, not a late detection.
3. The seat skill says a seat sits "after each step of the desktop
   window before the owner sits at it". `SEAT-LEDGER.md` has no window
   seat after 2026-12-01; #578, #579, #580 and #581 closed after it,
   and #580's close promises a seat that I cannot find.
4. The seats at the window ran on a copy of the owner's collection with
   no daemon, so a new account was outside what they could see.
5. No outside person has reported a fault in the Rust tool: every
   issue's author is the owner's login, and the one comment by another
   login (#104) offers a service. `trigger:user` is a forecast.
6. The first use of `acq web` in a real browser (2026-10-25) found that
   no form on it could post. The tests' client sent the header a browser
   does not.
7. The loops that run on every change (tests, gate, cold review) read
   the change; the loops that read the product in a state (seat, live
   run, sitting) run when a session or the owner thinks of them.
   Live runs stop after 2026-12-13 though the limiter changed on
   2026-12-22.

What I expect to check next: the seats' briefs and reports at the
window, the sitting records, the whole review and the meta review for
what they found that daily loops had passed.
