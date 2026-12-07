//! The trade catalogue (C113, `decisions/trade.md`): one row per clause
//! the site's query can carry, with its status, the text it lands as and
//! the note the report prints — what the translation reads
//! ([`super::translate`]) and `--describe trade` prints.
//!
//! # As built
//!
//! - **The table is `reference/trade-catalogue-v1.toml`**, a reference
//!   table as the crate's doc states one ([`catalogue`]), written by hand.
//!   The file's header says what a row means; this loader holds it to that.
//! - **The loader's own checks**: the version ([`CATALOGUE_VERSION`]) and
//!   the dates of the two captures it
//!   was written from, the stat table's among them
//!   ([`stats::STAT_TABLE_VERSION`]); every key once and in the shape the
//!   header gives; a status of the four, a shape of the five; a note
//!   beside every clause that runs as ambiguous or is unsupported, and
//!   none empty; nothing landed by a clause that does not run; every
//!   placeholder one the translation fills ([`PLACEHOLDERS`]), and none
//!   inside quotes, where the printer's quoting of its value cannot reach,
//!   a row's other reading's among them ([`READING_PLACEHOLDERS`]),
//!   which an ambiguous row alone carries (C119); a `lacked` and each
//!   value of `max_zero` ([`MaxZero`]) only on the rows the header allows
//!   them, and `prefixes` on a row landing one term of `{value}`; every
//!   field named written in the row's text, and **every field named one this
//!   build knows** — a field of the language, a property field
//!   (`properties.rs`, C114), a computed value, or the `is:` word — so a
//!   catalogue naming a field the build lacks is a build defect, said
//!   here, on the build that writes the fields. The corpus never loads
//!   the catalogue, so an ordinary search neither pays for it nor fails by
//!   it.
//! - **That every site filter, stat category and group type has a row**
//!   is the captures' to say, and `tests/trade_catalogue.rs` walks them.
//! - **The version is the report's**, beside the stat table's: only an
//!   answer that translated a site search cites it (`answer.rs`).

use std::collections::HashSet;
use std::sync::LazyLock;

use serde::Deserialize;

use super::stats;
use crate::sockets::SOCKET_WORDS;

/// The catalogue this build ships, verbatim (the reviewed file).
pub const CATALOGUE_TOML: &str = include_str!("../../reference/trade-catalogue-v1.toml");

/// The catalogue version this build expects and every basis that reads it
/// cites. A file stamped otherwise is a build defect.
pub const CATALOGUE_VERSION: u32 = 1;

/// The date of the filters capture the catalogue was written from
/// (`search/trade-query/data/filters-2026-11-17.json`).
pub const FILTERS_CAPTURE: &str = "2026-11-17";

/// The filters capture itself, shipped: the trade site's
/// `api/trade/data/filters` as the owner captured it in a browser on
/// [`FILTERS_CAPTURE`] (C79, a governed surface; `SURFACES.md`, the
/// trade-site row), copied verbatim from its evidence row in
/// `search/trade-query/MANIFEST.md`, whose sha256 a test holds it to.
/// No script generates it: a new capture is the owner's, and the copy
/// moves with it. Read by `acq web`'s search form (C139), a control per
/// filter.
pub const FILTERS_JSON: &str = include_str!("../../reference/trade-filters-2026-11-17.json");

/// What a row's `lands` may be filled with (the file's header): each a
/// part of a clause the translation reads (`translate.rs`, which fills
/// every one).
/// The socket words' keys stand in the table's order (`sockets.rs`).
pub const PLACEHOLDERS: [&str; 5 + SOCKET_WORDS.len()] = {
    let mut out = [""; 5 + SOCKET_WORDS.len()];
    out[0] = "value";
    out[1] = "text";
    out[2] = "option";
    let mut i = 0;
    while i < SOCKET_WORDS.len() {
        out[3 + i] = SOCKET_WORDS[i].key;
        i += 1;
    }
    out[3 + SOCKET_WORDS.len()] = "bounds";
    out[4 + SOCKET_WORDS.len()] = "total";
    out
};

/// What a row's `other`, the clause's other reading (C119), may be filled
/// with beside a `lands` placeholder (the file's header): the clause's own
/// text, the line of the stat's forms no sum holds, its weighted sum with
/// its own line left out, and the band a bound on a defence at 20 %
/// quality puts at stake: the items inside it, and those outside it.
pub const READING_PLACEHOLDERS: [&str; 5] = ["term", "forms", "without", "inside", "outside"];

