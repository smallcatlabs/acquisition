//! `acq` — the command-line frontend: clap and rendering over the
//! daemon protocol and the store's read API (C12).
//!
//! This file is the entry and its wiring: the command parsed, run, and
//! its failure said. `cli.rs` holds the command tree, `run.rs` the
//! dispatch, `terminal.rs` how a failure is said; each verb's module
//! renders its own answers.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

/// `print!` for every module below, over the standard library's: a
/// reader that closed stdout ends the command quietly, with the status a
/// shell gives any tool whose reader left ([`terminal::to_stdout`]),
/// where the library's own panics.
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::terminal::to_stdout(::std::io::Write::write_fmt(
            &mut ::std::io::stdout(),
            ::std::format_args!($($arg)*),
        ))
    };
}

/// `println!`, as [`print!`] is.
macro_rules! println {
    () => {
        print!("\n")
    };
    ($($arg:tt)*) => {
        $crate::terminal::to_stdout(::std::io::Write::write_fmt(
            &mut ::std::io::stdout(),
            ::std::format_args!("{}\n", ::std::format_args!($($arg)*)),
        ))
    };
}

mod auth_cmd;
mod cli;
mod daemon_cmd;
mod dash;
mod diagnose_cmd;
mod jobs_cmd;
mod leagues_cmd;
mod plan_cmd;
mod price_cmd;
mod printed;
#[cfg(test)]
mod real_scale_fixture;
mod reference_cmd;
mod run;
mod saved_cmd;
mod search_cmd;
mod shop_cmd;
mod store_cmd;
mod terminal;

use acquisition_client::client::{Client, DaemonError};
use acquisition_protocol::protocol::ErrorKind;
use acquisition_verbs::Fault;
use clap::Parser;

use crate::cli::Cli;
use crate::run::run;
use crate::terminal::{
    AlreadyReported, Terminal, failure_words, pasted_shell_hint, refuse_usage, report_failure,
};

/// Remember that this command started the daemon it talks to (C3).
pub(crate) fn note_spawn(client: &Client) {
    if client.spawned() {
        SPAWNED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Set when this command started the daemon it then talked to, so a
/// refusal for want of a login can say a daemon was started (C3).
static SPAWNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The refusal of a job verb that started a daemon and was then refused
/// for want of a login, saying so: the daemon stays until idle, and the
/// line names what shows and what ends it. The kind is kept for the JSON
/// document.
fn noting_the_spawn(e: anyhow::Error) -> anyhow::Error {
    if !SPAWNED.load(std::sync::atomic::Ordering::Relaxed) {
        return e;
    }
    let refusal = match e.chain().find_map(|c| c.downcast_ref::<Fault>()) {
        Some(Fault::Daemon(refusal)) => Some(refusal.clone()),
        Some(_) => None,
        None => DaemonError::find(&e).cloned(),
    };
    match refusal {
        Some(refusal) if refusal.kind == ErrorKind::NotLoggedIn => {
            anyhow::Error::from(Fault::Daemon(DaemonError {
                kind: refusal.kind,
                message: format!(
                    "{}; a daemon was started for this command and runs until idle — \
                     `acq daemon status` shows it, `acq daemon stop` ends it",
                    failure_words(&e)
                ),
            }))
        }
        _ => e,
    }
}

/// C213 — `acq` allocates through mimalloc, as `acq-mcp` and the desktop
/// window do: every allocation Rust code makes in this program, and none
/// a daemon it starts makes. A global allocator is a program's, and no
/// library crate links one. It reads the `MIMALLOC_*` variables of the
/// environment.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// The stack the command runs on, on every platform. The command tree
/// clap builds is one function whose frame, unoptimised, is over half a
/// megabyte, and a refusal builds the tree again beneath the verb that
/// refuses: more than the megabyte a Windows program's first thread has,
/// where Linux and macOS give theirs eight. So the command runs on a
/// thread of its own with the eight, whatever the first thread was given.
const COMMAND_STACK: usize = 8 * 1024 * 1024;

fn main() {
    let ran = std::thread::Builder::new()
        // a panic's report still names the thread `main`
        .name("main".into())
        .stack_size(COMMAND_STACK)
        .spawn(command)
        .unwrap_or_else(|e| {
            eprintln!("Error: acq could not start the thread its command runs on: {e}");
            std::process::exit(1);
        })
        .join();
    if let Err(panic) = ran {
        std::panic::resume_unwind(panic);
    }
}

#[tokio::main]
async fn command() {
    let cli = Cli::try_parse().unwrap_or_else(|e| refuse_usage(e));
    let json = cli.json;
    if let Err(e) = run(cli).await.map_err(noting_the_spawn) {
        if e.downcast_ref::<AlreadyReported>().is_none() {
            report_failure(&e, json, &Terminal::this_command());
        }
        if !json && let Some(hint) = pasted_shell_hint() {
            eprintln!("{hint}");
        }
        std::process::exit(1);
    }
}
