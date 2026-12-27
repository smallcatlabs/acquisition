//! The command tree: every verb, flag and help string `acq` takes, as
//! clap parses them; `CLI-REFERENCE.md` is generated from it. Parsing
//! only: `run.rs` dispatches what this parses.

use acquisition_plan::{FacetWords, RequestWords};
use acquisition_protocol::protocol::ListState;
use acquisition_protocol::realm::Realm;
use acquisition_store::filter::{CharacterFilter, TabFilter, Words};
use clap::{Parser, Subcommand};

use crate::search_cmd;

#[derive(Parser)]
#[command(
    name = "acq",
    // Usage lines name `acq`, never the file it was run as (`acq.exe`
    // on Windows): the printed commands and the reference are one text.
    bin_name = "acq",
    // `<pkg version> (contract <revision>)`: the contract half of the
    // handshake identity (C10, C84); `acq version --json` is the
    // structured form, with the sibling `acqd` beside it.
    version = acquisition_protocol::VERSION_WITH_CONTRACT,
    about = "Acquisition CLI: the real GGG API in a released build; ACQ_PROVIDER=mock talks to the daemon's built-in mock, which a build from source does by default (ACQ_PROVIDER=ggg names the real API there)"
)]
pub(crate) struct Cli {
    /// Emit structured JSON instead of human-readable output: one
    /// document on stdout, a failure included: `{"error", "kind"}`,
    /// `readings` where it has them and the kind's own fields. An answer
    /// or a failure with a next step carries it: `offers` (each `{request,
    /// says}`, a command line to run as printed, its words unquoted beside
    /// it as `argv` for a program to run with no shell, or a request `acq
    /// search --request` reads) and `next` (a person's act). A
    /// job verb's is `{"outcome", "payload", "job_id", "account"}`, and a
    /// failed job's carries `error` in place of `payload`; without the
    /// flag it prints the payload alone.
    #[arg(long, global = true)]
    pub(crate) json: bool,
    /// Which account to act as: a username (with or without `#…`) or uuid,
    /// named each time: nothing remembers it. With none, a verb takes the
    /// sole account known on disk (`acq accounts`); with more than one, it
    /// refuses and lists them (`ambiguous_account`), a job verb before any
    /// daemon is reached (a login names none; a logout ends a running
    /// daemon's one session).
    /// With accounts known, a name that is none of them is refused as
    /// `unknown_account`; with none known, as `not_logged_in`. A job verb
    /// also needs the account logged in now (`not_logged_in` where it is
    /// not); a verb that reads the store needs only its store. A job's
    /// progress line and its JSON name the account it ran as. The saved
    /// searches are the world's, not an account's: `acq saved` needs no
    /// login and uses an account only to resolve a new search's realm.
    #[arg(long, global = true)]
    pub(crate) account: Option<String>,
    #[command(subcommand)]
    pub(crate) cmd: Cmd,
}

