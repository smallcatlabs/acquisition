//! The launch (`src/launch.rs`), held with no window opened: a stand-in
//! browser the test writes, named by `--browser`, records the arguments
//! it was started with, writes a file into the profile it was handed, as
//! a browser does, and exits with the status the test gives it.

use crate::harness;
use std::path::{Path, PathBuf};

/// The stand-in `name` under `dir`, writing its arguments to `record`,
/// one a line where the platform's shell hands them over one by one, and
/// exiting with `status`: a `sh` script, or on Windows a `.cmd`, which
/// records its command tail whole (cmd splits an argument at `=`).
fn stand_in(dir: &Path, name: &str, record: &Path, status: u8) -> PathBuf {
    if cfg!(windows) {
        let path = dir.join(format!("{name}.cmd"));
        std::fs::write(
            &path,
            format!(
                "@echo off\r\n>\"{}\" echo %*\r\nexit /b {status}\r\n",
                record.display()
            ),
        )
        .expect("writing the stand-in");
        path
    } else {
        let path = dir.join(name);
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\n: > '{record}'\nfor a in \"$@\"; do\n  printf '%s\\n' \"$a\" >> '{record}'\n  \
                 case $a in --user-data-dir=*) printf x > \"${{a#--user-data-dir=}}/Local State\";; esac\ndone\n\
                 exit {status}\n",
                record = record.display()
            ),
        )
        .expect("writing the stand-in");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .expect("making the stand-in executable");
        }
        path
    }
}

/// The arguments the stand-in recorded: a line each, or on Windows the
/// command tail split as a program's command line is, at spaces outside
/// quotes, the quotes dropped.
fn recorded(record: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(record).expect("the stand-in's record");
    if !cfg!(windows) {
        return text.lines().map(str::to_string).collect();
    }
    let mut args = Vec::new();
    let mut arg = String::new();
    let mut quoted = false;
    for c in text.trim_end().chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' | '\t' if !quoted => {
                if !arg.is_empty() {
                    args.push(std::mem::take(&mut arg));
                }
            }
            c => arg.push(c),
        }
    }
    if !arg.is_empty() {
        args.push(arg);
    }
    args
}

/// `acq-desktop` run to its end with the stand-in `name`, exiting with
/// `status`, as its browser: what it printed, how it exited, and the URL
/// and the profile the browser was handed, each checked as the launch
/// gives them (no wait but the runner's hang ceiling, C137: the program
/// ends, or the test is ended).
fn launched(scratch: &harness::Scratch, name: &str, status: u8) -> (std::process::Output, PathBuf) {
    let record = scratch.0.join(format!("{name}.txt"));
    let browser = stand_in(&scratch.0, name, &record, status);
    let out = harness::command(
        &scratch.0,
        &[
            "--account",
            harness::ACCOUNT,
            "--browser",
            browser.to_str().expect("a UTF-8 path"),
        ],
    )
    .output()
    .expect("running acq-desktop");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let url = stdout.lines().next().unwrap_or_default().to_string();
    assert!(
        url.starts_with("http://127.0.0.1:"),
        "the first line: {stdout}"
    );
    let args = recorded(&record);
    assert!(
        args.contains(&format!("--app={url}")),
        "the browser was not handed the window's URL {url}: {args:?}"
    );
    let profile = args
        .iter()
        .find_map(|a| a.strip_prefix("--user-data-dir="))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("no profile was handed the browser: {args:?}"));
    let temp = harness::scratch_tmp(&scratch.0);
    assert!(
        profile.starts_with(&temp),
        "the profile {} is not under the system's temporary folder {}",
        profile.display(),
        temp.display()
    );
    assert!(
        !profile.exists(),
        "the profile {} was left behind",
        profile.display()
    );
    (out, browser)
}

