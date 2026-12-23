//! The terminal as a surface: how a failure reaches the person at it —
//! the words of a fault, the accounts and ways offered after it, the
//! `--json` failure document, a usage refusal — and the printed commands
//! those name, quoted for the shell (C156) and rebuilt from the command
//! line as parsed.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

use crate::printed::Printed as _;

use acquisition_verbs::Fault;
use serde_json::json;

use crate::cli::Cli;
use crate::daemon_cmd::mismatch_words;
use crate::{saved_cmd, search_cmd};

/// The failure was already printed in the command's own output format (a
/// failed job's `--json` outcome); main only sets the exit code.
#[derive(Debug)]
pub(crate) struct AlreadyReported;

impl std::fmt::Display for AlreadyReported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("already reported")
    }
}

impl std::error::Error for AlreadyReported {}

/// A command line the parser refuses, under `--json`: the same one
/// document on stdout as any other failure (C11), `kind: "usage"`, with
/// the parser's own exit 2 — the command never ran. Help and version are
/// not failures and print as they always do; so does a refusal without
/// `--json`. `--json` is read from the raw arguments, since nothing was
/// parsed: any argument spelled so before a bare `--`.
pub(crate) fn refuse_usage(e: clap::Error) -> ! {
    use clap::error::ErrorKind as Parse;
    let asked_json = std::env::args()
        .skip(1)
        .take_while(|a| a != "--")
        .any(|a| a == "--json");
    let informative = matches!(
        e.kind(),
        Parse::DisplayHelp
            | Parse::DisplayVersion
            | Parse::DisplayHelpOnMissingArgumentOrSubcommand
    );
    if informative {
        e.exit();
    }
    if !asked_json {
        // the parser's refusal, then what a pasted command met (C156): a
        // cmd.exe paste most often fails here, its quoted words split
        let _ = e.print();
        if let Some(hint) = pasted_shell_hint() {
            eprintln!("{hint}");
        }
        std::process::exit(e.exit_code());
    }
    let message = e.render().to_string();
    let message = message.trim().trim_start_matches("error: ");
    println!("{}", json!({ "error": message, "kind": "usage" }));
    std::process::exit(2);
}

/// This terminal's spellings for the one maker of a fault's words
/// (`acquisition_verbs::ways::fault_words`, C11, C116): a way
/// as the command line it prints, quoted for the shell (C156), between
/// backticks; a verb, a field and a person's act in the CLI's own words.
pub(crate) struct Spelled;

impl acquisition_verbs::ways::Spelling for Spelled {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        use acquisition_verbs::refusal::Surface as _;
        let words = Terminal::writing().argv(way)?;
        Some(format!("`{}`", printed_line(&words)))
    }

    fn verb(&self, verb: &acquisition_verbs::ways::Verb) -> String {
        use acquisition_verbs::ways::Verb;
        match verb {
            Verb::PolicySet { account } => {
                format!(
                    "`acq policy set {}`",
                    crate::price_cmd::write_flags(account)
                )
            }
            // the create-only example, every word quoted for the shell
            Verb::FirstPolicy { account } => format!(
                ", e.g. `{}`",
                printed_line(&acquisition_verbs::frontend::first_policy_words(account))
            ),
        }
    }

    fn field(&self, field: &acquisition_verbs::ways::Field) -> Option<String> {
        use acquisition_verbs::ways::Field;
        Some(match field {
            Field::League => "`--league`".into(),
            Field::Account => "--account".into(),
            Field::ReplaceAt { revision } => format!("`--replace --if-revision {revision}`"),
        })
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            // said bare: the reader is at this terminal, in the world its
            // own environment names, which is the world this command ran in
            Act::FirstLogin { .. } => " — log in with `acq auth`".into(),
            Act::LoginAgain { .. } => "; log in once with `acq auth` to fix it".into(),
            // met by a reader alone, never this terminal's writing door:
            // the person's line whole, in the world the reader acts on
            Act::MakeFile { next } => format!(" — {next}"),
            // this terminal's door starts one: no person's line
            Act::StartDaemon { .. } => " (a job command or `acq auth` starts one)".into(),
            Act::DaemonAbsent { .. } => String::new(),
            Act::ResumeJob { .. } => "a job command starts one that resumes it".into(),
            Act::ReplaceDaemon { world_matches, .. } => mismatch_words(*world_matches).into(),
            // said bare, as a login is: the daemon is this terminal's
            // world's. Both ways on, in an order true whichever holds
            // the store.
            Act::FreeStore { .. } => " — if a daemon is running, stop it with \
                                      `acq daemon stop`; otherwise let the other command \
                                      finish; then run this one again"
                .into(),
        }
    }
}

