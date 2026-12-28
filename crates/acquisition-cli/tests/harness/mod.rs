//! The CLI's adapter over the shared process harness (C122): the harness
//! itself is `acquisition-client/tests/harness/mod.rs`, included here by
//! `#[path]` and re-exported whole; this file binds it to `acq`, the
//! binary under test, under the names the CLI's tests call. The `acqd`
//! is the one beside `acq` (C82), and every child takes the harness's one
//! isolation list (the world at `base/store` unless a test names
//! another).
#![allow(dead_code, unused_imports)] // each test binary uses the slice it needs

#[path = "../../../acquisition-client/tests/harness/mod.rs"]
mod shared;

/// The journey's one table of facts, shared with the MCP's twin.
#[path = "../../../acquisition-client/tests/harness/journey.rs"]
pub mod journey;

/// The seeded world: one owner-shaped table and its writer, read by
/// both doors and the verbs crate's `seeded-world` example.
#[path = "../../../acquisition-client/tests/harness/seeded.rs"]
pub mod seeded;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use acquisition_search::answer::Shell;

pub use shared::*;

/// The binary under test.
pub fn acq_exe() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_acq"))
}

/// The binary under test, isolated under `base`.
pub fn command(base: &Path, args: &[&str]) -> Command {
    command_of(acq_exe(), base, args)
}

/// The same isolation for an `acq` at another path (a copy staged for
/// the artifact dimension).
pub fn command_of(exe: &Path, base: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    isolate(&mut cmd, base);
    cmd
}

/// [`isolate`] with the world at `base/<store>`: for tests that run two
/// worlds under one scratch directory.
pub fn isolate_in(cmd: &mut Command, base: &Path, store: &str) {
    isolate_at(cmd, &base.join(store), base);
}

/// The binary under test with the world at `base/<store>`.
pub fn command_in(base: &Path, store: &str, args: &[&str]) -> Command {
    let mut cmd = Command::new(acq_exe());
    cmd.args(args);
    isolate_in(&mut cmd, base, store);
    cmd
}

pub fn acq(base: &Path, args: &[&str]) -> Output {
    command(base, args).output().expect("spawning acq")
}

/// The binary under test over a world seeded by hand, the world being
/// `world` itself (its runtime and log directories inside it), never
/// spawning a daemon.
pub fn offline_command(world: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(acq_exe());
    cmd.args(args);
    isolate_at(&mut cmd, world, world);
    cmd.env("ACQ_NO_SPAWN", "1");
    cmd
}

/// [`offline_command`] with at most `files` descriptors open (`sh`'s
/// `ulimit -n`, which the binary inherits): a fault that holds a file per
/// account open at once fails under it, where one at a time does not.
#[cfg(unix)]
pub fn offline_command_capped(world: &Path, args: &[&str], files: u32) -> Command {
    offline_command_under(world, args, &format!("-n {files}"))
}

/// [`offline_command`] with `kilobytes` of stack for the program's first
/// thread (`sh`'s `ulimit -s`, which the binary inherits): what answers
/// here with less than a megabyte answers on Windows, whose programs
/// start with one.
#[cfg(unix)]
pub fn offline_command_on_stack(world: &Path, args: &[&str], kilobytes: u32) -> Command {
    offline_command_under(world, args, &format!("-s {kilobytes}"))
}

/// [`offline_command`] started by `sh` under `ulimit <limit>`.
#[cfg(unix)]
fn offline_command_under(world: &Path, args: &[&str], limit: &str) -> Command {
    let mut cmd = Command::new("sh");
    cmd.arg("-c")
        .arg(format!("ulimit {limit} && exec \"$PROGRAM\" \"$@\""))
        .arg("sh")
        .args(args)
        .env("PROGRAM", acq_exe());
    isolate_at(&mut cmd, world, world);
    cmd.env("ACQ_NO_SPAWN", "1");
    cmd
}

/// A command a text prints, run as a person pastes it: through the shell
/// it is printed for (C156), `sh`, or PowerShell 7 on Windows
/// ([`shell_printed`]), its `acq` the binary under test, under the
/// isolation of `base` (the world at `base/store`).
pub fn printed(base: &Path, command: &str) -> Command {
    let mut cmd = shell_printed(command, base);
    isolate(&mut cmd, base);
    cmd
}

/// [`printed`] over a world seeded by hand, as [`offline_command`]: the
/// world is `world` itself, and no daemon is spawned.
pub fn offline_printed(world: &Path, command: &str) -> Command {
    let mut cmd = shell_printed(command, world);
    isolate_at(&mut cmd, world, world);
    cmd.env("ACQ_NO_SPAWN", "1");
    cmd
}

/// [`offline_printed`] through `shell`, as a person who declared it
/// pastes the line.
pub fn offline_printed_in(shell: Shell, world: &Path, command: &str) -> Command {
    let mut cmd = in_shell(shell, acq_exe(), acq_rest(command), world);
    isolate_at(&mut cmd, world, world);
    cmd.env("ACQ_NO_SPAWN", "1");
    cmd
}

/// [`offline_printed`] through `sh` on every platform, as Git Bash runs
/// it on Windows (C156: it sets `MSYSTEM`, which the child keeps, and a
/// printed command is quoted for it).
pub fn offline_printed_in_sh(world: &Path, command: &str) -> Command {
    let mut cmd = in_shell(Shell::Posix, acq_exe(), acq_rest(command), world);
    isolate_at(&mut cmd, world, world);
    cmd.env("ACQ_NO_SPAWN", "1").env("MSYSTEM", "MINGW64");
    cmd
}

