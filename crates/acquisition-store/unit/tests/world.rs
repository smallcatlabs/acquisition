use super::*;

/// C83: a world is a canonical root — one id for two spellings of
/// one directory — with its provider directories, lock file and
/// rails state under it, and its diagnostics keyed by that id under
/// the log base.
#[test]
fn c83_a_world_is_a_canonical_root_and_its_paths_derive_from_it() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(base.join("real")).unwrap();
    let world = World::observe_at(&base.join("real")).unwrap();
    assert!(world.root().is_absolute());
    // A dotted spelling of the same directory is the same world.
    let dotted = World::observe_at(&base.join("real").join(".").join("..").join("real")).unwrap();
    assert_eq!(world, dotted);
    assert_eq!(world.id(), dotted.id());
    assert_eq!(world.id().len(), 12);
    assert!(world.id().bytes().all(|b| b.is_ascii_hexdigit()));
    assert_eq!(world.provider_dir("mock"), world.root().join("mock"));
    assert_eq!(world.lock_path(), world.root().join("daemon.lock"));
    assert_eq!(
        world.rails_state_path("ggg"),
        world.root().join("ggg").join("rails.json")
    );
    assert_eq!(
        world.log_path("mock"),
        log_base_dir()
            .join(world.id())
            .join("mock")
            .join("daemon.log")
    );
    assert_eq!(
        world.journal_path("mock"),
        log_base_dir()
            .join(world.id())
            .join("mock")
            .join("sends.jsonl")
    );
    // Another directory is another world.
    std::fs::create_dir_all(base.join("other")).unwrap();
    let other = World::observe_at(&base.join("other")).unwrap();
    assert_ne!(world, other);
    assert_ne!(world.id(), other.id());
    // A missing root is an error naming it, never a world.
    let err = World::observe_at(&base.join("missing")).unwrap_err();
    assert!(err.absent, "{err}");
    assert!(err.to_string().contains("missing"), "{err}");
}

/// C83: the world lock is exclusive and names its holder; it is
/// released when the `Lock` is dropped, however that happens. A lock
/// that could not be tried is another answer than a lock that is held.
#[test]
fn c83_the_lock_is_exclusive_and_names_its_holder() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let path = base.join("daemon.lock");
    let held = Lock::acquire(&path).unwrap();
    assert_eq!(held.path(), path.as_path());
    assert_eq!(
        std::fs::read_to_string(Lock::pid_path(&path))
            .unwrap()
            .trim(),
        std::process::id().to_string(),
        "the holder wrote its pid"
    );
    // A second acquisition from this process is a second open file
    // description: flock refuses it, and the refusal names the holder.
    // its words reach a person in a second daemon's refusal to start,
    // where `acquisition-cli/tests/world.rs` holds them
    let err = Lock::acquire(&path).unwrap_err();
    let holder = Some(std::process::id());
    assert_eq!(err.why, NotTaken::Held { holder }, "{err}");
    assert_eq!(err.holder(), holder, "{err}");
    drop(held);
    let again = Lock::acquire(&path).expect("released on drop");
    drop(again);

    // A lock whose file cannot be opened is no held lock: a directory at
    // its path is told apart by the error's type, says what stands there
    // with the system's cause, and names no holder.
    let folder = base.join("folder.lock");
    std::fs::create_dir(&folder).unwrap();
    let err = Lock::acquire(&folder).unwrap_err();
    assert!(matches!(err.why, NotTaken::Unopened { .. }), "{err}");
    assert_eq!(err.holder(), None);
    let words = err.to_string();
    for said in [
        "could not take the lock",
        folder.to_str().unwrap(),
        "it is a directory (",
    ] {
        assert!(words.contains(said), "{said:?} is not in: {words}");
    }
    assert!(!words.contains("held"), "{words}");
    assert!(folder.is_dir());
}

