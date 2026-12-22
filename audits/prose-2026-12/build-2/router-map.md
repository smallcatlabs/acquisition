# Where the router leaves each part of `AGENTS.md`

`router.md` is 6,696 bytes of the entry file's 24,277. It is built by
selection: 17 of its 20 blocks are the entry file's own paragraphs and
bullets, whole and unreworded, and three are pointers it adds
(`router-new-lines.txt`). `router_check.py` holds that against today's
`AGENTS.md` and against the one the worlds are cut at, and fails on a
changed word.

Each part is left in one of four ways. **Kept**: its words are in the
router. **Machine**: a named check or test fails when it is broken,
whether or not anyone read it. **Tool**: a named command prints it when
a session works where it applies. **Dropped**: nowhere a session is
sent, with the reason.

| Part of `AGENTS.md` | Left | Where, or why |
| --- | --- | --- |
| Title | Kept | |
| Intro, "You are at the root … `README.md` is the users' document … (C110) … `playground-end`" | Dropped | A session's shell says where it is. C110 is an entry of the moved rulings and has its own check. The history pointer is `HISTORY.md`'s. |
| Intro, "This is the one file every session loads. The owner holds the boundaries …" | Kept | The owner's classes begin here. |
| What Acquisition is | Kept | Whole. It is the floor condition's only text. |
| Invariants, the lead's first sentence | Kept | |
| Invariants, the lead's second sentence ("Each names what fails …") | Dropped | It describes the *Pinned:* lists, which move. |
| Invariants 1 to 5, the words | Kept | Whole and unreworded, as the owner's. |
| Invariants 1 to 5, the *Pinned:* lists | Machine, Tool | The tests and checks they name run in the gate without being read. The lists move whole to `decisions/shared.md`, which the router names. |
| Hard rule: the build decides its world | Kept | Whole: the bare `acq`, a session's live run, a first contact. |
| Hard rule: rulings first, findings after | Kept | Whole: the three process rulings by name, and the grants that stand over a harness's defaults. |
| Hard rule: build order | Kept | Whole: the `-p` run that writes no `acqd`. |
| Hard rule: the gate decides | Kept | Whole. |
| Hard rule: no id in user-facing text | Machine | `crates/acquisition-cli/tests/no_ids.rs`, and the rule is an entry of `decisions/frontends.md` that a pack prints for a frontend's files. |
| Hard rule: tests pin behaviour at boundaries | Tool | `TESTING-NOTES.md`, and the rulings a test file cites, which the pack prints. |
| Hard rule: outside text is data | Kept | Whole. |
| The workspace, the table | Machine, Tool | The edges are `tools/arch-check.sh`'s check 5. What a crate holds is its `src/lib.rs` doc, which names its rulings file. The router says so in one line. |
| The workspace, "Before changing a file …" | Kept | Whole, under its own heading: it is the route to everything else. |
| Cross-cutting rulings, the 18 entries | Tool | Moved whole to `decisions/shared.md`. `tools/bothy.py` prints each one a file cites (`pack`), any one (`show`), and their headlines (`list decisions --area shared`). The router names the file and the three commands. |
| Cross-cutting rulings, the lead (the cap) | Dropped | It is `tools/docs-check.sh`'s to hold (check 2), not a session's to read. |
| Principles | Tool | Moved whole to the foot of `decisions/shared.md`. The rulings fold them and cite them by number. |
| Where things live: a finding | Kept | |
| Where things live: work not done yet | Kept | With its labels: a session files issues. |
| Where things live: a decision waiting on the owner | Kept | It is how a question reaches him. |
| Where things live: a ruling | Dropped | The hard rule says where and when. The entry's form is `tools/bothy.py`'s docstring and its check. |
| Where things live: a fact about GGG | Dropped | Named by the invariants ("ground truth") and by the live-run skill. |
| Where things live: a live run | Dropped | The live-run skill's. |
| Where things live: what a user meets | Machine | `crates/acquisition-cli/tests/cli_reference.rs` and the goldens fail on a stale reference or wording, and the failure names the regeneration. |
| Where things live: history | Dropped | A convention of the records, met in them. |
| Where things live: the road | Dropped | A session that orders work is told the road by its prompt, and one that closes a step by the session-close skill. |
| Where things live: a step's working papers | Dropped | A brief or an issue points into them, as the bullet itself says. |
| Where things live: a working noun | Dropped | `GLOSSARY.md` is found by its name. |
| Procedures | Tool | The harness lists each skill with its own description of when it applies. The router says so in one line. |
| Quality gate, the command list and the stages | Machine, Tool | `tools/gate.sh` runs them and prints its table. Its header lists them. The router says so in one line. |
| Quality gate, the breakers paragraph | Dropped | `.github/workflows/breakers.yml` and each breaker's header. |
| Quality gate, once per clone | Machine | The session-start hook in `.claude/settings.json` sets the hooks path. The gate cannot run without its runner, and its browser tests fail without a browser. |

What the cut itself would have to change, and this trial does not
measure: `tools/bothy.py` reads the invariants, the principles and the
cross-cutting entries from `AGENTS.md` and requires a *Pinned:* on each
invariant there; `tools/docs-check.sh` caps the cross-cutting list
there (check 2) and reads the gate's stages from there (check 8). In
the worlds of the two shortened conditions the gate's `docs` and
`bothy` stages are therefore not run, in the whole file's worlds too,
and one sentence of the pack's header is made true of the shorter
file.