/// The words after a printed command's leading `acq`.
fn acq_rest(command: &str) -> &str {
    command
        .strip_prefix("acq ")
        .unwrap_or_else(|| panic!("not an acq command: {command}"))
}

/// The printed command through the shell it is printed for: `sh`, or
/// PowerShell 7 on Windows (C156, the shell detection names).
fn shell_printed(command: &str, dir: &Path) -> Command {
    let shell = if cfg!(windows) {
        Shell::Pwsh
    } else {
        Shell::Posix
    };
    in_shell(shell, acq_exe(), acq_rest(command), dir)
}

/// The line `program rest` through `shell` as a person's paste is read,
/// with no second quoting between the line and the shell, and the exit
/// the program's: `sh -c`; a PowerShell (`pwsh`, or Windows PowerShell
/// 5.1's `powershell.exe`) from a script file under `dir`; `cmd.exe /s
/// /c` with the line passed raw. A PowerShell script reads the program's
/// output as UTF-8, as the test reads it; a person's console needs no
/// such line, and what the command sends is the shell's own. The
/// program's path is the environment's `PROGRAM` where a shell can read
/// it, and written into the line for cmd.exe, which cannot quote it
/// otherwise.
pub fn in_shell(shell: Shell, program: &Path, rest: &str, dir: &Path) -> Command {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SCRIPTS: AtomicUsize = AtomicUsize::new(0);
    let mut cmd = match shell {
        Shell::Posix => {
            let mut cmd = Command::new("sh");
            cmd.arg("-c").arg(format!("\"$PROGRAM\" {rest}"));
            cmd
        }
        Shell::Pwsh | Shell::PowerShell5 => {
            let script = dir.join(format!(
                "printed-{}.ps1",
                SCRIPTS.fetch_add(1, Ordering::Relaxed)
            ));
            let text = format!(
                "[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)\r\n\
                 & $env:PROGRAM {rest}\r\n\
                 exit $LASTEXITCODE\r\n"
            );
            // Windows PowerShell 5.1 reads a script without a byte-order
            // mark as the ANSI code page, which a typed paste never meets;
            // the mark makes it read the line as written
            let bom = if shell == Shell::PowerShell5 {
                "\u{feff}"
            } else {
                ""
            };
            std::fs::write(&script, format!("{bom}{text}"))
                .expect("writing the printed command's script");
            let mut cmd = Command::new(if shell == Shell::Pwsh {
                "pwsh"
            } else {
                "powershell.exe"
            });
            cmd.args(["-NoProfile", "-NonInteractive"]);
            // Windows PowerShell 5.1's default policy refuses a script
            // file; a person's paste is typed, which no policy governs,
            // so this child alone runs its script unrestricted
            if shell == Shell::PowerShell5 {
                cmd.args(["-ExecutionPolicy", "Bypass"]);
            }
            cmd.arg("-File").arg(script);
            cmd
        }
        Shell::Cmd => cmd_line(program, rest),
    };
    cmd.env("PROGRAM", program);
    cmd
}

/// A whole printed line through `shell`, as a person pastes it, with
/// this build's `acq` first on the path: the line may set variables
/// before `acq` in the shell's own syntax (C156). The same runners as
/// [`in_shell`], the line written as is.
pub fn line_in_shell(shell: Shell, line: &str, dir: &Path) -> Command {
    let bin = acq_exe().parent().expect("acq has a directory");
    let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .expect("joining PATH");
    let mut cmd = match shell {
        Shell::Posix => {
            let mut cmd = Command::new("sh");
            cmd.arg("-c").arg(line);
            cmd
        }
        Shell::Pwsh | Shell::PowerShell5 => {
            let script = dir.join(format!("line-{shell:?}.ps1"));
            let bom = if shell == Shell::PowerShell5 {
                "\u{feff}"
            } else {
                ""
            };
            std::fs::write(
                &script,
                format!(
                    "{bom}[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)\r\n\
                     {line}\r\nexit $LASTEXITCODE\r\n"
                ),
            )
            .expect("writing the line's script");
            let mut cmd = Command::new(if shell == Shell::Pwsh {
                "pwsh"
            } else {
                "powershell.exe"
            });
            cmd.args(["-NoProfile", "-NonInteractive"]);
            if shell == Shell::PowerShell5 {
                cmd.args(["-ExecutionPolicy", "Bypass"]);
            }
            cmd.arg("-File").arg(script);
            cmd
        }
        Shell::Cmd => cmd_raw(line),
    };
    cmd.env("PATH", path);
    cmd
}

/// `cmd.exe /d /s /c "line"`, passed raw.
#[cfg(windows)]
fn cmd_raw(line: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd.exe");
    cmd.raw_arg(format!("/d /s /c \"{line}\""));
    cmd
}

/// cmd.exe is Windows' alone.
#[cfg(not(windows))]
fn cmd_raw(_line: &str) -> Command {
    panic!("cmd.exe runs only on Windows")
}

/// `cmd.exe /d /s /c ""program" rest"`, passed raw: cmd strips the outer
/// quotes and runs the line as typed.
#[cfg(windows)]
fn cmd_line(program: &Path, rest: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd.exe");
    cmd.raw_arg(format!("/d /s /c \"\"{}\" {rest}\"", program.display()));
    cmd
}

/// cmd.exe is Windows' alone.
#[cfg(not(windows))]
fn cmd_line(_program: &Path, _rest: &str) -> Command {
    panic!("cmd.exe runs only on Windows")
}

/// An offer's or an undo's printed line, checked against the words
/// beside it (C156): `argv` is the command unquoted, `acq` first, and the
/// line is exactly those words quoted for the shell the child `acq` ran
/// under, the platform's by detection (the isolation list removes
/// `ACQ_SHELL` and `MSYSTEM`). The string and the array cannot disagree.
pub fn offered_line(offer: &serde_json::Value) -> String {
    offered_line_in(offer, Shell::detected(cfg!(windows), false))
}

