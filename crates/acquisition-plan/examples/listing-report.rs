//! `listing-report` — our side of the site-as-the-oracle comparison:
//! one (realm, league)'s listing state from the owner's own store,
//! written to stdout as the whole `ListingReport` JSON — the report the
//! CLI resolves and then filters into its `status`, `list` and `show`
//! views (`--json` prints the view, never the whole) — **unredacted**:
//! the ids are the join key against the trade site's rows, and the names
//! read beside them. The owner redirects it
//! to a local file under `runs/` (gitignored); `tools/site-join.py` reads
//! it against the table `tools/site-listings.py` made. Nothing here is
//! shipped and nothing here is committed.
//!
//! ```sh
//! cargo run -p acquisition-plan --example listing-report -- --league Standard \
//!     > runs/site/listing-report-$(date +%F).json
//! ```
//!
//! The flags and what it reads are `owner_read`'s; the snapshot is resolved
//! by the one pure function (`listing::resolve`, C69).

mod owner_read;

use acquisition_plan::listing::{ListingReport, resolve};
use acquisition_protocol::realm::Realm;
use anyhow::{Context, Result};

/// The summary on stderr: the report's own counts, so the owner sees
/// what the file holds before the join reads it.
fn summary(r: &ListingReport) -> String {
    let c = &r.counts;
    let by = |m: &std::collections::BTreeMap<String, usize>| {
        m.iter()
            .map(|(k, n)| format!("{n} {k}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "{}{}: {} items in {} containers; game statements {}; effective {}; \
         {} priced tabs ({} public); {} residue; rows {} applied, {} unmatched, {} unreadable\n\
         unredacted: keep the file under runs/, never commit it",
        if r.header.realm == Realm::Pc {
            String::new()
        } else {
            format!("{}/", r.header.realm.as_str())
        },
        r.header.league,
        c.items,
        c.containers,
        by(&c.by_game_statement),
        by(&c.by_effective),
        c.priced_tabs,
        c.priced_tabs_public,
        c.residue,
        r.rows.applied,
        r.rows.unmatched.len(),
        r.rows.unreadable.len(),
    )
}

fn main() -> Result<()> {
    let report = |snapshot| resolve(&snapshot).context("resolving the listing state");
    owner_read::run("listing-report", report, summary)
}