/// C193 (a frontend reads the facts through a type that cannot write
/// them), the lock a daemon holds for its build and the look a reader
/// takes at it. The look is a shared try on a handle of its own: it says
/// held while a daemon's exclusive lock stands and not otherwise, makes
/// no file, and is never met by another look, since two shared locks
/// stand together. The daemon's take is exclusive, so a second is
/// refused, and one made while a look stands is refused at its bound,
/// which is forced here (one try, no pause; C137, a deadline's contract
/// is its expiry behaviour) and had once the look has gone. Another
/// build's lock is another file.
#[test]
fn c193_a_build_lock_is_seen_held_by_a_shared_try_that_no_other_look_meets() {
    let temp = tempfile::tempdir().unwrap();
    let world = World::observe_at(temp.path()).unwrap();
    let path = world.build_lock_path("abcdef012345").expect("a revision");
    assert_eq!(path, world.root().join("daemon.abcdef012345.lock"));
    let another = world.build_lock_path("abcdef012346").expect("a revision");
    let at_once = |path: &Path| BuildLock::acquire_within(path, 1, std::time::Duration::ZERO);

    assert!(!BuildLock::held(&path), "no file is no holder");
    assert!(!path.exists(), "the look made the file");

    let held = BuildLock::acquire(&path).expect("the build's lock");
    assert_eq!(held.path(), path);
    assert!(BuildLock::held(&path));
    assert!(BuildLock::held(&path), "a look let the lock go");
    assert!(!BuildLock::held(&another));
    assert!(at_once(&path).is_err(), "a second daemon took it");
    drop(held);
    assert!(!BuildLock::held(&path), "released when its holder goes");

    let looking = File::open(&path).unwrap();
    looking.try_lock_shared().expect("a look");
    assert!(!BuildLock::held(&path), "one look met another");
    assert!(at_once(&path).is_err(), "taken through a look");
    assert!(!BuildLock::held(&path), "a refused take left it held");
    drop(looking);
    let held = BuildLock::acquire(&path).expect("had once the look has gone");
    assert!(BuildLock::held(&path));

    // the world's lock is another lock: neither holds the other
    let world_lock = Lock::acquire(&world.lock_path()).expect("the world lock");
    drop(held);
    assert!(!BuildLock::held(&path), "the world lock held the build's");
    drop(world_lock);
}

/// C193: a daemon that holds the world removes the lock files other
/// builds left in it, and nothing else. A build's lock is named by a
/// contract revision, twelve lowercase hex digits, and only a name of
/// that form is removed: its own build's, the world lock and the pid
/// beside it stay, and so does every near-match, with what it holds,
/// since no build made it and a person may have.
#[test]
fn c193_other_builds_locks_are_removed_and_nothing_else_is() {
    let temp = tempfile::tempdir().unwrap();
    let world = World::observe_at(temp.path()).unwrap();
    let files = |world: &World| {
        let mut files: Vec<(String, String)> = std::fs::read_dir(world.root())
            .unwrap()
            .map(|entry| entry.unwrap())
            .map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let held = std::fs::read_to_string(entry.path()).unwrap_or_default();
                (name, held)
            })
            .collect();
        files.sort();
        files
    };
    std::fs::create_dir(world.provider_dir("mock")).unwrap();
    for name in [
        "daemon.lock",
        "daemon.pid",
        "daemon.db",
        "daemon..lock",
        "a.daemon.0123456789ab.lock",
        "daemon.0123456789ab.lock.bak",
        // no revision's form: a word, two words, too few digits, too
        // many, a letter past f, and capitals
        "daemon.old.lock",
        "daemon.previous.backup.lock",
        "daemon.0123456789a.lock",
        "daemon.0123456789abc.lock",
        "daemon.0123456789ag.lock",
        "daemon.0123456789AB.lock",
    ] {
        std::fs::write(world.root().join(name), format!("kept in {name}")).unwrap();
    }
    let own = world.build_lock_path("abcdef012345").expect("a revision");
    let _held = BuildLock::acquire(&own).unwrap();
    let kept = files(&world);
    for other in ["000000000000", "abcdef012346", "fedcba987654"] {
        let other = world.build_lock_path(other).expect("a revision");
        std::fs::write(other, b"").unwrap();
    }
    assert_eq!(files(&world).len(), kept.len() + 3);
    world.forget_other_builds("abcdef012345");
    assert_eq!(files(&world), kept);

    // the maker makes no name the clean-up would not know for a build's:
    // the words of the near-matches above have no path
    for word in [
        "",
        "old",
        "previous.backup",
        "0123456789a",
        "0123456789abc",
        "0123456789ag",
        "0123456789AB",
        "../01234567",
    ] {
        assert_eq!(world.build_lock_path(word), None, "{word:?}");
    }
}

