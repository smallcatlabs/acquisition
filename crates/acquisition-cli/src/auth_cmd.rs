//! `auth`: the login flow and `auth status`'s text; and `accounts
//! forget`, a login's undoing.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::io::Write as _;
use std::time::Duration;

use acquisition_loopback::open_browser;
use acquisition_protocol::protocol::{KeyringOutcome, Response};
use acquisition_protocol::provider::GGG;
use acquisition_verbs::login::{self as flow, Standing};
use acquisition_verbs::onward::{self, Offered};
use anyhow::{Result, bail};
use serde_json::json;

use crate::run::{Ctx, connect};

/// The interactive login flow, over the one every frontend makes
/// (`acquisition_verbs::login`, C46): ask the daemon to start OAuth, hand
/// the URL to the browser, then poll how it stands until the flow
/// resolves. The wait is the daemon's, with no deadline of the CLI's own:
/// one once gave up while the daemon still registered the session. The
/// daemon bounds its browser wait (`ACQ_LOGIN_WITHIN`) and its profile
/// fetch; the credential recording that lands the login (its lock and the
/// keyring save) has no bound, a standing concern of the keyring's reach
/// (C148), so the loop ends with the flow's own result, a transport error,
/// or the user's interrupt.
pub(crate) async fn login(cx: &Ctx, no_browser: bool, json: bool) -> Result<()> {
    let mut client = connect(cx).await?;
    let url = flow::start(&mut client).await?;
    if json {
        // First of two JSON lines (the final auth status is the second), so
        // a scripted login can read the URL it must visit.
        println!("{}", json!({ "authorize_url": url }));
        std::io::stdout().flush().ok();
    } else {
        println!("To log in, open:\n\n  {url}\n");
    }
    if !no_browser {
        let started = open_browser(&url);
        if !json {
            println!("{}", flow::handed_words(started));
        }
    }
    if !json {
        println!("{}", flow::WAITING);
    }
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let (user, id, keyring, status) = match flow::standing(&mut client).await? {
            Standing::Pending => continue,
            Standing::Failed(words) => bail!(words),
            Standing::Done {
                user,
                id,
                keyring,
                status,
            } => (user, id, keyring, status),
        };
        let unopened = cx.frontend.open_once(&id).err();
        if json {
            print_auth(cx, &status, true)?;
        } else {
            println!("logged in as {user}");
            if let Some(warning) = flow::keyring_warning(&keyring) {
                println!("{warning}");
            }
        }
        if let Some(fault) = unopened {
            let refused = crate::terminal::failure_words(&fault.into());
            eprintln!("{}", flow::unopened_note(&user, &refused));
        }
        return Ok(());
    }
}

/// C237 (a person forgets an account): the account picked at the door, an
/// entry no request can name among those refused there, before a daemon is
/// reached (C3); then the verbs' forget and what still stands.
pub(crate) async fn forget(cx: &Ctx, json: bool) -> Result<()> {
    let account = cx.account()?;
    account.id()?;
    let mut client = connect(cx).await?;
    let forgotten = flow::forget(&account, &mut client).await?;
    if json {
        println!("{}", serde_json::to_string_pretty(&forgotten)?);
        return Ok(());
    }
    let file = |path: &Option<std::path::PathBuf>| match path {
        Some(path) => path.display().to_string(),
        None => "none in this store".to_string(),
    };
    println!(
        "forgot {} ({}): no longer listed on this computer, and nothing it held was deleted\n  \
         its items and their history: {}\n  its prices and sync policy: {}\n\
         it is listed again, over these files, when it signs in again",
        forgotten.forgot.username,
        keyring_said(forgotten.keyring),
        file(&forgotten.kept.facts),
        file(&forgotten.kept.intent),
    );
    Ok(())
}

/// What a logout or a forget says the keyring did (C144).
pub(crate) fn keyring_said(keyring: KeyringOutcome) -> &'static str {
    match keyring {
        KeyringOutcome::Cleared => "keyring entry cleared",
        KeyringOutcome::Off => "keyring off, nothing cleared",
        KeyringOutcome::Failed => "the keyring entry could not be cleared",
    }
}

pub(crate) fn print_auth(cx: &Ctx, status: &Response, json: bool) -> Result<()> {
    if json {
        if !matches!(status, Response::Auth { .. }) {
            bail!("unexpected response: {status:?}");
        }
        let document =
            Offered::plain(status).next(onward::auth_act(status).map(|act| cx.frontend.act(act)));
        println!("{}", serde_json::to_string_pretty(&document)?);
        return Ok(());
    }
    print!("{}", auth_text(status)?);
    Ok(())
}

/// What `auth status` says while the daemon's start
/// restores its sessions from the keyring (its keyring word `restoring`):
/// no session is live yet and none is lost.
pub(crate) const RESTORING_SESSIONS: &str =
    "restoring the sessions saved in the keyring — if a keychain prompt is open, answer it";

/// `auth status`'s text. While the daemon's start restores its sessions
/// from the keyring (its keyring word `restoring`), there is no session
/// yet and none is lost: the text says the restore is under way and that
/// a keychain prompt may be waiting, never "not logged in".
fn auth_text(status: &Response) -> Result<String> {
    use std::fmt::Write as _;
    let Response::Auth {
        logged_in,
        pending,
        keyring,
        provider,
        accounts,
        ..
    } = status
    else {
        bail!("unexpected response: {status:?}");
    };
    let mut out = String::new();
    if provider == GGG {
        writeln!(out, "provider: real GGG")?;
    }
    match (logged_in, pending) {
        (_, true) => writeln!(out, "login in progress (waiting on the browser)")?,
        (false, _) if keyring == "restoring" => writeln!(out, "{RESTORING_SESSIONS}")?,
        (false, _) => writeln!(out, "not logged in — run `acq auth`")?,
        (true, _) => {
            for a in accounts {
                let token = match a.access_expires_in_seconds {
                    Some(s) if s > 0 => {
                        format!(
                            "access token valid for ~{s}s (renewed on use; the login outlasts it)"
                        )
                    }
                    _ => "access token expired (renewed on next use; the login stands)".into(),
                };
                let kr = if a.keyring == "ok" {
                    String::new()
                } else {
                    format!("; keyring {}", a.keyring)
                };
                writeln!(out, "logged in as {}: {token}{kr}", a.username)?;
            }
        }
    }
    writeln!(out, "keyring: {keyring}")?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `auth status` while the daemon's start restores its sessions from
    /// the keyring: no session yet, and the text says the restore is
    /// under way, never that the user is logged out.
    #[test]
    fn auth_status_while_the_restore_reads_says_so() {
        let status = Response::Auth {
            logged_in: false,
            pending: false,
            login_ok: None,
            login_uuid: None,
            login_error: None,
            username: None,
            uuid: None,
            access_expires_in_seconds: None,
            keyring: "restoring".into(),
            provider: "mock".into(),
            accounts: Vec::new(),
        };
        let text = auth_text(&status).unwrap();
        assert_eq!(
            text,
            "restoring the sessions saved in the keyring — if a keychain prompt is open, answer it\nkeyring: restoring\n"
        );
        assert!(!text.contains("not logged in"), "{text}");
    }
}
