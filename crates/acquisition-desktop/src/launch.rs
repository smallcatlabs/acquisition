//! The launch: where the window opens and when the program ends.
//!
//! The URL is the first line on stdout, whatever follows. With
//! `--no-window` the program serves until Ctrl-C. Otherwise it starts a
//! Chromium-family browser (`--browser`, else the first the listener's
//! crate knows where it installs, `acquisition_loopback::known_browsers`)
//! as an app window, `--app=<url>`, on a profile made for this launch
//! under the system's temporary folder, and ends when that browser
//! process does; Ctrl-C ends the browser and the program. A browser the
//! program ends is asked to end before it is killed ([`end`]). The program's
//! exit is its browser's: a browser that exits failing, as one that
//! cannot open its window does, is said on stderr, naming it and how it
//! exited, and the program fails; Ctrl-C is a success. A browser can
//! outlive its window: Chrome on macOS keeps running once its last window
//! closes. So where the program started the browser, it ends too when
//! every page that came has left and none has come within [`GRACE`],
//! and then ends the browser it started ([`Presence`]). The profile is removed as the
//! program ends, so no launch leaves one, and none is ever the person's
//! own. With no browser found it asks the system to open the default
//! browser (`acquisition_loopback::open_browser`), says it asked, and
//! serves until Ctrl-C.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use acquisition_loopback::Guarded;
use anyhow::{Context as _, Result, bail};
use tokio::sync::watch;

/// How long the window may stand with no page in it before the program
/// that opened it ends: a reload is an old page's leave and a new page's
/// coming, and the grace covers the gap between them ([`Presence`]).
pub const GRACE: Duration = Duration::from_secs(2);

/// Whether a page is there: how many pages have said they are there
/// (`POST /here`, as the page's script starts) and how many have said they
/// are leaving (`POST /bye`). A page counts as loaded when the script that
/// will say it leaves says it is there: a document whose script never ran
/// (a reload cut short, anything else that reads the URL) is in neither
/// count, so it cannot hold the count of loads above the leaves for good.
/// Each page that says it is there leaves once, so the page has gone when
/// every page that came has left, whatever the order the two reached the
/// program in: a reload's new page may come before its old page leaves,
/// or after. A `GET /` counts nothing and restarts the grace, so a
/// reload's new document holds the window open while its script starts.
/// The page reports, and the program rules. Only a program that started
/// its browser reads it; with `--no-window`, or in the default browser, a
/// leave changes nothing.
///
/// The risk this takes: in a reload the old page leaves once the new
/// page's navigation has begun, and the new page says it is there only
/// once its script has run. On a machine stalled past [`GRACE`] between
/// the two, the program ends under the reload and closes its window; a
/// person meets a window that closed as they reloaded it, and a relaunch
/// restores it, nothing having been written. A count of pages fetched and
/// not yet there, expiring, would close that too, at the price of more
/// state every later reader must hold. It is not taken: the counting it
/// replaced failed silently and for good, leaving a hidden browser and a
/// serving program behind, while this fails loudly and is recovered by a
/// relaunch, for a stall of over two seconds on a page served from this
/// machine.
#[derive(Clone)]
pub struct Presence(watch::Sender<Seen>);

#[derive(Clone, Copy, Default, PartialEq)]
struct Seen {
    loads: u64,
    leaves: u64,
    /// The page's document fetched (`GET /`): counted for the grace's
    /// clock alone.
    fetches: u64,
}

impl Seen {
    /// Every page that came has left, and one has.
    fn gone(self) -> bool {
        self.leaves > 0 && self.leaves >= self.loads
    }
}

impl Presence {
    pub fn new() -> Presence {
        Presence(watch::Sender::new(Seen::default()))
    }

    /// A page has said it is there.
    pub fn loaded(&self) {
        self.0.send_modify(|seen| seen.loads += 1);
    }

    /// The page's document was fetched: no page is counted, and the
    /// grace starts again.
    pub fn fetched(&self) {
        self.0.send_modify(|seen| seen.fetches += 1);
    }

