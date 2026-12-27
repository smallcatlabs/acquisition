//! The intent layer's CLI surface: `acq policy` reads and writes the
//! per-account sync-policy annotation (through the store crate, under
//! compare-and-swap), `acq policy keep` adding one league to it;
//! `acq refresh --plan` compiles it into a [`RefreshPlan`] — offline,
//! spending nothing — and `--apply` runs one, or with `--to-end` one
//! after another until nothing is left to send. `acq refresh tabs` and
//! `acq refresh characters` compile a request in the policy's place
//! ([`refresh_requested`]) and go the same road. A running
//! daemon enriches the plan with its read-only quote; the command never
//! spawns one just to decorate output the planner computed with the
//! daemon down.
//!
//! Text output follows the legibility ruling (C53): one verdict line
//! before detail, actions grouped by kind and parent and counted by
//! reason (`--expand` lists every one), a failure that names the job, its
//! target, the cause and where the evidence is, and the same renderer for
//! a fresh compile and a reviewed file (`--plan=FILE`) — the text is a
//! function of the envelope, which itself never changes for presentation.
//!
//! What C53 (three levels of output) comes to here:
//!
//! - The envelope and every `--json` output keep every action explicit,
//!   and no field is added to the envelope for presentation; `--expand`
//!   lists every entity in text.
//! - An empty plan says what is fresh and for how long; a missing quote
//!   says `no daemon running` once, without an OS error string (`--plan`
//!   never spawns).
//! - Column widths come from the data, capped with `…` where a name is
//!   cut, never silently; ids stay full where they are the handle.
//!
//! Considered and rejected, each with its reason:
//!
//! - A `summary` block in the plan envelope: a schema bump and one more
//!   derived quantity to validate, for presentation; `--plan=FILE` makes
//!   the text a function of the JSON without touching the envelope.
//! - Counting everything, no threshold: a five-tab plan reads better
//!   listed than counted, and a stated threshold keeps the shape
//!   predictable.
//! - Names without ids in the expanded character lines: ids are what a
//!   policy names; the default view drops them by counting.
//! - The events JSON defaulting to the summary: a script reading events
//!   wants the list, with its returned count and limit indicator.
//! - Colour or other decoration: captured output is the common case.
//! - A `--quiet` driver: its problem was repetition, not volume.
//! - A store-side event summary function: the event list is grouped above
//!   the store, with the reads a frontend has; the grouping moved to the
//!   shared layer (`acquisition_verbs::events::summary`) once the MCP, the
//!   second consumer, asked for it.

use std::collections::BTreeSet;
use std::num::NonZeroU64;

use acquisition_plan::pricing::Expect;
use acquisition_plan::{
    After, Chosen, FetchReason, LeagueNote, ListingReason, NotedList, PlanNotes, PolicyWrite,
    RefreshAction, RefreshPlan, RefreshRequest, RequestWords, Spent,
};
use acquisition_protocol::job::Outcome;
use acquisition_protocol::protocol::{Quote, QuoteScope};
use acquisition_protocol::realm::Realm;
use acquisition_store::Selector;
use acquisition_store::filter::holds_pages;
use acquisition_verbs::onward::{self, Offered, Offers, PlanFrom, Said};
use acquisition_verbs::refresh::{PlanSpans, Requested, Sent};
use acquisition_verbs::refusal::Way;
use acquisition_verbs::words::{
    changes_line, dur, facts_line, head_said, pages_left_out_said, render_nothing_to_do,
    render_skips, request_said, requests,
};
use acquisition_verbs::{Apply, Asks, At, Kept, Planned, PolicyStood, QuoteNote, UncoveredTabs};
use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;

use crate::cli::{PolicyKeepArgs, PolicySetArgs, RequestArgs};
use crate::run::Ctx;
use crate::store_cmd::widest;
use crate::terminal::{Terminal, emit, print_json, undo_said};

use acquisition_search::words::plural;

/// The channel every intent write from this binary is stamped with (C65).
pub(crate) const WRITTEN_VIA: &str = "cli";

/// Groups of this many entities or fewer are listed one per line; larger
/// groups are counted (the ruling's threshold; `--expand` lists every one).
const LIST_UP_TO: usize = 10;

/// `acq policy show`: the policy in words under its revision, its stored
/// value, which a person edits to write the next one, then the `held:`
/// line, each realm's leagues on disk with the policy's word on each, ten
/// a realm unless `--expand`; `--json` the MCP's `sync_policy`
/// document, `{"policy": row, "said": […], "leagues_held": […]}`, row null
/// when none is set (C149: a success is never a bare `null`).
pub fn policy_show(cx: &Ctx, expand: bool, json: bool) -> Result<()> {
    let account = cx.account()?;
    let shown = account.policy_shown(expand)?;
    let ways = onward::policy_shown(&shown, account.selector());
    let shown = Offered::with(shown, ways, &Terminal::this_command());
    if json {
        return print_json(&shown);
    }
    let (shown, every) = (shown.answer, shown.offers);
    let held = match &shown.leagues_held_unavailable {
        Some(why) => format!("held: unknown, the facts file could not be read: {why}\n"),
        None => crate::leagues_cmd::policy_held_line(&shown.leagues_held, every.whole()),
    };
    let said = shown.said;
    match shown.policy {
        None => {
            println!(
                "no sync policy is set — write one with `{}`",
                crate::terminal::printed_line(&acquisition_verbs::frontend::first_policy_words(
                    account.selector()
                ))
            )
        }
        Some(shown) => {
            let value = serde_json::to_string_pretty(&shown.value)?;
            let revision = format!(
                "revision {}, updated {}",
                shown.revision,
                acquisition_store::age::ago(acquisition_store::now(), Some(shown.updated_at))
            );
            match said {
                Some(said) => print!("sync policy, {revision}:\n{}{value}\n", said_lines(&said)),
                // a policy this build cannot read (C151): its value alone
                None => println!("{value}\n{revision}"),
            }
        }
    }
    print!("{held}");
    Ok(())
}

/// The verbs' lines of a policy, each indented under the line before.
fn said_lines(said: &[String]) -> String {
    said.iter().map(|line| format!("  {line}\n")).collect()
}

/// `acq policy set`, through the layer's write (C52, C35). `--if-revision`
/// is the CAS at the human boundary: given, the write lands only over
/// exactly the revision the caller reviewed; omitted, over the one read
/// just before the put ([`Expect::Current`]), and never over a stored
/// policy this build cannot read. `--replace` writes the whole policy
/// instead of its realms (C36).
pub fn policy_set(cx: &Ctx, args: PolicySetArgs, json: bool) -> Result<()> {
    let text = match args.value.as_str() {
        "-" => std::io::read_to_string(std::io::stdin()).context("reading policy from stdin")?,
        v if v.starts_with('@') => {
            let path = &v[1..];
            std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?
        }
        v => v.to_string(),
    };
    let value: Value = serde_json::from_str(&text).context("the policy must be JSON")?;
    let write = if args.replace {
        PolicyWrite::Replace
    } else {
        PolicyWrite::Merge
    };
    let written =
        cx.account()?
            .set_policy(&value, Expect::or(args.if_revision, Expect::Current), write)?;
    policy_written(&written, json)
}

/// A policy write's receipt, whichever verb made it.
fn policy_written(written: &acquisition_verbs::frontend::PolicyWritten, json: bool) -> Result<()> {
    let receipt = acquisition_verbs::receipt::policy(written, &Terminal::writing());
    if json {
        println!("{}", serde_json::to_string_pretty(&receipt)?);
    } else {
        println!(
            "sync policy written (revision {}){}",
            written.row.revision,
            preview_line(written, &receipt.offers)
        );
        print!("{}", said_lines(&written.said));
        print!(
            "{}",
            league_note_lines(
                &written.league_notes,
                acquisition_store::now(),
                &receipt.offers
            )
        );
    }
    Ok(())
}

/// `acq policy keep`: one league added through the verbs' one read and
/// write of the policy ([`acquisition_verbs::Account::keep_league`]),
/// `if_revision` as `policy set` takes it. A write answers as `policy
/// set`'s; a league the policy named already, that it stands, what of it
/// is kept and its plan.
pub fn policy_keep(cx: &Ctx, args: PolicyKeepArgs, json: bool) -> Result<()> {
    let (realm, league) = (args.realm, args.league.as_str());
    let account = cx.account()?;
    let expect = Expect::or(args.if_revision, Expect::Current);
    let stood = match account.keep_league(realm, league, expect)? {
        Kept::Written(written) => return policy_written(&written, json),
        Kept::Stood(stood) => At {
            answer: *stood,
            realm,
            league: Some(league.to_string()),
        },
    };
    let ways = onward::league_stood(account.selector(), realm, league);
    let stood = Offered::with(stood, ways, &Terminal::writing());
    if json {
        return print_json(&stood);
    }
    let PolicyStood { note, said, .. } = &stood.answer.answer;
    println!("{note}\n{}", said_lines(said).trim_end());
    if let Some(plan) = stood
        .offers
        .line(|way| matches!(way, Way::RefreshPlan { .. }))
    {
        println!("next: `{plan}` previews the work");
    }
    Ok(())
}

/// `acq policy clear`: the clear through the layer's compare-and-swap,
/// `if_revision` as `policy set` takes it; `--json` the verbs' receipt,
/// the text the revision it left, the one it cleared and the command that
/// puts it back.
pub fn policy_clear(cx: &Ctx, if_revision: Option<i64>, json: bool) -> Result<()> {
    let cleared = cx
        .account()?
        .clear_policy(Expect::or(if_revision, Expect::Current))?;
    let receipt = acquisition_verbs::receipt::policy_cleared(&cleared, &Terminal::writing());
    if json {
        return print_json(&receipt);
    }
    // the row cleared, read or not (C151): its revision either way
    let was = match (&cleared.prior, &cleared.prior_unreadable) {
        (Some(row), _) => format!(", was revision {}", row.revision),
        (None, Some(row)) => format!(", was revision {}, unreadable: {}", row.revision, row.fault),
        (None, None) => String::new(),
    };
    println!(
        "sync policy cleared at revision {}{was}\nnext: {}",
        cleared.revision,
        undo_said(&receipt)
    );
    Ok(())
}

/// The policy write's next step: the plan of each league the realms it
/// wrote cover, as the account it ran as. None where they cover no league
/// (a realm removed).
fn preview_line(written: &acquisition_verbs::frontend::PolicyWritten, offers: &Offers) -> String {
    let Ok(policy) = acquisition_plan::SyncPolicy::from_value(&written.row.value) else {
        return String::new();
    };
    let plans: Vec<String> = offers
        .lines(|way| matches!(way, Way::RefreshPlan { .. }))
        .map(|line| format!("`{line}`"))
        .collect();
    // C53: ten plans named, the rest counted, and what lists them
    let covered: usize = written
        .target
        .realms
        .iter()
        .filter_map(|realm| Some(policy.realms.get(realm)?.leagues.len()))
        .sum();
    let more = match offers.line(|way| matches!(way, Way::PolicyShow { .. })) {
        Some(show) => format!(", and {} more: `{show}` lists them", covered - plans.len()),
        None => String::new(),
    };
    match plans.is_empty() {
        true => String::new(),
        false => format!(" — preview the work with {}{more}", plans.join(", ")),
    }
}

