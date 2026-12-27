//! Realm at the wire boundary, through the real binaries and the send
//! journal (the GGG-side contract surface, TESTING-NOTES.md): a real daemon
//! over the in-process mock, a scripted browserless login, and the CLI as
//! the only interface. The unit tests pin `route_for`; this pins what the
//! daemon actually sends and files:
//!
//! - an explicit `pc` and an omitted realm are the same route and the
//!   same result — every pc send is byte-identical to the pre-realm ones;
//! - xbox work goes out on its own routes (`stash-list/xbox`, `stash/xbox`),
//!   each probed before its first counted send;
//! - the mock's empty console listing lands nothing under xbox while pc's
//!   tabs stay pc's — the store keeps realms apart;
//! - a tab the stored listing does not name is refused at submit, its
//!   realm's and league's listing named with its age, and nothing is
//!   sent for it (C164);
//! - a realm the stash family does not take (poe2) is refused at admission,
//!   with nothing journaled;
//! - a PoE2 league is known from the characters listed: named after
//!   the stored list and not in GGG's answer, noted on no policy or plan, where a
//!   misspelled one is; and a league list job for poe2 is refused, with
//!   nothing journaled.

use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use crate::harness;

use harness::{Transcript, golden, sole_json};

/// The binary under test with the send journal at `base/sends.jsonl`, the
/// GGG-side surface this file reads (TESTING-NOTES.md): set on every
/// command, so a daemon any of them starts writes it.
fn acq(base: &Path, args: &[&str]) -> Output {
    harness::command(base, args)
        .env("ACQ_JOURNAL", harness::journal_path(base))
        .output()
        .expect("spawning acq")
}

/// The scripted mock login, its daemon journaling to `base/sends.jsonl`;
/// the guard that stops it is returned.
fn login_journaled(base: &Path) -> harness::StopOnDrop {
    let (knob, journal) = harness::journal_on(base);
    harness::login_as_mock(base, &[(knob, journal.as_str())])
}

/// A job command's successful payload.
fn payload(base: &Path, args: &[&str]) -> Value {
    let out = acq(base, args);
    assert!(out.status.success(), "{out:?}");
    let outcome = sole_json(&out);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    outcome["payload"].clone()
}