/// `path` at `mode` until this drops, then back at the mode it had, so
/// the folder can go however the test ends. The daemon harness's
/// `with_mode`, which this crate's tests cannot reach.
#[cfg(unix)]
struct WithMode<'a> {
    path: &'a std::path::Path,
    was: std::fs::Permissions,
}

#[cfg(unix)]
fn with_mode(path: &std::path::Path, mode: u32) -> WithMode<'_> {
    use std::os::unix::fs::PermissionsExt;
    let was = std::fs::metadata(path).unwrap().permissions();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    WithMode { path, was }
}

#[cfg(unix)]
impl Drop for WithMode<'_> {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(self.path, self.was.clone());
    }
}

/// C83: the private runtime directory is this user's: made 0700,
/// brought back to 0700 when it drifted, refused when it is a symlink
/// or a file.
#[cfg(unix)]
#[test]
fn c83_the_private_dir_is_this_users() {
    use std::os::unix::fs::MetadataExt;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let fresh = private_dir(&base.join("fresh")).unwrap();
    assert_eq!(std::fs::metadata(&fresh).unwrap().mode() & 0o777, 0o700);
    for (name, drifted) in [("loose", 0o755), ("tight", 0o500), ("shut", 0o000)] {
        let dir = base.join(name);
        std::fs::create_dir(&dir).unwrap();
        // Held through the assertion, so the restore cannot hide a
        // regression; a failing one still leaves the folder removable.
        let drift = with_mode(&dir, drifted);
        private_dir(&dir).unwrap();
        assert_eq!(
            std::fs::metadata(&dir).unwrap().mode() & 0o7777,
            0o700,
            "{name}: restored to exactly 0700"
        );
        drop(drift);
    }
    let err = private_dir(&base.join("absent-parent").join("acq")).unwrap_err();
    assert!(err.to_string().contains("could not create"), "{err}");
    std::os::unix::fs::symlink(&fresh, base.join("link")).unwrap();
    let err = private_dir(&base.join("link")).unwrap_err();
    assert!(err.to_string().contains("symlink"), "{err}");
    std::fs::write(base.join("file"), b"").unwrap();
    let err = private_dir(&base.join("file")).unwrap_err();
    assert!(err.to_string().contains("not a directory"), "{err}");
    let runtime = app_runtime_dir().unwrap();
    assert_eq!(std::fs::metadata(&runtime).unwrap().mode() & 0o077, 0);
    // C132: the real-mode lock is not in the runtime directory
    // (`c83_the_lock_path_reads_no_environment` holds where it is).
    assert_ne!(
        real_mode_lock_location().unwrap().parent(),
        Some(runtime.as_path())
    );
}

/// C132: the real-mode lock's path is a pure function of the home the
/// system records and the platform's layout, so no variable moves it:
/// the shape for a sample home on each platform, the home read from
/// the password database (the process token on Windows) and nothing
/// else, and the lock out of the runtime directory, where the socket
/// stays (C112). Nothing here
/// sets or reads a variable; the process test in
/// `acquisition-cli/tests/world.rs` (`c83_c31_`) moves the variables
/// under two real daemons. The real path is computed, not created, so
/// the store's tests make nothing in the user's home.
#[test]
fn c83_the_lock_path_reads_no_environment() {
    assert_eq!(
        real_mode_run_dir_in(Path::new("/Users/someone"), HomeLayout::MacOs),
        Path::new("/Users/someone/Library/Application Support/com.smallcatlabs.acq/run")
    );
    assert_eq!(
        real_mode_run_dir_in(Path::new("/home/someone"), HomeLayout::Xdg),
        Path::new("/home/someone/.local/share/acq/run")
    );
    let windows = real_mode_run_dir_in(Path::new("C:/Users/someone"), HomeLayout::Windows);
    assert_eq!(
        windows.components().collect::<Vec<_>>(),
        Path::new("C:/Users/someone/AppData/Local/smallcatlabs/acq/run")
            .components()
            .collect::<Vec<_>>()
    );
    // The real derivation is the pure one over the system's home.
    let home = user_home().unwrap();
    assert!(home.is_absolute(), "{}", home.display());
    let lock = real_mode_lock_location().unwrap();
    assert_eq!(lock, real_mode_lock_in(&home));
    assert_eq!(
        lock.parent(),
        Some(real_mode_run_dir_in(&home, HomeLayout::HERE).as_path())
    );
    // Out of the runtime directory; the socket is still in it.
    let runtime = runtime_dir_path();
    assert_ne!(lock.parent(), Some(runtime.as_path()));
    assert!(!lock.starts_with(&runtime), "{}", lock.display());
    #[cfg(unix)]
    {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().join("base");
        std::fs::create_dir_all(base.join("real")).unwrap();
        let world = World::observe_at(&base.join("real")).unwrap();
        if let Ok(socket) = world.socket_path_under(&runtime) {
            assert_eq!(socket.parent(), Some(runtime.as_path()));
        }
    }
}

