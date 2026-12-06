# Give-up 1 — a queue that outlives the daemon: sweep notes

Rows: `giveup-1.tsv`, 218 rows. `goes` 100 rows, 4,568 lines (daemon,
client and protocol crates: 806 production, 1,652 test; the rest is the
store's `jobs` module and its tests, the verbs, the CLI and the MCP).
`may-stay` 118 rows, 7,400 lines, added to nothing.

## 1. Searches

All from the repository root, read-only.

- `git grep -n -e restore_jobs -e evict_tree -e ended_elsewhere -- crates`
  — the brief's starting search: where the stored queue is made and read.
- `python3 -I tools/bothy.py show C6` (and `C45 C27 C50 C25 C83 C133 C134 C111`)
  — each ruling's text and the files that hold it.
- `sed -n 50,74p decisions/daemon.md` — the not-doing line and the retired
  entries.
- `git grep -n -E 'jobs_db|\.persist\(|queue_failure|queue_failed|QueueFailed|trip_queue_failure|stored_outcome|stored_result|stored_job|from_row|JobRow' -- crates | grep -v tests`
  — every production use of the mirror and its reads.
- `grep -rn -E 'daemon_db_path|daemon\.db|jobs::' crates/*/src`
  — every production mention of the queue file and the store's module.
- `grep -rln -E 'acquisition_store::jobs|store::jobs|crate::jobs::(JobDb|JobRow|Persisted|daemon_db_path)' crates`
  — every file that names the store's `jobs` module (19 files).
- `git grep -n -w -e C6 -e C45 -e C27 -- crates tools .github .githooks .claude '*.md' ':!roadmap' ':!audits' ':!HISTORY.md'`
  — the rulings by id in code, tools and documents.
- `git grep -n -E 'Interrupted|"interrupted"|queue_failed|QueueFailed' -- crates`
  — the two closed kinds only the stored queue produces.
- `grep -rn -E 'NoJobOnDisk|Unfinished|PersistedJobs|PersistedSummary|Jobs::Absent|Job::Absent|persisted_queue_text' crates`
  — the frontends' ledger types and their arms.
- `grep -rn -E 'RETENTION|Retention' crates --include=*.rs` — the retention knobs.
- `grep -n -i -E '^(async )?fn [a-z0-9_]*(restart|ledger|on_disk|persist|previous_daemon|successor|restore|survive|recorded|retention|no_daemon)[a-z0-9_]*' crates/acquisition-{cli,mcp,verbs,client,desktop,window,protocol}/tests/*.rs`
  — frontend tests named for the property.
- `grep -n -i -E 'JobDb|JobRow|daemon_db_path|daemon\.db|on disk|ledger|restart|previous daemon|persisted|interrupted|queue_failed' crates/acquisition-{cli,mcp,desktop,window,client,protocol}/tests/*.rs`
  — frontend tests that pass through it.
- `grep -n -E 'evict|left memory|the table|on disk|restart|restored' crates/acquisition-daemon/src/daemon/tests/*.rs`
  and, per helper, `grep -n -E '\b<helper>\(' crates/acquisition-daemon/src/daemon/tests/*.rs`
  — daemon tests outside `queue.rs`, and each helper's callers (a helper
  is `goes` only when every caller is).
- `grep -rn -i -E 'ledger on disk|on disk:|recorded running|no queue on disk|queue on record|resumes them|"persisted"|interrupted|will not run without its queue' crates/*/tests/goldens crates/*/tests/fixtures`
  — goldens and fixtures.
- `grep -n -i -E 'daemon\.db|persisted queue|ledger|on disk|retention|interrupted|resume|restor' CLI-REFERENCE.md MCP-REFERENCE.md README.md GLOSSARY.md TESTING-NOTES.md` and the same over `.claude/skills`
  — words a user meets.
- `grep -n -i -E 'daemon\.db|JobDb|jobs::|persist|restore_jobs|ledger|RETENTION|evict' tools/*.sh tools/*.py .github/workflows/* .githooks/* .config/nextest.toml .cargo/mutants.toml`
  — tools, CI, hooks.
- `grep -n -i -E 'restore|restart|persist|on disk|ledger|daemon\.db|replay|retention|evict|lifetime|successor' decisions/*.md`
  — rulings beyond the eight named.
- Ranges: each item's start line found by `grep -n`, its doc and closing
  brace by a brace matcher over the file (a scratch script, not kept),
  then every row checked again from the written TSV: the line before
  the start is no doc or attribute, the declaring line names the item,
  the last line closes it. `queue.rs`, `entry.rs`, `dispatch.rs`,
  `evict.rs`, `store/src/jobs.rs`, `verbs/src/daemon.rs`, both
  `persisted_queue.rs` and `tests/queue.rs` 1376-3199 were read whole.