    /// A page has said it is leaving.
    pub fn left(&self) {
        self.0.send_modify(|seen| seen.leaves += 1);
    }

    /// Resolves once every page that came has left and nothing has come,
    /// left or been fetched for [`GRACE`] since.
    async fn gone(&self) {
        let mut seen = self.0.subscribe();
        loop {
            let now = *seen.borrow_and_update();
            if now.gone() {
                tokio::select! {
                    _ = tokio::time::sleep(GRACE) => {
                        if *seen.borrow() == now {
                            return;
                        }
                    }
                    _ = seen.changed() => {}
                }
            } else if seen.changed().await.is_err() {
                // no sender is left to say the page left
                std::future::pending::<()>().await;
            }
        }
    }
}

/// Where the window opens.
pub enum Opener {
    /// Nowhere: the address alone.
    Nowhere,
    /// An app window of this browser.
    App(PathBuf),
    /// The default browser, none of the known ones found.
    Default,
}

impl Opener {
    /// The opener the flags choose; a `--browser` that is no file is a
    /// refusal, before anything is bound.
    pub fn chosen(no_window: bool, named: Option<&Path>) -> Result<Opener> {
        if no_window {
            return Ok(Opener::Nowhere);
        }
        match named {
            Some(path) if path.is_file() => Ok(Opener::App(path.to_path_buf())),
            Some(path) => bail!(
                "--browser names {}, which is no file: name the executable of a \
                 Chromium-family browser (Chrome, Brave, Edge or Chromium)",
                path.display()
            ),
            None => Ok(acquisition_loopback::known_browsers()
                .into_iter()
                .find(|path| path.is_file())
                .map_or(Opener::Default, Opener::App)),
        }
    }
}

/// What the program says after handing its address to the default
/// browser's opener, no browser found where it looks: that it was handed,
/// never that a window opened, since the opener starting is all that is
/// known, and the address printed above it is the way by hand.
fn handed_words(started: bool) -> &'static str {
    if started {
        "(no browser was found where this program looks, so it asked your system to open \
         the window in your default browser; if no page appears, open the address above \
         yourself; Ctrl-C stops the window's server)"
    } else {
        "(no browser was found where this program looks and none could be started: open \
         the address above in your browser; Ctrl-C stops the window's server)"
    }
}

/// Print `line` on stdout at once: a launcher reads the URL as it comes.
fn say(line: &str) {
    println!("{line}");
    std::io::stdout().flush().ok();
}

