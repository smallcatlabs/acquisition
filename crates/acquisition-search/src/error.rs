//! Authoring errors: what the language says when a text or a tree is not a
//! query (C91 — "an ambiguity the grammar defines is an error that shows
//! the readings"). Structured, with stable kinds (C47, C11): a frontend
//! prints `message` and `readings`, a test or an agent reads `kind`.

use serde::Serialize;

use crate::answer::Request;
use crate::corpus::Realm;

/// Stable kinds. Additive: a new kind is a new variant, never a rename.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// A word with no operator: never guessed, its readings shown.
    BareWord,
    /// `a b or c`, unparenthesised: both readings shown.
    MixedAndOr,
    /// A template typed with its numbers: any value, or that value.
    TemplateWithNumbers,
    /// `-#` in a quoted template: the sign is the number's (C90), so a
    /// negative value is asked for by a comparison. (`+#` is spelling, and
    /// is dropped.)
    SignedTemplate,
    /// A comparison, sort or sum names no slot on a template with several
    /// numbers, or with none (C92): the slots are listed.
    SlotMissing,
    /// A slot the quoted template does not have: `low` on a line that is
    /// not ranged, `arg3` on a template with two numbers. And a slot word
    /// where none is taken: on a computed value that is one number, and
    /// behind `has:`, which asks a ranged total's presence.
    SlotUnknown,
    /// A slot word outside a line's group: `"T" low>=15 high<=45`.
    SlotOutsideGroup,
    /// A slot word beside two rows of a mod named together: which row's
    /// number is never guessed, and each reading quotes one.
    SlotOfTwoRows,
    /// `realm:` — the realm is the scope, never a term (C96).
    RealmIsScope,
    /// `word(` that is no call of the language: `mod(`, `stat(`.
    UnknownCall,
    /// `holds( … )` with no bound.
    HoldsNeedsBound,
    /// `>`, `>=`, `<`, `<=` against something that is not a number.
    ComparisonNeedsNumber,
    /// A range under an operator other than `=`.
    RangeNeedsEquals,
    /// A quoted string that never closes.
    UnterminatedString,
    /// A backslash before anything but `"`, `\` or `n`.
    BadEscape,
    /// A group with nothing in it: `()`, `line()`.
    EmptyGroup,
    /// A member group inside a member group, or a term that belongs to the
    /// item inside one.
    NotInsideGroup,
    /// Anything else the grammar does not allow here.
    Unexpected,
    /// A tree that arrived as JSON and is not one the language can say.
    Tree,
    /// A query nested past [`crate::tree::MAX_DEPTH`], as text or as a
    /// tree (C109).
    TooDeep,
    /// A field, a flag, a line attribute or a `--describe` name the
    /// language does not know: near names offered, never a guess.
    UnknownName,
    /// A value outside a closed set: the legal values offered.
    UnknownValue,
    /// An operator or a value the named thing does not take: `ilvl:84`,
    /// `rarity>=rare`.
    OperatorMismatch,
    /// A `~` pattern that does not compile.
    BadPattern,
    /// A view the request cannot have: a key named twice, `--sum` with no
    /// count beside it, a crossed table of other than two keys, `--explain`
    /// beside a count or a sort; and a context that is no context.
    View,
    /// A path `--explain` was given that the query has no node at: the
    /// query's nodes are listed with their paths.
    NoSuchPath,
    /// What `--next` was given is no token an answer printed.
    Token,
    /// A construct of the language this build does not evaluate yet: an
    /// error of its own, never the unknown-name error, never undecided,
    /// never an empty answer (rule 1 of the crate).
    NotBuilt,
    /// A trade site input that does not decode — not a search URL, not
    /// an id, not the query JSON — or one the import refuses by name, a
    /// PoE2 URL (C113; `trade.rs`).
    Trade,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LanguageError {
    pub kind: ErrorKind,
    pub message: String,
    /// Byte offsets into the text, when the error came from a text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<(usize, usize)>,
    /// What the author may have meant, each a text the parser accepts.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub readings: Vec<String>,
}

impl LanguageError {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> LanguageError {
        LanguageError {
            kind,
            message: message.into(),
            span: None,
            readings: Vec::new(),
        }
    }

    pub(crate) fn with_readings(mut self, readings: Vec<String>) -> LanguageError {
        self.readings = readings;
        self
    }

    pub(crate) fn at(mut self, start: usize, end: usize) -> LanguageError {
        self.span.get_or_insert((start, end));
        self
    }
}

