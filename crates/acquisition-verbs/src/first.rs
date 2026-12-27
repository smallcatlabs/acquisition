//! A new account's first league, for a window: what it asks and shows
//! between a login and the first items, and the one policy write its click
//! on a league is (C168, a page writes intent as the verbs do; C232, a
//! click is a command). Everything here is an existing verb's: the look-up
//! is the jobs `acq leagues` and `acq characters` submit, the click `acq
//! policy keep` ([`Account::keep_league`]).
//!
//! The first run stands while the store holds no tab and no fetched
//! character of the account's, and until a league is picked; it is then
//! over for as long as the window is open.
//!
//! C233, when a daemon is contacted: as a login in the window succeeds and
//! at each reading while a look-up is open, by an observation that starts
//! none (C10), and at a click on the look-up, through the use door. A
//! first run nobody looks anything up for contacts none.
//!
//! Rulings: `decisions/frontends.md`, `decisions/daemon.md`.

use std::collections::BTreeMap;

use acquisition_plan::SyncPolicy;
use acquisition_plan::pricing::Expect;
use acquisition_protocol::job::Outcome;
use acquisition_protocol::protocol::ErrorKind;
use acquisition_protocol::realm::{Family, Realm};
use anyhow::{Result, bail};
use serde::Serialize;
use serde_json::json;

use crate::fault::Fault;
use crate::frontend::{Account, Opened};
use crate::jobs::Watch;
use crate::keep::{Kept, entry_said};
use crate::leagues::PolicyRead;
use crate::ways::{Spelling, fault_words, login_spelled};

/// The look-up's jobs: a kind, its realm where it takes one, and what it
/// looks up. The console realms are left out: each list is a request, and
/// the character list's limit is the tightest there is.
const LOOK_UPS: [(&str, Option<Realm>, &str); 3] = [
    ("leagues", None, "leagues"),
    ("characters", Some(Realm::Pc), "characters"),
    (
        "characters",
        Some(Realm::Poe2),
        "Path of Exile 2 characters",
    ),
];

/// The characters an offer names; the rest are counted.
const NAMED: usize = 3;

/// The seconds to the next reading while a look-up is open, and after one
/// that met a fault.
const AGAIN: u64 = 1;
const AGAIN_AFTER_A_FAULT: u64 = 5;

/// A new account's way to its first league (the module doc).
pub struct FirstRun {
    state: State,
    /// The jobs of the look-up still open.
    open: Vec<LookUp>,
    /// What came of those that ended in no success: said until the next
    /// look-up.
    ended: Vec<Ended>,
    /// The last reading's fault.
    met: Option<Fault>,
}

enum State {
    Stands(Box<Opened>),
    /// Over: a league was picked.
    Picked,
    /// Over: the store holds a tab or a fetched character.
    Arrived,
}

struct LookUp {
    job_id: u64,
    what: &'static str,
    watch: Watch,
}