/// [`offered_line`] for a child that ran with `ACQ_SHELL` declaring
/// `shell`.
pub fn offered_line_in(offer: &serde_json::Value, shell: Shell) -> String {
    let line = offer["request"]
        .as_str()
        .unwrap_or_else(|| panic!("no printed line: {offer}"));
    let argv: Vec<&str> = offer["argv"]
        .as_array()
        .unwrap_or_else(|| panic!("no argv beside the line: {offer}"))
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect();
    assert_eq!(argv.first(), Some(&"acq"), "{offer}");
    let quoted: Vec<String> = argv.iter().map(|w| shell.quoted(w)).collect();
    assert_eq!(
        line,
        quoted.join(" "),
        "the line is its words quoted: {offer}"
    );
    line.to_string()
}

/// An offer's `argv` run with no shell, `extra` after it, as a program
/// runs it, over a world seeded by hand at `world` ([`offline_acq`]):
/// the JSON it answers.
pub fn run_argv(world: &Path, offer: &serde_json::Value, extra: &[&str]) -> serde_json::Value {
    let argv: Vec<&str> = offer["argv"]
        .as_array()
        .unwrap_or_else(|| panic!("no argv: {offer}"))
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect();
    let mut args = argv[1..].to_vec();
    args.extend(extra);
    let out = offline_acq(world, &args);
    assert!(
        out.status.success(),
        "{argv:?} does not run with no shell: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    sole_json(&out)
}

/// The shells this machine runs a printed command through: `sh` off
/// Windows (Git Bash is MSYS's, which rewrites a word that looks like a
/// path); `pwsh` where it is on the path, which the Windows gate
/// requires; on Windows, Windows PowerShell 5.1 and cmd.exe.
pub fn shells_here() -> Vec<Shell> {
    let runs = |program: &str, flag: &str| {
        Command::new(program)
            .args([flag, "exit 0"])
            .output()
            .is_ok_and(|o| o.status.success())
    };
    let mut shells = Vec::new();
    if !cfg!(windows) {
        shells.push(Shell::Posix);
    }
    if runs("pwsh", "-c") {
        shells.push(Shell::Pwsh);
    } else if cfg!(windows) {
        panic!("pwsh is not on the path");
    }
    if cfg!(windows) {
        shells.extend([Shell::PowerShell5, Shell::Cmd]);
    }
    shells
}

/// [`offline_command`], run to its end.
pub fn offline_acq(world: &Path, args: &[&str]) -> Output {
    offline_command(world, args).output().expect("spawning acq")
}

/// The daemon `acq` would itself spawn: the `acqd` beside it.
pub fn acqd() -> PathBuf {
    acqd_beside(acq_exe())
}

/// The mock daemon under `base`, the test owning its pid, once `acq
/// daemon status` sees it running, compatible and mock.
pub fn start_daemon(base: &Path) -> (Proc, u64) {
    shared::start_daemon(acq_exe(), &acqd(), base)
}

/// [`start_daemon`] with `env` on the daemon's own command alone (the
/// journal, [`journal_on`]).
pub fn start_daemon_with(base: &Path, env: &[(&str, &str)]) -> (Proc, u64) {
    shared::start_daemon_with(acq_exe(), &acqd(), base, env)
}

/// The daemon a command under `base` spawned lazily, stopped when the
/// test ends, failure included: a test owns what it starts, and a daemon
/// left to its idle exit holds its database, lock and log open past the
/// scratch's removal. Every harness login returns one ([`login`]), so a
/// test that logs in cannot forget it; [`stop_on_drop`] is for a daemon
/// another command spawned. Held after the scratch, so it drops first. A
/// stop with no daemon to stop is nothing.
///
/// After the stop the guard counts what is left, once, by the harness's
/// own accounting, the endpoints bound under the test's scratch runtime
/// directory ([`sockets_under`]): a daemon's socket derives from its
/// world into that directory and nothing else binds there (C83). The
/// stop returns once the daemon's connection has ended and its endpoint
/// is gone (`acquisition_client::client::Stopped::Gone`), or at the
/// stop's bound, `ACQ_STOP_WITHIN`, which the isolation list widens to
/// 60 s; past it the stop exits 1, which the guard does not read, and the
/// count below says what was left. It counts
/// endpoints, not processes: a daemon that removed its endpoint and
/// lingered would not be seen. One left fails a test that is not
/// already failing, naming it; a failing one prints it beside the
/// failure, since a second panic in a drop aborts.
#[must_use = "the guard stops the daemon its login started when the test ends; \
              bind it to a named local, or drop it where the test says why"]
pub struct StopOnDrop(Option<PathBuf>);

pub fn stop_on_drop(base: &Path) -> StopOnDrop {
    StopOnDrop(Some(base.to_path_buf()))
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        let Some(base) = &self.0 else {
            return;
        };
        let _ = acq(base, &["daemon", "stop"]);
        let left = sockets_under(&scratch_tmp(base));
        if left.is_empty() {
            return;
        }
        let said = format!(
            "a daemon of the test under {} outlived its stop: {left:?}",
            base.display()
        );
        if std::thread::panicking() {
            eprintln!("{said}");
        } else {
            panic!("{said}");
        }
    }
}

