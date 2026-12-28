//! The browser harness itself (C187,
//! `acquisition-client/tests/harness/browser.rs`): what it does where no
//! browser is found or the one started never listens, and that a test's
//! folder, a browser's profile in it, is removed or fails its test.

use crate::harness;

/// The harness refuses a browser that exits before its debugging
/// protocol listens, at once and naming how it exited. The program
/// stands in for such a browser: it refuses the browser's flags and exits.
#[test]
fn a_browser_that_exits_before_it_listens_is_refused_at_once() {
    let scratch = harness::scratch("browserexit");
    let profile = harness::profile_of(&scratch);
    let refused = match harness::start_browser_at(harness::exe(), &profile) {
        Ok(_) => panic!("the program was taken for a listening browser"),
        Err(e) => e,
    };
    assert!(
        refused.contains("exited before its debugging protocol listened"),
        "{refused}"
    );
    // `exit status: 2` on Unix, `exit code: 2` on Windows: a usage refusal
    assert!(refused.contains(": 2)"), "{refused}");
}

/// Wait for a process that was killed to run no more: gone, or a zombie
/// its new parent has yet to reap.
#[cfg(unix)]
fn ended(pid: &str) {
    let deadline = std::time::Instant::now() + harness::HANG;
    loop {
        let ps = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", pid])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&ps.stdout).trim().to_string();
        if state.is_empty() || state.starts_with('Z') {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "process {pid} still runs: {state}"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// A browser that exits and leaves a child holding its standard error is
/// one that exited, refused as such and not started again.
#[cfg(unix)]
#[test]
fn a_browser_that_exits_leaving_a_child_is_refused_as_exited() {
    use std::os::unix::fs::PermissionsExt as _;
    let scratch = harness::scratch("browserleft");
    let profile = harness::profile_of(&scratch);
    let exe = scratch.0.join("browser");
    let left = scratch.0.join("left");
    std::fs::write(
        &exe,
        format!(
            "#!/bin/sh\nsleep 600 &\necho $! >> '{}'\nexit 2\n",
            left.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    let limit = std::time::Duration::from_secs(2);
    let started = harness::start_browser_within(&exe, &profile, limit).map(|_| ());
    let children = std::fs::read_to_string(&left).unwrap();
    for child in children.lines() {
        let _ = std::process::Command::new("kill").arg(child).status();
        ended(child);
    }
    let refused = started.expect_err("it never listened");
    assert!(refused.contains("exited before"), "{refused}");
    assert_eq!(children.lines().count(), 1, "started once");
}

/// A browser that hangs as it starts, waiting for a child of its own, is
/// ended with that child and another is started; one that hangs at every
/// start is refused by name, with how often it was tried. A script stands
/// in for the browser: it hangs at as many starts as the file beside it
/// says, and writes its process ids there.
#[cfg(unix)]
#[test]
fn a_browser_that_hangs_as_it_starts_is_ended_and_started_again() {
    use std::os::unix::fs::PermissionsExt as _;
    let scratch = harness::scratch("browserhang");
    let profile = harness::profile_of(&scratch);
    let exe = scratch.0.join("browser");
    let (hangs, pids) = (scratch.0.join("hangs"), scratch.0.join("pids"));
    std::fs::write(
        &exe,
        format!(
            "#!/bin/sh\necho $$ >> '{pids}'\nleft=$(cat '{hangs}')\n\
             if [ \"$left\" -gt 0 ]; then echo $((left - 1)) > '{hangs}'; \
             sleep 600 & echo $! >> '{pids}'; wait; fi\n\
             echo 'DevTools listening on ws://stand-in' >&2\nexec sleep 600\n",
            pids = pids.display(),
            hangs = hangs.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    let started = || -> Vec<String> {
        let read = std::fs::read_to_string(&pids).unwrap();
        read.lines().map(str::to_string).collect()
    };
    let limit = std::time::Duration::from_secs(2);

    std::fs::write(&hangs, "1").unwrap();
    let browser = harness::start_browser_within(&exe, &profile, limit)
        .unwrap_or_else(|e| panic!("the second start listens: {e}"));
    assert_eq!(browser.endpoint, "ws://stand-in");
    let [hung, child, second] = &started()[..] else {
        panic!("two starts and one child: {:?}", started());
    };
    assert_eq!(browser.proc.id().to_string(), *second);
    ended(hung);
    ended(child);
    drop(browser);

    std::fs::write(&hangs, "9").unwrap();
    let refused = match harness::start_browser_within(&exe, &profile, limit) {
        Ok(_) => panic!("a browser that always hangs was taken for one that listens"),
        Err(e) => e,
    };
    assert!(refused.contains("was started 3 times"), "{refused}");
    assert_eq!(started().len(), 3 + 6, "three starts, a child each");
}

/// The locator fails, never skips: with no browser where it looks, and
/// none named, it refuses naming `ACQ_TEST_BROWSER` and every path it
/// tried; a named one that is no file is refused naming it.
#[test]
fn no_browser_found_is_a_refusal_naming_the_variable_and_each_path() {
    let scratch = harness::scratch("browserlocate");
    let known = vec![scratch.0.join("no-chrome"), scratch.0.join("no-edge.exe")];
    let refused = harness::locate_browser(None, &known).expect_err("nothing to find");
    assert!(refused.contains("ACQ_TEST_BROWSER"), "{refused}");
    for path in &known {
        assert!(refused.contains(&path.display().to_string()), "{refused}");
    }
    let named = scratch.0.join("not-a-browser");
    let refused = harness::locate_browser(Some(named.clone().into()), &known)
        .expect_err("a name that is no file");
    assert!(refused.contains(&named.display().to_string()), "{refused}");

    std::fs::write(&known[1], b"").expect("a stand-in file");
    assert_eq!(harness::locate_browser(None, &known), Ok(known[1].clone()));
}

/// A scratch folder is removed as its test ends even where something
/// holds it a moment longer, as a killed browser's own children hold its
/// profile on Windows; and one still held when the removal stops trying
/// fails its test, naming the folder and the error in the system's own
/// words, where it used to be left behind in silence. So does one whose
/// parent cannot be searched (on Unix), where a lookup of whether the
/// folder is there fails as the removal does: a failed lookup is no
/// absence, and the folder is still there. The failing halves stop trying
/// at once (a bound of zero), so the test never waits out the drop's own
/// bound.
#[test]
fn a_scratch_held_a_moment_is_removed_and_one_held_on_fails_its_test_naming_it() {
    let scratch = harness::scratch("scratchheld");
    let path = scratch.0.clone();
    let release = held_against_removal(&path);
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        release();
    });
    drop(scratch);
    releaser.join().expect("the releaser");
    assert!(
        !path.try_exists().expect("a lookup of the folder"),
        "{} was left behind",
        path.display()
    );

    let scratch = harness::scratch("scratchheld");
    let release = held_against_removal(&scratch.0);
    let own = std::fs::remove_dir_all(&scratch.0)
        .expect_err("a held folder is not removed")
        .to_string();
    let said =
        std::panic::catch_unwind(|| harness::remove_scratch(&scratch.0, std::time::Duration::ZERO))
            .expect_err("a folder still held fails its test");
    let said = said.downcast_ref::<String>().expect("the failure's words");
    assert!(said.contains(&scratch.0.display().to_string()), "{said}");
    assert!(said.contains(&own), "{said}");
    release();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let scratch = harness::scratch("scratchunsearched");
        let parent = scratch.0.join("parent");
        let hidden = parent.join("hidden");
        std::fs::create_dir_all(&hidden).expect("the folder");
        let mode = |mode| std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(&parent, mode(0o600)).expect("the parent made unsearchable");
        assert!(
            hidden.try_exists().is_err(),
            "a lookup of {} was meant to fail",
            hidden.display()
        );
        let own = std::fs::remove_dir_all(&hidden)
            .expect_err("a folder under an unsearchable parent is not removed")
            .to_string();
        let said = std::panic::catch_unwind(|| {
            harness::remove_scratch(&hidden, std::time::Duration::ZERO)
        })
        .expect_err("a folder the removal could not reach fails its test");
        std::fs::set_permissions(&parent, mode(0o755)).expect("the parent made searchable");
        let said = said.downcast_ref::<String>().expect("the failure's words");
        assert!(said.contains(&hidden.display().to_string()), "{said}");
        assert!(said.contains(&own), "{said}");
        assert!(
            hidden.try_exists().expect("a lookup of the folder"),
            "{} was removed",
            hidden.display()
        );
    }
}

/// Hold `dir` against its removal until the closure returned is called:
/// on Unix a folder in it whose file cannot be unlinked, on Windows a
/// file in it open with no sharing, the error a browser's lingering
/// children give (os error 32).
#[cfg(unix)]
fn held_against_removal(dir: &std::path::Path) -> impl FnOnce() + Send + 'static {
    use std::os::unix::fs::PermissionsExt as _;
    let held = dir.join("held");
    std::fs::create_dir(&held).expect("the held folder");
    std::fs::write(held.join("file"), b"").expect("the held file");
    let mode = |mode| std::fs::Permissions::from_mode(mode);
    std::fs::set_permissions(&held, mode(0o555)).expect("the folder made read-only");
    move || std::fs::set_permissions(&held, mode(0o755)).expect("the folder made writable")
}

#[cfg(windows)]
fn held_against_removal(dir: &std::path::Path) -> impl FnOnce() + Send + 'static {
    use std::os::windows::fs::OpenOptionsExt as _;
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(0)
        .open(dir.join("held"))
        .expect("the held file");
    move || drop(file)
}