/// The launch, from its first line to its end: the program prints the URL
/// first, starts the browser `--browser` names with the URL as an app
/// window and a profile made under the system's temporary folder (the
/// harness points it into the test's scratch), ends when that browser
/// exits, and leaves no profile, though the browser wrote into it. It ends
/// with success when its browser does; a browser that exits failing, as
/// one that cannot open its window does, is said on stderr, naming it and
/// how it exited, and the program fails. A `--browser` that is no file is
/// refused before anything is printed or bound.
#[test]
fn the_window_opens_in_the_browser_named_and_ends_with_it_leaving_no_profile() {
    let scratch = harness::world("launch");
    let (out, _) = launched(&scratch, "browser", 0);
    assert!(
        out.status.success(),
        "acq-desktop failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let (out, browser) = launched(&scratch, "failing", 3);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "a browser that failed was a success");
    assert!(
        stderr.contains(&browser.display().to_string()) && stderr.contains('3'),
        "the failure names neither the browser nor how it exited: {stderr}"
    );

    let missing = scratch.0.join("no-such-browser");
    let refused = harness::command(
        &scratch.0,
        &[
            "--account",
            harness::ACCOUNT,
            "--browser",
            missing.to_str().expect("a UTF-8 path"),
        ],
    )
    .output()
    .expect("running acq-desktop");
    assert!(!refused.status.success());
    assert_eq!(
        String::from_utf8_lossy(&refused.stdout),
        "",
        "printed before the refusal"
    );
    let words = String::from_utf8_lossy(&refused.stderr);
    assert!(
        words.contains(&missing.display().to_string()) && words.contains("no file"),
        "{words}"
    );
}

/// C235 (the unnamed place) and C236 (a request's places): `--league`
/// alone opens the window in the one realm that holds it; held in two, the start is refused with both before
/// anything is printed; and with no account to look in, the window opens
/// on Sign in at no league.
#[test]
fn c235_a_league_named_alone_opens_in_the_realm_that_holds_it() {
    use harness::seeded::{HARDCORE, PC, POE2, STANDARD, Seeded};
    let alone = ["--league", STANDARD];
    let at = |desk: &harness::Desktop| desk.url.split_once('#').map(|(_, at)| at.to_string());
    let held = harness::scratch("realm-held");
    Seeded::owner()
        .scopes(&[(PC, HARDCORE), (POE2, STANDARD)])
        .write(&held.0, harness::now());
    let desk = harness::start(&held.0, &alone);
    let named = harness::start(&held.0, &["--realm", POE2, "--league", STANDARD]);
    assert!(desk.url.contains(POE2), "{}", desk.url);
    assert_eq!(at(&desk), at(&named));

    let two = harness::scratch("realm-two");
    let every = Seeded::owner();
    every.clone().write(&two.0, harness::now());
    let nothing = harness::scratch("realm-nothing");
    every.scopes(&[]).write(&nothing.0, harness::now());
    let args = [&["--no-window", "--account", harness::ACCOUNT], &alone[..]].concat();
    for (world, said) in [
        (
            two,
            "the store holds pc Standard, poe2 Standard: `realm` names one",
        ),
        (
            nothing,
            "`--realm` beside `--league` names the realm to open it in: \
             the store holds no tab and no fetched character in any league: \
             `realm` names one",
        ),
    ] {
        let child = harness::command(&world.0, &args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawning acq-desktop");
        // one that opened instead stays: it is ended, and the test fails,
        // before the runner's own limit ends both
        let mut proc = harness::Proc(child, harness::exe().to_path_buf());
        proc.wait_exit(harness::HANG / 2);
        assert!(!proc.0.wait().expect("its status").success());
        let read = |from: &mut dyn std::io::Read| std::io::read_to_string(from).unwrap();
        assert_eq!(read(&mut proc.0.stdout.take().unwrap()), "");
        let words = read(&mut proc.0.stderr.take().unwrap());
        assert!(words.contains(said), "{words}");
    }

    let nobody = harness::scratch("realm-nobody");
    let desk = harness::start_with(harness::exe(), &nobody.0, &alone);
    assert_eq!(at(&desk), None, "{}", desk.url);
}

/// A stand-in that stays, as a browser whose window is open does: it
/// writes its process id beside `record`, its arguments into it and then
/// `<record>.whole`, so a record is complete once that file is there
/// (with the shell's own words alone: a test's path holds few programs),
/// then waits on a sleep that only an ending ends. Asked to end by a hangup,
/// one that `heeds` ends by itself as a browser asked so does: it takes a
/// second over it, as a browser does over removing what it made, and
/// only then writes `<record>.ended`, so the file is there only where it
/// was left the time to end. One that does not heed ignores the ask, as a
/// browser that has stopped answering would. A `sh` script, so unix
/// alone: a `.cmd` the program starts is `cmd.exe`, whose own child a
/// kill does not reach, so it could not be ended cleanly, and the exiting
/// stand-in holds the launch on every platform.
#[cfg(unix)]
pub fn staying(dir: &Path, name: &str, record: &Path, heeds: bool) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let path = dir.join(name);
    let stays = if heeds {
        format!(
            "sleep 600 &\ns=$!\ntrap \"kill $s; sleep 1; echo ended > '{record}.ended'; exit 0\" HUP\nwait $s\n",
            record = record.display()
        )
    } else {
        "trap '' HUP\nexec sleep 600\n".to_string()
    };
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\necho $$ > '{record}.pid'\nfor a in \"$@\"; do printf '%s\\n' \"$a\" >> '{record}'; done\n\
             : > '{record}.whole'\n\
             {stays}",
            record = record.display()
        ),
    )
    .expect("writing the stand-in");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
        .expect("making the stand-in executable");
    path
}