/// A clause's status when it runs (C113). `disabled`, the fifth, is the
/// site's own mark on a clause, never a row's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Disposition {
    Exact,
    Ambiguous,
    Unsupported,
    ListingOnly,
}

impl Disposition {
    const ALL: [(&'static str, Disposition); 4] = [
        ("exact", Disposition::Exact),
        ("ambiguous", Disposition::Ambiguous),
        ("unsupported", Disposition::Unsupported),
        ("listing_only", Disposition::ListingOnly),
    ];

    /// The word the file and the report spell it with.
    pub fn word(self) -> &'static str {
        Disposition::ALL
            .iter()
            .find(|(_, d)| *d == self)
            .map_or("", |(w, _)| w)
    }

    /// Whether a clause of this status runs.
    pub fn runs(self) -> bool {
        matches!(self, Disposition::Exact | Disposition::Ambiguous)
    }
}

/// The site's control for a filter, as the filters capture shapes it.
pub const SHAPES: [&str; 5] = ["option", "input", "minmax", "sockets", "minmax_option"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    filters: String,
    stats: String,
    #[serde(rename = "row", default)]
    rows: Vec<RowIn>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RowIn {
    key: String,
    text: Option<String>,
    shape: Option<String>,
    disposition: String,
    lands: Option<String>,
    #[serde(default)]
    fields: Vec<String>,
    lacked: Option<String>,
    max_zero: Option<String>,
    #[serde(default)]
    prefixes: Vec<String>,
    note: Option<String>,
    says: Option<String>,
    other: Option<String>,
}

/// One clause of the site's query, as the catalogue states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    /// The site's own label for it, where it has one.
    pub text: Option<String>,
    pub shape: Option<String>,
    pub disposition: Disposition,
    /// The text it becomes, with its placeholders.
    pub lands: Option<String>,
    pub fields: Vec<String>,
    /// An item lacking the row's one field meets a maximum alone (the
    /// file's header: `lacked = "meets_maximum"`).
    pub lacked_meets_maximum: bool,
    /// The lack read past was asked of the site at a maximum of 0 alone,
    /// and is open above it (`lacked = "meets_maximum_open_above_zero"`).
    pub lacked_open_above_zero: bool,
    /// How the site reads a `max` of 0 on the filter, where the row says
    /// (the file's header: `max_zero`); none where it is compared as
    /// written.
    pub max_zero: Option<MaxZero>,
    /// Words the clause's value is read under too, each written before
    /// it, the row's text one term of alternatives (the file's header:
    /// `prefixes`); none for most rows.
    pub prefixes: Vec<String>,
    /// The row's evidence, its citations among it: the catalogue file's
    /// record, which neither the report nor `--describe trade` prints.
    pub note: Option<String>,
    /// What the report says beside the clause, in a reader's words: what
    /// it becomes and where it may part from the site, no citation (a
    /// reader meets the notes' records, `S26`, `t55`, a file's path, and
    /// cannot read them). Given wherever a note is.
    pub says: Option<String>,
    /// The clause's other reading, on an ambiguous row alone (C119): a
    /// fragment in the language with its placeholders, which the
    /// translation fills where the clause has the shape the reading was
    /// asked for, and the answer counts what it would add and drop.
    pub other: Option<String>,
}

/// A `max` of 0 as the site reads it on a filter, one value of a row's
/// `max_zero` (the file's header holds the table, each value's row and
/// what the translation makes of it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaxZero {
    /// `no_bound`: the `max` is no bound, dropped before the clause's
    /// bounds are read.
    NoBound,
    /// `maximum_alone`: the `max` bounds, and a `min` beside it is left
    /// out.
    MaximumAlone,
    /// `unlinked`: the `max` is no two sockets linked, the item's largest
    /// link group one socket at most.
    Unlinked,
}

