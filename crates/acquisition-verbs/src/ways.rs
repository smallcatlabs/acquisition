//! An answer carries its ways on (C53, text is a function of the JSON;
//! C143, a way on is a value each surface spells): where an answer tells
//! its reader what to do next, the way is in the answer's document as a
//! refusal's is ([`crate::refusal`]), so `--json` and the MCP get it
//! because it is there, and the text is made from it.
//!
//! Three kinds of way on, each with one home:
//!
//! - a request the reader sends as printed is an offer: `offers`, each
//!   `{request, says}`, made from a [`Way`] and spelled by the surface
//!   ([`Surface::request`]); it always runs as printed;
//! - an act only a person may take (a login, a daemon started) is `next`,
//!   one sentence;
//! - a way with a hole (a policy to write, a league to name) is words,
//!   the document's own sentence, never a request with a blank.
//!
//! An answer's keys are the refusal's, meaning the same: `offers` and
//! `next`, absent, never null, where it has none ([`Offered`]).

use acquisition_plan::listing::ListingReport;
use serde::Serialize;
use serde_json::Value;

use crate::refusal::{Surface, Way, offer};

/// An answer with its ways on beside its own keys: `offers`, each spelled
/// by the surface that answers, and `next`, a person's act; each absent
/// where the answer has none.
#[derive(Clone, Debug, Serialize)]
pub struct Offered<T> {
    #[serde(flatten)]
    pub answer: T,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

impl<T> Offered<T> {
    /// `answer` with `ways` as `surface` sends them, each a request the
    /// reader sends as printed; a way this surface sends no request for
    /// is left out, as a refusal's is.
    pub fn with(answer: T, ways: Vec<(Way, String)>, surface: &dyn Surface) -> Offered<T> {
        Offered {
            answer,
            offers: ways
                .iter()
                .filter_map(|(way, says)| offer(way, says, surface))
                .collect(),
            next: None,
        }
    }
}

/// `price status`'s ways on, as `account`: for a league whose facts hold
/// no items and whose rows all read, the refresh plan of that league,
/// which shows what a refresh would fetch. None on every other branch,
/// whose next step is still its text's own.
pub fn price_status(report: &ListingReport, account: &str) -> Vec<(Way, String)> {
    let h = &report.header;
    if report.counts.items > 0 || report.rows.unreadable_total > 0 {
        return Vec::new();
    }
    vec![(
        Way::RefreshPlan {
            account: account.to_string(),
            realm: h.realm,
            league: h.league.clone(),
        },
        format!(
            "what a refresh of {} {} would fetch",
            h.realm.as_str(),
            h.league
        ),
    )]
}
