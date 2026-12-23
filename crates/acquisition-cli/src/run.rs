//! The dispatch: the context a verb runs in ([`Ctx`]), the daemon
//! connections it takes, and the one match from a parsed command to the
//! verb that answers it. A verb with a module of its own (`*_cmd.rs`)
//! is called from here; the rest are answered inline.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

use acquisition_client::client::{Client, DaemonError, Observed, Stopped, unconfirmed_exit};
use acquisition_protocol::job::Outcome;
use acquisition_protocol::protocol::{ErrorKind, KeyringOutcome, Request, Response};
use acquisition_protocol::realm::Realm;
use acquisition_verbs::jobs::result_live;
use acquisition_verbs::onward::{self, Offered, Offers};
use acquisition_verbs::refusal::Way;
use acquisition_verbs::{Account, Asks, DaemonReport, Fault, Frontend, Job, Jobs};
use anyhow::{Result, bail};
use serde_json::json;

use crate::auth_cmd::{forget, keyring_said, login, print_auth};
use crate::cli::{
    AccountsCmd, AuthCmd, Cli, Cmd, DaemonCmd, PolicyCmd, PriceCmd, ReferenceCmd, SavedCmd,
    ShopCmd, StoreCmd,
};
use crate::daemon_cmd::daemon_text;
use crate::jobs_cmd::{
    block_on_job, block_on_job_at, jobs_text, offered_jobs, persisted_queue_text, print_outcome,
    print_persisted_job, print_result, print_table, submit, wait_for_job, watch_jobs,
};
use crate::note_spawn;
use crate::terminal::{AlreadyReported, Terminal};
use crate::{
    dash, diagnose_cmd, leagues_cmd, plan_cmd, price_cmd, reference_cmd, saved_cmd, search_cmd,
    shop_cmd, store_cmd,
};
use acquisition_verbs::words::{children_line, times_said};

/// Who this process is and which account its flags select (C46: the
/// layer's values in place of process statics; C121). Built once in
/// `run`, after the environment is checked, and handed to every verb.
pub(crate) struct Ctx {
    pub frontend: Frontend,
    /// `--account` as typed, resolved at the frontend's door by every
    /// verb that names an account (C51, C121), a session verb (`auth
    /// check`, `auth logout`) among them: what the daemon is sent is the
    /// account's id (C210), never this string.
    pub account: Option<String>,
}

impl Ctx {
    /// C121: the account the flags select, resolved against the index.
    pub fn account(&self) -> Result<Account, Fault> {
        self.frontend.account(self.account.as_deref())
    }
}

/// A use verb's connect (C10): the layer's human door — lazy spawn, and
/// a daemon of another contract, artifact or provider replaced (C84) —
/// noting a spawn for the refusal that follows one.
pub(crate) async fn connect(cx: &Ctx) -> Result<Client> {
    let client = cx.frontend.connect().await?;
    note_spawn(&client);
    Ok(client)
}

/// A job verb's connect (C51): the account the job names, picked at the
/// frontend's door before any daemon is reached, so an account that
/// cannot be picked is refused with no daemon spawned for it (C3), then
/// [`connect`].
pub(crate) async fn connect_as(cx: &Ctx, kind: &str) -> Result<(Client, Option<String>)> {
    let account = acquisition_verbs::jobs::job_account(&cx.frontend, kind, cx.account.as_deref())?;
    Ok((connect(cx).await?, account))
}

/// A job on one place sent by hand, and its result with the place beside
/// it (C235). `account` is picked and the place settled before this
/// reaches a daemon, so neither's refusal starts one.
async fn by_hand(
    cx: &Ctx,
    account: &Account,
    kind: &str,
    (realm, league): (Realm, Option<String>),
    params: serde_json::Value,
    json: bool,
) -> Result<()> {
    let id = account.id()?.to_string();
    let mut client = connect(cx).await?;
    let job = submit(cx, &mut client, Some(&id), kind.into(), params, 0).await?;
    block_on_job_at(&cx.frontend, &mut client, job, realm, league, json).await
}