impl MaxZero {
    const ALL: [(&'static str, MaxZero); 3] = [
        ("no_bound", MaxZero::NoBound),
        ("maximum_alone", MaxZero::MaximumAlone),
        ("unlinked", MaxZero::Unlinked),
    ];
}

/// The parsed, checked catalogue. Read-only; one per build.
#[derive(Debug)]
pub struct Catalogue {
    version: u32,
    rows: Vec<Row>,
}

/// Why a catalogue text is not a catalogue. Every arm names the offending
/// row so a reviewer can fix the file, not the loader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogueError {
    Parse(String),
    Version {
        found: u32,
        expected: u32,
    },
    /// A capture's date that is not the one this build's tables are of.
    Capture {
        which: &'static str,
        found: String,
        expected: &'static str,
    },
    NoRow,
    BadKey(String),
    DuplicateKey(String),
    UnknownDisposition {
        key: String,
        disposition: String,
    },
    UnknownShape {
        key: String,
        shape: String,
    },
    /// An ambiguous or unsupported clause with nothing for the report to
    /// say beside it.
    NoNote(String),
    /// A note with no reader's sentence beside it.
    NoSays(String),
    /// A text, a note or a landing given and empty.
    Empty {
        key: String,
        what: &'static str,
    },
    /// A clause that does not run, landing a text.
    LandsWithoutRunning(String),
    UnknownPlaceholder {
        key: String,
        placeholder: String,
    },
    /// A placeholder written inside quotes, where the printer's quoting of
    /// what fills it cannot reach.
    QuotedPlaceholder {
        key: String,
        placeholder: String,
    },
    /// An other reading on a row that is not ambiguous (C119).
    OtherNotAmbiguous(String),
    /// Fields named by a row that lands no text.
    FieldsWithoutLands(String),
    /// A field named that the row's text does not write.
    FieldNotLanded {
        key: String,
        field: String,
    },
    /// A field named that this build does not know.
    UnknownField {
        key: String,
        field: String,
    },
    /// A `lacked` that is not `meets_maximum`, or on a row whose text is
    /// not one field's bounds.
    Lacked(String),
    /// A `max_zero` that is none of its values, or on a row the value's
    /// reading does not fit.
    MaxZero(String),
    /// `prefixes` on a row whose text is not one term of `{value}`, or a
    /// prefix empty.
    Prefixes(String),
}

impl std::fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CatalogueError::Parse(e) => write!(f, "the trade catalogue does not parse: {e}"),
            CatalogueError::Version { found, expected } => write!(
                f,
                "the trade catalogue is version {found}; this build reads version {expected}"
            ),
            CatalogueError::Capture {
                which,
                found,
                expected,
            } => write!(
                f,
                "the trade catalogue is of the {which} capture of {found}; this build's is of {expected}"
            ),
            CatalogueError::NoRow => write!(f, "the trade catalogue has no row"),
            CatalogueError::BadKey(key) => write!(
                f,
                "the trade catalogue has the key {key:?}, which is not lowercase words of letters, digits and `_` joined by `.`, with one `=<option>` at most"
            ),
            CatalogueError::DuplicateKey(key) => {
                write!(f, "the trade catalogue has the key {key:?} twice")
            }
            CatalogueError::UnknownDisposition { key, disposition } => write!(
                f,
                "the trade catalogue gives {key:?} the status {disposition:?}, which is none of exact, ambiguous, unsupported, listing_only"
            ),
            CatalogueError::UnknownShape { key, shape } => write!(
                f,
                "the trade catalogue gives {key:?} the shape {shape:?}, which is none of {}",
                SHAPES.join(", ")
            ),
            CatalogueError::NoNote(key) => write!(
                f,
                "the trade catalogue gives {key:?} no note, which the report prints beside an ambiguous or unsupported clause"
            ),
            CatalogueError::NoSays(key) => write!(
                f,
                "the trade catalogue gives {key:?} a note and no `says`, the sentence the report prints in its place"
            ),
            CatalogueError::Empty { key, what } => {
                write!(f, "the trade catalogue gives {key:?} an empty {what}")
            }
            CatalogueError::LandsWithoutRunning(key) => write!(
                f,
                "the trade catalogue has {key:?} land a text, and a clause of its status never runs"
            ),
            CatalogueError::UnknownPlaceholder { key, placeholder } => write!(
                f,
                "the trade catalogue's {key:?} writes {{{placeholder}}}, which the translation does not fill"
            ),
            CatalogueError::QuotedPlaceholder { key, placeholder } => write!(
                f,
                "the trade catalogue's {key:?} writes {{{placeholder}}} inside quotes: a placeholder stands bare, and the translation quotes what fills it"
            ),
            CatalogueError::OtherNotAmbiguous(key) => write!(
                f,
                "the trade catalogue gives {key:?} an other reading, which an ambiguous row alone carries"
            ),
            CatalogueError::FieldsWithoutLands(key) => write!(
                f,
                "the trade catalogue names fields for {key:?}, which lands no text"
            ),
            CatalogueError::FieldNotLanded { key, field } => write!(
                f,
                "the trade catalogue names {field:?} for {key:?}, whose text does not write it"
            ),
            CatalogueError::UnknownField { key, field } => write!(
                f,
                "the trade catalogue names {field:?} for {key:?}, which this build does not know"
            ),
            CatalogueError::Lacked(key) => write!(
                f,
                "the trade catalogue gives {key:?} a `lacked`, which is `meets_maximum` or `meets_maximum_open_above_zero` on a row landing one field's `{{bounds}}` alone"
            ),
            CatalogueError::MaxZero(key) => write!(
                f,
                "the trade catalogue gives {key:?} a `max_zero`, which is `no_bound` or `unlinked` on a row of the shape `sockets`, or `maximum_alone` on a row landing one field's `{{bounds}}` alone"
            ),
            CatalogueError::Prefixes(key) => write!(
                f,
                "the trade catalogue gives {key:?} `prefixes`, which are words none empty on a row landing one term of `{{value}}` alone"
            ),
        }
    }
}

