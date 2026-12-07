//! `auth`: the login flow and `auth status`'s text.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::io::Write as _;
use std::time::Duration;

use acquisition_client::client::DaemonError;
use acquisition_loopback::open_browser;
use acquisition_protocol::protocol::{Request, Response};
use acquisition_protocol::provider::GGG;
use acquisition_verbs::Fault;
use anyhow::{Result, bail};
use serde_json::json;

use crate::run::{Ctx, connect};

/// The interactive login flow: ask the daemon to start OAuth, hand the URL to
/// the browser, then poll auth status until the flow resolves. The wait is
/// the daemon's, with no deadline of the CLI's own: one once gave up while
/// the daemon still registered the session. The daemon bounds its browser
/// wait (`ACQ_LOGIN_WITHIN`) and its profile fetch; the credential
/// recording that lands the login (its lock and the keyring save) has no
/// bound, a standing concern of the keyring's reach (C148), so the loop
/// ends with the flow's own result, a transport error, or the user's
/// interrupt.
pub(crate) async fn login(cx: &Ctx, no_browser: bool, json: bool) -> Result<()> {
    let mut client = connect(cx).await?;
    let url = match client.request(&Request::AuthStart {}).await? {
        Response::AuthUrl { authorize_url } => authorize_url,
        Response::Error { kind, message } => return Err(DaemonError { kind, message }.into()),
        other => bail!("unexpected response: {other:?}"),
    };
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
            println!("{}", handed_words(started));
        }
    }
    if !json {
        println!("waiting for login to complete...");
    }
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let status = client.request(&Request::AuthStatus {}).await?;
        let Response::Auth {
            pending,
            ref login_ok,
            ref login_error,
            ref keyring,
            ..
        } = status
        else {
            bail!("unexpected response: {status:?}");
        };
        if pending {
            continue;
        }
        // Only the flow's own terminal result counts: `logged_in` is
        // aggregate state, and another account's live session must not be
        // mistaken for this login succeeding.
        if let Some(error) = login_error {
            bail!("login failed: {error}");
        }
        let Some(user) = login_ok else {
            bail!("login did not complete (see daemon log)");
        };
        let unopened = open_once(cx, user).err();
        if json {
            print_auth(&status, true)?;
        } else {
            println!("logged in as {user}");
            if keyring != "ok" {
                println!("warning: keyring {keyring}; session will not survive a daemon restart");
            }
        }
        if let Some(fault) = unopened {
            eprintln!("{}", unopened_note(user, &fault.into()));
        }
        return Ok(());
    }
}

/// Where a login ends, the account it logged in, named by the login's
/// own answer, opened once through the verbs' writing door, which makes
/// each of its two files that is missing (#480): the daemon's login makes
/// the facts file with its profile and not the file of prices and the
/// sync policy, and a reader (the desktop window) makes neither, so a
/// login alone would leave a reader refused. A login is a person's act
/// through this program alone (C13), so this is the one place it is made.
fn open_once(cx: &Ctx, user: &str) -> std::result::Result<(), Fault> {
    cx.frontend.account(Some(user))?.open().map(drop)
}

/// What a login says on stderr where its account was not opened: the
/// login stands, and the refusal in this terminal's words.
fn unopened_note(user: &str, refused: &anyhow::Error) -> String {
    format!(
        "note: the login stands, but the store of {user} was not opened to make its files: {}",
        crate::terminal::failure_words(refused)
    )
}

pub(crate) fn print_auth(status: &Response, json: bool) -> Result<()> {
    if json {
        if !matches!(status, Response::Auth { .. }) {
            bail!("unexpected response: {status:?}");
        }
        println!("{}", serde_json::to_string_pretty(status)?);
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

/// What a login says after handing its link to the browser opener: that
/// it was handed, never that a page opened, since the opener starting is
/// all that is known, and the link printed above it is the way by hand.
fn handed_words(started: bool) -> &'static str {
    if started {
        "(asked your system to open it in your default browser; if no page appears, open the link above yourself)"
    } else {
        "(no browser could be started: open the link above in your browser)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A login says it handed its link to the system to open, never that a
    /// page opened, and either way says to open the link above where no
    /// page appears (#408).
    #[test]
    fn a_login_says_it_asked_for_a_browser_never_that_one_opened() {
        let (started, failed) = (handed_words(true), handed_words(false));
        assert!(started.contains("asked your system"), "{started}");
        for words in [started, failed] {
            assert!(!words.contains("opened"), "{words}");
            assert!(words.contains("open the link above"), "{words}");
        }
    }

    /// `auth status` while the daemon's start restores its sessions from
    /// the keyring: no session yet, and the text says the restore is
    /// under way, never that the user is logged out.
    #[test]
    fn auth_status_while_the_restore_reads_says_so() {
        let status = Response::Auth {
            logged_in: false,
            pending: false,
            login_ok: None,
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