/// C210 (an account is its id on the socket): the account `auth check`
/// names to the daemon: the id of the one `--account` picks at the door,
/// or none where none is typed, which the daemon reads as it reads a
/// job's.
fn session_account(cx: &Ctx) -> Result<Option<String>> {
    let Some(selector) = cx.account.as_deref() else {
        return Ok(None);
    };
    Ok(Some(acquisition_verbs::jobs::session_account(
        &cx.frontend,
        Some(selector),
    )?))
}

/// A logout's connect. The account is picked at the door as `accounts
/// forget` picks it (C237), before a daemon is reached, and then the use
/// door ([`connect`]): with no daemon running the keyring still holds the
/// login, and only a daemon clears it. Named by its id, its entry is
/// cleared though the start's restore could not read it. Where none is
/// typed and the door cannot pick (none known, several, an index it
/// cannot read), a daemon running is asked for the one session it holds,
/// and with none running the door's refusal stands and starts none.
async fn logout_door(cx: &Ctx) -> Result<(Client, Option<String>)> {
    let picked = cx.account().and_then(|a| Ok(a.id()?.to_string()));
    match picked {
        Ok(id) => Ok((connect(cx).await?, Some(id))),
        Err(refused) if cx.account.is_some() => Err(refused.into()),
        Err(refused) => match cx.frontend.observe().await? {
            Some(client) => Ok((client, None)),
            None => Err(refused.into()),
        },
    }
}

/// The running daemon, for a verb that observes it or acts on it (C10):
/// never spawns or replaces. Absence and a mismatch are faults the CLI
/// words; `daemon status` renders the same observation as states, and
/// `jobs` answers absence from the ledger on disk (C45).
pub(crate) async fn attach(cx: &Ctx) -> Result<Client> {
    Ok(cx.frontend.attach().await?)
}

