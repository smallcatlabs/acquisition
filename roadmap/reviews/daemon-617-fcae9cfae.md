805db258b..fcae9cfae — The brief’s four done-when conditions hold on static inspection, with two error-path findings.

### Findings

- **P3 — `crates/acquisition-verbs/src/login.rs:91,416` — Shape 2.** A successful daemon answer missing `login_uuid` produces an error that the window treats as transient, leaving the completed login pending indefinitely. A repeated `login_ok: "alice", pending: false` answer without the ID keeps the dead link visible and polling active. Treat a malformed terminal answer as terminal and pin the window’s resulting state. Only a hand-made or defective daemon answer reaches this case.
- **P3 — `crates/acquisition-verbs/src/login.rs:94,411` — Shape 7.** The login identity now comes from the flow result, but its keyring warning still comes from the headline session. If Alice signs in successfully and logs out before polling, leaving Bob as the sole session with a failed keyring save, Alice’s login receives Bob’s warning. Only attribute a keyring warning to the signed-in account when its identity matches. This pre-existing fault requires a rare logout race and differing keyring outcomes.

### Cases the brief accepts

- A terminal login can overtake a window’s pending login because the protocol carries no login number.
- Builds on opposite sides of the wire change replace or report each other through the contract revision handshake.

### What I did not check

Gate exit statuses, compilation and test execution — **not verified**, as instructed.

### Nitpicks

Both findings concern unlikely cases. The missing-ID case requires malformed daemon output. The keyring case requires competing session changes during the polling interval.

### Brief, plan and prompt

The supplied clarification resolves the issue’s options and makes the authorized wire change unambiguous.
