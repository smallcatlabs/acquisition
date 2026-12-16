//! The saved search (C167, user-scoped intent in a file of its own): the
//! verbs every frontend asks of the world's `user.db`, stated once here so
//! every frontend inherits one semantics (C46).
//!
//! - **The row.** Keyed on an id these verbs mint, twelve hex characters
//!   ([`mint`]); the value a name, the query as it was asked (C194, the
//!   row keeps its source: a text in the language, stored canonical
//!   (C104), or a site search as given, C113's third spelling, a JSON
//!   string stored as its object) and its scope, a realm or `all` (C96)
//!   and a membership. The id is
//!   the identity and the name a label: no write reads another row's
//!   name, nothing refuses a name, two live rows may carry one. The one
//!   place a shared name is noticed is opening by name, [`request_of`]
//!   and [`show`], refused as `ambiguous_saved_search`.
//! - **The documents.** [`list`] answers [`SavedSearches`], one object
//!   (C149), its rows ten unless `limit` or `expand` (C53) beside `total`,
//!   `left_out` and the file's `revision`; each row ([`SavedRow`]) its
//!   `id`, `name`, `text`, derived from the source at this read in the
//!   row's realm, `fidelity` where the source is a site search, `query`,
//!   the source as stored, `scope`, `revision`, provenance (C65), its
//!   times with their words (C163), and `request`, the search request it
//!   is, its query the source; a row whose source this build cannot read
//!   or translate has no `text` and carries `fault`, the language's
//!   refusal, and is refused when run; a row this build cannot read is
//!   named by its id, revision and fault, never dropped (C151). A version
//!   1 row, the text alone, reads as a text and is never rewritten by a
//!   read.
//! - **One write shape on every surface** ([`Set`], [`set`]): an optional
//!   id, an expectation ([`Expect`]) and the fields, each optional. No id
//!   and [`Expect::Create`] creates, a name and a query required; an id
//!   and [`Expect::Exactly`] reads the row at exactly that revision
//!   (`at_revision`, as `set_policy` reads its row) and merges the fields
//!   named over it, the write landing at that revision; an id and
//!   [`Expect::Current`] the same at the revision read, the human's
//!   default at a terminal, which guards against a write racing in
//!   between and nothing more; an id and [`Expect::Create`] the whole
//!   value, landing only where no live row stands at the id (a clear's
//!   undo). Every other pair is refused as `arguments`. The source is
//!   read with the language's reader in two moments: what the write names
//!   in the realm it names, before any file is opened; then the value the
//!   write lands, a source or a realm kept from the prior row among them,
//!   before the write. A site search's URL names its realm, which is the
//!   row's where the write names none; another realm beside it is the
//!   request's conflict (C143). A create's realm, where neither names one,
//!   is settled as `acq search` settles one (C96), over the realms held by
//!   the account the caller names, or, naming none, by every account
//!   known (`resolved_realm`).
//! - **The receipt** ([`SavedWritten`], spelled by
//!   [`crate::receipt::saved`]): `target`, `written`, `prior`, `revision`,
//!   and the `undo` that puts the prior back — a replace's a [`Set`] of
//!   the prior whole at the revision written, a create's its clear, a
//!   clear's a create of the prior whole at the id — or `no_undo` where
//!   the prior is a row this build could not read (C151).
//! - **The refusals**: `saved_search_not_found` (offering the list) and
//!   `ambiguous_saved_search` (the rows of the name, ten beside `total`
//!   and `left_out`, each offered by id); a stale revision is `conflict`
//!   with `revision` and `current` (C11), offered again at the revision
//!   that stands.

use acquisition_plan::pricing::Expect;
use acquisition_search::SearchError;
use acquisition_search::answer::{Membership, QueryInput, Request, Scope};
use acquisition_search::corpus;
use acquisition_search::trade::translate::Fidelity;
use acquisition_store::{
    AnnotationError, AnnotationRow, IntentValue as _, Provenance, SAVED_SEARCH_SCOPE, SavedQuery,
    SavedScope, SavedSearch, Selector, User, check_value,
};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::fault::Fault;
use crate::frontend::{Account, Frontend};
use crate::refusal::{self, Arguments, Pointed, Way};

/// The characters of an id: twelve lowercase hex digits.
pub const ID_LEN: usize = 12;

/// The kind's word in the user file.
const KIND: &str = <SavedSearch as acquisition_store::IntentValue>::KIND;

/// A saved search written: the one shape a write takes on every surface
/// (the module doc). `id` none is a create; the fields not named keep the
/// row's values as read at the revision the write names.
#[derive(Debug, Clone, PartialEq)]
pub struct Set {
    pub id: Option<String>,
    pub expect: Expect,
    pub name: Option<String>,
    /// The source: a text in the language, or a site search as given.
    pub query: Option<SavedQuery>,
    pub realm: Option<String>,
    pub membership: Option<String>,
}

impl Set {
    /// The whole value `saved` written at `id` under `expect`: what an
    /// undo and a re-aimed write send.
    fn whole(id: &str, saved: &SavedSearch, expect: Expect) -> Set {
        Set {
            id: Some(id.to_string()),
            expect,
            name: Some(saved.name.clone()),
            query: Some(saved.query.clone()),
            realm: Some(saved.scope.realm.clone()),
            membership: Some(saved.scope.membership.clone()),
        }
    }
}