/// `acq-desktop` started with `browser` as its browser, its window's
/// address read from the first line it prints. Its standard output is
/// held open to the end, since the program writes more to it.
#[cfg(unix)]
struct Opened {
    proc: harness::Proc,
    addr: String,
    token: String,
    _stdout: std::io::BufReader<std::process::ChildStdout>,
}

#[cfg(unix)]
impl Opened {
    fn start(scratch: &harness::Scratch, browser: &Path) -> Opened {
        use std::io::BufRead as _;
        let child = harness::command(
            &scratch.0,
            &[
                "--account",
                harness::ACCOUNT,
                "--browser",
                browser.to_str().expect("a UTF-8 path"),
            ],
        )
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("spawning acq-desktop");
        let mut proc = harness::Proc(child, harness::exe().to_path_buf());
        let mut stdout = std::io::BufReader::new(proc.0.stdout.take().expect("piped stdout"));
        let mut url = String::new();
        stdout.read_line(&mut url).expect("the URL");
        let rest = url.trim().strip_prefix("http://").expect("a URL first");
        let (addr, path) = rest.split_once('/').expect("a path");
        Opened {
            proc,
            addr: addr.to_string(),
            token: path.trim_end_matches('/').to_string(),
            _stdout: stdout,
        }
    }

    /// The status of one request to the window, from its own origin.
    fn ask(&self, method: &str, route: &str, body: &str) -> u16 {
        let origin = format!("http://{}", self.addr);
        harness::raw_at(
            &self.addr,
            method,
            &format!("/{}/{route}", self.token),
            None,
            &[("Origin", origin.as_str())],
            body,
        )
        .status
    }

    /// The program ends on its own, with success; the browser it started,
    /// whose stand-in wrote `record`, is then gone, and the profile it was
    /// handed removed (no wait but the runner's hang ceiling, C137).
    fn ends_with_its_browser(mut self, record: &Path) {
        self.proc.wait_exit(harness::HANG);
        assert!(self.proc.0.wait().expect("the exit").success());
        let pid = std::fs::read_to_string(format!("{}.pid", record.display())).expect("the pid");
        let alive = std::process::Command::new("kill")
            .args(["-0", pid.trim()])
            .stderr(std::process::Stdio::null())
            .status()
            .expect("running kill");
        assert!(
            !alive.success(),
            "the browser {} outlived the program",
            pid.trim()
        );
        let profile = std::fs::read_to_string(record)
            .expect("the arguments")
            .lines()
            .find_map(|a| a.strip_prefix("--user-data-dir=").map(PathBuf::from))
            .expect("a profile");
        assert!(
            !profile.exists(),
            "the profile {} was left",
            profile.display()
        );
    }
}