/// Why a look-up, or one job of it, gave nothing.
enum Ended {
    Failed(&'static str, String),
    Cancelled(&'static str),
    /// Its daemon went, or no longer knows the job, before its end was
    /// read.
    Lost(&'static str),
    Met(Fault),
}

/// All a page is handed of a [`FirstRun`], the texts in the order a page
/// draws them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FirstRunDocument {
    pub says: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faults: Vec<String>,
    /// The leagues to pick from: those a character of the player's is in,
    /// or, with none, every league known.
    pub leagues: Vec<Offer>,
    /// The other leagues known, and the words they are folded under.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<Offer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more_says: Option<String>,
    /// The words of the button that looks them up; absent while a look-up
    /// is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_up: Option<&'static str>,
    /// The sync policy's revision as these are offered, 0 where none
    /// stands: what a click names ([`FirstRun::keep`]).
    pub revision: i64,
    /// The seconds to the next reading, while a look-up is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<u64>,
}

/// One league to pick.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub realm: Realm,
    pub league: String,
    /// Its name as a player reads it, with the game or the platform where
    /// that is not Path of Exile on pc.
    pub name: String,
    /// What the player has there, as far as it is known.
    pub has: String,
    /// What the sync policy keeps of it, where it names it already: a
    /// click leaves that as it is, and it may be less than all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keeps: Option<String>,
}

impl Account {
    /// This account's first run, nothing looked up yet: opened read-only,
    /// and no daemon contacted.
    pub fn first_run(&self) -> Result<FirstRun, Fault> {
        Ok(FirstRun {
            state: State::Stands(Box::new(self.open_read_only()?)),
            open: Vec::new(),
            ended: Vec::new(),
            met: None,
        })
    }
}

/// Whether the store of `opened` holds a tab or a fetched character: any
/// place a refresh request could be answered in ([`Store::places_held`]),
/// a fetched character of no league among them.
///
/// [`Store::places_held`]: acquisition_store::Store::places_held
fn arrived(opened: &Opened) -> Result<bool> {
    for realm in Realm::ALL {
        if !opened.facts.places_held(realm.as_str())?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

impl FirstRun {
    fn over(&mut self, state: State) {
        self.state = state;
        self.open.clear();
    }

    /// Whether the first run stands, judged now. A store that cannot be
    /// read ends nothing and is the error.
    fn stands(&mut self) -> Result<bool> {
        if let State::Stands(opened) = &self.state
            && arrived(opened)?
        {
            self.over(State::Arrived);
        }
        Ok(matches!(self.state, State::Stands(_)))
    }

    /// Look the account's leagues and characters up, where the first run
    /// stands and no look-up is open. `click` is whether a person clicked
    /// for it, which alone opens the use door (C233); after a login the
    /// daemon that held it is asked, and one gone since is no fault.
    pub async fn look_up(&mut self, click: bool) {
        if !self.stands().unwrap_or(false) || !self.open.is_empty() {
            return;
        }
        self.ended.clear();
        self.met = None;
        if let Err(fault) = self.submitted(click).await {
            self.ended.push(Ended::Met(fault));
        }
    }

    async fn submitted(&mut self, click: bool) -> Result<(), Fault> {
        let State::Stands(opened) = &self.state else {
            return Ok(());
        };
        let account = &opened.account;
        let client = match click {
            true => Some(account.frontend.connect().await?),
            false => account.frontend.observe().await?,
        };
        let Some(mut client) = client else {
            return Ok(());
        };
        for (kind, realm, what) in LOOK_UPS {
            let params = realm.map_or_else(|| json!({}), |realm| json!({ "realm": realm }));
            let as_account = Some(account.id()?);
            let door = &account.frontend;
            let job_id =
                crate::jobs::submit(door, &mut client, kind, params, 0, as_account).await?;
            self.open.push(LookUp {
                job_id,
                what,
                watch: Watch::default(),
            });
        }
        Ok(())
    }

    /// One reading of the look-up's open jobs, on a connection of its own;
    /// with none open, nothing is contacted. A job is read no more once it
    /// ends, once its daemon is gone, which nothing here starts again, or
    /// once it is stranded under a halt as a wait judges one.
    pub async fn read(&mut self) {
        if self.open.is_empty() || !self.stands().unwrap_or(true) {
            return;
        }
        let State::Stands(opened) = &self.state else {
            return;
        };
        self.met = None;
        let mut client = match opened.account.frontend.observe().await {
            Ok(Some(client)) => client,
            Ok(None) => {
                let lost = self.open.drain(..).map(|job| Ended::Lost(job.what));
                self.ended.extend(lost);
                return;
            }
            // no later reading through this door could say more
            Err(gone @ (Fault::Updated | Fault::AnotherDaemon { .. })) => {
                self.open.clear();
                self.ended.push(Ended::Met(gone));
                return;
            }
            Err(fault) => {
                self.met = Some(fault);
                return;
            }
        };
        for mut job in std::mem::take(&mut self.open) {
            let read = match crate::jobs::reading(&mut client, job.job_id, None).await {
                Ok(read) => read,
                Err(Fault::Daemon(refused)) if refused.kind == ErrorKind::UnknownJob => {
                    self.ended.push(Ended::Lost(job.what));
                    continue;
                }
                Err(fault) => {
                    self.met = Some(fault);
                    self.open.push(job);
                    continue;
                }
            };
            let ended = match read.outcome {
                Some(Outcome::Success { .. }) => continue,
                Some(Outcome::Failure { error, .. } | Outcome::Skipped { reason: error }) => {
                    Ended::Failed(job.what, error)
                }
                Some(Outcome::Cancelled) => Ended::Cancelled(job.what),
                None => {
                    self.met = read.unread.or(self.met.take());
                    let now = std::time::Instant::now();
                    match job.watch.read(read.stranded, now) {
                        Some(halt) => Ended::Met(crate::jobs::halted(job.job_id, &halt, None)),
                        None => {
                            self.open.push(job);
                            continue;
                        }
                    }
                }
            };
            self.ended.push(ended);
        }
    }

    /// C168: a click on a league, `revision` the policy's as it was
    /// offered. Whether the first run still stands is judged here, before
    /// the write and in the one call that writes, so no caller writes
    /// without it: over, by a click before this one or by facts that
    /// arrived another way, it is refused and nothing is written. Else it
    /// is [`Account::keep_league`]'s answer or refusal, and either answer
    /// ends the first run.
    pub fn keep(&mut self, realm: Realm, league: &str, revision: i64) -> Result<Kept> {
        self.stands()?;
        let opened = match &self.state {
            State::Stands(opened) => opened,
            State::Picked => bail!(
                "a league was picked in this window already, so this click saved nothing and \
                 started nothing"
            ),
            State::Arrived => bail!(
                "tabs or characters of this account are on this computer already, so this click \
                 saved nothing and started nothing: the leagues to choose from are now those \
                 they are in"
            ),
        };
        let expect = Expect::or(Some(revision), Expect::Create);
        let kept = opened.account.keep_league(realm, league, expect)?;
        self.over(State::Picked);
        Ok(kept)
    }

    /// The first run as it stands, all a page is handed; none once it is
    /// over, and none where the store cannot be read, which the window's
    /// own ask says.
    pub fn document(&mut self, spelling: &dyn Spelling) -> Option<FirstRunDocument> {
        if !self.stands().ok()? {
            return None;
        }
        let State::Stands(opened) = &self.state else {
            return None;
        };
        let looking = !self.open.is_empty();
        let mut unread = Vec::new();
        // one read of the policy: what an offer says is kept is so at the
        // revision a click on it names
        let (revision, policy) = match PolicyRead::read(&opened.intent) {
            Ok(read) => (read.revision, read.policy),
            Err(e) => {
                unread.push(format!("What this account keeps could not be read: {e:#}"));
                (None, None)
            }
        };
        // a list that grew under the pointer would put one league where
        // another was: they are offered once the look-up is over
        let (leagues, more) = match looking {
            true => Default::default(),
            false => offers(opened, policy.as_ref()).unwrap_or_else(|e| {
                unread.push(format!("Your leagues could not be read: {e:#}"));
                Default::default()
            }),
        };
        let (leagues, more) = match leagues.is_empty() {
            true => (more, Vec::new()),
            false => (leagues, more),
        };
        let named = leagues.iter().chain(&more).any(|one| one.keeps.is_some());
        let (says, look_up) = match (looking, leagues.is_empty()) {
            (true, _) => (
                "Looking up your leagues and characters. This takes a moment, or longer where \
                 Path of Exile asks for a wait.",
                None,
            ),
            (false, true) => (
                "No league of this account is known here yet.",
                Some("Look up my leagues"),
            ),
            (false, false) => (
                "Pick a league to download every tab and character you have in it. That can take \
                 a while: what has arrived shows as it comes, and the download goes on to its end \
                 only while this window is open.",
                Some("Look again"),
            ),
        };
        let ended = self.ended.iter().map(|ended| match ended {
            Ended::Failed(what, why) => format!(
                "Your {what} could not be looked up: {}",
                login_spelled(why, spelling)
            ),
            Ended::Cancelled(what) => format!("The look-up of your {what} was cancelled."),
            Ended::Lost(what) => format!(
                "The look-up of your {what} was cut short: the daemon stopped before its end was \
                 read."
            ),
            Ended::Met(fault) => fault_words(fault, spelling),
        });
        let met = self.met.iter().map(|fault| fault_words(fault, spelling));
        let kept = match named {
            true => " A league set up before keeps what is said under it.",
            false => "",
        };
        Some(FirstRunDocument {
            says: format!("{says}{kept}"),
            faults: ended.chain(met).chain(unread).collect(),
            more_says: match more.len() {
                0 => None,
                1 => Some("1 other league".into()),
                n => Some(format!("{n} other leagues")),
            },
            leagues,
            more,
            look_up,
            revision: revision.unwrap_or(0),
            again: looking.then_some(match self.met {
                Some(_) => AGAIN_AFTER_A_FAULT,
                None => AGAIN,
            }),
        })
    }
}

/// The leagues a character of the account's is in, whether or not GGG's
/// list names them, and the others that list names: each the newest start
/// first, those with none known last, and what `policy` keeps of each it
/// names.
fn offers(opened: &Opened, policy: Option<&SyncPolicy>) -> Result<(Vec<Offer>, Vec<Offer>)> {
    let mut known: BTreeMap<(Realm, String), (Option<i64>, Vec<String>)> = BTreeMap::new();
    for entry in opened
        .facts
        .league_list()?
        .into_iter()
        .flat_map(|l| l.entries)
    {
        if let Some(realm) = Realm::parse(&entry.realm) {
            known.entry((realm, entry.id)).or_default().0 = entry.started_at;
        }
    }
    for row in opened.facts.characters(None, None)? {
        if let (Some(realm), Some(league)) = (Realm::parse(&row.realm), row.league) {
            known.entry((realm, league)).or_default().1.push(row.name);
        }
    }
    let mut known: Vec<_> = known.into_iter().collect();
    known.sort_by_key(|(_, (started, _))| std::cmp::Reverse(*started));
    let (theirs, others): (Vec<_>, Vec<_>) = known
        .into_iter()
        .partition(|(_, (_, characters))| !characters.is_empty());
    let offer = |((realm, league), (_, characters)): ((Realm, String), (_, Vec<String>))| Offer {
        name: match realm {
            Realm::Pc => league.clone(),
            Realm::Poe2 => format!("{league} (Path of Exile 2)"),
            console => format!("{league} ({console})"),
        },
        has: has(realm, &characters),
        keeps: policy.and_then(|p| p.league(realm, &league)).map(|entry| {
            let said = entry_said(realm, &league, entry, Some(&opened.facts)).join("; ");
            format!("set up before, and stays as it is: {said}")
        }),
        realm,
        league,
    };
    Ok((
        theirs.into_iter().map(offer).collect(),
        others.into_iter().map(offer).collect(),
    ))
}

/// `2 characters: Ana, Bo`, the first [`NAMED`] of them named.
fn has(realm: Realm, characters: &[String]) -> String {
    let named = characters[..characters.len().min(NAMED)].join(", ");
    let mut said = match characters.len() {
        // a list not fetched, or whose look-up failed, says nothing of them
        0 => "no character of yours known here".to_string(),
        1 => format!("1 character: {named}"),
        n if n > NAMED => format!("{n} characters: {named} and {} more", n - NAMED),
        n => format!("{n} characters: {named}"),
    };
    if !Family::Stashes.accepts(realm) {
        said.push_str("; the game shares only characters of Path of Exile 2, no stash tabs");
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands behind a lock a server's handler holds across its calls,
    /// so it and each call's future move between threads.
    #[test]
    fn a_first_run_and_its_calls_are_send() {
        fn send<T: Send>(_: &T) {}
        let _ = |first: &mut FirstRun| {
            send(&first.look_up(true));
            send(&first.read());
            send(first);
        };
    }
}