/// C132: a home that cannot hold the real-mode lock is refused by
/// name, never worked around: a home that is a file, a data directory
/// that cannot be made (a file where its first component under the
/// home should be), and a `run` that fails [`private_dir`] (a symlink
/// to a directory, a file) — each error names the path it met. A loose
/// `run` is made 0700, not refused (private_dir's restore). Every home
/// here is a scratch directory; the user's own is never touched.
#[test]
fn c132_a_home_that_cannot_hold_the_lock_is_refused_by_name() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();

    // The home is a file.
    let file_home = base.join("home-file");
    std::fs::write(&file_home, b"").unwrap();
    let err = real_mode_lock_made_under(&file_home).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains(&file_home.display().to_string())
            && msg.contains("home directory")
            && msg.contains("not a directory"),
        "{msg}"
    );
    // A missing home is the same refusal, and nothing is created.
    let missing = base.join("home-missing");
    let msg = real_mode_lock_made_under(&missing).unwrap_err().to_string();
    assert!(msg.contains(&missing.display().to_string()), "{msg}");
    assert!(!missing.exists());

    // The data directory cannot be made: its first component under
    // the home is a file.
    let home = base.join("home-blocked");
    std::fs::create_dir_all(&home).unwrap();
    let run = real_mode_run_dir_in(&home, HomeLayout::HERE);
    let data = run.parent().unwrap();
    let first = home.join(
        data.strip_prefix(&home)
            .unwrap()
            .components()
            .next()
            .unwrap(),
    );
    std::fs::write(&first, b"").unwrap();
    let msg = real_mode_lock_made_under(&home).unwrap_err().to_string();
    assert!(
        msg.contains("could not create the data directory")
            && msg.contains(&data.display().to_string())
            && msg.contains("real-mode lock"),
        "{msg}"
    );

    // `run` is a file.
    let home = base.join("home-run-file");
    let run = real_mode_run_dir_in(&home, HomeLayout::HERE);
    std::fs::create_dir_all(run.parent().unwrap()).unwrap();
    std::fs::write(&run, b"").unwrap();
    let msg = real_mode_lock_made_under(&home).unwrap_err().to_string();
    assert!(
        msg.contains(&run.display().to_string()) && msg.contains("not a directory"),
        "{msg}"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // `run` is a symlink to a private directory of this user's.
        let home = base.join("home-run-link");
        let run = real_mode_run_dir_in(&home, HomeLayout::HERE);
        std::fs::create_dir_all(run.parent().unwrap()).unwrap();
        let target = base.join("elsewhere");
        private_dir(&target).unwrap();
        std::os::unix::fs::symlink(&target, &run).unwrap();
        let msg = real_mode_lock_made_under(&home).unwrap_err().to_string();
        assert!(
            msg.contains(&run.display().to_string()) && msg.contains("is a symlink"),
            "{msg}"
        );

        // A loose `run` is restored to 0700, and the lock is in it.
        let home = base.join("home-run-loose");
        let run = real_mode_run_dir_in(&home, HomeLayout::HERE);
        std::fs::create_dir_all(&run).unwrap();
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
        let lock = real_mode_lock_made_under(&home).unwrap();
        assert_eq!(lock, real_mode_lock_in(&home));
        let mode = std::fs::symlink_metadata(&run)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o700);
    }

    // A fresh home gets its data directory and a private `run`.
    let home = base.join("home-fresh");
    std::fs::create_dir_all(&home).unwrap();
    let lock = real_mode_lock_made_under(&home).unwrap();
    assert_eq!(lock, real_mode_lock_in(&home));
    assert!(lock.parent().unwrap().is_dir());
}