/// The failure's words: its chain as anyhow prints it, a layer fault in
/// the CLI's words where the chain holds one.
pub(crate) fn failure_words(e: &anyhow::Error) -> String {
    acquisition_verbs::fault::failure_words_by(e, |fault| {
        acquisition_verbs::ways::fault_words(fault, &Spelled)
    })
}

/// Under a text refusal whose JSON offers accounts — an account to pick
/// from those known, or a name no listed account has, with the names
/// known — one ready command per account: the offers of the refusal document `surface` prints
/// (`refusal::document`, never a second construction), each running as
/// printed (C156): a line as it stands, and a request read whole
/// (`--request`, `--next`) as the request it offers — rebound to the
/// account, its continuation reset (`refusal::again`), never the file
/// beside a scope naming another — spelled by the search's one command of a
/// request ([`offered_command`]); the first of the store's bound
/// (`acquisition_store::bound::LISTED`), the rest counted with the command
/// that lists every account. Every text path that reports such a refusal
/// prints it: main's, and `search --request`'s own. Nothing for any other
/// refusal.
pub(crate) fn ready_accounts(e: &anyhow::Error, surface: &Terminal) -> String {
    let picking = e.chain().any(|c| {
        matches!(
            c.downcast_ref::<Fault>(),
            Some(Fault::AmbiguousAccount { .. } | Fault::UnknownAccount { .. })
        )
    });
    if !picking {
        return String::new();
    }
    let doc = acquisition_verbs::refusal::document(e, surface);
    // the accounts' list the words name already, never a line of its own
    let listed = json!(printed_line(&way_words(
        &acquisition_verbs::refusal::Way::Accounts
    )));
    let lines: Vec<String> = doc["offers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["request"] != listed)
        .filter_map(|o| offered_command(&o["request"]))
        .collect();
    let (shown, left) = acquisition_store::bound::bounded(lines, None, false);
    let mut out: String = shown.iter().map(|l| format!("  `{l}`\n")).collect();
    if left > 0 {
        out.push_str(&format!(
            "  and {left} more: `acq accounts --expand` lists every account\n"
        ));
    }
    out
}

/// Under a text refusal whose words say its ways on in the request's
/// words (C143) — a pricing refusal's, a refused body's — each way as
/// this terminal runs it: the offers of the refusal document `surface`
/// prints (`refusal::document`, never a second construction), a line
/// each, what it is and then its command, as a search refusal's ways
/// print. Nothing for any other refusal.
pub(crate) fn ready_ways(e: &anyhow::Error, surface: &Terminal) -> String {
    let said = acquisition_plan::pricing::Refused::find(e).is_some()
        || e.chain()
            .any(|c| c.is::<acquisition_verbs::refusal::Pointed>());
    if !said {
        return String::new();
    }
    let doc = acquisition_verbs::refusal::document(e, surface);
    doc["offers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|o| {
            Some(format!(
                "    {}: {}\n",
                o["says"].as_str()?,
                offered_command(&o["request"])?
            ))
        })
        .collect()
}

/// An offer's request as the command a terminal prints: a line as it
/// stands; a request object as `printed.rs` spells it — what a
/// zero answer prints for its own offers — a query given as a tree alone
/// printed as its text, since that command has no tree of its own. None
/// for a request that does not read or bind: no command to print.
fn offered_command(offered: &serde_json::Value) -> Option<String> {
    if let Some(line) = offered.as_str() {
        return Some(line.to_string());
    }
    let mut request = acquisition_search::answer::Asked::read(offered)
        .ok()?
        .request;
    if request.query.text.is_none() && request.query.trade.is_none() {
        request.query.text = Some(request.bind().ok()?.text());
    }
    Some(request.command())
}

/// A failure's `--json` document (C11): the one refusal shape every
/// surface prints (`acquisition_verbs::refusal::document`), its words this
/// terminal's and its offers command lines ([`Terminal`]), this command's
/// own repeated as another account.
pub(crate) fn error_report(e: &anyhow::Error) -> serde_json::Value {
    acquisition_verbs::refusal::document(e, &Terminal::this_command())
}

/// This terminal's side of the one refusal shape: its words
/// ([`failure_words`]), and an offer as the line a shell runs — a
/// search's as the request `acq search --request` reads, as a search's
/// answer holds one — with the scope it carries spelled in flags; the
/// command refused, to repeat as another account ([`Repeat`]).
pub(crate) struct Terminal {
    repeat: Repeat,
}

