`dd001e36e^..6e0fd2c26` — The brief’s structural done-when lines hold, but the implementation leaves two account-safety defects and three narrower faults.

## Findings

- **P1 — `crates/acquisition-verbs/src/diagnose.rs:312` (shapes 3, 7).** Forgetting removes an account from the source of diagnostic redactions while the daemon continues to log its username. Forget Alice#1234, then run `acq diagnose` with no journal entry naming Alice and no refresh-failure mark. The log contains `forgot Alice#1234`, and the redactor has lost the name, potentially its UUID and its filename too. The README invites posting this output publicly. Redaction must cover identities retained in diagnostic material after forgetting, independently of account selection. **Persisted input, ordinary real-account use.**

- **P1 — `crates/acquisition-daemon/src/daemon/kinds.rs:739` (shape 7).** An unreadable index still makes a login bind an unrecognized UUID to the username-derived facts file before recording the profile. Forget A, restart, then let B log in under A’s former name while the index read fails. B’s profile can land in A’s retained file before the login fails. The new ownership reservation protects only successful index reads. Refuse the recording when ownership cannot be established. **Persisted input and an upstream profile, rare filesystem failure combined with name reuse.**

- **P2 — `crates/acquisition-verbs/src/frontend.rs:588` (shapes 1, 6).** The window presents a mutating command as a way to list choices. Open the window over Alice and Bob, forget Bob elsewhere, then follow the still-visible `acq accounts forget` instruction. It immediately logs Alice out and forgets her. The window retains its original opening explanation. A command advertised as listing choices must remain observational when the account count changes, or the instruction must explicitly warn about the sole-account behaviour. **Client input, real users with a window left open during account maintenance.**

- **P2 — `crates/acquisition-verbs/src/fault.rs:373` (shape 3).** After forgetting the last account, the empty-index refusal still says “no account's store in …” although both files may remain there. Forget the sole account and open the window or request tabs. Describe the absence of listed accounts and retain the sign-in remedy. **Persisted input, every user who forgets their last account.**

- **P3 — `crates/acquisition-daemon/src/daemon/login.rs:693` (shapes 1, 6).** With the keyring off and a directory-sync failure after index replacement, the answer promises that retrying with the keyring on clears the entry, although the account may already be unlisted and the retry refused. Make the retry conditional on the account still being listed and explain recovery otherwise. **Persisted input, rare filesystem failure.**

## Cases the brief accepts

- A disabled keyring leaves its entry untouched while the account leaves the list.
- A refused keyring clear leaves the account listed for retry.
- A legacy entry without a UUID requires another login before forgetting.
- Account files remain on disk without a new backup. Forgetting provides neither deletion nor space reclamation.
- No MCP tool or window button is added.

## What I did not check

Execution, mutation-test failures, fixture regeneration, README tour and gate status — **not verified**, as requested.

## Nitpicks

The keyring-off retry wording is a nitpick given the combination of failures required. The cross-account write risk is consequential despite its rarity.

## Brief and prompt

The brief’s instruction that only `facts_for` and `record_login` read forgotten ownership overlooks diagnostic redaction. The prescribed bare command in the window also assumes the account count stays unchanged until the reader runs it.
