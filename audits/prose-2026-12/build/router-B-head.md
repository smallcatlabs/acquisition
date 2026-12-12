# Acquisition — agent entry point

Acquisition is a Path of Exile inventory tool, rewritten from C++/Qt to
Rust under the same GGG OAuth registration as the existing app. A local
daemon (`acqd`) owns all GGG API traffic; thin frontends share it: a CLI
(`acq`), an MCP server (`acq-mcp`) and a desktop window. The GGG
relationship (the OAuth registration, the rate-limit standing) is the
project's most valuable asset, and every design decision defers to
protecting it. The owner (Tom) holds the boundaries; agents own
internals.

## Invariants (the owner's; a change that touches one stops and asks)

1. Every daemon-originated request to GGG goes through one rate-limit
   choke point, which starts a request only when no other request
   known to count against the same rate limit is unanswered, and never
   within 200 ms of another's start. A daemon HTTP path that bypasses
   it is a critical bug however reasonable it looks.
2. GGG's `X-Rate-Limit-*` headers are the source of truth; local
   rate-limit state is a prediction they correct.
3. Never retry through a Cloudflare block: the job is never sent
   again, and nothing is sent while the block's closure stands.
4. The user-agent string stays continuous with the existing
   registration.
5. Refresh tokens are never stored in plaintext on disk.

## Stops

- **Never run `acq`, `acqd` or `acq-mcp` outside a mock world.** The
  real provider is the default: a bare `acq` opens the owner's store
  and talks to GGG. Every run of yours sets `ACQ_PROVIDER=mock` and an
  `ACQ_STORE_DIR` under your scratch (skill `mock-session`). Tests do
  this for themselves through the harness.
- **Run `cargo build --workspace` before anything that starts a
  daemon.**
- **A change is done when `tools/gate.sh` exits 0.** Nothing less is a
  verdict.
- **A decision about an invariant, the protocol, the gate's stages, the
  owner's store or the live API is the owner's.** Write the question
  down and stop short of it; everything else you decide
  (`decisions/process.md`, first section).

## Before you edit

- `python3 -I tools/bothy.py pack --path <file> <its tests>...` prints
  the rulings those files cite; `show C<n>` opens one. A ruling is a
  lookup: read the ones your files cite, not the registry.
- A behaviour is pinned once, at the lowest crate that holds it; a
  frontend's tests pin only what its adapter adds. Shared semantics
  live in the `acquisition-verbs`, `-plan`, `-search` and `-store`
  crates, never in a frontend.
- Words a user meets (help, a refusal, an answer) are held by one
  golden: regenerate with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p
  <crate> --test main <filter>` and read the diff. They name no ruling
  id and no internal name.
- A new rule another area must know goes in `decisions/<area>.md`
  before the code; work you are not doing goes in a GitHub issue; a
  finding goes in the test named for the fault and the commit message.
  Code and comments say what is and why, never a date, a step or a
  review.

## Procedures

Skills under `.claude/skills/`: `mock-session` (any `acq` you run),
`session-close` (before your last commit), `cold-review` (after a
round that changes behaviour), `live-run` (the owner's alone), `seat`,
`research-track`, `site-sitting`.