/// C126 (a league no listing names is a note): one line for each league
/// no listing names, or for each list never fetched one line naming every
/// league to be read against it. Nothing refuses on it. The fetch it
/// names is the document's offer; none where no words pick the account
/// alone.
fn league_note_lines(notes: &[LeagueNote], now: i64, offers: &Offers) -> String {
    // the note's list: the league list, or a realm's characters
    let of = |n: &LeagueNote| (n.list == NotedList::Characters).then_some(n.realm);
    let fetch = |list: Option<Realm>| {
        offers.line(|way| match (way, list) {
            (Way::Submit { kind, .. }, None) => kind == "leagues",
            (Way::Submit { kind, params, .. }, Some(realm)) => {
                kind == "characters" && params["realm"] == realm.as_str()
            }
            _ => false,
        })
    };
    let league = |n: &LeagueNote| {
        format!(
            "{}{}",
            acquisition_verbs::words::realm_prefix(n.realm),
            n.league
        )
    };
    let mut out = String::new();
    let mut said = Vec::new();
    for list in notes.iter().filter(|n| n.list_fetched_at.is_none()).map(of) {
        if said.contains(&list) {
            continue;
        }
        said.push(list);
        let unread: Vec<String> = notes
            .iter()
            .filter(|n| n.list_fetched_at.is_none() && of(n) == list)
            .map(league)
            .collect();
        let name = match list {
            None => "league list".to_string(),
            Some(realm) => format!("{realm} character list"),
        };
        out.push_str(&format!(
            "note: the {name} was never fetched, so {} {} not read against it{}\n",
            unread.join(", "),
            if unread.len() == 1 { "is" } else { "are" },
            fetch(list)
                .map(|f| format!(" (`{f}` fetches it)"))
                .unwrap_or_default()
        ));
    }
    for note in notes {
        if let Some(at) = note.list_fetched_at {
            out.push_str(&format!(
                "note: {} is not among the leagues {}fetched {}{}\n",
                league(note),
                match note.list {
                    NotedList::Leagues => "",
                    NotedList::Characters => "of the characters ",
                },
                acquisition_store::age::ago(now, Some(at)),
                fetch(of(note))
                    .map(|f| format!(" (`{f}`)"))
                    .unwrap_or_default()
            ));
        }
    }
    out
}

/// The compile's notes under a plan (C126; a covered league with no
/// character listed in it).
fn plan_note_lines(plan: &RefreshPlan, notes: &PlanNotes, now: i64, offers: &Offers) -> String {
    let mut out = league_note_lines(notes.league.as_slice(), now, offers);
    if notes.no_characters_listed {
        let listed = plan
            .basis
            .character_listing
            .as_ref()
            .and(PlanSpans::of(plan, now).character_listing)
            // the plan's clock, as its wrapper and note measure it
            .map(|age| format!(", listed {} before the plan", dur(age)))
            .unwrap_or_default();
        out.push_str(&format!(
            "characters: none in {}{} (the realm's character listing{listed})\n",
            acquisition_verbs::words::realm_prefix(plan.realm),
            plan.league
        ));
    }
    out
}

/// A plan from a path or stdin (`-`), through the layer's one reader
/// ([`acquisition_verbs::refresh::read_plan`], C46) and so the planner's
/// validating parse: the document `--plan --json` prints or its envelope
/// alone. Its ages are not read: the caller says them.
fn read_plan(source: &str) -> Result<Planned> {
    let text = match source {
        "-" => std::io::read_to_string(std::io::stdin()).context("reading the plan from stdin")?,
        path => std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?,
    };
    let value: Value = serde_json::from_str(&text).context(
        "the plan must be JSON — the document `acq refresh --plan --json` prints, or its `plan` alone",
    )?;
    Ok(acquisition_verbs::refresh::read_plan(&value)?)
}

/// `acq refresh --plan`: the stored policy compiled, or a reviewed file
/// read, quoted by a running daemon if one answers (C10); nothing is
/// submitted. `--json` is the layer's [`Planned`] whole, the MCP's
/// `refresh_plan` document. Nothing goes to stderr: what the document
/// carries is said once, in it.
///
/// A file names its own place, so either flag beside it must agree
/// ([`check_flags`]); it is said at this run's instant, reads no store and
/// asks no quote. Without one, a place unnamed is the policy's (C235).
pub async fn refresh_plan(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    source: Option<&str>,
    json: bool,
    expand: bool,
    max_requests: Option<NonZeroU64>,
) -> Result<()> {
    refuse_a_budget_beside_a_file(source, max_requests)?;
    let (planned, account) = match source {
        Some(source) => {
            let planned = read_plan(source)?;
            check_flags(&planned.plan, realm, league)?;
            let account = file_account(cx, &planned.plan)?;
            // a reviewed file is said at this run's instant, with what
            // its compile recorded where it is a plan document
            (planned.aged(acquisition_store::now()), account)
        }
        None => {
            let account = cx.account()?;
            let selector = account.selector().clone();
            let (realm, league) = account.place(realm, league, &Asks::Policy)?;
            (
                account.open()?.plan(realm, &league, max_requests).await?,
                PlanAccount::Picked(selector),
            )
        }
    };
    let from = match source {
        Some("-") => PlanFrom::Spent,
        Some(path) => PlanFrom::File(path),
        None => PlanFrom::Compiled,
    };
    let ways = onward::planned(&planned.plan, &planned.notes, account.selector(), from);
    let planned = Offered::with(planned, ways, &Terminal::this_command());
    // the one document, which `--apply` takes whole as it takes its `plan`
    // alone
    emit(&planned, json, |planned| {
        render_plan(&planned.answer, expand, source, &account, &planned.offers)
    })
}

/// C42: a budget is given where a plan is compiled, so never beside a
/// reviewed plan file, which was cut, or not, where it was compiled.
fn refuse_a_budget_beside_a_file(
    source: Option<&str>,
    max_requests: Option<NonZeroU64>,
) -> Result<()> {
    if source.is_some() && max_requests.is_some() {
        bail!(
            "--max-requests cuts a plan where it is compiled, and a plan file's budget was \
             given where it was compiled: apply the file as it is, or compile a plan under a \
             budget with `acq refresh --plan --max-requests N`"
        );
    }
    Ok(())
}

/// Whose a plan's account is, as the index read at this run says: what
/// its printed commands may name (#479). A command names the account only
/// where the index establishes whose it is.
pub(crate) enum PlanAccount {
    /// The entry holding the plan's id, by the maker's selector: the
    /// commands name it.
    Picked(Selector),
    /// The entry holding the plan's id, which no words pick alone among
    /// the accounts known: no command names it, as no retry is offered
    /// for an account row no words pick.
    Unpicked,
    /// No entry holds the plan's id (a plan from another world, or one
    /// with no index): no command names it, since its id as words may
    /// pick another account here.
    Unknown,
}

impl PlanAccount {
    /// The account as a command names it, where any words do.
    fn selector(&self) -> Option<&Selector> {
        match self {
            PlanAccount::Picked(selector) => Some(selector),
            PlanAccount::Unpicked | PlanAccount::Unknown => None,
        }
    }
}

/// The account a reviewed plan file's printed commands name, as the index
/// spells it at this run: the entry carrying the plan's id, which an apply
/// of that file must run as (C44), whatever name the plan was compiled
/// under (a rename keeps the id), by the maker's selector. An index that
/// cannot be read is refused as every verb refuses it, never taken for
/// none known.
fn file_account(cx: &Ctx, plan: &RefreshPlan) -> Result<PlanAccount> {
    let held = cx
        .frontend
        .accounts()?
        .accounts
        .into_iter()
        .find(|row| row.uuid.as_deref() == Some(plan.account_uuid.as_str()));
    Ok(match held {
        Some(row) => match row.selector {
            Some(selector) => PlanAccount::Picked(selector),
            None => PlanAccount::Unpicked,
        },
        None => PlanAccount::Unknown,
    })
}

/// `acq refresh --apply`: a reviewed plan ([`read_plan`]), or the stored
/// policy compiled now, executed through the layer's apply: its unspent
/// actions (C111) as one `apply` parent job the daemon admits or refuses
/// whole (C38). The flag check runs first, then the layer's staleness gate
/// (C44), both before any daemon contact; an empty plan never contacts one.
pub async fn refresh_apply(
    cx: &Ctx,
    realm_flag: Option<Realm>,
    league_flag: Option<&str>,
    plan_source: Option<&str>,
    max_requests: Option<NonZeroU64>,
    json: bool,
) -> Result<()> {
    refuse_a_budget_beside_a_file(plan_source, max_requests)?;
    let mut opened = cx.account()?.open()?;
    let plan = match plan_source {
        Some(source) => read_plan(source)?.plan,
        None => {
            let (realm, league) = opened
                .account
                .place(realm_flag, league_flag, &Asks::Policy)?;
            opened.compile(realm, &league, acquisition_store::now(), max_requests)?
        }
    };
    check_flags(&plan, realm_flag, league_flag)?;
    apply_plan(&mut opened, &plan, None, json).await
}

/// `acq refresh --tabs`, `--all` and `--characters` (C44, C76):
/// the selection compiled into a plan — quoted by a running daemon, printed as `--plan`
/// prints one — and applied through the one apply road `--apply` takes.
/// `--json` prints the apply's document alone, as `--apply --json` does.
pub async fn refresh_selection(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    selection: acquisition_plan::PlanSelection,
    max_requests: Option<NonZeroU64>,
    json: bool,
) -> Result<()> {
    let mut opened = cx.account()?.open()?;
    let (realm, league) = opened
        .account
        .place(realm, league, &Asks::Selection(&selection))?;
    let planned = opened
        .plan_selection(realm, &league, &selection, max_requests)
        .await?;
    let noted = onward::noted(&planned.notes, Some(opened.account.selector()));
    if !json {
        print!(
            "{}",
            render_plan(
                &planned,
                false,
                None,
                &PlanAccount::Picked(opened.account.selector().clone()),
                &Offers::of(noted.iter().cloned().collect(), &Terminal::writing())
            )
        );
    }
    apply_plan(&mut opened, &planned.plan, noted, json).await
}