pub(crate) async fn run(cli: Cli) -> Result<()> {
    // C88: a leftover `ACQ_GGG` or an unknown provider word is refused
    // before any verb reads the provider — loudly, never the wrong mode.
    let cx = Ctx {
        frontend: Frontend::human(plan_cmd::WRITTEN_VIA)?,
        account: cli.account.clone(),
    };
    let cx = &cx;
    match cli.cmd {
        Cmd::Auth { cmd, no_browser } => match cmd {
            None => login(cx, no_browser, cli.json).await,
            Some(AuthCmd::Status) => {
                let Some(mut client) = cx.frontend.observe().await? else {
                    return store_cmd::auth_status_absent(cx, cli.json);
                };
                let status = client.request(&Request::AuthStatus {}).await?;
                print_auth(cx, &status, cli.json)?;
                if !cli.json {
                    store_cmd::print_other_accounts(
                        cx,
                        match &status {
                            Response::Auth { accounts, .. } => {
                                accounts.iter().map(|a| a.uuid.clone()).collect()
                            }
                            _ => Vec::new(),
                        },
                    )?;
                }
                Ok(())
            }
            Some(AuthCmd::Check) => {
                // C210: a named account goes to the daemon as its id,
                // picked at the door before a daemon is reached
                let account = session_account(cx)?;
                let mut client = connect(cx).await?;
                match client.request(&Request::AuthCheck { account }).await? {
                    Response::Error { kind, message } => {
                        Err(anyhow::Error::from(DaemonError { kind, message })
                            .context("auth check failed"))
                    }
                    status => {
                        // the answer is headed by the account checked
                        if !cli.json {
                            match &status {
                                Response::Auth {
                                    username: Some(name),
                                    ..
                                } => println!(
                                    "session verified for {name} (live token round-trip succeeded)"
                                ),
                                _ => println!("session verified (live token round-trip succeeded)"),
                            }
                        }
                        print_auth(cx, &status, cli.json)
                    }
                }
            }
            Some(AuthCmd::Logout) => {
                let (mut client, id) = logout_door(cx).await?;
                // the JSON echoes the selector as it was typed
                let account = cx.account.clone();
                let answer = client.request(&Request::AuthLogout { account: id }).await?;
                match answer {
                    // C144: what the keyring did is the answer's field,
                    // never read from a sentence. An older daemon's bare
                    // ack carries none: unknown, and said so.
                    Response::Ack { keyring } => {
                        let (word, said) = match keyring {
                            Some(keyring) => (keyring.as_str(), keyring_said(keyring)),
                            None => ("unknown", "the daemon did not say what the keyring did"),
                        };
                        let failed = keyring == Some(KeyringOutcome::Failed);
                        if cli.json {
                            println!(
                                "{}",
                                json!({ "logged_out": true, "account": account, "keyring": word })
                            );
                        } else if failed {
                            eprintln!("logged out, but {said}");
                        } else {
                            println!("logged out ({said})");
                        }
                        if failed {
                            return Err(AlreadyReported.into());
                        }
                        Ok(())
                    }
                    // A failed clear or an index the daemon could not
                    // write: its sentence says what was and was not done.
                    Response::Error { kind, message } => {
                        Err(anyhow::Error::from(DaemonError { kind, message }))
                    }
                    other => anyhow::bail!("unexpected response: {other:?}"),
                }
            }
        },
        Cmd::Profile => {
            let (mut client, account) = connect_as(cx, "profile").await?;
            let id = submit(
                cx,
                &mut client,
                account.as_deref(),
                "profile".into(),
                json!({}),
                0,
            )
            .await?;
            block_on_job(&cx.frontend, &mut client, id, cli.json).await
        }
        Cmd::Characters { realm } => {
            let account = cx.account()?;
            let realm = account.realm(realm, None)?;
            let params = json!({ "realm": realm });
            by_hand(cx, &account, "characters", (realm, None), params, cli.json).await
        }
        Cmd::Character { name, realm } => {
            let account = cx.account()?;
            let realm = account.realm(realm, Some(&name))?;
            let params = character_params(realm, &name);
            by_hand(cx, &account, "character", (realm, None), params, cli.json).await
        }
        Cmd::Leagues {
            stored: true,
            expand,
        } => leagues_cmd::stored(cx, expand, cli.json),
        Cmd::Leagues { stored: false, .. } => {
            let (mut client, account) = connect_as(cx, "leagues").await?;
            let id = submit(
                cx,
                &mut client,
                account.as_deref(),
                "leagues".into(),
                json!({}),
                0,
            )
            .await?;
            if cli.json {
                return block_on_job(&cx.frontend, &mut client, id, true).await;
            }
            wait_for_job(&mut client, id, false).await?;
            let result = result_live(&mut client, id).await?;
            match &result.outcome {
                Outcome::Success { payload } => {
                    print!("{}", store_cmd::leagues_text(payload));
                    Ok(())
                }
                _ => print_outcome(&cx.frontend, &result, false, true),
            }
        }
        Cmd::Accounts { cmd, expand } => match cmd {
            None => store_cmd::accounts(cx, expand, cli.json),
            Some(AccountsCmd::Forget) => forget(cx, cli.json).await,
        },
        Cmd::Tabs {
            league,
            realm,
            limit,
            expand,
            r#type,
            never_fetched,
        } => store_cmd::tabs(
            cx,
            realm,
            league.as_deref(),
            &acquisition_search::tabs::Selection {
                kind: r#type,
                never_fetched,
            },
            limit,
            expand,
            cli.json,
        ),
        Cmd::Search(args) => search_cmd::search(cx, *args, cli.json),
        Cmd::Show(args) => search_cmd::show_item(cx, args, cli.json),
        Cmd::Store { cmd } => match cmd {
            StoreCmd::Status => store_cmd::status(cx, cli.json),
            StoreCmd::Characters {
                realm,
                league,
                limit,
                expand,
            } => store_cmd::characters(cx, realm, league.as_deref(), limit, expand, cli.json),
            StoreCmd::Events {
                hours,
                limit,
                expand,
                summary,
            } => store_cmd::events(cx, hours, limit, expand, summary, cli.json),
            StoreCmd::Refused { id, limit } => store_cmd::refused(cx, id, limit, cli.json),
            StoreCmd::Rebuild => store_cmd::rebuild(cx, cli.json),
            StoreCmd::Backup { dir } => store_cmd::backup(cx, &dir, cli.json),
            StoreCmd::Restore { dir } => store_cmd::restore(cx, &dir, cli.json),
        },
        Cmd::Stashes { league, realm } => {
            let account = cx.account()?;
            let (realm, league) = account.place(realm, league.as_deref(), &Asks::Stashes)?;
            let params = json!({ "realm": realm, "league": league });
            let at = (realm, Some(league));
            by_hand(cx, &account, "stashes", at, params, cli.json).await
        }
        Cmd::Stash {
            id,
            sub,
            deep,
            league,
            realm,
        } => {
            let account = cx.account()?;
            let (realm, league) = account.place(realm, league.as_deref(), &Asks::Stash(&id))?;
            let params =
                json!({ "realm": realm, "league": league, "id": id, "sub": sub, "deep": deep });
            let at = (realm, Some(league));
            by_hand(cx, &account, "stash", at, params, cli.json).await
        }
        Cmd::Refresh {
            all,
            tabs,
            characters,
            deep,
            plan,
            expand,
            apply,
            max_requests,
            to_end,
            league,
            realm,
        } => {
            if let Some(source) = plan {
                // Bare `--plan` compiles the stored policy; `=FILE` renders
                // a reviewed envelope.
                let source = (!source.is_empty()).then_some(source);
                return plan_cmd::refresh_plan(
                    cx,
                    realm,
                    league.as_deref(),
                    source.as_deref(),
                    cli.json,
                    expand,
                    max_requests,
                )
                .await;
            }
            if let Some(source) = apply {
                // Bare `--apply` (clap's empty default_missing_value)
                // means "compile the stored policy now and run that".
                let source = (!source.is_empty()).then_some(source);
                if to_end {
                    return plan_cmd::refresh_to_end(
                        cx,
                        realm,
                        league.as_deref(),
                        source.as_deref(),
                        cli.json,
                    )
                    .await;
                }
                return plan_cmd::refresh_apply(
                    cx,
                    realm,
                    league.as_deref(),
                    source.as_deref(),
                    max_requests,
                    cli.json,
                )
                .await;
            }
            if !all && tabs.is_empty() && characters.is_empty() {
                bail!(
                    "refresh needs --all, --tabs <id,...>, --characters <id,...>, --plan, or --apply"
                );
            }
            let tabs = if all {
                Some(acquisition_plan::Selection::All)
            } else {
                (!tabs.is_empty()).then_some(acquisition_plan::Selection::Ids(tabs))
            };
            plan_cmd::refresh_selection(
                cx,
                realm,
                league.as_deref(),
                acquisition_plan::PlanSelection {
                    tabs,
                    characters,
                    deep,
                },
                max_requests,
                cli.json,
            )
            .await
        }
        Cmd::Price { cmd } => match cmd.unwrap_or(PriceCmd::Status {
            league: None,
            realm: None,
            expand: false,
        }) {
            PriceCmd::Status {
                league,
                realm,
                expand,
            } => price_cmd::status(cx, realm, league.as_deref(), expand, cli.json),
            PriceCmd::Show {
                target,
                league,
                realm,
                limit,
                expand,
            } => price_cmd::show(
                cx,
                &target,
                realm,
                league.as_deref(),
                acquisition_plan::pricing::Bound { limit, expand },
                cli.json,
            ),
            PriceCmd::List {
                league,
                realm,
                relation,
                effective,
                location,
                covered_by,
                game_text,
                limit,
                expand,
            } => price_cmd::list(
                cx,
                realm,
                league.as_deref(),
                &acquisition_plan::pricing::ListArgs {
                    relation,
                    effective,
                    location,
                    covered_by,
                    game_text,
                    limit,
                    expand,
                },
                expand,
                cli.json,
            ),
            PriceCmd::Set {
                target,
                kind,
                amount,
                currency,
                if_revision,
            } => price_cmd::set(
                cx,
                &target,
                &kind,
                amount.as_deref(),
                currency.as_deref(),
                if_revision,
                cli.json,
            ),
            PriceCmd::Clear {
                target,
                if_revision,
            } => price_cmd::clear(cx, &target, if_revision, cli.json),
        },
        Cmd::Reference { cmd } => match cmd {
            ReferenceCmd::Currency { word, expand } => {
                reference_cmd::currency(word.as_deref(), expand, cli.json)
            }
        },
        Cmd::Shop { cmd } => match cmd {
            ShopCmd::Render {
                league,
                realm,
                size,
                template,
                page,
                expand,
            } => shop_cmd::render_cmd(
                cx,
                realm,
                league.as_deref(),
                &shop_cmd::RenderArgs {
                    size,
                    template: template.as_deref(),
                    page,
                    expand,
                    json: cli.json,
                },
            ),
        },
        Cmd::Saved { cmd } => match cmd.unwrap_or(SavedCmd::List {
            limit: None,
            expand: false,
        }) {
            SavedCmd::List { limit, expand } => saved_cmd::list(cx, limit, expand, cli.json),
            SavedCmd::Show { search } => saved_cmd::show(cx, &search, cli.json),
            SavedCmd::Set {
                id,
                if_revision,
                name,
                query,
                trade,
                trade_file,
                realm,
                membership,
            } => saved_cmd::set(
                cx,
                saved_cmd::Written {
                    id,
                    if_revision,
                    name,
                    query,
                    trade,
                    trade_file,
                    realm,
                    membership,
                },
                cli.json,
            ),
            SavedCmd::Clear { id, if_revision } => saved_cmd::clear(cx, &id, if_revision, cli.json),
        },
        Cmd::Policy { cmd } => match cmd {
            None => plan_cmd::policy_show(cx, false, cli.json),
            Some(PolicyCmd::Show { expand }) => plan_cmd::policy_show(cx, expand, cli.json),
            Some(PolicyCmd::Set {
                value,
                if_revision,
                replace,
            }) => plan_cmd::policy_set(cx, &value, if_revision, replace, cli.json),
            Some(PolicyCmd::Keep {
                realm,
                league,
                if_revision,
            }) => plan_cmd::policy_keep(cx, realm, &league, if_revision, cli.json),
            Some(PolicyCmd::Clear { if_revision }) => {
                plan_cmd::policy_clear(cx, if_revision, cli.json)
            }
        },
        Cmd::Submit {
            kind,
            params,
            priority,
            detach,
        } => {
            let params: serde_json::Value = serde_json::from_str(&params)?;
            let (mut client, account) = connect_as(cx, &kind).await?;
            let id = submit(cx, &mut client, account.as_deref(), kind, params, priority).await?;
            if detach {
                let sent = Offered::with(
                    json!({ "job_id": id }),
                    onward::submitted(id),
                    &Terminal::writing(),
                );
                if cli.json {
                    println!("{}", serde_json::to_string(&sent)?);
                } else {
                    let line = |is: fn(&Way) -> bool| sent.offers.line(is).unwrap_or_default();
                    println!(
                        "job {id} submitted (`{}` reads its state, `{}` collects it)",
                        line(|way| matches!(way, Way::Job { .. })),
                        line(|way| matches!(way, Way::Result { .. }))
                    );
                }
                Ok(())
            } else {
                block_on_job(&cx.frontend, &mut client, id, cli.json).await
            }
        }
        Cmd::Dash => dash::run(cx, cli.json).await,
        Cmd::Diagnose { lines } => diagnose_cmd::run(cx, lines, cli.json).await,
        Cmd::Version => {
            // The candidate, not the daemon running (C84): the sibling
            // `acqd` as found, with no hash — the run record hashes it.
            let document = Offered::with(
                acquisition_verbs::diagnose::version_document(),
                onward::daemon(),
                &Terminal::writing(),
            );
            if cli.json {
                println!("{}", serde_json::to_string(&document)?);
            } else {
                let sibling = acquisition_client::artifact::sibling();
                println!(
                    "acq {}, provider {}",
                    acquisition_protocol::VERSION_WITH_CONTRACT,
                    acquisition_protocol::provider::wanted()
                );
                match sibling {
                    Ok(s) => println!(
                        "acqd: {} ({} bytes) — what a job command would start; `{}` reports the daemon running",
                        s.identity.path,
                        s.identity.len,
                        document
                            .offers
                            .line(|way| matches!(way, Way::Daemon))
                            .unwrap_or_default()
                    ),
                    Err(e) => println!("acqd: none — {e}"),
                }
            }
            Ok(())
        }
        Cmd::Jobs { watch, all, state } => {
            if watch {
                return watch_jobs(cx, cli.json, state, all).await;
            }
            let jobs = offered_jobs(cx, cx.frontend.jobs(state, all).await?);
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&jobs)?);
                return Ok(());
            }
            let every = jobs.offers.whole();
            match &jobs.answer {
                Jobs::Live(listed) => print!("{}", jobs_text(listed, every)),
                // C45: no daemon, the persisted queue
                Jobs::Absent { persisted } => {
                    print!("{}", persisted_queue_text(persisted.as_ref(), every)?)
                }
            }
            Ok(())
        }
        Cmd::Status { id } => {
            let answer = cx.frontend.job(id).await?;
            let Job::Live { job, children } = &answer else {
                return print_persisted_job(id, &answer, cli.json);
            };
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&answer)?);
            } else {
                print_table(std::slice::from_ref(job));
                if let Some(children) = children {
                    println!("{}", children_line(&id.to_string(), children));
                }
                if let Some(words) = times_said(&job.times) {
                    println!("job {id}: {words}");
                }
            }
            Ok(())
        }
        Cmd::Result { id, wait } => {
            let Some(mut client) = cx.frontend.observe().await? else {
                // C45: a terminal job's outcome is final, so the ledger's
                // prints exactly as a daemon would answer it.
                return crate::jobs_cmd::print_result_on_disk(&cx.frontend, id, cli.json);
            };
            // Only a job still in the queue is waited for: a previous
            // lifetime's result is served from retention (C45) and has no
            // status to wait on.
            let waited = wait
                && matches!(
                    client.request(&Request::Result { id }).await?,
                    Response::Error {
                        kind: ErrorKind::WrongState,
                        ..
                    }
                );
            if waited {
                wait_for_job(&mut client, id, cli.json).await?;
            }
            print_result(&cx.frontend, &mut client, id, cli.json, waited).await
        }
        Cmd::Cancel { id } => {
            let asked = Offered::with(
                cx.frontend.cancel(id).await?,
                onward::cancelled(id),
                &Terminal::writing(),
            );
            if cli.json {
                println!("{}", serde_json::to_string(&asked)?);
            } else {
                println!(
                    "job {id} cancel requested — a running job stops at its next check; \
                     `{}` returns once it has",
                    asked
                        .offers
                        .line(|way| matches!(way, Way::Result { .. }))
                        .unwrap_or_default()
                );
            }
            Ok(())
        }
        Cmd::SetPriority { id, priority } => {
            let mut client = attach(cx).await?;
            client
                .expect_ack(&Request::SetPriority { id, priority })
                .await?;
            if cli.json {
                println!("{}", json!({ "job_id": id, "priority": priority }));
            } else {
                println!("job {id} priority -> {priority}");
            }
            Ok(())
        }
        Cmd::Daemon { cmd } => match cmd {
            DaemonCmd::Status => {
                // An observation (C10): absent, this build's, or another
                // daemon reported and left alone — never spawned or
                // replaced. The document is the layer's (C45, C84, C86).
                let report = cx.frontend.daemon().await?;
                let document = Offered::with(
                    report.document(),
                    onward::daemon_ways(&report),
                    &Terminal::writing(),
                );
                if cli.json {
                    let document = document.next(cx.frontend.acts(onward::daemon_acts(&report)));
                    match &report {
                        DaemonReport::Absent { .. } => {
                            println!("{}", serde_json::to_string(&document)?)
                        }
                        _ => println!("{}", serde_json::to_string_pretty(&document)?),
                    }
                    return Ok(());
                }
                print!("{}", daemon_text(&report));
                for line in document.offers.lines(|way| matches!(way, Way::Jobs)) {
                    println!(
                        "next:   `{line}` lists the queued jobs, which resume under the next daemon"
                    );
                }
                Ok(())
            }
            DaemonCmd::Stop => {
                // A session the keyring does not hold lives in the daemon
                // alone, so stopping it is a logout: asked of this build's
                // daemon before it goes, and said after, as ended with a
                // daemon seen gone and as ending with one that was not.
                // Best effort — a daemon that will not answer is stopped
                // all the same.
                let mut held: Option<(acquisition_client::client::DaemonId, Vec<String>)> = None;
                if let Ok(Observed::Compatible(mut client)) =
                    Client::observe_at(&cx.frontend.root).await
                    && let Ok(Response::Auth { accounts, .. }) =
                        client.request(&Request::AuthStatus {}).await
                {
                    let names = accounts
                        .into_iter()
                        .filter(|a| a.keyring != "ok")
                        .map(|a| a.username)
                        .collect();
                    held = Some((client.daemon().clone(), names));
                }
                // Stops this build's daemon or any other (C10): stopping is
                // how a mismatch is resolved by hand.
                match Client::stop_any_at(&cx.frontend.root).await? {
                    Some((found, stopped)) => {
                        // C144, the stop reports only what it observed. The
                        // sessions are the stopped daemon's only when the
                        // daemon that named them is the one that answered
                        // the stop (its pid, over the same socket); a
                        // daemon replaced between the two looks names none.
                        let sessions: Vec<String> = match held {
                            Some((named_by, names))
                                if named_by.pid() == found.pid()
                                    && named_by.socket() == found.socket() =>
                            {
                                names
                            }
                            _ => Vec::new(),
                        };
                        // a login that went with the daemon is a person's to make again
                        let again = (!sessions.is_empty())
                            .then(|| cx.frontend.act(acquisition_verbs::frontend::Act::LogIn));
                        match stopped {
                            Stopped::Gone => {
                                if cli.json {
                                    println!(
                                        "{}",
                                        serde_json::to_string(
                                            &Offered::plain(json!({
                                                "stopped": true,
                                                "exit_confirmed": true,
                                                "pid": found.pid(),
                                                "version": found.version(),
                                                "provider": found.provider(),
                                                "compatible": found.is_ours(),
                                                "socket": found.socket(),
                                                "sessions_ended": sessions,
                                                "sessions_ending": [],
                                            }))
                                            .next(again)
                                        )?
                                    );
                                } else if found.is_ours() {
                                    println!("daemon stopped (pid {})", found.pid());
                                    if !sessions.is_empty() {
                                        println!(
                                            "logged out with it: {} — not in the keyring, so \
                                             the session lived in that daemon alone; `acq auth` \
                                             logs in again",
                                            sessions.join(", ")
                                        );
                                    }
                                } else {
                                    println!("stopped: {found}");
                                }
                            }
                            // Acknowledged and not seen gone: said as such, in
                            // the replace path's words, and the command fails.
                            // Nothing is said to have ended: the sessions it
                            // held end when it exits.
                            Stopped::Acknowledged { within } => {
                                let standing = Offers::of(onward::daemon(), &Terminal::writing());
                                if cli.json {
                                    println!(
                                        "{}",
                                        serde_json::to_string(&Offered {
                                            offers: standing,
                                            next: again,
                                            answer: json!({
                                                "stopped": true,
                                                "exit_confirmed": false,
                                                "pid": found.pid(),
                                                "version": found.version(),
                                                "provider": found.provider(),
                                                "compatible": found.is_ours(),
                                                "socket": found.socket(),
                                                // Kept so a reader that requires
                                                // it reads this answer too; empty,
                                                // for nothing is confirmed ended.
                                                "sessions_ended": [],
                                                "sessions_ending": sessions,
                                            })
                                        })?
                                    );
                                } else {
                                    let daemon = if found.is_ours() {
                                        format!("the daemon (pid {})", found.pid())
                                    } else {
                                        found.to_string()
                                    };
                                    eprintln!(
                                        "{daemon} {}: `{}` says whether it is",
                                        unconfirmed_exit(within),
                                        standing
                                            .line(|way| matches!(way, Way::Daemon))
                                            .unwrap_or_default()
                                    );
                                    if !sessions.is_empty() {
                                        eprintln!(
                                            "its logins not in the keyring end when it exits: \
                                             {} — `acq auth` logs in again once it has gone",
                                            sessions.join(", ")
                                        );
                                    }
                                }
                                return Err(AlreadyReported.into());
                            }
                        }
                    }
                    None => {
                        if cli.json {
                            println!("{}", json!({ "stopped": false, "running": false }));
                        } else {
                            println!("daemon is not running");
                        }
                    }
                }
                Ok(())
            }
        },
    }
}

/// The `character` job's params, as `acq character` submits them.
pub(crate) fn character_params(realm: Realm, name: &str) -> serde_json::Value {
    json!({ "realm": realm, "name": name })
}