#[derive(Subcommand)]
pub(crate) enum Cmd {
    /// Log in via OAuth (real GGG, or the mock under ACQ_PROVIDER=mock). The
    /// login completes only once its own profile job lands the account
    /// uuid; the mock's page accepts any username, so a second
    /// account is one login apart.
    Auth {
        #[command(subcommand)]
        cmd: Option<AuthCmd>,
        /// Print the login URL instead of opening a browser. With --json
        /// the URL is its own line first and the result follows when the
        /// login completes: two documents, since the URL must print
        /// before the login can finish.
        #[arg(long)]
        no_browser: bool,
    },
    /// The account profile (account:profile).
    Profile,
    /// List characters on the logged-in account. The route's first use in
    /// a daemon's life sends one HEAD before its request, not counted;
    /// when its answer reports the rate limit, it teaches the policy and
    /// the account's current counters.
    Characters {
        /// pc, xbox, sony, or poe2. Without it, the only realm the sync
        /// policy names, or where it names none, the only one the store
        /// holds; over several, or none, it is refused with a command for
        /// each. pc is omitted on the wire; another realm is
        /// its own route segment, with its own first HEAD.
        #[arg(long, value_parser = acquisition_verbs::realm)]
        realm: Option<Realm>,
    },
    /// Fetch one character with its equipment and inventory.
    Character {
        /// The character's name, as `acq characters` lists it. The sync
        /// policy and `acq price` name a character by its id instead
        /// (`acq store characters`).
        name: String,
        /// pc, xbox, sony, or poe2; pc is omitted on the wire. Without it,
        /// the realm the store lists a character of that name in, else as
        /// `acq characters` takes one.
        #[arg(long, value_parser = acquisition_verbs::realm)]
        realm: Option<Realm>,
    },
    /// List the account's Path of Exile 1 leagues on pc, fetched from GGG:
    /// one a line, with its realm, its category and when it started
    /// (`--json`: GGG's answer whole). A new league is listed the day it
    /// opens. `--stored` reads the list last fetched instead, with no
    /// daemon: the newest start first, each league beside when it started,
    /// whether the sync policy names it and what the store holds of it, ten
    /// unless `--expand`. It also lists the leagues of the other realms
    /// (`poe2`, `xbox`, `sony`), which the list does not hold, known from
    /// the tabs and characters on disk (`acq characters --realm poe2`
    /// fetches yours): ten a realm, in `--json` each with `known_from`:
    /// `disk`.
    Leagues {
        /// Read the stored list (the latest fetch) with no daemon, the
        /// newest start first, each league beside its start, the policy's
        /// word and its tabs and characters on disk; then the leagues of the
        /// other realms, known only from what is on disk.
        #[arg(long)]
        stored: bool,
        /// With `--stored`, list every league, not ten.
        #[arg(long, requires = "stored")]
        expand: bool,
    },
    /// Accounts this machine has logged into (the store's index; no
    /// daemon): ten, --expand every one, the count of all of them beside.
    /// `--json` is one document: `provider`, `total`, `accounts` (the
    /// listed) and `left_out`. `acq accounts forget` stops listing one.
    Accounts {
        #[command(subcommand)]
        cmd: Option<AccountsCmd>,
        /// List every account.
        #[arg(long)]
        expand: bool,
    },
    /// Tabs of a league, from the shared store (no daemon round-trip):
    /// the counts first, then every tab with its type, items, age and id.
    /// A league of more than ten tabs is counted by type with its ten
    /// largest tabs instead; --limit lists more or fewer, --expand every
    /// one. The filter words and an age choose the tabs listed, under the
    /// league's counts. They are `acq refresh tabs`'s: under the same ones,
    /// at the same --realm and --league, this counts what that refresh
    /// selects, and an --older-than adds to the refresh what a newer
    /// listing disputes, which no list shows. With no --realm and
    /// --league the two can take different leagues. Several values
    /// of one word are alternatives, different words all hold, and a --not-
    /// word excludes last. Under any of them no folder is listed, and the
    /// pages of the map and unique tabs chosen are counted apart.
    /// `--json` is the same document: the counts, `by_type`, and `rows`,
    /// the tabs listed, with `left_out` counting the rest.
    Tabs(TabsArgs),
    /// Search the items the store holds (no daemon): a query over every
    /// live item of one realm, answered with the canonical query, the
    /// scope searched, the total, and the rows with the lines the query
    /// touched — then each term's counts over the scope, matched, failed,
    /// lacked, undecided, and the basis. Every count has a route:
    /// the command that returns exactly its members, printed where a next
    /// step hangs on it and every one under `--routes`. `--json` is the
    /// answer whole, in the same order, the query as text and as tree, a
    /// count's request where its route is printed; a failure is `{"error",
    /// "kind"}`, with `readings` where the query could be read otherwise
    /// and `offers`, each `{request, says}`, where a way on is a request
    /// `--request` reads. `--describe` prints the language, and what
    /// this build refuses by name.
    Search(Box<search_cmd::SearchArgs>),
    /// One item as the search derives it, live or removed (no daemon): its fields, its
    /// place, every line with its kind, template and numbers, and what
    /// could not be read; `--json` the same, structured. `--body` adds the
    /// body as the store holds it, which is still there when deriving
    /// could not read it.
    Show(search_cmd::ShowArgs),
    /// The shared store itself (what the daemon writes; every frontend reads).
    Store {
        #[command(subcommand)]
        cmd: StoreCmd,
    },
    /// List stash tabs for a league: a second rate-limit policy, paced in
    /// parallel with the character routes.
    Stashes {
        /// The league. Without it, the only one the sync policy names, or
        /// where it names none, the only one the store holds; over several,
        /// it is refused as `acq tabs` is.
        #[arg(long)]
        league: Option<String>,
        /// pc, xbox, or sony — the stash endpoints are PoE1 only, and
        /// poe2 is refused. Without it, as --league says.
        #[arg(long, value_parser = acquisition_verbs::realm)]
        realm: Option<Realm>,
    },
    /// Fetch one stash tab (or one substash of a map/unique tab).
    Stash {
        /// The tab's id, as `acq tabs` lists it (its last column).
        id: String,
        /// One substash of this map or unique tab, by its id, fetched in
        /// place of the tab.
        #[arg(long)]
        sub: Option<String>,
        /// Follow a map/unique tab's substashes as child jobs. Opt-in per
        /// tab: one map tab can hold hundreds.
        #[arg(long)]
        deep: bool,
        /// The league. Without it, the one the store holds the tab in, else
        /// as `acq stashes` takes one.
        #[arg(long)]
        league: Option<String>,
        /// pc, xbox, or sony — the stash endpoints are PoE1 only, and
        /// poe2 is refused. Without it, as --league says.
        #[arg(long, value_parser = acquisition_verbs::realm)]
        realm: Option<Realm>,
    },
    /// Refresh tabs and characters. `acq refresh tabs` and `acq refresh
    /// characters` fetch what a filter chooses by what the listing says
    /// (type, name, folder, class) and by age, with no sync policy; every
    /// flag stands after that word.
    ///
    /// `--tabs`, `--all` and `--characters` name a selection, compiled into a plan, printed and applied at
    /// once: each named tab or character fetched however fresh (under
    /// `--max-requests N`, the plan's first N requests, its listings counted first), under `--deep`
    /// a map or unique tab's pages on record with it; a page named by its
    /// own id is fetched alone.
    /// Selection is explicit — there is no default. Keeping a league up to date is the
    /// plan path: `acq policy set` once, then `--plan` and `--apply` until
    /// the plan says nothing to do — the listings first, then the tabs,
    /// then the pages of the map and unique tabs those revealed (known
    /// only once their tab is fetched); each apply ends by saying what is
    /// left.
    // a flag before the subcommand would be parsed and dropped, a budget
    // with it, so clap refuses one
    #[command(
        args_conflicts_with_subcommands = true,
        after_long_help = "\
Reading a plan as an agent: the text is a function of the plan document, so count \
with `jq` over `acq refresh --plan --json` rather than parsing prose; the envelope is its `plan` —
  jq '.plan.logical_requests'
  jq '[.plan.actions[] | .action] | group_by(.) | map({(.[0]): length}) | add'          # requests by kind
  jq '[.plan.actions[] | select(.action == \"fetch_substash\") | .parent] | group_by(.) | map({(.[0]): length}) | add'   # substashes per parent
  jq '[.plan.skipped_tabs[], .plan.skipped_characters[] | .reason.kind] | group_by(.) | map({(.[0]): length}) | add'   # skips by reason
`acq refresh --apply --json` is the apply job's result as `acq result --json` gives it (its times, a failure's \
`kind` and `offers`) with `store_changes` beside it; `acq store events --summary --json` is the per-location \
summary."
    )]
    Refresh {
        #[command(subcommand)]
        cmd: Option<RefreshCmd>,
        /// Every tab in the league (folder children included, folders
        /// not), and no character: `--characters` names those.
        #[arg(long, conflicts_with = "tabs")]
        all: bool,
        /// Comma-separated tab ids.
        #[arg(long, value_delimiter = ',')]
        tabs: Vec<String>,
        /// Comma-separated character ids, as `acq store characters`
        /// lists them, with the realm's character listing fetched beside
        /// them; alone, or with --tabs or --all.
        #[arg(long, value_delimiter = ',')]
        characters: Vec<String>,
        /// With --tabs or --all: a named map or unique tab's pages on record
        /// are fetched with it, within --max-requests where it is given.
        #[arg(long)]
        deep: bool,
        /// Compile the stored sync policy (`acq policy`) into the explicit
        /// action set and print it — nothing is submitted or sent. A
        /// running daemon adds its read-only quote. With --json, prints
        /// the plan document: the serializable envelope under `plan`, and
        /// beside it its ages in words, why it has no quote where it has
        /// none, the compile's notes and the tabs outside the policy.
        /// `--plan=FILE`
        /// (or `=-` for stdin) renders a reviewed plan instead, that
        /// document or its `plan` alone, through the same renderer, with
        /// the quote it carries and what a document's compile recorded
        /// beside it, its ages said again now.
        #[arg(long, value_name = "FILE", num_args = 0..=1, require_equals = true,
              default_missing_value = "", conflicts_with_all = ["all", "tabs", "characters", "deep"])]
        plan: Option<String>,
        /// With --plan: one line per action and every quote note, instead
        /// of the grouped view (groups over ten entities are counted).
        #[arg(long, requires = "plan")]
        expand: bool,
        /// Execute the plan: exactly its actions, as one `apply` parent
        /// job that never expands the set. Bare `--apply` compiles the
        /// stored policy now, so it never fetches what is fresh;
        /// `--apply=FILE` (or `--apply=-` for stdin) reads a reviewed plan:
        /// the document `refresh --plan --json` prints, or its `plan`
        /// envelope alone. A plan spends each
        /// request once: a target fetched after the plan was compiled, or
        /// a request the daemon already holds, is named and not sent
        /// again, so applying a file twice, or retrying an apply that is
        /// still running, sends nothing (`applied: false` and `spent` in
        /// JSON, exit 0). To fetch what is fresh, name it: `acq stash`,
        /// `acq character`, `refresh --tabs`. Refused if the stored
        /// policy revision no longer matches the plan's.
        #[arg(long, value_name = "FILE", num_args = 0..=1, require_equals = true,
              default_missing_value = "", conflicts_with_all = ["all", "tabs", "characters", "deep", "plan"])]
        apply: Option<String>,
        /// Cut the plan to its first N requests where it is compiled, and
        /// say how many it left out: a plan is in one order, likeliest
        /// changed first (the listings, then what a newer listing
        /// disputes, then what was never fetched, then the oldest fetch).
        /// With a bare --plan, a bare --apply, or a selection; refused
        /// beside a plan file, whose budget was given where it was
        /// compiled. The next step a budgeted plan prints carries it.
        #[arg(long, value_name = "N")]
        max_requests: Option<std::num::NonZeroU64>,
        /// With a bare --apply: go on to the end. As each apply lands, the
        /// league is planned again and what is new in that plan applied,
        /// such as a map or unique tab's pages, until a plan holds nothing
        /// this command has not sent. It sends each request once, so what
        /// goes stale while it runs waits for the next refresh. It stops
        /// before that where an apply does not succeed, or sends nothing
        /// because another job holds its requests, and its exit is the last
        /// apply's. With --json, one document at the end: `rounds`, each
        /// apply's own, and `total`, how many; where a fault ended it after
        /// a round had run, the failure's `error` and `kind` stand beside
        /// them. Refused beside a plan file, a selection or --max-requests.
        // the modes named too: one that conflicts with `--apply` would
        // otherwise excuse the want of it
        #[arg(long, requires = "apply",
              conflicts_with_all = ["max_requests", "plan", "all", "tabs", "characters", "deep"])]
        to_end: bool,
        /// The league. Without it, the only one the sync policy names;
        /// --tabs and --characters take first the one the store holds all
        /// they name in, and where the policy names none, the only one the
        /// store holds. Over several, it is refused as `acq tabs` is. With
        /// `--plan=FILE` or `--apply=FILE`, the plan's own league governs;
        /// giving --league too asserts they agree.
        #[arg(long)]
        league: Option<String>,
        /// pc, xbox, sony, or poe2 (a poe2 policy entry can cover
        /// characters only). Without it, as --league says. With
        /// `--plan=FILE` or `--apply=FILE`, the plan's own realm governs;
        /// giving --realm too asserts they agree.
        #[arg(long, value_parser = acquisition_verbs::realm)]
        realm: Option<Realm>,
    },
    /// The per-account sync policy: the declared coverage and freshness
    /// that `acq refresh --plan` compiles into requests.
    Policy {
        #[command(subcommand)]
        cmd: Option<PolicyCmd>,
    },
    /// Submit any job kind by hand.
    Submit {
        #[arg(help = submit_kind_help())]
        kind: String,
        /// JSON params, as the verb of the same name sends them:
        /// characters `{"realm"}`, character `{"name", "realm"}`, stashes
        /// `{"league", "realm"}`, stash `{"id", "sub", "deep", "league",
        /// "realm"}`, sleep `{"seconds"}` (0 to 3600); realm defaults to pc
        /// and league to Standard. A name, league or id is one path segment of at most
        /// 255 bytes: a slash, a control character, or only dots and spaces before any
        /// `;` is refused; a stash needs its id. `acq status <id> --json` shows a job's
        /// params.
        #[arg(long, default_value = "{}")]
        params: String,
        /// Higher runs sooner. Default 0.
        #[arg(long, default_value_t = 0)]
        priority: u8,
        /// Return the job id immediately instead of blocking with progress.
        #[arg(long)]
        detach: bool,
    },
    /// One snapshot of the running daemon as JSON, with --json alone. It
    /// shows what `acq daemon status` only counts: every rate-limit
    /// policy's windows (hits against the limit), the routes with no
    /// policy, the recent HTTP sends and
    /// the recent errors. It carries the jobs and the rails too, which
    /// `acq jobs` and `acq daemon status` say in words. Observes only,
    /// never spawning a daemon.
    Dash,
    /// What this build is: the package version, the shared-contract
    /// revision the daemon handshake compares — a digest over the
    /// protocol and store crates' manifests and `src` trees, the root
    /// manifest and the lock, never a git commit — and the sibling
    /// `acqd` a job command would start, as
    /// found on disk (path, length, modification time; no hash — the run
    /// record hashes it). This reports the candidate; `acq daemon status`
    /// reports the daemon running. `--json`: {"version", "contract",
    /// "provider", "acqd": {path, len, mtime_ns} | null}, plus
    /// "acqd_absent" (why) when acqd is null; `--version` is the human
    /// form of the first two.
    Version,
    /// Everything a bug report needs, in one document to paste into the
    /// issue: the build and its platform, the daemon as `daemon status`
    /// reports it (with none running, what the queue on disk holds), each
    /// account's store counts as `store status` prints them, the rails,
    /// then the last lines of the send journal and of the daemon log.
    /// Account names and uuids, the store and log directories, the home
    /// directory and anything shaped like a token are replaced by
    /// placeholders that still tell two accounts apart (`<account 1>`,
    /// `<store>`, `~`, `<token 1>`); character, league and tab names are
    /// kept. A name an account had before it was renamed is replaced where
    /// the account logged in here under it and its facts file still says
    /// so; otherwise nothing here knows that name, and an old line of the
    /// log may show it: read the report before you post it. Observes only:
    /// never starts a daemon or changes the store. Exits 0 whatever it
    /// finds; a part it could not read says why in its place. `--json` is
    /// the whole document, with `redactions` counting what was replaced.
    Diagnose {
        /// How many of the journal's and the log's last lines to carry
        /// (default 50 of the journal, 100 of the log).
        #[arg(long, value_name = "N")]
        lines: Option<usize>,
    },
    /// The live jobs: id, parent, kind, target (from params), state
    /// (`↻n` counts 429 re-queues), priority, account, submitter, when
    /// (the latest of submitted, started and finished, as an age), ETA.
    /// Each row's JSON carries `submitted_at`, `started_at` and
    /// `finished_at`, each absent until it happens and with its age in
    /// words beside it (`submitted_at_age`, …).
    /// The ten newest waiting and running jobs are listed, and the ten
    /// newest finished ones (newest by id: the order they were submitted
    /// in, not the order they run, which priority decides); `--state`
    /// narrows the list to one of the two. The last line counts every job
    /// the daemon lists, whatever `--state` says, and says when the next
    /// waiting job starts and when the last one does, and what was left
    /// out; `--all` lists every one.
    /// `--json` is the same document: `running: true`, the counts
    /// (`total`, `by_state`, the starts), `rows`, and `open_left_out` and
    /// `finished_left_out`; the finished ones are of this daemon's work
    /// and of what it restored from the daemon before it, read from disk.
    /// Observes only: with no daemon running it never spawns one, and
    /// answers from the ledger on disk instead — the non-terminal
    /// rows as the last daemon left them, ten unless `--all`, without
    /// ETAs, and how long ago they were written; `--json`: `running:
    /// false`, `persisted` (`jobs`, `written_at`, `total`, `waiting`,
    /// `recorded_running`, `left_out`; `null` when this shell's world has
    /// no queue yet). A job command spawns a successor that restores them;
    /// `cancel` then acts on them.
    Jobs {
        /// Subscribe, print the queue, then every job-state change as it
        /// happens; the queue is printed again after a missed-events signal,
        /// and the watch ends when the daemon stops.
        #[arg(long)]
        watch: bool,
        /// List every job: every open one, not the newest ten, and every
        /// finished job of this daemon's work and of what it restored from
        /// the daemon before it, read from disk, not the newest ten; with
        /// --watch, in every snapshot. An earlier daemon's other finished
        /// jobs are not listed; `acq status <id>` and `acq result <id>`
        /// still answer them from disk while retention keeps them.
        #[arg(long)]
        all: bool,
        /// Which jobs to list: `open` (waiting or running), `finished`
        /// (done, failed, cancelled or skipped) or `all`, both, the
        /// default. With no daemon running, the ledger's open rows
        /// whatever it says.
        #[arg(long, default_value = "all", value_parser = acquisition_verbs::list_state)]
        state: ListState,
    },
    /// One job's state and ETA, an apply's requests counted by state
    /// while the daemon running still lists them (`--json`: `children`),
    /// and when it was submitted, started and
    /// finished, as ages. A large ETA is GGG's pace or a closure, not a
    /// hang: a Cloudflare block, a rate limit (a 429, or a restriction GGG
    /// reported), or five sends in a row that failed. Each of its waits is
    /// at most an hour, then one send goes as its trial, whose answer ends
    /// the closure or closes it again (`acq daemon status` lists each). A
    /// finished job
    /// is answered from disk while retention keeps it, whichever daemon
    /// ran it. With no daemon running, the job as the ledger on disk
    /// records it (never spawns).
    Status {
        /// The job's id, as its submit printed it (`acq jobs` lists them).
        id: u64,
    },
    /// A finished job's payload or error, and on stderr when it was
    /// submitted, started and finished (`--json`: `submitted_at`,
    /// `started_at`, `finished_at`, each with its `_age`). A failure
    /// says its `kind` — not_found (GGG has nothing there: the listing
    /// that names it is fetched again), upstream (GGG's answer could not
    /// be used: the same job, later), rate_limited (the same job once the
    /// closure its 429 made has ended), blocked (Cloudflare in GGG's
    /// place: never submit it again; every route waits for the closure,
    /// each wait at most an hour, then its trial), not_retried (GGG's 403 or 503: a person looks
    /// before anything like it is sent again),
    /// not_recorded (what it fetched is kept with the result), children
    /// (each failed child's result), not_logged_in (a login, a person's),
    /// interrupted (a new plan, or the same job again) or internal — and one line of the
    /// way on, `--json`'s `offers` the commands it names. A skipped job
    /// was not sent, or not sent again after a 429, as the account's
    /// stored listing no longer names what it fetches: it says why (`--json`: `reason`), offers nothing and
    /// is no failure; a parent names its skipped children beside its
    /// tally (`--json`: `skipped_children`). Kept on disk
    /// (7 days done or skipped, 30 failed, by default) and answered
    /// whether or not a daemon runs; a
    /// job still waiting or running is an error unless --wait. A failed
    /// or cancelled job exits 1. A failed fetch's refused body is in
    /// `acq store refused <id>`, not here.
    Result {
        /// The job's id, as its submit printed it (`acq jobs` lists them).
        id: u64,
        /// Block until the job finishes, printing progress on stderr, its
        /// last line the job's times, then print the result: how a
        /// `--detach`ed job is collected.
        /// Needs the daemon that is running the job.
        #[arg(long)]
        wait: bool,
    },
    /// Cancel a waiting or running job; cascades to every descendant
    /// still waiting. Needs the running daemon and never starts one.
    Cancel {
        /// The job's id, as its submit printed it (`acq jobs` lists them).
        id: u64,
    },
    /// Change a waiting job's priority; higher runs sooner and the queue
    /// reorders live. Needs the running daemon and never starts one.
    SetPriority { id: u64, priority: u8 },
    /// The listing state (no daemon): what every item, tab and character
    /// is priced as — by hand, in game, and how the two stand.
    Price {
        #[command(subcommand)]
        cmd: Option<PriceCmd>,
    },
    /// The saved searches (no daemon, no login): a name, what was asked —
    /// a query, or a trade site search kept as given and translated each
    /// time it is read — and its scope, kept in the world's own file, not
    /// an account's, so any account runs one (`acq search --saved`). Each
    /// has an id, the identity, printed last; the name is a label two may
    /// share. A new search naming no realm takes its site search URL's,
    /// else the one realm the facts hold: the account's named with
    /// `--account`, else every known account's.
    /// `--json` is the document whole; a write's is its receipt, the
    /// row before it and the command that puts it back.
    Saved {
        #[command(subcommand)]
        cmd: Option<SavedCmd>,
    },
    /// Reference data the binary ships (no store, no daemon): the currency
    /// table, by version.
    Reference {
        #[command(subcommand)]
        cmd: ReferenceCmd,
    },
    /// The forum shop (no daemon, sends nothing): render the page set a
    /// hand price would post, every omission counted with its reason.
    Shop {
        #[command(subcommand)]
        cmd: ShopCmd,
    },
    /// Inspect or stop the daemon. A job command or `acq auth`
    /// starts one on demand; `stop` is for a login not in the keyring,
    /// which ends with the daemon, and for a knob the daemon reads when it
    /// starts (the README's "Knobs"): the next daemon started reads it.
    Daemon {
        #[command(subcommand)]
        cmd: DaemonCmd,
    },
}