/// The guard for the daemon a login under `base` is about to start: inert
/// when a daemon already runs in the world, the test's own
/// ([`start_daemon`]) or an earlier login's, since that one is not this
/// login's to stop. Asked of `acq daemon status --json`, which never
/// spawns, and not read off the runtime directory: on Unix a killed
/// daemon's socket file outlives it.
fn guard_for_login(base: &Path) -> StopOnDrop {
    let status = sole_json(&acq(base, &["daemon", "status", "--json"]));
    if status["running"] == true {
        StopOnDrop(None)
    } else {
        stop_on_drop(base)
    }
}

/// The scripted mock login as `user`, returning the guard that stops the
/// daemon it started ([`StopOnDrop`]).
pub fn login(base: &Path, user: &str) -> StopOnDrop {
    login_with(base, user, &[])
}

/// [`login`] with `env` set on the `acq auth` that starts the daemon: a
/// knob the daemon reads at its start goes here.
pub fn login_with(base: &Path, user: &str, env: &[(&str, &str)]) -> StopOnDrop {
    let guard = guard_for_login(base);
    shared::login(acq_exe(), base, Some(user), env);
    guard
}

/// The scripted mock login as the mock's own user, `env` set on the `acq
/// auth` that starts the daemon.
pub fn login_as_mock(base: &Path, env: &[(&str, &str)]) -> StopOnDrop {
    let guard = guard_for_login(base);
    shared::login(acq_exe(), base, None, env);
    guard
}

// ---- goldens (C122) -------------------------------------------------------

/// A transcript of `acq`'s text commands for a golden: each command as
/// `$ acq <args>`, the facts it must hold as a `# holds` line, its stdout
/// and its stderr apart, and its exit status when not 0. Each command's
/// facts are checked against its own raw output as it runs, before any
/// normalising and whatever the update switch says, so a regeneration
/// that lost a fact from one command fails even where another still
/// prints it; a path under a placeholder may be written in a fact with
/// forward slashes, as the golden writes it ([`placeholder_paths`]), so
/// one fact holds on Windows. A `--json` command is never recorded: JSON is the contract
/// and is asserted by field.
pub struct Transcript {
    base: PathBuf,
    offline: bool,
    text: String,
    facts: usize,
    /// Knobs set over the isolation list on every command, `None`
    /// removing one ([`Transcript::knob`]).
    knobs: Vec<(String, Option<String>)>,
    /// The world was fetched in real time ([`Transcript::fetched_live`]).
    fetched_live: bool,
    /// Values a command drew that the test learns after it ran, each
    /// written as its placeholder ([`Transcript::placeholder`]).
    placeholders: Vec<(String, String)>,
    /// The directory every command runs in ([`Transcript::run_in_base`]),
    /// or the test's own.
    cwd: Option<PathBuf>,
}

impl Transcript {
    /// Commands under [`command`]'s isolation, the world at `base/store`.
    pub fn new(base: &Path) -> Transcript {
        Transcript {
            base: base.to_path_buf(),
            offline: false,
            text: String::new(),
            facts: 0,
            knobs: Vec::new(),
            fetched_live: false,
            placeholders: Vec::new(),
            cwd: None,
        }
    }

    /// Every command runs in the base directory, so a path the test names
    /// relative to it is printed back relative, and a command the text
    /// prints with it reads the same on every platform: an absolute
    /// scratch path is one PowerShell's quoting takes and `sh`'s does not.
    pub fn run_in_base(mut self) -> Transcript {
        self.cwd = Some(self.base.clone());
        self
    }

    /// The world was fetched by the mock daemon in real time, so which of
    /// its locations is the matches' oldest or newest fetch, and whether
    /// they are one, hangs on a second's boundary: the golden writes the
    /// total's fetch clause `(<fetches>)`
    /// ([`fetch_place_rule`]). A seeded world, whose fetch times the test
    /// sets, names them.
    pub fn fetched_live(mut self) -> Transcript {
        self.fetched_live = true;
        self
    }

    /// Every command after this sets `key` to `value` over the isolation
    /// list, or removes it with `None` (`ACQ_JOURNAL`, which the list
    /// sets to `0`, unset so a command reads the world's default).
    pub fn knob(mut self, key: &str, value: Option<&str>) -> Transcript {
        self.knobs
            .push((key.to_string(), value.map(str::to_string)));
        self
    }

    /// A transcript's own rule, outside [`normalise`]'s eleven: `value`,
    /// a word a command drew at random (a saved search's minted id),
    /// is written `<name>` wherever it stands, bare or as a printed
    /// command quoted it for its shell ([`drawn_rule`]), a `# holds`
    /// line's fact among them, so the golden holds what the test learned
    /// and not the draw; each fact was checked with the value as drawn.
    pub fn placeholder(&mut self, value: &str, name: &str) {
        self.placeholders
            .push((value.to_string(), format!("<{name}>")));
    }

    /// [`Transcript::placeholder`], for a word known but quoted another
    /// way by each shell (one with an apostrophe): written as POSIX quotes
    /// it, so the golden is one text on every platform.
    pub fn quoted_one_way(&mut self, word: &str) {
        self.placeholders
            .push((word.to_string(), Shell::Posix.quoted(word)));
    }

    /// Commands under [`offline_command`]'s, the world `world` itself.
    pub fn offline(world: &Path) -> Transcript {
        Transcript {
            offline: true,
            ..Transcript::new(world)
        }
    }

    /// Run `acq <args>`, check that each of `facts` stands in its stdout or
    /// its stderr, record it, and hand back its output.
    pub fn run(&mut self, args: &[&str], facts: &[&str]) -> Output {
        self.run_fed(args, None, facts)
    }