/// Print the URL, open the window as `opener` says, and serve `app` until
/// the program ends (the module doc).
pub async fn serve(app: Guarded, url: &str, opener: Opener, presence: Presence) -> Result<()> {
    say(url);
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    match opener {
        Opener::Nowhere => {
            say("(open that address in your browser; Ctrl-C stops the window's server)");
            app.serve(ctrl_c).await?;
        }
        Opener::Default => {
            say(handed_words(acquisition_loopback::open_browser(url)));
            app.serve(ctrl_c).await?;
        }
        Opener::App(browser) => {
            let profile = Profile::make()?;
            let spawned = tokio::process::Command::new(&browser)
                .args(window_args(url, &profile.0))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
                .with_context(|| format!("starting the browser {}", browser.display()));
            let mut child = match spawned {
                Ok(child) => child,
                Err(e) => {
                    profile.remove();
                    return Err(e);
                }
            };
            say("(the window opens in its browser: closing it, or Ctrl-C here, ends the program)");
            // how the browser ended: `None` where the program ended it, at
            // Ctrl-C or once its page had gone
            let (tell, told) = tokio::sync::oneshot::channel();
            let ended = async move {
                let exited = tokio::select! {
                    exited = child.wait() => Some(exited),
                    _ = ctrl_c => None,
                    _ = presence.gone() => None,
                };
                if exited.is_none() {
                    end(&mut child).await;
                }
                let _ = tell.send(exited);
            };
            let served = app.serve(ended).await;
            profile.remove();
            served?;
            match told.await {
                Ok(Some(Ok(status))) if !status.success() => bail!(
                    "the browser {} exited {}, so its window may never have opened: name another \
                     with --browser, or open the window in a browser of your own with --no-window",
                    browser.display(),
                    status
                        .code()
                        .map_or_else(|| status.to_string(), |code| format!("with status {code}"))
                ),
                Ok(Some(Err(e))) => {
                    return Err(e).with_context(|| {
                        format!("waiting for the browser {} to exit", browser.display())
                    });
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// How long a browser asked to end has to end by itself before it is
/// killed. Chrome ends within a fraction of a second of the ask.
const ASKED: Duration = Duration::from_secs(5);

/// End the browser the program started. On Unix it is asked first, by a
/// hangup, and killed only where the ask could not be sent or it has not
/// ended within [`ASKED`]; elsewhere it is killed, there being no such
/// ask. A Chromium-family browser asked so ends as it does when a person
/// quits it and removes what it made for its run, where a killed one
/// leaves it: on macOS a copy of its whole app bundle in the person's
/// own folders at every launch, which nothing collects.
///
/// The ask is a hangup and never an interrupt. The browser takes one
/// signal of a kind as an ask and the same one again as a kill, and a
/// terminal's Ctrl-C has already interrupted it, being in the program's
/// foreground group; a hangup after that interrupt it still takes as an
/// ask. A termination signal it obeys without removing what it made.
/// The system's `kill` sends it: the program has no other way to signal
/// without a dependency the CLI does not declare.
async fn end(child: &mut tokio::process::Child) {
    if cfg!(unix)
        && let Some(pid) = child.id()
    {
        let asked = tokio::process::Command::new("kill")
            .args(["-HUP", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
        if asked.is_ok_and(|status| status.success())
            && tokio::time::timeout(ASKED, child.wait()).await.is_ok()
        {
            return;
        }
    }
    let _ = child.kill().await;
}

/// The browser's arguments: the page as an app window at the C++ app's
/// size, on `profile`, with what it would do in the background or for an
/// account of its own off.
fn window_args(url: &str, profile: &Path) -> Vec<String> {
    vec![
        format!("--app={url}"),
        format!("--user-data-dir={}", profile.display()),
        "--window-size=1280,760".to_string(),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
        "--disable-background-networking".to_string(),
        "--disable-component-update".to_string(),
        "--disable-sync".to_string(),
        "--disable-extensions".to_string(),
    ]
}

/// A browser profile made for one launch, under the system's temporary
/// folder.
struct Profile(PathBuf);

impl Profile {
    fn make() -> Result<Profile> {
        let dir = std::env::temp_dir().join(format!("acq-desktop-{}", std::process::id()));
        // a folder of a process gone before, under the same id
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("making the window's browser profile {}", dir.display()))?;
        Ok(Profile(dir))
    }

    /// Remove the profile. A browser's helper processes can hold its
    /// files a moment after the browser itself has exited (Windows keeps
    /// a held file), so a failed removal is tried again for a few
    /// seconds, then said on stderr.
    fn remove(self) {
        let mut last = None;
        for _ in 0..50 {
            match std::fs::remove_dir_all(&self.0) {
                Ok(()) => return,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
                Err(e) => last = Some(e),
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if let Some(e) = last {
            eprintln!(
                "acq-desktop: the window's browser profile {} could not be removed: {e}",
                self.0.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With no browser found, the program says it handed its address to
    /// the system to open, never that a window opened, and either way says
    /// to open the address above where no page appears, and how it stops
    /// (#408).
    #[test]
    fn the_window_says_it_asked_for_a_browser_never_that_one_opened() {
        let (started, failed) = (handed_words(true), handed_words(false));
        assert!(started.contains("asked your system"), "{started}");
        for words in [started, failed] {
            assert!(!words.contains("opened"), "{words}");
            assert!(words.contains("open the address above"), "{words}");
            assert!(
                words.contains("Ctrl-C stops the window's server"),
                "{words}"
            );
        }
    }
}