/// `acq refresh tabs` and `acq refresh characters` (C240, a refresh
/// fetches what its request selects): the request's plan printed, and
/// under `--plan` nothing more; else applied to its end, each round the
/// same request compiled again less what the command has sent, under what
/// is left of its budget. `--json` is the plan document under `--plan`,
/// else the rounds' ([`to_the_end`]).
pub async fn refresh_requested(
    cx: &Ctx,
    words: RequestWords,
    args: RequestArgs,
    json: bool,
) -> Result<()> {
    let account = cx.account()?;
    let picked = PlanAccount::Picked(account.selector().clone());
    let asked = account.requested(args.realm, args.league.as_deref(), words, args.max_requests)?;
    let mut opened = account.open()?;
    let planned = opened.plan_requested(&asked).await?;
    let named = picked.selector();
    let ways = match args.plan {
        true => onward::planned(&planned.plan, &planned.notes, named, PlanFrom::Compiled),
        // the plan is applied here, so its text offers no command for it
        false => onward::noted(&planned.notes, named).into_iter().collect(),
    };
    let planned = Offered::with(planned, ways, &Terminal::this_command());
    if args.plan || !json {
        emit(&planned, json, |planned| {
            render_plan(&planned.answer, args.expand, None, &picked, &planned.offers)
        })?;
    }
    let plan = planned.answer.plan;
    // the text has said why there is nothing to do; `--json` says it as the
    // one round's document
    if args.plan || (plan.actions.is_empty() && !json) {
        return Ok(());
    }
    to_the_end(&mut opened, plan, Some(&asked), json).await
}

/// The one document of `acq refresh --apply --to-end`: each apply's own
/// in the order they ran, and how many.
#[derive(Serialize)]
struct Rounds {
    rounds: Vec<Value>,
    total: usize,
}

/// A refresh to its end that met a fault after a round had run: the
/// failure document as any other's, then the rounds.
#[derive(Serialize)]
struct Failed {
    #[serde(flatten)]
    failure: Value,
    #[serde(flatten)]
    ran: At<Rounds>,
}

/// `acq refresh --apply --to-end`: the stored policy's plan applied, then
/// the plan of what that revealed ([`to_the_end`]).
pub async fn refresh_to_end(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    plan_source: Option<&str>,
    json: bool,
) -> Result<()> {
    if plan_source.is_some() {
        bail!(
            "--to-end plans the league again as each apply lands, and a plan file is applied \
             exactly as it is: apply the file without --to-end, or leave the file out"
        );
    }
    let mut opened = cx.account()?.open()?;
    let (realm, league) = opened.account.place(realm, league, &Asks::Policy)?;
    let first = opened.compile(realm, &league, acquisition_store::now(), None)?;
    to_the_end(&mut opened, first, None, json).await
}

/// `first` applied, then each plan that follows it, the stored policy's or
/// where one is given the request `asked`'s, until the verbs' one rule
/// ([`Sent`]) finds nothing left to send, or an apply submits nothing or
/// does not succeed. The exit is the last apply's, and the last alone says
/// what is left. A fault after a round has run is said after it: the
/// text's as any failure's, and `--json`'s one failure document (C11),
/// which holds the rounds too; a fault before any is the failure alone.
async fn to_the_end(
    opened: &mut acquisition_verbs::Opened,
    first: RefreshPlan,
    asked: Option<&Requested>,
    json: bool,
) -> Result<()> {
    say_place(&first, json);
    let (realm, league) = (first.realm, first.league.clone());
    let mut sent = Sent::default();
    let mut rounds = Vec::new();
    let mut next: Result<_, acquisition_verbs::Fault> = Ok(Some(first));
    let mut succeeded = true;
    let fault = loop {
        let plan = match next {
            Ok(Some(plan)) => plan,
            Ok(None) => break None,
            Err(refused) => break Some(refused.into()),
        };
        let of = match asked {
            Some(asked) => ApplyOf::Request(asked, &mut sent),
            None => ApplyOf::Policy(&mut sent),
        };
        match apply_round(opened, &plan, None, of, json).await {
            Ok(applied) => {
                rounds.extend(applied.document);
                succeeded = applied.succeeded;
                next = applied.next;
            }
            Err(fault) => break Some(fault),
        }
    };
    if !json || rounds.is_empty() {
        return match fault {
            Some(fault) => Err(fault),
            None => ended(succeeded),
        };
    }
    let ran = At {
        answer: Rounds {
            total: rounds.len(),
            rounds,
        },
        realm,
        league: Some(league),
    };
    match fault {
        None => println!("{}", serde_json::to_string_pretty(&ran)?),
        Some(fault) => {
            succeeded = false;
            let fault = crate::noting_the_spawn(fault);
            let failed = Failed {
                failure: crate::terminal::error_report(&fault),
                ran,
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::to_value(failed)?)?
            );
        }
    }
    ended(succeeded)
}

/// The document says the place (C235), and the text on stderr.
fn say_place(plan: &RefreshPlan, json: bool) {
    if !json {
        eprintln!("{}", at((), plan).line());
    }
}

fn at<T>(answer: T, plan: &RefreshPlan) -> At<T> {
    At {
        answer,
        realm: plan.realm,
        league: Some(plan.league.clone()),
    }
}

/// An apply's exit, its report already printed.
fn ended(succeeded: bool) -> Result<()> {
    match succeeded {
        true => Ok(()),
        false => Err(crate::terminal::AlreadyReported.into()),
    }
}

/// A plan applied alone and what landed said.
async fn apply_plan(
    opened: &mut acquisition_verbs::Opened,
    plan: &RefreshPlan,
    noted: Option<Said>,
    json: bool,
) -> Result<()> {
    say_place(plan, json);
    let applied = apply_round(opened, plan, noted, ApplyOf::Alone, json).await?;
    match (applied.document, applied.submitted) {
        (None, _) => {}
        (Some(landed), true) => println!("{}", serde_json::to_string_pretty(&landed)?),
        (Some(nothing), false) => println!("{nothing}"),
    }
    ended(applied.succeeded)
}

/// What an apply is one of, which says what follows it.
enum ApplyOf<'a> {
    /// A plan applied alone: nothing.
    Alone,
    /// A refresh of the stored policy to its end, with what it has sent.
    Policy(&'a mut Sent),
    /// A refresh request's command, with what it has sent.
    Request(&'a Requested, &'a mut Sent),
}

/// One apply, over: its text is printed as it goes, and its document,
/// where one was asked, is the caller's to print.
struct Applied {
    document: Option<Value>,
    /// Whether a job was submitted, the plan holding something to send.
    submitted: bool,
    /// False for a job that failed, was cancelled or was skipped.
    succeeded: bool,
    /// The plan a refresh to its end goes on with, or why none could be
    /// made, which takes nothing from what this apply landed.
    next: Result<Option<RefreshPlan>, acquisition_verbs::Fault>,
}

impl Applied {
    /// An apply that submitted nothing, which is no failure.
    fn nothing(document: Option<Value>) -> Applied {
        Applied {
            document,
            submitted: false,
            succeeded: true,
            next: Ok(None),
        }
    }
}

/// A plan applied through the layer (C38, C44, C111) and what landed
/// said: the one road every apply takes, a reviewed file's, the stored
/// policy's compiled now, a selection's, whose compile's `noted` way on
/// stands in its one document, and each of a refresh to its end, `of` a
/// policy or a request: one that another follows leaves what is left for
/// that one to say.
async fn apply_round(
    opened: &mut acquisition_verbs::Opened,
    plan: &RefreshPlan,
    noted: Option<Said>,
    mut of: ApplyOf<'_>,
    json: bool,
) -> Result<Applied> {
    let plan = plan.clone();
    // the request whose command an offer repeats: the one that runs here,
    // whose budget a later round's plan no longer says, or a reviewed
    // plan's own
    let asked = match &of {
        ApplyOf::Request(asked, _) => Some((*asked).clone()),
        ApplyOf::Alone | ApplyOf::Policy(_) => Requested::of(&plan),
    };
    // what this plan's own budget left out
    let cut = plan.budget.map(|b| b.left_out);
    // every printed next step names the account this apply runs as
    let account = opened.account.selector().clone();
    // what the apply offers next, after what its compile noted
    let onward = |spent: &[Spent], remaining: Option<u64>, changed: bool| {
        let mut ways: Vec<Said> = noted.iter().cloned().collect();
        ways.extend(match &asked {
            Some(asked) => onward::requested(asked, remaining.unwrap_or(0), spent, &account),
            None => onward::applied(&plan, spent, remaining, &account),
        });
        if changed {
            ways.push(onward::landed_events(&account));
        }
        Offers::of(ways, &Terminal::writing())
    };
    let mut slot = None;
    let applied = match &mut of {
        ApplyOf::Policy(sent) | ApplyOf::Request(_, sent) => {
            opened.apply_next(&plan, &mut slot, sent).await
        }
        ApplyOf::Alone => opened.apply(&plan, &mut slot).await,
    };
    if let Some(client) = &slot {
        crate::note_spawn(client);
    }
    let submitted = match applied? {
        Apply::Submitted(submitted) => submitted,
        // a strict subset of zero actions is satisfied by doing nothing: a
        // plan can be empty for reasons besides freshness, which its own
        // skipped and unknown reporting says
        nothing => {
            let (spent, remaining) = match &nothing {
                Apply::Spent {
                    spent,
                    remaining_requests,
                    ..
                } if asked.is_none() => (spent.as_slice(), *remaining_requests),
                Apply::Spent { spent, .. } => (spent.as_slice(), cut),
                _ => (&[][..], None),
            };
            let offers = onward(spent, remaining, false);
            if json {
                let nothing = Offered {
                    answer: nothing,
                    offers,
                    next: None,
                };
                let document = serde_json::to_value(at(nothing, &plan))?;
                return Ok(Applied::nothing(Some(document)));
            }
            let said = acquisition_verbs::words::unsubmitted_said(
                &nothing,
                &plan,
                acquisition_store::now(),
                &wait_hint(&offers),
                offers.line(|way| matches!(way, Way::RefreshPlan { .. })),
            );
            println!("{}", said.unwrap_or_default());
            // it sent nothing, so it spent no budget, whatever it leaves
            if asked.is_some()
                && let Some(line) = request_left_said(remaining, None, &offers)
            {
                println!("{line}");
            }
            return Ok(Applied::nothing(None));
        }
    };
    let Some(mut client) = slot else {
        bail!("the apply was submitted on no connection this command holds");
    };
    if !json {
        println!(
            "{}",
            acquisition_verbs::words::applying_line(
                &submitted,
                &plan,
                acquisition_store::now(),
                &wait_hint(&onward(&submitted.spent, None, false))
            )
        );
    }
    let sending = submitted.requests as u64;
    let mut progress = crate::jobs_cmd::Progressor::new();
    let mut report = |p: &acquisition_verbs::Progress| progress.report(p);
    let mut landed = opened
        .landed(
            &mut client,
            &plan,
            submitted,
            (!json).then_some(&mut report as &mut (dyn FnMut(&acquisition_verbs::Progress) + Send)),
            Some("jobs"),
        )
        .await?
        // C165 and C143: a failure's way on as this terminal's commands
        .offered(&crate::terminal::Terminal::writing());
    let succeeded = matches!(landed.result.outcome, Outcome::Success { .. });
    // what a request's reviewed plan left out: it counts nothing itself
    let mut left = None;
    // the request's budget, where all of it was sent
    let mut spent_budget = None;
    // a plan that cannot be made is said after what this apply landed
    let next = match of {
        _ if !succeeded => Ok(None),
        ApplyOf::Alone => {
            if let Some(asked) = &asked {
                left = cut;
                spent_budget = asked.max_requests.filter(|n| n.get() == sending);
            }
            Ok(None)
        }
        ApplyOf::Policy(sent) => opened.plan_after(&plan, sent),
        ApplyOf::Request(asked, sent) => match opened.round_requested(asked, sent) {
            Ok(After::Next(plan)) => Ok(Some(plan)),
            Ok(After::Spent(rest)) => {
                landed.remaining_requests = Some(rest.logical_requests);
                spent_budget = asked.max_requests;
                Ok(None)
            }
            Ok(After::Done(_)) => {
                landed.remaining_requests = Some(0);
                Ok(None)
            }
            Err(fault) => Err(fault),
        },
    };
    let remaining = match next {
        Ok(None) if succeeded => landed.remaining_requests.or(left),
        _ => None,
    };
    let offers = onward(
        &landed.spent,
        remaining,
        landed.store_changes.items_changed(),
    );
    if json {
        let document = serde_json::to_value(at(landed.followed(&offers), &plan))?;
        return Ok(Applied {
            document: Some(document),
            submitted: true,
            succeeded,
            next,
        });
    }
    // The job's report on the stream `acq result` prints it on: stdout
    // for a success, stderr for a failure or a cancel, which left nothing
    // on stdout to use; a failure's way on after it, as `acq
    // result` says it. What the store took is stdout either way.
    let mut report = crate::jobs_cmd::report(&landed.result);
    report.push_str(&crate::jobs_cmd::way_on_line(&landed.result));
    let changes = changes_line(
        &landed.store_changes,
        offers.line(|way| matches!(way, Way::Events { .. })),
    );
    if succeeded {
        print!("{report}");
    } else {
        // an apply sends, so the stored facts never make it moot (C231):
        // a skip's end is reported as a cancellation's is, as no success
        eprint!("{report}");
    }
    println!("{changes}");
    // the last line (C53: the next action) carries the account the apply
    // ran as, the plan's place and its budget (C42), so it plans the
    // league just applied as printed
    let command = offers.line(|way| matches!(way, Way::RefreshPlan { .. }));
    let line = match &asked {
        Some(_) => request_left_said(remaining, spent_budget, &offers),
        None => acquisition_verbs::words::remaining_said(remaining, &plan, command),
    };
    if let Some(line) = line {
        println!("{line}");
    }
    if matches!(landed.result.outcome, Outcome::Failure { .. })
        && let Some(log) = crate::daemon_cmd::daemon_log_path(&mut client).await
    {
        eprintln!("{}", acquisition_verbs::words::daemon_log_line(&log));
    }
    Ok(Applied {
        document: None,
        submitted: true,
        succeeded,
        next,
    })
}