## 2. Pins

Tests whose subject is the property (all `goes` in the TSV):

- `crates/acquisition-daemon/src/daemon/tests/queue.rs:1964` `the_queue_and_results_survive_a_daemon_restart` — C6 itself; lines 1826-1838 above it are the retired C6's reason comment (bothy's "Held by" site).
- `queue.rs:2083` `c50_a_lost_logins_profile_fetch_fails_at_restore_and_sends_nothing` — the pin C50's entry names.
- `queue.rs:1863` (C210 at the restore), `:2156` (the restore's probes and parents), `:2295`, `:2344`, `:2374`, `:2416`, `:2610`, `:2623`, `:2664`, `:2955` (the sticky queue-write failure), `:2511`, `:2999` (rows not in memory), `:2695`, `:2920` (C47 on stored rows).
- `crates/acquisition-daemon/src/daemon/tests/evict.rs:1` module doc is C6's second "Held by" site; `:93`, `:181`.
- `crates/acquisition-daemon/src/daemon/tests/dispatch.rs:1077` `c144_a_restart_after_a_failed_record_keeps_the_failure_and_replays_nothing`.
- `crates/acquisition-daemon/src/daemon/tests/exit.rs:1538`, `:1680`, `:1729` — C134's marker against the restore (give-up 2's as well).
- `crates/acquisition-store/unit/tests/jobs.rs` — the table: round trips, `next_id_never_reuses_a_pruned_id`, the prune, the open rows, two C137 store-wait tests on the queue file.
- `crates/acquisition-cli/tests/world.rs:250` `c6_a_daemon_that_cannot_read_its_queue_refuses_to_start` — C6's third "Held by" site.
- `crates/acquisition-verbs/tests/daemon.rs:213` (C45's reason comment and first test), `:273`, `:581`; `crates/acquisition-verbs/tests/documents.rs:1114`, `:1133`.
- `crates/acquisition-cli/tests/persisted_queue.rs:42`, `:110`; `crates/acquisition-mcp/tests/persisted_queue.rs:42` — C45's other two "Held by" sites.
- `crates/acquisition-client/tests/contract.rs:1342` `c85_a_subscriber_sees_the_disconnect_and_subscribes_and_snapshots_again_after_a_restart` — C27's clause: the old job's result after the restart, and `:1393` "ids continue across the restart" (`may-stay`).

Tests that hold it in passing (`may-stay`): `tests/rails.rs:83` `assert_waiting_on_disk` and its three callers (C25 "waiting on disk"); `tests/idle.rs:9`, `:41` (a halted daemon idles out because the queue is on disk); `tests/exit.rs:345`, `:643`, `:1341` (what a cut leaves running on disk); `tests/list.rs:208`, `:377` (C166 pages read from the table); `tests/login.rs:281` (an evicted profile job's outcome unreadable), `:2059` (invariant 5's pin counts `daemon.db` among the world's files); `crates/acquisition-cli/tests/daemon_stop_checkpoint.rs:26`; `crates/acquisition-cli/tests/seat_faults.rs:631`; `crates/acquisition-cli/tests/apply_loop.rs:355-388`; `crates/acquisition-cli/tests/web.rs:5105`; `crates/acquisition-mcp/tests/daemon_status.rs:107-151`.

Wire fixtures that lose a line: `crates/acquisition-protocol/tests/fixtures/wire/error_kinds.json:9` (`queue_failed`), `.../failure_kinds.json:10` (`interrupted`), held by `crates/acquisition-protocol/tests/wire.rs` (C85).

Checks and tools:

- `tools/arch-check.sh:622` — the frontend door grep names `Persisted::observe` ("the ledger read" at `:611`, `:624`); `tools/arch-check-breakers.sh:387` is its breaker case "the MCP reads the ledger".
- `tools/arch-check.sh:259-260` — rusqlite linked by the store alone (C48); unchanged, the store keeps other tables.
- `tools/persist-check.sh` whole (the live "persistence check": halt, `kill -9`, a second lifetime restores the queue and finishes the parent; `:226` "queue stays on disk", `:232` "it restores the queue") and `tools/persist-verify.py` ("exactly two lifetimes", `:104` "parent done across lifetimes"); `tools/arch-check.sh:936` and `tools/arch-check-breakers.sh:86`, `:479`, `:484` read `persist-verify.py`'s `NO_PROBE`.
- `tools/tracer-rung.sh:217-218` ("the queue is on disk (C45)"), `:231-240` (refuses a run while `acq jobs --json` shows `.persisted.total` open rows).
- `.github/workflows/*`, `.githooks/*`, `.config/nextest.toml`, `.cargo/mutants.toml`: nothing names the queue file, the module or these tests.

## 3. Words a user meets

- `crates/acquisition-cli/src/cli.rs:362`, `:397-402`, `:420`, `:428`, `:446`, `:983-984`, `:1010` — the clap help regenerated into `CLI-REFERENCE.md`.
- `CLI-REFERENCE.md:32` and `:580` "the finished ones are of this daemon's work and of what it restored from the daemon before it, read from disk"; "answers from the ledger on disk instead — the non-terminal rows as the last daemon left them"; "A job command spawns a successor that restores them".
- `CLI-REFERENCE.md:33`, `:594` "A finished job is answered from disk while retention keeps it, whichever daemon ran it"; "With no daemon running, the job as the ledger on disk records it (never spawns)".
- `CLI-REFERENCE.md:34`, `:608` "interrupted (the same job again)"; "Kept on disk (7 days done, 30 failed, by default) and answered whether or not a daemon runs".
- `CLI-REFERENCE.md:586` "`acq status <id>` and `acq result <id>` still answer them from disk while retention keeps them"; `:587` "With no daemon running, the ledger's open rows whatever it says".
- `CLI-REFERENCE.md:905`, `:927` (`daemon stop`) "Queued jobs stay on disk and resume under the next one"; `:906`, `:938` (`reset-tripwire`) speak of what a halt holds.
- `MCP-REFERENCE.md:64` "from the daemon or, with none running, the ledger on disk"; `:70` "a finished job, or any job with no daemon running, is answered from the ledger on disk"; `:84` "with none running it answers from the ledger (`running: false`, `persisted`)".
- `crates/acquisition-mcp/src/describe.rs:22-23` (topic "no daemon": "each answers from the ledger on disk"), `:27` ("restored ones too"), `:30-31` (topic "ledger": "answered from the ledger on disk while retention keeps it, whichever daemon ran it, across restarts"); `crates/acquisition-mcp/src/server.rs:905`, `:923`, `:934`, `:956` (tool descriptions), `:992-993` (instructions "with no daemon answer from disk").
- `README.md:176` "acq result <id> [--wait]   # its payload, from disk if no daemon runs"; `:293` `ACQ_STORE_WAIT` "the fact store or the job queue"; `:294` the knob row `ACQ_JOB_RETENTION_DAYS`, `ACQ_FAILED_JOB_RETENTION_DAYS` "finished-job retention for `acq result`".
- `GLOSSARY.md:95-96` **ledger** "the daemon's persisted job queue on disk, which a frontend reads when no daemon answers"; `:97-98` **mirror** "written at every job state change so the in-memory queue survives a restart".
- `TESTING-NOTES.md`: nothing.
- Text in the code: `crates/acquisition-cli/src/jobs_cmd.rs:32`, `:34`, `:43-45`, `:54`, `:74`, `:668`, `:681`; `crates/acquisition-cli/src/daemon_cmd.rs:51`, `:53` ("no queue on disk"); `crates/acquisition-cli/src/web/page.rs:4846`, `:4952`, `:5059`, `:5068`, `:5077` ("No daemon is running. The queue on record", "The next job submitted starts a daemon, which resumes them"); daemon refusals `crates/acquisition-daemon/src/daemon.rs:463` ("the persisted queue failed (...); the daemon refuses new jobs — restart it once daemon.db is writable"), `crates/acquisition-daemon/src/daemon/queue.rs:1341-1342`, `:1362-1364`, `:1393`; the log's words `crates/acquisition-daemon/src/daemon/server.rs:1177`, `:1183` ("left running on disk for the next daemon", "still waiting on disk"); the start's refusal "will not run without its queue" (`start.rs` 477-489).
- Goldens: `crates/acquisition-cli/tests/goldens/persisted_queue/the_queue_read_from_the_ledger.txt` (whole, `goes`); `.../apply_loop/a_failed_applys_result_from_the_ledger.txt` (whole, `may-stay`); `.../web/jobs_opened.txt:4-11`, `:42`, `:68`, `:91`, `:115`; `.../diagnose/no_daemon.txt:6`, `:28` ("daemon is not running; no queue on disk").
- Skills: `.claude/skills/live-run/SKILL.md:90-91` ("queued jobs wait on disk, C25"), `:204-211` ("Either halt leaves the queue waiting on disk ... `acq jobs` (it reads the queue on disk once the halted daemon has idled out, C45) ... An interrupted driver leaves its `apply` parent persisted too"); `.claude/skills/mock-session/SKILL.md:9-10` ("the persisted job queue").

## 4. Rulings

The programme paper names C6, C45 and C27 for this give-up. The others below are beyond it.

- **C6** (retired, `decisions/daemon.md:64`): "The job queue persists: a `jobs` table in a per-daemon `daemon.db`, written at every state change and read back at start." Its mechanism comment is `queue.rs`'s module doc, lines 1-59.
- **C45** (retired, `decisions/daemon.md:66`): "With no daemon to ask, an observer reads the queue from the ledger on disk: what waits, what was recorded running, when it was last written; never \"no outstanding work\"."
- **C27** (`decisions/daemon.md:24`): "A client reattaches by job id (`acq result <id>`), answered across daemon restarts."
- **C50** (`decisions/daemon.md:34`): "The fetch belongs to its login's lifetime: a later lifetime fails it at restore and sends nothing for it, and the user logs in again." Its pin is a `goes` test.
- **C25** (`decisions/network.md:14`): "its successor holds the queue until `reset-tripwire` only where the halt persists (a Cloudflare block mark always, a tripwire trip under the tripwire)" and "leave its caller to resubmit what the queue already held".
- **C83** (`decisions/daemon.md:16`): "Durable state (`daemon.db`, the rails state) lives in the world", and its reason "the persisted queue and the one-daemon bound were held by documentation".
- **C133** (`decisions/daemon.md:25`): "leaving what it cuts running on disk for C6 to replay." This is where the drain (give-up 4) hands work to the replay: `start.rs:235-238` (`end_at_once`'s doc), `server.rs:1169-1201` (`InFlight::describe`), `server.rs:657-670` (the jobs checkpoint in `leave`).
- **C134** (`decisions/daemon.md:26`): "the next lifetime fails that job as faulted instead of replaying it (C6)". This is where the fault marker (give-up 2) hands work to the replay: `queue.rs:260-293` writes no job state itself; `restore_jobs` reads the marker and fails the row; `start.rs:264` "only a job is replayed (C6), so only a job can bring the fault back".
- **Not doing** (`decisions/daemon.md:57`): "A failed retention prune at the restore stopping the queue: refused; ..." — the whole line.
- **C147** (`decisions/daemon.md:19`): "A door and a ledger read take the world they act on" and "The `_at` form of each door and ledger read takes the world's root".
- **C127** (`decisions/daemon.md:9`), its reason: "or panic a job already persisted."
- **C47** (`AGENTS.md:154`), its reason: "a persisted queue turns a reproducible panic on bad input into a crash loop."
- **C210** (`decisions/daemon.md:36`): text unchanged, but code holds a restore arm for it (`NO_SUCH_ACCOUNT_WORDS`, the `c210_` test in `queue.rs`).
- **C165**, **C166**, **C23** (retired): text unchanged; their holders read the table (`queue.rs:3064`, `list.rs:208`, `verbs/tests/daemon.rs:491-503`).
- **C111** (`decisions/plans.md:13`) stays and is what the proposal leans on: "it never refuses, so a replayed plan sends nothing."
- `AGENTS.md` hard rules and invariants: no sentence changes. The workspace table's store row does not name the queue.

## 5. What must stay that a careless deletion would take

- **`Entry::stamp`** (`entry.rs:132-140`, C165's finish time) is called only from `persist` (`queue.rs:222-241`). Delete `persist` and no job has a `finished_at`.
- **Job ids.** `submit_marked` takes each id from the table (`next_id`, SQLite's `AUTOINCREMENT`); the store's unit test `next_id_never_reuses_a_pruned_id` and `world.rs:253-254` ("Run on it would restart ids at 1 and reuse them against the table's history") say why. In memory the counter starts again each lifetime, so a stale `acq result 7` names another job.
- **Every answer about a finished job in the same lifetime.** `Daemon::end` calls `evict_tree`, so a concluded tree is gone from memory at once and the table answers: `Request::Status` (`server.rs:323-335`, `stored_job`), `Request::Result` (`server.rs:336-360`, `stored_result`), `Request::List` for finished and all (`job_page_within`: `finished_sizes_below`, `finished_sizes`, `page_rows`), `Request::Dashboard` (`server.rs:490-497`, `job_list`: `listed_finished`, `listed_finished_from`), `cancel` and `set_priority` for an id not in memory (`ended_elsewhere`, `queue.rs:1282`, `:1375`), and a login waiting on its own profile job (`login.rs:469`, `stored_outcome`). These are the reads of job rows from disk while a daemon IS running; each needs an in-memory answer. Besides them only `restore_jobs` reads at start (`prune`, `load_open`, `next_id`, `delete`).
- **`has_live_jobs`** (`server.rs:1079-1088`): a halted daemon idles out over waiting jobs because they are on disk. With the queue in memory that exit drops them silently; C25's "a halt fails nothing" needs another answer.
- **The store's other files.** `rusqlite`, `world.rs`'s lock and layout, `user.db`, `HoldsAccountFacts` and `RESERVED_STEMS` stay; worlds already written keep a `daemon.db`, so the reserved stem "daemon" has a reason after the module is gone.
- **Invariant 5's pin** (`tests/login.rs:2059`) reads every file of the world for tokens, the queue among them; it stays with one file fewer.
- **C127's door** for a row that never passed it: today's only such rows come through the restore, but the re-check in `kinds.rs:701-710` (`validate_apply`) and `routes.rs:43-45` is still the last guard before a send.
- **The fault marker and the probe's route closure** (give-up 2) and **the drain** (give-up 4) are other readers'; under give-up 1 alone the marker would still be written and read.
- **C27's first clause** (a client's exit cancels nothing) and `result_live`, `Jobs::Live`, `Job::Live`: the live answers stay.

## 6. Undecided, and surprises

- **Eviction, decided from the code: it serves the stored queue.** `evict_tree`'s doc is C6's ("a concluded tree leaves memory, and the table answers for it"), it is guarded by the queue failure, and `evict.rs`'s module doc is one of C6's holders. Its benefit is the memory bound ("bounded by its live work, not by its lifetime"), but as written it cannot exist without the table: a job just finished would have no result, which C27's staying clause needs. So `fn evict_tree` (45 lines) and the two tests that assert the table answers (`evict.rs:93`, `:181`, 131 lines) are `goes`; `Evicted`, `Shared.evicted`, `Shared::counts` and the first eviction test are `may-stay`, since a design may still drop finished jobs by some other rule. The paper does not say how long a finished job is answered. If the designer reads eviction as staying, move those 176 lines out of the total. This is the row I am least sure of.
- **The table is not only a restart mechanism.** See section 5: it answers for every finished job within one lifetime. The paper describes the property as a queue that "outlives the daemon"; the code also uses it as the daemon's only memory of finished work.
- **`FailureKind::Interrupted`** is `goes` because its only producers are arms of `restore_jobs`; a design that says "the daemon ended" by a failure kind would keep it (3 lines, plus arms in `way_on`, `failure_words`, one fixture line).
- **Test helpers.** A helper is `goes` only when every caller is. `test_db_path`, `on_disk`, `row_of`, `assert_waiting_on_disk`, `sleep_row`, `persisted_job`, `job_row` and the `DoorBuilder`'s `jobs_db` and `restore_jobs` can only be deleted (their types go), but tests that stay call them, so they are `may-stay`: about 75 lines under-counted.
- **Left out of the TSV:** module docs and comments (`queue.rs:1-59`, `daemon.rs:18`, `:115-117`, `:1033-1036`, `store/src/world.rs:6`, `:44-45`, `:68`, `store/src/lib.rs:51`, `client.rs:145`, `:472-473`, `protocol.rs:549`, `job.rs:119`), `use` lines, the `pub use` at `verbs/src/lib.rs:82`, `end_at_once` and `install_panic_hook` (docs only), the MCP's text entries, the lines of `ErrorKind::ALL` and `as_str`, the two wire fixtures' lines, and every test that calls `exit_daemon_on` or `held` and asserts nothing of the queue. `tests/queue.rs` 1-1375 was searched by word, not read whole; nothing in it names the table but comments.
- **C127's restored-rows table** (`queue.rs:1385-1604`, 220 lines) is `may-stay`: its property stays and its subject (a row an earlier build left) does not exist without the restore. A designer may call it `goes`.
- **C50, C210 and C47 each have a clause that lives only in the restore.** The paper names none of them.
- **Retention is a user's knob** (`README.md:294`) and "ledger" is an MCP `describe` topic; both are surface a user was told about.
- **A deferred failure** (`JobRow.deferred`, `jobs_cmd.rs:874`) is stored beside the outcome; I did not trace whether memory alone keeps it once the row is gone.
