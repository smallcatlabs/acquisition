//! A daemon refusal through the binary carries its closed kind beside
//! the message under `--json` (C85; additive under C53), and the text
//! mode prints the message alone: the kind is for a program to branch on,
//! never a prefix on prose. And the login's own ends: its words where it
//! fails, and what it leaves where it succeeds and a step after it does
//! not.

use crate::harness;

use harness::{acq, sole_json, start_daemon};
use serde_json::json;

#[test]
fn c85_a_refusal_carries_its_kind_in_json_and_only_its_message_in_text() {
    let scratch = harness::scratch("kind");
    let base = scratch.0.clone();
    let (_daemon, _) = start_daemon(&base);

    let out = acq(&base, &["status", "999", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        sole_json(&out),
        serde_json::json!({ "error": "no job 999", "kind": "unknown_job" })
    );

    let out = acq(&base, &["stashes", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let report = sole_json(&out);
    assert_eq!(report["kind"], "not_logged_in", "{report}");
    assert!(
        report["error"].as_str().unwrap().contains("acq auth"),
        "{report}"
    );

    // Stays a literal: one refusal line, held whole by this equality.
    let out = acq(&base, &["status", "999"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.trim(), "Error: no job 999", "{stderr}");

    // No daemon to ask: the ledger holds no such job, in the daemon's
    // word for an id it does not remember, with the command that starts
    // a daemon (C45).
    let _ = acq(&base, &["daemon", "stop"]);
    let out = acq(&base, &["status", "999", "--json"]);
    let report = sole_json(&out);
    assert_eq!(report["kind"], "unknown_job", "{report}");
    assert!(report["next"].is_string(), "{report}");
    assert!(
        report["error"].as_str().unwrap().contains("not running"),
        "{report}"
    );
}

/// C144 (every keyring result reaches the words): `auth logout` says what the
/// keyring did, text and `--json`, from the answer's `keyring` field. The mock
/// world runs with the keyring off (`ACQ_NO_KEYRING`), where a clear tries
/// nothing: a logout exits 0 and says the keyring is off and nothing was
/// cleared, whether the sole account known is live, is not, or has no daemon
/// running to be live in, which starts one (C237, the door a forget takes).
/// With none named and several known a running daemon ends the one session it
/// holds; with none known, or several and no daemon, the door refuses and
/// starts none. A daemon that may not start is the refusal, never a logout.
#[test]
fn c144_logout_json_says_what_the_keyring_did() {
    let scratch = harness::scratch("logout");
    let base = scratch.0.clone();
    let off = |args: &[&str]| {
        let out = acq(&base, args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
        assert!(out.stderr.is_empty(), "{args:?}: {out:?}");
        let said = String::from_utf8_lossy(&out.stdout);
        assert_eq!(said.trim(), "logged out (keyring off, nothing cleared)");
    };
    let refused = |kind: &str| {
        let out = acq(&base, &["auth", "logout", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let report = sole_json(&out);
        assert_eq!(report["kind"], kind, "{report}");
    };
    let stop = || {
        let out = acq(&base, &["daemon", "stop"]);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
    };

    refused("not_logged_in");
    assert!(harness::no_daemon_appeared(&base), "a refusal started one");

    let _daemon = harness::login(&base, "Alice");
    let out = acq(&base, &["auth", "logout", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        sole_json(&out),
        json!({ "logged_out": true, "account": null, "keyring": "off" })
    );
    off(&["auth", "logout"]);

    // no daemon running: one is started, or the logout is refused
    stop();
    let out = harness::command(&base, &["auth", "logout", "--json"])
        .env("ACQ_NO_SPAWN", "1")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(sole_json(&out)["kind"], "no_daemon", "{out:?}");
    off(&["auth", "logout"]);
    stop();
    off(&["auth", "logout", "--account", "Alice"]);

    // two known and one live
    let _login = harness::login(&base, "Bob");
    off(&["auth", "logout"]);
    refused("not_logged_in");
    stop();
    refused("ambiguous_account");
    assert!(harness::no_daemon_appeared(&base), "a refusal started one");
}

/// C144: `--json` reads the keyring's outcome from the answer's field,
/// never from the daemon's sentence. The mock username `keyring entry
/// cleared`, logged out with the keyring off, answers `keyring: "off"`;
/// a reader that searched the sentence would find the username's words
/// in it and say `cleared` although nothing was.
#[test]
fn c144_logout_json_reads_the_keyring_field_not_the_sentence() {
    let scratch = harness::scratch("forged");
    let base = scratch.0.clone();
    let _daemon = harness::login(&base, "keyring+entry+cleared");
    let out = acq(&base, &["auth", "logout", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let report = sole_json(&out);
    assert_eq!(report["keyring"], "off", "{report}");
}

/// C156: a printed command pasted into cmd.exe keeps its single quotes and
/// splits its quoted words, so the parser refuses it; on Windows the
/// refusal then names the shell the commands are for (a hint that ran
/// only after a command parsed would never run for this one). Elsewhere
/// no shell leaves such words, and nothing is said.
#[test]
fn c156_a_refused_cmd_paste_names_the_shell_the_commands_are_for() {
    let scratch = harness::scratch("cmd-paste");
    let pasted = ["search", "'rarity=rare", "is:corrupted'"];
    let out = harness::offline_acq(&scratch.0, &pasted);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        said.contains("cmd.exe")
            && said.contains("PowerShell 7.3 or newer")
            && said.contains("`set ACQ_SHELL=cmd`"),
        cfg!(windows),
        "{said}"
    );
    // declared, on any platform: PowerShell 7.3 names the remedy, and a
    // shell that is cmd.exe already has nothing to say
    for (shell, named) in [("pwsh", true), ("cmd", false), ("posix", false)] {
        let out = harness::offline_command(&scratch.0, &pasted)
            .env("ACQ_SHELL", shell)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{shell}: {out:?}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            said.contains("`set ACQ_SHELL=cmd`"),
            named,
            "{shell}: {said}"
        );
    }
}

/// C210 (an account is its id on the socket), at the CLI: `auth check`
/// says which account it verified, whichever logged in last, and its
/// `--json` is headed by that account's name and id; `auth status` lists
/// as other accounts those no live session's id names, so an account
/// recorded under a live one's exact name (a rename at GGG's side) is
/// still listed.
#[test]
fn c210_a_check_names_the_account_it_verified_and_status_tells_accounts_apart_by_id() {
    let scratch = harness::scratch("check");
    let base = scratch.0.clone();
    let _daemon = harness::login(&base, "Alice");
    let _second = harness::login(&base, "Bob");
    let mock = base.join("store").join("mock");
    let entry = |name: &str| {
        let index = acquisition_store::Index::load(&mock).unwrap();
        let entry = index.resolve(Some(name)).unwrap();
        (
            entry.username.clone(),
            entry.uuid.clone().expect("a login records the uuid"),
        )
    };
    let (alice, alice_id) = entry("Alice");
    let (bob, bob_id) = entry("Bob");
    for (name, username, id) in [("Alice", &alice, &alice_id), ("Bob", &bob, &bob_id)] {
        let out = acq(&base, &["--account", name, "auth", "check"]);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            said.starts_with(&format!(
                "session verified for {username} (live token round-trip succeeded)\n"
            )),
            "{said}"
        );
        let doc = sole_json(&acq(&base, &["--account", name, "auth", "check", "--json"]));
        assert_eq!(
            (&doc["username"], &doc["uuid"]),
            (&json!(username), &json!(id)),
            "{doc}"
        );
        let rows = doc["accounts"].as_array().unwrap();
        assert!(
            rows.iter()
                .any(|row| row["username"] == json!(username) && row["uuid"] == json!(id)),
            "{doc}"
        );
        assert_eq!(rows.len(), 2, "{doc}");
    }

    // Bob logs out, and his row is then recorded under Alice's exact
    // name, as a rename at GGG's side would leave it: Alice is live, and
    // the row that is not hers is still listed as another account.
    let out = acq(&base, &["--account", "Bob", "auth", "logout"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let index = mock.join("accounts.json");
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    let row = doc["accounts"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["uuid"] == json!(bob_id))
        .expect("Bob's row");
    row["username"] = json!(alice);
    std::fs::write(&index, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let out = acq(&base, &["auth", "status"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        said.contains(&format!("logged in as {alice}:"))
            && said.contains(&format!("other accounts: {alice} (not persisted)")),
        "{said}"
    );
}

/// C144's retry command runs as printed (part of issue #16, printed commands
/// quoted for the shell): the account `Alice Smith` is named by its uuid, which
/// no shell splits or quotes (C156; a quoted username would follow the daemon's
/// shell, not the paster's), so the command `sh` reads back is one `--account`,
/// which clap parses and the daemon resolves; a bare `Alice Smith` would be
/// two words, and clap would refuse the line. The command is run by `sh` exactly as
/// printed, with this build's `acq` first on the path, in the same mock world.
#[cfg(unix)]
#[test]
fn c144_the_printed_logout_command_runs_as_printed() {
    let scratch = harness::scratch("retry");
    let base = scratch.0.clone();
    let _daemon = harness::login(&base, "Alice+Smith");
    // A keyring-off logout succeeds and prints no command; one whose
    // index cannot be read fails, and its words carry the command that
    // clears the entry with the keyring on. The index is unreadable for
    // that one logout.
    let index = base.join("store").join("mock").join("accounts.json");
    assert!(index.exists(), "{index:?}");
    unreadable(&index, true);
    let out = acq(&base, &["auth", "logout"]);
    unreadable(&index, false);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    let printed = said
        .split_once("with it on, `")
        .and_then(|(_, rest)| rest.split_once('`'))
        .map(|(command, _)| command.to_string())
        .unwrap_or_else(|| panic!("no command in the words: {said}"));
    // the account by its uuid, a word no shell quotes, so the line runs
    // as printed in whichever shell it is pasted into (C156)
    let uuid = acquisition_store::Index::load(&base.join("store").join("mock"))
        .unwrap()
        .resolve(Some("Alice Smith"))
        .unwrap()
        .uuid
        .clone()
        .expect("a login records the uuid");
    assert_eq!(printed, format!("acq auth logout --account {uuid}"));

    let bin = harness::acq_exe().parent().unwrap();
    let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let mut sh = harness::command_of(std::path::Path::new("/bin/sh"), &base, &["-c", &printed]);
    let out = sh.env("PATH", path).output().expect("running sh");
    let said = String::from_utf8_lossy(&out.stderr);
    assert_ne!(out.status.code(), Some(2), "clap refused the line: {said}");
    assert_eq!(
        out.status.code(),
        Some(0),
        "the daemon resolved the account: {said}"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "logged out (keyring off, nothing cleared)"
    );
}

/// A file made unreadable, or readable again.
#[cfg(unix)]
fn unreadable(file: &std::path::Path, shut: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if shut { 0o000 } else { 0o644 };
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// The login's wait is the daemon's: under `ACQ_LOGIN_WITHIN=0` on the
/// `acq auth` that starts the daemon, the browser wait expires at once
/// and the CLI ends with the daemon's words, never with a bound of its
/// own; the CLI never gives up on a late callback while the daemon
/// still registers the session.
#[test]
fn the_login_ends_with_the_daemons_words_not_a_bound_of_its_own() {
    let scratch = harness::scratch("within");
    let base = scratch.0.clone();
    let _daemon = harness::stop_on_drop(&base);
    let out = harness::command(&base, &["auth", "--no-browser"])
        .env("ACQ_LOGIN_WITHIN", "0")
        .output()
        .expect("spawning acq auth");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("login failed: the browser did not complete the login within 0 s"),
        "{stderr}"
    );
    assert!(stderr.contains("start the login again"), "{stderr}");
    assert!(!stderr.contains("5 minutes"), "{stderr}");
}

/// Where a login ends (#480), the account it logged in is opened once
/// through the writing door, so both of its files stand after `acq auth`
/// alone. Where that open is refused (here, a directory standing where
/// the file of prices and the sync policy goes), the login still stands
/// and exits 0, `--json` prints the login's document and nothing else on
/// stdout, and the refusal is one note on stderr in this terminal's words.
/// Of two accounts under one name, the files made are those of the one
/// that signed in, by its id (C210).
#[test]
fn a_login_makes_both_of_its_accounts_files_and_a_refused_open_leaves_it_standing() {
    use std::io::{BufRead as _, Read as _};
    let scratch = harness::scratch("both-files");
    let base = scratch.0.clone();
    let mock = base.join("store").join("mock");
    // an account another login left under the name of the last to sign in
    acquisition_store::Index::load(&mock)
        .and_then(|mut index| index.record_login("Bob", "u-twin", false, 1))
        .unwrap();
    let _daemon = harness::login(&base, "Alice");
    let index = acquisition_store::Index::load(&mock).unwrap();
    let entry = index.resolve(Some("Alice")).unwrap();
    let facts = entry.facts_path(&mock);
    let intent = acquisition_store::annotations_path(&mock, entry.uuid.as_deref().expect("its id"));
    assert!(facts.is_file(), "{facts:?}");
    assert!(intent.is_file(), "{intent:?}");

    for made in std::fs::read_dir(&mock).unwrap() {
        let made = made.unwrap().path();
        if made
            .to_string_lossy()
            .starts_with(&*intent.to_string_lossy())
        {
            std::fs::remove_file(&made).unwrap();
        }
    }
    std::fs::create_dir(&intent).unwrap();
    let mut child = harness::command(&base, &["auth", "--no-browser", "--json"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawning acq auth");
    let mut stdout = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut first = String::new();
    stdout.read_line(&mut first).unwrap();
    let first: serde_json::Value = serde_json::from_str(&first).unwrap();
    harness::approve(first["authorize_url"].as_str().unwrap(), Some("Alice"));
    let mut rest = String::new();
    stdout.read_to_string(&mut rest).unwrap();
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    let status: serde_json::Value = serde_json::from_str(&rest)
        .unwrap_or_else(|e| panic!("stdout after the link is not one document ({e}): {rest}"));
    assert_eq!(status["login_ok"], json!("Alice"), "{status}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    // the note says the login stands, then the staged cause: the file of
    // what is set by hand, named, could not be opened
    let cause = stderr
        .strip_prefix(
            "note: the login stands, but the store of Alice was not opened to make its files: ",
        )
        .unwrap_or_else(|| panic!("{stderr}"));
    assert!(
        cause.starts_with(
            "the file that keeps what you set by hand (prices, the sync policy, saved searches) \
             could not be read or written ("
        ) && cause.contains(&intent.display().to_string()),
        "{stderr}"
    );
    assert!(intent.is_dir(), "the refused open left what it found");

    let _daemon = harness::login(&base, "Bob");
    let index = acquisition_store::Index::load(&mock).unwrap();
    let mut bobs: Vec<(bool, bool)> = index
        .entries()
        .iter()
        .filter(|entry| entry.username == "Bob")
        .map(|entry| {
            let id = entry.uuid.as_deref().expect("its id");
            let made = acquisition_store::annotations_path(&mock, id).is_file();
            (id == "u-twin", made)
        })
        .collect();
    bobs.sort();
    assert_eq!(
        bobs,
        [(false, true), (true, false)],
        "(the twin, its file made)"
    );
}

/// C156 — every word of the quoting's one table (the search crate's
/// `shell-words.json`), quoted for a shell, reaches `acq` whole when that
/// shell runs the line: `sh` off Windows, `pwsh` where it is on the path,
/// and on Windows Windows PowerShell 5.1 (`powershell.exe`) and cmd.exe.
/// The word stands where a verb would, so the parser's refusal names it
/// back, in quotes, as `acq` split it from its command line. Git Bash is
/// left to the Git Bash route test: MSYS rewrites a word that looks like
/// a path before any program sees it, whatever its quoting.
#[test]
fn c156_every_printed_word_reaches_the_program_whole_through_each_shell() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../acquisition-search/tests/shell-words.json"
    ))
    .unwrap();
    let scratch = harness::scratch("shells");
    let base = scratch.0.clone();
    let shells = harness::shells_here();
    // every word through every shell before the verdict, so one run on
    // the Windows gate names each word a shell did not carry
    let mut wrong = Vec::new();
    for shell in &shells {
        for row in &rows {
            let word = row["word"].as_str().unwrap();
            let quoted = shell.quoted(word);
            let mut cmd = harness::in_shell(
                *shell,
                harness::acq_exe(),
                &format!("--json {quoted}"),
                &base,
            );
            harness::isolate(&mut cmd, &base);
            cmd.env("ACQ_NO_SPAWN", "1");
            let out = cmd.output().unwrap();
            let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
                panic!(
                    "{shell:?}, {quoted}: {e}: {}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                )
            });
            let said = doc["error"].as_str().unwrap_or_default();
            let got = said
                .strip_prefix("unrecognized subcommand '")
                .and_then(|rest| rest.split_once("'\n"))
                .map(|(got, _)| got);
            if got != Some(word) || out.status.code() != Some(2) {
                wrong.push(format!(
                    "{shell:?}: {word:?} quoted {quoted} reached acq as {got:?}, exit {:?}: {said}",
                    out.status.code()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    eprintln!("ran through: {shells:?}");
}

/// C156: the pattern example `--describe`'s help prints is the portable
/// form, `--describe=~resist`, which no declared shell expands (`~` after `=`
/// is no home directory) and none needs quoted. Run as the help prints
/// it, unquoted, through every shell this machine has, the pattern
/// reaches describe whole.
#[test]
fn c156_the_describe_pattern_example_runs_as_printed_through_each_shell() {
    let scratch = harness::scratch("shells-describe");
    let base = scratch.0.clone();
    let example = "--describe=~resist";
    let help = String::from_utf8(acq(&base, &["search", "--help"]).stdout).unwrap();
    assert!(help.contains(&format!("`{example}`")), "{help}");
    let mut wrong = Vec::new();
    for shell in harness::shells_here() {
        let mut cmd = harness::in_shell(
            shell,
            harness::acq_exe(),
            &format!("--json search {example}"),
            &base,
        );
        harness::isolate(&mut cmd, &base);
        cmd.env("ACQ_NO_SPAWN", "1");
        let out = cmd.output().unwrap();
        let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
        if doc["patterns"][0]["pattern"] != "~resist" || !out.status.success() {
            wrong.push(format!(
                "{shell:?}: {example} answered {doc}{}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// C156: a printed command that sets variables before `acq` sets them in the
/// declared shell's own syntax, so the no-daemon remedy's line runs as printed
/// in each: run through every shell this machine has, with a store root holding
/// a space, an apostrophe and `%`, `acq` reads the provider and the root the
/// line set, and its refusal for a world with no account names that root back.
#[test]
fn c156_a_line_that_sets_variables_runs_as_printed_through_each_shell() {
    let scratch = harness::scratch("shell-env");
    let root = scratch.0.join("o'k 100% dir");
    std::fs::create_dir_all(&root).unwrap();
    let root_text = root.display().to_string();
    let mut wrong = Vec::new();
    for shell in harness::shells_here() {
        let line = shell.with_environment(
            &[("ACQ_PROVIDER", "mock"), ("ACQ_STORE_DIR", &root_text)],
            "acq --json tabs",
        );
        let mut cmd = harness::line_in_shell(shell, &line, &scratch.0);
        harness::isolate(&mut cmd, &scratch.0);
        // the line sets these; the isolation's own values must not stand
        cmd.env_remove("ACQ_PROVIDER").env_remove("ACQ_STORE_DIR");
        cmd.env("ACQ_NO_SPAWN", "1");
        let out = cmd.output().unwrap();
        let said = serde_json::from_slice::<serde_json::Value>(&out.stdout)
            .ok()
            .and_then(|doc| doc["error"].as_str().map(str::to_string))
            .unwrap_or_default();
        let named = root.join("mock").display().to_string();
        if !(said.contains(&named) && said.contains("(provider mock)")) {
            wrong.push(format!(
                "{shell:?}: `{line}`: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