/// What a request's budget left, `left` of its requests, `spent` that
/// budget where all of it was sent, and the same command again; none where
/// it left nothing.
fn request_left_said(
    left: Option<u64>,
    spent: Option<std::num::NonZeroU64>,
    offers: &Offers,
) -> Option<String> {
    let command = offers.line(|way| matches!(way, Way::Refresh { .. }));
    acquisition_verbs::words::request_left_said(left?, spent, command)
}

/// The CLI's way to wait for the job holding a spent request, after the
/// shared phrase names it (C111): the `acq result` of that job with `--wait`.
fn wait_hint(offers: &Offers) -> String {
    match offers.line(|way| matches!(way, Way::Result { .. })) {
        Some(result) => format!(" (`{result}`)"),
        None => String::new(),
    }
}

/// The CLI's own check of a reviewed envelope, read or applied, before
/// the layer's staleness gate (C44): a `--realm` or `--league` naming
/// another place than its own is caller confusion, refused before any
/// spend.
fn check_flags(
    plan: &RefreshPlan,
    realm_flag: Option<Realm>,
    league_flag: Option<&str>,
) -> Result<()> {
    if let Some(realm) = realm_flag
        && realm != plan.realm
    {
        bail!(
            "--realm {realm} conflicts with the plan's realm {}",
            plan.realm
        );
    }
    if let Some(league) = league_flag
        && league != plan.league
    {
        bail!(
            "--league {league} conflicts with the plan's league {:?}",
            plan.league
        );
    }
    Ok(())
}

// ---- rendering --------------------------------------------------------------

/// Two-column lines padded to the widest left column (capped), so reasons
/// line up under each other without truncating a name.
fn columns(rows: &[(usize, String, String)]) -> String {
    let width = rows
        .iter()
        .map(|(indent, left, _)| indent + left.chars().count())
        .max()
        .unwrap_or(0)
        .min(72);
    let mut out = String::new();
    for (indent, left, right) in rows {
        let pad = " ".repeat(*indent);
        if right.is_empty() {
            out.push_str(&format!("{pad}{left}\n"));
        } else {
            let used = indent + left.chars().count();
            let gap = " ".repeat(width.saturating_sub(used) + 2);
            out.push_str(&format!("{pad}{left}{gap}{right}\n"));
        }
    }
    out
}

/// What authorizes the plan (C44): the stored policy at a
/// revision, the selection itself, or the request, in words.
fn authority(plan: &RefreshPlan) -> String {
    if let Some(request) = &plan.basis.request {
        return request_said(request);
    }
    match (&plan.basis.policy_revision, &plan.basis.selection) {
        (Some(revision), _) => format!("policy {revision}"),
        (None, Some(selection)) if selection.deep => {
            "a selection, with its map and unique tabs' pages".to_string()
        }
        _ => "a selection".to_string(),
    }
}

/// Under a deep selection, the map and unique tabs with no page to fetch
/// on record. The plan cannot tell a tab never fetched from one fetched
/// that has none, so the line says only what is true of both. It never
/// says to apply and select again, which looped over a tab with none. Nor
/// is it said of a plan whose budget left anything out (C42): a page on
/// record the budget cut would read as none.
///
/// A request's lines are its own ([`request_awaiting`]).
fn pages_awaiting(plan: &RefreshPlan) -> String {
    if let Some(request) = &plan.basis.request {
        return request_awaiting(plan, request);
    }
    let mut out = String::new();
    // C76: the selection's listing is refreshed beside its fetches, and a
    // tab or character it newly lists takes the next plan
    if plan.actions.iter().any(|a| {
        matches!(
            a,
            RefreshAction::ListStashes {
                reason: ListingReason::Selected,
                ..
            } | RefreshAction::ListCharacters {
                reason: ListingReason::Selected,
                ..
            }
        )
    }) {
        out.push_str("the listing is fetched beside the selection: what it newly lists takes the next plan\n");
    }
    if !plan.basis.selection.as_ref().is_some_and(|s| s.deep)
        || plan.budget.is_some_and(|b| b.left_out > 0)
    {
        return out;
    }
    for action in &plan.actions {
        if let RefreshAction::FetchTab {
            id, name, tab_type, ..
        } = action
            && holds_pages(tab_type)
            && !plan
                .actions
                .iter()
                .any(|a| matches!(a, RefreshAction::FetchSubstash { parent, .. } if parent == id))
        {
            out.push_str(&format!(
                "pages of {}: none to fetch on record — its fetch lists any it has, and one that lists none means it has none\n",
                label(name)
            ));
        }
    }
    out
}

/// What a request's plan cannot hold yet, which its command goes on to and
/// one plan applied alone does not: what the listing it fetches newly
/// lists, where a filter chooses, and the pages of the map and unique tabs
/// it fetches with none on record, counted, since a filter may choose a
/// hundred. Nothing under a budget that left anything out: no round
/// follows, and a page on record the budget cut would read as none.
fn request_awaiting(plan: &RefreshPlan, request: &RefreshRequest) -> String {
    let filters = |action: &RefreshAction| match action {
        RefreshAction::ListStashes { .. } => {
            matches!(request.tabs(), Some(Chosen::Filter(_)))
        }
        RefreshAction::ListCharacters { .. } => {
            matches!(request.characters(), Some(Chosen::Filter(_)))
        }
        _ => false,
    };
    let mut out = String::new();
    if plan.budget.is_some_and(|b| b.left_out > 0) {
        return out;
    }
    if plan.actions.iter().any(filters) {
        out.push_str(
            "the listing is fetched first: the command goes on to what it newly lists and the \
             request selects, and this plan applied alone does not\n",
        );
    }
    if !request.pages() {
        return out;
    }
    let paged: BTreeSet<&str> = plan
        .actions
        .iter()
        .filter_map(|action| match action {
            RefreshAction::FetchSubstash { parent, .. } => Some(parent.as_str()),
            _ => None,
        })
        .collect();
    let unpaged = plan
        .actions
        .iter()
        .filter(|action| {
            matches!(action, RefreshAction::FetchTab { id, tab_type, .. }
                if holds_pages(tab_type) && !paged.contains(id.as_str()))
        })
        .count();
    if unpaged > 0 {
        out.push_str(&format!(
            "pages of {}: none to fetch on record; a tab's fetch lists any it has, and the \
             command goes on to them\n",
            plural(unpaged, "map or unique tab", "map and unique tabs")
        ));
    }
    out
}

/// A request's plan of its whole selection: how old it is, and the pages
/// left out of it. Nothing for any other plan.
fn selection_lines(plan: &RefreshPlan, expand: bool) -> String {
    let head = head_said(plan).map(|line| format!("{line}\n"));
    head.unwrap_or_default() + &pages_left_out_said(plan, expand, Some("--pages"))
}

/// The audit header keeps every basis handle. The decision view keeps only
/// context that can change whether the reader applies the plan.
fn render_header(plan: &RefreshPlan, now: i64, audit: bool) -> String {
    let account = plan.account_name.as_deref().unwrap_or(&plan.account_uuid);
    let mut out = format!(
        "{} {}{} on {} as {account} — {}\n",
        if audit { "refresh plan:" } else { "refresh" },
        acquisition_verbs::words::realm_prefix(plan.realm),
        plan.league,
        plan.provider,
        match plan.basis.policy_revision {
            Some(revision) if audit => format!("policy revision {revision}"),
            _ => authority(plan),
        },
    );
    if !audit {
        // the plan's age is the facts line's, beside the listings' it
        // measures from it
        out.push_str(&facts_line(plan, now));
        out.push_str(&selection_lines(plan, audit));
        out.push('\n');
        return out;
    }
    // each listing's age before the plan and the plan's own at `now`, as
    // the facts line says them (C53)
    let spans = PlanSpans::of(plan, now);
    let stash = match (&plan.basis.stash_listing, spans.stash_listing) {
        (Some(l), Some(age)) => format!(
            "stash listed {} before the plan (response {})",
            dur(age),
            l.response_id
        ),
        _ => "stashes never listed".into(),
    };
    let characters = match (&plan.basis.character_listing, spans.character_listing) {
        (Some(l), Some(age)) => format!(
            "characters listed {} before the plan (response {})",
            dur(age),
            l.response_id
        ),
        _ => "characters never listed".into(),
    };
    out.push_str(&format!(
        "basis: {stash}, {characters}; plan made {}\n",
        acquisition_store::age::span_ago(spans.plan)
    ));
    out.push_str(&selection_lines(plan, audit));
    out.push('\n');
    out
}

