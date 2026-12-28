//! The closures' file (C243): its bytes, its strict read and the bound.

use super::*;

/// A file as a daemon wrote it, one closure of each kind. Its bytes are
/// the format: a build that reads or writes them otherwise strands the
/// closures of a daemon it replaces.
const FILE: &str = include_str!("fixtures/closures.json");

/// What [`FILE`] holds.
fn held() -> Closures {
    let closure = |kind, routes: &[&str], since, secs| Closure {
        kind,
        routes: routes.iter().map(|route| route.to_string()).collect(),
        since,
        secs,
        until: since + secs as i64,
    };
    Closures {
        closures: vec![
            closure(
                Kind::Limited,
                &["stash-list@id-1", "stash@id-1"],
                946_684_800,
                300,
            ),
            closure(Kind::Run, &["character@id-1"], 946_684_860, 60),
            closure(Kind::Block, &[], 946_684_860, 60),
        ],
    }
}

#[test]
fn c243_a_file_a_daemon_wrote_reads_to_its_closures_and_is_written_in_the_same_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    assert_eq!(Closures::read(&path), Ok(None), "no file is no fault");

    std::fs::write(&path, FILE).unwrap();
    assert_eq!(Closures::read(&path), Ok(Some(held())));

    let written = dir.path().join("written.json");
    held().write(&written).unwrap();
    assert_eq!(std::fs::read_to_string(&written).unwrap(), FILE);

    // None standing is no file, and one already gone is no fault.
    for _ in 0..2 {
        Closures::default().write(&written).unwrap();
        assert!(!written.exists());
    }
}

#[test]
fn c243_a_file_that_is_not_the_format_or_cannot_be_read_says_which_and_names_itself() {
    let dir = tempfile::tempdir().unwrap();
    let torn = dir.path().join("torn.json");
    std::fs::write(&torn, &FILE[..FILE.len() / 2]).unwrap();
    // A directory in its place: no platform reads it as a file.
    let directory = dir.path().join("directory.json");
    std::fs::create_dir(&directory).unwrap();
    for (path, says) in [
        (&torn, " is not readable ("),
        (&directory, " could not be read ("),
    ] {
        let why = Closures::read(path).unwrap_err();
        assert!(
            why.starts_with(&format!("{}{says}", path.display())),
            "{why}"
        );
    }
}

#[test]
fn an_end_and_a_length_are_held_to_the_cap_from_now() {
    let now = 1_000;
    let cap = now + CAP_SECS as i64;
    assert_eq!(bounded(cap, CAP_SECS, now), (cap, CAP_SECS), "at the bound");
    assert_eq!(bounded(cap + 1, CAP_SECS + 1, now), (cap, CAP_SECS));
    assert_eq!(bounded(now - 5, 60, now), (now - 5, 60), "an end passed");
}