/// What "the same request as another account" is at this terminal, made
/// from the command as parsed, never from its words as typed.
pub(crate) enum Repeat {
    /// The parsed command's arguments, each given on the command line,
    /// as a shell takes them: `acq --account <name>` is put before them,
    /// and an option it left out (C235, the unnamed place) between them.
    Line(ParsedLine),
    /// A request read whole (`--request`, `--next`), as it was read —
    /// the request or the object holding it — repeated by the verbs' one
    /// rule (`refusal::again`): what `acq search --request` reads.
    Request(serde_json::Value),
    /// Nothing to repeat: a write, or a command that read its input from
    /// stdin, which a line repeated would not carry.
    None,
}

/// A command's arguments as [`parsed_line`] writes them: every level's
/// options and its subcommand's name, then the last level's positionals.
#[derive(Default)]
pub(crate) struct ParsedLine {
    options: Vec<String>,
    positionals: Vec<String>,
    /// The command's own flag that lists every row ([`acquisition_verbs::refusal::Way::Whole`]):
    /// `--all` for the job list, `--expand` for any other.
    every: &'static str,
}

impl Terminal {
    /// The command this process was run as, parsed again by the parser
    /// that ran it.
    pub(crate) fn this_command() -> Terminal {
        Terminal {
            repeat: parsed_line().map_or(Repeat::None, Repeat::Line),
        }
    }

    /// A request read whole, refused: offered again as itself, the
    /// envelope it was read in kept.
    pub(crate) fn asking(envelope: serde_json::Value) -> Terminal {
        Terminal {
            repeat: Repeat::Request(envelope),
        }
    }

    /// A write's receipt: its one offer is the undo, a command line made
    /// from the receipt, and nothing is repeated.
    pub(crate) fn writing() -> Terminal {
        Terminal {
            repeat: Repeat::None,
        }
    }
}

#[cfg(test)]
impl Terminal {
    /// The surface of a command run as `args` name it.
    pub(crate) fn typed(args: &[&str]) -> Terminal {
        let cmd = <Cli as clap::CommandFactory>::command();
        let matches = cmd
            .clone()
            .try_get_matches_from(["acq"].iter().chain(args))
            .unwrap();
        let mut line = ParsedLine::default();
        parsed_level(&cmd, &matches, true, &mut line).unwrap();
        Terminal {
            repeat: Repeat::Line(line),
        }
    }
}

/// `acq policy show` as `account`: what lists a policy's leagues past the
/// ten a refusal or a receipt names (C53).
pub(crate) fn policy_show_words(account: &str) -> Vec<String> {
    [
        vec!["acq".to_string(), "policy".into(), "show".into()],
        option_words("--account", account),
    ]
    .concat()
}

/// A scope option and its value as the words of a printed command: two
/// words, or one, `--league=-L`, where the value starts with `-`, which
/// the parser would otherwise read as an option of its own. Quoted after,
/// as every word is ([`printed_line`]). The verbs' one rule, which the
/// lines they print for a person take too.
pub(crate) use acquisition_verbs::frontend::option_words;

/// The terminal's own verb for a job that fetches a list, and the options
/// that say its params: none for any other kind, or where the params hold
/// what the verb has no option for.
fn fetch_words(kind: &str, params: &serde_json::Value) -> Option<(&'static str, Vec<String>)> {
    let (verb, takes): (_, &[&str]) = match kind {
        "leagues" => ("leagues", &[]),
        "characters" => ("characters", &["realm"]),
        "stashes" => ("stashes", &["realm", "league"]),
        _ => return None,
    };
    let params = params.as_object()?;
    if params.keys().any(|key| !takes.contains(&key.as_str())) {
        return None;
    }
    let mut options = Vec::new();
    for key in takes {
        if let Some(value) = params.get(*key) {
            options.extend(option_words(&format!("--{key}"), value.as_str()?));
        }
    }
    Some((verb, options))
}

/// C42: `--max-requests N` where a next step carries a budget, nothing
/// where it carries none.
fn budget_words(max_requests: Option<std::num::NonZeroU64>) -> Vec<String> {
    max_requests
        .map(|n| option_words("--max-requests", &n.to_string()))
        .unwrap_or_default()
}

