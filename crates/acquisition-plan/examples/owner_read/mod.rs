//! What the owner's two examples share: their flags, the read of one
//! (realm, league)'s pricing snapshot from the owner's own store, and the
//! JSON on stdout with a summary on stderr.
//!
//! Flags: `--league <name>` (required); `--realm <pc|xbox|sony|poe2>`
//! (pc); `--provider <ggg|mock>` (ggg); `--account <selector>` (the sole
//! account, else exact username, name without discriminator, or uuid —
//! `acq accounts` lists them); `--dir <provider store dir>` (the
//! platform's, `acq daemon status` prints it).
//!
//! **What it reads.** The store and the account's annotations file
//! through their read-only doors (`Store::open_read_only` and
//! `Annotations::open_read_only_for`, C124: a read never migrates; the
//! busy timeout, since a daemon may be running), the annotations file
//! checked against the account's uuid; then one `pricing_snapshot` in
//! one transaction, the same read `acq price` and `acq shop render` make.
//! Each open is read-only and refuses a file at another schema version
//! than this build's. No fact and no row is written; no daemon is
//! contacted; nothing touches the network.

use std::io::Write;
use std::path::PathBuf;

use acquisition_protocol::realm::Realm;
use acquisition_store::{Annotations, Index, PricingSnapshot, Store, store_dir};
use anyhow::{Result, anyhow, bail};
use serde::Serialize;

/// Run `example`: `make`'s document of the snapshot to stdout, `summary`'s
/// words of it to stderr.
pub fn run<T: Serialize>(
    example: &str,
    make: impl FnOnce(PricingSnapshot) -> Result<T>,
    summary: impl FnOnce(&T) -> String,
) -> Result<()> {
    let usage = format!(
        "usage: cargo run -p acquisition-plan --example {example} -- --league <name> \
         [--realm pc] [--provider ggg] [--account <selector>] [--dir <provider store dir>] \
         > <file>.json"
    );
    let mut provider = "ggg".to_string();
    let mut dir: Option<PathBuf> = None;
    let mut account: Option<String> = None;
    let mut realm = "pc".to_string();
    let mut league: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .ok_or_else(|| anyhow!("{name} takes a value\n{usage}"))
        };
        match flag.as_str() {
            "--provider" => provider = value("--provider")?,
            "--dir" => dir = Some(PathBuf::from(value("--dir")?)),
            "--account" => account = Some(value("--account")?),
            "--realm" => realm = value("--realm")?,
            "--league" => league = Some(value("--league")?),
            "-h" | "--help" => {
                println!("{usage}");
                return Ok(());
            }
            other => bail!("unknown argument {other:?}\n{usage}"),
        }
    }
    let Some(league) = league else {
        bail!("--league is required\n{usage}");
    };
    let realm = Realm::parse(&realm)
        .ok_or_else(|| anyhow!("--realm {realm:?} is not a realm (pc, xbox, sony, poe2)"))?;
    let dir = dir.unwrap_or_else(|| store_dir(&provider));
    let index = Index::load(&dir)?;
    let entry = index.resolve(account.as_deref())?.clone();
    let Some(uuid) = entry.uuid.as_deref() else {
        bail!(
            "account {} has no recorded uuid; log in once with `acq auth`",
            entry.username
        );
    };
    let store = Store::open_read_only(&entry.facts_path(&dir))?;
    let annotations = Annotations::open_read_only_for(&dir, uuid)?;
    let document = make(store.pricing_snapshot(realm.as_str(), &league, &annotations)?)?;

    let mut out = std::io::stdout().lock();
    serde_json::to_writer(&mut out, &document)?;
    out.write_all(b"\n")?;
    out.flush()?;
    eprintln!("{}", summary(&document));
    Ok(())
}