/// C83: two of our own starts making one fresh private directory at
/// once both succeed: the one that loses the create's race meets
/// AlreadyExists and checks the directory as made, and the directory
/// passes the checks. Raced on a barrier, two hundred fresh paths, so
/// the race is met (a cold CI runner's first tests did, on Windows).
#[test]
fn two_starts_making_one_private_dir_at_once_both_succeed() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let mut refused = Vec::new();
    for i in 0..200 {
        let path = base.join(format!("acq-{i}"));
        let barrier = std::sync::Barrier::new(2);
        // Scoped: both racers have finished before the folder goes.
        let results: Vec<_> = std::thread::scope(|s| {
            let racers: Vec<_> = (0..2)
                .map(|_| {
                    s.spawn(|| {
                        barrier.wait();
                        private_dir(&path)
                    })
                })
                .collect();
            racers.into_iter().map(|r| r.join().unwrap()).collect()
        });
        for result in results {
            if let Err(e) = result {
                refused.push(format!("{i}: {e}"));
            }
        }
        existing_private_dir(&path).unwrap();
    }
    assert!(
        refused.is_empty(),
        "{} of 400 calls refused: {refused:?}",
        refused.len()
    );
}

/// C83: a non-UTF-8 root is refused as a world. Linux only: APFS
/// refuses an invalid byte sequence in a name (EILSEQ), so on macOS
/// no such directory can exist and the filesystem holds the property.
#[cfg(target_os = "linux")]
#[test]
fn c83_a_root_that_is_not_utf8_is_refused() {
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let odd = base.join(std::ffi::OsStr::from_bytes(b"r\xff"));
    std::fs::create_dir(&odd).unwrap();
    let err = World::observe_at(&odd).unwrap_err();
    assert!(err.to_string().contains("UTF-8"), "{err}");
}

/// C83: the socket derives from the world into the runtime directory
/// and from nothing else — two spellings of one root reach one
/// socket, another root another. That no knob names it is held by
/// `tools/docs-check.sh`: a knob read anywhere in the crates needs a
/// README row, and the socket has none. The derivation's refusals —
/// over the cap, not UTF-8 — are pinned on the pure helper with
/// runtime directories this test names, since the real one is the
/// environment's.
#[test]
fn c83_the_socket_derives_from_the_world_into_the_runtime_directory() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(base.join("real")).unwrap();
    std::fs::create_dir_all(base.join("other")).unwrap();
    // The derivation under a runtime directory this test names: the
    // world's id names the socket, two spellings of one root reach
    // one socket, another root another, all in that directory.
    let named = Path::new("/run/user/1000/acq");
    let world = World::observe_at(&base.join("real")).unwrap();
    let socket = world.socket_path_under(named).unwrap();
    assert_eq!(socket, named.join(world.socket_name()));
    assert_eq!(world.socket_name(), format!("{}.sock", world.id()));
    let dotted = World::observe_at(&base.join("real").join(".").join("..").join("real")).unwrap();
    assert_eq!(dotted.socket_path_under(named).unwrap(), socket);
    let other = World::observe_at(&base.join("other")).unwrap();
    assert_ne!(other.socket_path_under(named).unwrap(), socket);
    assert_eq!(
        other.socket_path_under(named).unwrap().parent(),
        socket.parent()
    );
    // The environment's runtime directory, whatever it is: the real
    // door agrees with the pure derivation over it — the same path
    // when that derivation accepts it, and a refusal of the same
    // kind when it does not (a deep or non-UTF-8 runtime directory
    // is a valid environment).
    #[cfg(unix)]
    {
        let runtime = runtime_dir_path();
        match world.socket_path_under(&runtime) {
            Ok(expected) => {
                app_runtime_dir().unwrap();
                assert_eq!(world.socket_path().unwrap(), expected);
                assert_eq!(dotted.socket_path().unwrap(), expected);
            }
            Err(e) => {
                assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{e}");
                let real = world.socket_path().unwrap_err();
                assert_eq!(real.kind(), std::io::ErrorKind::InvalidInput, "{real}");
                assert_eq!(real.to_string(), e.to_string());
            }
        }
    }
    // Windows (C112): the real door is the pipe of this user and this
    // world, the same for two spellings of one root, another for
    // another root.
    #[cfg(windows)]
    {
        let sid = crate::world_windows::current_user_sid().unwrap();
        let pipe = world.socket_path().unwrap();
        assert_eq!(
            pipe,
            PathBuf::from(format!(r"\\.\pipe\acq-{sid}-{}", world.id()))
        );
        assert_eq!(dotted.socket_path().unwrap(), pipe);
        assert_ne!(other.socket_path().unwrap(), pipe);
    }
    let deep = PathBuf::from("/").join("x".repeat(SOCKET_PATH_MAX));
    let err = world.socket_path_under(&deep).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        err.to_string().contains("at most 103") && err.to_string().contains("bytes"),
        "{err}"
    );
    // Exactly at the cap passes; one over is refused: the bound is the
    // path's byte length, terminator excluded.
    let name_len = world.socket_name().len();
    // "/" + the y's + "/" + the name: two separators.
    let at_cap = PathBuf::from("/".to_string() + &"y".repeat(SOCKET_PATH_MAX - name_len - 2));
    assert_eq!(
        world.socket_path_under(&at_cap).unwrap().as_os_str().len(),
        SOCKET_PATH_MAX
    );
    let over = PathBuf::from("/".to_string() + &"y".repeat(SOCKET_PATH_MAX - name_len - 1));
    assert!(world.socket_path_under(&over).is_err());
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let odd = PathBuf::from(std::ffi::OsStr::from_bytes(b"/run/user/1000/acq-\xff"));
        let err = world.socket_path_under(&odd).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(
            err.to_string().contains("not valid UTF-8")
                && err.to_string().contains("XDG_RUNTIME_DIR"),
            "{err}"
        );
    }
}

