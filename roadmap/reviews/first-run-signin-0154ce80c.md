0154ce80c3bb792dc29add725a0afa0b143c7a2c — the four stated goals partly hold; the timeout wording promises more than the daemon enforces.

- **P3 — [crates/acquisition-verbs/src/login.rs:290](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-verbs/src/login.rs:290), shape 1:** “after 5 minutes this gives up, and you can start again” describes a deadline for the whole sign-in, but only the browser callback has that deadline. Concrete case: valid upstream OAuth input arrives just before five minutes, then keyring recording waits on an unanswered OS prompt; the window continues showing this sentence with Sign in disabled beyond five minutes. Token exchange and profile lookup also occur after the callback timer ends. This affects real accounts using ordinary sign-in, whenever recording extends past the advertised limit. The wording must identify five minutes as the browser-answer deadline and avoid promising that the entire pending flow ends then; update the shared wording and its fixture.

- Cases the scope accepts: the pending sign-in still has no Cancel or Start again control; the commit requests advance notice of the limit.
- Cases the scope accepts: clicking the fallback link can use the desktop window’s separate browser profile; the system browser remains the automatic first route.
- Cases the rulings accept: keyring recording can wait for a person’s response under C148. The finding concerns the promise printed during that wait, not adding a deadline.
- Cases outside this change: the report’s aborted browser-pane submissions remain unexplained; the commit does not claim to repair them.

- What I did not check: execution, gate results, test counts and actual browser navigation are **not verified**; the review was read-only. I inspected the diff, affected callers, fixture changes, applicable rulings and checklist rows.
- Nitpicks for unlikely cases: none; the finding is wording-only but concerns a real-account flow.
- Prompt/plan: there is no separate done-when specification, so I treated the commit message’s four bullets as the acceptance criteria.