/// One saved search as every document carries it: readable, or named by
/// its id and revision with the reason this build cannot read it (C151).
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum SavedRow {
    Read(Box<ReadRow>),
    Unreadable(UnreadRow),
}

impl SavedRow {
    pub fn id(&self) -> &str {
        match self {
            SavedRow::Read(row) => &row.id,
            SavedRow::Unreadable(row) => &row.id,
        }
    }

    pub fn revision(&self) -> i64 {
        match self {
            SavedRow::Read(row) => row.revision,
            SavedRow::Unreadable(row) => row.revision,
        }
    }

    /// The name, where this build can read it.
    pub fn name(&self) -> Option<&str> {
        match self {
            SavedRow::Read(row) => Some(&row.name),
            SavedRow::Unreadable(_) => None,
        }
    }
}

/// A saved search this build reads. Its `text` is derived at this read
/// from `query`, the source as stored (C194), with the translation's
/// `fidelity` for a site search; a source this build cannot read or
/// translate has no `text` and carries `fault`, the language's refusal,
/// and is refused when run.
#[derive(Clone, Debug, Serialize)]
pub struct ReadRow {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fidelity: Option<Fidelity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
    pub query: SavedQuery,
    pub scope: SavedScope,
    pub revision: i64,
    pub created_at: i64,
    /// C163: `created_at` in words at the answer's time.
    pub created_at_age: String,
    pub updated_at: i64,
    /// C163: `updated_at` in words at the answer's time.
    pub updated_at_age: String,
    /// The channel of the last write (C65).
    pub written_via: String,
    /// The last writer's claim, untrusted (C65).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// The search request the row is: its scope and its text, no account.
    pub request: Request,
}

/// A saved search this build cannot read (C151): its id, the revision a
/// clear or a write must name, and why.
#[derive(Clone, Debug, Serialize)]
pub struct UnreadRow {
    pub id: String,
    pub revision: i64,
    pub unreadable: String,
}

/// The saved searches listed (C149, C53): ten unless `limit` names more
/// or `expand` asks for all, readable ones by name then id, the
/// unreadable after them; `total` every row, `left_out` those not listed,
/// and the file's `revision`, read in the rows' one transaction.
#[derive(Clone, Debug, Serialize)]
pub struct SavedSearches {
    pub searches: Vec<SavedRow>,
    pub total: usize,
    pub left_out: usize,
    /// What lists them all: the request's `expand`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
    /// The user file's revision (C167): the sum every write raises.
    pub revision: i64,
}

/// What a write wrote (C78's receipt, [`crate::receipt::saved`]): the
/// row's id, the row now standing (none after a clear), the row before
/// (none on a create), and the revision the next write over it names.
#[derive(Clone, Debug, Serialize)]
pub struct SavedWritten {
    pub target: SavedTarget,
    pub written: Option<SavedRow>,
    pub prior: Option<SavedRow>,
    pub revision: i64,
    /// The prior's value, where this build reads it: what the undo puts
    /// back.
    #[serde(skip)]
    pub prior_value: Option<SavedSearch>,
}

/// What a saved search's write names: its id.
#[derive(Clone, Debug, Serialize)]
pub struct SavedTarget {
    pub id: String,
}

impl SavedWritten {
    /// What puts the prior back, with what the offer says; or why nothing
    /// does. A create's undo is its clear at the revision written; a
    /// replace's the prior whole at the revision written, so it undoes
    /// this write and not a later one; a clear's a create of the prior
    /// whole at the id, which recreates over the tombstone as a price's
    /// undo does. A prior this build cannot read has no value to put
    /// back (C151), nor has a prior this build would refuse as a write —
    /// a stored text the language does not read (a recovery write is
    /// offered only where it would pass the writer's own checks). No
    /// write reads another row's name, so no other prior is refused.
    pub fn undo(&self) -> Result<(Way, String), String> {
        let id = &self.target.id;
        match (&self.written, &self.prior, &self.prior_value) {
            (Some(written), None, _) => Ok((
                Way::SavedSearchClear {
                    id: id.clone(),
                    if_revision: written.revision(),
                },
                "undoes it".to_string(),
            )),
            (Some(written), Some(_), Some(prior)) => {
                match refused_as_written(&Set::whole(id, prior, Expect::Current)) {
                    None => Ok((
                        Way::SavedSearchSet(Box::new(Set::whole(
                            id,
                            prior,
                            Expect::Exactly(written.revision()),
                        ))),
                        "puts the prior back, whole".to_string(),
                    )),
                    Some(why) => Err(format!(
                        "the prior cannot be put back: this build would refuse it as a write ({why})"
                    )),
                }
            }
            (None, Some(_), Some(prior)) => {
                match refused_as_written(&Set::whole(id, prior, Expect::Current)) {
                    None => Ok((
                        Way::SavedSearchSet(Box::new(Set::whole(id, prior, Expect::Create))),
                        "puts it back (a create, which lands only where no saved search stands at \
                     its id; the row's count continues past the clear)"
                            .to_string(),
                    )),
                    Some(why) => Err(format!(
                        "the cleared search cannot be put back: this build would refuse it as a \
                     write ({why})"
                    )),
                }
            }
            (Some(_), Some(_), None) => {
                Err("the prior cannot be put back: this build cannot read it".to_string())
            }
            (None, Some(_), None) => {
                Err("the cleared search cannot be put back: this build cannot read it".to_string())
            }
            (None, None, _) => Err("nothing was written".to_string()),
        }
    }
}

