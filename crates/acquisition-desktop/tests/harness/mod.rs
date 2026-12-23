//! The desktop program's adapter over the shared process harness (C122):
//! the harness itself is `acquisition-client/tests/harness/mod.rs`,
//! included here by `#[path]` and re-exported whole, with the seeded
//! world and the browser-driven check's client beside it. What stays here
//! has one consumer: `acq-desktop` started under the harness's one
//! isolation list over the seeded world, and the world's long tab; and
//! for a click on Update, the program started as a person starts it, a
//! mock daemon and a logged-in account with a sync policy.
#![allow(dead_code, unused_imports)] // each test uses the slice it needs

#[path = "../../../acquisition-client/tests/harness/mod.rs"]
mod shared;

/// The seeded world: one owner-shaped table and its writer.
#[path = "../../../acquisition-client/tests/harness/seeded.rs"]
pub mod seeded;

/// The browser-driven check's client (C187).
#[path = "../../../acquisition-client/tests/harness/browser.rs"]
mod browser;
pub use browser::{Cdp, Page};

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use acquisition_store::Endpoint;
use serde_json::{Value, json};

pub use shared::*;

/// The browsers the harness tries, handed it here: the listener's crate's
/// list, the one the program launches from.
pub fn known_browsers() -> Vec<PathBuf> {
    acquisition_loopback::known_browsers()
}

/// The window's page says nothing went wrong in any test: a page that
/// threw, or wrote an error to its console or the browser's log, fails
/// its test as it ends, unless the test expected it
/// (`Page::expects_wrong`).
pub const QUIET_PAGES: bool = true;

/// The program under test.
pub fn exe() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_acq-desktop"))
}

/// The account the window opens over: the owner's, of the seeded world's
/// three.
pub const ACCOUNT: &str = seeded::ALICE;

/// The long tab recorded beside the seed: its id, its name and how many
/// items it holds, several times what any view of the list shows.
pub const BULK_TAB: &str = "b1";
pub const BULK_NAME: &str = "Bulk";
pub const BULK: usize = 1200;

/// The seeded owner world under a scratch of its own, its facts written
/// an hour before [`now`], with the long tab recorded beside it in
/// Alice's pc Standard: [`BULK`] rare rings, `b0000` to `b1199`, named
/// `Bulk 0000` to `Bulk 1199`.
pub fn world(tag: &str) -> Scratch {
    world_with(tag, &[])
}

/// The arguments of a window that opens in pc Standard, named whole: the
/// seeded world holds a Standard in PoE2 too, and an account that only
/// logged in holds none.
pub const PC_STANDARD: [&str; 4] = ["--realm", "pc", "--league", "Standard"];

/// The tab of items a card is drawn of ([`world_with`]).
pub const CARDS_TAB: &str = "k1";

/// [`world`], with a tab more after the long one, [`CARDS_TAB`] named
/// `Cards`, holding `cards` where there are any.
pub fn world_with(tag: &str, cards: &[Value]) -> Scratch {
    let scratch = scratch(tag);
    let mut owner = seeded::Seeded::owner();
    let alice = &mut owner.accounts[0];
    let listing = alice
        .responses
        .iter_mut()
        .find(|r| {
            r.endpoint
                == Endpoint::Stashes {
                    realm: seeded::PC.into(),
                    league: seeded::STANDARD.into(),
                }
        })
        .expect("Alice's pc Standard listing");
    listing.body["stashes"]
        .as_array_mut()
        .expect("the listing's tabs")
        .push(json!({ "id": BULK_TAB, "name": BULK_NAME, "type": "PremiumStash", "index": 6 }));
    alice.responses.push(seeded::Response {
        endpoint: bulk_endpoint(),
        body: bulk_body(None),
        age: 0,
    });
    if !cards.is_empty() {
        let listing = alice
            .responses
            .iter_mut()
            .find(|r| {
                r.endpoint
                    == Endpoint::Stashes {
                        realm: seeded::PC.into(),
                        league: seeded::STANDARD.into(),
                    }
            })
            .expect("Alice's pc Standard listing");
        listing.body["stashes"]
            .as_array_mut()
            .expect("the listing's tabs")
            .push(json!({ "id": CARDS_TAB, "name": "Cards", "type": "PremiumStash", "index": 7 }));
        alice.responses.push(seeded::Response {
            endpoint: Endpoint::Stash {
                realm: seeded::PC.into(),
                league: seeded::STANDARD.into(),
                id: CARDS_TAB.into(),
                sub: None,
            },
            body: json!({ "stash": { "id": CARDS_TAB, "name": "Cards", "type": "PremiumStash", "items": cards } }),
            age: 0,
        });
    }
    owner.write(&scratch.0, now() - 3600);
    scratch
}