/// The two refresh requests: what each selects is told by what the
/// listing carries and by age, and no sync policy is read.
#[derive(Subcommand)]
pub(crate) enum RefreshCmd {
    /// Fetch the tabs chosen: those named by ID, or those the filter
    /// words choose, or every tab of the league where neither is given.
    /// `acq tabs` sends nothing and takes the same filter and age words, and
    /// no ID: under the same ones, at the same --realm and --league, it
    /// counts what this refresh selects, and an --older-than adds to the
    /// refresh what a newer listing disputes, which no list shows.
    ///
    /// Several values of one word are alternatives, different words all
    /// hold, and a --not- word excludes last: `acq refresh tabs --not-type
    /// MapStash --not-type UniqueStash` is every tab but the map and unique
    /// tabs, one listed later among them. A folder is chosen by nothing;
    /// its tabs are, by --folder.
    ///
    /// The listing is fetched first, then each tab chosen, however fresh,
    /// unless an age is given. The command prints its plan and applies it,
    /// then plans the same request again as each apply lands, without what
    /// it has sent. It ends where nothing is left to send, where a round
    /// sends nothing because other jobs hold or have just fetched all of
    /// it, or where one does not succeed. With --json it prints one
    /// document at the end: `rounds`, each apply's own, and `total`, how
    /// many. --plan prints the plan alone and sends nothing.
    Tabs(RefreshTabsArgs),
    /// Fetch the characters chosen: those named by ID, or those the
    /// filter words choose, or every character of the league where neither
    /// is given. `acq store characters` sends nothing and takes the same
    /// filter and age words, and no ID: under the same ones, at the same
    /// --realm and --league, it counts what this refresh selects, and an
    /// --older-than adds to the refresh what a newer listing disputes,
    /// which no list shows.
    ///
    /// Several values of one word are alternatives, different words all
    /// hold, and a --not- word excludes last. A character of no known
    /// class is chosen by no --class, and by any --not-class.
    ///
    /// The realm's listing is fetched first, then each character chosen,
    /// however fresh, unless an age is given; rounds, --json and --plan
    /// are as `acq refresh tabs` has them.
    Characters(RefreshCharactersArgs),
}

