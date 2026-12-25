//! `acqd` — the Acquisition daemon as its own executable (C1, C82). A
//! frontend spawns the `acqd` beside it (`acquisition-client`'s locator)
//! and the live drivers start it directly; nothing else does. It takes no
//! arguments: the environment (`README.md`, "Knobs") is the one door to
//! its knobs, so that a flag can never disagree with what the frontend
//! that spawned it read, and the socket is derived from the world (C112).
//! Nor a `--version`: `hello` gives both of its identities (C84), and a
//! file's own report could not vouch for the file. A refusal to start is
//! written to the daemon log, the only place a lazily spawned daemon's
//! stderr can reach anyone.

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        eprintln!(
            "acqd: the Acquisition daemon takes no arguments (got {:?}); it is started by the \
             frontend beside it (acq, acq-mcp) or by a driver, and configured by the environment \
             (README.md, Knobs)",
            args
        );
        std::process::exit(2);
    }
    // C88: the retired knob or an unknown provider word refuses the
    // daemon before it reads the environment for anything else.
    if let Err(e) = acquisition_protocol::provider::check_environment() {
        eprintln!("acqd: {e}");
        std::process::exit(2);
    }
    // Likewise a clock fixed to a value that is not whole seconds,
    // before the store stamps a time against it.
    if let Err(e) = acquisition_store::check_now() {
        eprintln!("acqd: {e}");
        std::process::exit(2);
    }
    acquisition_daemon::daemon::run().await
}