fn bulk_endpoint() -> Endpoint {
    Endpoint::Stash {
        realm: seeded::PC.into(),
        league: seeded::STANDARD.into(),
        id: BULK_TAB.into(),
        sub: None,
    }
}

/// The long tab's response, one item of it named otherwise where `named`
/// names one, by its id.
fn bulk_body(named: Option<(&str, &str)>) -> Value {
    let items: Vec<Value> = (0..BULK)
        .map(|n| {
            let id = format!("b{n:04}");
            let name = match named {
                Some((one, name)) if one == id => name.to_string(),
                _ => format!("Bulk {n:04}"),
            };
            json!({ "id": id, "name": name, "typeLine": "Iron Ring",
                    "baseType": "Iron Ring", "rarity": "Rare", "frameTypeId": 2, "identified": true,
                    "ilvl": 60 + n % 25, "x": n % 24, "y": n / 24 })
        })
        .collect();
    json!({ "stash": { "id": BULK_TAB, "name": BULK_NAME, "type": "PremiumStash", "items": items } })
}

/// The long tab of [`world`] fetched again now, by a handle that is not
/// the window's, as a daemon lands it: the item `id` is named `name`, and
/// every other is as the world wrote it.
pub fn land_bulk(world: &Path, id: &str, name: &str) {
    land_bulk_of(world, ACCOUNT, id, name);
}

/// [`land_bulk`], in the store of `account`.
pub fn land_bulk_of(world: &Path, account: &str, id: &str, name: &str) {
    let facts = acquisition_store::index::account_path(&world.join("mock"), account);
    acquisition_store::FactsWriter::open(&facts)
        .expect("the account's facts")
        .record(
            &bulk_endpoint(),
            &json!({ "realm": seeded::PC, "league": seeded::STANDARD }),
            200,
            &bulk_body(Some((id, name))),
            now(),
        )
        .expect("landing the long tab");
}

/// The facts of [`ACCOUNT`] in the world at `world` as another build of
/// `acq` may leave them under a window that is open: the table every read
/// of a basis starts from under a name this build does not know, or, with
/// `readable`, back under its own, with nothing else changed.
pub fn facts_readable(world: &Path, readable: bool) {
    let facts = acquisition_store::index::account_path(&world.join("mock"), ACCOUNT);
    let (from, to) = match readable {
        true => ("account_moved", "account"),
        false => ("account", "account_moved"),
    };
    rusqlite::Connection::open(facts)
        .expect("the account's facts")
        .execute_batch(&format!("ALTER TABLE {from} RENAME TO {to}"))
        .expect("the table renamed");
}

/// `acq-desktop` with `args` over the world at `world`, under the one
/// isolation list, never spawning a daemon.
pub fn command(world: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(exe());
    cmd.args(args);
    isolate_at(&mut cmd, world, world);
    cmd.env("ACQ_NO_SPAWN", "1");
    no_real_browser(&mut cmd, world);
    cmd
}

/// The program finds the system's opener for the person's own browser by
/// its name on the path (`acquisition_loopback::open_browser`), so every
/// program a test starts is given a path of stand-ins alone: an opener
/// that writes what it was handed to a file ([`handed`]), under each name
/// a system gives it, and the two commands the launch and its stand-in
/// browsers run. No test opens a real browser window, whatever the program
/// does. On Windows the opener is the system's own and is not found by the
/// path: no test there may start a login without `--no-window`.
fn no_real_browser(cmd: &mut Command, base: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt as _, symlink};
        let bin = base.join("bin");
        if !bin.exists() {
            std::fs::create_dir_all(&bin).expect("the stand-ins' directory");
            for name in ["xdg-open", "open"] {
                let path = bin.join(name);
                let said = format!(
                    "#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{}'\n",
                    base.join("handed.txt").display()
                );
                std::fs::write(&path, said).expect("writing the stand-in opener");
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                    .expect("making the stand-in executable");
            }
            for name in ["kill", "sleep"] {
                let real = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                    .map(|dir| dir.join(name))
                    .find(|path| path.is_file())
                    .unwrap_or_else(|| panic!("no {name} on the path"));
                symlink(real, bin.join(name)).expect("linking a command");
            }
        }
        cmd.env("PATH", bin);
    }
    #[cfg(not(unix))]
    let _ = (cmd, base);
}

