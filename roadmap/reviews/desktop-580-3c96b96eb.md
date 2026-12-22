`358f0c707^..3c96b96eb` — The brief’s done-when is not fully met. Two user-visible cases remain.

## Findings

- **P2 — `crates/acquisition-verbs/src/refresh.rs:1389`, shape 1.** The report promises that Update says what remains in the found refresh’s league, although Update acts on the league currently selected. An agent refreshes Standard while the window shows Hardcore. After success, following the report refreshes Hardcore. This affects ordinary multi-league accounts. The guidance must tell the user to select the reported realm and league before clicking Update.
- **P2 — `crates/acquisition-desktop/src/main.rs:471`, shape 2.** A refused Update with no league selected bypasses discovery entirely. Open the window at the league chooser, start an external apply after its first reading, then click Update before anything lands. The client receives the refusal without the open refresh or its Stop. The verbs test covers a policy refusal, which takes a different path. Every genuine Update click must perform the observation promised by decision 3, including this refusal. This is reachable during ordinary first use.
- **P3 — `crates/acquisition-mcp/src/describe.rs:19`, `crates/acquisition-cli/src/cli.rs:432`, `crates/acquisition-mcp/src/server.rs:938`, shape 1.** The descriptions promise child counts more broadly than the daemon’s list supplies them. A completed apply retained on disk from a previous daemon lifetime has a status under the new daemon but no listed children. `children_of` consequently omits `children`. This affects ordinary historical lookups after restart. Qualify the promise on both surfaces and regenerate their references.
- **P3 — `README.md:125–129`, `crates/acquisition-verbs/src/refresh.rs:1025–1026`, shapes 1 and 3.** The README omits accepted Update as a way reports disappear and implies discovery even for refreshes completed between looks. The round’s documentation still quotes the superseded rule that an unwatched window asks the daemon nothing. Describe the discovery and clearing conditions consistently. These are wording defects encountered by users and maintainers.

## Cases the brief accepts

- A refresh completed between observations leaves its landed facts visible without a bar entry.
- Intent-only writes trigger no discovery, preserving the daemon’s idle exit.
- A failed discovery adds nothing and waits for another qualifying observation.
- Ledger-only status answers omit child counts.
- Found refreshes omit submitter-only information about spent work, changes and remaining requests.
- Reports remain until dismissal or an accepted Update, so the collection can grow during a long unattended session.

## What I did not check

Execution, gate status, browser behavior, idle timing and the MCP first-turn byte bound — **not verified**, as requested.

## Nitpicks

The stale round documentation is a nitpick. The historical status wording is minor, although the underlying case is routine.

## Brief and review prompt

The brief should distinguish an Update refused before league selection from one refused during planning. Its discovery requirement covers both, while its test guidance leaves that distinction implicit.
