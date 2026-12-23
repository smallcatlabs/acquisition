//! One league added to the stored sync policy, all of it: `acq policy
//! keep`, the command a click on a league in the desktop window is
//! (C232; [`crate::first`]). A policy's write replaces a realm whole, so the
//! realm is built from one read of the stored row and put over exactly that row
//! (`Account::put_policy`): a league written meanwhile is a conflict, never
//! lost (C35, C52).
//!
//! Rulings: `decisions/frontends.md`, `decisions/plans.md`.

use std::collections::BTreeMap;

use acquisition_plan::pricing::Expect;
use acquisition_plan::{
    LeaguePolicy, PolicyWrite, PutPolicyError, RealmPolicy, SYNC_POLICY_VERSION, Selection,
    SyncPolicy,
};
use acquisition_protocol::realm::{Family, Realm};
use acquisition_store::{
    AnnotationError, AnnotationRow, SYNC_POLICY_KEY, SYNC_POLICY_KIND, SYNC_POLICY_SCOPE, Store,
};
use serde::Serialize;
use serde_json::{Map, json};

use crate::fault::Fault;
use crate::frontend::{Account, PolicyWritten, policy_refused};
use crate::refusal::{Pointed, Way};
use crate::words::policy_said;

/// The age past which what a kept league holds is fetched again: a day.
const KEPT_FOR_SECONDS: u32 = 86_400;

/// What [`Account::keep_league`] did.
#[derive(Debug)]
pub enum Kept {
    /// The league was added: the policy write's receipt.
    Written(Box<PolicyWritten>),
    /// The policy named the league already.
    Stood(Box<PolicyStood>),
}

/// A keep of a league the policy named already: `written` null, since
/// nothing was, `note` that in words, `stands` the stored row, and `said`
/// what it keeps of the league, which may be less than all of it.
#[derive(Clone, Debug, Serialize)]
pub struct PolicyStood {
    pub written: (),
    pub note: String,
    pub said: Vec<String>,
    pub stands: AnnotationRow,
}

impl Account {
    /// Add `league` of `realm` to the sync policy: every tab, where the
    /// realm has tabs, and every character. A league the policy names
    /// already stands as it is, however little of it is kept: that is
    /// somebody's choice. `expect` is the revision the caller read, as
    /// [`Account::set_policy`] takes it, and is judged first. A keep
    /// refused for its revision offers the keep again at the one that
    /// stands; one over a policy this build cannot read writes nothing,
    /// whatever revision it names.
    pub fn keep_league(&self, realm: Realm, league: &str, expect: Expect) -> anyhow::Result<Kept> {
        let mut intent = self.intent()?;
        let stands = match intent.get(SYNC_POLICY_SCOPE, SYNC_POLICY_KEY, SYNC_POLICY_KIND) {
            Err(AnnotationError::Unreadable(row)) => {
                return Err(unreadable(row.revision, &row.fault, Vec::new()));
            }
            read => read.map_err(|e| Fault::Other(e.into()))?,
        };
        let policy = match stands
            .as_ref()
            .map(|row| (row, SyncPolicy::from_value(&row.value)))
        {
            None => None,
            Some((_, Ok(policy))) => Some(policy),
            Some((row, Err(why))) => {
                let show = Way::PolicyShow {
                    account: self.selector.clone(),
                    expand: false,
                };
                let ways = vec![(show, "the policy as it is stored".to_string())];
                return Err(unreadable(row.revision, &why.to_string(), ways));
            }
        };
        let revision = stands.as_ref().map(|row| row.revision);
        let named = match expect {
            Expect::Current => revision,
            Expect::Create => None,
            Expect::Exactly(named) => Some(named),
        };
        if named != revision {
            let current = stands.map(Box::new);
            let moved = PutPolicyError::Store(AnnotationError::Conflict { current });
            return Err(self.keep_refused(realm, league, moved));
        }
        if let (Some(row), Some(entry)) = (
            &stands,
            policy.as_ref().and_then(|p| p.league(realm, league)),
        ) {
            return Ok(Kept::Stood(Box::new(PolicyStood {
                written: (),
                note: format!(
                    "the sync policy (revision {}) names {realm} {league} already and stands as \
                     it is: nothing was written",
                    row.revision
                ),
                said: entry_said(realm, league, entry, self.facts().ok().as_ref()),
                stands: row.clone().aged(acquisition_store::now()),
            })));
        }
        let mut leagues = policy
            .and_then(|mut policy| policy.realms.remove(&realm))
            .map(|kept| kept.leagues)
            .unwrap_or_default();
        leagues.insert(
            league.to_string(),
            LeaguePolicy {
                tabs: Family::Stashes.accepts(realm).then_some(Selection::All),
                characters: Some(Selection::All),
                max_age_seconds: KEPT_FOR_SECONDS,
            },
        );
        let value = serde_json::to_value(policy_of(realm, leagues))?;
        self.put_policy(&mut intent, &value, stands, PolicyWrite::Merge)
            .map(|written| Kept::Written(Box::new(written)))
            .map_err(|e| self.keep_refused(realm, league, e))
    }

    /// A keep whose write was refused: for its revision, every write's
    /// conflict, offering the keep at the revision that stands, where a
    /// policy this build reads stands there or none does.
    fn keep_refused(&self, realm: Realm, league: &str, e: PutPolicyError) -> anyhow::Error {
        // the create-only words say to replace the policy, which a keep
        // never does
        let e = match e {
            PutPolicyError::Standing(row) => {
                let current = Some(row);
                PutPolicyError::Store(AnnotationError::Conflict { current })
            }
            e => e,
        };
        policy_refused(e, |revision, current| {
            let reads = current.is_some_and(|row| SyncPolicy::from_value(&row.value).is_ok());
            let says = match revision {
                None => "the same keep where no policy stands".to_string(),
                Some(r) if reads => {
                    format!("the same keep over revision {r}, the row as it stands")
                }
                Some(_) => return Vec::new(),
            };
            let way = Way::PolicyKeep {
                account: self.selector.clone(),
                realm,
                league: league.to_string(),
                if_revision: revision.unwrap_or(0),
            };
            vec![(way, says)]
        })
    }
}

/// What the policy keeps of one league it names, in a policy's words.
pub(crate) fn entry_said(
    realm: Realm,
    league: &str,
    entry: &LeaguePolicy,
    facts: Option<&Store>,
) -> Vec<String> {
    let alone = policy_of(realm, BTreeMap::from([(league.to_string(), entry.clone())]));
    policy_said(&alone, facts, false)
}

/// A policy of one realm's leagues.
fn policy_of(realm: Realm, leagues: BTreeMap<String, LeaguePolicy>) -> SyncPolicy {
    SyncPolicy {
        version: SYNC_POLICY_VERSION,
        realms: BTreeMap::from([(realm, RealmPolicy { leagues })]),
    }
}

/// A keep over a policy this build cannot read: there is nothing to add
/// a league to, so no revision named makes it land.
fn unreadable(revision: i64, why: &str, ways: Vec<(Way, String)>) -> anyhow::Error {
    Pointed {
        kind: "refused",
        message: format!(
            "the stored sync policy (revision {revision}) holds a value this build cannot read \
             ({why}), so no league can be added to it and nothing was written: a build that reads \
             it can add one, or a clear naming that revision removes it"
        ),
        ways,
        fields: Map::from_iter([("revision".to_string(), json!(revision))]),
    }
    .into()
}