/// The addresses the programs started under `base` handed the system's
/// opener ([`no_real_browser`]), in order.
pub fn handed(base: &Path) -> Vec<String> {
    let said = std::fs::read_to_string(base.join("handed.txt")).unwrap_or_default();
    said.lines().map(str::to_string).collect()
}

/// A whole line the window prints for a person to run, as they paste it
/// into a POSIX shell (`sh -c`, the line as written), with the `acq` this
/// build wrote beside the program first on the path, under the isolation
/// of `base` (the world at `base/store`): the line may set variables
/// before `acq` (C156). The CLI's harness holds the other shells' runners;
/// the window's lines are printed for POSIX where a test declares it.
pub fn printed_posix(base: &Path, line: &str) -> Command {
    let bin = sibling(exe(), "acq");
    let bin = bin.parent().expect("acq has a directory");
    let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .expect("joining PATH");
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(line);
    isolate(&mut cmd, base);
    cmd.env("PATH", path);
    cmd
}

/// `acq-desktop` running `--no-window`, the test owning its process: the
/// URL it printed first on stdout, and the address and token read from
/// it.
pub struct Desktop {
    pub proc: Proc,
    pub url: String,
    pub addr: String,
    pub token: String,
    _stdout: std::io::BufReader<std::process::ChildStdout>,
}

/// Start `acq-desktop --no-window --account <ACCOUNT>` with `more` over
/// the world at `world`, and read the URL it prints: no wait but the hang
/// ceiling (C137).
pub fn start(world: &Path, more: &[&str]) -> Desktop {
    start_as(world, ACCOUNT, more, &[])
}

/// [`start`], the window over `account`, with `env` set last on its
/// command.
pub fn start_as(world: &Path, account: &str, more: &[&str], env: &[(&str, &str)]) -> Desktop {
    let mut args = vec!["--no-window", "--account", account];
    args.extend(more);
    let mut cmd = command(world, &args);
    cmd.envs(env.iter().copied());
    started(cmd, exe())
}

/// The program at `program`, this build's or a link of it, running
/// `--no-window --account <account>` with `more` over the world at
/// `base/store`, under the isolation of `base`, as a person starts it: a
/// click reaches a daemon as `acq` does, starting one where none runs
/// (no `ACQ_NO_SPAWN`; C233).
pub fn start_clicking(program: &Path, base: &Path, account: &str, more: &[&str]) -> Desktop {
    let mut args = vec!["--account", account];
    args.extend(more);
    start_with(program, base, &args)
}

/// [`start_clicking`] with `args` alone after `--no-window`: naming no
/// account, as a person who has none starts it.
pub fn start_with(program: &Path, base: &Path, args: &[&str]) -> Desktop {
    let mut cmd = Command::new(program);
    cmd.arg("--no-window").args(args);
    isolate(&mut cmd, base);
    no_real_browser(&mut cmd, base);
    started(cmd, program)
}

/// [`start_with`] as a window of `browser`, a stand-in for one: the
/// program then opens a login's link in the person's own browser, which
/// is another stand-in ([`handed`]).
#[cfg(unix)]
pub fn start_in(browser: &Path, base: &Path, args: &[&str]) -> Desktop {
    let mut cmd = Command::new(exe());
    cmd.arg("--browser").arg(browser).args(args);
    isolate(&mut cmd, base);
    no_real_browser(&mut cmd, base);
    started(cmd, exe())
}

/// `cmd` spawned, and the URL it prints first read: no wait but the hang
/// ceiling (C137).
fn started(mut cmd: Command, program: &Path) -> Desktop {
    use std::io::BufRead as _;
    let child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawning acq-desktop");
    let mut proc = Proc(child, program.to_path_buf());
    let mut stdout = std::io::BufReader::new(proc.0.stdout.take().expect("piped stdout"));
    let mut first = String::new();
    stdout
        .read_line(&mut first)
        .expect("acq-desktop's first line");
    let url = first.trim().to_string();
    let rest = url
        .strip_prefix("http://")
        .unwrap_or_else(|| panic!("acq-desktop printed no URL first: {first:?}"));
    let (addr, path) = rest.split_once('/').expect("a path after the address");
    let token = path.split('/').next().expect("the token").to_string();
    Desktop {
        proc,
        addr: addr.to_string(),
        token,
        url,
        _stdout: stdout,
    }
}