#[test]
fn realm_is_on_the_wire_exactly_as_ruled() {
    let scratch = harness::scratch("rw");
    let base = scratch.0.clone();
    let _daemon = login_journaled(&base);

    // Explicit pc and omitted realm: the same route, the same listing.
    let omitted = payload(
        &base,
        &[
            "submit",
            "stashes",
            "--params",
            r#"{"league":"Standard"}"#,
            "--json",
        ],
    );
    let explicit = payload(
        &base,
        &[
            "submit",
            "stashes",
            "--params",
            r#"{"realm":"pc","league":"Standard"}"#,
            "--json",
        ],
    );
    assert_eq!(omitted["stashes"], explicit["stashes"]);
    assert!(!omitted["stashes"].as_array().unwrap().is_empty());

    // xbox: its own route and the mock's empty console listing; a tab
    // that listing does not name is refused at submit, before an id
    // exists, and nothing is sent for it (C164: the 404 the stored
    // listing predicts is a request spent for nothing). pc's listing
    // names the mock's tabs, and not `nope`.
    let xbox = payload(
        &base,
        &[
            "stashes", "--realm", "xbox", "--league", "Standard", "--json",
        ],
    );
    assert_eq!(xbox["stashes"], json!([]));
    let out = acq(
        &base,
        &[
            "stash", "cur1", "--realm", "xbox", "--league", "Standard", "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let refused = sole_json(&out);
    assert_eq!(refused["kind"], json!("refused"), "{refused}");
    let mut t = Transcript::new(&base);
    t.run(
        &["stash", "cur1", "--realm", "xbox", "--league", "Standard"],
        &[
            r#"the stash listing stored for xbox "Standard" (fetched "#,
            r#"names no tab "cur1" that stands"#,
            r#"a stashes job for xbox "Standard" fetches the listing again"#,
        ],
    );
    t.run(
        &["stash", "nope"],
        &[
            r#"the stash listing stored for pc "Standard" (fetched "#,
            r#"no tab "nope""#,
        ],
    );
    golden(file!(), "unlisted_tab", &t);

    // poe2: the stash family does not take it — refused at admission,
    // before a job id exists.
    let out = acq(&base, &["stashes", "--realm", "poe2", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = sole_json(&out);
    assert!(
        err["error"]
            .as_str()
            .unwrap()
            .contains("stashes endpoints do not take realm poe2"),
        "{err}"
    );

    // The store keeps realms apart: pc's tabs are on record under pc only.
    let pc_tabs = sole_json(&acq(&base, &["tabs", "--json"]));
    assert!(!pc_tabs["rows"].as_array().unwrap().is_empty(), "{pc_tabs}");
    let xbox_tabs = sole_json(&acq(
        &base,
        &["tabs", "--realm", "xbox", "--league", "Standard", "--json"],
    ));
    assert_eq!(
        (&xbox_tabs["tabs"], &xbox_tabs["rows"]),
        (&json!(0), &json!([]))
    );

    // The journal: pc sends on the bare routes (two GETs on one route —
    // explicit and omitted are indistinguishable), xbox sends on the
    // suffixed ones with a HEAD probe before each route's first GET,
    // and no poe2 send at all.
    let all = harness::sends(&base);
    let account = all
        .iter()
        .find_map(|send| send.route.strip_prefix("stash-list@").map(str::to_string))
        .expect("a pc listing was journaled");
    let on = |route: &str| -> Vec<(String, Option<u64>)> {
        all.iter()
            .filter(|send| send.route == route)
            .map(|send| (send.method.clone(), send.status))
            .collect()
    };
    assert_eq!(
        on(&format!("stash-list@{account}")),
        vec![
            ("HEAD".to_string(), Some(204)),
            ("GET".to_string(), Some(200)),
            ("GET".to_string(), Some(200)),
        ]
    );
    assert_eq!(
        on(&format!("stash-list/xbox@{account}")),
        vec![
            ("HEAD".to_string(), Some(204)),
            ("GET".to_string(), Some(200))
        ]
    );
    assert_eq!(
        on(&format!("stash/xbox@{account}")),
        vec![],
        "a stash job its listing does not name sends nothing, not even the route's probe"
    );
    assert!(
        all.iter()
            .all(|send| send.route != format!("stash@{account}")),
        "a pc tab its listing does not name was sent: {all:?}"
    );
    assert!(
        all.iter().all(|send| !send.route.contains("poe2")),
        "a poe2 send was journaled: {all:?}"
    );

    let out = acq(&base, &["daemon", "stop"]);
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn a_poe2_league_is_known_from_the_characters_listed() {
    let scratch = harness::scratch("rw-poe2");
    let base = scratch.0.clone();
    let _daemon = login_journaled(&base);
    let policy = |league: &str| {
        format!(
            r#"{{"version":3,"realms":{{"poe2":{{"leagues":{{"{league}":{{"characters":"all","max_age_seconds":3600}}}}}}}}}}"#
        )
    };
    let on_disk = "known from what is on disk: Standard (poe2, ";
    let mut t = Transcript::new(&base);
    t.run(
        &["policy", "set", &policy("Standard")],
        &["note: the poe2 character list was never fetched, so poe2/Standard is not read against it (`acq characters --account ExileTester --realm poe2` fetches it)"],
    );
    payload(&base, &["characters", "--realm", "poe2", "--json"]);
    t.run(
        &["leagues", "--stored"],
        &["no league list on record; `acq leagues", on_disk],
    );
    let fetched = t.run(&["leagues"], &["3 leagues"]);
    assert!(!harness::text(&fetched).contains("poe2"), "{fetched:?}");
    t.run(
        &["leagues", "--stored"],
        &[
            "league list fetched ",
            "Standard (pc, ",
            "not in the league list, fetched for pc alone; ",
            on_disk,
        ],
    );
    let right = t.run(&["policy", "set", &policy("Standard")], &["revision 2"]);
    assert!(!harness::text(&right).contains("note:"), "{right:?}");
    let right = t.run(
        &[
            "refresh", "--plan", "--realm", "poe2", "--league", "Standard",
        ],
        &["refresh poe2/Standard"],
    );
    assert!(!harness::text(&right).contains("note:"), "{right:?}");
    let noted = "note: poe2/Standrad is not among the leagues of the characters fetched ";
    t.run(&["policy", "set", &policy("Standrad")], &[noted]);
    t.run(
        &[
            "refresh", "--plan", "--realm", "poe2", "--league", "Standrad",
        ],
        &[noted],
    );
    let sent = harness::journal_path(&base);
    let before = std::fs::read_to_string(&sent).unwrap();
    let refused = t.run(
        &["submit", "leagues", "--params", r#"{"realm":"poe2"}"#],
        &["this build asks GGG for the pc league list alone, so a leagues job takes no realm but pc, not poe2"],
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert_eq!(std::fs::read_to_string(&sent).unwrap(), before);
    golden(file!(), "poe2_leagues", &t);
}