/// A command line as this terminal prints it: each word quoted for the
/// declared shell (C156), the one quoting every printed command takes.
pub(crate) fn printed_line(words: &[String]) -> String {
    words
        .iter()
        .map(|w| acquisition_search::answer::shell_quoted(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A way's words as this terminal spells it, for a line a text answer
/// prints: the words its offer would send ([`Terminal`]'s `argv`), so a
/// printed next step and an offer are one spelling.
pub(crate) fn way_words(way: &acquisition_verbs::refusal::Way) -> Vec<String> {
    use acquisition_verbs::refusal::Surface as _;
    Terminal::writing().argv(way).unwrap_or_default()
}

impl acquisition_verbs::refusal::Surface for Terminal {
    fn words(&self, e: &anyhow::Error) -> String {
        failure_words(e)
    }

    fn request(
        &self,
        way: &acquisition_verbs::refusal::Way,
    ) -> Option<(serde_json::Value, Option<&'static str>)> {
        use acquisition_verbs::refusal::Way;
        match (way, &self.repeat) {
            (Way::Again { account, .. }, Repeat::Request(envelope)) => {
                let (envelope, _) = acquisition_verbs::refusal::again(envelope, account)?;
                return Some((envelope, None));
            }
            (Way::Search(request), _) => {
                return Some((serde_json::to_value(request).ok()?, None));
            }
            _ => {}
        }
        let words = self.argv(way)?;
        Some((json!(printed_line(&words)), None))
    }

    /// The command line a way is sent back as, word by word and unquoted
    /// (C156: beside the line, what a program runs with no shell); the
    /// line is these words, each quoted for the declared shell. None for
    /// a way this surface sends as a request object, or not at all.
    fn argv(&self, way: &acquisition_verbs::refusal::Way) -> Option<Vec<String>> {
        use acquisition_verbs::refusal::Way;
        let words = |line: &[&str]| line.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        let scope = |account: &str, realm: &acquisition_protocol::realm::Realm, league: &str| {
            [
                option_words("--account", account),
                option_words("--realm", realm.as_str()),
                option_words("--league", league),
            ]
            .concat()
        };
        let every = |expand: bool| words(if expand { &["--expand"] } else { &[] });
        Some(match way {
            Way::Again {
                account,
                realm,
                league,
            } => match &self.repeat {
                Repeat::Line(line) => {
                    let filled = [
                        ("--realm", realm.map(|r| r.as_str().to_string())),
                        ("--league", league.clone()),
                    ];
                    // one the command names is the same value: a way fills
                    // what was unnamed and changes nothing named
                    let filled = filled.into_iter().filter_map(|(name, value)| {
                        let given = format!("{name}=");
                        let value = value?;
                        (!line.options.iter().any(|w| w.starts_with(&given)))
                            .then(|| option_words(name, &value))
                    });
                    [
                        words(&["acq"]),
                        option_words("--account", account),
                        line.options.clone(),
                        filled.flatten().collect(),
                        line.positionals.clone(),
                    ]
                    .concat()
                }
                Repeat::Request(_) | Repeat::None => return None,
            },
            Way::Whole { account } => match &self.repeat {
                Repeat::Line(line) => [
                    words(&["acq"]),
                    account
                        .as_deref()
                        .map(|a| option_words("--account", a))
                        .unwrap_or_default(),
                    line.options.clone(),
                    words(&[line.every]),
                    line.positionals.clone(),
                ]
                .concat(),
                Repeat::Request(_) | Repeat::None => return None,
            },
            Way::Search(_) => return None,
            // the index bare; each name a value of its own, `=` joined so
            // none is read as a flag and a pattern's commas stay its own
            Way::Describe { names } if names.is_empty() => words(&["acq", "search", "--describe"]),
            Way::Describe { names } => words(&["acq", "search"])
                .into_iter()
                .chain(names.iter().map(|name| format!("--describe={name}")))
                .collect(),
            Way::Tabs {
                account,
                realm,
                league,
            } => [words(&["acq", "tabs"]), scope(account, realm, league)].concat(),
            // C42: a budget is given where a plan is compiled, beside the
            // mode that compiles it
            Way::RefreshPlan {
                account,
                realm,
                league,
                max_requests,
            } => [
                words(&["acq", "refresh", "--plan"]),
                budget_words(*max_requests),
                scope(account, realm, league),
            ]
            .concat(),
            Way::RefreshAll {
                account,
                realm,
                league,
            } => [
                words(&["acq", "refresh", "--all"]),
                scope(account, realm, league),
            ]
            .concat(),
            // a reviewed file's scope is the plan's own, named all the
            // same: the apply refuses a flag the plan does not match
            Way::RefreshApply {
                account,
                realm,
                league,
                plan,
                max_requests,
            } => [
                words(&[
                    "acq",
                    "refresh",
                    &match plan {
                        Some(path) => format!("--apply={path}"),
                        None => "--apply".to_string(),
                    },
                ]),
                budget_words(*max_requests),
                scope(account, realm, league),
            ]
            .concat(),
            Way::PriceShow {
                target,
                account,
                realm,
                league,
            } => [
                words(&["acq", "price", "show", target]),
                option_words("--account", account),
                realm
                    .map(|r| option_words("--realm", r.as_str()))
                    .unwrap_or_default(),
                league
                    .as_deref()
                    .map(|l| option_words("--league", l))
                    .unwrap_or_default(),
            ]
            .concat(),
            Way::PriceStatus {
                account,
                realm,
                league,
                expand,
            } => [
                words(&["acq", "price", "status"]),
                every(*expand),
                scope(account, realm, league),
            ]
            .concat(),
            Way::PriceList {
                account,
                realm,
                league,
                only,
                expand,
            } => [
                words(&["acq", "price", "list"]),
                scope(account, realm, league),
                only.as_ref()
                    .map(|only| {
                        let (word, value) = only.word();
                        option_words(&format!("--{}", word.replace('_', "-")), value)
                    })
                    .unwrap_or_default(),
                every(*expand),
            ]
            .concat(),
            // a receipt's undo, as its text receipt prints it: the price
            // words after the target, the revision last
            Way::PriceSet {
                target,
                account,
                kind,
                amount,
                currency,
                if_revision,
            } => {
                let mut line = [
                    words(&["acq", "price", "set"]),
                    option_words("--account", account),
                    words(&[target, kind]),
                ]
                .concat();
                line.extend([amount, currency].into_iter().flatten().cloned());
                // a create is 0 here, since naming none at a terminal
                // replaces whatever stands
                line.extend(words(&[
                    "--if-revision",
                    &if_revision.unwrap_or(0).to_string(),
                ]));
                line
            }
            Way::PriceClear {
                target,
                account,
                if_revision,
            } => [
                words(&["acq", "price", "clear"]),
                option_words("--account", account),
                words(&[target, "--if-revision", &if_revision.to_string()]),
            ]
            .concat(),
            Way::PolicySet {
                account,
                value,
                if_revision,
                replace,
            } => [
                words(&["acq", "policy", "set"]),
                option_words("--account", account),
                words(if *replace { &["--replace"][..] } else { &[] }),
                words(&[
                    "--if-revision",
                    &if_revision.to_string(),
                    &value.to_string(),
                ]),
            ]
            .concat(),
            Way::PolicyKeep {
                account,
                realm,
                league,
                if_revision,
            } => [
                words(&["acq", "policy", "keep"]),
                scope(account, realm, league),
                words(&["--if-revision", &if_revision.to_string()]),
            ]
            .concat(),
            Way::PolicyClear {
                account,
                if_revision,
            } => [
                words(&["acq", "policy", "clear"]),
                option_words("--account", account),
                words(&["--if-revision", &if_revision.to_string()]),
            ]
            .concat(),
            // a job the terminal has a verb for is that verb
            Way::Submit {
                account,
                kind,
                params,
            } if fetch_words(kind, params).is_some() => {
                let (verb, options) = fetch_words(kind, params)?;
                [
                    words(&["acq", verb]),
                    account
                        .as_deref()
                        .map(|a| option_words("--account", a))
                        .unwrap_or_default(),
                    options,
                ]
                .concat()
            }
            // any other, a failed job's way on (C165), is the job as
            // `acq submit` takes it, its params whole
            Way::Submit {
                account,
                kind,
                params,
            } => [
                words(&["acq"]),
                account
                    .as_deref()
                    .map(|a| option_words("--account", a))
                    .unwrap_or_default(),
                words(&["submit", kind, "--params", &params.to_string()]),
            ]
            .concat(),
            Way::Result { id, wait: false } => words(&["acq", "result", &id.to_string(), "--json"]),
            Way::Result { id, wait: true } => words(&["acq", "result", &id.to_string(), "--wait"]),
            Way::Job { id } => words(&["acq", "status", &id.to_string()]),
            // `--` before a directory whose name opens with a hyphen, so it
            // runs as printed for every directory the verb took
            Way::StoreRestore { account, dir } => [
                words(&["acq", "store", "restore"]),
                option_words("--account", account),
                match dir.starts_with('-') {
                    true => words(&["--", dir]),
                    false => words(&[dir]),
                },
            ]
            .concat(),
            Way::Jobs => words(&["acq", "jobs"]),
            Way::Daemon => words(&["acq", "daemon", "status"]),
            Way::Characters {
                account,
                realm,
                league,
            } => [
                words(&["acq", "store", "characters"]),
                option_words("--account", account),
                realm
                    .map(|r| option_words("--realm", r.as_str()))
                    .unwrap_or_default(),
                league
                    .as_deref()
                    .map(|l| option_words("--league", l))
                    .unwrap_or_default(),
            ]
            .concat(),
            // the hours as the request held them, shortest round-trip,
            // never their display rounding, which could read another window
            Way::Events {
                account,
                hours,
                limit,
                summary,
                expand,
            } => [
                words(&["acq", "store", "events"]),
                option_words("--account", account),
                hours
                    .map(|h| option_words("--hours", &h.to_string()))
                    .unwrap_or_default(),
                limit
                    .map(|n| option_words("--limit", &n.to_string()))
                    .unwrap_or_default(),
                words(if *summary { &["--summary"][..] } else { &[] }),
                every(*expand),
            ]
            .concat(),
            Way::Accounts => words(&["acq", "accounts"]),
            Way::PolicyShow { account, expand } => {
                let mut line = policy_show_words(account);
                line.extend(expand.then(|| "--expand".to_string()));
                line
            }
            Way::Currencies => words(&["acq", "reference", "currency"]),
            Way::RefusedBodies { account, limit } => [
                words(&["acq", "store", "refused"]),
                option_words("--account", account),
                limit
                    .map(|n| option_words("--limit", &n.to_string()))
                    .unwrap_or_default(),
            ]
            .concat(),
            Way::SavedSearches { expand } => match expand {
                true => words(&["acq", "saved", "list", "--expand"]),
                false => words(&["acq", "saved", "list"]),
            },
            Way::SavedSearchShow { id } => words(&["acq", "saved", "show", id]),
            Way::SavedSearchRun { id, account } => [
                words(&["acq"]),
                account
                    .as_deref()
                    .map(|a| option_words("--account", a))
                    .unwrap_or_default(),
                words(&["search", "--saved", id]),
            ]
            .concat(),
            Way::SavedSearchSet(set) => saved_cmd::set_words(set),
            Way::SavedSearchClear { id, if_revision } => words(&[
                "acq",
                "saved",
                "clear",
                id,
                "--if-revision",
                &if_revision.to_string(),
            ]),
        })
    }

    fn reading(&self, offered: &acquisition_search::error::Offered) -> String {
        search_cmd::terminal_reading(offered)
    }

    fn repeats_from_its_start(&self) -> bool {
        match &self.repeat {
            Repeat::Request(envelope) => acquisition_verbs::refusal::again(envelope, "")
                .is_some_and(|(_, restarted)| restarted),
            Repeat::Line(_) | Repeat::None => false,
        }
    }
}

/// This process's command, parsed again by the parser that ran it, as
/// the words a shell takes after `acq`: every argument given on the
/// command line but `--account`, at its own level — a global's first, a
/// subcommand's after its name, an option as `--name=value`, positionals
/// last behind `--` where one starts with `-`. None where any value read
/// stdin (`-`), or a request is read whole (`--request`, `--next`: its
/// refusal offers the request itself, [`Terminal::asking`]).
fn parsed_line() -> Option<ParsedLine> {
    let cmd = <Cli as clap::CommandFactory>::command();
    let matches = cmd.clone().try_get_matches_from(std::env::args_os()).ok()?;
    let mut line = ParsedLine::default();
    parsed_level(&cmd, &matches, true, &mut line)?;
    Some(line)
}

/// The arguments that read stdin where their value is `-`, by id: any
/// other's `-` is itself.
const STDIN_ARGS: [&str; 5] = ["plan", "apply", "query_file", "trade_file", "value"];

/// One level of [`parsed_line`]: its arguments, then its subcommand's.
fn parsed_level(
    cmd: &clap::Command,
    m: &clap::ArgMatches,
    top: bool,
    line: &mut ParsedLine,
) -> Option<()> {
    let mut positionals = Vec::new();
    for arg in cmd.get_arguments() {
        let id = arg.get_id().as_str();
        if id == "account" || (arg.is_global_set() && !top) {
            continue;
        }
        if m.value_source(id) != Some(clap::parser::ValueSource::CommandLine) {
            continue;
        }
        if matches!(id, "request" | "next") {
            return None;
        }
        let named = match (arg.get_long(), arg.get_short()) {
            (Some(long), _) => format!("--{long}"),
            (None, Some(short)) => format!("-{short}"),
            (None, None) => String::new(),
        };
        if !arg.get_action().takes_values() {
            let times = match arg.get_action() {
                clap::ArgAction::Count => usize::from(m.get_count(id)),
                _ => 1,
            };
            line.options.extend(std::iter::repeat_n(named, times));
            continue;
        }
        let values: Vec<String> = m
            .get_raw(id)?
            .map(|v| v.to_str().map(str::to_string))
            .collect::<Option<_>>()?;
        if STDIN_ARGS.contains(&id) && values.iter().any(|v| v == "-") {
            return None;
        }
        if arg.is_positional() {
            positionals.extend(values);
        } else if arg.get_long().is_some() {
            line.options
                .extend(values.into_iter().map(|v| format!("{named}={v}")));
        } else {
            for v in values {
                line.options.push(named.clone());
                line.options.push(v);
            }
        }
    }
    if positionals.iter().any(|v| v.starts_with('-')) {
        positionals.insert(0, "--".into());
    }
    line.positionals = positionals;
    if let Some((name, sub)) = m.subcommand() {
        line.options.append(&mut line.positionals);
        line.options.push(name.to_string());
        parsed_level(cmd.find_subcommand(name)?, sub, false, line)?;
    } else {
        // bare, it is its default verb, whose options a repeat fills
        match cmd.get_name() {
            "price" => line.options.push("status".into()),
            "policy" => line.options.push("show".into()),
            _ => {}
        }
        line.every = match cmd.get_name() {
            "jobs" => "--all",
            _ => "--expand",
        };
    }
    Some(())
}

/// [`shell_hint`] over this command's own words, under the shell the
/// environment says the printed commands are for.
pub(crate) fn pasted_shell_hint() -> Option<&'static str> {
    use acquisition_search::answer::Shell;
    shell_hint(
        std::env::args().skip(1),
        Shell::of_environment() == Shell::Pwsh,
    )
}

/// C156: where the commands acq prints are for PowerShell 7.3 or newer,
/// declared or detected, a failed command whose words carry what another
/// Windows shell leaves of a printed one says so after its refusal, and
/// names the declaration that quotes them for that shell, in its own
/// syntax: a word still in single quotes, which cmd.exe reads as no
/// quote, or JSON with no double quote left, which Windows PowerShell 5.1
/// strips from an argument. Elsewhere, and on any other failure, nothing.
fn shell_hint(args: impl Iterator<Item = String>, powershell: bool) -> Option<&'static str> {
    if !powershell {
        return None;
    }
    let mut hint = None;
    for arg in args {
        if arg.starts_with('\'') {
            return Some(
                "a word still holds its single quotes, as cmd.exe passes them: \
                 the commands acq prints are for PowerShell 7.3 or newer; \
                 in cmd.exe, `set ACQ_SHELL=cmd` quotes them for it",
            );
        }
        if arg.starts_with('{') && arg.contains(':') && !arg.contains('"') {
            hint = Some(
                "the JSON reached acq with no double quotes, as Windows PowerShell 5.1 \
                 passes them: the commands acq prints are for PowerShell 7.3 or newer; \
                 in Windows PowerShell 5.1, `$env:ACQ_SHELL = 'powershell5'` quotes them for it",
            );
        }
    }
    hint
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ways this terminal sends no request for, each with the ruling
    /// that says so: none. Any other way it sends none for fails the table.
    const UNSENT: [(&str, &str); 0] = [];

    /// A command that read stdin is not repeated, and a literal `-` is a
    /// value like any other: which it is, the argument says.
    #[test]
    fn a_repeated_command_drops_stdin_and_keeps_a_literal_hyphen() {
        let repeated = |args: &[&str]| {
            let cmd = <Cli as clap::CommandFactory>::command();
            let args = ["acq"].iter().chain(args);
            let matches = cmd.clone().try_get_matches_from(args).unwrap();
            let mut line = ParsedLine::default();
            parsed_level(&cmd, &matches, true, &mut line)?;
            Some([line.options, line.positionals].concat().join(" "))
        };
        assert_eq!(
            repeated(&["price", "list", "--league=-"]).as_deref(),
            Some("price list --league=-")
        );
        for read in [
            &["refresh", "--plan=-"][..],
            &["refresh", "--apply=-"],
            &["search", "--query-file", "-"],
            &["search", "--trade-file", "-"],
            &["policy", "set", "-"],
            &["saved", "set", "--name", "n", "--trade-file", "-"],
        ] {
            assert_eq!(repeated(read), None, "{read:?}");
        }
    }

    /// A fault's remedy on this surface, row by row over the verbs' one
    /// table (`acquisition_verbs::ways::remedy_rows`): the kinds its
    /// document carries (`remedy`); every way its words spell one the
    /// document offers, and a person's act they say one its `next` holds;
    /// every way sent, or in [`UNSENT`] by ruling; each offer a command
    /// line the CLI's parser accepts as printed.
    #[test]
    fn every_faults_remedy_is_in_its_document_and_each_offer_parses() {
        use acquisition_verbs::refusal::{Surface as _, fault_ways};
        use acquisition_verbs::ways::{Remedy, asked, remedy, remedy_rows};
        use clap::Parser as _;
        let surface = Terminal {
            repeat: Repeat::Line(ParsedLine {
                options: ["tabs", "--league=Standard"].map(String::from).to_vec(),
                positionals: Vec::new(),
                every: "--expand",
            }),
        };
        for fault in remedy_rows() {
            let kinds = remedy(&fault);
            let (words, said) = asked(&fault, &Spelled);
            let ways = fault_ways(&fault, false);
            for way in &said.ways {
                assert!(
                    ways.iter().any(|(w, _)| w == way),
                    "{words}: the words spell {way:?}, which the document does not offer"
                );
            }
            assert_eq!(kinds.contains(&Remedy::Offer), !ways.is_empty(), "{words}");
            assert_eq!(
                kinds.contains(&Remedy::Words),
                said.verbs + said.fields > 0,
                "{words}"
            );
            for (way, _) in &ways {
                assert!(
                    surface.request(way).is_some()
                        || UNSENT.iter().any(|(w, _)| *w == format!("{way:?}")),
                    "{words}: {way:?} is not sent, and no ruling says so"
                );
            }
            let doc = acquisition_verbs::refusal::document(&anyhow::Error::from(fault), &surface);
            assert_eq!(doc["error"], json!(words), "{doc}");
            assert_eq!(
                kinds.contains(&Remedy::Next),
                doc.get("next").is_some(),
                "{doc}"
            );
            if said.acts > 0 {
                assert!(
                    doc.get("next").is_some(),
                    "a person's act with no next: {doc}"
                );
            }
            for offer in doc["offers"].as_array().into_iter().flatten() {
                let argv: Vec<&str> = offer["argv"]
                    .as_array()
                    .unwrap_or_else(|| panic!("an offer with no argv: {offer}"))
                    .iter()
                    .map(|w| w.as_str().unwrap())
                    .collect();
                assert!(
                    crate::cli::Cli::try_parse_from(&argv).is_ok(),
                    "{offer} is not a command line the CLI takes"
                );
            }
        }
    }

    /// C156: a refusal under PowerShell 7.3, declared or detected, names
    /// the shell a pasted command met, from what that shell left of its
    /// words, and the declaration for that shell; under any other shell,
    /// and for words no shell mangled, nothing.
    #[test]
    fn c156_a_refusal_names_the_windows_shell_a_pasted_command_met() {
        let words = |w: &[&str]| {
            w.iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .into_iter()
        };
        let cmd = shell_hint(words(&["search", "--account", "'Alice#1234'"]), true).unwrap();
        assert!(
            cmd.contains("cmd.exe")
                && cmd.contains("PowerShell 7.3")
                && cmd.contains("`set ACQ_SHELL=cmd`"),
            "{cmd}"
        );
        let ps5 = shell_hint(words(&["policy", "set", "{version:3,realms:{}}"]), true).unwrap();
        assert!(
            ps5.contains("Windows PowerShell 5.1")
                && ps5.contains("PowerShell 7.3")
                && ps5.contains("`$env:ACQ_SHELL = 'powershell5'`"),
            "{ps5}"
        );
        assert_eq!(
            shell_hint(words(&["policy", "set", r#"{"version":3}"#]), true),
            None
        );
        assert_eq!(shell_hint(words(&["search", "class=Rings"]), true), None);
        assert_eq!(shell_hint(words(&["search", "'x'", "{a:b}"]), false), None);
    }

    /// The unreadable policy's remedy names both flags the retry needs:
    /// the merge would read the row it cannot; and its read-back names
    /// the account it was refused for.
    #[test]
    fn the_unreadable_policy_remedy_names_a_whole_write_at_its_revision() {
        let words = acquisition_verbs::ways::fault_words(
            &Fault::UnreadablePolicy {
                username: "Alice#1234".into(),
                selector: acquisition_store::Selector::typed("Alice#1234"),
                revision: 3,
                detail: "newer".into(),
            },
            &Spelled,
        );
        assert!(words.contains("`--replace --if-revision 3`"), "{words}");
        assert!(
            words.contains("`acq policy show --account 'Alice#1234'` names it"),
            "{words}"
        );
    }

    /// #479: a realm the policy covers no league of names the policy's
    /// write as the account it was refused for, so it runs as printed
    /// with a second account known.
    #[test]
    fn a_realm_with_no_league_covered_names_the_write_as_its_account() {
        let words = acquisition_verbs::ways::fault_words(
            &Fault::NotCovered {
                username: "Alice#1234".into(),
                selector: acquisition_store::Selector::typed("u-alice"),
                realm: acquisition_protocol::realm::Realm::Xbox,
                league: "Standard".into(),
                covered: Vec::new(),
                max_requests: None,
            },
            &Spelled,
        );
        assert!(
            words.ends_with(": `acq policy set --account u-alice` covers a league"),
            "{words}"
        );
    }
}