/// A browser can outlive its window (Chrome on macOS does), so the program
/// that started one also ends when its page has gone: once the page has
/// said it is leaving (`POST /bye`) and no page has said it is there
/// (`POST /here`, as its script starts) within the program's grace
/// (`launch::GRACE`, 2 s). A page is there when its script says so, so a
/// `GET /` nothing follows (a reload cut short before its script ran)
/// holds no count: it comes first here, and the program still ends at
/// the close. A reload is a leave and a coming, which reach the program
/// in either order, so after the window's first page and a reload each
/// way round (`/bye` then the new page, and the new page then `/bye`) the
/// program still answers an ask once the grace has passed (the test waits
/// twice the grace). A `GET /` starts the grace again, so the new page's
/// script, which starts after its document is fetched, holds the window:
/// in the first reload the document is fetched 1.2 s after the leave and
/// says it is there 1.2 s later, past the grace from the leave. After the
/// last page's `/bye`, it ends on its own, with success, ending the
/// browser it started, which is then gone, and removing the profile. It
/// ends that browser by asking and leaving it the time to end: the
/// stand-in, which takes a second to end by itself once asked, has ended
/// so and was not killed first, so a browser removes what it made for
/// its run.
#[cfg(unix)]
#[test]
fn the_window_ends_when_its_page_has_gone_and_not_at_a_reload() {
    let scratch = harness::world("bye");
    let record = scratch.0.join("staying.txt");
    let browser = staying(&scratch.0, "staying", &record, true);
    let mut window = Opened::start(&scratch, &browser);

    // a document whose script never ran; the window's first page; then a
    // reload in each order a browser may send it: the old page's leave
    // before the new page comes, and the new page before the old page's
    // leave
    let page = |window: &Opened, slow: std::time::Duration| {
        std::thread::sleep(slow);
        assert_eq!(window.ask("GET", "", ""), 200);
        std::thread::sleep(slow);
        assert_eq!(window.ask("POST", "here", ""), 204);
    };
    let now = std::time::Duration::ZERO;
    assert_eq!(window.ask("GET", "", ""), 200);
    page(&window, now);
    assert_eq!(window.ask("POST", "bye", ""), 204);
    page(&window, std::time::Duration::from_millis(1200));
    page(&window, now);
    assert_eq!(window.ask("POST", "bye", ""), 204);
    std::thread::sleep(std::time::Duration::from_secs(4));
    assert_eq!(
        window.ask("POST", "ask", "{}"),
        200,
        "the program ended at a reload"
    );
    assert!(
        window
            .proc
            .0
            .try_wait()
            .expect("the program's state")
            .is_none()
    );

    // the page gone
    assert_eq!(window.ask("POST", "bye", ""), 204);
    window.ends_with_its_browser(&record);
    assert!(
        Path::new(&format!("{}.ended", record.display())).exists(),
        "the browser was not asked to end and left the time to, before it was ended"
    );
}

/// A browser that does not end when the program asks it to is ended all
/// the same: the stand-in ignores the ask, as a browser that has stopped
/// answering would, and once the page has gone the program still ends on
/// its own, with success, the browser gone and the profile removed. The
/// program gives a browser a time to end by itself (`launch::ASKED`),
/// which this test waits out.
#[cfg(unix)]
#[test]
fn a_browser_that_does_not_end_when_asked_is_ended_all_the_same() {
    let scratch = harness::world("unheeding");
    let record = scratch.0.join("unheeding.txt");
    let browser = staying(&scratch.0, "unheeding", &record, false);
    let window = Opened::start(&scratch, &browser);
    assert_eq!(window.ask("GET", "", ""), 200);
    assert_eq!(window.ask("POST", "here", ""), 204);
    assert_eq!(window.ask("POST", "bye", ""), 204);
    window.ends_with_its_browser(&record);
}

/// Each signal that ends the program ends its browser too and removes the
/// profile, with success: Ctrl-C, a termination and a hangup.
#[cfg(unix)]
#[test]
fn a_signal_that_ends_the_program_ends_its_browser_and_removes_the_profile() {
    for signal in ["INT", "TERM", "HUP"] {
        let scratch = harness::world(&format!("told{signal}"));
        let record = scratch.0.join("told.txt");
        let browser = staying(&scratch.0, "told", &record, true);
        let window = Opened::start(&scratch, &browser);
        // the browser is up, and heeds the ask, once its record is whole
        let whole = scratch.0.join("told.txt.whole");
        let deadline = std::time::Instant::now() + harness::HANG;
        while !whole.exists() {
            assert!(std::time::Instant::now() < deadline, "no browser started");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let sent = std::process::Command::new("kill")
            .args([format!("-{signal}"), window.proc.0.id().to_string()])
            .status()
            .expect("running kill");
        assert!(sent.success(), "{signal} was not sent");
        window.ends_with_its_browser(&record);
    }
}