impl std::error::Error for CatalogueError {}

static CATALOGUE: LazyLock<Result<Catalogue, CatalogueError>> =
    LazyLock::new(|| Catalogue::parse(CATALOGUE_TOML));

/// The shipped catalogue, parsed and checked once.
pub fn catalogue() -> Result<&'static Catalogue, &'static CatalogueError> {
    CATALOGUE.as_ref()
}

/// A key as the header shapes it: lowercase words of letters, digits and
/// `_`, joined by `.`, and one `=<option>` after them at most, its option
/// a word of the same letters.
fn is_key(key: &str) -> bool {
    let word = |w: &str| {
        !w.is_empty()
            && w.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    let (path, option) = match key.split_once('=') {
        Some((path, option)) => (path, Some(option)),
        None => (key, None),
    };
    path.split('.').all(word) && option.is_none_or(word)
}

/// Whether this build knows a field the catalogue names: the `is:` word, a
/// computed value, or a field of the language — its own or the property
/// table's.
fn knows(field: &str) -> bool {
    if field == "is" {
        return true;
    }
    if let Some(name) = field.strip_prefix("pseudo.") {
        return matches!(crate::pseudo::lookup(name), Ok(Some(_)));
    }
    crate::bind::is_field(field)
}

/// The placeholders a text holds, `{bounds}` and its kin, in order; a brace
/// never closed is returned with its brace and the rest, which is none.
fn placeholders(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                out.push(&after[..close]);
                rest = &after[close + 1..];
            }
            None => {
                out.push(&rest[open..]);
                break;
            }
        }
    }
    out
}

/// The first placeholder a text writes inside a quoted string, where `\"`
/// and `\\` are the only escapes (`parse.rs`).
fn quoted_placeholder(text: &str) -> Option<&str> {
    let mut quoted = false;
    let mut escaped = false;
    for (at, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '{' if quoted => {
                let rest = &text[at + 1..];
                return Some(rest.find('}').map_or(rest, |close| &rest[..close]));
            }
            _ => {}
        }
    }
    None
}

/// Whether a text writes a field: its name, where no letter, digit, `_`
/// or `.` stands on either side.
fn writes(text: &str, field: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    text.match_indices(field).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + field.len()..].chars().next();
        !before.is_some_and(part) && !after.is_some_and(part)
    })
}

