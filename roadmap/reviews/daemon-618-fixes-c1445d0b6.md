`c1445d0b6` — The fix round accounts for all five earlier findings, but its done-when falls short on persisted-index compatibility and diagnostic redaction.

## Findings

- **P1 — `crates/acquisition-store/src/index.rs:104` (shape 1).** Making `Forgotten.username` mandatory makes an index written by the preceding build unreadable. A persisted `forgotten` row containing only `uuid` and `facts_file` now fails deserialization of the entire index, including every listed account. This also turns the deferred cross-account write risk into an upgrade path without a filesystem fault. Accept the previous representation, preserve its file reservation, and redact its known UUID and filename even when its username is unavailable. Pin the previous build’s actual representation. **Persisted input, anyone who forgot an account using the preceding build.**

- **P2 — `crates/acquisition-verbs/src/diagnose.rs:330` (shapes 1, 2).** The renamed-account fixture omits the original login line that still discloses the account’s former name. Log in as `Carla#9012`, rename to `Carol#9012`, sign in again, then forget the account. The retained log can contain `logged in as Carla#9012`, while the redactor knows only `Carol#9012`, `Carol` and `Carla_9012` alongside the UUID. The original name survives in the public diagnosis. Cover the actual login history in the fixture and redact historical identities in retained diagnostic material. **Persisted log and upstream account rename, uncommon real-account use.**

- **P3 — `crates/acquisition-desktop/tests/login.rs:138` (shape 10).** The desktop assertion repeats the shared refusal wording already held by the verbs login golden. Changing that wording requires another desktop edit even when the adapter still delivers the correct explanation. Keep the desktop assertion on delivery of the opening explanation and sign-in action, leaving the shared wording to its golden. **Test maintenance only, every rewording.**

## Cases the brief accepts

- A disabled keyring leaves its entry untouched when the account is forgotten.
- A refused keyring clear keeps the account listed for retry.
- A legacy account without a UUID requires another login before forgetting.
- Account files remain in place without a new backup.
- Forgetting remains a terminal operation with no MCP tool or window button.
- The earlier unreadable-index fault and directory-sync retry wording are explicitly deferred with reasons. The new compatibility failure above changes the former’s exposure.

## What I did not check

Execution, mutation-test results, fixture regeneration and gate status — **not verified**, as requested.

## Nitpicks

The duplicate desktop wording assertion is a nitpick. The disclosure after a rename is uncommon but consequential for a report intended for public posting.

## Brief and prompt

The brief’s older-index compatibility requirement would be stronger if it named the persisted representation from the immediately preceding build. The fix-round instructions otherwise made the review scope clear.