impl Desktop {
    /// The page's root under the token, with no address.
    pub fn root(&self) -> String {
        format!("http://{}/{}/", self.addr, self.token)
    }

    /// GET a path under the token (`""` the page, `"assets/ask.js"`).
    pub fn get(&self, path: &str) -> Reply {
        raw_at(
            &self.addr,
            "GET",
            &format!("/{}/{path}", self.token),
            None,
            &[],
            "",
        )
    }

    /// POST `ask` to `ask`, from the page's own origin, as the page does:
    /// the reply as it comes.
    pub fn post_ask(&self, ask: &str) -> Reply {
        self.post("ask", ask)
    }

    /// POST `body` to the route `route`, from the page's own origin, as
    /// the page does: the reply as it comes.
    pub fn post(&self, route: &str, body: &str) -> Reply {
        let origin = format!("http://{}", self.addr);
        raw_at(
            &self.addr,
            "POST",
            &format!("/{}/{route}", self.token),
            None,
            &[
                ("Origin", origin.as_str()),
                ("Content-Type", "application/json"),
            ],
            body,
        )
    }

    /// The entries that answer `find`, an ask of a finder, which must be
    /// answered.
    pub fn find(&self, find: &Value) -> Value {
        let reply = self.post("find", &find.to_string());
        assert_eq!(reply.status, 200, "POST find {find}: {}", reply.body);
        serde_json::from_str(&reply.body).unwrap_or_else(|e| panic!("{e}: {}", reply.body))
    }

    /// The document that answers `ask`, which must be answered.
    pub fn ask(&self, ask: &Value) -> Value {
        let reply = self.post_ask(&ask.to_string());
        assert_eq!(reply.status, 200, "POST ask {ask}: {}", reply.body);
        serde_json::from_str(&reply.body).unwrap_or_else(|e| panic!("{e}: {}", reply.body))
    }
}

/// The `acq` this build wrote beside the program (C82).
pub fn acq_exe() -> PathBuf {
    sibling(exe(), "acq")
}

/// `acq` with `args` under the isolation of `base`, the world at
/// `base/store`, which must succeed: what it printed.
pub fn acq(base: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new(acq_exe());
    cmd.args(args);
    isolate(&mut cmd, base);
    let out = cmd.output().expect("spawning acq");
    assert!(out.status.success(), "acq {args:?}: {}", text(&out));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The mock daemon under `base`, the `acqd` beside the program, with
/// `env` on its own command: the test owns it.
pub fn daemon(base: &Path, env: &[(&str, &str)]) -> Proc {
    start_daemon_with(&acq_exe(), &acqd_beside(exe()), base, env).0
}

/// `user` logged in at the mock through the daemon running under `base`,
/// its pc Standard listing fetched and a sync policy over that league's
/// tabs: what Update compiles a round from.
pub fn logged_in(base: &Path, user: &str) {
    login(&acq_exe(), base, Some(user), &[]);
    acq(
        base,
        &[
            "policy",
            "set",
            "--account",
            user,
            r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#,
        ],
    );
    acq(
        base,
        &[
            "stashes",
            "--account",
            user,
            "--realm",
            "pc",
            "--league",
            "Standard",
        ],
    );
}

/// A refresh of `user` started elsewhere, two of the mock's tabs in
/// Standard as one `apply` job submitted at a terminal: its job.
pub fn elsewhere(base: &Path, user: &str) -> u64 {
    elsewhere_of(base, user, 2)
}

/// [`elsewhere`], of `tabs` requests, the mock's two tabs in turn.
pub fn elsewhere_of(base: &Path, user: &str, tabs: usize) -> u64 {
    let jobs: Vec<Value> = ["cur1", "dump"]
        .iter()
        .cycle()
        .take(tabs)
        .map(|id| {
            json!({ "kind": "stash",
                    "params": { "realm": "pc", "league": "Standard", "id": id } })
        })
        .collect();
    let params = json!({ "jobs": jobs }).to_string();
    let said = acq(
        base,
        &[
            "submit",
            "apply",
            "--params",
            &params,
            "--account",
            user,
            "--detach",
            "--json",
        ],
    );
    let said: Value = serde_json::from_str(&said).expect("one document");
    said["job_id"].as_u64().expect("the job")
}

/// A browser profile under the test's scratch.
pub fn profile_of(scratch: &Scratch) -> PathBuf {
    let profile = scratch.0.join("browser-profile");
    std::fs::create_dir_all(&profile).expect("the profile directory");
    profile
}
