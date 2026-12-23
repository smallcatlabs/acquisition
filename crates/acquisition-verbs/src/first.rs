//! A new account's first league, with no terminal (a prototype): what a
//! window asks and shows between a login and the first items, and the
//! write its one click makes.
//!
//! [`Account::keep_league`] adds one league, all of it, to the stored sync
//! policy: `acq policy keep` at the terminal, a click on a league in the
//! window. It reads what stands, builds the realm's whole entry and hands
//! it to [`Account::set_policy`], the one writer (C35, C36, C52), at the
//! revision its caller read.
//!
//! [`FirstRun`] looks the account's leagues and characters up through the
//! daemon, as the jobs `acq leagues` and `acq characters` submit, and
//! offers the leagues they name. It is over for good once the store holds
//! a tab or a fetched character, or a league is picked. It contacts a
//! daemon (C233) as a login succeeds in the window, at a click on its
//! button, and at each reading while a look-up is open, and at no other
//! time, so a window left on it never holds off a daemon's idle exit.

use std::collections::BTreeMap;

use acquisition_client::client::Client;
use acquisition_plan::pricing::Expect;
use acquisition_plan::{
    LeaguePolicy, PolicyWrite, RealmPolicy, SYNC_POLICY_VERSION, Selection, SyncPolicy,
};
use acquisition_protocol::job::Outcome;
use acquisition_protocol::realm::{Family, Realm};
use acquisition_store::AnnotationRow;
use serde::Serialize;
use serde_json::json;

use crate::fault::Fault;
use crate::frontend::{Account, Opened, PolicyWritten};
use crate::leagues::PolicyRead;

/// How old what a kept league holds may be before an update fetches it
/// again, where nobody said: a day.
pub const KEPT_FOR_SECONDS: u32 = 86_400;

/// What [`Account::keep_league`] did.
pub enum Kept {
    /// The league was added: the one write receipt.
    Written(Box<PolicyWritten>),
    /// The policy names the league already, and stands as it was: an
    /// entry narrower than all of it is somebody's choice.
    Stood(Box<AnnotationRow>),
}

impl Account {
    /// Add `league` of `realm` to the sync policy, all of it: every tab,
    /// where the realm has tabs, and every character, each fetched again
    /// past [`KEPT_FOR_SECONDS`]. The realm's other leagues are written
    /// back as they stand, since a write replaces a realm whole (C36), and
    /// the write is at the revision they were read at, so nothing written
    /// meanwhile is lost. `expect` is [`Account::set_policy`]'s, and so is
    /// each refusal.
    pub fn keep_league(&self, realm: Realm, league: &str, expect: Expect) -> anyhow::Result<Kept> {
        let stands = self.policy()?;
        let policy = match &stands {
            Some(row) => SyncPolicy::from_value(&row.value).ok(),
            None => None,
        };
        let at = match (expect, &stands) {
            (Expect::Current, Some(row)) => Expect::Exactly(row.revision),
            (Expect::Current, None) => Expect::Create,
            (named, _) => named,
        };
        // only over the row the caller named: else the write's own refusal
        let named = match (at, &stands) {
            (Expect::Exactly(revision), Some(row)) => row.revision == revision,
            _ => false,
        };
        let entry = policy.as_ref().and_then(|p| p.league(realm, league));
        if let (true, Some(_), Some(row)) = (named, entry, stands) {
            return Ok(Kept::Stood(Box::new(row)));
        }
        let mut leagues = policy
            .and_then(|mut p| p.realms.remove(&realm))
            .map(|realm| realm.leagues)
            .unwrap_or_default();
        leagues.insert(
            league.to_string(),
            LeaguePolicy {
                tabs: Family::Stashes.accepts(realm).then_some(Selection::All),
                characters: Some(Selection::All),
                max_age_seconds: KEPT_FOR_SECONDS,
            },
        );
        let value = serde_json::to_value(SyncPolicy {
            version: SYNC_POLICY_VERSION,
            realms: BTreeMap::from([(realm, RealmPolicy { leagues })]),
        })?;
        let written = self.set_policy(&value, at, PolicyWrite::Merge)?;
        Ok(Kept::Written(Box::new(written)))
    }
}

/// The look-ups, each a job a terminal's `acq leagues` or `acq
/// characters` submits. The console realms are left out: each list is a
/// request, and the character list's limit is the tightest there is.
const LOOK_UPS: [(&str, Option<Realm>, &str); 3] = [
    ("leagues", None, "leagues"),
    ("characters", Some(Realm::Pc), "characters"),
    (
        "characters",
        Some(Realm::Poe2),
        "Path of Exile 2 characters",
    ),
];

