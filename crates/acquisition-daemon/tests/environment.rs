//! The daemon's knobs as the process environment sets them, read through
//! the daemon's own readers. A binary of its own (C122): it writes the
//! process environment, which would leak into every test beside it.
//!
//! Two knobs guard what the invariants protect, and without this test
//! each would survive the weekly mutation run. `ACQ_NO_KEYRING`
//! keeps every mock session and test daemon out of the OS keyring, the
//! refresh token's home (invariant 5): with it set, a save, a load and a
//! clear each refuse without reaching the keyring. `ACQ_MAX_SENDS` arms
//! a live run's ceiling: the number it takes, and a value it does not,
//! which is warned of and leaves the rail off. `ACQ_TRIPWIRE`, the knob
//! that once halted on an answer, arms nothing, and is warned of.
//!
//! One test, since the variables are the process's: each step sets what
//! it reads, and nothing else in this binary reads them.

use acquisition_daemon::auth::{self, CredentialStore as _, NotCleared, OsCredentialStore};
use acquisition_daemon::rails::RailsConfig;
use std::path::Path;

/// Sets `name` to `value`, or removes it.
fn knob(name: &str, value: Option<&str>) {
    // SAFETY: this binary's one test is its one thread that touches the
    // environment, and it reads only what it has just set.
    unsafe {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
}

/// The rails a start would build with the retired knob and
/// `ACQ_MAX_SENDS` as given.
fn rails_with(retired: Option<&str>, max_sends: Option<&str>) -> RailsConfig {
    knob("ACQ_TRIPWIRE", retired);
    knob("ACQ_MAX_SENDS", max_sends);
    knob("ACQ_JOURNAL", None);
    RailsConfig::from_env(Path::new("world/rails.json"), Path::new("logs/journal"))
}

#[test]
fn the_daemons_knobs_read_as_the_environment_sets_them() {
    // The keyring, off: nothing is tried, and nothing is said done.
    knob("ACQ_NO_KEYRING", Some("1"));
    let off = auth::keyring_disabled().expect("the keyring is off");
    assert!(off.contains("ACQ_NO_KEYRING"), "{off}");
    let service = "acquisition-knobs-test";
    let saved = OsCredentialStore.save(service, &auth::Secret::from("rt-knob"), "knob-user");
    assert_eq!(saved, Err(off.to_string()));
    assert_eq!(
        OsCredentialStore
            .load(service, "knob-user")
            .map(|found| found.is_some()),
        Err(off.to_string())
    );
    assert_eq!(
        OsCredentialStore.clear(service, "knob-user"),
        Err(NotCleared::Off(off.to_string()))
    );
    knob("ACQ_NO_KEYRING", None);
    assert_eq!(auth::keyring_disabled(), None, "the keyring is on unset");

    // The knob that once halted the daemon on an answer: set at all,
    // whatever its value, it arms nothing and is warned of; unset, it is
    // not.
    for set in ["1", "on", "", "0", "maybe"] {
        let rails = rails_with(Some(set), None);
        assert_eq!(
            rails.warnings,
            [
                "ACQ_TRIPWIRE is set and arms nothing: a send ceiling stops at the first 429 or block"
            ],
            "ACQ_TRIPWIRE={set:?}"
        );
        assert_eq!(rails.max_sends, None, "ACQ_TRIPWIRE={set:?}");
    }
    assert_eq!(rails_with(None, None).warnings, Vec::<String>::new());

    // The ceiling: a number, or a warning and none.
    assert_eq!(rails_with(None, Some(" 5 ")).max_sends, Some(5));
    let unread = rails_with(None, Some("ten"));
    assert_eq!(unread.max_sends, None);
    assert_eq!(
        unread.warnings,
        ["ACQ_MAX_SENDS=\"ten\" is not a number; no ceiling"]
    );

    // The world's state path is the one the start gives, and the journal
    // the default when `ACQ_JOURNAL` says nothing.
    let rails = rails_with(None, None);
    assert_eq!(
        rails.state_path.as_deref(),
        Some(Path::new("world/rails.json"))
    );
    assert_eq!(
        rails.journal_path.as_deref(),
        Some(Path::new("logs/journal"))
    );
}