impl std::fmt::Display for LanguageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)?;
        for (i, reading) in self.readings.iter().enumerate() {
            write!(f, "{}{reading}", if i == 0 { " — " } else { " · " })?;
        }
        Ok(())
    }
}

impl std::error::Error for LanguageError {}

/// What a search or a show can fail with (C47, C11): an authoring error,
/// a scope the request cannot be run over, or the store's own failure.
#[derive(Debug)]
pub enum SearchError {
    Language(LanguageError),
    /// The scope or the item named, not the query: a stable kind, a
    /// message, and what may be asked instead.
    Scope {
        kind: &'static str,
        message: String,
        offers: Vec<Offered>,
    },
    Store(anyhow::Error),
}

/// One way on from a refusal (`search/LEDGER.md`, H5): what it says,
/// and — where that is a search — the request it is, for a caller that
/// sends requests and types nothing. Every reading is in the request's
/// words (C143, a shared refusal speaks the request's words, never a
/// frontend's flag): a whole search's says what the search is — `the
/// same request from its start` — and each surface spells the request
/// after it or in its place, a terminal as its command
/// (the CLI's `printed.rs`); a realm's is `realm pc`, a terminal adding its
/// flag after it ([`Offered::realm`]), and its request the search asked,
/// in that realm (the search's offers in each surface's terms).
#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    /// What the way on says, in the request's words: each offer's `says`
    /// on a surface that adds nothing, and never a refusal's `readings`,
    /// which are how what was typed could be read.
    pub reading: String,
    pub request: Option<Request>,
    /// Where the way on is `describe`, the names it is asked with — none
    /// for the index: a request each surface spells as its own.
    pub describe: Option<Vec<String>>,
    /// A realm offered where no request was at hand to put it in, and
    /// the account of the store that was read: the store's read knows
    /// the realms held and whose they are, and not what was asked
    /// ([`SearchError::asked_by`]).
    realm: Option<(Realm, String)>,
}

impl Offered {
    /// The realm this way on names, where it is a realm's: what a
    /// terminal spells `--realm` after the reading.
    pub fn realm(&self) -> Option<&str> {
        self.realm.as_ref().map(|(realm, _)| realm.as_str())
    }

    fn request(request: Request, reading: String) -> Offered {
        Offered {
            reading,
            request: Some(request),
            describe: None,
            realm: None,
        }
    }

    /// `describe` asked with `names`, the index where none, as the way on:
    /// `reading` what it answers.
    pub(crate) fn describing(names: Vec<String>, reading: impl Into<String>) -> Offered {
        Offered {
            reading: reading.into(),
            request: None,
            describe: Some(names),
            realm: None,
        }
    }
}

/// What a search over a store of `held` realms that names none is
/// refused in: the realms it may name, `offered`, each one a request the
/// build accepts, and where `narrowed`, that the request's places allow
/// no other (C204).
pub(crate) fn realm_needed_words(held: usize, offered: &[&Realm], narrowed: bool) -> String {
    let ones: Vec<&str> = offered
        .iter()
        .filter(|r| matches!(r, Realm::One(_)))
        .map(|r| r.as_str())
        .collect();
    let all = offered.iter().any(|r| **r == Realm::All);
    let named = match (ones.is_empty(), all) {
        (false, true) => format!("{}, or all", ones.join(" | ")),
        (false, false) => ones.join(" | "),
        (true, true) => "all".to_string(),
        (true, false) => {
            return format!(
                "this store holds {held} realms and a search names one in its scope, and no realm takes every place this one names: under all realms each place names its own realm, and under one realm every place is of it"
            );
        }
    };
    format!(
        "this store holds {held} realms and a search names one in its scope: {named}{}",
        match narrowed {
            true => ", which its places allow",
            false => "",
        }
    )
}

impl SearchError {
    /// A request refused by its scope or its shape, with no way on offered.
    pub fn scope(kind: &'static str, message: impl Into<String>) -> SearchError {
        SearchError::Scope {
            kind,
            message: message.into(),
            offers: Vec::new(),
        }
    }

    /// Ways on that are searches: each a request, beside what it is in
    /// the request's words.
    pub(crate) fn offering(mut self, requests: Vec<(Request, String)>) -> SearchError {
        if let SearchError::Scope { offers, .. } = &mut self {
            *offers = requests
                .into_iter()
                .map(|(request, reading)| Offered::request(request, reading))
                .collect();
        }
        self
    }