impl RefreshCmd {
    /// The request as its words give it, and how it is run.
    pub(crate) fn asked(self) -> (RequestWords, RequestArgs) {
        let named = |ids: Vec<String>| (!ids.is_empty()).then_some(ids);
        let (tabs, characters, pages, run) = match self {
            RefreshCmd::Tabs(args) => {
                let filter = args.filter.filter();
                let chosen = FacetWords {
                    ids: named(args.ids),
                    kind: filter.kind,
                    name: filter.name,
                    folder: filter.folder,
                    not_type: filter.not_type,
                    not_name: filter.not_name,
                    not_folder: filter.not_folder,
                    ..FacetWords::default()
                };
                (Some(chosen), None, args.pages, args.run)
            }
            RefreshCmd::Characters(args) => {
                let filter = args.filter.filter();
                let chosen = FacetWords {
                    ids: named(args.ids),
                    class: filter.class,
                    name: filter.name,
                    not_class: filter.not_class,
                    not_name: filter.not_name,
                    ..FacetWords::default()
                };
                (None, Some(chosen), false, args.run)
            }
        };
        let words = RequestWords {
            tabs,
            characters,
            pages,
            older_than: run.older_than,
            never_fetched: run.never_fetched,
        };
        (words, run)
    }
}

/// What `acq refresh tabs` was typed with.
#[derive(clap::Args)]
pub(crate) struct RefreshTabsArgs {
    /// The tabs by id, as `acq tabs` lists them, in place of any filter
    /// word; a page of a map or unique tab by its own id is fetched alone.
    #[arg(value_name = "ID")]
    pub ids: Vec<String>,
    #[command(flatten)]
    pub filter: TabWords,
    /// With each map or unique tab chosen, its pages, each judged by its
    /// own age. Without it the plan says how many pages it would add and
    /// how many items GGG counts in them.
    #[arg(long)]
    pub pages: bool,
    #[command(flatten)]
    pub run: RequestArgs,
}

/// What `acq refresh characters` was typed with.
#[derive(clap::Args)]
pub(crate) struct RefreshCharactersArgs {
    /// The characters by id, as `acq store characters` lists them, in
    /// place of any filter word.
    #[arg(value_name = "ID")]
    pub ids: Vec<String>,
    #[command(flatten)]
    pub filter: CharacterWords,
    #[command(flatten)]
    pub run: RequestArgs,
}

// How a refresh request is judged by age and run, whichever facet it is of.
#[derive(clap::Args)]
pub(crate) struct RequestArgs {
    /// Of what is chosen, only what was fetched longer ago than this, or
    /// never, or what a newer listing disputes; the listing too only where
    /// it is that old. A whole number and m, h or d (90m, 6h, 2d).
    #[arg(long, value_name = "AGE", value_parser = acquisition_store::age::read_window)]
    pub older_than: Option<u32>,
    /// Of what is chosen, only what was never fetched; the listing only
    /// where there is none.
    #[arg(long)]
    pub never_fetched: bool,
    /// Print the plan and send nothing. A running daemon adds its
    /// read-only quote. With --json, the plan document, which `acq refresh
    /// --apply=FILE` applies exactly as it is, as one round.
    #[arg(long)]
    pub plan: bool,
    /// With --plan: one line per action and every quote note, instead of
    /// the grouped view (groups over ten entities are counted).
    #[arg(long, requires = "plan")]
    pub expand: bool,
    /// Send at most N requests, over all the command's rounds, the
    /// listings first and then the likeliest changed. With N spent it says
    /// what is left and ends. An N the listings
    /// alone would spend is refused. With --plan, the one plan is cut to
    /// its first N.
    #[arg(long, value_name = "N")]
    pub max_requests: Option<std::num::NonZeroU64>,
    /// The league. Without it, the only one the store holds a tab or a
    /// fetched character in, whatever the sync policy names; what is named
    /// by id narrows it. Over several, it is refused with a command for
    /// each.
    #[arg(long)]
    pub league: Option<String>,
    /// pc, xbox, sony, or poe2 (characters only). Without it, as --league
    /// says.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
}

// The filter words a list of tabs and a refresh of tabs both take: one
// set of flags, so a list is turned into its refresh by changing the verb.
// Not a doc comment: clap would take it for the about of each command.
#[derive(clap::Args)]
pub(crate) struct TabWords {
    /// Only tabs of this type, as GGG names it, whole and in any case
    /// (UniqueStash, MapStash, PremiumStash …; the counts by type of `acq
    /// tabs` list them). Repeated for several.
    #[arg(long, value_name = "TYPE")]
    pub r#type: Vec<String>,
    /// Only tabs whose name contains this, in any case. Repeated for
    /// several.
    #[arg(long, value_name = "TEXT")]
    pub name: Vec<String>,
    /// Only tabs in a folder whose name contains this, in any case.
    /// Repeated for several.
    #[arg(long, value_name = "TEXT")]
    pub folder: Vec<String>,
    /// No tab of this type. Repeated for several.
    #[arg(long, value_name = "TYPE")]
    pub not_type: Vec<String>,
    /// No tab whose name contains this. Repeated for several.
    #[arg(long, value_name = "TEXT")]
    pub not_name: Vec<String>,
    /// No tab in a folder whose name contains this. Repeated for several.
    #[arg(long, value_name = "TEXT")]
    pub not_folder: Vec<String>,
}