/// The verdict line over the actions: the counts, the wire range, and the
/// prerequisites the envelope names (verbatim — they are the plan's).
fn render_verdict(plan: &RefreshPlan) -> String {
    let prerequisites = match plan.wire_sends.prerequisites.as_slice() {
        [] => String::new(),
        [one] => format!(" (plus {one})"),
        [rest @ .., last] => format!(" (plus {}, and {last})", rest.join(", ")),
    };
    format!(
        "{}, {}..{} wire sends{prerequisites}:\n",
        requests(plan.logical_requests),
        plan.wire_sends.min,
        plan.wire_sends.max,
    )
}

fn render_wire(plan: &RefreshPlan) -> String {
    let range = if plan.wire_sends.min == plan.wire_sends.max {
        plan.wire_sends.min.to_string()
    } else {
        format!("{}–{}", plan.wire_sends.min, plan.wire_sends.max)
    };
    let extras = if plan.wire_sends.prerequisites.is_empty() {
        ""
    } else {
        "; plus first-contact HEADs and token refresh if needed"
    };
    format!("wire: {range} sends{extras}\n")
}

/// The full text of `acq refresh --plan`: header, verdict, the grouped (or
/// expanded) actions, the skips, what the compile observed beside the
/// plan, and what to type next, its plan read from `source` where a file
/// is named.
fn render_plan(
    planned: &Planned,
    expand: bool,
    source: Option<&str>,
    account: &PlanAccount,
    offers: &Offers,
) -> String {
    let plan = &planned.plan;
    // the answer's time: the instant the plan's ages were said at, one
    // read for the compile, its quote and its words
    let now = planned.ages.at.unwrap_or_else(acquisition_store::now);
    let mut out = if plan.actions.is_empty() && !expand {
        render_nothing_to_do(plan, now, true)
    } else {
        render_header(plan, now, expand)
    };
    if plan.actions.is_empty() && expand {
        out.push_str(&render_nothing_to_do(plan, now, false));
    }
    // a request's plan with nothing to send says all the same what was
    // asked, which a header says of any other
    if let Some(request) = plan.basis.request.as_ref()
        && plan.actions.is_empty()
        && !expand
    {
        out.push_str(&format!("request: {}\n", request_said(request)));
        out.push_str(&selection_lines(plan, expand));
    }
    if !plan.actions.is_empty() {
        out.push_str(&pages_awaiting(plan));
        if expand {
            out.push_str(&render_verdict(plan));
            for action in &plan.actions {
                out.push_str(&format!("  {}\n", describe_action(action)));
            }
        } else {
            let common_reason = common_action_reason(&plan.actions);
            out.push_str(&format!("{}:\n", requests(plan.logical_requests)));
            out.push_str(&render_grouped_actions(
                &plan.actions,
                common_reason.is_some(),
            ));
            if let Some(reason) = common_reason {
                out.push_str(&format!("reason: {reason}\n"));
            }
        }
        out.push_str(&budget_line(plan));
        out.push_str(&render_skips(plan, expand, Some("--json")));
    }
    let named = account.selector().map(|a| &**a);
    out.push_str(&render_observed(planned, now, expand, named, offers));
    if plan.actions.is_empty() {
        return out;
    }
    if !expand {
        out.push_str(&render_wire(plan));
    }
    // a selection compiled here is applied by the command that compiled
    // it: no command to name but a reviewed file's. Where the index
    // establishes no words for the plan's account, no apply is printed,
    // and the line says why
    let accounts = offers
        .line(|way| matches!(way, Way::Accounts))
        .map(|line| format!("; `{line}` lists them"))
        .unwrap_or_default();
    match account {
        PlanAccount::Picked(_) => {}
        PlanAccount::Unpicked => {
            out.push_str(&format!(
                "next: no name or id picks the plan's account alone among the accounts known, so \
                 no apply is printed{accounts}\n"
            ));
            return out;
        }
        PlanAccount::Unknown => {
            out.push_str(&format!(
                "next: the plan's account is not among the accounts known here, so no apply is \
                 printed{accounts}\n"
            ));
            return out;
        }
    }
    let applies = |way: &Way| matches!(way, Way::RefreshApply { .. } | Way::Refresh { .. });
    if let Some(apply) = offers.line(applies) {
        out.push_str(&format!("next: {apply}\n"));
    } else if source == Some("-") {
        out.push_str(
            "next: the plan came on standard input, which is spent: `acq refresh --apply=FILE` \
             applies one kept in a file\n",
        );
    }
    out
}

/// What a compile observed beside its plan, said on every path a plan's
/// text takes, with work or without, freshly compiled or read back from a
/// saved document: the compile's notes, the tabs outside the policy, and
/// the quote or why there is none. The one place each is said, so no path
/// says the plan and leaves out what its JSON carries beside it.
fn render_observed(
    planned: &Planned,
    now: i64,
    expand: bool,
    account: Option<&str>,
    offers: &Offers,
) -> String {
    let plan = &planned.plan;
    let mut out = plan_note_lines(plan, &planned.notes, now, offers);
    out.push_str(&uncovered_line(planned.uncovered_tabs.as_ref(), account));
    let quote = match (&plan.quote, &planned.quote_note) {
        (Some(quote), _) if expand => render_quote(quote, now),
        (Some(quote), _) => render_decision_quote(quote, now),
        // The note's own sentence is self-describing ("no quote: …",
        // "daemon quote rejected: …"), so no prefix here.
        (None, Some(note)) if expand => format!("{note}\n"),
        (None, Some(note)) => render_decision_quote_note(note),
        (None, None) => String::new(),
    };
    if !plan.actions.is_empty() || !quote.is_empty() {
        out.push('\n');
    }
    out + &quote
}

/// C42: what a plan compiled under a budget kept and what it left out,
/// the kept being the likeliest changed; nothing for a plan given none.
fn budget_line(plan: &RefreshPlan) -> String {
    match plan.budget {
        None => String::new(),
        Some(b) if b.left_out == 0 => format!(
            "budget: up to {}; nothing left out\n",
            requests(b.max_requests.get())
        ),
        Some(b) => format!(
            "budget: the first {} kept, likeliest changed first; {} more left out\n",
            requests(plan.logical_requests),
            b.left_out
        ),
    }
}

/// The league's tabs the policy's entry does not cover, against all
/// of them, and the command that names them; nothing where every tab is
/// covered, or where the plan carries no count (a selection plan, a bare
/// envelope read from a file).
fn uncovered_line(uncovered: Option<&UncoveredTabs>, account: Option<&str>) -> String {
    match uncovered {
        Some(u) if u.count > 0 => format!(
            "outside the policy: {} of {}{}\n",
            u.count,
            plural(u.of, "tab", "tabs"),
            account
                .map(|a| format!(
                    " (`acq policy set {}` names them)",
                    crate::price_cmd::write_flags(a)
                ))
                .unwrap_or_default()
        ),
        _ => String::new(),
    }
}

/// One fetch in a group, for the grouped renderer.
struct Entity<'a> {
    id: &'a str,
    /// The decision-view handle and name. Types stay in the audit view.
    label: String,
    reason: &'a FetchReason,
}

/// Actions grouped by kind and parent, counted by reason (C53): listings stay single lines; fetches of the same kind form a
/// group, listed one per line up to [`LIST_UP_TO`] and counted beyond,
/// substashes broken down by parent. Each kind is counted across the whole
/// plan, so the view reads the same however the plan's order (C42)
/// interleaves tabs and characters: the listings in the plan's order, then
/// the tabs, their substashes and the characters, each one group.
fn render_grouped_actions(actions: &[RefreshAction], suppress_reasons: bool) -> String {
    let mut rows = Vec::new();
    let mut tabs = Vec::new();
    let mut substashes = Vec::new();
    let mut characters = Vec::new();
    // each parent and how many of its substashes are fetched
    let mut under: Vec<(&str, usize)> = Vec::new();
    let listing = |what: &str, reason| {
        let why = match suppress_reasons {
            true => String::new(),
            false => listing_why(reason),
        };
        (2, what.to_string(), why)
    };
    for action in actions {
        match action {
            RefreshAction::ListStashes { reason, .. } => rows.push(listing("list stashes", reason)),
            RefreshAction::ListCharacters { reason, .. } => {
                rows.push(listing("list characters", reason))
            }
            RefreshAction::FetchTab {
                id, name, reason, ..
            } => tabs.push(Entity {
                id,
                label: format!("{id}  {}", compact_label(name)),
                reason,
            }),
            RefreshAction::FetchSubstash {
                parent,
                id,
                name,
                reason,
                ..
            } => {
                match under.iter_mut().find(|(p, _)| p == parent) {
                    Some((_, k)) => *k += 1,
                    None => under.push((parent, 1)),
                }
                substashes.push(Entity {
                    id,
                    label: format!("{parent}/{id}  {}", compact_label(name)),
                    reason,
                });
            }
            RefreshAction::FetchCharacter {
                id, name, reason, ..
            } => characters.push(Entity {
                id,
                label: format!("{id}  {}", compact_label(name)),
                reason,
            }),
        }
    }
    emit_group(
        &mut rows,
        &tabs,
        plural(tabs.len(), "tab", "tabs"),
        &under,
        suppress_reasons,
    );
    let named_above = under.iter().all(|(p, _)| tabs.iter().any(|t| t.id == *p));
    let parents = match named_above {
        true => format!("{} tabs", under.len()),
        false => plural(under.len(), "tab", "tabs"),
    };
    let what = plural(substashes.len(), "substash", "substashes");
    emit_group(
        &mut rows,
        &substashes,
        format!("{what} under {parents}"),
        &[],
        suppress_reasons,
    );
    // Counted substashes: which parents, how many each — the two facts a
    // reviewer wants before spending sixty-four requests, said here where
    // the tabs above do not name every parent.
    if substashes.len() > LIST_UP_TO && !named_above {
        let mut parts: Vec<String> = under
            .iter()
            .map(|(p, k)| format!("{k} under {p}"))
            .collect();
        if parts.len() <= 2 {
            parts = vec![parts.join(", ")];
        }
        rows.extend(parts.into_iter().map(|part| (4, part, String::new())));
    }
    emit_group(
        &mut rows,
        &characters,
        plural(characters.len(), "character", "characters"),
        &[],
        suppress_reasons,
    );
    columns(&rows)
}

/// One group, nothing where it is empty: its count line with the breakdown
/// by reason, then every entity where they are few, each with how many
/// substashes `under` counts below it.
fn emit_group(
    rows: &mut Vec<(usize, String, String)>,
    entities: &[Entity],
    what: String,
    under: &[(&str, usize)],
    suppress_reasons: bool,
) {
    if entities.is_empty() {
        return;
    }
    let why = |text: String| match suppress_reasons {
        true => String::new(),
        false => text,
    };
    rows.push((
        2,
        format!("fetch {what}"),
        why(reason_breakdown(entities.iter().map(|e| e.reason))),
    ));
    if entities.len() > LIST_UP_TO {
        return;
    }
    for e in entities {
        let mut right = why(fetch_why(e.reason));
        if let Some((_, k)) = under.iter().find(|(id, _)| *id == e.id) {
            right.push_str(&format!(
                "  +{} below",
                plural(*k, "substash", "substashes")
            ));
        }
        rows.push((4, e.label.clone(), right));
    }
}