/// A new account's way to its first league (the module doc).
pub struct FirstRun {
    /// The account's facts and intent; none once the first run is over.
    opened: Option<Opened>,
    /// The look-ups still open: the job, and what it looks up.
    open: Vec<(u64, &'static str)>,
    /// What went wrong, a line each, until the next look-up.
    faults: Vec<String>,
}

/// All a page is handed of a [`FirstRun`]. No text of it says a word of
/// the program's own for what it keeps or where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FirstRunDocument {
    pub says: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faults: Vec<String>,
    /// The words of the button that looks the leagues up, where nothing is
    /// being looked up and there is something left to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_up: Option<String>,
    /// The leagues to pick from, those with something of the player's.
    pub leagues: Vec<Offer>,
    /// The other leagues, and the words they are folded under.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<Offer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more_says: Option<String>,
    /// What stands as these are offered: a click names it, so a choice
    /// made elsewhere since is never written over. 0 where none stands.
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
    /// Its name as a player reads it, with the game where that is not
    /// Path of Exile.
    pub name: String,
    /// What the player has there.
    pub has: String,
}

impl Account {
    /// This account's first run, over at its first reading where the
    /// store holds anything.
    pub fn first_run(&self) -> Result<FirstRun, Fault> {
        Ok(FirstRun {
            opened: Some(self.open_read_only()?),
            open: Vec::new(),
            faults: Vec::new(),
        })
    }
}

impl FirstRun {
    /// Over for good: a league was picked.
    pub fn over(&mut self) {
        self.opened = None;
        self.open.clear();
    }

    /// Whether the first run stands, its end taken where the store holds a
    /// tab or a fetched character. A store that cannot be read is no first
    /// run: the window's own ask says why.
    fn stands(&mut self) -> bool {
        let holds = self.opened.as_ref().map(|opened| {
            let facts = &opened.facts;
            let tabs = Realm::ALL.iter().any(|realm| {
                !matches!(facts.leagues_held(realm.as_str()),
                          Ok(held) if held.iter().all(|league| league.tabs == 0))
            });
            tabs || !matches!(facts.characters(None, None),
                              Ok(rows) if rows.iter().all(|row| row.fetched_at.is_none()))
        });
        if holds == Some(true) {
            self.over();
        }
        self.opened.is_some()
    }

    /// Look up what the account has, where the first run stands and no
    /// look-up is open. `click` is whether a person clicked for it, which
    /// alone opens the use door (C233); a login that just succeeded asks
    /// the daemon that held it.
    pub async fn look_up(&mut self, click: bool) {
        if !self.stands() || !self.open.is_empty() {
            return;
        }
        self.faults.clear();
        if let Err(fault) = self.submitted(click).await {
            self.faults.push(fault.to_string());
        }
    }

    async fn submitted(&mut self, click: bool) -> Result<(), Fault> {
        let Some(opened) = &self.opened else {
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
            let id = crate::jobs::submit(
                &account.frontend,
                &mut client,
                kind,
                params,
                0,
                Some(account.id()?),
            )
            .await?;
            self.open.push((id, what));
        }
        Ok(())
    }

    /// One reading of the open look-ups; with none, nothing is contacted.
    pub async fn read(&mut self) {
        let Some(opened) = self.opened.as_ref().filter(|_| !self.open.is_empty()) else {
            return;
        };
        self.faults.clear();
        let client = match opened.account.frontend.observe().await {
            Ok(Some(client)) => client,
            // the jobs are the daemon's, which nothing here starts again
            gone => {
                self.open.clear();
                self.faults.push(match gone {
                    Err(fault) => fault.to_string(),
                    Ok(_) => "The look-up stopped before it was done.".into(),
                });
                return;
            }
        };
        self.reading(client).await;
    }

    async fn reading(&mut self, mut client: Client) {
        for (id, what) in std::mem::take(&mut self.open) {
            match crate::jobs::reading(&mut client, id, None).await {
                Ok(read) => match read.outcome {
                    None => {
                        self.open.push((id, what));
                        if let Some(halt) = read.stranded {
                            self.faults.push(halt);
                        }
                    }
                    Some(Outcome::Failure { error, .. }) => {
                        self.faults
                            .push(format!("Your {what} could not be looked up: {error}"));
                    }
                    Some(Outcome::Cancelled | Outcome::Skipped { .. }) => {
                        self.faults
                            .push(format!("The look-up of your {what} was stopped."));
                    }
                    Some(Outcome::Success { .. }) => {}
                },
                Err(fault) => {
                    self.open.push((id, what));
                    self.faults.push(fault.to_string());
                }
            }
        }
    }