    /// [`Transcript::run`] with `stdin` fed to the command, recorded
    /// beside it.
    pub fn run_fed(&mut self, args: &[&str], stdin: Option<&str>, facts: &[&str]) -> Output {
        assert!(
            !args.contains(&"--json"),
            "acq {args:?}: a --json command is asserted by field, never recorded in a golden"
        );
        let mut cmd = if self.offline {
            offline_command(&self.base, args)
        } else {
            command(&self.base, args)
        };
        for (key, value) in &self.knobs {
            match value {
                Some(value) => cmd.env(key, value),
                None => cmd.env_remove(key),
            };
        }
        if let Some(dir) = &self.cwd {
            cmd.current_dir(dir);
        }
        let out = match stdin {
            None => cmd.output().expect("spawning acq"),
            Some(fed) => {
                use std::io::Write as _;
                let mut child = cmd
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .expect("spawning acq");
                child
                    .stdin
                    .take()
                    .expect("piped")
                    .write_all(fed.as_bytes())
                    .expect("feeding acq");
                child.wait_with_output().expect("acq's output")
            }
        };
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let (shown_out, shown_err) = (placeholder_paths(&stdout), placeholder_paths(&stderr));
        for fact in facts {
            assert!(
                [&stdout, &stderr, &shown_out, &shown_err]
                    .iter()
                    .any(|text| text.contains(fact)),
                "acq {}: the fact {fact:?} is not in what it printed:\n--- stdout\n{stdout}--- stderr\n{stderr}",
                args.join(" ")
            );
        }
        self.facts += facts.len();
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.text.push_str("$ acq");
        for arg in args {
            self.text.push(' ');
            self.text.push_str(&shown_word(arg, &self.base));
        }
        self.text.push('\n');
        if let Some(fed) = stdin {
            self.text.push_str(&format!("--- stdin\n{fed}\n"));
        }
        for fact in facts {
            self.text.push_str(&format!("# holds {fact:?}\n"));
        }
        for (label, stream) in [("stdout", &stdout), ("stderr", &stderr)] {
            if !stream.is_empty() {
                self.text.push_str(&format!("--- {label}\n{stream}"));
                if !stream.ends_with('\n') {
                    self.text.push_str("\n(no final newline)\n");
                }
            }
        }
        match out.status.code() {
            Some(0) => {}
            Some(code) => self.text.push_str(&format!("--- exit {code}\n")),
            None => self.text.push_str("--- exit by a signal\n"),
        }
        out
    }

    /// The transcript under the normaliser's named rules ([`normalise`]).
    fn normalised(&self) -> String {
        let text = drawn_rule(&normalise(&self.text, &self.base), &self.placeholders);
        if self.fetched_live {
            fetch_place_rule(&text)
        } else {
            text
        }
    }
}

/// A transcript's own rule, outside [`normalise`]'s eleven, for the words
/// a command drew at random ([`Transcript::placeholder`]): each of `drawn`, a word and its `<name>`, is
/// written as its name wherever the word stands, and so is the word as a
/// printed command quotes it for any shell `acq` quotes for
/// ([`Shell::quoted`], C156). A draw decides whether a shell quotes it:
/// PowerShell quotes a minted id it would read as a number
/// (`123e45678901`) and leaves every other bare, so the golden holds the
/// word and never its quoting, which the pins of C156 hold.
pub fn drawn_rule(text: &str, drawn: &[(String, String)]) -> String {
    let mut text = text.to_string();
    for (word, name) in drawn {
        let mut spellings: Vec<String> = Shell::DECLARED
            .iter()
            .map(|(_, shell)| shell.quoted(word))
            .collect();
        spellings.push(word.clone());
        // the longest first: the bare word stands inside each quoted one
        spellings.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        spellings.dedup();
        for spelling in spellings {
            text = text.replace(&spelling, name);
        }
    }
    text
}

/// A transcript's own rule, outside [`normalise`]'s eleven, for a world
/// fetched in real time ([`Transcript::fetched_live`]): on a total line
/// and a facts line, the fetch clause is `(<fetches>)`, whichever form it
/// takes. A `# holds` line is the fact as checked and is kept.
pub fn fetch_place_rule(text: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| {
            if is_fact(line) || !(line.starts_with("total ") || line.starts_with("facts: ")) {
                return line.to_string();
            }
            let mut line = line.to_string();
            // Which location is the oldest or the newest hangs on a second, and
            // so does the form: places all fetched in one second are one
            // location, named once. The clause ends at its own ")", the line's
            // last, since a character's place carries a ")" of its own
            // ("(character)") and an undecided count after it holds none.
            if let Some(at) = ["(the oldest fetch ", "(fetched "]
                .iter()
                .find_map(|form| line.find(form))
                && let Some(end) = line.rfind(')')
                && end > at
            {
                line.replace_range(at..=end, "(<fetches>)");
            }
            line
        })
        .collect()
}

/// The normaliser's eleven named rules, in order: CRLF to LF, `scratch`
/// (which a command's words take before their quoting, [`shown_word`]),
/// `log`, `age`, `eta`, `basis`, `token` and `build` line by line, then `job`,
/// `pid` and `progress` over the whole text, since a job's ordinal is
/// counted across the transcript and a job's progress lines are read
/// together. A `# holds` line is the fact as checked and is kept as
/// written. Normalising a normalised text changes nothing (the test
/// module `normaliser.rs` holds that over every committed golden).
pub fn normalise(text: &str, base: &Path) -> String {
    let text: String = text
        .replace("\r\n", "\n")
        .split_inclusive('\n')
        .map(|line| {
            if is_fact(line) {
                return line.to_string();
            }
            let mut line = scratch_rule(line, base);
            line = log_rule(&line);
            line = age_rule(&line);
            line = eta_rule(&line);
            line = basis_rule(&line);
            line = token_rule(&line);
            build_rule(&line)
        })
        .collect();
    progress_rule(&pid_rule(&job_rule(&text)))
}