/// A reason every action may share, as the decision view says it.
#[derive(PartialEq)]
enum Shared {
    /// By its age as rendered: this view speaks in those buckets.
    Stale(String),
    NeverListed,
    NeverFetched,
}

/// What an action reads and the reason another could share with it.
fn shared_reason(action: &RefreshAction) -> Option<(&'static str, Shared)> {
    let listed = |reason: &ListingReason| match reason {
        ListingReason::Stale { age_seconds } => Some(Shared::Stale(dur(*age_seconds))),
        ListingReason::NeverListed => Some(Shared::NeverListed),
        ListingReason::Selected => None,
    };
    let fetched = |reason: &FetchReason| match reason {
        FetchReason::Stale { age_seconds } => Some(Shared::Stale(dur(*age_seconds))),
        FetchReason::NeverFetched => Some(Shared::NeverFetched),
        _ => None,
    };
    Some(match action {
        RefreshAction::ListStashes { reason, .. } => ("stash", listed(reason)?),
        RefreshAction::ListCharacters { reason, .. } => ("characters", listed(reason)?),
        RefreshAction::FetchTab { reason, .. } => ("tabs", fetched(reason)?),
        RefreshAction::FetchSubstash { reason, .. } => ("substashes", fetched(reason)?),
        RefreshAction::FetchCharacter { reason, .. } => ("characters", fetched(reason)?),
    })
}

/// A reason shared by every action belongs once below the action block, not
/// once on every group and entity.
fn common_action_reason(actions: &[RefreshAction]) -> Option<String> {
    let shared: Vec<_> = actions.iter().map(shared_reason).collect::<Option<_>>()?;
    let (_, first) = shared.first()?;
    if shared.iter().any(|(_, reason)| reason != first) {
        return None;
    }
    let kinds: Vec<&str> = ["stash", "tabs", "substashes", "characters"]
        .into_iter()
        .filter(|kind| shared.iter().any(|(k, _)| k == kind))
        .collect();
    let subjects = match kinds.as_slice() {
        [one, two, three] => format!("{one}, {two}, and {three}"),
        kinds => kinds.join(" and "),
    };
    Some(match first {
        Shared::Stale(age) => format!("all facts are {age} old"),
        Shared::NeverListed => format!("{subjects} never listed"),
        Shared::NeverFetched => format!("selected {subjects} never fetched"),
    })
}

