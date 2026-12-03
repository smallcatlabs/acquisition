//! `acq dash --json` — one snapshot of the daemon's `dashboard` request.
//!
//! Pure client: one request, printed whole. An observation (C10): it never
//! spawns or replaces the daemon it reads. The snapshot is its one form,
//! and the one frontend door to each policy's windows, the policyless and
//! degraded routes, the recent sends and the recent errors: `daemon
//! status` counts the policies and says the rails, and `jobs` the queue.

use acquisition_protocol::protocol::Request;
use anyhow::{Result, bail};

use crate::run::attach;

pub async fn run(cx: &crate::run::Ctx, json: bool) -> Result<()> {
    if !json {
        bail!(
            "the dashboard is a JSON snapshot — run `acq dash --json` for each rate-limit policy's windows, the recent sends and the recent errors; in words, `acq daemon status` says the daemon and the rails, and `acq jobs --watch` follows the queue"
        );
    }
    let mut client = attach(cx).await?;
    let resp = client.request(&Request::Dashboard {}).await?;
    println!("{}", serde_json::to_string_pretty(&resp)?);
    Ok(())
}