/// The production mint: twelve hex characters from the system's
/// randomness, as the web mints its token; fallible, as that is.
pub fn mint() -> Result<String, String> {
    let mut bytes = [0u8; ID_LEN / 2];
    getrandom::fill(&mut bytes).map_err(|e| format!("no randomness for an id: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Whether `word` has an id's shape: twelve lowercase hex digits.
pub fn is_id(word: &str) -> bool {
    word.len() == ID_LEN
        && word
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Every saved search, listed (C53, C149).
pub fn list(
    frontend: &Frontend,
    limit: Option<usize>,
    expand: bool,
) -> anyhow::Result<SavedSearches> {
    let user = frontend.user()?;
    let (rows, revision) = rows(&user)?;
    let total = rows.len();
    let (searches, left_out) = acquisition_store::bound::bounded(rows, limit, expand);
    Ok(SavedSearches {
        searches,
        total,
        left_out,
        left_out_needs: (left_out > 0).then_some("expand"),
        revision,
    })
}

/// One saved search, by its id or its name.
pub fn show(frontend: &Frontend, id_or_name: &str) -> anyhow::Result<SavedRow> {
    let user = frontend.user()?;
    let (rows, _) = rows(&user)?;
    let row = resolve(rows, id_or_name, |id| Way::SavedSearchShow { id })?;
    Ok(row)
}

/// The search request a saved search is, by its id or its name: what
/// every `--saved` runs. `account`, where one is named, is the account a
/// refusal's offers run the row as. A row this build cannot read is
/// refused here, when run (C151).
pub fn request_of(
    frontend: &Frontend,
    id_or_name: &str,
    account: Option<&str>,
) -> anyhow::Result<Request> {
    let user = frontend.user()?;
    let (rows, _) = rows(&user)?;
    // a saved search is the world's (C167): its run repeats the account
    // as typed, selected or not
    let account = account.map(Selector::typed);
    match resolve(rows, id_or_name, |id| Way::SavedSearchRun {
        id,
        account: account.clone(),
    })? {
        SavedRow::Read(row) => match &row.fault {
            None => Ok(row.request),
            Some(fault) => Err(Pointed {
                kind: "refused",
                message: format!(
                    "saved search {} at revision {} asks what this build cannot read ({fault}); \
                     it is listed and cannot be run",
                    row.id, row.revision
                ),
                ways: vec![list_way(false)],
                fields: Map::new(),
            }
            .into()),
        },
        SavedRow::Unreadable(row) => Err(Pointed {
            kind: "refused",
            message: format!(
                "saved search {} at revision {} holds a value this build cannot read ({}); it \
                 is listed and cannot be run",
                row.id, row.revision, row.unreadable
            ),
            ways: vec![list_way(false)],
            fields: Map::new(),
        }
        .into()),
    }
}

/// Whose facts a create reads its realm from, where neither its realm
/// nor a site search's URL names one (#479: an account already resolved
/// is never resolved again by its words).
#[derive(Clone, Copy)]
pub enum Whose<'a> {
    /// The words a person or a request typed, or none, resolved at this
    /// write as every selection is (C51, C121).
    Typed(Option<&'a str>),
    /// An account a surface holds, its facts opened as they are: a page
    /// that resolved its account when it opened, whose name the index
    /// may since have given another.
    Held(&'a Account),
}

/// Write a saved search ([`Set`]'s rule, the module doc). `whose` is
/// the account a create resolves its realm over where neither `set.realm`
/// nor a site search's URL names one; `mint` makes a create's id, called
/// at most twice.
///
/// C194's door, in two moments: what the write names, its source read
/// in the realm it names, before any file is opened; then the value the
/// write lands, the source and the realm it keeps from the prior row
/// among them, read once more before the write.
pub fn set(
    frontend: &Frontend,
    whose: Whose<'_>,
    set: &Set,
    mint: &mut dyn FnMut() -> Result<String, String>,
) -> anyhow::Result<SavedWritten> {
    // every argument read before any file is opened
    let whole = set.name.is_some()
        && set.query.is_some()
        && set.realm.is_some()
        && set.membership.is_some();
    match (&set.id, set.expect) {
        (None, Expect::Create) => {
            if set.name.is_none() || set.query.is_none() {
                return Err(arguments(
                    "a new saved search names its name and its query: a text, or a site search"
                        .into(),
                ));
            }
        }
        (None, Expect::Exactly(_) | Expect::Current) => {
            return Err(arguments(
                "a revision names the saved search it replaces by its id; a new one names none"
                    .into(),
            ));
        }
        (Some(id), expect) => {
            check_id(id)?;
            if expect == Expect::Create && !whole {
                return Err(arguments(format!(
                    "a create at the id {id} names the whole search: its name, its query, its \
                     realm and its membership"
                )));
            }
            if expect != Expect::Create
                && set.name.is_none()
                && set.query.is_none()
                && set.realm.is_none()
                && set.membership.is_none()
            {
                return Err(arguments(format!(
                    "a write over {id} names what it changes: a name, a query, a realm or a \
                     membership"
                )));
            }
        }
    }
    if let Some(name) = &set.name
        && let Some(fault) = SavedSearch::name_fault(name)
    {
        return Err(arguments(format!("{fault}: {:?}", name.trim())));
    }
    let membership = set.membership.as_deref().map(membership_word).transpose()?;
    // the source named, read in the realm named; a URL's realm is the
    // row's where the write names none
    let named = set.query.as_ref().map(stored_form);
    let realm = match set.realm.as_deref().map(realm_word).transpose()? {
        Some(realm) => Some(realm),
        None => named.as_ref().and_then(url_realm),
    };
    let named = named
        .map(|query| as_stored(&query, realm.as_deref()))
        .transpose()?;
    let mut user = frontend.user()?;
    let via = Provenance::via(frontend.via);
    let now = acquisition_store::now();
    let Some(id) = &set.id else {
        let realm = match realm {
            Some(realm) => realm,
            None => resolved_realm(frontend, whose, set, now)?,
        };
        let value = SavedSearch {
            version: SavedSearch::VERSION,
            name: set.name.as_deref().unwrap_or_default().trim().to_string(),
            query: as_stored(
                &named.unwrap_or(SavedQuery::Text(String::new())),
                Some(&realm),
            )?,
            scope: SavedScope {
                realm,
                membership: membership.unwrap_or_else(|| "live".to_string()),
            },
        };
        let row = created(&mut user, &value, &via, mint)?;
        return Ok(written(&row.key.clone(), Some(row), None, None, now));
    };
    // the row the write replaces, read once: at exactly the revision
    // named, or at the revision read; none for a create at the id
    let (prior, expected) = match set.expect {
        Expect::Create => (None, None),
        Expect::Exactly(revision) => (
            Some(stood(
                user.at_revision(SAVED_SEARCH_SCOPE, id, KIND, revision),
                revision,
                id,
                |e| refused_write(e, id, set, now),
            )?),
            Some(revision),
        ),
        Expect::Current => match user.get(SAVED_SEARCH_SCOPE, id, KIND) {
            Ok(None) => return Err(not_found(id)),
            Ok(Some(row)) => match check_value::<SavedSearch>(&row.value) {
                Ok(value) => {
                    let revision = row.revision;
                    (Some(Prior::Read(Box::new(row), value)), Some(revision))
                }
                Err(e) => return Err(blind(id, row.revision, &e.to_string())),
            },
            Err(AnnotationError::Unreadable(row)) => {
                return Err(blind(id, row.revision, &row.fault));
            }
            Err(e) => return Err(Fault::Other(e.into()).into()),
        },
    };
    let kept = match &prior {
        Some(Prior::Read(_, value)) => Some(value),
        _ => None,
    };
    if matches!(prior, Some(Prior::Unread { .. })) && !whole {
        return Err(arguments(format!(
            "saved search {id} holds a value this build cannot read, so a write over it names \
             the whole search: its name, its query, its realm and its membership"
        )));
    }
    let realm = realm
        .or_else(|| kept.map(|v| v.scope.realm.clone()))
        .unwrap_or_default();
    // the value landed, read whole once more: a source kept from the
    // prior row is read in the realm the write lands
    let query = match named.or_else(|| kept.map(|v| v.query.clone())) {
        Some(query) => as_stored(&query, Some(&realm))?,
        None => SavedQuery::Text(String::new()),
    };
    let value = SavedSearch {
        version: SavedSearch::VERSION,
        name: set
            .name
            .as_deref()
            .map(|n| n.trim().to_string())
            .or_else(|| kept.map(|v| v.name.clone()))
            .unwrap_or_default(),
        query,
        scope: SavedScope {
            realm,
            membership: membership
                .or_else(|| kept.map(|v| v.scope.membership.clone()))
                .unwrap_or_default(),
        },
    };
    let row = user
        .put::<SavedSearch>(
            SAVED_SEARCH_SCOPE,
            id,
            &serde_json::to_value(&value)?,
            expected,
            &via,
        )
        .map_err(|e| refused_write(e, id, set, now))?;
    let (prior_row, prior_value) = match prior {
        Some(Prior::Read(row, value)) => (Some(row_of(*row, now)), Some(value)),
        Some(Prior::Unread { revision, fault }) => (
            Some(SavedRow::Unreadable(UnreadRow {
                id: id.clone(),
                revision,
                unreadable: fault,
            })),
            None,
        ),
        None => (None, None),
    };
    Ok(written(id, Some(row), prior_row, prior_value, now))
}

/// Clear a saved search at the revision named, or at the revision read
/// under [`Expect::Current`]; the clear's receipt names the prior and
/// its undo, the prior whole created again at the id.
pub fn clear(frontend: &Frontend, id: &str, expect: Expect) -> anyhow::Result<SavedWritten> {
    check_id(id)?;
    let mut user = frontend.user()?;
    let via = Provenance::via(frontend.via);
    let now = acquisition_store::now();
    let prior = match expect {
        Expect::Create => {
            return Err(arguments(
                "a clear names the revision it clears, or none for the revision that stands".into(),
            ));
        }
        Expect::Exactly(revision) => stood(
            user.at_revision(SAVED_SEARCH_SCOPE, id, KIND, revision),
            revision,
            id,
            |e| refused_clear(e, id, now),
        )?,
        Expect::Current => match user.get(SAVED_SEARCH_SCOPE, id, KIND) {
            Ok(None) => return Err(not_found(id)),
            Ok(Some(row)) => match check_value::<SavedSearch>(&row.value) {
                Ok(value) => Prior::Read(Box::new(row), value),
                Err(e) => return Err(blind(id, row.revision, &e.to_string())),
            },
            Err(AnnotationError::Unreadable(row)) => {
                return Err(blind(id, row.revision, &row.fault));
            }
            Err(e) => return Err(Fault::Other(e.into()).into()),
        },
    };
    let revision = match &prior {
        Prior::Read(row, _) => row.revision,
        Prior::Unread { revision, .. } => *revision,
    };
    let tombstone = user
        .delete(SAVED_SEARCH_SCOPE, id, KIND, revision, &via)
        .map_err(|e| refused_clear(e, id, now))?;
    let (prior_row, prior_value) = match prior {
        Prior::Read(row, value) => (row_of(*row, now), Some(value)),
        Prior::Unread { revision, fault } => (
            SavedRow::Unreadable(UnreadRow {
                id: id.to_string(),
                revision,
                unreadable: fault,
            }),
            None,
        ),
    };
    Ok(SavedWritten {
        target: SavedTarget { id: id.to_string() },
        written: None,
        prior: Some(prior_row),
        revision: tombstone,
        prior_value,
    })
}

// ---- the rows ---------------------------------------------------------------

/// A prior row as a write read it: readable, with its value; or a row
/// this build cannot read, its revision and why (C151).
enum Prior {
    Read(Box<AnnotationRow>, SavedSearch),
    Unread { revision: i64, fault: String },
}

/// The row a write naming a revision replaces, or the refusal the write
/// would raise: the conflict where another revision stands (C11).
fn stood(
    read: Result<AnnotationRow, AnnotationError>,
    revision: i64,
    id: &str,
    refuse: impl FnOnce(AnnotationError) -> anyhow::Error,
) -> anyhow::Result<Prior> {
    match read {
        Ok(row) => Ok(match check_value::<SavedSearch>(&row.value) {
            Ok(value) => Prior::Read(Box::new(row), value),
            Err(e) => Prior::Unread {
                revision: row.revision,
                fault: e.to_string(),
            },
        }),
        // the row at exactly the revision named, its value no JSON this
        // build reads: a write naming that revision replaces it (C151)
        Err(AnnotationError::Unreadable(row)) if row.revision == revision && row.key == id => {
            Ok(Prior::Unread {
                revision: row.revision,
                fault: row.fault,
            })
        }
        Err(e) => Err(refuse(e)),
    }
}

/// Every live row with the file's revision, from one transaction: the
/// readable by name then id, the unreadable after them by id.
fn rows(user: &User) -> Result<(Vec<SavedRow>, i64), Fault> {
    let listed = user
        .list(Some(SAVED_SEARCH_SCOPE), Some(KIND))
        .map_err(|e| Fault::Other(e.into()))?;
    let now = acquisition_store::now();
    let mut read = Vec::new();
    let mut unread = Vec::new();
    for row in listed.list.rows {
        match row_of_any(row, now) {
            SavedRow::Read(row) => read.push(row),
            SavedRow::Unreadable(row) => unread.push(row),
        }
    }
    for row in listed.list.unreadable {
        unread.push(UnreadRow {
            id: row.key,
            revision: row.revision,
            unreadable: row.fault,
        });
    }
    read.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    unread.sort_by(|a, b| a.id.cmp(&b.id));
    let rows = read
        .into_iter()
        .map(SavedRow::Read)
        .chain(unread.into_iter().map(SavedRow::Unreadable))
        .collect();
    Ok((rows, listed.revision))
}

/// A stored row as a document carries it, readable or named (C151).
fn row_of_any(row: AnnotationRow, now: i64) -> SavedRow {
    match check_value::<SavedSearch>(&row.value) {
        Ok(_) => row_of(row, now),
        Err(e) => SavedRow::Unreadable(UnreadRow {
            id: row.key,
            revision: row.revision,
            unreadable: e.to_string(),
        }),
    }
}

/// A row this build reads, its times said at `now` (C163).
fn row_of(row: AnnotationRow, now: i64) -> SavedRow {
    let Ok(value) = check_value::<SavedSearch>(&row.value) else {
        return row_of_any(row, now);
    };
    let request = request(&value);
    let (text, fidelity, fault) = match derived(&value) {
        Ok((text, fidelity)) => (Some(text), fidelity, None),
        Err(fault) => (None, None, Some(fault)),
    };
    SavedRow::Read(Box::new(ReadRow {
        id: row.key,
        name: value.name,
        text,
        fidelity,
        fault,
        query: value.query,
        scope: value.scope,
        revision: row.revision,
        created_at: row.created_at,
        created_at_age: acquisition_store::age::ago(now, Some(row.created_at)),
        updated_at: row.updated_at,
        updated_at_age: acquisition_store::age::ago(now, Some(row.updated_at)),
        written_via: row.written_via,
        actor: row.actor,
        request,
    }))
}

/// The search request a saved search is: its realm and membership, its
/// source as asked (C194); no account (a search names none until it is
/// run as one).
fn request(value: &SavedSearch) -> Request {
    Request {
        scope: Scope {
            account: None,
            realm: corpus::Realm::parse(&value.scope.realm).ok(),
            membership: Membership::parse(&value.scope.membership).unwrap_or_default(),
            // a saved search stores no places: its scope is a realm and a
            // membership (C204)
            places: Vec::new(),
        },
        query: input(&value.query),
        ..Request::default()
    }
}

/// A source as a request's query: a text, or a site search, never both.
fn input(query: &SavedQuery) -> QueryInput {
    match query {
        SavedQuery::Text(text) => QueryInput {
            text: Some(text.clone()),
            ..QueryInput::default()
        },
        SavedQuery::Trade(trade) => QueryInput {
            trade: Some(trade.clone()),
            ..QueryInput::default()
        },
    }
}

/// C194: the text a row runs, derived at this read in the row's realm,
/// with the translation's fidelity for a site search; or the language's
/// refusal, in its words.
fn derived(value: &SavedSearch) -> Result<(String, Option<Fidelity>), String> {
    let realm = corpus::Realm::parse(&value.scope.realm).map_err(|e| e.to_string())?;
    let read = input(&value.query)
        .read(Some(&realm))
        .map_err(|e| e.message)?;
    Ok((
        read.query.text(),
        read.translation.map(|translation| translation.fidelity),
    ))
}

/// A source in the form it is stored (C194): a text trimmed; a site
/// search's string trimmed, and one that is the query JSON as text its
/// object, so a pasted JSON and the form's envelope are one spelling.
fn stored_form(query: &SavedQuery) -> SavedQuery {
    match query {
        SavedQuery::Text(text) => SavedQuery::Text(text.trim().to_string()),
        SavedQuery::Trade(Value::String(word)) => {
            match serde_json::from_str::<Value>(word.trim()) {
                Ok(object @ Value::Object(_)) => SavedQuery::Trade(object),
                _ => SavedQuery::Trade(Value::String(word.trim().to_string())),
            }
        }
        SavedQuery::Trade(other) => SavedQuery::Trade(other.clone()),
    }
}

/// The realm a site search's URL names, which is the search's scope
/// (C113): none for a text, an id, JSON, or a source that does not read.
fn url_realm(query: &SavedQuery) -> Option<String> {
    match query {
        SavedQuery::Trade(_) => input(query)
            .read(None)
            .ok()
            .and_then(|read| read.realm)
            .map(|realm| realm.as_str().to_string()),
        SavedQuery::Text(_) => None,
    }
}

/// A source in its stored form, read in `realm` with the language's
/// reader: a text stored canonical (C104), a site search as given; an
/// authoring error or a source that does not translate is the
/// language's refusal (C143).
fn as_stored(query: &SavedQuery, realm: Option<&str>) -> anyhow::Result<SavedQuery> {
    let query = stored_form(query);
    let realm = realm.map(corpus::Realm::parse).transpose()?;
    let read = input(&query)
        .read(realm.as_ref())
        .map_err(SearchError::from)?;
    Ok(match query {
        SavedQuery::Text(_) => SavedQuery::Text(read.query.text()),
        trade => trade,
    })
}

/// A write's receipt over the row it wrote.
fn written(
    id: &str,
    row: Option<AnnotationRow>,
    prior: Option<SavedRow>,
    prior_value: Option<SavedSearch>,
    now: i64,
) -> SavedWritten {
    let written = row.map(|row| row_of(row, now));
    SavedWritten {
        target: SavedTarget { id: id.to_string() },
        revision: written.as_ref().map_or(0, SavedRow::revision),
        written,
        prior,
        prior_value,
    }
}

/// A create under a minted id: the mint called once, and once more where
/// its id met a live row; a second meeting is refused, so the mint is
/// called at most twice and never loops.
fn created(
    user: &mut User,
    value: &SavedSearch,
    via: &Provenance,
    mint: &mut dyn FnMut() -> Result<String, String>,
) -> anyhow::Result<AnnotationRow> {
    let value = serde_json::to_value(value)?;
    for attempt in 0..2 {
        let id = mint().map_err(|why| refused(format!("no id could be minted: {why}")))?;
        match user.put::<SavedSearch>(SAVED_SEARCH_SCOPE, &id, &value, None, via) {
            Ok(row) => return Ok(row),
            Err(
                AnnotationError::Conflict { current: Some(_) } | AnnotationError::Unreadable(_),
            ) if attempt == 0 => {}
            Err(
                AnnotationError::Conflict { current: Some(_) } | AnnotationError::Unreadable(_),
            ) => {
                break;
            }
            Err(e) => return Err(Fault::Other(e.into()).into()),
        }
    }
    Err(refused(
        "two minted ids were each taken by a saved search standing; nothing was written: try \
         again"
            .into(),
    ))
}

// ---- the refusals -------------------------------------------------------------

/// The one row `id_or_name` opens: the row of that id, else the one row
/// of that name, the two names compared trimmed (a name is one to
/// sixty-four characters once trimmed, and another writer may store one
/// padded); `saved_search_not_found` where none holds it, and
/// `ambiguous_saved_search` where several rows carry the name, each
/// offered by its id as `by_id` spells the way.
fn resolve(
    rows: Vec<SavedRow>,
    id_or_name: &str,
    by_id: impl Fn(String) -> Way,
) -> anyhow::Result<SavedRow> {
    let asked = id_or_name.trim();
    let mut named = Vec::new();
    for row in rows {
        if row.id() == asked {
            return Ok(row);
        }
        // trimmed on both sides, as a name is read; the stored value stands
        if row.name().map(str::trim) == Some(asked) {
            named.push(row);
        }
    }
    match named.len() {
        0 => Err(not_found(asked)),
        1 => Ok(named.remove(0)),
        total => {
            let (listed, left_out) = acquisition_store::bound::bounded(named, None, false);
            let mut ways: Vec<(Way, String)> = listed
                .iter()
                .map(|row| {
                    (
                        by_id(row.id().to_string()),
                        format!(
                            "the saved search {} named {asked}, at revision {}",
                            row.id(),
                            row.revision()
                        ),
                    )
                })
                .collect();
            if left_out > 0 {
                ways.push(list_way(true));
            }
            let mut fields = Map::new();
            fields.insert(
                "searches".into(),
                Value::Array(
                    listed
                        .iter()
                        .map(|row| json!({ "id": row.id(), "name": asked }))
                        .collect(),
                ),
            );
            fields.insert("total".into(), json!(total));
            fields.insert("left_out".into(), json!(left_out));
            Err(Pointed {
                kind: "ambiguous_saved_search",
                message: format!(
                    "{total} saved searches are named {asked}; open one by its id{}",
                    match left_out {
                        0 => String::new(),
                        n => format!(" ({n} more are left out of the ten offered)"),
                    }
                ),
                ways,
                fields,
            }
            .into())
        }
    }
}

/// The list, or every row of it: a refusal's way to the ids.
fn list_way(expand: bool) -> (Way, String) {
    (
        Way::SavedSearches { expand },
        match expand {
            false => "the saved searches, each with its id".to_string(),
            true => "every saved search, each with its id".to_string(),
        },
    )
}

/// No live row holds `asked` as its id or its name.
fn not_found(asked: &str) -> anyhow::Error {
    Pointed {
        kind: "saved_search_not_found",
        message: format!("no saved search has the id or the name {asked}"),
        ways: vec![list_way(false)],
        fields: Map::new(),
    }
    .into()
}

/// A write naming no revision over a row this build cannot read: never
/// replaced blind (C35, C151).
fn blind(id: &str, revision: i64, fault: &str) -> anyhow::Error {
    refused(format!(
        "saved search {id} holds a value this build cannot read (revision {revision}: {fault}); \
         a write naming that revision replaces it, and a clear naming it clears it"
    ))
}

/// The store's refusal of a write as the verbs say it: a revision that
/// moved is `conflict` with the revision that stands and the row as it
/// stands (C11), offered again over that revision; a create meeting a
/// row standing at its id is the same conflict, offering that row's show.
fn refused_write(e: AnnotationError, id: &str, set: &Set, now: i64) -> anyhow::Error {
    // the write again over the row that stands, merged as `set` merges:
    // offered only where it would pass the writer's own checks (a
    // recovery write is offered only where it would land), so never a
    // partial write over a row this build cannot read
    let standing = match &e {
        AnnotationError::Conflict { current: Some(row) } => {
            check_value::<SavedSearch>(&row.value).ok()
        }
        _ => None,
    };
    let mut again = set.clone();
    if let Some(standing) = &standing {
        again.name = again.name.or_else(|| Some(standing.name.clone()));
        again.query = again.query.or_else(|| Some(standing.query.clone()));
        again.realm = again.realm.or_else(|| Some(standing.scope.realm.clone()));
        again.membership = again
            .membership
            .or_else(|| Some(standing.scope.membership.clone()));
    }
    let passes = set.expect != Expect::Create && refused_as_written(&again).is_none();
    let ways = |revision: i64| {
        let show = (
            Way::SavedSearchShow { id: id.to_string() },
            format!("the saved search {id} as it stands"),
        );
        match passes {
            true => {
                let mut set = set.clone();
                set.expect = Expect::Exactly(revision);
                vec![(
                    Way::SavedSearchSet(Box::new(set)),
                    format!("the same write over revision {revision}, the row as it stands"),
                )]
            }
            false => vec![show],
        }
    };
    conflicted(e, id, now, ways)
}

/// Why the write `set` names, its fields whole, would be refused by this
/// build's own checks — a name, a realm, a membership or a source the
/// language does not read in that realm — or nothing: what a recovery
/// write is held to before it is offered. A field it does not name is
/// refused as missing.
fn refused_as_written(set: &Set) -> Option<String> {
    let (Some(name), Some(query), Some(realm), Some(membership)) =
        (&set.name, &set.query, &set.realm, &set.membership)
    else {
        return Some("it does not name the whole search".to_string());
    };
    if let Some(fault) = SavedSearch::name_fault(name) {
        return Some(fault);
    }
    if let Err(e) = membership_word(membership) {
        return Some(format!("{e:#}"));
    }
    let realm = match realm_word(realm) {
        Ok(realm) => realm,
        Err(e) => return Some(format!("{e:#}")),
    };
    as_stored(query, Some(&realm))
        .err()
        .map(|e| format!("{e:#}"))
}

/// [`refused_write`] for a clear: the same clear offered at the revision
/// that stands.
fn refused_clear(e: AnnotationError, id: &str, now: i64) -> anyhow::Error {
    conflicted(e, id, now, |revision| {
        vec![(
            Way::SavedSearchClear {
                id: id.to_string(),
                if_revision: revision,
            },
            format!("the same clear at revision {revision}, the row as it stands"),
        )]
    })
}

/// A write's store refusal: `conflict` with `revision` (null where no row
/// stands) and `current` where a row this build reads stands; any other
/// store failure a fault of its own.
fn conflicted(
    e: AnnotationError,
    id: &str,
    now: i64,
    ways: impl Fn(i64) -> Vec<(Way, String)>,
) -> anyhow::Error {
    let (revision, current) = match e {
        AnnotationError::Conflict { current: Some(row) } => (Some(row.revision), Some(*row)),
        AnnotationError::Conflict { current: None } => (None, None),
        AnnotationError::Unreadable(row) => (Some(row.revision), None),
        other => return Fault::Other(other.into()).into(),
    };
    let current =
        current.map(|row| serde_json::to_value(row_of_any(row, now)).unwrap_or(Value::Null));
    let (message, ways) = match revision {
        Some(revision) => (
            format!(
                "saved search {id} stands at revision {revision}, not the revision the write \
                 named: nothing was written"
            ),
            ways(revision),
        ),
        None => (
            format!("no saved search stands at {id}: nothing was written"),
            vec![list_way(false)],
        ),
    };
    refusal::conflict(message, revision, current, ways)
}

/// The realm a create names none of, settled as a search settles one
/// (C96) over the realms the facts hold, tabs or characters, live or
/// retired: the realms of the account held, or of the account named, or of the one account
/// known, or, among several known with none named, of every account
/// known, since a saved search is the world's and no account's (C167).
/// One realm held is taken; none held, or no account known, is `all`;
/// several are refused as `realm_needed`, each offered as the same
/// create over it and over `all`. Only which realms exist is read,
/// through the store's coverage (the corpus's own realm read), so a
/// create naming no account is never `ambiguous_account`; a name that
/// matches several accounts is, as it is everywhere (C121).
fn resolved_realm(
    frontend: &Frontend,
    whose: Whose<'_>,
    set: &Set,
    now: i64,
) -> anyhow::Result<String> {
    // each store's realms read, and the store dropped before the next
    // opens: a scan over every account holds one connection at a time
    let mut held = std::collections::BTreeSet::new();
    let realms_of = |account: &Account, held: &mut std::collections::BTreeSet<String>| {
        held.extend(
            account
                .facts()?
                .coverage(None, None, false, now)?
                .realms_held,
        );
        anyhow::Ok(format!("the facts of {}", account.entry.username))
    };
    let whose = match whose {
        Whose::Held(account) => realms_of(account, &mut held)?,
        Whose::Typed(words) => match frontend.account(words) {
            Ok(one) => realms_of(&one, &mut held)?,
            Err(Fault::NoAccounts { .. }) => return Ok(corpus::Realm::All.as_str().to_string()),
            Err(Fault::AmbiguousAccount { .. }) if words.is_none() => {
                let every = frontend.every_account()?;
                for account in &every {
                    held.extend(
                        account
                            .facts()?
                            .coverage(None, None, false, now)?
                            .realms_held,
                    );
                }
                format!("the facts of the {} accounts known", every.len())
            }
            Err(fault) => return Err(fault.into()),
        },
    };
    let held: Vec<String> = held.into_iter().collect();
    match held.as_slice() {
        [] => Ok(corpus::Realm::All.as_str().to_string()),
        [one] => Ok(one.clone()),
        several => {
            let ways = several
                .iter()
                .map(String::as_str)
                .chain([corpus::Realm::All.as_str()])
                .map(|realm| {
                    let mut set = set.clone();
                    set.realm = Some(realm.to_string());
                    (
                        Way::SavedSearchSet(Box::new(set)),
                        format!("the same search saved over {realm}"),
                    )
                })
                .collect();
            Err(Pointed {
                kind: "realm_needed",
                message: format!(
                    "this saved search names no realm, and {whose} hold {} realms: {}; a saved \
                     search runs over one realm, or all",
                    several.len(),
                    several.join(" | ")
                ),
                ways,
                fields: Map::new(),
            }
            .into())
        }
    }
}

/// A realm word as a search's scope reads it, refused in the search's
/// words (C143).
fn realm_word(word: &str) -> anyhow::Result<String> {
    Ok(corpus::Realm::parse(word)?.as_str().to_string())
}

/// A membership word as a search's scope reads it, refused in its words.
fn membership_word(word: &str) -> anyhow::Result<String> {
    match Membership::parse(word) {
        Some(membership) => Ok(membership.as_str().to_string()),
        None => Err(SearchError::Scope {
            kind: "membership_unknown",
            message: Membership::unknown(word),
            offers: Vec::new(),
        }
        .into()),
    }
}

/// An id is twelve hex characters, as the list prints it.
fn check_id(id: &str) -> anyhow::Result<()> {
    match is_id(id) {
        true => Ok(()),
        false => Err(arguments(format!(
            "{id:?} is no saved search's id: an id is twelve hex characters, as the list prints it"
        ))),
    }
}

fn arguments(message: String) -> anyhow::Error {
    Arguments(message).into()
}

fn refused(message: String) -> anyhow::Error {
    Pointed {
        kind: "refused",
        message,
        ways: Vec::new(),
        fields: Map::new(),
    }
    .into()
}

/// A site search as one word: its URL or id, or its query JSON as text.
pub fn trade_word(trade: &serde_json::Value) -> String {
    match trade {
        serde_json::Value::String(word) => word.clone(),
        other => other.to_string(),
    }
}

/// The CLI's `query_words` of a row as its JSON holds it: the one maker
/// of a row's query in words, the terminal's and the saved pages'.
pub fn query_said(row: &serde_json::Value) -> String {
    let word = |key: &str| row.get(key).and_then(serde_json::Value::as_str);
    match (word("text"), row.pointer("/query/trade")) {
        (Some(text), None) => text.to_string(),
        (Some(text), Some(_)) => format!(
            "{text}  (from a site search: {})",
            word("fidelity").unwrap_or_default()
        ),
        (None, _) => format!(
            "this build cannot read its query: {}",
            word("fault").unwrap_or_default()
        ),
    }
}