/// The rule `build`: this build's package version is `<version>`, its
/// contract revision `<contract>` (a digest of the contract's sources,
/// which moves with every edit to them) and the platform as `acq
/// diagnose` names it, `<platform>` (the golden is one text on every
/// runner).
fn build_rule(line: &str) -> String {
    let platform = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    line.replace(env!("CARGO_PKG_VERSION"), "<version>")
        .replace(acquisition_protocol::CONTRACT_REVISION, "<contract>")
        .replace(&platform, "<platform>")
}

/// A `# holds` line: never normalised.
fn is_fact(line: &str) -> bool {
    line.starts_with("# holds ")
}

/// Whether `text` at byte `at` starts a word: the text's start, or after
/// a character that is not a letter, a digit or `_`.
fn word_starts(text: &str, at: usize) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
}

/// The run of ASCII digits at the start of `text` when a word ends after
/// it (none when a letter, a digit or `_` follows), else 0 bytes.
fn digits_word(text: &str) -> usize {
    let n = text.bytes().take_while(u8::is_ascii_digit).count();
    let ends = text[n..]
        .chars()
        .next()
        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
    if n > 0 && ends { n } else { 0 }
}

/// The rule `job`: a job id after `job `, `jobs `, `acq result `,
/// `acq status `, `acq cancel ` or `acq priority `, and each id of an
/// en-dash range or a comma list after it, is `<jN>`, N counting distinct
/// ids by first appearance across the whole transcript, command lines
/// included: `applying 9 requests as job 7` and a later `$ acq result 7`
/// share `<j1>`, and `(jobs 8–16)` reads `(jobs <j2>–<j3>)`. Numbered,
/// since a transcript relates its ids; `<jN>`, never `<job N>`, which a
/// second pass would match. A daemon's job counter is stable by timing
/// alone.
fn job_rule(text: &str) -> String {
    const PREFIXES: [&str; 6] = [
        "acq priority ",
        "acq result ",
        "acq status ",
        "acq cancel ",
        "jobs ",
        "job ",
    ];
    let mut ids: Vec<String> = Vec::new();
    let mut ordinal = |id: &str| -> String {
        let n = match ids.iter().position(|known| known == id) {
            Some(i) => i + 1,
            None => {
                ids.push(id.to_string());
                ids.len()
            }
        };
        format!("<j{n}>")
    };
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        if is_fact(line) {
            out.push_str(line);
            continue;
        }
        let mut at = 0;
        while at < line.len() {
            let rest = &line[at..];
            let prefix = PREFIXES
                .iter()
                .find(|p| rest.starts_with(**p) && word_starts(line, at));
            let Some(prefix) = prefix else {
                let c = rest.chars().next().expect("a character");
                out.push(c);
                at += c.len_utf8();
                continue;
            };
            let mut from = at + prefix.len();
            let n = digits_word(&line[from..]);
            if n == 0 {
                out.push_str(prefix);
                at = from;
                continue;
            }
            out.push_str(prefix);
            out.push_str(&ordinal(&line[from..from + n]));
            from += n;
            // the ids of a range or a list after it
            loop {
                let rest = &line[from..];
                let joint = ["–", ", "].into_iter().find(|j| rest.starts_with(j));
                let Some(joint) = joint else { break };
                let n = digits_word(&rest[joint.len()..]);
                if n == 0 {
                    break;
                }
                out.push_str(joint);
                out.push_str(&ordinal(&rest[joint.len()..joint.len() + n]));
                from += joint.len() + n;
            }
            at = from;
        }
    }
    out
}

/// The rule `pid`: `pid ` and its digits are `pid <pid>`, as `daemon
/// stopped (pid 58345)` prints it; a process id is the system's.
fn pid_rule(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        if is_fact(line) {
            out.push_str(line);
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("pid ") {
            let after = &rest[at + "pid ".len()..];
            let n = digits_word(after);
            out.push_str(&rest[..at + "pid ".len()]);
            if n > 0 && word_starts(rest, at) {
                out.push_str("<pid>");
                rest = &after[n..];
            } else {
                rest = after;
            }
        }
        out.push_str(rest);
    }
    out
}