    /// The realms a search of `account`'s store may name, each read in
    /// the request's words (C143), and `all` after them, which the words
    /// name too.
    pub(crate) fn offering_realms(mut self, realms: &[String], account: &str) -> SearchError {
        if let SearchError::Scope { offers, .. } = &mut self {
            *offers = realms
                .iter()
                .map(|realm| Realm::One(realm.clone()))
                .chain([Realm::All])
                .map(|realm| Offered {
                    reading: format!("realm {}", realm.as_str()),
                    request: None,
                    describe: None,
                    realm: Some((realm, account.to_string())),
                })
                .collect();
        }
        self
    }

    /// The refusal as the answer to `request`: a realm offered becomes
    /// the request in that realm, naming the account as the request
    /// names it, else by the id of the store read, as every request an
    /// answer holds is: with a second account known a request naming none
    /// is refused. An offer is a request the build accepts: one that
    /// [`Request::check`] refuses — a realm a place of the request
    /// contradicts (C204) — is not offered, and a realm refusal's words
    /// name the realms offered ([`realm_needed_words`]).
    pub(crate) fn asked_by(mut self, request: &Request) -> SearchError {
        if let SearchError::Scope {
            kind,
            message,
            offers,
        } = &mut self
        {
            let before = offers.len();
            let held = offers
                .iter()
                .filter(|o| matches!(o.realm, Some((Realm::One(_), _))))
                .count();
            for offer in offers.iter_mut() {
                if let Some((realm, account)) = &offer.realm {
                    let mut asked = request.clone();
                    asked.scope.realm = Some(realm.clone());
                    // as the request names the account, else by the id of
                    // the store read, as an answer names it (#479)
                    asked.scope.account.get_or_insert_with(|| account.clone());
                    offer.request = Some(asked);
                }
            }
            offers.retain(|offer| {
                offer.realm.is_none() || offer.request.as_ref().is_some_and(|r| r.check().is_ok())
            });
            if *kind == "realm_needed" {
                let offered: Vec<&Realm> = offers
                    .iter()
                    .filter_map(|o| o.realm.as_ref().map(|(realm, _)| realm))
                    .collect();
                *message = realm_needed_words(held, &offered, offers.len() < before);
            }
        }
        self
    }

    pub(crate) fn store(e: anyhow::Error) -> SearchError {
        SearchError::Store(e)
    }

    /// The stable kind: an authoring error's own, a scope error's, or
    /// `store`.
    pub fn kind(&self) -> String {
        match self {
            SearchError::Language(e) => serde_json::to_value(e.kind)
                .ok()
                .and_then(|k| k.as_str().map(str::to_string))
                .unwrap_or_default(),
            SearchError::Scope { kind, .. } => kind.to_string(),
            SearchError::Store(_) => "store".to_string(),
        }
    }

    /// The failure as `--json` prints it (C11): `error`, `kind`, what
    /// the author may have meant as `readings` (a language error's query
    /// texts), and under `offers` each way on that is a request, as an
    /// answer's zero block holds one, beside what it `says` (its reading):
    /// a scope refusal's ways on are its offers alone.
    pub fn to_json(&self) -> serde_json::Value {
        let mut out = serde_json::json!({ "error": self.to_string(), "kind": self.kind() });
        match self {
            SearchError::Language(e) => {
                out["error"] = serde_json::json!(e.message);
                if !e.readings.is_empty() {
                    out["readings"] = serde_json::json!(e.readings);
                }
                if let Some((start, end)) = e.span {
                    out["span"] = serde_json::json!([start, end]);
                }
            }
            SearchError::Scope {
                message, offers, ..
            } => {
                out["error"] = serde_json::json!(message);
                let requests: Vec<_> = offers
                    .iter()
                    .filter_map(|o| o.request.as_ref().map(|request| (request, &o.reading)))
                    .map(|(request, says)| serde_json::json!({ "request": request, "says": says }))
                    .collect();
                if !requests.is_empty() {
                    out["offers"] = serde_json::json!(requests);
                }
            }
            SearchError::Store(_) => {}
        }
        out
    }
}

impl From<LanguageError> for SearchError {
    fn from(e: LanguageError) -> SearchError {
        SearchError::Language(e)
    }
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchError::Language(e) => write!(f, "{e}"),
            SearchError::Scope {
                message, offers, ..
            } => {
                write!(f, "{message}")?;
                for (i, offer) in offers.iter().enumerate() {
                    write!(f, "{}{}", if i == 0 { " — " } else { " · " }, offer.reading)?;
                }
                Ok(())
            }
            SearchError::Store(e) => write!(f, "{e:#}"),
        }
    }
}

impl std::error::Error for SearchError {}