/// `5 stale (13h)`, `64 stale (13h–14h)`, `41 never fetched`, `3 stale
/// (2d), 2 listing disagrees` — kinds in order of first appearance.
fn reason_breakdown<'a>(reasons: impl Iterator<Item = &'a FetchReason>) -> String {
    // (label, count, min age, max age)
    let mut kinds: Vec<(&'static str, usize, i64, i64)> = Vec::new();
    for r in reasons {
        let (label, age) = match r {
            FetchReason::NeverFetched => ("never fetched", None),
            FetchReason::Selected => ("selected", None),
            FetchReason::Stale { age_seconds } => ("stale", Some(*age_seconds)),
            FetchReason::ListedCountDisagrees { .. } => ("listing disagrees", None),
            FetchReason::ListedExperienceDisagrees { .. } => ("played since listed", None),
            FetchReason::ListedLeagueDisagrees { .. } => ("league changed", None),
        };
        match kinds.iter_mut().find(|(l, ..)| *l == label) {
            Some((_, n, lo, hi)) => {
                *n += 1;
                if let Some(a) = age {
                    *lo = (*lo).min(a);
                    *hi = (*hi).max(a);
                }
            }
            None => kinds.push((label, 1, age.unwrap_or(0), age.unwrap_or(0))),
        }
    }
    kinds
        .iter()
        .map(|(label, n, lo, hi)| {
            if *label == "stale" {
                let (lo, hi) = (dur(*lo), dur(*hi));
                if lo == hi {
                    format!("{n} stale ({lo})")
                } else {
                    format!("{n} stale ({lo}–{hi})")
                }
            } else {
                format!("{n} {label}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn listing_why(reason: &ListingReason) -> String {
    match reason {
        ListingReason::NeverListed => "never listed".into(),
        ListingReason::Stale { age_seconds } => stale(*age_seconds),
        ListingReason::Selected => "the selection is read from it".into(),
    }
}

/// The expanded form: one line per action, the verb first.
fn describe_action(action: &RefreshAction) -> String {
    match action {
        RefreshAction::ListStashes { league, reason, .. } => {
            format!("list stashes {league:<30} {}", listing_why(reason))
        }
        RefreshAction::FetchTab {
            id,
            name,
            tab_type,
            reason,
            ..
        } => format!(
            "fetch tab {:<34} {}",
            format!("{id} {} ({tab_type})", label(name)),
            fetch_why(reason)
        ),
        RefreshAction::FetchSubstash {
            parent,
            id,
            name,
            tab_type,
            reason,
            ..
        } => format!(
            "fetch substash {:<29} {}",
            format!("{parent}/{id} {} ({tab_type})", label(name)),
            fetch_why(reason)
        ),
        RefreshAction::ListCharacters { realm, reason } => format!(
            "list characters {:<27} {}",
            format!("({realm}, realm-wide)"),
            listing_why(reason)
        ),
        // The full id: matching is exact, and a prefix cannot be pasted
        // into a policy (C55).
        RefreshAction::FetchCharacter {
            id, name, reason, ..
        } => format!(
            "fetch character {:<28} {}",
            format!("{id} {}", label(name)),
            fetch_why(reason)
        ),
    }
}

fn label(name: &str) -> String {
    if name.is_empty() {
        "(unnamed)".into()
    } else {
        format!("{name:?}")
    }
}

fn compact_label(name: &str) -> &str {
    if name.is_empty() { "(unnamed)" } else { name }
}

fn stale(age_seconds: i64) -> String {
    format!("stale for {}", dur(age_seconds))
}

fn fetch_why(reason: &FetchReason) -> String {
    match reason {
        FetchReason::NeverFetched => "never fetched".into(),
        FetchReason::Selected => "selected".into(),
        FetchReason::Stale { age_seconds } => stale(*age_seconds),
        FetchReason::ListedCountDisagrees { listed, held } => {
            format!("listing says {listed} item(s), store holds {held}")
        }
        FetchReason::ListedExperienceDisagrees { listed, held } => {
            format!("listing says experience {listed}, last fetch had {held} — played since")
        }
        FetchReason::ListedLeagueDisagrees { listed, held } => {
            format!("listing says league {listed}, last fetch said {held}")
        }
    }
}

/// The decision view's quote line: the cause, read from the note's
/// variant, in this view's words.
fn render_decision_quote_note(note: &QuoteNote) -> String {
    let cause = match note {
        QuoteNote::NoDaemon => "no daemon running".to_string(),
        QuoteNote::Timeout(limit) => format!("the daemon did not answer within {limit:?}"),
        QuoteNote::Rejected(e) => format!("daemon quote rejected: {e}"),
        QuoteNote::Other(why) => why.clone(),
        // a saved document's note, as its compile said it
        QuoteNote::Recorded(said) => return format!("quote, when compiled: {said}\n"),
    };
    format!("quote: unavailable — {cause}\n")
}

fn quote_scope_unlearned(scope: &QuoteScope) -> bool {
    scope
        .notes
        .iter()
        .any(|note| note.contains("not yet learned"))
}

/// The decision view reports only what the quote changes for this apply.
/// Rate windows, observations, exclusions and complete notes remain in the
/// audit view.
fn render_decision_quote(quote: &Quote, now: i64) -> String {
    if let Some(cause) = &quote.halted {
        return format!("quote: HALTED — {cause}\n");
    }
    if !quote.scopes.is_empty() && quote.scopes.iter().all(quote_scope_unlearned) {
        return format!(
            "quote: ETA unavailable until {} rate-limit {} learned\n",
            quote.scopes.len(),
            if quote.scopes.len() == 1 {
                "policy is"
            } else {
                "policies are"
            }
        );
    }
    if quote.scopes.is_empty() {
        return "quote: no rate-limited work\n".into();
    }

    let labels: Vec<&str> = quote
        .scopes
        .iter()
        .map(|scope| scope.key.split('@').next().unwrap_or(&scope.key))
        .collect();
    let width = widest(0, &labels);
    let mut out = format!(
        "quote ({}):\n",
        acquisition_store::age::ago(now, Some(quote.observed_at))
    );
    for (scope, label) in quote.scopes.iter().zip(labels) {
        let eta = match scope.eta_seconds {
            Some(0) => "ready".into(),
            Some(seconds) => format!("~{seconds}s"),
            None if quote_scope_unlearned(scope) => "ETA unavailable (unlearned)".into(),
            None => "ETA unavailable".into(),
        };
        let queued = if scope.queued_ahead == 0 {
            String::new()
        } else {
            format!(", {} queued", scope.queued_ahead)
        };
        out.push_str(&format!(
            "  {label:<width$}  {}{queued} — {eta}\n",
            requests(scope.requests)
        ));
    }
    out
}

/// The quote: one line per scope, the windows when the policy is known,
/// and what it does not cover, in the daemon's own phrases, notes included.
fn render_quote(quote: &Quote, now: i64) -> String {
    let mut out = format!(
        "quote (the running daemon's estimate, observed {}):\n",
        acquisition_store::age::ago(now, Some(quote.observed_at))
    );
    if let Some(cause) = &quote.halted {
        // The halt is the ceiling's, which ends with the daemon's
        // lifetime (C25): nothing sends until the next daemon.
        out.push_str(&format!(
            "  HALTED: {cause} — nothing sends until the next daemon, so every \
             estimate below is a floor\n"
        ));
    }
    let width = widest(0, quote.scopes.iter().map(|s| &s.key));
    for scope in &quote.scopes {
        out.push_str(&render_scope(scope, width));
    }
    for line in &quote.not_covered {
        out.push_str(&format!("  not covered: {line}\n"));
    }
    out
}

fn render_scope(scope: &QuoteScope, width: usize) -> String {
    let eta = match scope.eta_seconds {
        Some(0) => "ready now".into(),
        Some(s) => format!("last could dispatch in ~{s}s"),
        None if quote_scope_unlearned(scope) => "no ETA until its policy is learned".into(),
        None => "no ETA".into(),
    };
    let count = format!("{},", requests(scope.requests));
    let mut out = format!(
        "  {:<width$}  {count:<12} {} queued ahead — {eta}\n",
        scope.key, scope.queued_ahead,
    );
    for rule in &scope.rules {
        for window in &rule.windows {
            let observed = scope
                .observed_seconds_ago
                .map(|s| format!(", seen {s}s ago"))
                .unwrap_or_default();
            let restricted = if window.restricted_secs > 0 {
                format!(", RESTRICTED {}s", window.restricted_secs)
            } else {
                String::new()
            };
            out.push_str(&format!(
                "      {} {}/{} hits per {}s{observed}{restricted}\n",
                rule.name, window.hits, window.max_hits, window.period_secs
            ));
        }
    }
    for note in &scope.notes {
        out.push_str(&format!("      note: {note}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plan's text as `refresh --plan` prints it, its offers made as
    /// that verb makes them.
    #[allow(clippy::too_many_arguments)]
    fn render_plan(
        plan: &RefreshPlan,
        quote_note: Option<&QuoteNote>,
        notes: &PlanNotes,
        now: i64,
        expand: bool,
        source: Option<&str>,
        account: &PlanAccount,
        uncovered: Option<&UncoveredTabs>,
    ) -> String {
        let from = source.map_or(PlanFrom::Compiled, PlanFrom::File);
        let ways = onward::planned(plan, notes, account.selector(), from);
        let offers = Offers::of(ways, &Terminal::writing());
        let planned = Planned {
            plan: plan.clone(),
            ages: PlanAges {
                at: Some(now),
                ..PlanAges::default()
            },
            quote_note: quote_note.cloned(),
            notes: notes.clone(),
            uncovered_tabs: uncovered.copied(),
        };
        super::render_plan(&planned, expand, source, account, &offers)
    }
    use acquisition_plan::SkipReason;
    use acquisition_store::{
        AnnotationRow, ListingBasis, RefreshSnapshot, SYNC_POLICY_KEY, SYNC_POLICY_KIND,
        SYNC_POLICY_SCOPE, TabSnapshot,
    };
    use acquisition_verbs::refresh::PlanAges;

    fn example() -> Value {
        serde_json::from_str(acquisition_verbs::frontend::POLICY_EXAMPLE).unwrap()
    }

    /// A plan with no store behind it, compiled through the layer.
    fn tiny_plan() -> RefreshPlan {
        acquisition_verbs::refresh::compile(
            "mock",
            &tiny_snapshot(),
            "Alice#1234",
            &Selector::typed("Alice#1234"),
            2_000,
            None,
        )
        .unwrap()
    }

    /// The facts [`tiny_plan`] compiles from: a policy and nothing else.
    fn tiny_snapshot() -> RefreshSnapshot {
        RefreshSnapshot {
            account_uuid: "u-cli".into(),
            account_name: Some("Alice#1234".into()),
            realm: "pc".into(),
            league: "Standard".into(),
            taken_at: 1_000,
            stash_listing: None,
            tabs: Vec::new(),
            character_listing: None,
            characters: Vec::new(),
            league_listings: Default::default(),
            policy: Some(AnnotationRow {
                scope: SYNC_POLICY_SCOPE.into(),
                key: SYNC_POLICY_KEY.into(),
                kind: SYNC_POLICY_KIND.into(),
                value: example(),
                revision: 1,
                created_at: 1_000,
                created_at_age: None,
                updated_at: 1_000,
                updated_at_age: None,
                written_via: "test".into(),
                actor: None,
            }),
            response_watermark: 0,
            fetches: Default::default(),
        }
    }

    /// The CLI's own flag check, before the layer's staleness gate:
    /// flags that agree pass, ones that do not are refused naming both.
    #[test]
    fn apply_flags_that_contradict_the_plan_are_refused() {
        let plan = tiny_plan();
        check_flags(&plan, None, None).unwrap();
        check_flags(&plan, Some(Realm::Pc), Some("Standard")).unwrap();
        let err = check_flags(&plan, None, Some("Hardcore")).unwrap_err();
        assert!(err.to_string().contains("Standard"), "{err}");
        let err = check_flags(&plan, Some(Realm::Xbox), None).unwrap_err();
        assert!(err.to_string().contains("--realm xbox"), "{err}");
    }

    // ---- C53: decision, audit and contract views ----

    fn tab(id: &str, name: &str, reason: FetchReason) -> RefreshAction {
        RefreshAction::FetchTab {
            realm: Realm::Pc,
            league: "Standard".into(),
            id: id.into(),
            name: name.into(),
            tab_type: "MapStash".into(),
            reason,
        }
    }

    fn substash(parent: &str, id: &str, reason: FetchReason) -> RefreshAction {
        RefreshAction::FetchSubstash {
            realm: Realm::Pc,
            league: "Standard".into(),
            parent: parent.into(),
            id: id.into(),
            name: "1 (Remove-only)".into(),
            tab_type: "MapStash".into(),
            reason,
        }
    }

    fn character(i: usize) -> RefreshAction {
        RefreshAction::FetchCharacter {
            realm: Realm::Pc,
            league: "Standard".into(),
            id: format!("{i:0>64x}"),
            name: format!("Exile{i}"),
            reason: FetchReason::NeverFetched,
        }
    }

    /// A real plan's shape in miniature: a listing, tabs with substashes
    /// interleaved after their parents, the character listing, and more
    /// characters than the threshold.
    fn wall() -> Vec<RefreshAction> {
        let stale = |h: i64| FetchReason::Stale {
            age_seconds: h * 3600,
        };
        let mut actions = vec![
            RefreshAction::ListStashes {
                realm: Realm::Pc,
                league: "Standard".into(),
                reason: ListingReason::Stale {
                    age_seconds: 13 * 3600,
                },
            },
            tab("dump", "Dump Tab", stale(13)),
            tab("maps", "Maps (Remove-only)", stale(13)),
        ];
        for i in 0..8 {
            actions.push(substash("maps", &format!("m{i}"), stale(14)));
        }
        actions.push(tab("uniq", "Uniques 1 (Remove-only)", stale(13)));
        for i in 0..4 {
            actions.push(substash("uniq", &format!("u{i}"), stale(13)));
        }
        actions.push(RefreshAction::ListCharacters {
            realm: Realm::Pc,
            reason: ListingReason::Stale {
                age_seconds: 13 * 3600,
            },
        });
        for i in 0..12 {
            actions.push(character(i));
        }
        actions
    }

    #[test]
    fn grouping_counts_large_groups_and_lists_small_ones() {
        let text = render_grouped_actions(&wall(), false);
        // Listings stay single lines in the planner's order.
        assert!(text.starts_with("  list stashes"), "{text}");
        // Three tabs: under the threshold, so each is listed with its
        // reason, and the parents say how many substashes follow.
        assert!(text.contains("fetch 3 tabs"), "{text}");
        assert!(text.contains("3 stale (13h)"), "{text}");
        assert!(text.contains("maps  Maps (Remove-only)"), "{text}");
        assert!(!text.contains("MapStash"), "{text}");
        assert!(text.contains("+8 substashes below"), "{text}");
        assert!(text.contains("+4 substashes below"), "{text}");
        // Twelve substashes: over the threshold — counted, broken down by
        // parent and by reason with the age range, never listed.
        assert!(text.contains("fetch 12 substashes under 2 tabs"), "{text}");
        assert!(text.contains("12 stale (13h–14h)"), "{text}");
        assert!(!text.contains("8 under maps, 4 under uniq"), "{text}");
        assert!(!text.contains("maps/m0"), "{text}");
        // Twelve characters: counted, no ids in the default view.
        assert!(text.contains("list characters"), "{text}");
        assert!(text.contains("fetch 12 characters"), "{text}");
        assert!(text.contains("12 never fetched"), "{text}");
        assert!(!text.contains("Exile0"), "{text}");
        // Order: the tab facet's block, then the character facet's.
        let tabs_at = text.find("fetch 3 tabs").unwrap();
        let subs_at = text.find("fetch 12 substashes").unwrap();
        let chars_at = text.find("fetch 12 characters").unwrap();
        assert!(tabs_at < subs_at && subs_at < chars_at, "{text}");
    }

    /// C42 orders a plan likeliest changed first, so tabs and characters
    /// interleave: the grouped view counts each kind across the whole plan
    /// and reads the same whatever the interleaving, its ten-entity bound
    /// held.
    #[test]
    fn grouping_reads_the_same_whatever_the_interleaving() {
        let tabs: Vec<RefreshAction> = (0..11)
            .map(|i| {
                tab(
                    &format!("t{i}"),
                    &format!("T{i}"),
                    FetchReason::NeverFetched,
                )
            })
            .collect();
        let characters: Vec<RefreshAction> = (0..11).map(character).collect();
        let listings = || {
            vec![
                RefreshAction::ListStashes {
                    realm: Realm::Pc,
                    league: "Standard".into(),
                    reason: ListingReason::NeverListed,
                },
                RefreshAction::ListCharacters {
                    realm: Realm::Pc,
                    reason: ListingReason::NeverListed,
                },
            ]
        };
        let mut facets = listings();
        facets.extend(tabs.iter().cloned());
        facets.extend(characters.iter().cloned());
        let mut ranked = listings();
        for (t, c) in tabs.iter().zip(&characters) {
            ranked.push(t.clone());
            ranked.push(c.clone());
        }
        let text = render_grouped_actions(&ranked, false);
        assert_eq!(text, render_grouped_actions(&facets, false));
        assert_eq!(text.matches("fetch 11 tabs").count(), 1, "{text}");
        assert_eq!(text.matches("fetch 11 characters").count(), 1, "{text}");
        assert!(!text.contains("T0") && !text.contains("Exile0"), "{text}");
    }

    /// C42: a deep selection under a budget can keep a map tab and leave
    /// its page on record out, so the plan's actions cannot say the tab
    /// has no page to fetch: the line is said of no tab of a plan whose
    /// budget left anything out, and of a tab whose pages none are on
    /// record where it left nothing out.
    #[test]
    fn a_budget_that_cuts_a_known_page_never_says_the_tab_has_none() {
        let tab = |id: &str, parent: Option<&str>, fetched_at: i64| TabSnapshot {
            id: id.into(),
            parent: parent.map(str::to_string),
            name: format!("Maps {id}"),
            r#type: "MapStash".into(),
            idx: None,
            listed_at: Some(1_500),
            listed_response: Some(1),
            fetched_at: Some(fetched_at),
            metadata: Value::Null,
            item_count: 0,
        };
        let mut snapshot = tiny_snapshot();
        snapshot.stash_listing = Some(ListingBasis {
            response_id: 1,
            fetched_at: 1_500,
        });
        // the tab fetched before its page: the tab ranks first
        snapshot.tabs = vec![tab("maps", None, 1_100), tab("p1", Some("maps"), 1_200)];
        let selection = acquisition_plan::PlanSelection {
            tabs: Some(acquisition_plan::Selection::Ids(vec!["maps".into()])),
            characters: Vec::new(),
            deep: true,
        };
        let plan = |snapshot: &RefreshSnapshot, budget: Option<u64>| {
            acquisition_plan::plan_selection(
                "mock",
                snapshot,
                &selection,
                2_000,
                budget.and_then(NonZeroU64::new),
            )
            .unwrap()
        };
        // the budget keeps the listing and the tab, and leaves the page out
        let cut = plan(&snapshot, Some(2));
        assert!(
            matches!(
                &cut.actions[..],
                [
                    RefreshAction::ListStashes { .. },
                    RefreshAction::FetchTab { id, .. }
                ] if id == "maps"
            ),
            "{:?}",
            cut.actions
        );
        assert_eq!(cut.budget.map(|b| b.left_out), Some(1));
        assert!(
            !pages_awaiting(&cut).contains("pages of"),
            "{}",
            pages_awaiting(&cut)
        );
        // uncut, the page is planned, and nothing says the tab has none
        assert!(!pages_awaiting(&plan(&snapshot, None)).contains("pages of"));
        // with no page on record, uncut and under a budget that left
        // nothing out, the line stands
        snapshot.tabs.truncate(1);
        for budget in [None, Some(2)] {
            assert!(
                pages_awaiting(&plan(&snapshot, budget))
                    .contains("pages of \"Maps maps\": none to fetch on record"),
                "{budget:?}: {}",
                pages_awaiting(&plan(&snapshot, budget))
            );
        }
    }

    #[test]
    fn small_groups_list_every_entity_with_its_reason() {
        let actions = vec![
            tab("a", "A", FetchReason::NeverFetched),
            tab(
                "b",
                "B",
                FetchReason::ListedCountDisagrees {
                    listed: 92,
                    held: 90,
                },
            ),
            character(1),
        ];
        let text = render_grouped_actions(&actions, false);
        assert!(text.contains("fetch 2 tabs"), "{text}");
        assert!(
            text.contains("1 never fetched, 1 listing disagrees"),
            "{text}"
        );
        assert!(text.contains("b  B"), "{text}");
        assert!(
            text.contains("listing says 92 item(s), store holds 90"),
            "{text}"
        );
        assert!(text.contains("fetch 1 character"), "{text}");
        assert!(text.contains("Exile1"), "{text}");
    }

    #[test]
    fn the_decision_view_states_shared_context_once() {
        let actions = vec![
            RefreshAction::ListStashes {
                realm: Realm::Pc,
                league: "Standard".into(),
                reason: ListingReason::Stale {
                    age_seconds: 3 * 3600,
                },
            },
            tab(
                "dump",
                "Dump Tab",
                FetchReason::Stale {
                    age_seconds: 3 * 3600,
                },
            ),
        ];
        assert_eq!(
            common_action_reason(&actions).as_deref(),
            Some("all facts are 3h old")
        );
        let text = render_grouped_actions(&actions, true);
        assert_eq!(text.matches("3h").count(), 0, "{text}");
        assert_eq!(text.matches("stale").count(), 0, "{text}");
        assert!(text.contains("list stashes"), "{text}");
        assert!(text.contains("dump  Dump Tab"), "{text}");
    }

    #[test]
    fn c53_never_reasons_distinguish_listing_from_fetches() {
        let listings = vec![
            RefreshAction::ListStashes {
                realm: Realm::Pc,
                league: "Standard".into(),
                reason: ListingReason::NeverListed,
            },
            RefreshAction::ListCharacters {
                realm: Realm::Pc,
                reason: ListingReason::NeverListed,
            },
        ];
        assert_eq!(
            common_action_reason(&listings).as_deref(),
            Some("stash and characters never listed")
        );

        let fetches = vec![
            tab("a", "A", FetchReason::NeverFetched),
            substash("a", "s", FetchReason::NeverFetched),
            character(1),
        ];
        assert_eq!(
            common_action_reason(&fetches).as_deref(),
            Some("selected tabs, substashes, and characters never fetched")
        );

        let mixed = vec![listings[0].clone(), fetches[0].clone()];
        assert_eq!(common_action_reason(&mixed), None);
    }

    #[test]
    fn the_decision_quote_collapses_repeated_unlearned_policies() {
        let scopes = [
            ("stash-list@Alice#1234", 1),
            ("stash@Alice#1234", 69),
            ("character-list@Alice#1234", 1),
            ("character@Alice#1234", 41),
        ]
        .into_iter()
        .map(|(key, requests)| QuoteScope {
            key: key.into(),
            endpoints: Vec::new(),
            requests,
            queued_ahead: 0,
            policy: None,
            rules: Vec::new(),
            observed_seconds_ago: None,
            eta_seconds: None,
            notes: vec![format!(
                "policy not yet learned: the next GET on {key} teaches the limiter when its \
                 answer reports the rate limit"
            )],
        })
        .collect();
        let quote = Quote {
            observed_at: 2_000,
            provider: "ggg".into(),
            account: Some("Alice#1234".into()),
            halted: None,
            work: Vec::new(),
            scopes,
            not_covered: Vec::new(),
        };
        assert_eq!(
            render_decision_quote(&quote, 2_000),
            "quote: ETA unavailable until 4 rate-limit policies are learned\n"
        );
        // C223: routes opened unlearned (a headerless HEAD, then a
        // headerless GET) are due no HEAD, and the daemon names none; the
        // quote says the unknown policy and no HEAD of its own.
        let full = render_quote(&quote, 2_000);
        assert!(
            full.contains("no ETA until its policy is learned"),
            "{full}"
        );
        assert!(!full.contains("HEAD"), "{full}");
    }

    #[test]
    fn the_expanded_form_keeps_one_line_per_action_and_the_default_groups_them() {
        let mut plan = tiny_plan();
        plan.actions = wall();
        plan.logical_requests = plan.actions.len() as u64;
        let grouped = render_plan(
            &plan,
            Some(&QuoteNote::NoDaemon),
            &PlanNotes::default(),
            2_000,
            false,
            None,
            &PlanAccount::Picked(Selector::typed("a")),
            None,
        );
        let expanded = render_plan(
            &plan,
            Some(&QuoteNote::NoDaemon),
            &PlanNotes::default(),
            2_000,
            true,
            None,
            &PlanAccount::Picked(Selector::typed("a")),
            None,
        );
        assert_eq!(
            expanded.matches("\n  fetch ").count(),
            27,
            "one line per fetch:\n{expanded}"
        );
        assert!(grouped.lines().count() < expanded.lines().count());
        // Both end with the next step; the default is the decision view and
        // the expanded form retains the audit detail.
        for text in [&grouped, &expanded] {
            assert!(text.contains("next: acq refresh --apply"), "{text}");
            assert!(!text.contains("os error"), "{text}");
        }
        assert!(
            grouped.contains("quote: unavailable — no daemon running"),
            "{grouped}"
        );
        assert!(grouped.contains("wire:"), "{grouped}");
        assert!(!grouped.contains("response "), "{grouped}");
        assert!(!grouped.contains("MapStash"), "{grouped}");
        assert!(
            !grouped.contains("--expand lists every action"),
            "{grouped}"
        );
        assert_eq!(expanded.matches("no quote").count(), 1, "{expanded}");
        assert!(expanded.contains("basis:"), "{expanded}");
        assert!(expanded.contains("MapStash"), "{expanded}");
        assert!(expanded.contains("a HEAD on first contact"), "{expanded}");
        // Rendered from a file, the next step names that file.
        let from_file = render_plan(
            &plan,
            None,
            &PlanNotes::default(),
            2_000,
            false,
            Some("/tmp/p.json"),
            &PlanAccount::Picked(Selector::typed("a")),
            None,
        );
        assert!(
            from_file.contains("next: acq refresh --apply=/tmp/p.json"),
            "{from_file}"
        );
        let old = render_plan(
            &plan,
            None,
            &PlanNotes::default(),
            9_200,
            false,
            Some("/tmp/p.json"),
            &PlanAccount::Picked(Selector::typed("a")),
            None,
        );
        assert!(old.contains("on mock as Alice#1234"), "{old}");
        assert!(old.contains("; plan made 2h ago\n"), "{old}");
        // #479: where the index holds the plan's account and no words
        // pick it alone, no apply is printed, and the line says why
        let unpicked = render_plan(
            &plan,
            None,
            &PlanNotes::default(),
            2_000,
            false,
            Some("/tmp/p.json"),
            &PlanAccount::Unpicked,
            None,
        );
        assert!(
            unpicked.ends_with(
                "next: no name or id picks the plan's account alone among the accounts known, \
                 so no apply is printed; `acq accounts` lists them\n"
            ),
            "{unpicked}"
        );
        // and where no entry holds the plan's id, the same
        let unknown = render_plan(
            &plan,
            None,
            &PlanNotes::default(),
            2_000,
            false,
            Some("/tmp/p.json"),
            &PlanAccount::Unknown,
            None,
        );
        assert!(
            unknown.ends_with(
                "next: the plan's account is not among the accounts known here, so no apply is \
                 printed; `acq accounts` lists them\n"
            ),
            "{unknown}"
        );
    }

    /// The league's tabs outside the policy, after the skipped line
    /// on a plan with actions and on one with none; nothing where every
    /// tab is covered or the plan carries no count.
    #[test]
    fn the_tabs_outside_the_policy_print_on_every_text_path() {
        let line = "outside the policy: 8 of 10 tabs (`acq policy set --account a` names them)\n";
        let eight = UncoveredTabs { count: 8, of: 10 };
        let render = |plan: &RefreshPlan, expand: bool, uncovered: Option<&UncoveredTabs>| {
            render_plan(
                plan,
                None,
                &PlanNotes::default(),
                plan.generated_at,
                expand,
                None,
                &PlanAccount::Picked(Selector::typed("a")),
                uncovered,
            )
        };
        let plan = tiny_plan();
        assert!(!plan.actions.is_empty());
        for expand in [false, true] {
            assert!(
                render(&plan, expand, Some(&eight)).contains(line),
                "{expand}"
            );
        }
        let mut empty = tiny_plan();
        empty.actions.clear();
        empty.logical_requests = 0;
        for expand in [false, true] {
            assert!(
                render(&empty, expand, Some(&eight)).ends_with(line),
                "{expand}"
            );
        }
        for plan in [&plan, &empty] {
            assert!(
                !render(plan, false, Some(&UncoveredTabs { count: 0, of: 10 })).contains("outside")
            );
            assert!(!render(plan, false, None).contains("outside"));
        }
    }

    /// A plan with nothing to do says so (its words are the verbs',
    /// `words::tests::an_empty_plan_says_what_is_fresh`), names no apply,
    /// and still says why no quote stands, as the plan's JSON says beside
    /// it.
    #[test]
    fn an_empty_plans_text_names_no_apply_and_says_why_no_quote() {
        let mut plan = tiny_plan();
        plan.skipped_tabs = vec![acquisition_plan::SkippedTab {
            id: "folder".into(),
            name: "Container".into(),
            reason: SkipReason::Folder,
        }];
        plan.actions.clear();
        plan.logical_requests = 0;
        let rendered = render_plan(
            &plan,
            Some(&QuoteNote::NoDaemon),
            &PlanNotes::default(),
            2_000,
            false,
            None,
            &PlanAccount::Picked(Selector::typed("a")),
            None,
        );
        assert!(rendered.contains("nothing to do"), "{rendered}");
        assert!(!rendered.contains("next:"), "{rendered}");
        assert!(
            rendered.ends_with("\nquote: unavailable — no daemon running\n"),
            "{rendered}"
        );
    }
}