impl Catalogue {
    /// Parse and check a catalogue text. The shipped file goes through
    /// [`catalogue`]; this is the same path over any text, for the tests
    /// that pin what the loader refuses.
    pub fn parse(text: &str) -> Result<Catalogue, CatalogueError> {
        let file: File = toml::from_str(text).map_err(|e| CatalogueError::Parse(e.to_string()))?;
        if file.version != CATALOGUE_VERSION {
            return Err(CatalogueError::Version {
                found: file.version,
                expected: CATALOGUE_VERSION,
            });
        }
        if file.filters != FILTERS_CAPTURE {
            return Err(CatalogueError::Capture {
                which: "filters",
                found: file.filters,
                expected: FILTERS_CAPTURE,
            });
        }
        if file.stats != stats::STAT_TABLE_VERSION {
            return Err(CatalogueError::Capture {
                which: "stats",
                found: file.stats,
                expected: stats::STAT_TABLE_VERSION,
            });
        }
        if file.rows.is_empty() {
            return Err(CatalogueError::NoRow);
        }
        let mut keys: HashSet<String> = HashSet::new();
        let mut rows = Vec::with_capacity(file.rows.len());
        for row in file.rows {
            let key = row.key;
            if !is_key(&key) {
                return Err(CatalogueError::BadKey(key));
            }
            if !keys.insert(key.clone()) {
                return Err(CatalogueError::DuplicateKey(key));
            }
            let Some(disposition) = Disposition::ALL
                .iter()
                .find(|(word, _)| *word == row.disposition)
                .map(|(_, d)| *d)
            else {
                return Err(CatalogueError::UnknownDisposition {
                    key,
                    disposition: row.disposition,
                });
            };
            if let Some(shape) = &row.shape
                && !SHAPES.contains(&shape.as_str())
            {
                return Err(CatalogueError::UnknownShape {
                    key,
                    shape: shape.clone(),
                });
            }
            for (given, what) in [
                (&row.text, "text"),
                (&row.note, "note"),
                (&row.says, "says"),
                (&row.lands, "landing"),
                (&row.other, "other reading"),
            ] {
                if given.as_ref().is_some_and(|t| t.trim().is_empty()) {
                    return Err(CatalogueError::Empty { key, what });
                }
            }
            if matches!(
                disposition,
                Disposition::Ambiguous | Disposition::Unsupported
            ) && row.note.is_none()
            {
                return Err(CatalogueError::NoNote(key));
            }
            if row.note.is_some() && row.says.is_none() {
                return Err(CatalogueError::NoSays(key));
            }
            if !disposition.runs() && row.lands.is_some() {
                return Err(CatalogueError::LandsWithoutRunning(key));
            }
            if row.other.is_some() && disposition != Disposition::Ambiguous {
                return Err(CatalogueError::OtherNotAmbiguous(key));
            }
            for (text, reading) in [(&row.lands, false), (&row.other, true)] {
                let Some(text) = text else { continue };
                if let Some(placeholder) = placeholders(text).into_iter().find(|p| {
                    !PLACEHOLDERS.contains(p) && !(reading && READING_PLACEHOLDERS.contains(p))
                }) {
                    return Err(CatalogueError::UnknownPlaceholder {
                        placeholder: placeholder.to_string(),
                        key,
                    });
                }
                if let Some(placeholder) = quoted_placeholder(text) {
                    return Err(CatalogueError::QuotedPlaceholder {
                        placeholder: placeholder.to_string(),
                        key,
                    });
                }
            }
            match &row.lands {
                None if !row.fields.is_empty() => {
                    return Err(CatalogueError::FieldsWithoutLands(key));
                }
                None => {}
                Some(lands) => {
                    if let Some(field) = row.fields.iter().find(|f| !writes(lands, f)) {
                        return Err(CatalogueError::FieldNotLanded {
                            field: field.clone(),
                            key,
                        });
                    }
                }
            }
            if let Some(field) = row.fields.iter().find(|f| !knows(f)) {
                return Err(CatalogueError::UnknownField {
                    field: field.clone(),
                    key,
                });
            }
            let one_field = matches!(row.fields.as_slice(), [one] if row.lands.as_deref() == Some(format!("{one}{{bounds}}").as_str()));
            let (lacked_meets_maximum, lacked_open_above_zero) = match row.lacked.as_deref() {
                None => (false, false),
                Some("meets_maximum") if one_field => (true, false),
                Some("meets_maximum_open_above_zero") if one_field => (true, true),
                Some(_) => return Err(CatalogueError::Lacked(key)),
            };
            let max_zero = match row.max_zero.as_deref() {
                None => None,
                Some(word) => {
                    let value = MaxZero::ALL
                        .iter()
                        .find(|(w, _)| *w == word)
                        .map(|(_, v)| *v);
                    let fits = match value {
                        Some(MaxZero::NoBound | MaxZero::Unlinked) => {
                            row.shape.as_deref() == Some("sockets")
                        }
                        Some(MaxZero::MaximumAlone) => one_field,
                        None => false,
                    };
                    if !fits {
                        return Err(CatalogueError::MaxZero(key));
                    }
                    value
                }
            };
            // a prefix is written before the value in the row's one term,
            // whose alternatives the translation composes
            if !row.prefixes.is_empty() {
                let one_term = row.lands.as_deref().is_some_and(|l| {
                    placeholders(l) == ["value"] && !l.contains(char::is_whitespace)
                });
                if !one_term || row.prefixes.iter().any(|p| p.trim().is_empty()) {
                    return Err(CatalogueError::Prefixes(key));
                }
            }
            rows.push(Row {
                key,
                text: row.text,
                shape: row.shape,
                disposition,
                lands: row.lands,
                fields: row.fields,
                lacked_meets_maximum,
                lacked_open_above_zero,
                max_zero,
                prefixes: row.prefixes,
                note: row.note,
                says: row.says,
                other: row.other,
            });
        }
        Ok(Catalogue {
            version: file.version,
            rows,
        })
    }

    /// The version every basis that read the catalogue cites.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Every row, in the file's order.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// A row by its key, exact.
    pub fn row(&self, key: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.key == key)
    }
}