/// The rule `progress`: of a command's stderr progress lines, `job <id>`
/// then its account in parentheses or a colon, each job's last is kept
/// and the earlier ones go. The first progress line prints whatever
/// state the first poll saw; the last is the terminal one, a job's
/// `done` or an apply's children tally, and always prints. A failed
/// job's report on stderr (`job <id> failed: …`) is no progress line
/// and stands.
fn progress_rule(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let job_of = |line: &str| -> Option<String> {
        let rest = line.strip_prefix("job ")?;
        let end = rest.find([' ', ':']).unwrap_or(rest.len());
        let progress = rest[end..].starts_with(" (") || rest[end..].starts_with(':');
        (end > 0 && progress).then(|| rest[..end].to_string())
    };
    let mut keep = vec![true; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        if lines[i] != "--- stderr\n" {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < lines.len()
            && !lines[end].starts_with("--- ")
            && !lines[end].starts_with("$ acq")
        {
            end += 1;
        }
        let mut last: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for (at, line) in lines.iter().enumerate().take(end).skip(start) {
            if let Some(job) = job_of(line) {
                last.insert(job, at);
            }
        }
        for (at, line) in lines.iter().enumerate().take(end).skip(start) {
            if let Some(job) = job_of(line) {
                keep[at] = last[&job] == at;
            }
        }
        i = end;
    }
    lines
        .iter()
        .zip(keep)
        .filter(|(_, kept)| *kept)
        .map(|(line, _)| *line)
        .collect()
}

/// The words of a printed command, as a shell would split them: on
/// spaces outside single quotes, the quotes taken off (the frontends
/// quote with `shell_quoted`, single quotes alone).
pub fn shell_words(command: &str) -> Vec<String> {
    let (mut words, mut word, mut quoted) = (Vec::new(), String::new(), false);
    for c in command.chars() {
        match c {
            '\'' => quoted = !quoted,
            ' ' if !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// A word as a shell reads it back: bare where it is safe, else quoted.
fn shell_word(word: &str) -> String {
    if !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./=:,@%+".contains(c))
    {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// A command's word as the transcript shows it: the `scratch` rule runs
/// on the word first, and the quoting is judged on that canonical form,
/// `<scratch>` standing for a path of safe characters, so a separator
/// that provoked quoting on one platform (Windows' backslash) provokes
/// none: `--apply=<scratch>/plan.json` on every platform.
pub fn shown_word(word: &str, base: &Path) -> String {
    let shown = scratch_rule(word, base);
    let judged = shown.replace("<scratch>", "scratch");
    if shell_word(&judged) == judged {
        shown
    } else {
        shell_word(&shown)
    }
}

/// The rule `scratch`: the test's base directory, as given, canonicalised,
/// canonicalised as the store spells every path it reports
/// (`acquisition_store::world::canonical`, which on Windows drops the
/// verbatim `\\?\` prefix `std` keeps, and resolves a short name such as
/// `RUNNER~1` to its long one) and, on Windows, with its backslashes
/// doubled as JSON writes them, is `<scratch>`; and a path under it is
/// written with forward slashes to its end (whitespace, a quote, `)`, `,`
/// or `;`), whatever separator it was read with (one backslash, or two as
/// JSON writes them), so one golden reads the same on Windows; so is a path under the placeholders
/// `acq diagnose` prints in place of the store and log directories,
/// `<store>` and `<logs>`.
fn scratch_rule(text: &str, base: &Path) -> String {
    let mut spellings = vec![base.display().to_string()];
    if let Ok(canonical) = std::fs::canonicalize(base) {
        spellings.push(canonical.display().to_string());
    }
    if let Ok(reported) = acquisition_store::world::canonical(base) {
        spellings.push(reported.display().to_string());
    }
    spellings.dedup();
    if cfg!(windows) {
        let doubled: Vec<String> = spellings.iter().map(|s| s.replace('\\', r"\\")).collect();
        spellings.extend(doubled);
    }
    // the longest first, so a canonical path is never half replaced
    spellings.sort_by_key(|s| std::cmp::Reverse(s.len()));
    let mut text = text.to_string();
    for spelling in spellings {
        text = text.replace(&spelling, "<scratch>");
    }
    placeholder_paths(&text)
}

/// Each path under `<scratch>`, `<store>` or `<logs>` written with forward
/// slashes to its end ([`forward_slashes_under`]): the scratch rule's
/// second half, which a [`Transcript`]'s facts are also read under.
fn placeholder_paths(text: &str) -> String {
    ["<scratch>", "<store>", "<logs>"]
        .iter()
        .fold(text.to_string(), |text, placeholder| {
            forward_slashes_under(&text, placeholder)
        })
}

/// Each path that starts `placeholder` and a separator, written with
/// forward slashes to its end; any other `placeholder` is left as it is.
fn forward_slashes_under(text: &str, placeholder: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(placeholder) {
        out.push_str(&rest[..at + placeholder.len()]);
        let tail = &rest[at + placeholder.len()..];
        if !tail.starts_with(['\\', '/']) {
            rest = tail;
            continue;
        }
        let end = tail
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')' | ',' | ';'))
            .unwrap_or(tail.len());
        out.push_str(&tail[..end].replace("\\\\", "/").replace('\\', "/"));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// The rule `log`: a log path under the scratch, `<scratch>`, a
/// separator, `logs`, a separator and the world's id (twelve hex digits)
/// before the next separator, is `<scratch>/logs/<world>/` and the rest
/// of the path to its end, written with forward slashes whatever
/// separator it was read with (one backslash, or two as JSON writes
/// them), so a golden reads the same on Windows. The id is a hash of the
/// world's root (`World::id`), and a test's root is a fresh scratch
/// directory, so it differs run to run; the provider and the file after
/// it stay, so a log path that moves still fails the golden, and a path
/// not under the scratch is never touched.
fn log_rule(text: &str) -> String {
    const SEPARATORS: [&str; 3] = ["\\\\", "\\", "/"];
    let separator = |s: &str| {
        SEPARATORS
            .iter()
            .find(|sep| s.starts_with(**sep))
            .map(|sep| sep.len())
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("<scratch>") {
        out.push_str(&rest[..at + "<scratch>".len()]);
        let after = &rest[at + "<scratch>".len()..];
        let recognised = separator(after).and_then(|one| {
            let logs = after[one..].strip_prefix("logs")?;
            let two = separator(logs)?;
            let id = logs[two..].get(..12)?;
            let hex = id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            let three = separator(&logs[two + 12..])?;
            hex.then_some(after.len() - logs.len() + two + 12 + three)
        });
        let Some(consumed) = recognised else {
            rest = after;
            continue;
        };
        out.push_str("/logs/<world>/");
        // the rest of the path, to its end, with forward slashes
        let tail = &after[consumed..];
        let end = tail
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')' | ',' | ';'))
            .unwrap_or(tail.len());
        out.push_str(&tail[..end].replace("\\\\", "/").replace('\\', "/"));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// The rule `age`: `<n>s ago`, `<n>m ago`, `<n>h ago` and `<n>d ago` are
/// `<age> ago`, since a seeded fetch grows older every day, and an age a
/// plan measures before itself, `<n>s before the plan`, is `<age> before
/// the plan`, since the gap between a seeded listing and the compile is
/// the test's own timing. An age padded in a table's cell, two spaces or
/// more after it, keeps the cell's width, the age and those spaces, so
/// `9s ago` and `10s ago` in one column read the same, never
/// with fewer than one space; one space after an age is prose or a
/// separator and stays one.
fn age_rule(text: &str) -> String {
    aged_before(&aged_before(text, " ago"), " before the plan")
}

/// Every `<n><unit>` that `suffix` follows in `text` as `<age>`
/// ([`age_rule`]).
fn aged_before(text: &str, suffix: &str) -> String {
    let masked = format!("<age>{suffix}");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(suffix) {
        let head = &rest[..at];
        let bytes = head.as_bytes();
        let n = bytes.len();
        let mut start = n;
        if n >= 2 && matches!(bytes[n - 1], b's' | b'm' | b'h' | b'd') {
            let mut i = n - 1;
            while i > 0 && bytes[i - 1].is_ascii_digit() {
                i -= 1;
            }
            let bounded = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            if i < n - 1 && bounded {
                start = i;
            }
        }
        rest = &rest[at + suffix.len()..];
        if start < n {
            out.push_str(&head[..start]);
            out.push_str(&masked);
            let pad = rest.len() - rest.trim_start_matches(' ').len();
            if pad > 1 {
                let cell = n - start + suffix.len() + pad;
                out.push_str(&" ".repeat(cell.saturating_sub(masked.len()).max(1)));
                rest = &rest[pad..];
            }
        } else {
            out.push_str(head);
            out.push_str(suffix);
        }
    }
    out.push_str(rest);
    out
}

/// The rule `eta`: a line that ends ` — ~<n>s`, a plan quote's wait, ends
/// ` — ~<eta>s`. The wait is the window's length less the real age of its
/// oldest send, so it moves with the run's speed; its exact seconds are
/// the limiter's unit tests', at fixed instants. Only the line's end is
/// read, behind the dash the quote writes, so a `~<n>s` elsewhere (a
/// token's lifetime, a job's wait) is left as it is, and `ready` stays.
fn eta_rule(text: &str) -> String {
    let (body, newline) = match text.strip_suffix('\n') {
        Some(body) => (body, "\n"),
        None => (text, ""),
    };
    let Some(head) = body.strip_suffix('s') else {
        return text.to_string();
    };
    let digits = head.len() - head.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    match head[..head.len() - digits].strip_suffix(" — ~") {
        Some(before) if digits > 0 => format!("{before} — ~<eta>s{newline}"),
        _ => text.to_string(),
    }
}

/// The rule `basis`: the basis line's store and build digests are
/// `<store>` and `<build>`; the build's changes with every source edit.
fn basis_rule(text: &str) -> String {
    let digest = |line: &str, word: &str, with: &str| -> String {
        let key = format!("{word} ");
        match line.find(&key) {
            Some(at) => {
                let from = at + key.len();
                let to = line[from..].find(' ').map_or(line.len(), |n| from + n);
                format!("{}{with}{}", &line[..from], &line[to..])
            }
            None => line.to_string(),
        }
    };
    text.split_inclusive('\n')
        .map(|line| {
            if line.starts_with("basis   store ") {
                digest(&digest(line, "store", "<store>"), "build", "<build>")
            } else {
                line.to_string()
            }
        })
        .collect()
}

/// The rule `token`: a continuation token, `acq1.` and its encoding, is
/// `acq1.<token>`.
fn token_rule(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("acq1.") {
        out.push_str(&rest[..at]);
        let after = &rest[at + "acq1.".len()..];
        let n = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .map(char::len_utf8)
            .sum::<usize>();
        out.push_str(if n > 0 { "acq1.<token>" } else { "acq1." });
        rest = &after[n..];
    }
    out.push_str(rest);
    out
}

/// Compare `transcript` with the golden `<stem>/<name>.txt` under
/// `tests/goldens/` (`file` is the calling test file's `file!()`), or
/// write it under `ACQ_UPDATE_FIXTURES=1`. A transcript whose commands
/// carry no fact is refused, whatever the switch: a golden names what a
/// reader must find (C122).
pub fn golden(file: &str, name: &str, transcript: &Transcript) {
    assert!(
        transcript.facts > 0,
        "golden {name}: no command carries a fact; name the words a reader must find (C122)"
    );
    let stem = Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("a test file's stem");
    let shown = format!("crates/acquisition-cli/tests/goldens/{stem}/{name}.txt");
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens")
        .join(stem)
        .join(format!("{name}.txt"));
    let actual = format!(
        "# golden {stem}/{name}: acq's text, normalised (C122). Each `# holds` line is a fact \
         checked in that command's own output; regenerate under ACQ_UPDATE_FIXTURES=1 and read \
         the diff.\n\n{}",
        transcript.normalised()
    );
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the goldens directory");
        std::fs::write(&path, &actual).expect("writing the golden");
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{shown}: {e}"));
    // The test binary that runs this file: `main`, whose tests are named
    // for their module and filtered by it, or a file's own (one that sets
    // the process environment, C122), run whole.
    let binary = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.file_stem()?.to_str()?.rsplit_once('-')?.0.to_string()))
        .unwrap_or_else(|| "main".to_string());
    let rerun = if binary == "main" {
        format!("--test main {stem}")
    } else {
        format!("--test {binary}")
    };
    same_text(
        &expected,
        &actual,
        &shown,
        &format!("ACQ_UPDATE_FIXTURES=1 cargo test -p acquisition-cli {rerun}"),
    );
}