/// C83 and C24: the rails state's strict read tells a read that failed
/// from bytes that are not the format, and the remedy follows. A read
/// that failed (a directory in the file's place, a file this user may
/// not read) is mended and the start tried again, the file and its
/// dead-grant marks kept; never removed for it, for removing mends
/// nothing. Bytes that are not the format (broken JSON, a byte that is
/// not UTF-8) are removed by hand, which costs the marks. No file is a
/// clean start. The remedy's words are held here alone; the daemon and
/// the diagnosis print them as this reader gives them.
#[test]
fn c83_a_rails_state_read_tells_a_failed_read_from_bytes_not_the_format() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mended = "mend what kept it from being read, as named above, and start again: the file is kept, and its dead-grant marks with it";
    let removed = "with no daemon running, remove the file by hand: its dead-grant marks go with it, and each such account's next refresh is rejected and marked again";
    assert_eq!(RailsState::read(&dir.join("none.json")), Ok(None));

    let format = |name: &str, bytes: &[u8]| {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        let unread = RailsState::read(&path).unwrap_err();
        assert!(!unread.read_failed, "{name}: {unread}");
        assert!(
            unread.cause.contains(&path.display().to_string()),
            "{unread}"
        );
        assert!(
            unread.cause.contains("is not the format this build reads"),
            "{unread}"
        );
        assert_eq!(unread.remedy(), removed, "{name}");
    };
    format("corrupt.json", b"{corrupt");
    format(
        "not-utf8.json",
        b"{\"refresh_failed_by_id\":{\"u-a\":\"\xff\"}}",
    );

    let directory = dir.join("directory.json");
    std::fs::create_dir(&directory).unwrap();
    let unread = RailsState::read(&directory).unwrap_err();
    assert!(unread.read_failed, "{unread}");
    assert!(unread.cause.contains("could not be read"), "{unread}");
    assert_eq!(unread.remedy(), mended);
    // A file this user may not read, wherever the mode stops this user
    // (a user it does not stop, as root, reads it): refused, never a
    // clean start, and mended.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let denied = dir.join("denied.json");
        std::fs::write(&denied, r#"{"refresh_failed_by_id":{"u-a":"400"}}"#).unwrap();
        std::fs::set_permissions(&denied, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read(&denied).is_err() {
            let unread = RailsState::read(&denied).expect_err("a denied read is no clean start");
            assert!(unread.read_failed, "{unread}");
            assert_eq!(unread.remedy(), mended);
        }
    }
}