    /// The first run as it stands; none once it is over.
    pub fn document(&mut self) -> Option<FirstRunDocument> {
        if !self.stands() {
            return None;
        }
        let opened = self.opened.as_ref()?;
        let looking = !self.open.is_empty();
        let (leagues, more, known) = match looking {
            true => (Vec::new(), Vec::new(), false),
            false => offers(opened).unwrap_or_default(),
        };
        let some = !leagues.is_empty() || !more.is_empty();
        let says = match (looking, some) {
            (true, _) => "Looking up your leagues and characters…",
            (false, true) => {
                "Pick a league. Everything you have in it is fetched from Path of Exile, which \
                 can take several minutes; what has arrived can be looked at meanwhile."
            }
            (false, false) => "Nothing has been looked up for this account yet.",
        };
        // all three answered, so another look would say the same
        let answered = known && self.faults.is_empty();
        // with nothing of the player's anywhere, no league is folded away
        let (leagues, more) = match leagues.is_empty() {
            true => (more, Vec::new()),
            false => (leagues, more),
        };
        Some(FirstRunDocument {
            says: says.into(),
            faults: self.faults.clone(),
            look_up: (!looking && !answered).then(|| match some {
                true => "Look again".into(),
                false => "Look up my leagues".into(),
            }),
            more_says: match more.len() {
                0 => None,
                1 => Some("1 more league".into()),
                n => Some(format!("{n} more leagues")),
            },
            leagues,
            more,
            revision: PolicyRead::read(&opened.intent)
                .ok()
                .and_then(|read| read.revision)
                .unwrap_or(0),
            again: looking.then_some(match self.faults.is_empty() {
                true => 1,
                false => 5,
            }),
        })
    }
}

/// The leagues with a character of the account's, then the others of the
/// league list, each the newest start first; and whether both the league
/// list and a character list are on record.
fn offers(opened: &Opened) -> anyhow::Result<(Vec<Offer>, Vec<Offer>, bool)> {
    let list = opened.facts.league_list()?;
    let mut names: BTreeMap<(Realm, String), Vec<String>> = BTreeMap::new();
    for row in opened.facts.characters(None, None)? {
        if let (Some(realm), Some(league)) = (Realm::parse(&row.realm), row.league) {
            names.entry((realm, league)).or_default().push(row.name);
        }
    }
    let known = list.is_some() && !names.is_empty();
    // (the league, its start where the list gives one, whether it is open)
    let listed = list.is_some();
    let mut every: Vec<((Realm, String), Option<i64>, bool)> = list
        .into_iter()
        .flat_map(|list| list.entries)
        .filter_map(|entry| {
            let realm = match &entry.realm {
                Some(realm) => Realm::parse(realm)?,
                None => Realm::Pc,
            };
            Some(((realm, entry.id), entry.started_at, true))
        })
        .collect();
    for at in names.keys() {
        if every.iter().all(|(league, ..)| league != at) {
            // the league list names no league of a realm it does not take
            let open = !listed || !Family::Leagues.accepts(at.0);
            every.push((at.clone(), None, open));
        }
    }
    every.sort_by_key(|(_, started, _)| std::cmp::Reverse(*started));
    let (mut leagues, mut more) = (Vec::new(), Vec::new());
    for (at, _, open) in every {
        let here = names.get(&at).map(Vec::as_slice).unwrap_or_default();
        let (realm, league) = at.clone();
        let mut has = characters(here);
        if !Family::Stashes.accepts(realm) {
            has.push_str("; the game shares no stash tabs of Path of Exile 2, only characters");
        }
        if !open {
            has.push_str("; no longer among the open leagues");
        }
        let offer = Offer {
            name: match realm {
                Realm::Pc => league.clone(),
                Realm::Poe2 => format!("{league} (Path of Exile 2)"),
                console => format!("{league} ({console})"),
            },
            realm,
            league,
            has,
        };
        match open && !here.is_empty() {
            true => leagues.push(offer),
            false => more.push(offer),
        }
    }
    Ok((leagues, more, known))
}

/// `2 characters: Ana, Bo`, three of them named.
fn characters(names: &[String]) -> String {
    let named = names.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    match names.len() {
        0 => "no characters".into(),
        1 => format!("1 character: {named}"),
        n if n > 3 => format!("{n} characters: {named} and {} more", n - 3),
        n => format!("{n} characters: {named}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands behind a lock a server's handler holds across its calls.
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
