//! The launch (`src/launch.rs`), held with no window opened: a stand-in
//! browser the test writes, named by `--browser`, records the arguments
//! it was started with, writes a file into the profile it was handed, as
//! a browser does, and exits.

use crate::harness;
use std::path::{Path, PathBuf};

/// The stand-in under `dir`, writing its arguments to `record`, one a
/// line where the platform's shell hands them over one by one: a `sh`
/// script, or on Windows a `.cmd`, which records its command tail whole
/// (cmd splits an argument at `=`).
fn stand_in(dir: &Path, record: &Path) -> PathBuf {
    if cfg!(windows) {
        let path = dir.join("browser.cmd");
        std::fs::write(
            &path,
            format!("@echo off\r\n>\"{}\" echo %*\r\n", record.display()),
        )
        .expect("writing the stand-in");
        path
    } else {
        let path = dir.join("browser");
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\n: > '{record}'\nfor a in \"$@\"; do\n  printf '%s\\n' \"$a\" >> '{record}'\n  \
                 case $a in --user-data-dir=*) printf x > \"${{a#--user-data-dir=}}/Local State\";; esac\ndone\n",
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

/// The launch, from its first line to its end: the program prints the URL
/// first, starts the browser `--browser` names with the URL as an app
/// window and a profile made under the system's temporary folder (the
/// harness points it into the test's scratch), ends on its own, with
/// success, when that browser exits, and leaves no profile, though the
/// browser wrote into it (no wait but the runner's hang ceiling, C137:
/// the program ends, or the test is ended). A `--browser` that is no file is refused before
/// anything is printed or bound.
#[test]
fn the_window_opens_in_the_browser_named_and_ends_with_it_leaving_no_profile() {
    let scratch = harness::world("launch");
    let record = scratch.0.join("args.txt");
    let browser = stand_in(&scratch.0, &record);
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
    let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert!(out.status.success(), "acq-desktop failed: {stderr}");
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