/// The rails state holds the dead grants; a field this build does not
/// know is a later build's, or an earlier one's, and survives a read and
/// a write unchanged. A file holding only such a field is kept. The write
/// leaves nothing beside the file (its partial is renamed). C211: the
/// dead-grant marks and the closed routes an earlier build filed under
/// account names (`refresh_failed_by_account`, `closed_routes`) are two
/// such fields: read into no mark, written back as found. C216: an
/// earlier build's block mark and closed routes by id are the ladder's
/// now, and C25 (no halt outlives its lifetime): its persisted halt is
/// none; each is held by no field of this one: read, not carried, and
/// gone at the next write.
#[test]
fn the_rails_state_keeps_a_later_builds_fields() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let path = base.join("rails.json");
    let later = r#"{"since":"2027-01-01","cause":"a later halt"}"#;
    let by_name =
        r#"{"stash@A#1":{"invalid":5,"status":400,"closed_at":1,"cooldown_secs":60,"until":61}}"#;
    std::fs::write(
            &path,
            format!(
                r#"{{"tripped":"429 on GET /x","blocked":"Cloudflare answered 403","later_build_mark":{later},"refresh_failed_by_id":{{"u-a":"400"}},"refresh_failed_by_account":{{"A#1":"400"}},"closed_routes":{by_name},"closed_routes_by_id":{{"stash@u-a":{{"invalid":5,"status":400,"closed_at":1,"cooldown_secs":60,"until":61}}}}}}"#
            ),
        )
        .unwrap();
    let held: RailsState = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        held.refresh_failed_by_id.keys().collect::<Vec<_>>(),
        ["u-a"],
        "no mark under a name"
    );
    assert!(!held.unknown.contains_key("blocked"), "{held:?}");
    assert!(!held.unknown.contains_key("tripped"), "{held:?}");
    assert!(
        !held.unknown.contains_key("closed_routes_by_id"),
        "{held:?}"
    );
    held.write(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let written: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        written["later_build_mark"],
        serde_json::from_str::<serde_json::Value>(later).unwrap(),
        "{text}"
    );
    assert_eq!(written["refresh_failed_by_id"]["u-a"], "400", "{text}");
    assert!(written.get("tripped").is_none(), "{text}");
    assert!(written.get("blocked").is_none(), "{text}");
    assert!(written.get("closed_routes_by_id").is_none(), "{text}");
    // the earlier build's fields under names, as found
    assert_eq!(written["refresh_failed_by_account"]["A#1"], "400", "{text}");
    assert_eq!(
        written["closed_routes"],
        serde_json::from_str::<serde_json::Value>(by_name).unwrap(),
        "{text}"
    );
    // A file that held only the retired fields holds nothing now.
    let retired: RailsState = serde_json::from_str(
        r#"{"tripped":"429 on GET /x","blocked":"a block","closed_routes_by_id":{}}"#,
    )
    .unwrap();
    assert!(retired.holds_nothing(), "{retired:?}");

    let only_later = RailsState {
        unknown: [("later_build_mark".to_string(), serde_json::json!(1))].into(),
        ..RailsState::default()
    };
    assert!(!only_later.holds_nothing());
    only_later.write(&path).unwrap();
    let reread: RailsState =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(reread, only_later);
    let beside: Vec<_> = std::fs::read_dir(&base)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(beside, ["rails.json"], "no partial left beside the file");
}

/// A rewrite keeps the file's mode: a rails state its owner narrowed
/// to 0600 is not widened to the umask's default by the next mark.
#[cfg(unix)]
#[test]
fn the_rails_state_rewrite_keeps_the_files_mode() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let path = base.join("rails.json");
    std::fs::write(&path, r#"{"refresh_failed_by_id":{"u-a":"400"}}"#).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let state = RailsState {
        refresh_failed_by_id: [("u-a".to_string(), "401".to_string())].into(),
        ..RailsState::default()
    };
    state.write(&path).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "the rewrite changed the mode to {mode:o}");
}

/// The one write of the world's small state files, on every platform:
/// it makes the file, replaces it whole, leaves no file of its own
/// beside it, and a write that fails leaves the text that was there.
#[test]
fn a_state_file_is_replaced_whole_and_a_failed_write_keeps_the_old_text() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("closures.json");
    let partial = temp.path().join("closures.json.partial");
    replace_file(&path, "first").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "first");
    replace_file(&path, "the second, longer").unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "the second, longer"
    );
    replace_file(&path, "third").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "third");
    assert!(!partial.exists());
    // The file beside it cannot be made: the write fails as an error.
    std::fs::create_dir(&partial).unwrap();
    assert!(replace_file(&path, "fourth").is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "third");
    std::fs::remove_dir(&partial).unwrap();
    replace_file(&path, "fourth").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "fourth");
}