impl TabWords {
    pub(crate) fn filter(self) -> TabFilter {
        TabFilter {
            kind: Words::new(self.r#type),
            name: Words::new(self.name),
            folder: Words::new(self.folder),
            not_type: Words::new(self.not_type),
            not_name: Words::new(self.not_name),
            not_folder: Words::new(self.not_folder),
        }
    }
}

// The same for characters.
#[derive(clap::Args)]
pub(crate) struct CharacterWords {
    /// Only characters of this class, whole and in any case (Witch,
    /// Necromancer …). Repeated for several.
    #[arg(long, value_name = "CLASS")]
    pub class: Vec<String>,
    /// Only characters whose name contains this, in any case. Repeated
    /// for several.
    #[arg(long, value_name = "TEXT")]
    pub name: Vec<String>,
    /// No character of this class. Repeated for several.
    #[arg(long, value_name = "CLASS")]
    pub not_class: Vec<String>,
    /// No character whose name contains this. Repeated for several.
    #[arg(long, value_name = "TEXT")]
    pub not_name: Vec<String>,
}

impl CharacterWords {
    pub(crate) fn filter(self) -> CharacterFilter {
        CharacterFilter {
            class: Words::new(self.class),
            name: Words::new(self.name),
            not_class: Words::new(self.not_class),
            not_name: Words::new(self.not_name),
        }
    }
}

/// What `acq tabs` was typed with.
#[derive(clap::Args)]
pub(crate) struct TabsArgs {
    /// List this many tabs in place of ten: the most items first
    /// where some are left out, else in the listing's order.
    #[arg(long, value_name = "N")]
    pub limit: Option<usize>,
    /// List every tab of the league, or of the selection.
    #[arg(long)]
    pub expand: bool,
    #[command(flatten)]
    pub filter: TabWords,
    /// Only tabs fetched longer ago than this, or never: a whole number
    /// and m, h or d (90m, 6h, 2d).
    #[arg(long, value_name = "AGE", value_parser = acquisition_store::age::read_window)]
    pub older_than: Option<u32>,
    /// Only tabs never fetched.
    #[arg(long)]
    pub never_fetched: bool,
    /// The league. Without it, the only one the sync policy names, or
    /// where it names none, the only one the store holds; over several,
    /// it is refused with a command for each, ten at most, then the one
    /// that lists every league.
    #[arg(long)]
    pub league: Option<String>,
    /// pc, xbox, or sony — stashes are PoE1 only. Without it, as
    /// --league says.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
}

#[derive(Subcommand)]
pub(crate) enum PriceCmd {
    /// One line on the league's listing state and the next action (the
    /// default); --expand adds the game side, the rows and the basis.
    /// `--json`: the rows naming nothing, unreadable and of other leagues
    /// ten each beside their counts, every one under --expand.
    Status(PriceStatusArgs),
    /// One target's listing: `item/<id>`, `character/<id>`,
    /// `tab/<realm>/<id>` or `substash/<realm>/<parent>/<id>` — both
    /// sides with their causes, the raw note beside the parse; a
    /// container's items summarized under it, each set counted and
    /// listed when ten or fewer (--limit lists that many of each,
    /// --expand them all). `--json`: each set ten by default beside its
    /// counts.
    Show(PriceShowArgs),
    /// Listed items grouped by container: the first ten of the selection,
    /// counted whole on the first line (--limit lists N, --expand every
    /// one with its texts).
    /// With none of --relation, --effective and --game-text, items whose
    /// relation is `none` are left out — except unresolved ones (a
    /// statement that could decide is not known), which are listed.
    List(PriceListArgs),
    /// Set one target's price by hand — a row on an item, tab, substash
    /// or character; what it covers inherits it. Prints what it
    /// replaced, how to put that back, and a note when the facts hold no
    /// such target (a tab not fetched yet, or a typo — never a refusal).
    /// A clear takes a revision too, so the next write's revision
    /// continues from it.
    Set(PriceSetArgs),
    /// Remove one target's own price row; what it covered falls back to
    /// the next row up. Prints what it removed and the command that
    /// puts it back. A clear takes a revision too, so the next write's
    /// revision continues from it.
    Clear {
        /// The address, as for `set`.
        target: String,
        /// Only clear exactly this revision; see `set`.
        #[arg(long)]
        if_revision: Option<i64>,
    },
}

/// What `acq price status` was typed with; the default, where bare.
#[derive(clap::Args, Default)]
pub(crate) struct PriceStatusArgs {
    /// The league. Without it, the only one the sync policy names, or
    /// where it names none, the only one the store holds; over several,
    /// it is refused as `acq tabs` is.
    #[arg(long)]
    pub league: Option<String>,
    /// pc, xbox, sony or poe2. Without it, as --league says.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
    /// The game side, the rows and the basis beside the line;
    /// `--json`, every row past the first ten.
    #[arg(long)]
    pub expand: bool,
}

/// What `acq price show` was typed with.
#[derive(clap::Args)]
pub(crate) struct PriceShowArgs {
    pub target: String,
    /// The league to read the target in. Without it, the one the facts
    /// hold the target in, so an address reads back as printed; held
    /// in several, it is refused with a command for each place, ten at
    /// most, then the one that lists every league.
    #[arg(long)]
    pub league: Option<String>,
    /// The realm of an item or character target; a tab or substash
    /// address carries its own. Without it, as --league says.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
    /// List this many of each item set, the first in listing order.
    #[arg(long, value_name = "N")]
    pub limit: Option<usize>,
    #[arg(long)]
    pub expand: bool,
}

/// What `acq price list` was typed with.
#[derive(clap::Args)]
pub(crate) struct PriceListArgs {
    /// The league. Without it, the one the facts hold the containers
    /// --in and --covered-by name in, else the only one the sync policy
    /// names, or where it names none, the only one the store holds;
    /// over several, it is refused as `acq price show` is.
    #[arg(long)]
    pub league: Option<String>,
    /// The realm; a tab or substash address given to --in or
    /// --covered-by carries its own. Without it, as --league says.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
    /// none, manual_only, game_only, agree or conflict.
    #[arg(long)]
    pub relation: Option<String>,
    /// Who decides: game, manual, none or unresolved.
    #[arg(long)]
    pub effective: Option<String>,
    /// Only items physically in this container (a tab, substash or
    /// character address).
    #[arg(long = "in")]
    pub location: Option<String>,
    /// Only items a row on this target would cover: a folder's
    /// tabs' items, a map or unique tab's substashes' items too.
    #[arg(long)]
    pub covered_by: Option<String>,
    /// Only the items of a game-side count `acq price status` prints:
    /// residue, a note or tab name that reads as a price where the
    /// trade site cannot see it (a character's item, a tab that is not
    /// public); invalid_note, a note that starts like a price and does
    /// not read as one; invalid_tab_name, an item whose tab's name
    /// starts like a price and does not read as one; skip, a game-side
    /// ~skip statement in a public tab.
    #[arg(long, value_name = "TEXT")]
    pub game_text: Option<String>,
    /// List at most N items, the first in listing order; the first
    /// line says N of how many.
    #[arg(long, value_name = "N")]
    pub limit: Option<usize>,
    #[arg(long)]
    pub expand: bool,
}

/// What `acq price set` was typed with.
#[derive(clap::Args)]
pub(crate) struct PriceSetArgs {
    /// `item/<id>`, `character/<id>`, `tab/<realm>/<id>` or
    /// `substash/<realm>/<parent>/<id>`; `acq price show item/<id>`
    /// names the tab an item sits in.
    pub target: String,
    /// exact, negotiable, no_price or skip (the game's `price`, `b/o`
    /// and `~skip` work too).
    #[arg(value_name = "TYPE")]
    pub kind: String,
    /// For exact and negotiable: a decimal of up to four places
    /// (`12.5`), or a `wanted/lot` ratio (`1/5`).
    pub amount: Option<String>,
    /// For exact and negotiable: a tag of `acq reference currency`.
    pub currency: Option<String>,
    /// Only write over exactly this revision (what `acq price show`
    /// printed when you reviewed it); refused naming the current one
    /// otherwise. 0 writes only where the target has no price of its
    /// own, and is refused naming the stored revision where it has.
    /// Without it the write replaces whatever is stored — though a
    /// write racing in between still conflicts rather than being
    /// clobbered.
    #[arg(long)]
    pub if_revision: Option<i64>,
}

#[derive(Subcommand)]
pub(crate) enum SavedCmd {
    /// List the saved searches (the default): ten by name, each with its
    /// scope, its query, its revision and its id, the count of all beside;
    /// --limit lists N, --expand every one. A row this build cannot read
    /// is listed by its id and why.
    List {
        /// List this many, the first by name.
        #[arg(long, value_name = "N")]
        limit: Option<usize>,
        /// List every saved search.
        #[arg(long)]
        expand: bool,
    },
    /// One saved search, by its id or its name: its scope, its query, its
    /// revision and who wrote it. A name several share is refused, each
    /// offered by its id.
    Show {
        #[arg(value_name = "ID|NAME")]
        search: String,
    },
    /// Save a search, or change one. A new one is `--name` and the query
    /// or the site search, with no `--id`: its realm is `--realm`, else
    /// the realm its site search's URL names, else the one the facts
    /// hold, the account's named with `--account` or else every known
    /// account's (`all` where they hold none; over several it is
    /// required), its membership `--membership`, else live. A change is
    /// `--id` and what it changes — a query or a site search, `--name` (a
    /// rename), `--realm`, `--membership` — the rest kept as the row
    /// stands. A query is stored as the language prints it; a site search
    /// (`--trade`, `--trade-file`) is stored as given and translated each
    /// time the search is read, so it lists and runs with its report.
    /// Either is refused before anything is written where it does not
    /// read. Prints what it replaced and the command that puts it back.
    Set(SavedSetArgs),
    /// Remove one saved search. Prints what it removed and the command
    /// that puts it back.
    Clear {
        /// The saved search's id (`acq saved list`).
        #[arg(value_name = "ID")]
        id: String,
        /// Only clear exactly this revision; see `set`.
        #[arg(long)]
        if_revision: Option<i64>,
    },
}

/// What `acq saved set` was typed with.
#[derive(clap::Args)]
pub(crate) struct SavedSetArgs {
    /// The saved search to change, by its id (`acq saved list`).
    #[arg(long, value_name = "ID")]
    pub id: Option<String>,
    /// With --id, only write over exactly this revision (what `acq
    /// saved show` printed when you reviewed it); refused naming the
    /// current one otherwise. 0 writes the whole search at the id only
    /// where none stands there, as an undo of a clear does. Without it
    /// the write replaces the revision that stands — though a write
    /// racing in between still conflicts rather than being clobbered.
    #[arg(long)]
    pub if_revision: Option<i64>,
    /// The name: one to sixty-four characters, no line break. A label,
    /// not an identity: two searches may share one.
    #[arg(long)]
    pub name: Option<String>,
    /// The query, as `acq search` takes it. One that starts with `-`,
    /// the language's not, takes a space inside its quotes.
    pub query: Option<String>,
    /// A trade site search in place of a query, as `acq search
    /// --trade` takes it: its URL, its id or its query JSON. A URL's
    /// realm is the saved search's, so `--realm` may be left out.
    #[arg(long, value_name = "URL|ID", conflicts_with = "query")]
    pub trade: Option<String>,
    /// `--trade`, read from a file or from stdin with `-`: the query
    /// JSON as the site posts it, stored as its object.
    #[arg(long, value_name = "FILE|-", conflicts_with_all = ["query", "trade"])]
    pub trade_file: Option<String>,
    /// pc, xbox, sony, poe2, or all.
    #[arg(long)]
    pub realm: Option<String>,
    /// live, all or removed, as `acq search --membership` reads them.
    #[arg(long, value_name = "live|all|removed")]
    pub membership: Option<String>,
}

#[derive(Subcommand)]
pub(crate) enum ShopCmd {
    /// Render the shop pages to stdout for pasting by hand: one
    /// link code per posted item under its price's spoiler, one
    /// page spoiler labelled n of N, in pages of at most --size
    /// characters; an item whose game price wins (its note, or its public
    /// tab's name where the item and its substash carry no hand row) is
    /// omitted and counted, an unobserved case is
    /// blocked and counted (an item in a substash, or socketed in
    /// another: the forum has no link form for it); the sync policy's
    /// coverage and freshness are reported, never enforced. A link's
    /// `Stash<n>` is the tab's rank among the tabs the website lists,
    /// folders and substashes left out, not the API's index; under each
    /// page's label, each `Stash<n>` its links write is named by its
    /// tab's name.
    Render(ShopRenderArgs),
}

/// What `acq shop render` was typed with.
#[derive(clap::Args)]
pub(crate) struct ShopRenderArgs {
    /// The league. Without it, the only one the sync policy names, or
    /// where it names none, the only one the store holds; over several,
    /// it is refused as `acq tabs` is.
    #[arg(long)]
    pub league: Option<String>,
    /// pc, xbox, sony or poe2. Without it, as --league says.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
    /// Characters per page, the template included (the forum's hard
    /// limit).
    #[arg(long, default_value_t = acquisition_plan::shop::DEFAULT_PAGE_SIZE)]
    pub size: usize,
    /// A file whose `[items]` token each page replaces; without it
    /// the page is the items alone.
    #[arg(long)]
    pub template: Option<std::path::PathBuf>,
    /// Print one page's text alone on stdout, for the clipboard, and
    /// the render's lines (counts, facts, coverage, the page's label)
    /// on stderr; with --json, the page's own fields and beside them
    /// every key of the whole render but `pages`.
    #[arg(long)]
    pub page: Option<usize>,
    /// The whole policy table with each row's rule and count, and
    /// every item left off the page with its cell, those nothing
    /// applies to included. Without it they are counted: the --json
    /// document lists the first ten left off for a reason, the blocked
    /// first, and `left_out_total` counts them all; `posted` and each
    /// freshness list hold ten beside their counts the same way.
    #[arg(long)]
    pub expand: bool,
}

#[derive(Subcommand)]
pub(crate) enum ReferenceCmd {
    /// The currency table: every row (tag, display name, the words a
    /// parser accepts, retired marks), or one word resolved. Exact and
    /// case-sensitive; `--json` is the whole table with its evidence.
    Currency {
        /// A tag, the game's word, or a legacy alias to resolve.
        word: Option<String>,
        /// Show each row's evidence and the table's sources.
        #[arg(long)]
        expand: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum StoreCmd {
    /// Path, size, and row counts.
    Status,
    /// Characters on record (no daemon): id, address, league, freshness,
    /// live item count. The counts over every character first, then ten
    /// of them in the store's order, the highest level first in each
    /// league; --limit lists more or fewer, --expand every one. `--json` is the same document: the counts, and `rows`, the
    /// characters listed, with `left_out` counting the rest. `acq
    /// characters` (the job) fetches the list anew.
    ///
    /// The filter words and an age choose the characters counted and
    /// listed. They are `acq refresh characters`'s: under the same ones, at
    /// the same --realm and --league, this counts what that refresh
    /// selects, and an --older-than adds to the refresh what a newer
    /// listing disputes, which no list shows. A character of no league is
    /// chosen by none.
    Characters(CharactersArgs),
    /// Item events (added/moved/changed/removed) from recent ingests, the
    /// newest ten (--limit more or fewer): by default one line per
    /// location with counts (text) or the event list (--json); --expand
    /// alone picks the event list and --summary the locations in both
    /// modes, ten locations, --summary --expand every one. `--json` counts
    /// what it lists: the events `returned` and whether the limit was
    /// reached; the summary the events, the locations and each kind.
    Events(EventsArgs),
    /// Bodies the store refused as malformed, kept verbatim as evidence:
    /// the list (newest first), or one body in full by its row id.
    /// `--json` lists them under `rows`, beside `returned`, `limit` and
    /// `total`, every body on record.
    Refused {
        /// Row id from the list (or from the failed job's error).
        id: Option<i64>,
        /// The most bodies listed, the newest first (ten when not given).
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Re-extract derived columns from each item's own JSON, and drop
    /// what searches kept of the items.
    ///
    /// Refused while a daemon, or another command that writes the store,
    /// holds it (a daemon is stopped with `acq daemon stop`, another
    /// command is let finish), and nothing is rebuilt: it rewrites every
    /// item row at once, and a daemon's write of a fetch already made
    /// would wait behind it, and can fail when its wait for the file runs
    /// out.
    Rebuild,
    /// Back the account up into a directory this makes: its facts with
    /// their history, its intent and the world's saved searches.
    ///
    /// The backup is made with or without a daemon: its facts whole, with
    /// their history (when each item was
    /// first seen, its events, the items since removed), which no refresh
    /// fetches again; its intent (prices and the sync policy); and the
    /// world's saved searches. Each is a checked copy of its file, and a
    /// manifest counting what each holds is written last: a directory
    /// with no manifest is no backup. A directory that exists is refused.
    /// A backup holds no login and no job queue. `--json` is the
    /// document: `dir`, `made_at_age` and the `manifest` whole, a file the
    /// store held none of `null` in it.
    Backup {
        /// The directory to make; it must not exist.
        dir: std::path::PathBuf,
    },
    /// Put back from a backup each file the store lacks, naming each that
    /// stands.
    ///
    /// Everything is checked before anything is written: the manifest, that the backup
    /// is this account's, and each file, sound and holding what the
    /// manifest counts. A file the store holds stands, and is named, never
    /// overwritten: it stands while it or its `-wal` or `-shm` does, and
    /// is moved aside, all three, before it can be restored; run again, a
    /// restore puts back what is still lacking. Refused while a daemon,
    /// or another command that writes the store, holds it (a daemon is
    /// stopped with `acq daemon stop`, another command is let finish). A
    /// store whose files
    /// are all gone: log in (`acq auth`), `acq daemon stop`, move aside
    /// both files the login made, the facts and the intent, each with its
    /// `-wal` and `-shm` (the answer names them), then restore. `--json` is the document:
    /// `restored`, `standing` with what to move aside, `absent` (what the
    /// backup holds none of) and the `manifest`.
    Restore {
        /// The backup's directory, as `store backup` made it.
        dir: std::path::PathBuf,
    },
}

/// What `acq store characters` was typed with.
#[derive(clap::Args)]
pub(crate) struct CharactersArgs {
    /// Restrict to one realm (pc, xbox, sony, poe2); every realm otherwise.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Option<Realm>,
    /// Restrict to one league; every league otherwise.
    #[arg(long)]
    pub league: Option<String>,
    #[command(flatten)]
    pub filter: CharacterWords,
    /// Only characters fetched longer ago than this, or never: a whole
    /// number and m, h or d (90m, 6h, 2d).
    #[arg(long, value_name = "AGE", value_parser = acquisition_store::age::read_window)]
    pub older_than: Option<u32>,
    /// Only characters never fetched.
    #[arg(long)]
    pub never_fetched: bool,
    /// List this many characters in place of ten.
    #[arg(long)]
    pub limit: Option<usize>,
    /// List every character of the selection.
    #[arg(long)]
    pub expand: bool,
}

/// What `acq store events` was typed with.
#[derive(clap::Args)]
pub(crate) struct EventsArgs {
    /// How far back from now the events are read, in hours.
    #[arg(long, default_value_t = acquisition_verbs::events::DEFAULT_HOURS)]
    pub hours: f64,
    /// The most events read, the newest first (ten when not given).
    #[arg(long)]
    pub limit: Option<usize>,
    /// Every event read, one per line (the JSON default); with
    /// --summary, every location.
    #[arg(long)]
    pub expand: bool,
    /// One line per location with counts (the text default), ten
    /// locations.
    #[arg(long)]
    pub summary: bool,
}

#[derive(Subcommand)]
pub(crate) enum PolicyCmd {
    /// Print the policy in words with its revision (the default): each
    /// league it names, which tabs and characters, and the age past which
    /// they are fetched again. Then its stored value, and each realm's
    /// leagues on disk with whether the policy names them, ten a realm.
    Show {
        /// List every league, tab and character named and every league on
        /// disk, not ten.
        #[arg(long)]
        expand: bool,
    },
    /// Write the policy: inline JSON, `-` to read stdin, or `@<path>` to
    /// read a file. Validated before it is stored — a typo'd field or an
    /// unknown version is refused, never half-honored. Each realm the
    /// value names replaces that realm's policy, every league of it; a
    /// realm it does not name stays as stored, and a realm named with no
    /// leagues (`"poe2":{"leagues":{}}`) is removed. `acq policy keep` adds
    /// a league, all of it; to add part of one, read the policy with `acq
    /// policy show` and write its realm back with the league added.
    /// `--replace` writes the whole policy instead. Prints the policy now
    /// stored in words.
    #[command(after_long_help = "\
The policy, version 3:
  {\"version\":3,\"realms\":{\"pc\":{\"leagues\":{\"Standard\":{\"tabs\":\"all\",\"characters\":\"all\",\"max_age_seconds\":3600}}}}}
  realms            pc, xbox, sony or poe2, each with its leagues by name
  tabs              \"all\", or a list of tab ids (`acq stashes` or `acq tabs` print them); an id covers
                    the tab, a folder's children and a map or unique tab's substashes; not under poe2
  characters        \"all\", or a list of character ids (`acq store characters`)
  max_age_seconds   required: what is older than this is fetched again; a plan made sooner says nothing to do
A league entry names tabs, characters or both. Nothing is fetched by setting a policy: \
`acq refresh --plan` shows what it asks for, `acq refresh --apply` fetches it.")]
    Set(PolicySetArgs),
    /// Add one league to the policy, all of it: every tab (poe2 has none)
    /// and every character, those that come later included, each fetched
    /// again once a day old. The other leagues stay as they are. A league
    /// the policy names already stays as it is too, even where it keeps
    /// less: nothing is written, and the answer says so. Prints the policy
    /// now stored in words; `acq refresh --apply --to-end --realm <realm>
    /// --league <league>`, naming the league kept, then fetches it.
    Keep(PolicyKeepArgs),
    /// Remove the policy: the account is then as one that never wrote
    /// one. Prints what it removed and the command that puts it back. A
    /// clear takes a revision too, so the next write's revision continues
    /// from it.
    Clear {
        /// Only clear exactly this revision; see `set`.
        #[arg(long)]
        if_revision: Option<i64>,
    },
}

/// What `acq policy set` was typed with.
#[derive(clap::Args)]
pub(crate) struct PolicySetArgs {
    /// The policy as JSON, `-` for stdin, or `@<path>` for a file.
    pub value: String,
    /// Only write if the stored policy is at exactly this revision
    /// (what `acq policy show` printed when you reviewed it); refused
    /// with the current revision otherwise. 0 writes only where no
    /// policy is stored yet, and is refused with the stored revision
    /// where one is. Without it the write replaces whatever revision is
    /// currently stored — though a write racing in between still
    /// conflicts rather than being clobbered.
    #[arg(long)]
    pub if_revision: Option<i64>,
    /// Replace the whole policy: every realm the value does not name
    /// is removed.
    #[arg(long)]
    pub replace: bool,
}

/// What `acq policy keep` was typed with.
#[derive(clap::Args)]
pub(crate) struct PolicyKeepArgs {
    /// pc, xbox, sony, or poe2.
    #[arg(long, value_parser = acquisition_verbs::realm)]
    pub realm: Realm,
    /// The league, by its name.
    #[arg(long)]
    pub league: String,
    /// Only write over exactly this revision; see `set`.
    #[arg(long)]
    pub if_revision: Option<i64>,
}

/// `acq submit`'s kind: the protocol's list, the words the daemon's
/// refusal of an unknown kind prints (C127), and what `apply` takes.
fn submit_kind_help() -> String {
    use acquisition_protocol::job::{MOCK_ONLY_KINDS, client_kinds};
    format!(
        "One a client may submit: {}. {} run against the mock alone and are refused in real \
mode. apply takes `{{\"jobs\": [{{\"kind\", \"params\"}}, …]}}`, the single requests a plan \
authorizes (stashes, stash, characters, character); `acq refresh --apply` sends a reviewed \
plan after the checks this skips",
        client_kinds(false),
        MOCK_ONLY_KINDS.join(", ")
    )
}

#[derive(Subcommand)]
pub(crate) enum AuthCmd {
    /// Show session state (login, token expiry, keyring health).
    Status,
    /// Verify the session actually works: forces a token round-trip through
    /// the provider instead of trusting local state. Exit code 1 on failure.
    Check,
    /// Log an account out: drop its session and clear its keyring entry.
    /// `--account` names the account; with none, the sole account known,
    /// or among several the one session a running daemon holds. An account
    /// known and not logged in has its keyring entry cleared all the same.
    /// A daemon alone clears the keyring, so once an account is picked one
    /// is started where none runs; ending the login sends nothing, and a
    /// job left waiting on disk goes on, as whenever a daemon starts.
    /// A keyring turned off (`ACQ_NO_KEYRING`) clears nothing and says so;
    /// the logout still succeeds. A clear the keyring refuses, or an
    /// account index that cannot be written, is a failure that says what
    /// was and was not done and, where the entry may still stand, the
    /// command that clears it.
    /// `--json`: `logged_out`, `account`, `keyring` — `cleared`; `off`,
    /// the keyring turned off and nothing cleared; `failed`, the session
    /// dropped but the keyring refused the clear, so the entry may
    /// remain, exit 1 (this build's daemon answers a refused clear with
    /// the error document instead, in words that say the same); or
    /// `unknown`, an older daemon that did not say. On a failure, the
    /// error document.
    Logout,
}

#[derive(Subcommand)]
pub(crate) enum AccountsCmd {
    /// Stop listing an account on this computer: it is logged out as `acq
    /// auth logout` does, its keyring entry cleared, and it leaves the
    /// list, so a verb or a window that names no account no longer has to
    /// choose it. `--account` names it; with none, the sole account known.
    /// No file of the account is deleted: its items and their history, its
    /// prices and its sync policy stay in the files the answer names, and
    /// it is listed again, over these files, when it signs in again. A
    /// keyring turned off (`ACQ_NO_KEYRING`) clears nothing and says so;
    /// the account still leaves the list. A clear the keyring refuses is a
    /// failure that leaves the account logged out and listed, and prints
    /// the command that tries again; an account index that cannot be
    /// written is one too, which says how to see whether the account is
    /// still listed.
    /// `--json`: `forgot` (`username`, `uuid`); `keyring` — `cleared`, or
    /// `off`, the keyring turned off and nothing cleared; and `kept`, the
    /// path of each file that stands: `facts`, the items and their
    /// history, and `intent`, the prices and the sync policy, null for one
    /// the store does not have. On a failure, the error document.
    Forget,
}

#[derive(Subcommand)]
pub(crate) enum DaemonCmd {
    /// The daemon running: pid, version, contract revision, the executable
    /// it runs from and its hash, provider, the world it serves
    /// (its canonical store root), uptime, the idle exit it was started with, connections, queue
    /// counts, policies learned since this daemon started, the socket,
    /// log and journal paths, the rails state (its sends since this
    /// daemon started), each closure (`CLOSED`: a Cloudflare block, a
    /// rate limit (a 429, or a restriction GGG reported), or five sends in
    /// a row that failed; its kind, its routes or every route, since when,
    /// how long, until when or that its trial is out; `--json`:
    /// `rails.closures`), each wait at most an hour, then one send as its
    /// trial, whose answer ends the closure or closes it again, keyring
    /// health, and a `STOPPING` line once the
    /// daemon has begun to exit (`--json`: `rails.stopping`): it sends
    /// nothing new and refuses new work until it is gone, and then a job
    /// command that may start a daemon starts a new one. Observes only:
    /// never spawns or
    /// replaces; with no daemon running, what the ledger on disk holds
    /// — `persisted`: `waiting`, `recorded_running`, `written_at`;
    /// `null` when this shell's world has no queue yet; a daemon of
    /// another contract, artifact, provider or
    /// world is reported by its identity alone — no vitals — and left
    /// running; something that accepts the connection and does not answer
    /// hello within its deadline (5 s, `ACQ_HELLO_WITHIN`) is reported
    /// unresponsive — `--json`: running,
    /// `responsive: false`, `socket`, `lock_holder` (the pid the world's
    /// lock records) — for a human to stop by hand.
    /// `--json`, in the two identified cases: running, compatible, `socket` (the
    /// one this shell reached it through: derived from the world), which of
    /// the four dimensions match (`contract_matches`, `artifact_matches`,
    /// `provider_matches`, `world_matches`), how the daemon's file relates to this
    /// client's sibling — `artifact_relation`: `same_file`; `same_bytes`,
    /// another copy; `different`; `unhashable`; `no_sibling`, no `acqd`
    /// beside this executable; `unreported`, a daemon from before the
    /// field — and under `wanted` this client's own version, contract,
    /// provider and world (`world_absent` says why when this shell's
    /// store root does not exist) with the sibling `acqd` a job command
    /// would start, all from the one look that judged the daemon.
    Status,
    /// Stop the daemon listening on this shell's world's socket,
    /// this build's — its contract and artifact — or another's.
    /// The daemon waits up to 15 seconds for requests already sent to
    /// GGG to land and be recorded, sending nothing new, and this
    /// command waits with it until the daemon is gone, for up to 20
    /// seconds (`ACQ_STOP_WITHIN`). A stop the daemon acknowledged and
    /// this command did not see through is said on stderr, with `acq
    /// daemon status` to tell whether it is still running, and exits 1.
    /// Queued jobs stay on disk and resume under the next one; a
    /// client's jobs are never cancelled by its leaving. `--json`: with
    /// no daemon listening, `stopped: false` and `running: false` alone;
    /// else `stopped: true` (the daemon acknowledged the stop),
    /// `exit_confirmed` (this command saw it gone; false exits 1), `pid`,
    /// `version`, `provider`, `compatible`, `socket`, and the logins not
    /// in the keyring, which live in that daemon alone: `sessions_ended`,
    /// those that ended with it, seen gone (else empty), and
    /// `sessions_ending`, those that end when it exits, not seen gone
    /// (else empty).
    Stop,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_plan_conflicts_with_the_execute_selectors() {
        // `--plan` compiles the stored policy; --all/--tabs/--deep name a
        // selection, compiled and applied at once. Mixing them must be a parse error, not a
        // silently ignored flag.
        for bad in [
            vec!["acq", "refresh", "--plan", "--all"],
            vec!["acq", "refresh", "--plan", "--tabs", "a,b"],
            vec!["acq", "refresh", "--plan", "--deep"],
        ] {
            assert!(Cli::try_parse_from(&bad).is_err(), "{bad:?} must not parse");
        }
        assert!(Cli::try_parse_from(["acq", "refresh", "--plan"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "refresh", "--plan", "--league", "Hardcore"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "policy", "set", "{}", "--if-revision", "4"]).is_ok());
    }

    #[test]
    fn price_set_takes_a_type_then_an_optional_amount_and_currency() {
        for ok in [
            vec!["acq", "price", "set", "item/i1", "exact", "12.5", "chaos"],
            vec![
                "acq",
                "price",
                "set",
                "tab/pc/t1",
                "b/o",
                "1/5",
                "divine",
                "--if-revision",
                "2",
            ],
            vec!["acq", "price", "set", "item/i1", "skip"],
            vec!["acq", "price", "clear", "item/i1", "--if-revision", "3"],
        ] {
            assert!(Cli::try_parse_from(&ok).is_ok(), "{ok:?} must parse");
        }
        // The value's words are positional and at most three: a fourth is
        // a parse error, never a silently dropped word.
        assert!(
            Cli::try_parse_from([
                "acq", "price", "set", "item/i1", "exact", "1", "chaos", "extra"
            ])
            .is_err()
        );
        assert!(Cli::try_parse_from(["acq", "price", "set", "item/i1"]).is_err());
    }

    /// C42: under `--max-requests` a selection fetches its first N
    /// requests, not every target it names, and `--deep`'s pages with
    /// them: the help says so where it says what each fetches.
    #[test]
    fn the_refresh_help_qualifies_the_selection_and_its_pages_by_a_budget() {
        let cmd = <Cli as clap::CommandFactory>::command();
        let refresh = cmd.find_subcommand("refresh").expect("refresh");
        let about = refresh
            .get_long_about()
            .or(refresh.get_about())
            .expect("refresh's about")
            .to_string();
        let selection = about
            .split(". ")
            .find(|s| s.contains("fetched however fresh"))
            .expect("the sentence on what a selection fetches");
        assert!(selection.contains("--max-requests"), "{about}");
        // a selection's listing is a request of its plan, and the first:
        // a budget of one fetches the listing and no named target
        assert!(selection.contains("listings counted first"), "{about}");
        let deep = refresh
            .get_arguments()
            .find(|a| a.get_id() == "deep")
            .and_then(|a| a.get_help())
            .expect("--deep's help")
            .to_string();
        assert!(deep.contains("--max-requests"), "{deep}");
    }

    #[test]
    fn refresh_apply_conflicts_with_every_other_mode_and_a_budget_is_one_or_more() {
        // `--apply` executes a plan; the selection's flags and `--plan`
        // are different modes. A budget is a count of requests, at least
        // one, given beside any mode that compiles a plan (C42).
        for bad in [
            vec!["acq", "refresh", "--apply", "--all"],
            vec!["acq", "refresh", "--apply", "--tabs", "a,b"],
            vec!["acq", "refresh", "--apply", "--deep"],
            vec!["acq", "refresh", "--apply", "--plan"],
            vec!["acq", "refresh", "--apply", "--max-requests", "0"],
            vec!["acq", "refresh", "--apply", "--max-requests", "-1"],
            vec!["acq", "refresh", "--to-end"],
            vec!["acq", "refresh", "--plan", "--to-end"],
            vec!["acq", "refresh", "--tabs", "a", "--to-end"],
            vec!["acq", "refresh", "--apply", "--to-end", "--tabs", "a"],
            vec!["acq", "refresh", "--apply", "--to-end", "--max-requests=5"],
        ] {
            assert!(Cli::try_parse_from(&bad).is_err(), "{bad:?} must not parse");
        }
        assert!(Cli::try_parse_from(["acq", "refresh", "--apply"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "refresh", "--apply=plan.json"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "refresh", "--apply=-"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "refresh", "--apply", "--to-end"]).is_ok());
        for budgeted in [
            &["acq", "refresh", "--apply", "--max-requests", "5"][..],
            &["acq", "refresh", "--plan", "--max-requests", "5"],
            &["acq", "refresh", "--tabs", "a", "--max-requests", "5"],
        ] {
            assert!(Cli::try_parse_from(budgeted).is_ok(), "{budgeted:?}");
        }
        // The optional value takes `=` only, so a following flag can never
        // be swallowed as the FILE.
        let cli = Cli::try_parse_from(["acq", "refresh", "--apply", "--json"]).unwrap();
        match cli.cmd {
            Cmd::Refresh { apply, .. } => assert_eq!(apply.as_deref(), Some("")),
            other => panic!("parsed into the wrong command: {}", other_name(&other)),
        }
    }

    /// A refresh request's command takes its own words alone, and a flag
    /// before it, which would be read as the old selection's and dropped, a
    /// budget among them, is refused, a global one's too. The old command
    /// lines parse as they did, a tab whose id is the command's name among
    /// them.
    #[test]
    fn a_refresh_request_refuses_another_kinds_word_and_a_flag_before_it() {
        for bad in [
            &["refresh", "tabs", "--class", "Witch"][..],
            &["refresh", "tabs", "--not-class", "Witch"],
            &["refresh", "characters", "--pages"],
            &["refresh", "characters", "--type", "MapStash"],
            &["refresh", "characters", "--not-folder", "a"],
            &["tabs", "--class", "Witch"],
            &["store", "characters", "--folder", "a"],
            &["refresh", "--max-requests", "5", "tabs"],
            &["refresh", "--league", "L", "characters"],
            &["refresh", "--all", "tabs"],
            &["refresh", "--plan", "tabs"],
            &["refresh", "--apply=f", "tabs"],
            &["refresh", "--json", "tabs"],
            &["refresh", "--account", "a", "tabs"],
            &["refresh", "tabs", "--expand"],
            &["refresh", "tabs", "--plan=f"],
            &["refresh", "tabs", "--to-end"],
            &["refresh", "tabs", "--max-requests", "0"],
            &["refresh", "tabs", "--older-than", "1w"],
        ] {
            let args = ["acq"].iter().chain(bad);
            assert!(Cli::try_parse_from(args).is_err(), "{bad:?} must not parse");
        }
        for good in [
            &["refresh", "tabs"][..],
            &["--json", "--account", "a", "refresh", "tabs"],
            &["refresh", "tabs", "--json", "--account", "a", "a1", "b2"],
            &["refresh", "characters", "--plan", "--expand"],
        ] {
            let read = Cli::try_parse_from(["acq"].iter().chain(good)).unwrap();
            assert!(
                matches!(read.cmd, Cmd::Refresh { cmd: Some(_), .. }),
                "{good:?}"
            );
        }
        let read = Cli::try_parse_from(["acq", "refresh", "--tabs", "tabs", "--json"]).unwrap();
        match read.cmd {
            Cmd::Refresh {
                cmd: None, tabs, ..
            } => assert_eq!((tabs, read.json), (vec!["tabs".to_string()], true)),
            _ => panic!("the old selection's flag"),
        }
        let words = [
            "acq",
            "refresh",
            "tabs",
            "--name",
            "a, b",
            "--name",
            "-c",
            "--older-than=2d",
        ];
        assert!(
            Cli::try_parse_from(words).is_err(),
            "a value opening with -"
        );
        let words = [
            "acq",
            "refresh",
            "tabs",
            "--name",
            "a, b",
            "--name=-c",
            "--older-than=2d",
            "x",
        ];
        let Cmd::Refresh { cmd: Some(cmd), .. } = Cli::try_parse_from(words).unwrap().cmd else {
            panic!("a request")
        };
        let (words, _) = cmd.asked();
        let tabs = words.tabs.unwrap();
        assert_eq!(tabs.name.values(), ["a, b", "-c"], "a comma is a name's");
        assert_eq!(tabs.ids, Some(vec!["x".to_string()]));
        assert_eq!(words.older_than, Some(172_800));
    }

    fn other_name(_: &Cmd) -> &'static str {
        "not refresh"
    }

    #[test]
    fn plan_takes_an_optional_file_and_expand_needs_it() {
        assert!(Cli::try_parse_from(["acq", "refresh", "--plan=plan.json"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "refresh", "--plan", "--expand"]).is_ok());
        assert!(Cli::try_parse_from(["acq", "refresh", "--expand"]).is_err());
        let cli = Cli::try_parse_from(["acq", "refresh", "--plan", "--json"]).unwrap();
        match cli.cmd {
            Cmd::Refresh { plan, .. } => assert_eq!(plan.as_deref(), Some("")),
            other => panic!("parsed into the wrong command: {}", other_name(&other)),
        }
    }
}
