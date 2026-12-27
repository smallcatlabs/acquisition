//! The layer's documents and faults, with no environment and no daemon:
//! every value is built by hand over a fixture store in a scratch
//! directory, as the layer's public fields allow (C46). The fault kinds
//! and fields (C11, C85, C121), the account resolver's refusals, the
//! policy write's blind refusal (C35), the apply arms that need no daemon
//! (C38, C44, C111), the ledger mapping (C45) and the documents' shapes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use acquisition_plan::pricing::Expect;
use acquisition_plan::{PolicyWrite, RefreshAction, RefreshPlan, put_sync_policy};
use acquisition_protocol::job::{Children, FailureKind, JobState, Outcome};
use acquisition_protocol::protocol::{ListCounts, ListState};
use acquisition_protocol::realm::Realm;
use acquisition_store::index::account_path;
use acquisition_store::jobs::PersistedJob;
use acquisition_store::{
    AccountEntry, Annotations, Endpoint, FactsWriter, Index, Provenance, SYNC_POLICY_KEY,
    SYNC_POLICY_KIND, SYNC_POLICY_SCOPE, Selector, annotations_path,
};
use acquisition_verbs::fault::Unmade;
use acquisition_verbs::jobs::job_info;
use acquisition_verbs::leagues::{PolicyRead, PolicyState};
use acquisition_verbs::refresh::{NOTHING_TO_DO, Requested, StoreChanges, spent_phrase};
use acquisition_verbs::refusal::Way;
use acquisition_verbs::{
    Account, Apply, DaemonReport, Door, Fault, Frontend, Job, JobResult, Jobs, Kept, Offer, Opened,
    PersistedSummary, QuoteNote,
};
use serde_json::{Value, json};

const USER: &str = "Alice#1234";
const UUID: &str = "u-verbs";

/// A scratch world's mock provider directory, `<root>/mock`; the root is
/// the test's own and goes when the test ends.
struct Scratch {
    mock: PathBuf,
    _root: tempfile::TempDir,
}

fn scratch() -> Scratch {
    let root = tempfile::tempdir().unwrap();
    let mock = root.path().join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    Scratch { mock, _root: root }
}

/// A frontend over the world `dir` is the mock directory of, by hand: no
/// environment read.
fn frontend(dir: &Path) -> Frontend {
    Frontend {
        via: "test",
        door: Door::Agent,
        provider: "mock",
        root: dir
            .parent()
            .expect("a provider directory's root")
            .to_path_buf(),
        journal: acquisition_verbs::frontend::JournalKnob::Default,
    }
}

fn login(dir: &Path, username: &str, uuid: &str) {
    Index::load(dir)
        .unwrap()
        .record_login(username, uuid, false, 1_000)
        .unwrap();
}

/// An account's row as the accounts listing answers it, for a fault
/// made by hand.
fn row(username: &str) -> acquisition_verbs::AccountRow {
    let entry = AccountEntry {
        username: username.into(),
        last_login: 1_000,
        persisted: false,
        uuid: None,
        facts_file: None,
    };
    // a fault made by hand has no index behind its rows: each is offered
    // by its name, typed
    acquisition_verbs::AccountRow {
        selector: Some(Selector::typed(username)),
        ..acquisition_verbs::AccountRow::of(
            &Index::load(Path::new("/stores")).unwrap(),
            &entry,
            Path::new("/stores"),
            1_000,
        )
    }
}

fn policy() -> Value {
    json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
        { "tabs": "all", "max_age_seconds": 3600 } } } } })
}

/// One account logged in, its profile on record: no policy yet.
fn profiled(dir: &Path) -> Account {
    login(dir, USER, UUID);
    FactsWriter::open(&account_path(dir, USER))
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": UUID, "name": USER }),
            1_000,
        )
        .unwrap();
    frontend(dir).account(None).unwrap()
}

/// One account with its profile on record and a policy over Standard's
/// tabs, opened.
fn opened(dir: &Path) -> Opened {
    let account = profiled(dir);
    account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    account.open().unwrap()
}

/// The facts' writer on `account`'s file, as a daemon's ingest holds one:
/// how a test lands a response beside the reader a frontend holds (C193,
/// a frontend reads the facts through a type that cannot write them).
fn ingest(account: &Account) -> FactsWriter {
    FactsWriter::open(&account.facts_path()).unwrap()
}

fn listing(store: &mut FactsWriter, at: i64, tabs: Value) {
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": tabs }),
            at,
        )
        .unwrap();
}

/// The refresh request `request`, as a surface's JSON gives it, asked of
/// `account` in the place named whole.
fn requested(
    account: &Account,
    realm: Realm,
    league: &str,
    request: Value,
    max_requests: Option<u64>,
) -> Requested {
    let words = serde_json::from_value(request).unwrap();
    let budget = max_requests.and_then(std::num::NonZeroU64::new);
    account
        .requested(Some(realm), Some(league), words, budget)
        .unwrap()
}

// ---- the faults ---------------------------------------------------------

/// C11, C85, C121: each fault's wire word and the fields beside it:
/// `next` wherever the remedy is a person's act, a login among them (an
/// account that cannot be picked, by the account's tests below).
#[test]
fn a_faults_kind_and_fields_are_the_protocols_words() {
    let next = "a person starts one from a terminal: `acq auth check`".to_string();
    let cases: Vec<(Fault, Value)> = vec![
        (
            Fault::NoAccounts {
                dir: "/x".into(),
                provider: "mock".into(),
                next: next.clone(),
            },
            json!({ "kind": "not_logged_in", "accounts": [], "next": next }),
        ),
        (
            Fault::NoUuid {
                username: USER.into(),
                next: next.clone(),
            },
            json!({ "kind": "refused", "next": next }),
        ),
        (
            Fault::Unopened(anyhow::anyhow!("disk")),
            json!({ "kind": "store" }),
        ),
        (
            Fault::NotMadeYet {
                username: USER.into(),
                file: Unmade::Intent,
                next: next.clone(),
            },
            json!({ "kind": "store", "next": next }),
        ),
        (
            Fault::NoDaemon {
                because: None,
                next: next.clone(),
            },
            json!({ "kind": "no_daemon", "next": next }),
        ),
        (
            Fault::NoJobOnDisk {
                id: 7,
                next: next.clone(),
            },
            json!({ "kind": "unknown_job", "next": next }),
        ),
        (
            Fault::Unfinished {
                id: 7,
                state: "waiting".into(),
                next: next.clone(),
            },
            json!({ "kind": "wrong_state", "next": next }),
        ),
        (
            Fault::Daemon(acquisition_client::client::DaemonError {
                kind: acquisition_protocol::protocol::ErrorKind::NotLoggedIn,
                message: "no session".into(),
            }),
            json!({ "kind": "not_logged_in" }),
        ),
        // #339: a daemon's account refusal, to a session verb that names
        // one, is its kind and its own words, with no `accounts` (C121)
        (
            Fault::Daemon(acquisition_client::client::DaemonError {
                kind: acquisition_protocol::protocol::ErrorKind::UnknownAccount,
                message: "no account matches \"Missing\"".into(),
            }),
            json!({ "kind": "unknown_account" }),
        ),
        (
            Fault::Other(anyhow::anyhow!("anything")),
            json!({ "kind": "refused" }),
        ),
    ];
    for (fault, fields) in cases {
        assert_eq!(Value::Object(fault.fields()), fields, "{fault}");
        assert_eq!(fault.kind(), fields["kind"], "{fault}");
    }
}

// ---- the account (C121) -------------------------------------------------

#[test]
fn no_index_file_is_not_logged_in_with_an_empty_list() {
    let s = scratch();
    let fault = frontend(&s.mock).account(None).unwrap_err();
    assert!(matches!(fault, Fault::NoAccounts { .. }), "{fault}");
    assert!(
        fault.to_string().contains(&s.mock.display().to_string()),
        "{fault}"
    );
    // a person's act names the world it repairs: the login of this
    // frontend's provider and store root, whatever a terminal's own
    // environment names
    let root = s.mock.parent().unwrap().display().to_string();
    let next = fault.fields()["next"].as_str().unwrap().to_string();
    for said in [root.as_str(), "ACQ_PROVIDER", "mock", "acq auth`"] {
        assert!(next.contains(said), "{said:?} is not in: {next}");
    }
    assert_eq!(frontend(&s.mock).accounts().unwrap().accounts.len(), 0);
}

/// C121 with #374: several to pick from, none named or a bare name two
/// discriminators share, is `ambiguous_account` with each account's row
/// as the accounts listing answers it, two entries of one name (a rename
/// the index has not caught up with), exactly or case aside, each its
/// own, offered by its uuid; the full name picks one.
#[test]
fn several_to_pick_from_is_ambiguous_with_each_accounts_row() {
    let s = scratch();
    login(&s.mock, "Alice#1", "u-1");
    login(&s.mock, "Alice#2", "u-2");
    let f = frontend(&s.mock);
    let listed = serde_json::to_value(f.accounts().unwrap().accounts).unwrap();
    assert_eq!(listed[1]["store"], json!(account_path(&s.mock, "Alice#2")));
    for selector in [None, Some("alice")] {
        let fault = f.account(selector).unwrap_err();
        assert_eq!(
            Value::Object(fault.fields()),
            json!({ "kind": "ambiguous_account", "accounts": listed }),
            "{selector:?}"
        );
    }
    let picked = f.account(Some("Alice#2")).unwrap();
    assert_eq!(picked.id().ok(), Some("u-2"));
    login(&s.mock, "Alice#2", "u-1");
    let fault = f.account(Some("Alice#2")).unwrap_err();
    let rows = &fault.fields()["accounts"];
    assert_eq!(rows[0]["uuid"], "u-1", "{rows}");
    assert_eq!(rows[1]["uuid"], "u-2", "{rows}");
    // and each is offered by the key that picks it, which then does
    let ways = acquisition_verbs::refusal::fault_ways(&fault, false);
    for (way, uuid) in ways.iter().zip(["u-1", "u-2"]) {
        assert_eq!(
            way.0,
            Way::Again {
                account: Selector::typed(uuid),
                realm: None,
                league: None,
            },
            "{ways:?}"
        );
        let picked = f.account(Some(uuid)).unwrap();
        assert_eq!(picked.id().ok(), Some(uuid));
    }
    // two names differing only in case are one name to a selector
    // (C210): each is still its own entry, offered by its id
    login(&s.mock, "alice#2", "u-1");
    for typed in ["Alice#2", "alice#2", "alice"] {
        let fault = f.account(Some(typed)).unwrap_err();
        assert_eq!(fault.kind(), "ambiguous_account", "{typed}");
        let ways = acquisition_verbs::refusal::fault_ways(&fault, false);
        let offered: Vec<&Way> = ways.iter().map(|way| &way.0).collect();
        let by_id = |uuid: &str| Way::Again {
            account: Selector::typed(uuid),
            realm: None,
            league: None,
        };
        assert_eq!(offered, [&by_id("u-1"), &by_id("u-2")], "{typed}");
    }
    // #479: a bare name beside the same name with a discriminator matches
    // both, so the bare one is offered by its id and the other by its
    // whole name, which picks it alone
    login(&s.mock, "Bare", "u-3");
    login(&s.mock, "Bare#1", "u-4");
    let fault = f.account(Some("bare")).unwrap_err();
    let offered: Vec<Way> = acquisition_verbs::refusal::fault_ways(&fault, false)
        .into_iter()
        .map(|(way, _)| way)
        .collect();
    let again = |words: &str| Way::Again {
        account: Selector::typed(words),
        realm: None,
        league: None,
    };
    assert_eq!(offered, [again("u-3"), again("Bare#1")]);
    for (words, uuid) in [("u-3", "u-3"), ("Bare#1", "u-4")] {
        assert_eq!(f.account(Some(words)).unwrap().id().ok(), Some(uuid));
    }
}

/// #479 (a printed command runs as printed) and C51 (an account is
/// selected exactly): every way a verb makes that names an account, made
/// by its production maker for `u-b`, one of two accounts named
/// `Twin#1`, names it by words that resolve to it alone. The match over
/// [`Way`] has no wildcard, so a variant added later says whether it
/// names an account, and the makers run cover every one that does but
/// `RefreshApply`, which only the CLI's plan text makes (its two-account
/// test runs it). The ambiguous refusal's rows are each their own
/// account's; a failed job's way repeats the id the daemon reported,
/// and a saved search's run the words typed (C167, the world's). The
/// act a reader's refusal names (`Act::FirstRead`, met only through the
/// read-only door) and the first policy's example name it the same.
#[test]
fn c51_every_way_naming_an_account_resolves_to_the_one_of_two_of_one_name_it_was_made_for() {
    use acquisition_plan::pricing::{self, Bound};
    use acquisition_verbs::{receipt, refusal};

    /// Each way a refusal's document asks to be spelled, kept.
    #[derive(Default)]
    struct Kept(std::cell::RefCell<Vec<Way>>);
    impl refusal::Surface for Kept {
        fn words(&self, e: &anyhow::Error) -> String {
            format!("{e:#}")
        }
        fn request(&self, way: &Way) -> Option<(Value, Option<&'static str>)> {
            self.0.borrow_mut().push(way.clone());
            Some((Value::Null, None))
        }
    }
    let kept = |e: &anyhow::Error| {
        let kept = Kept::default();
        refusal::document(e, &kept);
        kept.0.into_inner()
    };
    /// The verb a fault's words show by example, kept.
    #[derive(Default)]
    struct Shown(std::cell::RefCell<Vec<acquisition_verbs::ways::Verb>>);
    impl acquisition_verbs::ways::Spelling for Shown {
        fn way(&self, _: &Way) -> Option<String> {
            None
        }
        fn verb(&self, verb: &acquisition_verbs::ways::Verb) -> String {
            self.0.borrow_mut().push(verb.clone());
            String::new()
        }
        fn field(&self, _: &acquisition_verbs::ways::Field) -> Option<String> {
            Some(String::new())
        }
        fn act(&self, _: &acquisition_verbs::ways::Act<'_>) -> String {
            String::new()
        }
    }

    let s = scratch();
    login(&s.mock, "Twin#1", "u-a");
    login(&s.mock, "Twin#1", "u-b");
    let f = frontend(&s.mock);
    let twin = f.account(Some("u-b")).unwrap();
    let words = twin.selector().clone();
    assert_eq!(words.as_str(), "u-b", "a shared name picks neither");
    // its profile on record, as a login leaves it
    ingest(&twin)
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-b", "name": "Twin#1" }),
            1_000,
        )
        .unwrap();
    let now = acquisition_store::now();
    let via = acquisition_store::Provenance::via("test");
    // (the maker, the way, the account it names)
    let mut made: Vec<(&str, Way, &str)> = Vec::new();

    // its intent not made yet: a reader's refusal names the act a person
    // takes, as the account, in this world (`Act::FirstRead`): its line
    // sets this world's provider and store root before `acq policy`, so
    // a terminal whose own environment names another world runs it here
    // (the CLI runs that line whole under another ambient world:
    // `the_first_policy_a_show_offers_is_the_create_as_its_account`)
    let next = match twin.open_read_only() {
        Err(Fault::NotMadeYet { next, .. }) => next,
        other => panic!("not a file not made yet: {:?}", other.err()),
    };
    let line = next
        .split('`')
        .nth(1)
        .unwrap_or_else(|| panic!("no command: {next}"));
    let root = f.root.display().to_string();
    let shell = acquisition_search::answer::Shell::of_environment();
    // the settings in the shell's own words, whatever the root holds,
    // then the command
    let settings =
        shell.with_environment(&[("ACQ_PROVIDER", "mock"), ("ACQ_STORE_DIR", &root)], "");
    let command = line
        .strip_prefix(settings.as_str())
        .unwrap_or_else(|| panic!("not this world's settings first: {next}"));
    let ["acq", "policy", "--account", named] = command.split(' ').collect::<Vec<_>>()[..] else {
        panic!("not `acq policy` as an account: {next}")
    };
    assert_eq!(
        f.account(Some(named)).unwrap().id().ok(),
        Some("u-b"),
        "{next}"
    );

    // an account that cannot be picked: each row by what picks it alone
    let fault = f.account(Some("Twin#1")).unwrap_err();
    for ((way, _), uuid) in refusal::fault_ways(&fault, false)
        .into_iter()
        .zip(["u-a", "u-b"])
    {
        made.push(("an ambiguous name's rows", way, uuid));
    }

    // no policy: the first policy's write, shown by example
    let fault = twin
        .open()
        .unwrap()
        .compile(Realm::Pc, "Standard", now, None)
        .unwrap_err();
    let shown = Shown::default();
    acquisition_verbs::ways::fault_words(&fault, &shown);
    let verbs = shown.0.into_inner();
    assert_eq!(
        verbs,
        [acquisition_verbs::ways::Verb::FirstPolicy {
            account: words.clone()
        }],
        "{fault}"
    );

    // a policy written: a create's undo, a replace's undo
    let first = twin
        .set_policy(&policy(), Expect::Create, PolicyWrite::Merge)
        .unwrap();
    made.push((
        "a policy create's undo",
        receipt::policy_undo(&first).unwrap().0,
        "u-b",
    ));
    let refused = twin
        .keep_league(Realm::Pc, "Hardcore", Expect::Exactly(9))
        .unwrap_err();
    for way in kept(&refused) {
        made.push(("a refused keep", way, "u-b"));
    }
    // a realm the policy covers no league of: the write, by its name
    let fault = twin
        .open()
        .unwrap()
        .compile(Realm::Xbox, "Standard", now, None)
        .unwrap_err();
    let shown = Shown::default();
    acquisition_verbs::ways::fault_words(&fault, &shown);
    assert_eq!(
        shown.0.into_inner(),
        [acquisition_verbs::ways::Verb::PolicySet {
            account: words.clone()
        }],
        "{fault}"
    );
    let eleven: serde_json::Map<String, Value> = (1..=11)
        .map(|n| {
            (
                format!("L{n:02}"),
                json!({ "tabs": "all", "max_age_seconds": 3600 }),
            )
        })
        .collect();
    let replaced = twin
        .set_policy(
            &json!({ "version": 3, "realms": { "pc": { "leagues": eleven } } }),
            Expect::Exactly(1),
            PolicyWrite::Replace,
        )
        .unwrap();
    made.push((
        "a policy replace's undo",
        receipt::policy_undo(&replaced).unwrap().0,
        "u-b",
    ));
    // a conflict: the same clear at the revision that stands
    let stale = twin.clear_policy(Expect::Exactly(1)).unwrap_err();
    for way in kept(&stale) {
        made.push(("a policy clear's conflict", way, "u-b"));
    }

    // a league eleven leagues' policy does not cover: the plan of each
    // of ten, and the policy shown
    let opened = twin.open().unwrap();
    let fault = opened
        .compile(Realm::Pc, "Elsewhere", now, None)
        .unwrap_err();
    for (way, _) in refusal::fault_ways(&fault, false) {
        made.push(("a league not covered", way, "u-b"));
    }

    // a refresh request's plan: its command
    let asked = requested(&twin, Realm::Pc, "Standard", json!({ "tabs": {} }), None);
    let plan = opened.compile_requested(&asked, now).unwrap();
    let notes = acquisition_plan::PlanNotes::default();
    let from = acquisition_verbs::onward::PlanFrom::Compiled;
    for (way, _) in acquisition_verbs::onward::planned(&plan, &notes, Some(&words), from) {
        made.push(("a request's plan", way, "u-b"));
    }

    // a price written over a target the facts do not hold: its undo, a
    // replace's undo and its clear, a conflict's retry and read-back
    let mut intent = opened.intent;
    let facts = opened.facts;
    let set = |intent: &mut Annotations, amount: &str, expect: Expect| {
        pricing::set(
            &facts,
            intent,
            "item/i1",
            "exact",
            Some(amount),
            Some("chaos"),
            expect,
            &via,
            &words,
        )
    };
    let created = set(&mut intent, "1", Expect::Create).unwrap();
    made.push((
        "a price create's undo",
        receipt::price_undo(&created.write, &words).unwrap().0,
        "u-b",
    ));
    let over = set(&mut intent, "2", Expect::Current).unwrap();
    made.push((
        "a price replace's undo",
        receipt::price_undo(&over.write, &words).unwrap().0,
        "u-b",
    ));
    let (clear, _) = receipt::price_clear_offer(&over.write, &words).unwrap();
    made.push(("a price replace's clear", clear, "u-b"));
    for way in kept(&set(&mut intent, "3", Expect::Exactly(1)).unwrap_err()) {
        made.push(("a price conflict", way, "u-b"));
    }
    // the target not in the facts, its own row standing: its status, a
    // search of its realm and the league's tabs
    let missing = pricing::show(
        &facts,
        &intent,
        "item/i1",
        Some(Realm::Pc),
        Some("Standard"),
        Bound::default(),
        &words,
    )
    .unwrap_err();
    for way in kept(&missing) {
        made.push(("a target not in the facts", way, "u-b"));
    }
    // and one another league holds: its show there
    holding(&twin, "pc", "Elsewhere");
    let missing = pricing::show(
        &facts,
        &intent,
        "tab/pc/both",
        Some(Realm::Pc),
        Some("Standard"),
        Bound::default(),
        &words,
    )
    .unwrap_err();
    for way in kept(&missing) {
        made.push(("a target held elsewhere", way, "u-b"));
    }
    // an empty league's status: what a refresh would fetch
    let status = pricing::report(&facts, &intent, Realm::Pc, "Standard")
        .unwrap()
        .status(false, now);
    let held = acquisition_verbs::LeaguesHeld::none(Realm::Pc, "Standard");
    let covering = PolicyRead {
        state: PolicyState::Set,
        revision: Some(1),
        policy: acquisition_plan::SyncPolicy::from_value(
            &json!({ "version": 3, "realms": { "pc": { "leagues": {
            "Standard": { "tabs": "all", "max_age_seconds": 86400 } } } } }),
        )
        .ok(),
    };
    for (way, _) in
        acquisition_verbs::onward::price_status(&status, &held, &words, &covering, false)
    {
        made.push(("an empty league's status", way, "u-b"));
    }
    // one that holds an item, its other leagues cut to ten
    let mut some = status.clone();
    some.counts.items = 1;
    let cut = acquisition_verbs::LeaguesHeld {
        left_out: 1,
        ..held
    };
    for (way, _) in acquisition_verbs::onward::price_status(&some, &cut, &words, &covering, false) {
        made.push(("a league's status", way, "u-b"));
    }
    // no tab on record, a store with items a next fetch reads, and the
    // events after an apply
    let (tabs, _) = acquisition_search::tabs::Tabs::read(
        &facts,
        "pc",
        "Nowhere",
        &Default::default(),
        None,
        false,
        now,
    )
    .unwrap();
    for (way, _) in acquisition_verbs::onward::tabs(&tabs, &cut, &words, Realm::Pc, "Nowhere") {
        made.push(("no tabs known", way, "u-b"));
    }
    let unread = acquisition_store::Status {
        next_fetch_items: 1,
        ..facts.status().unwrap()
    };
    for (way, _) in acquisition_verbs::onward::store_status(&unread, &words) {
        made.push(("a store's status", way, "u-b"));
    }
    let (events, _) = acquisition_verbs::onward::landed_events(&words);
    made.push(("an apply's changes", events, "u-b"));

    // a refused body not held: their list
    let refused = acquisition_verbs::RefusedBodies::one(&facts, 9, now, &words).unwrap_err();
    for way in kept(&refused) {
        made.push(("a refused body not held", way, "u-b"));
    }

    // a failed job of the account, as the daemon reports it: its listing
    let tab = json!({ "realm": "pc", "league": "Standard", "id": "t9", "sub": null });
    let on = acquisition_verbs::jobs::way_on(
        &Outcome::failure(FailureKind::NotFound, "words"),
        9,
        Some(twin.id().unwrap()),
        Some(("stash", &tab)),
        &[],
    )
    .unwrap();
    for (way, _) in on.ways {
        made.push(("a failed job", way, "u-b"));
    }

    // a saved search's name two rows share, run as the words typed
    saved_put(&s.mock, "0000000000a1", "rings");
    saved_put(&s.mock, "0000000000a2", "rings");
    let e = saved::request_of(&f, "rings", Some(&words)).unwrap_err();
    for way in ways(&e) {
        made.push(("a saved search's shared name", way, "u-b"));
    }

    // each way's account, by a match with no wildcard
    let named = |way: &Way| -> (&'static str, Option<String>) {
        match way {
            Way::Again { account, .. } => ("Again", Some(account.to_string())),
            Way::Whole { account } => ("Whole", account.as_ref().map(|a| a.to_string())),
            Way::RefreshAll { account, .. } => ("RefreshAll", Some(account.to_string())),
            Way::Refresh { account, .. } => ("Refresh", Some(account.to_string())),
            Way::PriceList { account, .. } => ("PriceList", Some(account.to_string())),
            Way::Characters { account, .. } => ("Characters", Some(account.to_string())),
            Way::Events { account, .. } => ("Events", Some(account.to_string())),
            Way::Job { .. } => ("Job", None),
            Way::StoreRestore { account, .. } => ("StoreRestore", Some(account.to_string())),
            Way::Jobs => ("Jobs", None),
            Way::Daemon => ("Daemon", None),
            Way::Search(request) => ("Search", request.scope.account.clone()),
            Way::Describe { .. } => ("Describe", None),
            Way::Tabs { account, .. } => ("Tabs", Some(account.to_string())),
            Way::RefreshPlan { account, .. } => ("RefreshPlan", Some(account.to_string())),
            Way::RefreshApply { account, .. } => ("RefreshApply", Some(account.to_string())),
            Way::PriceShow { account, .. } => ("PriceShow", Some(account.to_string())),
            Way::PriceStatus { account, .. } => ("PriceStatus", Some(account.to_string())),
            Way::PriceSet { account, .. } => ("PriceSet", Some(account.to_string())),
            Way::PriceClear { account, .. } => ("PriceClear", Some(account.to_string())),
            Way::PolicySet { account, .. } => ("PolicySet", Some(account.to_string())),
            Way::PolicyKeep { account, .. } => ("PolicyKeep", Some(account.to_string())),
            Way::PolicyClear { account, .. } => ("PolicyClear", Some(account.to_string())),
            Way::Submit { account, .. } => ("Submit", account.as_ref().map(|a| a.to_string())),
            Way::Result { .. } => ("Result", None),
            Way::Accounts => ("Accounts", None),
            Way::PolicyShow { account, .. } => ("PolicyShow", Some(account.to_string())),
            Way::Currencies => ("Currencies", None),
            Way::RefusedBodies { account, .. } => ("RefusedBodies", Some(account.to_string())),
            Way::SavedSearches { .. } => ("SavedSearches", None),
            Way::SavedSearchShow { .. } => ("SavedSearchShow", None),
            Way::SavedSearchRun { account, .. } => {
                ("SavedSearchRun", account.as_ref().map(|a| a.to_string()))
            }
            Way::SavedSearchSet(_) => ("SavedSearchSet", None),
            Way::SavedSearchClear { .. } => ("SavedSearchClear", None),
        }
    };
    let mut covered = std::collections::BTreeSet::new();
    for (maker, way, uuid) in &made {
        let (variant, account) = named(way);
        let Some(account) = account else { continue };
        covered.insert(variant);
        let picked = f
            .account(Some(&account))
            .unwrap_or_else(|e| panic!("{maker}: {way:?} names {account:?}: {e}"));
        assert_eq!(picked.id().ok(), Some(*uuid), "{maker}: {way:?}");
    }
    assert_eq!(
        covered.into_iter().collect::<Vec<_>>(),
        [
            "Again",
            "Characters",
            "Events",
            "PolicyClear",
            "PolicyKeep",
            "PolicySet",
            "PolicyShow",
            "PriceClear",
            "PriceList",
            "PriceSet",
            "PriceShow",
            "PriceStatus",
            "Refresh",
            "RefreshAll",
            "RefreshPlan",
            "RefusedBodies",
            "SavedSearchRun",
            "Search",
            "Submit",
            "Tabs",
            "Whole",
        ],
        "every variant that names an account but RefreshApply, made: {made:?}"
    );
}

/// C53 (an age the text prints stands in words beside its epoch, made
/// at the answer's own time): an account's last login, which `acq
/// accounts` prints as an age, stands in words beside the epoch.
#[test]
fn c53_an_account_row_says_its_last_login_as_an_age() {
    let entry = AccountEntry {
        username: USER.into(),
        last_login: 1_000,
        persisted: true,
        uuid: Some(UUID.into()),
        facts_file: None,
    };
    let dir = Path::new("/stores");
    let row = acquisition_verbs::AccountRow::of(
        &Index::load(dir).unwrap(),
        &entry,
        dir,
        1_000 + 6 * 86_400 + 5,
    );
    let doc = serde_json::to_value(&row).unwrap();
    assert_eq!(doc["last_login"], 1_000);
    assert_eq!(doc["last_login_age"], "6d ago", "{doc}");
    assert_eq!(row.store, account_path(dir, USER));
}

/// C121: a name the index never held is `unknown_account` with every
/// account known, each its listing's row.
#[test]
fn a_selector_matching_none_is_unknown_account_with_the_known() {
    let s = scratch();
    login(&s.mock, USER, UUID);
    let f = frontend(&s.mock);
    let fault = f.account(Some("carol")).unwrap_err();
    assert!(matches!(fault, Fault::UnknownAccount { .. }), "{fault}");
    assert_eq!(
        Value::Object(fault.fields()),
        json!({ "kind": "unknown_account",
            "accounts": serde_json::to_value(f.accounts().unwrap().accounts).unwrap() })
    );
}

/// #479, the door judges whose request it is and names it
/// (`Account::names`), by the index as it stands at each ask: one table
/// over one index. A is `Alice#1`, and so is its twin E; B, `Alice#2`,
/// shares `alice` with both; C and D share `carol`. A request naming
/// none, A's name, its id or a name it shares is A's, and is named by the
/// words that pick A alone: its id while its twin wears its name,
/// whatever words the request named. B's id, words no entry matches and
/// a name two other accounts share are another's, `account_mismatch`,
/// which says what the request named, A by the words that pick it alone
/// and the ways on, and leaves the request as asked. An account named
/// `u-a#2`, whose name without its discriminator is A's id, leaves no
/// words that pick A alone, as a hand-made index can: the request is
/// named by none, for the search to fill with the id. A login that
/// renames A after its `Account` was made, writing its `last_login`, is
/// read at the next ask: the new name is A's and picks it alone, and the
/// old one is the twin's. An index file replaced by one without A's id is
/// `unknown_account`, naming the id, a request naming none included,
/// since the door reads the index to name every request.
#[test]
fn a_request_is_the_selected_accounts_where_the_index_resolves_its_words_to_it() {
    let s = scratch();
    for (name, id) in [
        ("Alice#1", "u-a"),
        ("Alice#1", "u-e"),
        ("Alice#2", "u-b"),
        ("Carol#3", "u-c"),
        ("Carol#4", "u-d"),
    ] {
        login(&s.mock, name, id);
    }
    let a = frontend(&s.mock).account(Some("u-a")).unwrap();
    let its_id_a_name = |mock: &Path| login(mock, "u-a#2", "u-f");
    let renamed = |mock: &Path| {
        Index::load(mock)
            .unwrap()
            .record_login("Alicia#5", "u-a", false, 2_000)
            .unwrap()
    };
    let replaced = |mock: &Path| {
        std::fs::remove_file(mock.join("accounts.json")).unwrap();
        for (name, id) in [("Alice#2", "u-b"), ("Carol#3", "u-c")] {
            login(mock, name, id);
        }
    };
    let alike: fn(&Path) = |_| {};
    let mismatch = |selected| Err(("account_mismatch", selected));
    // what changes the index before the ask, the case, the words a request
    // names, and the words the door names it by, or the kind it is refused
    // as with the words that say A
    type Row = (
        fn(&Path),
        &'static str,
        Option<&'static str>,
        Result<Option<&'static str>, (&'static str, &'static str)>,
    );
    let table: [Row; 13] = [
        (alike, "no account named", None, Ok(Some("u-a"))),
        (
            alike,
            "its name, its twin's too",
            Some("Alice#1"),
            Ok(Some("u-a")),
        ),
        (alike, "its id", Some("u-a"), Ok(Some("u-a"))),
        (alike, "a name it shares", Some("alice"), Ok(Some("u-a"))),
        (alike, "the other's id", Some("u-b"), mismatch("u-a")),
        (alike, "its twin's id", Some("u-e"), mismatch("u-a")),
        (
            alike,
            "words no entry matches",
            Some("zed"),
            mismatch("u-a"),
        ),
        (
            alike,
            "a name two others share",
            Some("carol"),
            mismatch("u-a"),
        ),
        (
            its_id_a_name,
            "no words pick it alone",
            Some("u-a"),
            Ok(None),
        ),
        (
            renamed,
            "its new name",
            Some("Alicia#5"),
            Ok(Some("Alicia#5")),
        ),
        (
            alike,
            "its old name, the twin's",
            Some("Alice#1"),
            mismatch("Alicia#5"),
        ),
        (
            replaced,
            "its id gone",
            Some("Alicia#5"),
            Err(("unknown_account", "u-a")),
        ),
        (
            alike,
            "none named, its id gone",
            None,
            Err(("unknown_account", "u-a")),
        ),
    ];
    for (change, case, words, named) in table {
        change(&s.mock);
        let request: acquisition_search::Request =
            serde_json::from_value(json!({ "scope": { "account": words } })).unwrap();
        let mut naming = request.clone();
        match (a.names(&mut naming), named) {
            (Ok(()), Ok(named)) => {
                assert_eq!(naming.scope.account.as_deref(), named, "{case}");
            }
            (Err(e), Err((kind, selected))) => {
                assert_eq!(
                    naming, request,
                    "{case}: a refused request is left as asked"
                );
                let doc = acquisition_verbs::refusal::document(&e, &Plain);
                assert_eq!(doc["kind"], kind, "{case}: {doc}");
                let said = doc["error"].as_str().unwrap();
                match kind {
                    // the one place the sentence is held (C153): what was
                    // asked, what was selected, and what to do
                    "account_mismatch" => assert_eq!(
                        said,
                        format!(
                            "this request names account `{}`, and the account selected is `{selected}`: a request is answered for the account it names, so select that account, or remove the request's account to ask the selected one",
                            words.unwrap()
                        ),
                        "{case}"
                    ),
                    _ => assert!(said.contains(&format!("`{selected}`")), "{case}: {said}"),
                }
            }
            (got, _) => panic!("{case}: {:?} {naming:?}", got.err()),
        }
    }
}

/// #479, the facts that answer for an account are its own. A rename
/// recorded in the facts is the same account's, and opens. A file at A's
/// path whose only recorded account is B, as a hand copy leaves it, is
/// refused by every read of A's facts through the verbs' one opener: both
/// opens, `facts`, the league list and the quiet read a receipt counts
/// from; the policy is still shown, its holdings unavailable for that
/// cause. The words say whom the index selected, whose facts the file
/// records, and what to do, held here alone.
#[test]
fn an_accounts_facts_that_record_another_account_are_refused_at_the_open() {
    let s = scratch();
    login(&s.mock, "Alice#1", "u-a");
    login(&s.mock, "Bob#2", "u-b");
    let a = frontend(&s.mock).account(Some("u-a")).unwrap();
    let profile = |uuid: &str, name: &str| {
        FactsWriter::open(&a.facts_path())
            .unwrap()
            .record(
                &Endpoint::Profile,
                &json!({}),
                200,
                &json!({ "uuid": uuid, "name": name }),
                1_000,
            )
            .unwrap();
    };
    // its own, renamed since: the id is the account's
    profile("u-a", "Old#9");
    assert!(a.open().is_ok());
    assert!(a.open_read_only().is_ok());
    // B's facts alone at A's path
    let path = a.facts_path();
    for end in ["", "-wal", "-shm"] {
        let file = PathBuf::from(format!("{}{end}", path.display()));
        if file.exists() {
            std::fs::remove_file(file).unwrap();
        }
    }
    profile("u-b", "Bob#2");
    let words = format!(
        "the account selected is `Alice#1` (id u-a), and its facts file {} records another account's facts (id u-b): the store's files do not match its index. Move that file aside and put the account's own facts back from a backup; that file holds none of the account's prices or its policy, and a refresh fetches what the account holds now but none of its history",
        path.display()
    );
    for (read, fault) in [
        ("open", a.open().err()),
        ("open_read_only", a.open_read_only().err()),
        ("facts", a.facts().err()),
        ("league_list", a.league_list(false).err()),
    ] {
        let fault = fault.unwrap_or_else(|| panic!("{read}: another account's facts read"));
        assert_eq!(fault.kind(), "store", "{read}: {fault}");
        assert_eq!(fault.to_string(), words, "{read}");
    }
    assert_eq!(a.facts_read().err(), Some(words.clone()));
    let shown = a.policy_shown(false).unwrap();
    assert_eq!(shown.leagues_held_unavailable, Some(words));
}

/// C51 with C3 and C210: a job names its account by its id, picked at
/// the frontend's door before any daemon is reached, so a job's refusal
/// spawns none: none known, a name the index never held and several
/// unpicked are the door's faults, as a reading verb gives them, a kind
/// that needs no account included once it names one; whatever selector
/// the door admits (none among one account, the name without its
/// discriminator, the full name, the id), the id of the account it picks
/// is what is sent, never what was typed; an entry holding no id is
/// refused `not_logged_in` with the login that records one, as nothing
/// names its account to a daemon; a kind that needs no account and names
/// none is judged by no index; an index that cannot be read is the
/// store's refusal. The door reads the index alone (`job_account` holds
/// no client), so a session live in a daemon whose index was removed is
/// refused as none known, and one whose index was replaced is the
/// daemon's to judge by the id the new index sends (#300).
#[test]
fn c51_a_job_names_its_account_picked_at_the_door() {
    use acquisition_verbs::jobs::{job_account, session_account};
    let s = scratch();
    let f = frontend(&s.mock);
    let refused = |selector| job_account(&f, "stashes", selector).unwrap_err().kind();
    assert_eq!(refused(None), "not_logged_in", "none known");
    assert_eq!(job_account(&f, "sleep", None).unwrap(), None);
    assert_eq!(job_account(&f, "fetch", None).unwrap(), None, "mock");
    login(&s.mock, USER, UUID);
    for typed in [None, Some("alice"), Some(USER), Some(UUID)] {
        let named = job_account(&f, "stashes", typed).unwrap();
        assert_eq!(named.as_deref(), Some(UUID), "{typed:?}");
        assert_eq!(session_account(&f, typed).unwrap(), UUID, "{typed:?}");
    }
    assert_eq!(refused(Some("bob")), "unknown_account");
    let sleep = job_account(&f, "sleep", Some("bob")).unwrap_err();
    assert_eq!(sleep.kind(), "unknown_account");
    login(&s.mock, "Bob#9", "u-bob");
    assert_eq!(refused(None), "ambiguous_account");
    // an entry an earlier build wrote with no id: picked by its name,
    // and refused with the login that records its id
    without_id(&s.mock, "Bob#9");
    let fault = job_account(&f, "stashes", Some("bob")).unwrap_err();
    assert_eq!(fault.kind(), "not_logged_in", "{fault}");
    let next = fault.fields()["next"].as_str().unwrap().to_string();
    assert!(next.contains("acq auth`"), "{next}");
    std::fs::write(s.mock.join("accounts.json"), "not json").unwrap();
    assert_eq!(refused(None), "store");
}

/// `username`'s entry in the index under `dir` as a build before
/// uuid-at-login wrote it: no id.
fn without_id(dir: &Path, username: &str) {
    let path = dir.join("accounts.json");
    let mut index: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for entry in index["accounts"].as_array_mut().unwrap() {
        if entry["username"] == username {
            entry.as_object_mut().unwrap().shift_remove("uuid");
        }
    }
    std::fs::write(&path, index.to_string()).unwrap();
}

#[test]
fn an_entry_without_a_uuid_asked_for_intent_is_refused() {
    let s = scratch();
    login(&s.mock, USER, UUID);
    without_id(&s.mock, USER);
    let account = frontend(&s.mock).account(None).unwrap();
    let fault = account.intent().err().expect("refused");
    assert!(matches!(fault, Fault::NoUuid { .. }), "{fault}");
    // the login of this frontend's world, as every person's act says it;
    // and the daemon stopped there, by the same one maker
    let root = s.mock.parent().unwrap().display().to_string();
    let next = fault.fields()["next"].as_str().unwrap().to_string();
    let stop = frontend(&s.mock).act(acquisition_verbs::frontend::Act::StopDaemon);
    for (act, said) in [(&next, "acq auth`"), (&stop, "acq daemon stop`")] {
        for said in [root.as_str(), "ACQ_PROVIDER", said] {
            assert!(act.contains(said), "{said:?} is not in: {act}");
        }
    }
    assert!(matches!(account.open(), Err(Fault::NoUuid { .. })));
    assert!(matches!(account.policy(), Err(Fault::NoUuid { .. })));
}

// ---- the read-only door (C124) ------------------------------------------

/// Every file under `dir` with its bytes, but the `-wal` and `-shm` SQLite
/// may put beside a database it reads, which the store's read-only opener
/// allows.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let name = path.to_string_lossy();
            !name.ends_with("-wal") && !name.ends_with("-shm")
        })
        .map(|path| {
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect()
}

/// C124 (a read never migrates), the account's read-only door: reads
/// through it leave every database file as it was and make none, a write
/// through the intent handle is refused (the facts handle has no method
/// that writes, C193), and a missing file is refused, never made, as an
/// empty one is never migrated: refused for what the account has not had
/// yet, with the act that makes it.
#[test]
fn c124_the_read_only_door_reads_and_writes_makes_and_migrates_nothing() {
    let s = scratch();
    let account = profiled(&s.mock);
    account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    let facts_file = account.facts_path();
    let intent_file = annotations_path(&s.mock, UUID);
    let before = files(&s.mock);
    assert!(before.contains_key(&facts_file), "{:?}", before.keys());
    assert!(before.contains_key(&intent_file), "{:?}", before.keys());

    let mut opened = account.open_read_only().unwrap();
    assert!(opened.facts.status().unwrap().responses > 0);
    let row = opened
        .intent
        .get(SYNC_POLICY_SCOPE, SYNC_POLICY_KEY, SYNC_POLICY_KIND)
        .unwrap()
        .expect("the stored policy");
    assert_eq!(row.revision, 1);
    assert_eq!(files(&s.mock), before, "a read changed or made a file");

    let refused = put_sync_policy(
        &mut opened.intent,
        &policy(),
        Some(&row),
        PolicyWrite::Replace,
        &Provenance::via("test"),
    )
    .expect_err("a write through the intent");
    assert!(refused.to_string().contains("readonly"), "{refused}");
    drop(opened);
    assert_eq!(files(&s.mock), before, "a refused write changed a file");

    // each file missing in turn, and a facts file with nothing in it,
    // which the writing door would build its schema in
    let refused = |account: &Account| {
        let before = files(&s.mock);
        let fault = account.open_read_only().err().expect("refused");
        assert_eq!(fault.kind(), "store", "{fault}");
        assert_eq!(
            files(&s.mock),
            before,
            "a refused open changed or made a file"
        );
        fault
    };
    // #410: a missing file says what this store holds for the account
    // now, never its past (a file set and then lost reads the same), in
    // words and with no path, and its `next` names the account read once
    // by a writing door in this world, which makes it; reading again is
    // no remedy
    let root = s.mock.parent().unwrap().display().to_string();
    let not_made = |fault: Fault, unmade: Unmade, says: &str| {
        assert!(
            matches!(&fault, Fault::NotMadeYet { file, .. } if *file == unmade),
            "{fault:?}"
        );
        let words = fault.to_string();
        for said in [says, USER] {
            assert!(words.contains(said), "{said:?} is not in: {words}");
        }
        let mock = s.mock.display().to_string();
        for unsaid in [mock.as_str(), "run the command again", ".db", " yet"] {
            assert!(!words.contains(unsaid), "{unsaid:?} is in: {words}");
        }
        let next = fault.fields()["next"].as_str().unwrap().to_string();
        for said in [root.as_str(), "ACQ_PROVIDER", "acq policy --account "] {
            assert!(next.contains(said), "{said:?} is not in: {next}");
        }
    };
    std::fs::remove_file(&intent_file).unwrap();
    not_made(
        refused(&account),
        Unmade::Intent,
        "this store holds no prices and no sync policy for",
    );
    drop(account.intent().unwrap());
    std::fs::remove_file(&facts_file).unwrap();
    not_made(
        refused(&account),
        Unmade::Facts,
        "this store holds nothing fetched for",
    );
    std::fs::write(&facts_file, b"").unwrap();
    assert!(matches!(refused(&account), Fault::Unopened(_)));

    // the intent's own refusal stands before a facts file's absence: an
    // intent file bound to another account, and no facts file beside it,
    // is refused for the intent, which the act `next` names would meet
    // first
    std::fs::remove_file(&facts_file).unwrap();
    drop(Annotations::open_for(&s.mock, "u-other").unwrap());
    std::fs::copy(annotations_path(&s.mock, "u-other"), &intent_file).unwrap();
    let fault = refused(&account);
    assert!(
        matches!(&fault, Fault::Unopened(_))
            && fault.to_string().contains("belongs to another account"),
        "{fault:?}"
    );
}

// ---- the policy write (C52, C35) ----------------------------------------

#[test]
fn a_blind_policy_write_over_a_stored_row_this_build_cannot_read_is_refused() {
    let s = scratch();
    login(&s.mock, USER, UUID);
    let account = frontend(&s.mock).account(None).unwrap();
    account
        .set_policy(&policy(), Expect::Current, PolicyWrite::Merge)
        .unwrap();
    // The store's own door refuses a newer version at put, so the newer
    // build's value is planted under it, as that build would.
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{\"version\":99,\"realms\":{}}' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    // each naming the account it was refused for, which the read-back a
    // frontend prints names
    for write in [PolicyWrite::Merge, PolicyWrite::Replace] {
        let fault = account
            .set_policy(&policy(), Expect::Current, write)
            .unwrap_err();
        assert!(
            matches!(fault.downcast_ref(), Some(Fault::UnreadablePolicy { username, revision: 1, .. }) if username == USER),
            "{fault}"
        );
    }
    // Naming the revision is the reviewed path past it.
    let row = account
        .set_policy(&policy(), Expect::Exactly(1), PolicyWrite::Replace)
        .unwrap();
    assert_eq!(row.row.revision, 2);
    // And the create-only form refuses a row standing.
    let fault = account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Replace)
        .unwrap_err();
    let doc = acquisition_verbs::refusal::document(&fault, &Plain);
    assert_eq!(doc["kind"], "conflict", "{doc}");
    assert_eq!(
        Annotations::open_for(&s.mock, UUID)
            .unwrap()
            .get("account", "", SYNC_POLICY_KIND)
            .unwrap()
            .map(|r| r.revision),
        Some(2)
    );
}

/// The CLI's blind default (moved here with its write): a typo'd policy
/// is refused by the planner's strict parse and nothing lands; a write
/// naming no revision continues the sequence; a named stale revision is
/// a conflict naming the current one, the stored value untouched.
#[test]
fn a_policy_write_is_validated_and_compares_its_revision() {
    let s = scratch();
    login(&s.mock, USER, UUID);
    let account = frontend(&s.mock).account(None).unwrap();
    let typo = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "tabs": "all", "max_age_secs": 60 } } } } });
    let fault = account
        .set_policy(&typo, Expect::Current, PolicyWrite::Merge)
        .unwrap_err();
    assert!(
        matches!(fault.downcast_ref(), Some(Fault::Policy(_))),
        "{fault}"
    );
    assert!(account.policy().unwrap().is_none());
    let first = account
        .set_policy(&policy(), Expect::Current, PolicyWrite::Merge)
        .unwrap();
    let second = account
        .set_policy(&policy(), Expect::Current, PolicyWrite::Merge)
        .unwrap();
    assert_eq!((first.row.revision, second.row.revision), (1, 2));
    let fault = account
        .set_policy(
            &json!({ "version": 3, "realms": {} }),
            Expect::Exactly(first.row.revision),
            PolicyWrite::Replace,
        )
        .unwrap_err();
    assert!(fault.to_string().contains("revision 2"), "{fault}");
    assert_eq!(account.policy().unwrap().unwrap().value, policy());
    let row = account
        .set_policy(&policy(), Expect::Exactly(2), PolicyWrite::Merge)
        .unwrap();
    assert_eq!(
        row.row.written_via, "test",
        "stamped with the frontend's channel"
    );
}

// ---- the refresh flow, no daemon (C38, C44, C111) -----------------------

#[test]
fn an_account_with_no_policy_compiles_to_no_sync_policy_naming_it() {
    let s = scratch();
    let opened = profiled(&s.mock).open().unwrap();
    let fault = opened
        .compile(Realm::Pc, "Standard", 2_000, None)
        .unwrap_err();
    assert!(matches!(fault, Fault::NoSyncPolicy { .. }), "{fault}");
    assert!(fault.to_string().contains(USER), "{fault}");
}

#[tokio::test]
async fn a_plan_whose_policy_revision_moved_is_refused_before_any_daemon() {
    let s = scratch();
    let opened = opened(&s.mock);
    let plan = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    opened
        .account
        .set_policy(&policy(), Expect::Current, PolicyWrite::Merge)
        .unwrap();
    // The intent the open handle holds is the file's; re-open to read it.
    let mut opened = opened.account.open().unwrap();
    let mut client = None;
    let fault = opened.apply(&plan, &mut client).await.unwrap_err();
    assert!(
        matches!(
            fault,
            Fault::Replan { ref error, .. }
                if matches!(**error, acquisition_plan::SpendError::PolicyMoved { .. })
        ),
        "{fault}"
    );
    assert!(client.is_none(), "the gate ran after a connect");
}

/// A surface that spells each value as its debug form.
struct Debugged;
impl acquisition_verbs::ways::Spelling for Debugged {
    fn way(&self, way: &Way) -> Option<String> {
        Some(format!("{way:?}"))
    }
    fn verb(&self, verb: &acquisition_verbs::ways::Verb) -> String {
        format!("{verb:?}")
    }
    fn field(&self, field: &acquisition_verbs::ways::Field) -> Option<String> {
        Some(format!("{field:?}"))
    }
    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        format!("{act:?}")
    }
}

/// C42 (the cut where compiled): a plan compiled under a budget whose
/// policy moved is refused, and the plan it offers again, in the words and
/// as the document's offer alike, is compiled under the same budget.
#[tokio::test]
async fn a_budgeted_plan_whose_policy_moved_offers_its_plan_again_under_the_budget() {
    let s = scratch();
    let opened = opened(&s.mock);
    let budget = std::num::NonZeroU64::new(1);
    let plan = opened
        .compile(Realm::Pc, "Standard", 2_000, budget)
        .unwrap();
    assert_eq!(plan.budget.map(|b| b.max_requests), budget, "{plan:?}");
    opened
        .account
        .set_policy(&policy(), Expect::Current, PolicyWrite::Merge)
        .unwrap();
    let mut opened = opened.account.open().unwrap();
    let fault = opened.apply(&plan, &mut None).await.unwrap_err();
    let again = Way::RefreshPlan {
        account: Selector::typed(USER),
        realm: Realm::Pc,
        league: "Standard".into(),
        max_requests: budget,
    };
    let (words, asked) = acquisition_verbs::ways::asked(&fault, &Debugged);
    assert_eq!(asked.ways, vec![again.clone()], "{words}");
    assert!(words.ends_with(&format!(" with {again:?}")), "{words}");
    let doc = acquisition_verbs::refusal::document(&anyhow::Error::from(fault), &Plain);
    assert_eq!(
        doc["offers"][0]["request"],
        json!(format!("{again:?}")),
        "{doc}"
    );
}

#[tokio::test]
async fn an_empty_plan_is_nothing_with_its_skipped_and_no_daemon() {
    let s = scratch();
    let mut opened = opened(&s.mock);
    listing(&mut ingest(&opened.account), 1_900, json!([]));
    let plan = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    assert!(plan.actions.is_empty(), "{plan:?}");
    let mut client = None;
    let applied = opened.apply(&plan, &mut client).await.unwrap();
    assert_eq!(
        serde_json::to_value(&applied).unwrap(),
        json!({ "applied": false, "requests": 0, "note": NOTHING_TO_DO,
                "skipped": { "tabs": 0, "characters": 0 } })
    );
    assert!(client.is_none());
}

/// C53 (one clock per age): the plan's note that no character is listed
/// in the league says its character listing's age as the plan's wrapper
/// does, measured before the plan's `generated_at`, never at the answer's
/// time — one key name, one clock — on a populated note answered three
/// hours after the plan was made.
#[test]
fn c53_the_plan_note_and_its_wrapper_measure_the_character_listing_alike() {
    use acquisition_plan::{PlanNotes, plan_notes};
    use acquisition_verbs::refresh::{PlanAges, Planned};
    let s = scratch();
    let account = profiled(&s.mock);
    account
        .set_policy(
            &json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
                { "tabs": "all", "characters": "all", "max_age_seconds": 3600 } } } } }),
            Expect::Create,
            PolicyWrite::Replace,
        )
        .unwrap();
    let opened = account.open().unwrap();
    listing(&mut ingest(&opened.account), 1_900, json!([]));
    ingest(&opened.account)
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({}),
            200,
            &json!({ "characters": [ { "id": "c1", "name": "Elsewhere", "league": "Mirage" } ] }),
            1_820,
        )
        .unwrap();
    let plan = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    let snapshot = opened
        .facts
        .refresh_snapshot("pc", "Standard", &opened.intent)
        .unwrap();
    let answered = 2_000 + 3 * 3_600;
    let generated_at = plan.generated_at;
    let planned = Planned {
        plan,
        ages: PlanAges::default(),
        quote_note: None,
        notes: plan_notes(&snapshot, answered, generated_at),
        uncovered_tabs: None,
    }
    .aged(answered);
    assert!(planned.notes != PlanNotes::default(), "{:?}", planned.notes);
    let doc = serde_json::to_value(&planned).unwrap();
    assert_eq!(
        doc["character_listing_fetched_at_age"], "3m before generated_at",
        "{doc}"
    );
    assert_eq!(
        doc["notes"]["character_listing_fetched_at_age"], doc["character_listing_fetched_at_age"],
        "{doc}"
    );
}

/// A plan's ages are derived once ([`PlanSpans`]), and every word a
/// frontend says of them equals the derivation by hand:
/// `span(generated_at - fetched_at)` for a listing, `ago(now,
/// generated_at)` for the plan, and the verbs' [`PlanAges`] from the same
/// spans. Over each unit's edges, a listing after the plan, a clock set
/// back, and a listing never made.
#[test]
fn a_plans_spans_say_what_each_derivation_said_over_every_edge() {
    use acquisition_plan::PlanNotes;
    use acquisition_store::age::{ago, span, span_ago};
    use acquisition_verbs::refresh::{PlanAges, PlanSpans, Planned};
    let s = scratch();
    let opened = opened(&s.mock);
    listing(
        &mut ingest(&opened.account),
        1_000,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
    );
    let compiled = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    // (generated_at, the stash listing's fetched_at, now)
    let table: &[(i64, Option<i64>, i64)] = &[
        (10_000, Some(10_000), 10_000),
        (10_000, Some(9_911), 10_089),
        (10_000, Some(9_910), 10_090),
        (10_000, Some(4_601), 15_399),
        (10_000, Some(4_600), 15_400),
        (200_000, Some(27_201), 372_799),
        (200_000, Some(27_200), 372_800),
        (10_000, Some(10_500), 9_000),
        (10_000, None, 10_000 + 3 * 86_400),
    ];
    for &(generated_at, fetched_at, now) in table {
        let mut plan = compiled.clone();
        plan.generated_at = generated_at;
        plan.basis.stash_listing = match (plan.basis.stash_listing.take(), fetched_at) {
            (Some(mut l), Some(at)) => {
                l.fetched_at = at;
                Some(l)
            }
            _ => None,
        };
        plan.basis.character_listing = None;
        let spans = PlanSpans::of(&plan, now);
        let row = format!("({generated_at}, {fetched_at:?}, {now})");
        // the derivation by hand
        let cli_listing = fetched_at.map(|at| span(generated_at - at));
        let cli_plan = ago(now, Some(generated_at));
        assert_eq!(spans.stash_listing.map(span), cli_listing, "{row}");
        assert_eq!(span_ago(spans.plan), cli_plan, "{row}");
        assert_eq!(spans.character_listing, None, "{row}");
        // and the verbs' words, from the same spans
        let ages = Planned {
            plan,
            ages: PlanAges::default(),
            quote_note: None,
            notes: PlanNotes::default(),
            uncovered_tabs: None,
        }
        .aged(now)
        .ages;
        // every frontend renders the plan at the instant its words were
        // said, never a clock read of its own
        assert_eq!(ages.at, Some(now), "{row}");
        assert_eq!(
            ages.generated_at_age.as_deref(),
            Some(cli_plan.as_str()),
            "{row}"
        );
        assert_eq!(
            ages.stash_listing_fetched_at_age,
            Some(cli_listing.map_or("never".into(), |s| format!("{s} before generated_at"))),
            "{row}"
        );
    }
}

/// C53 (an age the text prints stands in words beside its epoch, made
/// at the answer's own time) and the envelope's schema contract: a
/// plan's ages stand on the verbs' presentation beside the envelope —
/// its age at the answer, its listings' and its snapshot's measured
/// from its own `generated_at` and named so (C163; three times apart,
/// the snapshot, the generation and the answer, so the clock each is
/// read on is told by its words), its quote's at the answer — and the
/// envelope and its quote are the bytes they were, parsed back by the
/// planner's strict reader.
#[test]
fn c53_a_plans_ages_stand_beside_an_envelope_that_round_trips_unchanged() {
    use acquisition_plan::{PlanNotes, RefreshPlan};
    use acquisition_protocol::protocol::{Quote, QuoteJob};
    use acquisition_verbs::refresh::{PlanAges, Planned};
    let s = scratch();
    let opened = opened(&s.mock);
    listing(
        &mut ingest(&opened.account),
        1_900,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
    );
    let mut bare = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    // the snapshot taken 50 seconds before the plan was generated
    bare.basis.snapshot_taken_at = 1_950;
    let work: Vec<QuoteJob> = bare
        .actions
        .iter()
        .map(|a| {
            let (kind, params) = a.job();
            QuoteJob {
                kind: kind.into(),
                params,
            }
        })
        .collect();
    let plan = bare
        .clone()
        .with_quote(Quote {
            observed_at: 2_010,
            provider: bare.provider.clone(),
            account: Some(bare.account_uuid.clone()),
            halted: None,
            work,
            scopes: vec![acquisition_protocol::protocol::QuoteScope {
                key: "stash".into(),
                endpoints: vec!["stash".into()],
                requests: bare.logical_requests,
                queued_ahead: 0,
                policy: None,
                rules: Vec::new(),
                observed_seconds_ago: None,
                eta_seconds: None,
                notes: Vec::new(),
            }],
            not_covered: Vec::new(),
        })
        .unwrap();
    let envelope = serde_json::to_string(&plan).unwrap();
    let planned = Planned {
        plan: plan.clone(),
        ages: PlanAges::default(),
        quote_note: None,
        notes: PlanNotes::default(),
        uncovered_tabs: None,
    }
    .aged(2_000 + 3 * 3_600);
    let doc = serde_json::to_value(&planned).unwrap();
    assert_eq!(doc["generated_at_age"], "3h ago", "{doc}");
    assert_eq!(
        doc["stash_listing_fetched_at_age"], "1m before generated_at",
        "{doc}"
    );
    assert_eq!(doc["character_listing_fetched_at_age"], "never", "{doc}");
    assert_eq!(
        doc["snapshot_taken_at_age"], "50s before generated_at",
        "{doc}"
    );
    assert_eq!(doc["quote_observed_at_age"], "2h ago", "{doc}");
    // the envelope and its quote: the same bytes, read back strictly
    assert_eq!(serde_json::to_string(&planned.plan).unwrap(), envelope);
    for key in [
        "generated_at_age",
        "stash_listing_fetched_at_age",
        "snapshot_taken_at_age",
        "quote_observed_at_age",
    ] {
        assert!(doc["plan"].get(key).is_none(), "{key} in the envelope");
        assert!(
            doc["plan"]["quote"].get(key).is_none(),
            "{key} in the quote"
        );
    }
    let back = RefreshPlan::from_value(&doc["plan"]).unwrap();
    assert_eq!(back, plan);
    assert_eq!(serde_json::to_string(&back).unwrap(), envelope);
}

/// C38 and C46: the reader knows every member a plan document writes. A
/// document with each of [`Planned`]'s members present, each age among
/// them, reads back with the observations its compile recorded, so a
/// member `Planned` gains is written here (its literal names every field)
/// and refused by the reader until the reader knows it.
#[test]
fn the_reader_knows_every_member_a_plan_document_writes() {
    use acquisition_plan::{LeagueNote, NotedList, PlanNotes};
    use acquisition_verbs::refresh::{PlanAges, Planned, UncoveredTabs, read_plan};
    let s = scratch();
    let opened = opened(&s.mock);
    listing(
        &mut ingest(&opened.account),
        1_900,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
    );
    let plan = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    let said = |words: &str| Some(words.to_string());
    let notes = PlanNotes {
        league: Some(LeagueNote {
            realm: Realm::Pc,
            league: "Standard".into(),
            list: NotedList::Characters,
            list_fetched_at: Some(1_000),
            list_fetched_at_age: "16m ago".into(),
        }),
        no_characters_listed: true,
        character_listing_fetched_at_age: said("1m before generated_at"),
    };
    let uncovered = UncoveredTabs { count: 2, of: 3 };
    let whole = Planned {
        plan: plan.clone(),
        ages: PlanAges {
            generated_at_age: said("0s ago"),
            snapshot_taken_at_age: said("0s before generated_at"),
            stash_listing_fetched_at_age: said("1m before generated_at"),
            character_listing_fetched_at_age: said("1m before generated_at"),
            head_oldest_fetch_age: said("1m before generated_at"),
            head_newest_fetch_age: said("1m before generated_at"),
            quote_observed_at_age: said("0s ago"),
            at: Some(2_000),
        },
        quote_note: Some(QuoteNote::NoDaemon),
        notes: notes.clone(),
        uncovered_tabs: Some(uncovered),
    };
    let document = serde_json::to_value(&whole).unwrap();
    let read = read_plan(&document).unwrap_or_else(|e| panic!("{e}: {document}"));
    assert_eq!(read.plan, plan);
    assert_eq!(
        read.quote_note.map(|n| n.to_string()),
        Some(QuoteNote::NoDaemon.to_string())
    );
    assert_eq!(read.notes, notes);
    assert_eq!(read.uncovered_tabs, Some(uncovered));
    // the ages are not read: a reading says them again
    assert!(read.ages.generated_at_age.is_none());
}

/// C38 and C46 (one reader for every door): a serialized plan is read as
/// the document a plan answer is or as its envelope alone, the same plan
/// either way, and the form is told by its shape. The words a document
/// says beside its envelope authorize nothing and are not read, stale or
/// gone. A malformed plan is refused in the words of the form it was read
/// as, and a top level holding a `plan` is never read again as a bare
/// envelope.
#[test]
fn one_reader_takes_the_plan_document_or_its_envelope_alone() {
    use acquisition_plan::{PlanError, PlanNotes};
    use acquisition_verbs::refresh::{PlanAges, Planned, read_plan};
    let s = scratch();
    let opened = opened(&s.mock);
    listing(
        &mut ingest(&opened.account),
        1_900,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
    );
    let plan = opened.compile(Realm::Pc, "Standard", 2_000, None).unwrap();
    let document = serde_json::to_value(
        Planned {
            plan: plan.clone(),
            ages: PlanAges::default(),
            quote_note: Some(QuoteNote::NoDaemon),
            notes: PlanNotes::default(),
            uncovered_tabs: None,
        }
        .aged(2_000),
    )
    .unwrap();
    let envelope = document["plan"].clone();
    // the document returns what its compile recorded, a bare envelope
    // none; neither returns ages, which a reading says again
    let read = read_plan(&document).unwrap();
    assert_eq!(read.plan, plan);
    assert_eq!(
        read.quote_note.map(|n| n.to_string()),
        Some(QuoteNote::NoDaemon.to_string())
    );
    assert_eq!(read.ages.generated_at_age, None);
    let bare = read_plan(&envelope).unwrap();
    assert_eq!(bare.plan, plan);
    assert_eq!(bare.quote_note, None);
    // the offers an answer carries are taken with it and never read; as
    // anything but a list, refused
    let mut offered = document.clone();
    offered["offers"] = json!([{ "request": "acq refresh --apply", "says": "sends it" }]);
    let taken = read_plan(&offered).unwrap();
    assert_eq!(taken.plan, plan);
    offered["offers"] = json!({ "actions": [] });
    let words = read_plan(&offered).unwrap_err().to_string();
    assert!(words.contains("`offers`"), "{words}");
    // a recorded age is said again at the reading, never taken from the
    // file: the plan's, and the league note's list fetch
    let mut stale = document.clone();
    stale["generated_at_age"] = json!("a year ago");
    stale.as_object_mut().unwrap().shift_remove("quote_note");
    stale["notes"] = json!({ "league": { "realm": "pc", "league": "Standard",
        "list_fetched_at": 1_000, "list_fetched_at_age": "a year ago" } });
    let read = read_plan(&stale).unwrap();
    assert_eq!(read.plan, plan);
    assert_eq!(read.quote_note, None);
    let aged = serde_json::to_value(read.aged(4_600)).unwrap();
    assert_eq!(aged["generated_at_age"], "43m ago", "{aged}");
    assert_eq!(
        aged["notes"]["league"]["list_fetched_at_age"], "60m ago",
        "{aged}"
    );

    let mut forged = envelope.clone();
    forged["logical_requests"] = json!(0);
    let mut forged_document = document.clone();
    forged_document["plan"] = forged.clone();
    // an envelope with a `plan` beside its own fields is the document's
    // shape: its `plan` is read, and refused, never the rest
    let mut both = envelope.clone();
    both["plan"] = json!(null);
    for (value, in_document) in [(&forged, false), (&forged_document, true), (&both, true)] {
        let fault = read_plan(value).unwrap_err();
        let words = fault.to_string();
        // the plan compiled again, where the envelope names its scope
        let again: Vec<Way> = acquisition_verbs::refusal::fault_ways(&fault, false)
            .into_iter()
            .map(|(w, _)| w)
            .collect();
        let named = value != &both;
        assert_eq!(
            again,
            named
                .then(|| Way::RefreshPlan {
                    account: Selector::typed(plan.account_name.clone().unwrap()),
                    realm: plan.realm,
                    league: plan.league.clone(),
                    max_requests: plan.budget.map(|b| b.max_requests),
                })
                .into_iter()
                .collect::<Vec<_>>(),
            "{words}"
        );
        assert!(
            matches!(
                fault,
                Fault::Plan(PlanError::MalformedPlan { .. })
                    | Fault::UnreadPlan {
                        error: PlanError::MalformedPlan { .. },
                        ..
                    }
            ),
            "{fault:?}"
        );
        assert_eq!(fault.kind(), "refused", "{words}");
        assert!(words.starts_with("malformed refresh plan: "), "{words}");
        assert_eq!(
            words.contains("the plan document's `plan`, the envelope it carries: "),
            in_document,
            "{words}"
        );
    }

    // The document is read as its own type, strictly: beside a `plan`
    // that validates, a member of the envelope's own at the top (a
    // script's `.actions = []` on the printed document) is refused, naming
    // the set reviewed, so two action sets are never applied by one; any
    // other member is refused by its name, and so is any member beside
    // `plan` that is not exactly what a document writes there: a recorded
    // member of the wrong type, carrying a member its type does not, in
    // another form serde would read, or a `notes` that notes nothing, and
    // an age that is not words; each refusal says the way on
    let mut two_sets = document.clone();
    two_sets["actions"] = json!([]);
    let mut stray = document.clone();
    stray["extra"] = json!(1);
    let mut wrong_type = document.clone();
    wrong_type["quote_note"] = json!(3);
    let mut empty_notes = document.clone();
    empty_notes["notes"] = json!({});
    let mut nested = document.clone();
    nested["uncovered_tabs"] = json!({ "count": 1, "of": 2, "more": 3 });
    let mut nested_notes = document.clone();
    nested_notes["notes"] = json!({ "no_characters_listed": true, "more": 3 });
    // forms serde would read that no document writes: a struct as a
    // positional list, a flag spelled otherwise, an age not in words
    let mut listed = document.clone();
    listed["uncovered_tabs"] = json!([1, 2]);
    let mut flag_written_false = document.clone();
    flag_written_false["notes"] = json!({ "league": null, "no_characters_listed": true });
    let mut age_as_number = document.clone();
    age_as_number["generated_at_age"] = json!(3);
    for (value, named) in [
        (&two_sets, &["`actions`", "`plan.actions`"][..]),
        (&stray, &["`extra`"]),
        (&wrong_type, &["`quote_note`"]),
        (&empty_notes, &["`notes`"]),
        (&nested, &["`uncovered_tabs`"]),
        (&nested_notes, &["`notes`"]),
        (&listed, &["`uncovered_tabs`"]),
        (&flag_written_false, &["`notes`"]),
        (&age_as_number, &["`generated_at_age`"]),
    ] {
        let Err(fault) = read_plan(value) else {
            panic!("read, naming {named:?}: {value}");
        };
        let words = fault.to_string();
        assert_eq!(fault.kind(), "refused", "{words}");
        for name in named {
            assert!(words.contains(name), "{name}: {words}");
        }
        assert!(
            words.ends_with("hand the document as it was answered, or its `plan` alone"),
            "{words}"
        );
    }
    // what the reader does not check: the names a plan carries for its
    // reader, `account_name` among them (the spend gate checks its
    // account's id)
    let mut renamed = envelope.clone();
    renamed["account_name"] = json!("Someone#1");
    assert!(read_plan(&renamed).is_ok());
}

/// C111: a plan whose every request the facts show fetched after it was
/// compiled is spent with no daemon contact, and says what a plan
/// compiled now would fetch.
#[tokio::test]
async fn a_plan_the_facts_have_spent_is_spent_with_its_remaining_count() {
    let s = scratch();
    let mut opened = opened(&s.mock);
    let plan = opened
        .compile(Realm::Pc, "Standard", acquisition_store::now(), None)
        .unwrap();
    assert!(
        matches!(plan.actions.as_slice(), [RefreshAction::ListStashes { .. }]),
        "{plan:?}"
    );
    listing(
        &mut ingest(&opened.account),
        acquisition_store::now(),
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
    );
    let mut client = None;
    let applied = opened.apply(&plan, &mut client).await.unwrap();
    let Apply::Spent {
        spent,
        remaining_requests,
        note,
        ..
    } = &applied
    else {
        panic!("{applied:?}")
    };
    assert_eq!(spent.len(), 1);
    assert_eq!(
        *remaining_requests,
        Some(1),
        "the one tab the listing revealed"
    );
    assert!(
        note.starts_with("nothing to do: every request of this plan is spent — 1 fetched"),
        "{note}"
    );
    assert!(
        !note.contains("acq "),
        "a frontend's command in the shared note: {note}"
    );
    assert!(client.is_none(), "a spent plan contacted a daemon");
}

/// Two applies landing in one second (C34, facts through the store):
/// each apply's `changed:` counts the events committed after its own
/// submit, never the same second's earlier ones. The fault this names:
/// the count read events by whole seconds, so the second apply counted
/// the first one's events again (9 of 20 journeys).
#[test]
fn two_applies_in_one_second_do_not_count_each_others_events() {
    let s = scratch();
    let opened = opened(&s.mock);
    let at = 5_000;
    listing(
        &mut ingest(&opened.account),
        at,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
               { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 }]),
    );
    let fetch = |store: &mut FactsWriter, id: &str, n: usize| {
        let items: Vec<Value> = (0..n)
            .map(|i| {
                json!({ "id": format!("{id}-i{i}"), "name": "", "typeLine": "Chaos Orb",
                             "baseType": "Chaos Orb", "x": i, "y": 0, "w": 1, "h": 1 })
            })
            .collect();
        store
            .record(
                &Endpoint::Stash {
                    realm: "pc".into(),
                    league: "Standard".into(),
                    id: id.into(),
                    sub: None,
                },
                &json!({}),
                200,
                &json!({ "stash": { "id": id, "name": id, "type": "PremiumStash", "index": 0, "items": items } }),
                at,
            )
            .unwrap();
    };
    let first = opened.facts.mark().unwrap();
    fetch(&mut ingest(&opened.account), "t1", 2);
    let second = opened.facts.mark().unwrap();
    fetch(&mut ingest(&opened.account), "t2", 3);

    let changes = StoreChanges::since(&opened.facts, second).unwrap();
    assert_eq!(
        (changes.added, changes.locations, changes.responses),
        (3, 1, 1),
        "the second apply counted only the second ingest: {changes:?}"
    );
    // The first apply still counts what landed while it ran, the second
    // ingest included: the watermark excludes the past, never a neighbour.
    let changes = StoreChanges::since(&opened.facts, first).unwrap();
    assert_eq!((changes.added, changes.locations), (5, 2), "{changes:?}");
}

/// C111 in words: the queued half names the jobs, never a command.
#[test]
fn the_spent_phrase_names_the_jobs_holding_a_request() {
    let action = RefreshAction::ListStashes {
        realm: Realm::Pc,
        league: "Standard".into(),
        reason: acquisition_plan::ListingReason::NeverListed,
    };
    let spent = vec![
        acquisition_plan::Spent {
            action: action.clone(),
            by: acquisition_plan::SpentBy::Queued {
                job_id: 9,
                parent: Some(4),
            },
        },
        acquisition_plan::Spent {
            action,
            by: acquisition_plan::SpentBy::Fetched {
                fetched_at: 100,
                fetched_at_age: None,
            },
        },
    ];
    assert_eq!(
        spent_phrase(&spent, 130),
        "1 fetched after it was compiled, the latest 30s ago, 1 waiting or running in job 4"
    );
}

/// Each cause's sentence, word for word, as the JSON `quote_note` an
/// agent reads says it.
#[test]
fn a_quote_notes_sentence_is_its_cause_in_words() {
    for (note, words) in [
        (
            QuoteNote::NoDaemon,
            "no quote: no daemon running (the plan needs none; a running daemon adds its ETA)",
        ),
        (
            QuoteNote::Timeout(std::time::Duration::from_secs(5)),
            "no quote: the daemon did not answer within 5s — plan compiled offline",
        ),
        (
            QuoteNote::Rejected("names another account".into()),
            "daemon quote rejected: names another account",
        ),
        (
            QuoteNote::Other("a daemon of another contract".into()),
            "no quote: a daemon of another contract — plan compiled offline",
        ),
        (
            QuoteNote::Other("account Alice: not logged in".into()),
            "no quote: account Alice: not logged in — plan compiled offline",
        ),
    ] {
        assert_eq!(note.to_string(), words);
        assert_eq!(serde_json::to_value(&note).unwrap(), json!(words));
    }
}

// ---- the ledger (C45) and the documents ---------------------------------

fn persisted_job(state: &str) -> PersistedJob {
    PersistedJob {
        id: 3,
        kind: "stash".into(),
        state: state.into(),
        priority: 0,
        submitted_by: "cli:1".into(),
        parent: Some(1),
        retries: 2,
        account: Some(USER.into()),
        params: json!({ "id": "t1" }),
        cancel_requested: false,
        submitted_at: 10,
        submitted_at_age: None,
        updated_at: 20,
        updated_at_age: None,
        started_at: None,
        started_at_age: None,
        finished_at: None,
        finished_at_age: None,
    }
}

#[test]
fn a_ledger_row_maps_to_the_live_shape_and_an_unknown_state_is_a_fault() {
    for (word, state) in [
        ("waiting", JobState::Waiting),
        ("running", JobState::Running),
        ("done", JobState::Done),
        ("failed", JobState::Failed),
        ("cancelled", JobState::Cancelled),
    ] {
        let info = job_info(&persisted_job(word)).unwrap();
        assert_eq!(
            (info.state, info.eta_seconds, info.parent, info.retries),
            (state, None, Some(1), 2)
        );
    }
    let fault = job_info(&persisted_job("paused")).unwrap_err();
    assert!(fault.to_string().contains("`paused`"), "{fault}");
}

/// C45, and C53 (an age the text prints stands in words beside its
/// epoch, made at the answer's own time): with no daemon, a job's row
/// says when it was written, the queue and the daemon's report when the
/// ledger was, each as the CLI's text says it, at a given time.
#[test]
fn the_absent_documents_say_running_false_beside_what_the_ledger_holds() {
    const NOW: i64 = 20 + 180;
    let job = Job::Absent {
        persisted: persisted_job("done").aged(NOW),
        next: "n".into(),
    };
    let doc = serde_json::to_value(&job).unwrap();
    assert_eq!(doc["running"], false);
    assert_eq!(doc["persisted"]["state"], "done");
    assert_eq!(
        (
            &doc["persisted"]["updated_at"],
            &doc["persisted"]["updated_at_age"]
        ),
        (&json!(20), &json!("3m ago"))
    );
    assert_eq!(doc["next"], "n");
    assert_eq!(
        serde_json::to_value(Jobs::Absent { persisted: None }).unwrap(),
        json!({ "running": false, "persisted": null })
    );
    let ledger = |written_at| acquisition_store::jobs::Persisted {
        jobs: vec![persisted_job("waiting")],
        written_at,
    };
    let queue = acquisition_verbs::PersistedJobs::of(ledger(Some(20)), false, NOW);
    assert_eq!(queue.written_at_age, "3m ago");
    let empty = acquisition_verbs::PersistedJobs::of(ledger(None), false, NOW);
    assert_eq!(empty.written_at_age, "never");
    let report = DaemonReport::Absent {
        persisted: Some(PersistedSummary::of(&ledger(Some(5)), NOW)),
        log: Some("/l/daemon.log".into()),
    };
    assert_eq!(
        serde_json::to_value(&report).unwrap(),
        json!({ "running": false, "log": "/l/daemon.log",
                "persisted": { "waiting": 1, "recorded_running": 0, "written_at": 5,
                               "written_at_age": "3m ago" } })
    );
}

/// C84 and C10: a running daemon's report is one flat document, its
/// vitals and the identity keys of its handshake side by side under
/// `running` and `compatible`; another daemon's is its identity alone,
/// `compatible: false`, each dimension named (the frontends print it and
/// pin what they add: never replaced, the sibling under `wanted`).
#[test]
fn a_daemons_report_is_flat_whether_it_is_this_clients_or_another() {
    use acquisition_client::client::{DaemonId, Reported};
    use acquisition_protocol::protocol::Response;
    use acquisition_protocol::status::RailsStatus;
    let identity = |provider: &str| {
        DaemonId::judged(
            Reported {
                pid: 4242,
                version: "0.0.1".into(),
                contract: "ffffffffffff".into(),
                artifact: None,
                provider: provider.into(),
                world: "/w".into(),
            },
            "/run/acq/w.sock".into(),
            Ok("/w".into()),
        )
    };
    let status = Response::DaemonStatus {
        pid: 4242,
        version: "0.0.1".into(),
        contract: "ffffffffffff".into(),
        provider: "mock".into(),
        uptime_seconds: 61,
        idle_shutdown_seconds: 60,
        connections: 1,
        jobs_waiting: 0,
        jobs_running: 0,
        policies_known: 0,
        in_flight: 0,
        rails: RailsStatus {
            halted: None,
            stopping: false,
            refresh_failed: None,
            sends: 0,
            max_sends: None,
            journal: None,
            journal_path: None,
            closures: vec![],
        },
        keyring: "ok".into(),
        log: Some("/l/daemon.log".into()),
    };
    let identity_keys = [
        "contract",
        "artifact",
        "world",
        "socket",
        "contract_matches",
        "artifact_matches",
        "artifact_relation",
        "provider_matches",
        "world_matches",
        "wanted",
    ];
    let running = serde_json::to_value(DaemonReport::Running {
        status: Box::new(status),
        identity: Box::new(identity("mock")),
    })
    .unwrap();
    assert_eq!(
        (&running["running"], &running["compatible"]),
        (&json!(true), &json!(true))
    );
    for vital in [
        "pid",
        "uptime_seconds",
        "idle_shutdown_seconds",
        "rails",
        "keyring",
        "log",
    ] {
        assert!(running.get(vital).is_some(), "{vital}: {running}");
    }
    for key in identity_keys {
        assert!(running.get(key).is_some(), "{key}: {running}");
    }
    assert_eq!(running["socket"], "/run/acq/w.sock");
    assert_eq!(running["world"], "/w");
    assert_eq!(running["world_matches"], true);
    assert!(running["wanted"].is_object(), "{running}");

    let other =
        serde_json::to_value(DaemonReport::Incompatible(Box::new(identity("ggg")))).unwrap();
    assert_eq!(
        (&other["running"], &other["compatible"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(other["pid"], 4242, "{other}");
    for key in identity_keys {
        assert!(other.get(key).is_some(), "{key}: {other}");
    }
    assert_eq!(other["provider"], "ggg", "{other}");
    assert_eq!(other["contract_matches"], false, "{other}");
    assert!(other.get("uptime_seconds").is_none(), "{other}");
}

/// C238 (a person's act is `next`): a daemon both at its ceiling and with a
/// login that no longer refreshes asks for both acts, and a job refused
/// for want of a session asks for the login.
#[test]
fn c238_a_next_names_every_act_the_text_asks_for() {
    use acquisition_client::client::{DaemonId, Reported};
    use acquisition_protocol::protocol::Response;
    use acquisition_protocol::status::RailsStatus;
    let s = scratch();
    let f = frontend(&s.mock);
    let report = |halted: bool, ended: bool| DaemonReport::Running {
        status: Box::new(Response::DaemonStatus {
            pid: 1,
            version: "0.0.1".into(),
            contract: "f".into(),
            provider: "mock".into(),
            uptime_seconds: 1,
            idle_shutdown_seconds: 60,
            connections: 1,
            jobs_waiting: 0,
            jobs_running: 0,
            policies_known: 0,
            in_flight: 0,
            rails: RailsStatus {
                halted: halted.then(|| "ceiling".into()),
                refresh_failed: ended.then(|| "revoked".into()),
                ..RailsStatus::default()
            },
            keyring: "ok".into(),
            log: None,
        }),
        identity: Box::new(DaemonId::judged(
            Reported {
                pid: 1,
                version: "0.0.1".into(),
                contract: "f".into(),
                artifact: None,
                provider: "mock".into(),
                world: "/w".into(),
            },
            "/s".into(),
            Ok("/w".into()),
        )),
    };
    for (halted, ended) in [(false, false), (true, false), (false, true), (true, true)] {
        let next = f.acts(acquisition_verbs::onward::daemon_acts(&report(
            halted, ended,
        )));
        let names = |act: &str| next.as_ref().is_some_and(|next| next.contains(act));
        assert_eq!(names("acq daemon stop"), halted, "{next:?}");
        assert_eq!(names("acq auth"), ended, "{next:?}");
    }
    for (kind, asks) in [
        (FailureKind::NotLoggedIn, true),
        (FailureKind::NotRetried, false),
    ] {
        let result = JobResult {
            job_id: 4,
            account: None,
            outcome: Outcome::failure(kind, "words"),
            times: Default::default(),
            failed_children: vec![],
            skipped_children: vec![],
            offers: vec![],
            next: None,
            way_on: None,
            kind: None,
        };
        let next = result.acted(&f).next;
        assert_eq!(next.is_some_and(|n| n.contains("acq auth")), asks);
    }
}

/// A result carries its job's id and account beside the outcome, and a
/// parent's failure its children's tally as a field (C23) and its first
/// failed children detailed, and its skipped ones (C231, a moot job ends
/// skipped) beside them, each with its reason.
#[test]
fn a_job_result_is_the_outcome_with_its_id_and_account() {
    let skipped = "not sent: the stash listing stored for pc \"Standard\" names no tab \"t7\"";
    let result = JobResult {
        job_id: 4,
        account: Some(USER.into()),
        outcome: Outcome::Failure {
            error: "1 of 3 child jobs failed, 1 done, 1 skipped, which the account's stored \
                    listing does not name"
                .into(),
            kind: None,
            children: Some(Children {
                done: 1,
                failed: 1,
                cancelled: 0,
                failed_ids: vec![6],
                skipped: 1,
                skipped_ids: vec![7],
            }),
            payload: None,
        },
        times: Default::default(),
        failed_children: vec![acquisition_verbs::FailedChild {
            job_id: 6,
            kind: "stash".into(),
            target: "Standard/t6".into(),
            error: "GET /stash/Standard/t6 returned 404".into(),
        }],
        skipped_children: vec![acquisition_verbs::SkippedChild {
            job_id: 7,
            kind: "stash".into(),
            target: "Standard/t7".into(),
            reason: skipped.into(),
        }],
        offers: Vec::new(),
        next: None,
        way_on: None,
        kind: None,
    };
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({ "job_id": 4, "account": USER, "outcome": "failure",
                "error": "1 of 3 child jobs failed, 1 done, 1 skipped, which the account's \
                          stored listing does not name",
                "children": { "done": 1, "failed": 1, "cancelled": 0, "failed_ids": [6],
                              "skipped": 1, "skipped_ids": [7] },
                "failed_children": [{ "job_id": 6, "kind": "stash", "target": "Standard/t6",
                                      "error": "GET /stash/Standard/t6 returned 404" }],
                "skipped_children": [{ "job_id": 7, "kind": "stash", "target": "Standard/t7",
                                       "reason": skipped }] })
    );
}

/// A failure that is not a parent's carries no `failed_children`: the
/// field is absent, not an empty list (C53, additive).
#[test]
fn a_plain_failure_serialises_without_failed_children() {
    let result = JobResult {
        job_id: 9,
        account: None,
        outcome: Outcome::failure(FailureKind::NotFound, "GET /stash/Standard/t9 returned 404"),
        times: Default::default(),
        failed_children: Vec::new(),
        skipped_children: Vec::new(),
        offers: Vec::new(),
        next: None,
        way_on: None,
        kind: None,
    };
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({ "job_id": 9, "outcome": "failure", "error": "GET /stash/Standard/t9 returned 404",
                "kind": "not_found" })
    );
}

/// C165 (a failed job says what kind of failure it is; retired, its rule
/// and reason at `crates/acquisition-protocol/tests/wire.rs`) and C143
/// (the way on in each surface's terms): each kind's way on, from the failed
/// job's own kind and params. A stash's 404 offers the league's listing,
/// a substash's its parent tab's fetch; a refusal or fault of GGG's, a
/// 429 that ended the job and an interruption, the same job; a body not
/// recorded, its result; a parent, each failed child's result. A block,
/// a session with no token and the daemon's own fault offer nothing,
/// and a block's words say not to retry (invariant 3); a failure from
/// before the kinds has no way on.
#[test]
fn c165_a_failures_way_on_follows_its_kind() {
    use acquisition_verbs::jobs::way_on;
    let tab = json!({ "realm": "xbox", "league": "Rehearsal", "id": "no-such-tab", "sub": null });
    let sub = json!({ "league": "Rehearsal", "id": "M", "sub": "S9" });
    let child = acquisition_verbs::FailedChild {
        job_id: 12,
        kind: "stash".into(),
        target: "Rehearsal/t".into(),
        error: "x".into(),
    };
    let submit = |kind: &str, params: Value| Way::Submit {
        account: Some(Selector::typed(USER)),
        kind: kind.into(),
        params,
    };
    let ways = |kind: FailureKind, job: (&str, &Value)| -> Vec<Way> {
        way_on(
            &Outcome::failure(kind, "words"),
            9,
            Some(USER),
            Some(job),
            std::slice::from_ref(&child),
        )
        .expect("a kind has a way on")
        .ways
        .into_iter()
        .map(|(way, _)| way)
        .collect()
    };
    assert_eq!(
        ways(FailureKind::NotFound, ("stash", &tab)),
        [submit(
            "stashes",
            json!({ "realm": "xbox", "league": "Rehearsal" })
        )]
    );
    assert_eq!(
        ways(FailureKind::NotFound, ("stash", &sub)),
        [submit("stash", json!({ "league": "Rehearsal", "id": "M" }))]
    );
    for kind in [
        FailureKind::Upstream,
        FailureKind::RateLimited,
        FailureKind::Interrupted,
    ] {
        assert_eq!(ways(kind, ("stash", &tab)), [submit("stash", tab.clone())]);
    }
    assert_eq!(
        ways(FailureKind::Upstream, ("no-such-kind", &tab)),
        [],
        "a kind no client may submit is offered no resubmit"
    );
    assert_eq!(
        ways(FailureKind::NotRecorded, ("stash", &tab)),
        [Way::Result { id: 9, wait: false }]
    );
    assert_eq!(
        ways(FailureKind::Children, ("apply", &tab)),
        [Way::Result {
            id: 12,
            wait: false
        }]
    );
    for kind in [
        FailureKind::Blocked,
        FailureKind::NotRetried,
        FailureKind::NotLoggedIn,
        FailureKind::Internal,
    ] {
        assert_eq!(ways(kind, ("stash", &tab)), [], "{kind}");
        // the job a refresh's 503 or a rejected grant ended offers no
        // resubmit either
        assert_eq!(ways(kind, ("whoami", &json!({}))), [], "{kind}");
    }
    // a 403 or 503 never retried sends nothing, and says no halt stops
    // every send: it set none
    let not_retried = way_on(
        &Outcome::failure(FailureKind::NotRetried, "words"),
        9,
        None,
        Some(("stash", &tab)),
        &[],
    )
    .unwrap();
    assert!(
        not_retried.words.contains("never retried") && !not_retried.words.contains("sends nothing"),
        "{}",
        not_retried.words
    );
    // a client's job takes its failure's way on: after a rejected grant,
    // a login named and nothing resubmitted; after a 429 that ended it,
    // the same job once the closure that 429 made has ended
    let characters = json!({ "realm": "pc" });
    assert_eq!(
        ways(FailureKind::NotLoggedIn, ("characters", &characters)),
        []
    );
    let login = way_on(
        &Outcome::failure(FailureKind::NotLoggedIn, "words"),
        9,
        Some(USER),
        Some(("characters", &characters)),
        &[],
    )
    .unwrap();
    assert!(login.words.contains("`acq auth`"), "{}", login.words);
    assert_eq!(
        ways(FailureKind::RateLimited, ("characters", &characters)),
        [submit("characters", characters.clone())]
    );
    let blocked = way_on(
        &Outcome::failure(FailureKind::Blocked, "words"),
        9,
        None,
        Some(("stash", &tab)),
        &[],
    )
    .unwrap();
    // a block's closure is no person's to end (C216): its waits are named,
    // each at most an hour, and no person or verb as what ends it
    assert!(
        blocked.words.starts_with("do not submit it again")
            && blocked.words.contains("each wait is at most an hour")
            && !blocked.words.contains("person"),
        "{}",
        blocked.words
    );
    let old = Outcome::Failure {
        error: "boom".into(),
        kind: None,
        children: None,
        payload: None,
    };
    assert_eq!(way_on(&old, 9, None, Some(("stash", &tab)), &[]), None);
}

// ---- the store's reads as documents (C149) ------------------------------

/// C149 and C53: the events of a window are one document, ten by default
/// beside how many it returned and whether the limit was reached; a
/// `limit` names more, and `limit: 0` returns none, its limit reached.
#[test]
fn c149_events_are_one_document_ten_by_default_with_the_limit_said() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = FactsWriter::open(&dir.path().join("facts.db")).unwrap();
    let now = acquisition_store::now();
    let items: Vec<Value> = (0..12)
        .map(|n| {
            json!({ "id": format!("i{n:02}"), "typeLine": "Iron Ring", "baseType": "Iron Ring",
                         "frameType": 0, "identified": true, "ilvl": 1, "x": n, "y": 0 })
        })
        .collect();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t1".into(),
                sub: None,
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": items } }),
            now - 60,
        )
        .unwrap();
    let read = |limit| acquisition_verbs::events::Events::read(&store, now, 24.0, limit).unwrap();
    let ten = read(None);
    assert_eq!((ten.limit, ten.returned, ten.limit_reached), (10, 10, true));
    assert_eq!(ten.rows.len(), 10);
    let doc = serde_json::to_value(&ten).unwrap();
    assert!(doc.is_object(), "{doc}");
    assert_eq!(doc["rows"].as_array().map(Vec::len), Some(10), "{doc}");
    let none = read(Some(0));
    assert_eq!(
        (none.limit, none.returned, none.limit_reached),
        (0, 0, true)
    );
    let all = read(Some(50));
    assert_eq!((all.returned, all.limit_reached), (12, false));
    let summary = acquisition_verbs::events::EventSummary::of(
        &all,
        acquisition_verbs::events::summary(&store, &all.rows),
        false,
        now,
    );
    assert_eq!((summary.events, summary.locations), (12, 1));
    assert_eq!(summary.by_kind.added, 12);
}

/// C47 (malformed input a structured error): an `hours` below zero or
/// not a number is refused as `arguments`, in the request's word, where
/// `-1e300` would overflow the window's subtraction; a window reaching
/// past the epoch reads every event; and a `usize::MAX` limit is no
/// limit, read through the store's one bind.
#[test]
fn an_events_window_is_bounded_where_both_frontends_read_it() {
    use acquisition_verbs::events::Events;
    use acquisition_verbs::refusal::{Arguments, document};
    let dir = tempfile::tempdir().unwrap();
    let mut store = FactsWriter::open(&dir.path().join("facts.db")).unwrap();
    let now = acquisition_store::now();
    let items: Vec<Value> = (0..3)
        .map(|n| {
            json!({ "id": format!("i{n:02}"), "typeLine": "Iron Ring", "baseType": "Iron Ring",
                         "frameType": 0, "identified": true, "ilvl": 1, "x": n, "y": 0 })
        })
        .collect();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t1".into(),
                sub: None,
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": items } }),
            now - 60,
        )
        .unwrap();
    for hours in [-1.0, -1e300, f64::NAN, f64::NEG_INFINITY] {
        let e = Events::read(&store, now, hours, None).unwrap_err();
        assert!(e.downcast_ref::<Arguments>().is_some(), "{hours}: {e:#}");
        let words = e.to_string();
        assert!(
            words.starts_with("`hours` is how far back") && words.contains("name 0 or more hours"),
            "{hours}: {words}"
        );
        assert_eq!(document(&e, &Plain)["kind"], "arguments", "{hours}");
    }
    for hours in [1e300, f64::INFINITY] {
        let all = Events::read(&store, now, hours, None).unwrap();
        assert_eq!(all.returned, 3, "{hours}");
    }
    let unbounded = Events::read(&store, now, 1.0, Some(usize::MAX)).unwrap();
    assert_eq!((unbounded.returned, unbounded.limit_reached), (3, false));
}

/// C53 (an age the text prints stands in words beside its epoch, made
/// at the answer's own time): the three makers that read their rows
/// from the store — the events of a window, the refused bodies, the
/// policy shown — each say a populated row's time at the time given, in
/// the document an agent reads.
#[test]
fn c53_the_events_the_refused_bodies_and_the_policy_shown_say_their_ages() {
    const AT: i64 = 1_000;
    let dir = tempfile::tempdir().unwrap();
    let mut store = FactsWriter::open(&dir.path().join("facts.db")).unwrap();
    let stash = |items: Value| json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": items } });
    let endpoint = Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "t1".into(),
        sub: None,
    };
    let ring = json!({ "id": "i1", "typeLine": "Iron Ring", "baseType": "Iron Ring",
                       "frameType": 0, "identified": true, "ilvl": 1, "x": 0, "y": 0 });
    store
        .record(
            &endpoint,
            &json!({ "league": "Standard" }),
            200,
            &stash(json!([ring])),
            AT,
        )
        .unwrap();
    // an item with no id: a body the store refuses and keeps
    let nameless = json!({ "typeLine": "Iron Ring", "baseType": "Iron Ring",
                           "frameType": 0, "identified": true, "ilvl": 1, "x": 1, "y": 0 });
    assert!(
        store
            .record(
                &endpoint,
                &json!({ "league": "Standard" }),
                200,
                &stash(json!([nameless])),
                AT + 60
            )
            .is_err()
    );

    let events = acquisition_verbs::events::Events::read(&store, AT + 120, 24.0, None).unwrap();
    let doc = serde_json::to_value(&events).unwrap();
    assert_eq!(doc["rows"][0]["at"], AT, "{doc}");
    assert_eq!(doc["rows"][0]["at_age"], "2m ago", "{doc}");

    let refused =
        acquisition_verbs::RefusedBodies::read(&store, Some(50), AT + 60 + 3 * 3_600).unwrap();
    let doc = serde_json::to_value(&refused).unwrap();
    assert_eq!(doc["rows"][0]["fetched_at"], AT + 60, "{doc}");
    assert_eq!(doc["rows"][0]["fetched_at_age"], "3h ago", "{doc}");

    // one body in full by its row id, aged alike; an id the store holds
    // none under is refused as `refused_body_not_found`, in the request's
    // words, offering their list as the account's (C143)
    let id = refused.rows[0].id;
    let one = acquisition_verbs::RefusedBodies::one(
        &store,
        id,
        AT + 60 + 3 * 3_600,
        &Selector::typed(USER),
    )
    .unwrap();
    let doc = serde_json::to_value(&one).unwrap();
    assert_eq!(doc["fetched_at_age"], "3h ago", "{doc}");
    assert_eq!(doc["body"]["stash"]["id"], "t1", "{doc}");
    let missing =
        acquisition_verbs::RefusedBodies::one(&store, id + 100, AT, &Selector::typed(USER))
            .unwrap_err();
    let doc = acquisition_verbs::refusal::document(&missing, &Plain);
    assert_eq!(doc["kind"], "refused_body_not_found", "{doc}");
    assert_eq!(
        doc["error"],
        format!(
            "no refused body with id {}; their list names each by its id",
            id + 100
        ),
        "{doc}"
    );
    assert_eq!(
        doc["offers"],
        json!([{
            "request": format!("{:?}", Way::RefusedBodies { account: Selector::typed(USER), limit: None }),
            "says": "the refused bodies, each with its id",
            "tool": "store_refused",
        }]),
        "{doc}"
    );

    let mut intent = Annotations::open_memory_for(UUID).unwrap();
    let row = intent
        .put::<acquisition_plan::SyncPolicy>(
            acquisition_store::SYNC_POLICY_SCOPE,
            acquisition_store::SYNC_POLICY_KEY,
            &policy(),
            None,
            &acquisition_store::Provenance::via("test"),
        )
        .unwrap();
    let shown = |policy: Option<acquisition_store::AnnotationRow>| acquisition_verbs::PolicyShown {
        policy,
        said: None,
        leagues_held: Vec::new(),
        leagues_held_unavailable: None,
    };
    let aged = row.clone().aged(row.updated_at + 2 * 86_400);
    let doc = serde_json::to_value(shown(Some(aged))).unwrap();
    assert_eq!(doc["policy"]["updated_at"], row.updated_at, "{doc}");
    assert_eq!(doc["policy"]["updated_at_age"], "2d ago", "{doc}");
    assert_eq!(
        doc["policy"]["revision"], row.revision,
        "the row stands whole: {doc}"
    );
    assert_eq!(
        serde_json::to_value(shown(None)).unwrap(),
        json!({ "policy": null, "leagues_held": [] })
    );
}

/// One ledger row of `state` with `id`, in the live list's shape.
fn job_row(id: u64, state: &str) -> PersistedJob {
    PersistedJob {
        id,
        ..persisted_job(state)
    }
}

/// C149 and C53 (no exemption for the open jobs): the live list is one
/// document, its counts the daemon's over every job (C166) — 800 done,
/// 12 waiting with predicted starts, one running — beside the first
/// pages it read: the ten newest open rows (by id, not by when they
/// run) and the ten newest finished, in id order, with what each left
/// out; `expand`'s every page lists every job, and a view narrowed to
/// one state counts only its own left out. The ledger's queue is ten of
/// its open rows beside its counts.
#[test]
fn c149_the_job_list_counts_every_job_beside_ten_open_and_ten_finished() {
    let mut jobs: Vec<_> = (1..=800)
        .map(|id| job_info(&job_row(id, "done")).unwrap())
        .collect();
    for id in 801..=812 {
        let mut waiting = job_info(&job_row(id, "waiting")).unwrap();
        waiting.eta_seconds = Some(id - 800);
        jobs.push(waiting);
    }
    jobs.push(job_info(&job_row(813, "running")).unwrap());
    let counts = ListCounts {
        total: 813,
        running: 1,
        waiting: 12,
        done: 800,
        soonest_eta_seconds: Some(1),
        latest_eta_seconds: Some(12),
        ..ListCounts::default()
    };
    let newest =
        |view: fn(u64) -> bool| -> Vec<_> { jobs.iter().filter(|j| view(j.id)).cloned().collect() };
    let listed = acquisition_verbs::Listed::of(
        newest(|id| (791..=800).contains(&id) || id >= 804),
        &counts,
        ListState::All,
    );
    assert_eq!(listed.counts.total, 813);
    assert_eq!(
        (
            listed.counts.by_state.done,
            listed.counts.by_state.waiting,
            listed.counts.by_state.running
        ),
        (800, 12, 1)
    );
    assert_eq!(listed.counts.next_starts_in_seconds, Some(1));
    assert_eq!(listed.counts.last_starts_in_seconds, Some(12));
    let ids: Vec<u64> = listed.rows.iter().map(|j| j.id).collect();
    let expected: Vec<u64> = (791..=800).chain(804..=813).collect();
    assert_eq!(
        ids, expected,
        "the ten newest done, then the ten newest open, in id order"
    );
    assert_eq!((listed.open_left_out, listed.finished_left_out), (3, 790));
    assert_eq!(listed.left_out_needs, Some("expand"));
    let doc = serde_json::to_value(Jobs::Live(listed)).unwrap();
    assert_eq!(doc["running"], true, "{doc}");
    assert_eq!(doc["total"], 813, "{doc}");
    assert_eq!(doc["by_state"]["done"], 800, "{doc}");
    assert_eq!(doc["rows"].as_array().map(Vec::len), Some(20));

    let all = acquisition_verbs::Listed::of(jobs.clone(), &counts, ListState::All);
    assert_eq!(all.rows.len(), 813);
    assert_eq!((all.open_left_out, all.finished_left_out), (0, 0));
    assert_eq!(all.left_out_needs, None);

    let open = acquisition_verbs::Listed::of(newest(|id| id >= 804), &counts, ListState::Open);
    assert_eq!((open.open_left_out, open.finished_left_out), (3, 0));
    let finished = acquisition_verbs::Listed::of(
        newest(|id| (791..=800).contains(&id)),
        &counts,
        ListState::Finished,
    );
    assert_eq!(
        (finished.open_left_out, finished.finished_left_out),
        (0, 790)
    );

    // The view's two first pages are two reads, and a job running at the
    // open read and finished by the finished one is in both; it is one
    // row, the later reading, and the counts (the later read's) leave
    // nothing out.
    let running = {
        let mut job = job_info(&job_row(5, "running")).unwrap();
        job.eta_seconds = None;
        job
    };
    let waiting = job_info(&job_row(6, "waiting")).unwrap();
    let finished_since = job_info(&job_row(5, "done")).unwrap();
    let after = ListCounts {
        total: 2,
        waiting: 1,
        done: 1,
        ..ListCounts::default()
    };
    let twice = acquisition_verbs::Listed::of(
        vec![running, waiting, finished_since],
        &after,
        ListState::All,
    );
    let rows: Vec<(u64, JobState)> = twice.rows.iter().map(|j| (j.id, j.state)).collect();
    assert_eq!(rows, [(5, JobState::Done), (6, JobState::Waiting)]);
    assert_eq!((twice.open_left_out, twice.finished_left_out), (0, 0));

    let persisted = acquisition_store::jobs::Persisted {
        jobs: (1..=12).map(|id| job_row(id, "waiting")).collect(),
        written_at: Some(20),
    };
    let queue = acquisition_verbs::PersistedJobs::of(persisted.clone(), false, 0);
    assert_eq!(
        (queue.total, queue.waiting, queue.recorded_running),
        (12, 12, 0)
    );
    assert_eq!((queue.jobs.len(), queue.left_out), (10, 2));
    let doc = serde_json::to_value(Jobs::Absent {
        persisted: Some(queue),
    })
    .unwrap();
    assert_eq!(doc["running"], false, "{doc}");
    assert_eq!(doc["persisted"]["total"], 12, "{doc}");
    let whole = acquisition_verbs::PersistedJobs::of(persisted, true, 0);
    assert_eq!((whole.jobs.len(), whole.left_out), (12, 0));
}

/// C149 and C53 (no exemption for a handful of names): the accounts listing
/// counts every account beside ten of them, every one under `expand`.
#[test]
fn c149_the_accounts_are_counted_beside_ten() {
    let s = scratch();
    for n in 0..12 {
        login(&s.mock, &format!("Exile{n:02}#1"), &format!("u-{n}"));
    }
    let whole = frontend(&s.mock).accounts().unwrap();
    assert_eq!(
        (whole.total, whole.accounts.len(), whole.left_out),
        (12, 12, 0)
    );
    let listed = whole.clone().bounded(false);
    assert_eq!((listed.total, listed.accounts.len()), (12, 10));
    assert_eq!(listed.left_out, 2);
    let doc = serde_json::to_value(&listed).unwrap();
    assert_eq!(doc["left_out_needs"], "expand", "{doc}");
    assert_eq!(doc["provider"], "mock", "{doc}");
    let all = whole.bounded(true);
    assert_eq!((all.accounts.len(), all.left_out), (12, 0));
    assert!(
        serde_json::to_value(&all)
            .unwrap()
            .get("left_out_needs")
            .is_none()
    );
}

/// C149, the pin: every document a verb returns serializes to one JSON
/// object, never a bare array or a bare null — each of the answers
/// (characters, the events and their summary, the job list live and
/// absent, the accounts, the policy shown, the refused bodies, the
/// leagues held and the stored league list) and the daemon's report
/// beside them, each over an empty world, where a bare list would have
/// been `[]` and a missing row `null`.
#[test]
fn c149_every_document_a_verb_returns_is_one_json_object() {
    use acquisition_verbs::events::{EventSummary, Events};
    let s = scratch();
    login(&s.mock, USER, UUID);
    let store = FactsWriter::open(&s.mock.join("facts.db")).unwrap();
    let events = Events::read(&store, acquisition_store::now(), 24.0, None).unwrap();
    let documents: Vec<(&str, Value)> = vec![
        (
            "characters",
            serde_json::to_value(acquisition_verbs::Characters::of(
                None,
                None,
                Vec::new(),
                &Default::default(),
                None,
                false,
                0,
            ))
            .unwrap(),
        ),
        (
            "events",
            serde_json::to_value(Events::read(&store, 0, 1.0, Some(0)).unwrap()).unwrap(),
        ),
        (
            "event summary",
            serde_json::to_value(EventSummary::of(&events, Vec::new(), false, 0)).unwrap(),
        ),
        (
            "jobs, live",
            serde_json::to_value(Jobs::Live(acquisition_verbs::Listed::of(
                Vec::new(),
                &ListCounts::default(),
                ListState::All,
            )))
            .unwrap(),
        ),
        (
            "jobs, no queue",
            serde_json::to_value(Jobs::Absent { persisted: None }).unwrap(),
        ),
        (
            "jobs, the ledger's",
            serde_json::to_value(Jobs::Absent {
                persisted: Some(acquisition_verbs::PersistedJobs::of(
                    acquisition_store::jobs::Persisted {
                        jobs: Vec::new(),
                        written_at: None,
                    },
                    false,
                    0,
                )),
            })
            .unwrap(),
        ),
        (
            "accounts",
            serde_json::to_value(frontend(&s.mock).accounts().unwrap().bounded(false)).unwrap(),
        ),
        (
            "policy shown",
            serde_json::to_value(acquisition_verbs::PolicyShown {
                policy: None,
                said: None,
                leagues_held: Vec::new(),
                leagues_held_unavailable: None,
            })
            .unwrap(),
        ),
        (
            "leagues held",
            serde_json::to_value(acquisition_verbs::LeaguesHeld::of(
                Vec::new(),
                &acquisition_verbs::leagues::PolicyRead::of(None),
                Realm::Pc,
                None,
                false,
            ))
            .unwrap(),
        ),
        (
            "league list",
            serde_json::to_value(
                frontend(&s.mock)
                    .account(None)
                    .unwrap()
                    .league_list(false)
                    .unwrap(),
            )
            .unwrap(),
        ),
        (
            "refused bodies",
            serde_json::to_value(
                acquisition_verbs::RefusedBodies::read(&store, Some(50), 0).unwrap(),
            )
            .unwrap(),
        ),
        (
            "daemon, absent",
            serde_json::to_value(DaemonReport::Absent {
                persisted: None,
                log: None,
            })
            .unwrap(),
        ),
        (
            "saved searches",
            serde_json::to_value(
                acquisition_verbs::saved::list(&frontend(&s.mock), None, false).unwrap(),
            )
            .unwrap(),
        ),
    ];
    for (name, doc) in &documents {
        assert!(doc.is_object(), "{name}: {doc}");
    }
    assert_eq!(
        documents[7].1,
        json!({ "policy": null, "leagues_held": [] })
    );
}

// ---- what the store holds beyond the league -----------------------------

/// The one owner of the words a sync policy is said in: a table of
/// policies over the facts of one account, each said as `policy show` and
/// `policy set` say it, in the golden `tests/fixtures/policy_said.txt`.
///
/// Regenerate with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p
/// acquisition-verbs --test documents a_sync_policy_is_said`, then read
/// the diff.
#[test]
fn a_sync_policy_is_said_in_words_a_line_a_league() {
    let s = scratch();
    let mut store = FactsWriter::open(&s.mock.join("facts.db")).unwrap();
    let mut listed: Vec<Value> = [("t1", "Currency"), ("t2", "Maps"), ("t3", "")]
        .iter()
        .enumerate()
        .map(
            |(i, (id, name))| json!({ "id": id, "name": name, "type": "PremiumStash", "index": i }),
        )
        .collect();
    let tab = |id: &str, name: &str| json!({ "id": id, "name": name, "type": "PremiumStash" });
    listed.push(
        json!({ "id": "f1", "name": "Sales", "type": "Folder", "index": 3,
                        "children": [tab("a1", "Rings"), tab("a2", "Belts")] }),
    );
    listed.push(json!({ "id": "m1", "name": "Atlas", "type": "MapStash", "index": 4 }));
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": listed }),
            10,
        )
        .unwrap();
    // a map tab's page, which its own fetch brings
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "m1".into(),
                sub: None,
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "m1", "name": "Atlas", "type": "MapStash", "items": [],
                "children": [{ "id": "s1", "name": "1", "type": "MapStash" }] } }),
            20,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({}),
            200,
            &json!({ "characters": [
                { "id": "c1", "name": "Ada", "league": "Standard" },
                { "id": "c2", "name": "Ben", "league": "Keepers" },
                { "id": "c3", "name": "Cy" },
            ] }),
            10,
        )
        .unwrap();
    let many = |n: usize| (1..=n).map(|i| format!("x{i:02}")).collect::<Vec<_>>();
    let all = json!({ "tabs": "all", "characters": "all", "max_age_seconds": 3600 });
    let eleven: serde_json::Map<String, Value> = many(11)
        .into_iter()
        .map(|league| (league, all.clone()))
        .collect();
    let standard = |entry: Value| json!({ "pc": { "leagues": { "Standard": entry } } });
    let bounded = [false];
    let both = [false, true];
    let cases: [(&str, Value, &[bool]); 16] = [
        (
            "every tab and every character, an hour",
            standard(all.clone()),
            &bounded,
        ),
        (
            "two tabs by name, one with no name and one not on disk; no characters; a day",
            standard(json!({ "tabs": ["t2", "t1", "t3", "gone"], "max_age_seconds": 86400 })),
            &bounded,
        ),
        (
            "one tab, and an age that is neither",
            standard(json!({ "tabs": ["t1"], "max_age_seconds": 5400 })),
            &bounded,
        ),
        (
            "a folder, one of its tabs beside it, and a map tab",
            standard(json!({ "tabs": ["f1", "a1", "m1"], "max_age_seconds": 3600 })),
            &bounded,
        ),
        (
            "ids listed twice",
            standard(
                json!({ "tabs": ["t2", "t1", "t2"], "characters": ["c1", "c1"],
                             "max_age_seconds": 3600 }),
            ),
            &bounded,
        ),
        (
            "characters by name, one of them in another league; no tabs",
            standard(json!({ "characters": ["c1", "c2"], "max_age_seconds": 3600 })),
            &bounded,
        ),
        (
            "a character's name where its id belongs, and one the listing gave no league",
            standard(json!({ "characters": ["Ada", "c3"], "max_age_seconds": 3600 })),
            &bounded,
        ),
        (
            "the same tab id in a league that does not hold it",
            json!({ "pc": { "leagues": { "Keepers":
                { "tabs": ["t1"], "characters": ["c2"], "max_age_seconds": 3600 } } } }),
            &bounded,
        ),
        (
            "eleven tabs listed",
            standard(json!({ "tabs": many(11), "max_age_seconds": 3600 })),
            &both,
        ),
        (
            "eleven characters listed",
            standard(json!({ "characters": many(11), "max_age_seconds": 3600 })),
            &both,
        ),
        (
            "eleven leagues",
            json!({ "pc": { "leagues": eleven } }),
            &both,
        ),
        (
            "two realms, two leagues in one",
            json!({
                "xbox": { "leagues": { "Standard": all.clone() } },
                "pc": { "leagues": { "Standard": all.clone(), "Keepers": all.clone() } },
            }),
            &bounded,
        ),
        (
            "PoE2",
            json!({ "poe2": { "leagues": { "Standard":
                { "characters": "all", "max_age_seconds": 3600 } } } }),
            &bounded,
        ),
        (
            "an age of seconds",
            standard(json!({ "tabs": "all", "max_age_seconds": 90 })),
            &bounded,
        ),
        (
            "a realm with no leagues",
            json!({ "pc": { "leagues": {} } }),
            &bounded,
        ),
        ("no realm", json!({}), &bounded),
    ];
    let mut told = String::new();
    let mut tell =
        |case: &str, realms: &Value, facts: Option<&acquisition_store::Store>, expand| {
            let policy = acquisition_plan::SyncPolicy::from_value(
                &json!({ "version": 3, "realms": realms }),
            )
            .unwrap();
            let said = acquisition_verbs::words::policy_said(&policy, facts, expand).join("\n");
            let under = if expand { ", under `expand`" } else { "" };
            told += &format!("== {case}{under}\n{said}\n\n");
        };
    for (case, realms, expands) in &cases {
        for expand in *expands {
            tell(case, realms, Some(&store), *expand);
        }
    }
    tell(
        "the two tabs, the facts unreadable",
        &cases[1].1,
        None,
        false,
    );

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/policy_said.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &told).unwrap();
    }
    assert_eq!(told, std::fs::read_to_string(&path).unwrap_or_default());
}

/// The world of these documents: in pc, Standard with two tabs,
/// Allflame with one, Rehearsal with two characters and one character
/// with no league; in xbox, Standard with one tab. The listings are
/// recorded at `at`.
fn three_leagues(store: &mut FactsWriter, at: i64) {
    let mut listing = |realm: &str, league: &str, tabs: Value| {
        store
            .record(
                &Endpoint::Stashes {
                    realm: realm.into(),
                    league: league.into(),
                },
                &json!({ "league": league }),
                200,
                &json!({ "stashes": tabs }),
                at,
            )
            .unwrap();
    };
    let tab = |id: &str| json!({ "id": id, "name": id, "type": "PremiumStash", "index": 0 });
    listing("pc", "Standard", json!([tab("s1"), tab("s2")]));
    listing("pc", "Allflame", json!([tab("a1")]));
    listing("xbox", "Standard", json!([tab("x1")]));
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({}),
            200,
            &json!({ "characters": [
                { "id": "c1", "name": "R1", "class": "Witch", "level": 1, "league": "Rehearsal" },
                { "id": "c2", "name": "R2", "class": "Witch", "level": 1, "league": "Rehearsal" },
                { "id": "c3", "name": "None", "class": "Witch", "level": 1 },
            ] }),
            at,
        )
        .unwrap();
}

/// A policy naming pc's Standard tabs and Rehearsal's characters alone.
fn two_entries() -> Value {
    json!({ "version": 3, "realms": { "pc": { "leagues": {
        "Standard": { "tabs": "all", "max_age_seconds": 3600 },
        "Rehearsal": { "characters": "all", "max_age_seconds": 3600 } } } } })
}

/// The leagues of a document as (league, tabs, characters, named).
fn held_rows(doc: &Value) -> Vec<(Value, i64, i64, bool)> {
    doc["leagues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["league"].clone(),
                l["tabs"].as_i64().unwrap(),
                l["characters"].as_i64().unwrap(),
                l["named"].as_bool().unwrap(),
            )
        })
        .collect()
}

/// #19: an answer about one league says every other league of its realm
/// the store holds, with its counts and whether the policy names it — a
/// characters-only entry is named, the league-less characters are a row
/// of their own and never named — the league read first; `policy show`
/// says each realm the store holds, a realm the policy does not name
/// among them; with no policy or one this build cannot read, `named` is
/// false and `policy` says which.
#[test]
fn leagues_held_says_each_league_of_the_realm_beside_the_policys_word() {
    use acquisition_verbs::LeaguesHeld;
    use acquisition_verbs::leagues::PolicyRead;
    let s = scratch();
    let account = profiled(&s.mock);
    let mut store = ingest(&account);
    three_leagues(&mut store, 1_000);
    account
        .set_policy(&two_entries(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    let intent = account.intent().unwrap();
    let policy = PolicyRead::read(&intent).unwrap();
    let held = LeaguesHeld::read(&store, &policy, Realm::Pc, Some("Allflame"), false).unwrap();
    let doc = serde_json::to_value(&held).unwrap();
    assert_eq!(
        held_rows(&doc),
        vec![
            (json!("Allflame"), 1, 0, false),
            (json!("Rehearsal"), 0, 2, true),
            (json!("Standard"), 2, 0, true),
            (Value::Null, 0, 1, false),
        ],
        "{doc}"
    );
    assert_eq!(
        (
            &doc["realm"],
            &doc["league"],
            &doc["policy"],
            &doc["policy_revision"],
            &doc["policy_names_realm"],
            &doc["leagues_total"],
            &doc["left_out"]
        ),
        (
            &json!("pc"),
            &json!("Allflame"),
            &json!("set"),
            &json!(1),
            &json!(true),
            &json!(4),
            &json!(0)
        ),
        "{doc}"
    );
    assert!(doc.get("left_out_needs").is_none(), "{doc}");

    let shown = serde_json::to_value(account.policy_shown(false).unwrap()).unwrap();
    let realms = shown["leagues_held"].as_array().unwrap();
    assert_eq!(realms.len(), 2, "{shown}");
    assert_eq!(realms[1]["realm"], "xbox", "{shown}");
    assert_eq!(realms[1]["policy_names_realm"], false, "{shown}");
    assert_eq!(
        held_rows(&realms[1]),
        vec![(json!("Standard"), 1, 0, false)]
    );
    assert!(realms[0].get("league").is_none(), "{shown}");

    let none = LeaguesHeld::read(
        &store,
        &PolicyRead::of(None),
        Realm::Pc,
        Some("Standard"),
        false,
    )
    .unwrap();
    let doc = serde_json::to_value(&none).unwrap();
    assert_eq!(doc["policy"], "none", "{doc}");
    assert_eq!(
        doc["leagues"][0]["league"], "Standard",
        "the read first: {doc}"
    );
    assert!(held_rows(&doc).iter().all(|row| !row.3), "{doc}");

    // the newer build's value, planted as that build would
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{\"version\":99,\"realms\":{}}' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    let unreadable = PolicyRead::read(&account.intent().unwrap()).unwrap();
    let doc = serde_json::to_value(
        LeaguesHeld::read(&store, &unreadable, Realm::Pc, Some("Standard"), false).unwrap(),
    )
    .unwrap();
    assert_eq!(
        (&doc["policy"], &doc["policy_revision"]),
        (&json!("unreadable"), &json!(1))
    );
    assert!(held_rows(&doc).iter().all(|row| !row.3), "{doc}");
}

/// A sync-policy row that is not JSON (C151, a row this build cannot
/// read) is `unreadable` with its revision on every answer that carries
/// the policy's word, through the planner's one reader — the price status
/// and shop render each frontend makes, `tabs`' and `leagues --stored`'s
/// read of the account — and none of them fails on it; `policy show`,
/// whose answer is the row, refuses naming it.
#[test]
fn a_malformed_policy_row_is_unreadable_on_every_answer_that_carries_its_word() {
    use acquisition_verbs::Held;
    use acquisition_verbs::leagues::PolicyRead;
    let s = scratch();
    let account = profiled(&s.mock);
    let mut store = ingest(&account);
    three_leagues(&mut store, 1_000);
    account
        .set_policy(&two_entries(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{nope' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    let intent = account.intent().unwrap();
    let unreadable = (json!("unreadable"), json!(1));
    let word = |doc: &Value| (doc["policy"].clone(), doc["policy_revision"].clone());

    let report = acquisition_plan::pricing::report(&store, &intent, Realm::Pc, "Standard")
        .unwrap()
        .status(false, 2_000);
    let status = Held::read(report, &store, &intent, Realm::Pc, "Standard", false).unwrap();
    assert_eq!(
        word(&serde_json::to_value(&status.leagues_held).unwrap()),
        unreadable
    );

    let rendered = acquisition_plan::pricing::shop_render(
        &store,
        &intent,
        "mock",
        Realm::Pc,
        "Standard",
        &acquisition_plan::pricing::ShopArgs {
            size: acquisition_plan::shop::DEFAULT_PAGE_SIZE,
            template: None,
            now: 2_000,
            expand: false,
        },
    )
    .unwrap();
    assert_eq!(rendered.freshness.policy, "unreadable");
    assert_eq!(rendered.freshness.policy_revision, Some(1));
    let shop = Held::read(rendered, &store, &intent, Realm::Pc, "Standard", false).unwrap();
    assert_eq!(
        word(&serde_json::to_value(&shop.leagues_held).unwrap()),
        unreadable
    );

    let tabs = PolicyRead::of_account(&account);
    assert_eq!(
        (tabs.state, tabs.revision),
        (acquisition_verbs::leagues::PolicyState::Unreadable, Some(1))
    );
    let listed = serde_json::to_value(account.league_list(false).unwrap()).unwrap();
    assert_eq!(word(&listed), unreadable, "{listed}");

    let refused = account.policy_shown(false).unwrap_err().to_string();
    assert!(refused.contains("revision 1"), "{refused}");

    // JSON of a newer version is a row that can be shown, and is not said
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            r#"UPDATE annotations SET value = '{"version":99}' WHERE kind = ?1"#,
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    let shown = serde_json::to_value(account.policy_shown(false).unwrap()).unwrap();
    assert_eq!(shown["policy"]["value"], json!({ "version": 99 }));
    assert_eq!(shown.get("said"), None, "{shown}");
}

/// A facts file this build cannot read (a newer schema's stamp) beside
/// readable intent: `policy show` shows the policy, and says its leagues
/// held are unknown and why, never that the store holds none.
#[test]
fn a_facts_file_this_build_cannot_read_leaves_the_policy_shown_and_its_leagues_unknown() {
    let s = scratch();
    let account = profiled(&s.mock);
    three_leagues(&mut ingest(&account), 1_000);
    account
        .set_policy(&two_entries(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    rusqlite::Connection::open(account_path(&s.mock, USER))
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    let shown = serde_json::to_value(account.policy_shown(false).unwrap()).unwrap();
    assert_eq!(shown["policy"]["revision"], 1, "{shown}");
    assert_eq!(
        shown["said"].as_array().map(Vec::len),
        Some(2),
        "the policy is said with no facts to name by: {shown}"
    );
    assert_eq!(shown["leagues_held"], json!([]), "{shown}");
    let why = shown["leagues_held_unavailable"]
        .as_str()
        .unwrap_or_default();
    assert!(why.contains("99"), "the read's failure, named: {shown}");
}

/// C53 and C149: twelve leagues on disk are ten listed, the one read
/// among them first though it sorts last, two left out with what lists
/// them, the whole counted; `expand` lists all twelve.
#[test]
fn twelve_leagues_held_list_ten_with_the_one_read_first() {
    use acquisition_verbs::LeaguesHeld;
    use acquisition_verbs::leagues::PolicyRead;
    let rows = || {
        (1..=12)
            .map(|n| acquisition_store::LeagueHeld {
                league: Some(format!("L{n:02}")),
                tabs: 1,
                characters: 0,
            })
            .collect::<Vec<_>>()
    };
    let none = PolicyRead::of(None);
    let held = LeaguesHeld::of(rows(), &none, Realm::Pc, Some("L12"), false);
    let doc = serde_json::to_value(&held).unwrap();
    assert_eq!(doc["leagues"].as_array().unwrap().len(), 10, "{doc}");
    assert_eq!(doc["leagues"][0]["league"], "L12", "{doc}");
    assert_eq!(doc["leagues"][1]["league"], "L01", "{doc}");
    assert_eq!(
        (
            &doc["leagues_total"],
            &doc["left_out"],
            &doc["left_out_needs"]
        ),
        (&json!(12), &json!(2), &json!("expand")),
        "{doc}"
    );
    let all = LeaguesHeld::of(rows(), &none, Realm::Pc, Some("L12"), true);
    assert_eq!((all.leagues.len(), all.left_out), (12, 0));
}

/// The stored league list read with no daemon, each league beside
/// whether the policy names it in its realm — pc for an entry naming
/// none — and what the store holds of it; never
/// fetched is a document that says so; a list of twelve is ten and the
/// rest counted, xbox's league on disk beside them; with no policy or an unreadable one `named` is false.
#[test]
fn the_stored_league_list_reads_beside_the_policy_and_the_store() {
    let s = scratch();
    let account = profiled(&s.mock);
    let mut store = ingest(&account);
    assert_eq!(
        serde_json::to_value(account.league_list(false).unwrap()).unwrap(),
        json!({ "fetched_at": null, "fetched_at_age": "never", "policy": "none",
                "policy_revision": null, "leagues_total": 0, "leagues": [], "left_out": 0 })
    );
    three_leagues(&mut store, 1_000);
    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": [
                { "id": "Standard", "realm": "pc", "startAt": "2013-01-23T21:00:00Z" },
                { "id": "Allflame", "realm": "pc" },
                { "id": "Mirage", "realm": "pc", "startAt": "2026-11-02T20:00:00Z" },
                { "id": "Rehearsal" },
            ] }),
            1_000,
        )
        .unwrap();
    let unnamed = serde_json::to_value(account.league_list(false).unwrap()).unwrap();
    assert_eq!(unnamed["policy"], "none", "{unnamed}");
    assert!(
        unnamed["leagues"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["named"] == false),
        "{unnamed}"
    );
    account
        .set_policy(&two_entries(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    let doc = serde_json::to_value(account.league_list(false).unwrap()).unwrap();
    assert_eq!(doc["fetched_at"], 1_000, "{doc}");
    assert_eq!(
        (&doc["policy"], &doc["leagues_total"]),
        (&json!("set"), &json!(5))
    );
    // the newest start first, then those with none in the list's order;
    // each start with its age, `never` where GGG gives none (in the
    // list's order alone, nothing marked the new league)
    let mut leagues = doc["leagues"].clone();
    for league in leagues.as_array_mut().unwrap() {
        let age = league
            .as_object_mut()
            .unwrap()
            .shift_remove("started_at_age")
            .unwrap();
        let said = age.as_str().unwrap();
        match league["started_at"].as_i64() {
            Some(_) => assert!(said.ends_with(" ago"), "{said}"),
            None => assert_eq!(said, "never"),
        }
    }
    assert_eq!(
        leagues,
        json!([
            { "id": "Mirage", "realm": "pc", "started_at": 1_793_649_600, "named": false, "held": { "tabs": 0, "characters": 0 } },
            { "id": "Standard", "realm": "pc", "started_at": 1_358_974_800, "named": true, "held": { "tabs": 2, "characters": 0 } },
            { "id": "Allflame", "realm": "pc", "started_at": null, "named": false, "held": { "tabs": 1, "characters": 0 } },
            { "id": "Rehearsal", "realm": "pc", "started_at": null, "named": true, "held": { "tabs": 0, "characters": 2 } },
            { "id": "Standard", "realm": "xbox", "known_from": "disk", "started_at": null, "named": false, "held": { "tabs": 1, "characters": 0 } },
        ]),
        "{doc}"
    );

    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": (1..=12).map(|n| json!({ "id": format!("L{n:02}"), "realm": "pc" })).collect::<Vec<_>>() }),
            1_100,
        )
        .unwrap();
    let doc = serde_json::to_value(account.league_list(false).unwrap()).unwrap();
    assert_eq!(
        (
            doc["leagues"].as_array().unwrap().len(),
            &doc["leagues_total"],
            &doc["left_out"],
            &doc["left_out_needs"]
        ),
        (11, &json!(13), &json!(2), &json!("expand")),
        "{doc}"
    );
    assert_eq!(account.league_list(true).unwrap().leagues.len(), 13);

    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{\"version\":99,\"realms\":{}}' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    let doc = serde_json::to_value(account.league_list(false).unwrap()).unwrap();
    assert_eq!(doc["policy"], "unreadable", "{doc}");
}

/// A PoE2 character list: one in Standard, a name pc's list holds too,
/// two in Early Access, one with no league.
fn poe2_characters(store: &mut FactsWriter, at: i64) {
    store
        .record(
            &Endpoint::Characters {
                realm: "poe2".into(),
            },
            &json!({ "realm": "poe2" }),
            200,
            &json!({ "characters": [
                { "id": "p1", "name": "P1", "realm": "poe2", "class": "Monk", "level": 1, "league": "Standard" },
                { "id": "p2", "name": "P2", "realm": "poe2", "class": "Monk", "level": 1, "league": "Early Access" },
                { "id": "p3", "name": "P3", "realm": "poe2", "class": "Monk", "level": 1, "league": "Early Access" },
                { "id": "p4", "name": "P4", "realm": "poe2", "class": "Monk", "level": 1 },
            ] }),
            at,
        )
        .unwrap();
}

/// A realm whose league list this build does not fetch has its leagues
/// listed as known from what is on disk, after GGG's list and never
/// crowding it: a PoE2 league a character is in, apart from the pc league
/// of its name, a character with no league naming none, and the fetch of
/// the league list still offered where that alone is missing.
#[test]
fn a_league_known_from_a_character_is_listed_as_that_where_no_list_names_it() {
    let s = scratch();
    let account = profiled(&s.mock);
    let mut store = ingest(&account);
    poe2_characters(&mut store, 1_000);
    account
        .set_policy(
            &json!({ "version": 3, "realms": { "poe2": { "leagues": {
                "Early Access": { "characters": "all", "max_age_seconds": 3600 } } } } }),
            Expect::Create,
            PolicyWrite::Replace,
        )
        .unwrap();
    let on_disk = json!([
        { "id": "Early Access", "realm": "poe2", "known_from": "disk", "started_at": null,
          "started_at_age": "never", "named": true, "held": { "tabs": 0, "characters": 2 } },
        { "id": "Standard", "realm": "poe2", "known_from": "disk", "started_at": null,
          "started_at_age": "never", "named": false, "held": { "tabs": 0, "characters": 1 } },
    ]);
    let shown = account.league_list(false).unwrap();
    let doc = serde_json::to_value(&shown).unwrap();
    assert_eq!(doc["fetched_at"], Value::Null, "{doc}");
    assert_eq!(
        (&doc["leagues_total"], &doc["leagues"]),
        (&json!(2), &on_disk)
    );
    let ways = acquisition_verbs::onward::league_list_shown(&shown, account.selector());
    assert!(
        matches!(&ways[..], [(Way::Submit { kind, .. }, _)] if kind == "leagues"),
        "{ways:?}"
    );

    // twelve on pc's list, Standard among them with nothing on disk and
    // its entry naming no realm, which is pc's and no other realm's
    let ids = (1..=11)
        .map(|n| format!("L{n:02}"))
        .chain(["Standard".into()]);
    let entries: Vec<Value> = ids
        .map(|id| match id.as_str() {
            "Standard" => json!({ "id": id }),
            _ => json!({ "id": id, "realm": "pc" }),
        })
        .collect();
    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": entries }),
            1_100,
        )
        .unwrap();
    let doc = serde_json::to_value(account.league_list(false).unwrap()).unwrap();
    let leagues = doc["leagues"].as_array().unwrap();
    assert_eq!(
        (leagues.len(), &doc["leagues_total"], &doc["left_out"]),
        (12, &json!(14), &json!(2)),
        "{doc}"
    );
    assert_eq!(json!(leagues[10..]), on_disk, "{doc}");
    assert!(
        leagues[..10].iter().all(|l| l.get("known_from").is_none()),
        "{doc}"
    );
    let all = serde_json::to_value(account.league_list(true).unwrap()).unwrap();
    assert_eq!(
        all["leagues"][11],
        json!({ "id": "Standard", "realm": "pc", "started_at": null, "started_at_age": "never",
                "named": false, "held": { "tabs": 0, "characters": 0 } }),
        "the pc league of the same name holds none of poe2's"
    );
}

/// C126 (a league no listing names is a note), on the policy's receipt
/// and on a plan: a league a character of its realm is in draws none and
/// a misspelled one does, read against the realm's own character list,
/// whose fetch is offered; a realm with nothing fetched says that; a pc
/// league that left GGG's list and still holds a character draws none.
#[tokio::test]
async fn a_league_is_noted_only_where_no_listing_of_its_realm_names_it() {
    use acquisition_plan::NotedList;
    let s = scratch();
    let account = profiled(&s.mock);
    let mut store = ingest(&account);
    let covers = |realm: &str, leagues: &[&str]| {
        let leagues: serde_json::Map<String, Value> = leagues
            .iter()
            .map(|l| {
                (
                    l.to_string(),
                    json!({ "characters": "all", "max_age_seconds": 3600 }),
                )
            })
            .collect();
        json!({ "version": 3, "realms": { realm: { "leagues": leagues } } })
    };
    let write = |value: &Value| {
        account
            .set_policy(value, Expect::Current, PolicyWrite::Replace)
            .unwrap()
    };
    let noted = |written: &acquisition_verbs::frontend::PolicyWritten| -> Vec<Value> {
        written
            .league_notes
            .iter()
            .map(|n| {
                let n = serde_json::to_value(n).unwrap();
                json!([n["realm"], n["league"], n["list"], n["list_fetched_at"]])
            })
            .collect()
    };
    let fetches = |written: &acquisition_verbs::frontend::PolicyWritten| -> Vec<Value> {
        acquisition_verbs::onward::policy_written(written)
            .into_iter()
            .filter_map(|(way, _)| match way {
                Way::Submit { kind, params, .. } => Some(json!([kind, params])),
                _ => None,
            })
            .collect()
    };
    // pc's league list is on record throughout and names a Standard
    three_leagues(&mut store, 1_000);
    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": [{ "id": "Standard", "realm": "pc" }, { "id": "Standrad" }] }),
            1_000,
        )
        .unwrap();

    let poe2 = covers("poe2", &["Early Access", "Standard", "Standrad"]);
    let unfetched = write(&poe2);
    assert_eq!(
        noted(&unfetched),
        [
            json!(["poe2", "Early Access", "characters", null]),
            json!(["poe2", "Standard", "characters", null]),
            json!(["poe2", "Standrad", "characters", null]),
        ]
    );
    let fetch = [json!(["characters", { "realm": "poe2" }])];
    assert_eq!(fetches(&unfetched), fetch);

    poe2_characters(&mut store, 1_100);
    let written = write(&poe2);
    assert_eq!(
        noted(&written),
        [json!(["poe2", "Standrad", "characters", 1_100])]
    );
    assert_eq!(fetches(&written), fetch);
    let mut opened = account.open().unwrap();
    for (league, note) in [
        ("Early Access", None),
        ("Standard", None),
        ("Standrad", Some(NotedList::Characters)),
    ] {
        let planned = opened.plan(Realm::Poe2, league, None).await.unwrap();
        assert_eq!(planned.notes.league.map(|n| n.list), note, "{league}");
    }

    let pc = write(&covers("pc", &["Early Access", "Rehearsal", "Standard"]));
    assert_eq!(noted(&pc), [json!(["pc", "Early Access", null, 1_000])]);
    assert_eq!(fetches(&pc), [json!(["leagues", {}])]);
}

/// A policy plan counts the league's non-folder tabs its entry does not
/// cover beside all of them (C37: a folder's id covers its child), from
/// the snapshot it compiled over; a policy naming every tab counts
/// none; a selection plan carries no count.
#[tokio::test]
async fn a_policy_plan_counts_the_leagues_tabs_outside_the_policy() {
    let s = scratch();
    let account = profiled(&s.mock);
    let mut store = ingest(&account);
    let tab = |id: &str| json!({ "id": id, "name": id, "type": "PremiumStash", "index": 0 });
    let folder = |id: &str, child: &str| json!({ "id": id, "name": id, "type": "Folder", "index": 0, "children": [tab(child)] });
    let mut tabs = vec![folder("f1", "c1"), folder("f2", "c2")];
    tabs.extend((1..=8).map(|n| tab(&format!("t{n}"))));
    listing(&mut store, 1_000, Value::Array(tabs));
    let named = |ids: Value| {
        json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
            { "tabs": ids, "max_age_seconds": 3600 } } } } })
    };
    account
        .set_policy(
            &named(json!(["t1", "f1"])),
            Expect::Create,
            PolicyWrite::Replace,
        )
        .unwrap();
    let mut opened = account.open().unwrap();
    let planned = opened.plan(Realm::Pc, "Standard", None).await.unwrap();
    assert_eq!(
        serde_json::to_value(&planned).unwrap()["uncovered_tabs"],
        json!({ "count": 8, "of": 10 })
    );
    assert!(
        serde_json::to_value(&planned.plan)
            .unwrap()
            .get("uncovered_tabs")
            .is_none(),
        "never in the envelope (C38)"
    );
    let selection = acquisition_plan::PlanSelection {
        tabs: Some(acquisition_plan::Selection::All),
        characters: Vec::new(),
        deep: false,
    };
    let chosen = opened
        .plan_selection(Realm::Pc, "Standard", &selection, None)
        .await
        .unwrap();
    assert_eq!(chosen.uncovered_tabs, None);
    account
        .set_policy(
            &named(json!("all")),
            Expect::Exactly(1),
            PolicyWrite::Replace,
        )
        .unwrap();
    let mut opened = account.open().unwrap();
    let planned = opened.plan(Realm::Pc, "Standard", None).await.unwrap();
    assert_eq!(
        planned.uncovered_tabs,
        Some(acquisition_verbs::UncoveredTabs { count: 0, of: 10 })
    );
}

// ---- the one refusal shape (C11, C149) ----------------------------------

/// A surface for the shape's own tests: its words the chain whole, and
/// a way spelled as its debug text, the tool named for every way but the
/// same call again.
struct Plain;

impl acquisition_verbs::refusal::Surface for Plain {
    fn words(&self, e: &anyhow::Error) -> String {
        format!("{e:#}")
    }

    fn request(
        &self,
        way: &acquisition_verbs::refusal::Way,
    ) -> Option<(Value, Option<&'static str>)> {
        let tool = match way {
            Way::Again { .. } | Way::Whole { .. } => None,
            Way::RefreshAll { .. } | Way::Refresh { .. } => Some("refresh_plan"),
            Way::PriceList { .. } => Some("price_list"),
            Way::Characters { .. } => Some("characters"),
            Way::Events { .. } => Some("item_events"),
            Way::Job { .. } => Some("job_status"),
            Way::StoreRestore { .. } => None,
            Way::Jobs => Some("list_jobs"),
            Way::Daemon => Some("daemon_status"),
            Way::Search(_) => Some("search"),
            Way::Describe { .. } => Some("describe"),
            Way::Tabs { .. } => Some("tabs"),
            Way::RefreshPlan { .. } => Some("refresh_plan"),
            Way::RefreshApply { .. } => Some("apply_plan"),
            Way::PriceShow { .. } => Some("price_show"),
            Way::PriceStatus { .. } => Some("price_status"),
            Way::PriceSet { .. } => Some("price_set"),
            Way::PriceClear { .. } => Some("price_clear"),
            Way::PolicySet { .. } => Some("set_sync_policy"),
            Way::PolicyKeep { .. } => None,
            Way::PolicyClear { .. } => Some("policy_clear"),
            Way::Submit { .. } => Some("submit_job"),
            Way::Result { .. } => Some("job_result"),
            Way::Accounts => Some("accounts"),
            Way::PolicyShow { .. } => Some("sync_policy"),
            Way::Currencies => Some("reference_currency"),
            Way::RefusedBodies { .. } => Some("store_refused"),
            Way::SavedSearches { .. } | Way::SavedSearchShow { .. } => Some("saved_searches"),
            Way::SavedSearchRun { .. } => Some("search"),
            Way::SavedSearchSet(_) => Some("saved_search_set"),
            Way::SavedSearchClear { .. } => Some("saved_search_clear"),
        };
        Some((json!(format!("{way:?}")), tool))
    }
}

/// The keys a refusal may hold: `error` and `kind` always; the four the
/// shape adds — `offers`, `readings`, `next`, the kind's own fields (an
/// ambiguous saved search's `searches` and the unnamed place's `places`,
/// each beside `total` and `left_out`, among them) — where they have
/// something to say.
const REFUSAL_KEYS: [&str; 14] = [
    "error", "kind", "offers", "readings", "next", "accounts", "revision", "current", "span",
    "searches", "places", "total", "left_out", "file",
];

/// A not_found's refusal as the planner makes it, over a scope named.
fn missing() -> anyhow::Error {
    use acquisition_plan::place::Places;
    use acquisition_plan::pricing::{Missing, Refused, RefusedKind, read_target};
    anyhow::Error::new(Refused {
        kind: RefusedKind::NotFound(Box::new(Missing {
            target: read_target("tab/xbox/nope").unwrap(),
            account: Selector::typed(USER),
            realm: Some(Realm::Xbox),
            league: Some("Allflame".into()),
            elsewhere: Places::default(),
            own_row: Some(3),
        })),
        message: "tab/xbox/nope is not in the facts".into(),
    })
}

/// Every refusal the layer, the planner, the search and the daemon make
/// is one document from one function: `error` and `kind` from the closed
/// lists, at most the shape's keys, an added key absent and never null,
/// and C11's `revision: null` kept on a conflict over no row ever written.
#[test]
fn every_refusal_is_one_shape_from_one_function() {
    use acquisition_plan::pricing::{Refused, RefusedKind};
    use acquisition_search::error::ErrorKind as SearchKind;
    use acquisition_search::{LanguageError, SearchError};
    use acquisition_verbs::refusal::{Arguments, document, of_search};
    let next = "a person starts one from a terminal: `acq auth check`".to_string();
    let cases: Vec<(anyhow::Error, &str)> = vec![
        (
            Fault::UnknownAccount {
                selector: "GERWARIK#7694".into(),
                known: vec![row("GERWARIC#7694")],
            }
            .into(),
            "unknown_account",
        ),
        (
            Fault::AmbiguousAccount {
                candidates: vec![row(USER), row("Bob#9")],
            }
            .into(),
            "ambiguous_account",
        ),
        (
            Fault::NoDaemon {
                because: None,
                next: next.clone(),
            }
            .into(),
            "no_daemon",
        ),
        (Fault::Unopened(anyhow::anyhow!("disk")).into(), "store"),
        (
            anyhow::Error::new(Refused {
                kind: RefusedKind::Conflict {
                    revision: None,
                    current: None,
                    retry: None,
                    shown: None,
                },
                message: "item/x has no price of its own".into(),
            }),
            "conflict",
        ),
        (
            anyhow::Error::new(Refused {
                kind: RefusedKind::Blind(Box::new(shown("item/x"))),
                message: "item/x holds a value this build cannot read".into(),
            }),
            "refused",
        ),
        (
            anyhow::Error::new(Refused {
                kind: RefusedKind::Currency,
                message: "\"chaoz\" is not a currency word".into(),
            }),
            "refused",
        ),
        (missing(), "not_found"),
        (
            anyhow::Error::new(acquisition_client::client::DaemonError {
                kind: acquisition_protocol::protocol::ErrorKind::UnknownJob,
                message: "no job 7".into(),
            }),
            "unknown_job",
        ),
        (Arguments("not an argument".into()).into(), "arguments"),
        (anyhow::anyhow!("anything else"), "refused"),
        (
            anyhow::Error::new(SearchError::Language(LanguageError {
                kind: SearchKind::BareWord,
                message: "a word with no operator".into(),
                span: Some((0, 4)),
                readings: vec!["rarity=rare".into()],
            })),
            "bare_word",
        ),
    ];
    // the saved search's two words, a conflict over a row and over none,
    // as the verbs make them (C167)
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "twice", "rarity=rare");
    saved_put(&s.mock, "0000000000a1", "twice");
    let mut cases = cases;
    for e in [
        acquisition_verbs::saved::show(&world, "nothing by this name").unwrap_err(),
        acquisition_verbs::saved::show(&world, "twice").unwrap_err(),
        acquisition_verbs::saved::set(
            &world,
            None,
            &rename(&id, Expect::Exactly(9), "x"),
            &mut no_mint,
        )
        .unwrap_err(),
        acquisition_verbs::saved::clear(&world, "0000000000b2", Expect::Exactly(1)).unwrap_err(),
    ] {
        let kind = document(&e, &Plain)["kind"].as_str().unwrap().to_string();
        assert!(
            [
                "saved_search_not_found",
                "ambiguous_saved_search",
                "conflict"
            ]
            .contains(&kind.as_str()),
            "{e:#}"
        );
        cases.push((e, Box::leak(kind.into_boxed_str())));
    }
    // a user file holding an earlier build's account facts (C167)
    let legacy = scratch();
    legacy_user_facts(&legacy.mock);
    cases.push((
        acquisition_verbs::saved::list(&frontend(&legacy.mock), None, false).unwrap_err(),
        "user_file_holds_account",
    ));
    for (e, kind) in cases {
        let doc = document(&e, &Plain);
        let fields = doc.as_object().unwrap();
        assert_eq!(fields["kind"], kind, "{doc}");
        assert!(fields["error"].is_string(), "{doc}");
        counted(&doc);
        for (key, value) in fields {
            assert!(REFUSAL_KEYS.contains(&key.as_str()), "{key} in {doc}");
            assert!(
                !value.is_null() || key == "revision",
                "{key} is null in {doc}"
            );
        }
        for offer in fields
            .get("offers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let keys: Vec<&String> = offer.as_object().unwrap().keys().collect();
            assert!(
                keys == ["request", "says"] || keys == ["request", "says", "tool"],
                "{offer}"
            );
        }
        // a search's refusal by itself is the same document
        if let Some(search) = e.downcast_ref::<SearchError>() {
            assert_eq!(of_search(search, &Plain), doc);
        }
    }
    let conflict = document(
        &anyhow::Error::new(Refused {
            kind: RefusedKind::Conflict {
                revision: None,
                current: None,
                retry: None,
                shown: None,
            },
            message: "item/x has no price of its own".into(),
        }),
        &Plain,
    );
    assert_eq!(
        conflict,
        json!({ "error": "item/x has no price of its own", "kind": "conflict", "revision": null })
    );
}

/// C235 (the unnamed place) and C236 (a request's places): a price read
/// that no place settles, over the facts' places and then a policy's, and
/// a price write refused for the row it met. Each refusal is one entry of
/// the golden `tests/fixtures/place.txt`, one a sentence, its document
/// whole: the one owner of the words. Its list is held to its count
/// ([`counted`]) and to its sentence and its offers ([`the_rows_are_the_list`]),
/// and each offer that names a place is run and answers there ([`answers`]).
///
/// Regenerate with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p
/// acquisition-verbs --test documents c235`, then read the diff.
#[test]
fn c235_a_place_no_request_settles_is_refused_with_its_candidates() {
    let s = scratch();
    let account = profiled(&s.mock);
    let mut told = String::new();
    // `at`: the realm and the league the request named
    type At<'a> = (Option<Realm>, Option<&'a str>);
    let mut tell = |case: &str, named: &[&str], at: At, refused: anyhow::Error| {
        let mut doc = acquisition_verbs::refusal::document(&refused, &Plain);
        counted(&doc);
        // a conflict's row has the clock's times
        doc.as_object_mut().unwrap().shift_remove("current");
        let said = serde_json::to_string_pretty(&doc).unwrap();
        told += &format!("== {case}\n{said}\n\n");
        let sent = Sent::default();
        acquisition_verbs::refusal::document(&refused, &sent);
        let ways = sent.0.into_inner();
        the_rows_are_the_list(case, &refused, &doc, at, &ways);
        for way in ways {
            let answered = answers(&account, named, &way);
            assert!(answered.is_ok(), "{case}: {way:?}: {answered:?}");
        }
    };
    // nothing in `named` is a list; one target, its show; two, the list
    // in the first covered by the second
    let read =
        |named: &[&str], (realm, league): At| priced(&account, named, realm, league).unwrap_err();
    let (pc, xbox, poe2) = (Some(Realm::Pc), Some(Realm::Xbox), Some(Realm::Poe2));
    let (new, bare) = (Some("New"), (None, None));
    tell("nothing held, no policy", &[], bare, read(&[], bare));
    let at = (None, new);
    tell("nothing held, a league named", &[], at, read(&[], at));

    holding(&account, "pc", "Settlers");
    holding(&account, "pc", "Standard");
    holding(&account, "xbox", "Standard");
    // a character in a league, and one the listing gave none in a realm
    // that holds none
    for (realm, listed) in [
        (
            "pc",
            json!({ "id": "c", "name": "C", "league": "Settlers" }),
        ),
        ("sony", json!({ "id": "s", "name": "S" })),
    ] {
        let endpoint = Endpoint::Characters {
            realm: realm.into(),
        };
        let listed = json!({ "characters": [listed] });
        ingest(&account)
            .record(&endpoint, &json!({}), 200, &listed, 10)
            .unwrap();
    }
    for target in ["item/gone", "character/c"] {
        write(&account, target, Some("skip"), Expect::Create).unwrap();
    }
    let two = ["tab/pc/Settlers-1", "tab/pc/Standard-1"];
    let one_gone = ["tab/pc/Settlers-1", "tab/pc/nope"];
    let (both, gone, leagueless) = (["tab/pc/both"], ["item/gone"], ["character/s"]);
    type Case<'a> = (&'a str, &'a [&'a str], At<'a>);
    let cases: &[Case] = &[
        ("three held, nothing named", &[], bare),
        ("a realm named", &[], (pc, None)),
        ("a league named", &[], (None, Some("Standard"))),
        ("a league no realm holds", &[], (None, new)),
        ("a realm that holds nothing", &[], (poe2, None)),
        ("a target held in two", &both, bare),
        ("two targets, no place holding both", &two, bare),
        // the league settles the place, and what it does not hold is missing
        (
            "the same two, a league named",
            &two,
            (None, Some("Settlers")),
        ),
        ("one held in another realm", &["character/c"], (xbox, None)),
        (
            "no league to read it in, another realm",
            &leagueless,
            (xbox, None),
        ),
        // held nowhere, with a row of its own and without
        ("a target no place holds", &gone, bare),
        ("one no place holds, a realm named", &gone, (pc, None)),
        ("one no place holds, a league named", &gone, (None, new)),
        ("one no place holds, named whole", &gone, (pc, new)),
        ("two targets, one held nowhere", &one_gone, bare),
    ];
    for &(case, named, at) in cases {
        tell(case, named, at, read(named, at));
    }
    // its realm is the one it is in, and what it lacks is a league
    let e = read(&leagueless, bare);
    let sony = (Some(Realm::Sony), None);
    tell("no league to read it in", &leagueless, sony, e);
    for n in 0..9 {
        holding(&account, "pc", &format!("League {n}"));
    }
    tell("twelve held", &[], bare, read(&[], bare));

    // the policy names one of them: a read that names none takes it, and
    // a target stands where the facts hold it
    let policy = |realms: Value, expect: Expect| {
        let value = json!({ "version": 3, "realms": realms });
        account
            .set_policy(&value, expect, PolicyWrite::Replace)
            .unwrap();
    };
    let every = json!({ "tabs": "all", "max_age_seconds": 60 });
    let settlers = json!({ "pc": { "leagues": { "Settlers": every } } });
    policy(settlers, Expect::Create);
    for (named, league) in [
        (&[][..], "Settlers"),
        (&["tab/pc/Standard-1"], "Standard"),
        (&["character/c"], "Settlers"),
    ] {
        let at = priced(&account, named, None, None).unwrap();
        assert_eq!(at, (Realm::Pc, league.to_string()), "{named:?}");
    }
    let cases: &[Case] = &[
        (
            "a policy of one, a realm it names nothing in",
            &[],
            (xbox, None),
        ),
        ("a policy of one, a target held in two others", &both, bare),
        ("a policy of one, two targets held apart", &two, bare),
    ];
    for &(case, named, at) in cases {
        tell(case, named, at, read(named, at));
    }
    policy(
        json!({
            "pc": { "leagues": { "Settlers": every, "Unfetched": every } },
            "sony": { "leagues": { "Settlers": every } } }),
        Expect::Current,
    );
    let cases: &[Case] = &[
        ("a policy of three", &[], bare),
        ("a policy of three, a realm named", &[], (pc, None)),
        // the facts hold it, in a place the policy does not name
        (
            "a policy of three, a league it does not name",
            &[],
            (None, Some("Standard")),
        ),
        ("a policy of three, two targets held apart", &two, bare),
    ];
    for &(case, named, at) in cases {
        tell(case, named, at, read(named, at));
    }
    // the character with no league names its realm: the one place there is
    // read, and several are refused with each offered
    let at = priced(&account, &leagueless, None, None).unwrap();
    assert_eq!(at, (Realm::Sony, "Settlers".to_string()));
    let realms = json!({
        "pc": { "leagues": { "Settlers": every } },
        "sony": { "leagues": { "Settlers": every, "Standard": every } } });
    policy(realms, Expect::Current);
    let case = "a policy of three, two where a character has no league";
    tell(case, &leagueless, sony, read(&leagueless, bare));

    // a write resolves no place, so its read-back is the bare show
    let target = "tab/pc/both";
    let refused = |target: &str, price: Option<&str>, expect: Expect| {
        write(&account, target, price, expect).unwrap_err()
    };
    let (price, stale) = (Some("skip"), Expect::Exactly(7));
    write(&account, target, price, Expect::Create).unwrap();
    let over = refused(target, price, Expect::Create);
    tell("a write over a row", &[target], bare, over);
    let over = refused(target, None, Expect::Create);
    tell("a clear over a row", &[target], bare, over);
    let over = refused(target, price, stale);
    tell("a stale write", &[target], bare, over);
    write(&account, target, None, Expect::Exactly(1)).unwrap();
    let over = refused(target, price, stale);
    tell("a stale write over a clear", &[target], bare, over);
    let none = "item/never";
    let over = refused(none, None, stale);
    tell("a clear of no row", &[none], bare, over);

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/place.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &told).unwrap();
    }
    assert_eq!(told, std::fs::read_to_string(&path).unwrap_or_default());
}

/// C235 (the unnamed place) and C236 (a request's places), through the
/// one call a frontend settles a place by ([`Account::place`], and
/// [`Account::realm`] for a job on characters): one list settles every
/// request, the policy's places and the facts' where it names none, and
/// each refusal the call makes is an entry of the golden
/// `tests/fixtures/place_doors.txt`. Its list is held to its count, its
/// sentence and its offers. An offer of the same request in a place is
/// sent and answers there, and a plan it offers compiles; an offer of a
/// place's characters is held to its row here, and is sent as printed by
/// the CLI's and the MCP's `offered.rs`.
///
/// Regenerate as [`c235_a_place_no_request_settles_is_refused_with_its_candidates`].
#[test]
fn c236_every_request_is_settled_by_the_policys_places_first() {
    use acquisition_plan::{PlanSelection, Selection};
    use acquisition_verbs::Asks;
    let s = scratch();
    let account = profiled(&s.mock);
    let mut told = String::new();
    type At<'a> = (Option<Realm>, Option<&'a str>);
    let mut tell = |case: &str, asks: Option<&Asks<'_>>, at: At, refused: anyhow::Error| {
        let doc = acquisition_verbs::refusal::document(&refused, &Plain);
        counted(&doc);
        let said = serde_json::to_string_pretty(&doc).unwrap();
        told += &format!("== {case}\n{said}\n\n");
        let sent = Sent::default();
        acquisition_verbs::refusal::document(&refused, &sent);
        let ways = sent.0.into_inner();
        the_rows_are_the_list(case, &refused, &doc, at, &ways);
        for way in ways {
            match &way {
                Way::Again { realm, league, .. } => {
                    let league = league.as_deref();
                    let at = match asks {
                        Some(asks) => account.place(*realm, league, asks).map(|(r, _)| r),
                        None => account.realm(*realm, None),
                    };
                    assert_eq!(at.ok(), *realm, "{case}: {way:?}");
                }
                Way::RefreshPlan {
                    realm,
                    league,
                    max_requests,
                    ..
                } => {
                    let opened = account.open().unwrap();
                    let plan = opened.compile(*realm, league, 20, *max_requests);
                    assert!(plan.is_ok(), "{case}: {way:?}: {plan:?}");
                }
                Way::PolicySet { .. } | Way::PolicyShow { .. } | Way::Characters { .. } => {}
                way => panic!("{case}: no way on of a place's: {way:?}"),
            }
        }
    };
    let place = |realm: Option<Realm>, league: Option<&str>, asks: &Asks<'_>| {
        account
            .place(realm, league, asks)
            .map(|(realm, league)| format!("{realm} {league}"))
    };
    let selected = |tabs: &[&str], characters: &[&str]| PlanSelection {
        tabs: (!tabs.is_empty())
            .then(|| Selection::Ids(tabs.iter().map(|t| t.to_string()).collect())),
        characters: characters.iter().map(|c| c.to_string()).collect(),
        deep: false,
    };
    let (pc, xbox, poe2) = (Some(Realm::Pc), Some(Realm::Xbox), Some(Realm::Poe2));
    let (new, standard, bare) = (Some("New"), Some("Standard"), (None, None));

    // nothing held and no policy: a read has nothing to offer, but the
    // tabs of a realm with no stash, offered the realm's characters; and
    // a job is offered the realms where a realm is all it lacks
    type Case<'a> = (&'a str, At<'a>, &'a Asks<'a>);
    let nothing: &[Case] = &[
        ("no policy, a plan of it", bare, &Asks::Policy),
        ("nothing, the tabs", bare, &Asks::Tabs),
        ("nothing, the tabs of New", (None, new), &Asks::Tabs),
        ("nothing, the tabs of poe2", (poe2, None), &Asks::Tabs),
        ("nothing, a stash list", bare, &Asks::Stashes),
        ("nothing, one of xbox", (xbox, None), &Asks::Stashes),
        ("nothing, one of New", (None, new), &Asks::Stashes),
    ];
    for &(case, at, asks) in nothing {
        tell(case, Some(asks), at, place(at.0, at.1, asks).unwrap_err());
    }
    let refused = account.realm(None, None).unwrap_err();
    tell("nothing, the characters", None, bare, refused);
    // named whole, no file says otherwise
    let named = place(Some(Realm::Sony), new, &Asks::Stashes);
    assert_eq!(named.unwrap(), "sony New");

    // PoE2 characters alone: a league, and none with stash tabs
    let mage = json!({ "characters": [ { "id": "m", "name": "Mage", "league": "Standard" } ] });
    let listed = Endpoint::Characters {
        realm: "poe2".into(),
    };
    ingest(&account)
        .record(&listed, &json!({}), 200, &mage, 10)
        .unwrap();
    assert_eq!(place(None, None, &Asks::League).unwrap(), "poe2 Standard");
    let cases: &[Case] = &[
        // the facts would settle it, and the compile's refusal is first
        ("no policy, a plan the facts settle", bare, &Asks::Policy),
        ("poe2 held, the tabs", bare, &Asks::Tabs),
        ("poe2 held, a stash list", bare, &Asks::Stashes),
        ("the tabs of poe2", (poe2, None), &Asks::Tabs),
        ("the tabs of poe2 Standard", (poe2, standard), &Asks::Tabs),
    ];
    for &(case, at, asks) in cases {
        tell(case, Some(asks), at, place(at.0, at.1, asks).unwrap_err());
    }

    // no policy: every request is the facts', pc Keepers and poe2 Standard
    holding(&account, "pc", "Keepers");
    // every tab and a PoE2 character: the tabs have no place in PoE2, and
    // no place holds all that is named, so nothing narrows and the one
    // place left answers, the character unknown to it and not fetched
    let all = PlanSelection {
        tabs: Some(Selection::All),
        ..selected(&[], &["m"])
    };
    let every = Asks::Selection(&all);
    assert_eq!(place(None, None, &every).unwrap(), "pc Keepers");
    let opened = account.open().unwrap();
    let plan = opened.compile_selection(Realm::Pc, "Keepers", &all, 20, None);
    let plan = serde_json::to_value(plan.unwrap()).unwrap();
    assert_eq!(plan["unknown_characters"], json!(["m"]), "{plan}");
    let fetches = plan["actions"].as_array().unwrap();
    assert!(
        fetches.iter().all(|a| a["action"] != "fetch_character"),
        "{plan}"
    );
    assert_eq!(place(None, None, &Asks::Stashes).unwrap(), "pc Keepers");
    let refused = place(None, None, &Asks::League).unwrap_err();
    tell(
        "two held, a price status",
        Some(&Asks::League),
        bare,
        refused,
    );
    for (case, name) in [
        ("the characters of two realms", None),
        ("a character held nowhere", Some("Nobody")),
    ] {
        tell(case, None, bare, account.realm(None, name).unwrap_err());
    }

    // a policy names pc Settlers, which the facts hold nothing of: it
    // settles every request but one whose target the facts hold elsewhere
    let covered = json!({ "tabs": "all", "max_age_seconds": 60 });
    let policy = |realms: Value, expect: Expect| {
        let value = json!({ "version": 3, "realms": realms });
        account
            .set_policy(&value, expect, PolicyWrite::Replace)
            .unwrap();
    };
    policy(
        json!({ "pc": { "leagues": { "Settlers": covered } } }),
        Expect::Create,
    );
    let mage = selected(&[], &["m"]);
    let (tab, neither) = (selected(&["Keepers-1"], &[]), selected(&["new"], &[]));
    for (asks, at) in [
        (Asks::League, "pc Settlers"),
        (Asks::Tabs, "pc Settlers"),
        (Asks::Policy, "pc Settlers"),
        (Asks::Stashes, "pc Settlers"),
        (Asks::Stash("new"), "pc Settlers"),
        (Asks::Selection(&neither), "pc Settlers"),
        (every, "pc Settlers"),
        (Asks::Stash("Keepers-1"), "pc Keepers"),
        (Asks::Selection(&tab), "pc Keepers"),
        (Asks::Selection(&mage), "poe2 Standard"),
    ] {
        assert_eq!(place(None, None, &asks).unwrap(), at, "{asks:?}");
    }
    for (name, realm) in [
        (None, Realm::Pc),
        (Some("Nobody"), Realm::Pc),
        (Some("Mage"), Realm::Poe2),
    ] {
        assert_eq!(account.realm(None, name).unwrap(), realm, "{name:?}");
    }
    // a realm it names nothing in is refused, whatever the facts hold there
    let cases: &[Case] = &[
        (
            "a policy of pc, a read of poe2",
            (poe2, None),
            &Asks::League,
        ),
        (
            "a policy of pc, a plan of xbox",
            (xbox, None),
            &Asks::Policy,
        ),
        (
            "a policy of pc, a list of xbox",
            (xbox, None),
            &Asks::Stashes,
        ),
    ];
    for &(case, at, asks) in cases {
        tell(case, Some(asks), at, place(at.0, at.1, asks).unwrap_err());
    }

    // a policy of two realms, one of them PoE2's, which takes no tabs
    let wizards = json!({ "characters": "all", "max_age_seconds": 60 });
    policy(
        json!({
            "pc": { "leagues": { "Settlers": covered } },
            "poe2": { "leagues": { "Standard": wizards } } }),
        Expect::Current,
    );
    assert_eq!(place(None, None, &Asks::Tabs).unwrap(), "pc Settlers");
    let cases: &[Case] = &[
        ("a policy of two realms, a plan", bare, &Asks::Policy),
        ("a plan of a league neither has", (None, new), &Asks::Policy),
    ];
    for &(case, at, asks) in cases {
        tell(case, Some(asks), at, place(at.0, at.1, asks).unwrap_err());
    }
    let refused = account.realm(None, None).unwrap_err();
    tell("the characters of a policy's two", None, bare, refused);
    // the realm named, the compile says what it covers, under the budget
    let opened = account.open().unwrap();
    let three = std::num::NonZeroU64::new(3);
    let refused = opened.compile(Realm::Pc, "New", 20, three).unwrap_err();
    let at = (pc, new);
    tell(
        "a plan of a league pc does not cover",
        None,
        at,
        refused.into(),
    );
    // PoE2's alone, it names no place for tabs, and the facts settle them
    policy(
        json!({ "poe2": { "leagues": { "Standard": wizards } } }),
        Expect::Current,
    );
    assert_eq!(place(None, None, &Asks::Tabs).unwrap(), "pc Keepers");
    assert_eq!(place(None, None, &Asks::League).unwrap(), "poe2 Standard");

    // two leagues of pc and two characters of PoE2: targets no place that
    // fits holds together narrow nothing and are in no refusal
    holding(&account, "pc", "Later");
    let mages = json!({ "characters": [
        { "id": "m", "name": "Mage", "league": "Standard" },
        { "id": "n", "name": "Monk", "league": "Standard" } ] });
    ingest(&account)
        .record(&listed, &json!({}), 200, &mages, 20)
        .unwrap();
    policy(
        json!({ "pc": { "leagues": { "Keepers": covered, "Settlers": covered } } }),
        Expect::Current,
    );
    let every = PlanSelection {
        tabs: Some(Selection::All),
        ..selected(&[], &["m", "n"])
    };
    let mages = selected(&[], &["m", "n"]);
    let apart = selected(&["Keepers-1", "Later-1"], &[]);
    for (case, realm, selection) in [
        ("every tab and two poe2 characters", None, &every),
        ("two poe2 characters in pc", pc, &mages),
        ("a selection held apart", None, &apart),
    ] {
        let asks = Asks::Selection(selection);
        let refused = place(realm, None, &asks).unwrap_err();
        tell(case, Some(&asks), (realm, None), refused);
    }
    // the facts hold it in two places, one of them not the policy's
    let both = Asks::Stash("both");
    let refused = place(None, None, &both).unwrap_err();
    tell("a tab held in two", Some(&both), bare, refused);
    let beside = selected(&["Later-1"], &["m"]);
    let at = place(None, None, &Asks::Selection(&beside));
    assert_eq!(at.map_err(|e| e.to_string()), Ok("pc Later".into()));

    // a policy this build cannot read names nothing, and a plan of it is
    // the compile's to refuse, though the realm named has one place held
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{nope' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    assert_eq!(place(poe2, None, &Asks::League).unwrap(), "poe2 Standard");
    let refused = place(poe2, None, &Asks::Policy).unwrap_err();
    let at = (poe2, None);
    tell(
        "a plan of an unreadable policy",
        Some(&Asks::Policy),
        at,
        refused,
    );

    // PoE2 leagues past the list's bound: the first ten's characters, then
    // the one request that lists every league
    let many: Vec<Value> = (0..11)
        .map(|n| json!({ "id": format!("c{n}"), "name": format!("C{n}"), "league": format!("L{n:02}") }))
        .collect();
    ingest(&account)
        .record(&listed, &json!({}), 200, &json!({ "characters": many }), 30)
        .unwrap();
    let refused = place(poe2, None, &Asks::Tabs).unwrap_err();
    let at = (poe2, None);
    tell(
        "the tabs of poe2, eleven leagues",
        Some(&Asks::Tabs),
        at,
        refused,
    );

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/place_doors.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &told).unwrap();
    }
    assert_eq!(told, std::fs::read_to_string(&path).unwrap_or_default());
}

/// C236, over a refusal the unnamed place's writer wrote (any other
/// passes): the places its sentence says are its rows, in order; each row
/// that fits the realm and the league named has one offer, the same
/// request there, and no other row any; and past the bound the last offer
/// is the one that lists every place.
fn the_rows_are_the_list(
    case: &str,
    refused: &anyhow::Error,
    doc: &Value,
    (realm, league): (Option<Realm>, Option<&str>),
    ways: &[Way],
) {
    use acquisition_plan::place::Listed;
    use acquisition_plan::pricing::{Refused, RefusedKind};
    let error = doc["error"].as_str().unwrap();
    let Some(RefusedKind::Place(needed)) = Refused::find(refused).map(|r| &r.kind) else {
        return;
    };
    // a price's targets held apart are pricing's own to say
    if error.starts_with("no one place holds every target named: ") {
        return;
    }
    let rows = doc["places"].as_array().cloned().unwrap_or_default();
    let past = doc["left_out"].as_u64().is_some_and(|n| n > 0);
    // past the bound, the last offer is the one that lists every place
    let ends = |rest: &[&Way]| {
        let every = matches!(rest[..], [Way::PolicyShow { expand: true, .. }]);
        assert!(
            if past { every } else { rest.is_empty() },
            "{case}: {rest:?}"
        );
    };
    // where GGG serves no stash, each row is offered its characters
    if needed.listed == Listed::Tabless {
        let mut offered: Vec<Value> = Vec::new();
        let mut ways = ways.iter().peekable();
        while let Some(Way::Characters { realm, league, .. }) = ways.peek() {
            offered.push(json!([realm.map(|r| r.as_str()), league]));
            ways.next();
        }
        let row = |row: &Value| json!([row["realm"], row["league"]]);
        let rows: Vec<Value> = rows.iter().map(row).collect();
        assert!(!rows.is_empty(), "{case}: {doc}");
        assert_eq!(offered, rows, "{case}: {doc}");
        ends(&ways.collect::<Vec<_>>());
        return;
    }
    let said = |league: bool| {
        let more = match doc["left_out"].as_u64() {
            Some(n) if n > 0 => format!(", and {n} more"),
            _ => String::new(),
        };
        let word = |row: &Value| match row["league"].as_str().filter(|_| league) {
            Some(league) => format!("{} {league}", row["realm"].as_str().unwrap()),
            None => row["realm"].as_str().unwrap().to_string(),
        };
        rows.iter().map(word).collect::<Vec<_>>().join(", ") + &more
    };
    let (places, realms) = (said(true), said(false));
    // a realm named that no row is in is said, and is no place
    let none_in = realm
        .filter(|r| rows.iter().all(|row| row["realm"] != r.as_str()))
        .map(|r| format!(", none in {r}"))
        .unwrap_or_default();
    let none = "the sync policy names no league for this request and the store holds none: ";
    let lists = match rows.is_empty() {
        true => error.starts_with(none) && !error.contains(" of "),
        false => {
            error.starts_with(&format!("the sync policy names {places}{none_in}: "))
                || error.starts_with(&format!("the store holds {places}{none_in}: "))
                // the league each has is the one named: the realms are said
                || (error.starts_with("no realm ") && error.contains(&format!(" ({realms}): ")))
                || (error.starts_with(none) && error.ends_with(&format!(" of {realms}")))
        }
    };
    assert!(lists, "{case}: {doc}");

    let fits = |row: &&Value| {
        realm.is_none_or(|r| row["realm"] == r.as_str())
            && league.is_none_or(|l| row["league"] == l)
    };
    let mut offered: Vec<Value> = Vec::new();
    let mut ways = ways.iter().peekable();
    while let Some(Way::Again { realm, league, .. }) = ways.peek() {
        offered.push(json!([realm.map(|r| r.as_str()), league]));
        ways.next();
    }
    let fitting: Vec<Value> = rows
        .iter()
        .filter(fits)
        .map(|row| json!([row["realm"], row.get("league")]))
        .collect();
    assert_eq!(offered, fitting, "{case}: {doc}");
    ends(&ways.collect::<Vec<_>>());
}

/// C53: a count stands beside the list it counts, a refusal's `places` or
/// `searches`, and no list without its count.
fn counted(doc: &Value) {
    let count = |key: &str| doc[key].as_u64().map(|n| n as usize);
    let listed = match (doc.get("places"), doc.get("searches")) {
        (Some(list), None) | (None, Some(list)) => Some(list.as_array().unwrap().len()),
        (None, None) => None,
        both => panic!("two lists under one count: {both:?}"),
    };
    let of = count("total").zip(count("left_out"));
    assert_eq!(
        listed,
        of.map(|(total, left_out)| total - left_out),
        "{doc}"
    );
    assert_eq!(
        doc.get("total").is_some(),
        doc.get("left_out").is_some(),
        "{doc}"
    );
}

/// `target` priced by hand, or its row cleared where `price` is none.
fn write(
    account: &Account,
    target: &str,
    price: Option<&str>,
    expect: Expect,
) -> anyhow::Result<()> {
    use acquisition_plan::pricing;
    let mut opened = account.open().unwrap();
    let (via, who) = (Provenance::via("test"), Selector::typed(USER));
    let (store, intent) = (&opened.facts, &mut opened.intent);
    match price {
        Some(kind) => {
            pricing::set(store, intent, target, kind, None, None, expect, &via, &who).map(drop)
        }
        None => pricing::clear(Ok(store), intent, target, expect, &via, &who).map(drop),
    }
}

/// A surface that keeps the ways it is asked to spell.
#[derive(Default)]
struct Sent(std::cell::RefCell<Vec<Way>>);

impl acquisition_verbs::refusal::Surface for Sent {
    fn words(&self, e: &anyhow::Error) -> String {
        format!("{e:#}")
    }

    fn request(&self, way: &Way) -> Option<(Value, Option<&'static str>)> {
        self.0.borrow_mut().push(way.clone());
        Some((json!(null), None))
    }
}

/// C235 over one way on from the price request of `named`: an offer that
/// names a place answers there. One that names none passes unrun: the
/// rule settles it when it is sent.
fn answers(account: &Account, named: &[&str], way: &Way) -> anyhow::Result<()> {
    use acquisition_plan::pricing;
    let opened = account.open().unwrap();
    let read = |named: &[&str], realm: Realm, league: &str| {
        let at = priced(account, named, Some(realm), Some(league))?;
        anyhow::ensure!(at == (realm, league.to_string()), "it read {at:?}");
        Ok(())
    };
    match way {
        Way::Again {
            realm: Some(realm),
            league: Some(league),
            ..
        } => read(named, *realm, league),
        Way::PriceShow {
            target,
            realm: Some(realm),
            league: Some(league),
            ..
        } => read(&[target], *realm, league),
        // it lists the target's own row
        Way::PriceStatus { realm, league, .. } => {
            let state = pricing::report(&opened.facts, &opened.intent, *realm, league)?;
            let mut rows = state.rows.unmatched.iter().map(|row| row.from.to_string());
            anyhow::ensure!(rows.any(|row| named == [row]), "the row is not listed");
            Ok(())
        }
        Way::Tabs { realm, league, .. } => {
            opened.facts.tabs(realm.as_str(), league)?;
            Ok(())
        }
        Way::PriceShow { realm: None, .. }
        | Way::PriceSet { .. }
        | Way::PriceClear { .. }
        | Way::PolicyShow { .. }
        | Way::Search(_) => Ok(()),
        _ => anyhow::bail!("no way on of a place's"),
    }
}

/// A price read over `account`'s files as they stand, by the place it
/// read: the list with nothing in `named`, the show of one target, or the
/// list in one container covered by another.
fn priced(
    account: &Account,
    named: &[&str],
    realm: Option<Realm>,
    league: Option<&str>,
) -> anyhow::Result<(Realm, String)> {
    use acquisition_plan::pricing::{self, Bound, ListArgs};
    let opened = account.open().unwrap();
    let (facts, intent) = (&opened.facts, &opened.intent);
    let who = Selector::typed(USER);
    let header = match named {
        [target] => {
            pricing::show(facts, intent, target, realm, league, Bound::default(), &who)?.header
        }
        _ => {
            let args = ListArgs {
                location: named.first().map(|t| t.to_string()),
                covered_by: named.get(1).map(|t| t.to_string()),
                ..ListArgs::default()
            };
            pricing::list(facts, intent, realm, league, &args, &who)?.header
        }
    };
    Ok((header.realm, header.league))
}

/// One tab `both` and one of its own, held live in `league` of `realm`.
fn holding(account: &Account, realm: &str, league: &str) {
    ingest(account)
        .record(
            &Endpoint::Stashes {
                realm: realm.into(),
                league: league.into(),
            },
            &json!({ "realm": realm, "league": league }),
            200,
            &json!({ "stashes": [
                { "id": format!("{league}-1"), "name": "One", "type": "PremiumStash", "index": 0 },
                { "id": "both", "name": "Two", "type": "PremiumStash", "index": 1 },
            ] }),
            10,
        )
        .unwrap();
}

/// The read-back of a write's refusal, `show` of its target as the
/// account it ran as.
fn shown(target: &str) -> acquisition_plan::pricing::Shown {
    acquisition_plan::pricing::Shown {
        target: acquisition_plan::pricing::read_target(target).unwrap(),
        account: Selector::typed(USER),
    }
}

/// C143, a shared text speaks the request's own words: a pricing
/// refusal's ways on are offers each surface spells, never a command in
/// its words — a conflict's read-back after its retry, a blind write's
/// read-back, a currency word's table — the read-back naming no realm or
/// league, which a write resolves none of.
#[test]
fn a_pricing_refusals_ways_on_are_offers_never_commands_in_its_words() {
    use acquisition_plan::pricing::{Refused, RefusedKind, Retry, read_target};
    use acquisition_verbs::refusal::document;
    let show = Way::PriceShow {
        target: "item/x".into(),
        account: Selector::typed(USER),
        realm: None,
        league: None,
    };
    let offers = |kind: RefusedKind| {
        document(
            &anyhow::Error::new(Refused {
                kind,
                message: String::new(),
            }),
            &Plain,
        )["offers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["request"].clone())
            .collect::<Vec<_>>()
    };
    let read_back = json!(format!("{show:?}"));
    let retried = offers(RefusedKind::Conflict {
        revision: Some(2),
        current: None,
        retry: Some(Box::new(Retry {
            target: read_target("item/x").unwrap(),
            account: Selector::typed(USER),
            value: None,
            if_revision: 2,
        })),
        shown: Some(Box::new(shown("item/x"))),
    });
    let clear = Way::PriceClear {
        target: "item/x".into(),
        account: Selector::typed(USER),
        if_revision: 2,
    };
    assert_eq!(retried, [json!(format!("{clear:?}")), read_back.clone()]);
    assert_eq!(
        offers(RefusedKind::Blind(Box::new(shown("item/x")))),
        [read_back]
    );
    assert_eq!(
        offers(RefusedKind::Currency),
        [json!(format!("{:?}", Way::Currencies))]
    );
}

/// C121 kept: a name no listed account has is `unknown_account` with the
/// accounts known, its words true of a typo and of an account forgotten,
/// and an offer per name: the request refused, sent again as that account,
/// and after them the accounts' list the names come from; several to pick
/// from, the request as each.
#[test]
fn an_account_that_cannot_be_picked_offers_the_request_as_each_name() {
    use acquisition_verbs::refusal::document;
    let doc = document(
        &Fault::UnknownAccount {
            selector: "GERWARIK#7694".into(),
            known: vec![row("GERWARIC#7694"), row("Bob#9")],
        }
        .into(),
        &Plain,
    );
    assert_eq!(
        doc["error"],
        "no account listed here is named `GERWARIK#7694`; the names known: GERWARIC#7694, Bob#9"
    );
    assert_eq!(
        doc["offers"],
        json!([
            { "request": "Again { account: \"GERWARIC#7694\", realm: None, league: None }", "says": "the same request as GERWARIC#7694" },
            { "request": "Again { account: \"Bob#9\", realm: None, league: None }", "says": "the same request as Bob#9" },
            { "request": "Accounts", "says": "the accounts this machine has logged into", "tool": "accounts" },
        ])
    );
    let doc = document(
        &Fault::AmbiguousAccount {
            candidates: vec![row(USER), row("Bob#9")],
        }
        .into(),
        &Plain,
    );
    assert_eq!(doc["offers"].as_array().unwrap().len(), 2, "{doc}");
}

/// C11: a policy write refused for its revision is `conflict`, with the
/// stored row's revision and the row itself as `policy` prints it, and
/// offers the same write, whole as it was asked, over that revision: the
/// offer a price's and a saved search's conflict make, which lands.
#[test]
fn a_policy_write_refused_for_its_revision_is_a_conflict_with_the_row() {
    let s = scratch();
    login(&s.mock, USER, UUID);
    let account = frontend(&s.mock).account(None).unwrap();
    account
        .set_policy(&policy(), Expect::Current, PolicyWrite::Merge)
        .unwrap();
    let fault = account
        .set_policy(&policy(), Expect::Exactly(7), PolicyWrite::Replace)
        .unwrap_err();
    let doc = acquisition_verbs::refusal::document(&fault, &Plain);
    assert_eq!(doc["kind"], "conflict", "{doc}");
    assert_eq!(doc["revision"], 1, "{doc}");
    // the row as it stands, its times in words at the refusal's (C163)
    let mut current = doc["current"].clone();
    for key in ["created_at_age", "updated_at_age"] {
        let words = current.as_object_mut().unwrap().shift_remove(key);
        assert!(words.as_ref().is_some_and(said), "{key}: {doc}");
    }
    assert_eq!(current, json!(account.policy().unwrap().unwrap()), "{doc}");
    assert_eq!(
        doc["error"],
        "the sync policy is at revision 1 (re-read and retry)"
    );
    let offered = fault
        .downcast_ref::<acquisition_verbs::refusal::Pointed>()
        .map(|p| p.ways[0].0.clone());
    let Some(Way::PolicySet {
        value,
        if_revision: 1,
        replace: true,
        ..
    }) = offered
    else {
        panic!("no write offered: {doc}");
    };
    let row = account
        .set_policy(&value, Expect::Exactly(1), PolicyWrite::Replace)
        .unwrap();
    assert_eq!(row.row.revision, 2);
}

/// C232 (a click is a command), C35 and C52 (no blind replace): a league
/// kept is added whole, beside what the policy holds as it stood; one the
/// policy names stands as it is, with no write. A revision that is not
/// the one read is refused and writes nothing, and the refusal's offer is
/// the keep again, which loses no league written since; over a policy
/// this build cannot read, no revision named writes.
#[test]
fn a_league_kept_is_added_over_the_revision_read_and_loses_none() {
    let s = scratch();
    login(&s.mock, USER, UUID);
    let account = frontend(&s.mock).account(None).unwrap();
    let leagues =
        |realm: &str| account.policy().unwrap().unwrap().value["realms"][realm]["leagues"].clone();
    let revision = || account.policy().unwrap().map(|row| row.revision);
    let ways = |refused: &anyhow::Error| -> Vec<Way> {
        let pointed = refused
            .downcast_ref::<acquisition_verbs::refusal::Pointed>()
            .expect("a refusal with its ways");
        pointed.ways.iter().map(|(way, _)| way.clone()).collect()
    };
    // a refused keep's one offer, sent as it is
    let again = |refused: &anyhow::Error| {
        let [
            Way::PolicyKeep {
                realm,
                league,
                if_revision,
                ..
            },
        ] = &ways(refused)[..]
        else {
            panic!("not the keep again: {refused:?}");
        };
        account
            .keep_league(
                *realm,
                league,
                Expect::or(Some(*if_revision), Expect::Current),
            )
            .unwrap()
    };
    let all = json!({ "tabs": "all", "characters": "all", "max_age_seconds": 86400 });
    let narrow = json!({ "tabs": ["x"], "max_age_seconds": 60 });
    let with = |leagues: Value| json!({ "version": 3, "realms": { "pc": { "leagues": leagues } } });

    // none stands: a revision named is refused, and the offer creates it
    let refused = account
        .keep_league(Realm::Pc, "Standard", Expect::Exactly(4))
        .unwrap_err();
    assert_eq!(revision(), None);
    assert!(matches!(again(&refused), Kept::Written(_)));
    assert_eq!(leagues("pc"), json!({ "Standard": all }));

    // a league another writer added after revision 1 was read
    account
        .set_policy(
            &with(json!({ "Standard": all, "Hardcore": narrow })),
            Expect::Exactly(1),
            PolicyWrite::Merge,
        )
        .unwrap();
    for named in [Expect::Create, Expect::Exactly(1), Expect::Exactly(3)] {
        let refused = account.keep_league(Realm::Pc, "Mirage", named).unwrap_err();
        let doc = acquisition_verbs::refusal::document(&refused, &Plain);
        assert_eq!(
            (&doc["kind"], &doc["revision"], &doc["current"]["revision"]),
            (&json!("conflict"), &json!(2), &json!(2)),
            "{doc}"
        );
        assert_eq!(revision(), Some(2), "{doc}");
    }
    let refused = account
        .keep_league(Realm::Pc, "Mirage", Expect::Exactly(1))
        .unwrap_err();
    again(&refused);
    let three = json!({ "Hardcore": narrow, "Mirage": all, "Standard": all });
    assert_eq!((leagues("pc"), revision()), (three.clone(), Some(3)));

    // one named already, narrower than all of it
    let Kept::Stood(stood) = account
        .keep_league(Realm::Pc, "Hardcore", Expect::Exactly(3))
        .unwrap()
    else {
        panic!("a league the policy names was written");
    };
    assert_eq!((stood.stands.revision, revision()), (3, Some(3)));
    assert_eq!(leagues("pc"), three);

    // poe2 has no tabs to keep
    account
        .keep_league(Realm::Poe2, "Standard", Expect::Current)
        .unwrap();
    assert_eq!(
        leagues("poe2"),
        json!({ "Standard": { "characters": "all", "max_age_seconds": 86400 } })
    );
    assert_eq!(leagues("pc"), three);

    // a value of a newer build's, and a text that is no JSON
    let db =
        rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID)).unwrap();
    let show = Way::PolicyShow {
        account: Selector::typed(USER),
        expand: false,
    };
    for (stored, offered) in [
        (r#"{"version":99,"realms":{}}"#, vec![show]),
        ("{", Vec::new()),
    ] {
        db.execute(
            "UPDATE annotations SET value = ?1 WHERE kind = ?2",
            [stored, SYNC_POLICY_KIND],
        )
        .unwrap();
        for named in [Expect::Current, Expect::Exactly(4), Expect::Exactly(1)] {
            let refused = account.keep_league(Realm::Pc, "Mirage", named).unwrap_err();
            assert_eq!(ways(&refused), offered, "{refused}");
            let stands: (String, i64) = db
                .query_row(
                    "SELECT value, revision FROM annotations WHERE kind = ?1",
                    [SYNC_POLICY_KIND],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            assert_eq!(stands, (stored.to_string(), 4), "{refused}");
        }
    }
}

/// The one rule both surfaces repeat a request read whole by: the
/// envelope as read, the nested account alone changed (a route's `count`
/// and `counted_at` kept); a continuation's place, another store's basis,
/// dropped and said; what `search` does not read, no repeat.
#[test]
fn a_request_read_whole_is_repeated_as_another_account_by_one_rule() {
    use acquisition_verbs::refusal::again;
    let route =
        json!({ "request": { "scope": { "account": "Typo", "realm": "pc" } }, "count": 12 });
    let (sent, restarted) = again(&route, USER).unwrap();
    let mut expected = route.clone();
    expected["request"]["scope"]["account"] = json!(USER);
    assert_eq!((sent, restarted), (expected, false));
    let bare = json!({ "query": { "text": "" } });
    let (sent, restarted) = again(&bare, USER).unwrap();
    assert_eq!(
        (sent, restarted),
        (
            json!({ "query": { "text": "" }, "scope": { "account": USER } }),
            false
        )
    );
    assert!(again(&json!([1]), USER).is_none());
}

// ---- the one receipt shape (C78) ----------------------------------------

/// A policy write's receipt carries `prior`, the row the write replaced,
/// read once before the put and checked against the revision the write
/// names as a price write's is. Staged as the race: an agent reads the
/// policy at 2; a second writer lands 3; a write naming 2 is the conflict
/// carrying 3, and one naming 3 reports 3 as its prior — never the row the
/// agent read. A first write's prior is absent whatever stands, so its
/// undo is the clear at the revision it wrote; a later write's `undo`
/// writes the prior back whole over the revision it left, and lands. The
/// `target` is the account and the realms the write replaced; `written`
/// the row now standing, beside the flattened row whose `revision` is the
/// next write's. A prior this build cannot read has no undo. The clear
/// takes the same shape: a stale revision is the conflict offering the
/// same clear at the one that stands; the account cleared compiles as one
/// with no policy; and the clear's undo, a create, puts the policy back.
#[test]
fn a_policy_receipt_carries_its_prior_checked_at_the_revision_it_names_and_its_undo() {
    use acquisition_verbs::receipt;

    let s = scratch();
    let account = profiled(&s.mock);
    let surface = Plain;
    let undo = |written: &acquisition_verbs::frontend::PolicyWritten| {
        let Ok((
            Way::PolicySet {
                account: who,
                value,
                if_revision,
                replace: true,
            },
            _,
        )) = receipt::policy_undo(written)
        else {
            panic!(
                "no undo: {}",
                serde_json::json!(receipt::policy(written, &surface))
            );
        };
        assert_eq!(who.as_str(), USER);
        account
            .set_policy(&value, Expect::Exactly(if_revision), PolicyWrite::Replace)
            .unwrap()
    };

    // A create: no prior, so no undo, and the receipt says why.
    let first = account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Merge)
        .unwrap();
    let doc = serde_json::to_value(receipt::policy(&first, &surface)).unwrap();
    assert_eq!(doc["prior"], Value::Null, "{doc}");
    assert_eq!(doc["revision"], json!(1));
    assert_eq!(doc["written"]["revision"], json!(1));
    assert_eq!(doc["target"], json!({ "account": USER, "realms": ["pc"] }));
    assert_eq!(
        receipt::policy_undo(&first).map(|(way, _)| way),
        Ok(Way::PolicyClear {
            account: Selector::typed(USER),
            if_revision: 1
        })
    );

    // An agent reads 2 ...
    let poe2 = json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard":
        { "characters": "all", "max_age_seconds": 3600 } } } } });
    let read = account
        .set_policy(&poe2, Expect::Exactly(1), PolicyWrite::Merge)
        .unwrap();
    assert_eq!(
        read.prior.as_ref().map(unaged),
        Some(unaged(&first.row)),
        "the merge's prior"
    );
    let doc = serde_json::to_value(receipt::policy(&read, &surface)).unwrap();
    assert_eq!(doc["target"]["realms"], json!(["poe2"]), "{doc}");
    assert!(
        doc.get("undo").is_some() && doc.get("no_undo").is_none(),
        "{doc}"
    );
    // ... a second writer lands 3 ...
    let second = account
        .set_policy(&policy(), Expect::Exactly(2), PolicyWrite::Replace)
        .unwrap();
    assert_eq!(
        second.target.realms,
        [Realm::Pc, Realm::Poe2],
        "a replace's prior realms too"
    );
    // ... and a write naming 2 is the conflict carrying 3.
    let stale = account
        .set_policy(&poe2, Expect::Exactly(2), PolicyWrite::Merge)
        .unwrap_err();
    let refused = acquisition_verbs::refusal::document(&stale, &surface);
    assert_eq!(
        (
            &refused["kind"],
            &refused["revision"],
            &refused["current"]["value"]
        ),
        (&json!("conflict"), &json!(3), &policy()),
        "{refused}"
    );
    // A write naming 3 replaced 3, the second writer's row, never 2.
    let named = account
        .set_policy(&poe2, Expect::Exactly(3), PolicyWrite::Merge)
        .unwrap();
    assert_eq!(named.prior.as_ref().map(unaged), Some(unaged(&second.row)));
    assert_eq!(named.row.revision, 4);
    // Its undo writes the prior back whole over 4, and lands.
    let back = undo(&named);
    assert_eq!((back.row.revision, &back.row.value), (5, &policy()));
    assert_eq!(back.prior.as_ref().map(unaged), Some(unaged(&named.row)));
    // The current form reads its prior too.
    let current = account
        .set_policy(&poe2, Expect::Current, PolicyWrite::Merge)
        .unwrap();
    assert_eq!(current.prior.as_ref().map(unaged), Some(unaged(&back.row)));

    // A prior this build cannot read: replaced only by naming it, and
    // nothing puts it back.
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{\"version\":99,\"realms\":{}}' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    // A conflict over it offers the write whole, never a merge, which would
    // fail as the one refused would.
    for write in [PolicyWrite::Merge, PolicyWrite::Replace] {
        let refused = account
            .set_policy(&poe2, Expect::Exactly(5), write)
            .unwrap_err();
        let ways = refused
            .downcast_ref::<acquisition_verbs::refusal::Pointed>()
            .map(|p| {
                p.ways
                    .iter()
                    .map(|(way, _)| way.clone())
                    .collect::<Vec<_>>()
            });
        let whole = Way::PolicySet {
            account: Selector::typed(USER),
            value: poe2.clone(),
            if_revision: 6,
            replace: true,
        };
        assert_eq!(ways, Some(vec![whole]), "{write:?}: {refused}");
    }
    let over = account
        .set_policy(&policy(), Expect::Exactly(6), PolicyWrite::Replace)
        .unwrap();
    let doc = serde_json::to_value(receipt::policy(&over, &surface)).unwrap();
    assert_eq!(doc.get("undo"), None, "{doc}");
    assert_eq!(
        doc["no_undo"],
        json!("the prior policy cannot be put back: this build cannot read it")
    );

    // A clear naming a revision that moved is the conflict, offering the
    // same clear at the one that stands, which lands.
    let stale = account.clear_policy(Expect::Exactly(6)).unwrap_err();
    let offered = stale
        .downcast_ref::<acquisition_verbs::refusal::Pointed>()
        .map(|p| p.ways.clone());
    let clear_at_7 = Way::PolicyClear {
        account: Selector::typed(USER),
        if_revision: 7,
    };
    assert_eq!(
        offered.as_ref().map(|ways| &ways[0].0),
        Some(&clear_at_7),
        "{stale}"
    );
    let refused = acquisition_verbs::refusal::document(&stale, &surface);
    assert_eq!(
        (&refused["kind"], &refused["revision"]),
        (&json!("conflict"), &json!(7))
    );
    let cleared = account.clear_policy(Expect::Exactly(7)).unwrap();
    let doc = serde_json::to_value(receipt::policy_cleared(&cleared, &surface)).unwrap();
    assert_eq!(
        (&doc["written"], &doc["revision"], &doc["target"]["realms"]),
        (&Value::Null, &json!(8), &json!(["pc"])),
        "{doc}"
    );
    assert_eq!(cleared.prior.as_ref().map(unaged), Some(unaged(&over.row)));
    // The account is as one that never wrote a policy.
    assert!(account.policy().unwrap().is_none());
    let fault = account
        .open()
        .unwrap()
        .compile(Realm::Pc, "Standard", 2_000, None)
        .unwrap_err();
    assert!(matches!(fault, Fault::NoSyncPolicy { .. }), "{fault}");
    // A clear naming no revision now clears nothing and offers no write.
    let none = account.clear_policy(Expect::Current).unwrap_err();
    let doc = acquisition_verbs::refusal::document(&none, &surface);
    assert_eq!(
        (&doc["kind"], doc.get("offers")),
        (&json!("refused"), None),
        "{doc}"
    );
    // Its undo, a create of the policy cleared, puts it back.
    let Ok((
        Way::PolicySet {
            value,
            if_revision: 0,
            replace: true,
            ..
        },
        _,
    )) = receipt::policy_cleared_undo(&cleared)
    else {
        panic!("no undo: {doc}");
    };
    let back = account
        .set_policy(&value, Expect::Create, PolicyWrite::Replace)
        .unwrap();
    assert_eq!((back.row.revision, &back.row.value), (9, &policy()));

    // C151: a stored text that is not JSON is cleared by naming its
    // revision, never blind, and named by its revision with nothing to
    // put back.
    rusqlite::Connection::open(acquisition_store::annotations_path(&s.mock, UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{' WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    assert!(account.clear_policy(Expect::Current).is_err());
    // A stale clear over it is the conflict at its revision, offering the
    // clear that names it.
    let stale = account.clear_policy(Expect::Exactly(8)).unwrap_err();
    let refused = acquisition_verbs::refusal::document(&stale, &surface);
    assert_eq!(
        (
            &refused["kind"],
            &refused["revision"],
            refused.get("current")
        ),
        (&json!("conflict"), &json!(9), None),
        "{refused}"
    );
    let offered = stale
        .downcast_ref::<acquisition_verbs::refusal::Pointed>()
        .map(|p| p.ways[0].0.clone());
    let clear_at_9 = Way::PolicyClear {
        account: Selector::typed(USER),
        if_revision: 9,
    };
    assert_eq!(offered, Some(clear_at_9), "{stale}");
    let cleared = account.clear_policy(Expect::Exactly(9)).unwrap();
    assert_eq!(
        (
            cleared.prior.is_none(),
            cleared.prior_unreadable.as_ref().map(|row| row.revision)
        ),
        (true, Some(9))
    );
    assert!(receipt::policy_cleared_undo(&cleared).is_err());
    assert!(account.policy().unwrap().is_none());
}

/// A row's facts, its words set aside (C163: each receipt's are made at
/// its own answer's time, so two receipts' differ across a second): two
/// answers' rows compare by these.
fn unaged(row: &acquisition_store::AnnotationRow) -> acquisition_store::AnnotationRow {
    acquisition_store::AnnotationRow {
        created_at_age: None,
        updated_at_age: None,
        ..row.clone()
    }
}

/// A receipt reads in the order its document declares, its `undo` or
/// `no_undo` last (C115: an answer leads with what bears on the question) —
/// never a sorted order (the workspace's serde_json keeps an object's keys
/// in order under `preserve_order`).
#[test]
fn a_receipt_keeps_its_documents_key_order_and_its_undo_after_it() {
    let s = scratch();
    let account = profiled(&s.mock);
    let written = account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Merge)
        .unwrap();
    let text =
        serde_json::to_string(&acquisition_verbs::receipt::policy(&written, &Plain)).unwrap();
    let at = |key: &str| {
        text.find(&format!("\"{key}\":"))
            .unwrap_or_else(|| panic!("no {key}: {text}"))
    };
    let order = ["scope", "revision", "target", "written", "prior", "undo"].map(at);
    assert!(order.is_sorted(), "{order:?}: {text}");
    assert!(text.starts_with("{\"scope\":"), "{text}");
}

// ---- every time a document carries has its words (C163) -----------------

/// C163's vocabulary (`acquisition_store::age`): a span (`45s`, `12m`,
/// `5h`, `9d`) read `ago` or `before generated_at`, or `never`.
fn said(words: &Value) -> bool {
    let Some(words) = words.as_str() else {
        return false;
    };
    if words == "never" {
        return true;
    }
    let Some(span) = words
        .strip_suffix(" ago")
        .or_else(|| words.strip_suffix(" before generated_at"))
    else {
        return false;
    };
    let (n, unit) = span.split_at(span.len().saturating_sub(1));
    !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && ["s", "m", "h", "d"].contains(&unit)
}

/// The values at `path` in `doc`, each with the indices its `[]`
/// segments took: `rows[].listed_at` is every row's. A key a value lacks
/// yields nothing there.
fn at<'a>(doc: &'a Value, path: &str) -> Vec<(Vec<usize>, &'a Value)> {
    let mut found = vec![(Vec::new(), doc)];
    for segment in path.split('.') {
        let (key, every) = match segment.strip_suffix("[]") {
            Some(key) => (key, true),
            None => (segment, false),
        };
        found = found
            .into_iter()
            .filter_map(|(taken, v)| v.get(key).map(|v| (taken, v)))
            .flat_map(|(taken, v)| match (every, v.as_array()) {
                (true, Some(each)) => each
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let mut taken = taken.clone();
                        taken.push(i);
                        (taken, v)
                    })
                    .collect(),
                (true, None) => Vec::new(),
                (false, _) => vec![(taken, v)],
            })
            .collect();
    }
    found
}

/// The one value at `path` with its `[]` segments taken as `taken`
/// gives them, in order; a path with fewer takes the first of them.
fn at_taken<'a>(doc: &'a Value, path: &str, taken: &[usize]) -> Option<&'a Value> {
    let mut taken = taken.iter();
    let mut v = doc;
    for segment in path.split('.') {
        match segment.strip_suffix("[]") {
            Some(key) => v = v.get(key)?.get(*taken.next()?)?,
            None => v = v.get(segment)?,
        }
    }
    Some(v)
}

/// Whether a concrete path (`rows.3.listed_at`) is the pattern's
/// (`rows[].listed_at`).
fn matches(pattern: &str, concrete: &str) -> bool {
    let pattern: Vec<&str> = pattern
        .split('.')
        .flat_map(|s| match s.strip_suffix("[]") {
            Some(key) => vec![key, "[]"],
            None => vec![s],
        })
        .collect();
    let concrete: Vec<&str> = concrete.split('.').collect();
    pattern.len() == concrete.len()
        && pattern
            .iter()
            .zip(&concrete)
            .all(|(p, c)| p == c || (*p == "[]" && c.parse::<usize>().is_ok()))
}

/// Whether a key names a time (C163's walk): it ends `_at` or `_seen`,
/// or it is one of the times named otherwise.
fn names_a_time(key: &str) -> bool {
    key.ends_with("_at")
        || key.ends_with("_seen")
        || [
            "first",
            "last",
            "at",
            "last_login",
            "oldest_fetch",
            "newest_fetch",
        ]
        .contains(&key)
}

/// The values the walk does not enter: opaque JSON a document carries
/// verbatim (a job's `params`, a refused body), and a query's tree.
const OPAQUE: [&str; 3] = ["params", "body", "tree"];

/// C163's walk over one document: every time under a name that says so,
/// an integer, with its words beside it under its own name and `_age`,
/// or under the path a wrapper row of `inventory` declares for it; a
/// null time is never failed (its maker's convention says it). Each
/// failure, by its concrete path.
fn bare_times(document: &str, doc: &Value, inventory: &[(&str, &str, &str)]) -> Vec<String> {
    fn walk(v: &Value, path: &str, out: &mut Vec<String>, declared: &dyn Fn(&str) -> Option<bool>) {
        match v {
            Value::Object(o) => {
                for (key, value) in o {
                    let here = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    if OPAQUE.contains(&key.as_str()) {
                        continue;
                    }
                    if names_a_time(key) && value.is_i64() {
                        let beside = o.get(&format!("{key}_age")).is_some_and(said);
                        if !beside && declared(&here) != Some(true) {
                            out.push(here.clone());
                        }
                    }
                    walk(value, &here, out, declared);
                }
            }
            Value::Array(each) => {
                for (i, value) in each.iter().enumerate() {
                    walk(value, &format!("{path}.{i}"), out, declared);
                }
            }
            _ => {}
        }
    }
    // the inventory's wrapper rows: a time whose words stand elsewhere
    // than beside it, at the path the row declares
    let declared = |concrete: &str| -> Option<bool> {
        inventory
            .iter()
            .filter(|(d, time, words)| {
                *d == document && !is_sibling(time, words) && matches(time, concrete)
            })
            .map(|(_, _, words)| {
                let taken: Vec<usize> = concrete
                    .split('.')
                    .filter_map(|s| s.parse::<usize>().ok())
                    .collect();
                at_taken(doc, words, &taken).is_some_and(said)
            })
            .next()
    };
    let mut out = Vec::new();
    walk(doc, "", &mut out, &declared);
    out
}

/// Whether a row's words stand beside its time, under its own name and
/// `_age`, rather than under a declared path.
fn is_sibling(time: &str, words: &str) -> bool {
    words == format!("{time}_age")
}

/// C163 (every time has its words; retired, its rule and reason are this
/// paragraph): every time a document carries has its words beside it. A
/// time a document serializes (seconds since 1970) has its age in words
/// under the time's own name and `_age`, or under a path the document
/// declares for it where the time sits in a value that is identity (C98,
/// the basis) or a bound envelope (C38, the plan's); the words are made
/// at the answer's time, or from a time of the document's own where its
/// text measures so (C53, output levels); a null time says `never` or
/// carries no words, as its maker says. C53 words the ages a text
/// prints, and a reader of a document should not have to work a date by
/// hand from a time no text prints. The inventory (`INVENTORY`, held by
/// `c163_every_time_of_the_inventory_has_its_words`) and the
/// walk (`c163_no_document_carries_a_time_without_its_words`) read the
/// documents this list builds, and only those: a verb's document joins
/// this list, or neither reads whether its times have their words.
///
/// Every document a verb returns, each over a world that populates the
/// times it carries, built through the maker each frontend calls: the
/// facts two hours old, a ring the second fetch removed, a folder over a
/// tab and a tab over a substash, each child's item priced by hand, the
/// policy written twice and naming a league the fetched list lacks, a
/// price set, replaced, cleared and set again, and a row on a target the
/// facts do not hold.
///
/// C165 (a job's record says when; retired, its rule and reason at
/// `crates/acquisition-protocol/tests/wire.rs`): a verb's document that
/// carries a job's times joins this list, or the C163 walk never reads
/// whether each time has its words beside it.
async fn populated() -> Vec<(&'static str, Value)> {
    use acquisition_plan::pricing::{self, Bound, ListArgs, ShopArgs};
    use acquisition_search::answer::Membership;
    use acquisition_search::answer::{Asked, Request};
    use acquisition_search::corpus::Realm as Scope;
    use acquisition_search::{Corpus, answer};
    use acquisition_store::Provenance;
    use acquisition_verbs::events::{EventSummary, Events, summary};
    use acquisition_verbs::{Held, receipt, refusal};
    let s = scratch();
    let account = profiled(&s.mock);
    let now = acquisition_store::now();
    let t = now - 7_200;
    let mut docs: Vec<(&'static str, Value)> = Vec::new();

    // the facts: a listing of two tabs, a folder over a third and a map
    // tab, one tab fetched twice (the second without its ring), the
    // folder's tab and the map tab's substash fetched, a character listed
    // and fetched stating its game (C188, the scope's `store_games`), a
    // body refused
    let mut store = ingest(&account);
    listing(
        &mut store,
        t,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
               { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
               { "id": "f1", "name": "Sale", "type": "Folder", "index": 2,
                 "children": [{ "id": "c1", "name": "Held", "type": "PremiumStash", "index": 3 }] },
               { "id": "m1", "name": "Maps", "type": "MapStash", "index": 4 }]),
    );
    let orb = |id: &str| {
        json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                "frameType": 5, "identified": true, "ilvl": 0, "x": 0, "y": 0, "stackSize": 5 })
    };
    let stash = |id: &str, sub: Option<&str>| Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.into(),
        sub: sub.map(str::to_string),
    };
    for (endpoint, body) in [
        (
            stash("c1", None),
            json!({ "stash": { "id": "c1", "name": "Held", "type": "PremiumStash",
                               "items": [orb("i4")] } }),
        ),
        (
            stash("m1", None),
            json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                               "children": [{ "id": "s1", "name": "1", "type": "MapStash",
                                              "metadata": { "items": 1 } }] } }),
        ),
        (
            stash("m1", Some("s1")),
            json!({ "stash": { "id": "s1", "name": "1", "type": "MapStash",
                               "items": [orb("i3")] } }),
        ),
    ] {
        store
            .record(
                &endpoint,
                &json!({ "league": "Standard" }),
                200,
                &body,
                t + 30,
            )
            .unwrap();
    }
    let ring = |id: &str, x: i64| {
        json!({ "id": id, "name": "", "typeLine": "Iron Ring", "baseType": "Iron Ring",
                "rarity": "Normal", "frameType": 0, "identified": true, "ilvl": 1, "x": x, "y": 0 })
    };
    let fetch = |store: &mut FactsWriter, items: Value, at: i64| {
        store
            .record(
                &Endpoint::Stash {
                    realm: "pc".into(),
                    league: "Standard".into(),
                    id: "t1".into(),
                    sub: None,
                },
                &json!({ "league": "Standard" }),
                200,
                &json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash",
                                    "items": items } }),
                at,
            )
            .map(|_| ())
    };
    fetch(&mut store, json!([ring("i1", 0), ring("i2", 1)]), t + 60).unwrap();
    let before = Corpus::load(
        &store,
        &account.intent().unwrap(),
        Some(&Scope::One("pc".into())),
    )
    .unwrap();
    fetch(&mut store, json!([ring("i1", 0)]), t + 120).unwrap();
    // an item with no id: a body the store refuses and keeps
    let nameless = json!({ "typeLine": "Iron Ring", "baseType": "Iron Ring",
                           "frameType": 0, "identified": true, "ilvl": 1, "x": 2, "y": 0 });
    assert!(fetch(&mut store, json!([nameless]), t + 150).is_err());
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({}),
            200,
            &json!({ "characters": [
                { "id": "c1", "name": "Exile", "class": "Witch", "level": 1, "league": "Standard" }
            ] }),
            t,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Character {
                realm: "pc".into(),
                name: "Exile".into(),
            },
            &json!({ "name": "Exile" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Exile", "class": "Witch", "level": 1,
                                    "league": "Standard", "equipment": [], "inventory": [],
                                    "metadata": { "version": "3.30.0b" } } }),
            t + 180,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": [{ "id": "Standard", "realm": "pc" }] }),
            t,
        )
        .unwrap();

    // the intent: the policy written twice and once refused; a price
    // set, replaced, cleared and set again, once refused; a row on a
    // target the facts do not hold, and one on the tab
    // Mirage, which the fetched list lacks: the receipt's league note
    let two_leagues = json!({ "version": 3, "realms": { "pc": { "leagues": {
        "Standard": { "tabs": "all", "max_age_seconds": 3600 },
        "Mirage": { "tabs": "all", "max_age_seconds": 3600 } } } } });
    account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    let replaced = account
        .set_policy(&two_leagues, Expect::Exactly(1), PolicyWrite::Replace)
        .unwrap();
    docs.push((
        "policy receipt",
        serde_json::to_value(receipt::policy(&replaced, &Plain)).unwrap(),
    ));
    let fault = account
        .set_policy(&policy(), Expect::Exactly(9), PolicyWrite::Replace)
        .unwrap_err();
    docs.push(("policy conflict", refusal::document(&fault, &Plain)));
    docs.push((
        "policy shown",
        serde_json::to_value(account.policy_shown(false).unwrap()).unwrap(),
    ));
    let mut intent = account.intent().unwrap();
    let via = Provenance::via("test");
    let set = |intent: &mut Annotations, target: &str, amount: &str, expect: Expect| {
        pricing::set(
            &store,
            intent,
            target,
            "exact",
            Some(amount),
            Some("chaos"),
            expect,
            &via,
            &Selector::typed(USER),
        )
    };
    set(&mut intent, "item/i1", "5", Expect::Create).unwrap();
    let replaced = set(&mut intent, "item/i1", "6", Expect::Current).unwrap();
    docs.push((
        "price receipt",
        serde_json::to_value(receipt::price_set(
            &replaced,
            &Selector::typed(USER),
            &Plain,
        ))
        .unwrap(),
    ));
    let cleared = pricing::clear(
        Ok(&store),
        &mut intent,
        "item/i1",
        Expect::Current,
        &via,
        &Selector::typed(USER),
    )
    .unwrap();
    docs.push((
        "price clear receipt",
        serde_json::to_value(receipt::price_clear(
            &cleared,
            &Selector::typed(USER),
            &Plain,
        ))
        .unwrap(),
    ));
    set(&mut intent, "item/i1", "7", Expect::Create).unwrap();
    let refused = set(&mut intent, "item/i1", "8", Expect::Exactly(9)).unwrap_err();
    docs.push(("price conflict", refusal::document(&refused, &Plain)));
    set(&mut intent, "item/ghost", "1", Expect::Create).unwrap();
    set(&mut intent, "item/i3", "3", Expect::Create).unwrap();
    set(&mut intent, "item/i4", "4", Expect::Create).unwrap();
    set(&mut intent, "tab/pc/t1", "2", Expect::Create).unwrap();

    // the facts' documents
    let tabs = acquisition_search::tabs::Tabs::of(
        "pc",
        "Standard",
        store.tabs("pc", "Standard").unwrap(),
        &Default::default(),
        None,
        false,
        now,
    );
    let read = acquisition_verbs::leagues::PolicyRead::of_account(&account);
    docs.push((
        "tabs",
        serde_json::to_value(
            Held::with(tabs, &store, &read, Realm::Pc, "Standard", false).unwrap(),
        )
        .unwrap(),
    ));
    docs.push((
        "characters",
        serde_json::to_value(acquisition_verbs::Characters::of(
            Some("pc"),
            None,
            store.characters(Some("pc"), None).unwrap(),
            &Default::default(),
            None,
            false,
            now,
        ))
        .unwrap(),
    ));
    let events = Events::read(&store, now, 24.0, None).unwrap();
    docs.push(("events", serde_json::to_value(&events).unwrap()));
    let rows = summary(&store, &events.rows);
    docs.push((
        "event summary",
        serde_json::to_value(EventSummary::of(&events, rows, false, now)).unwrap(),
    ));
    // a window a week ahead holds none, and says the newest on record
    let later = now + 7 * 86_400;
    let empty = Events::read(&store, later, 24.0, None).unwrap();
    docs.push((
        "event summary, an empty window",
        serde_json::to_value(EventSummary::read(&store, &empty, false, later).unwrap()).unwrap(),
    ));
    docs.push((
        "refused bodies",
        serde_json::to_value(
            acquisition_verbs::RefusedBodies::read(&store, Some(50), now).unwrap(),
        )
        .unwrap(),
    ));
    docs.push((
        "store status",
        serde_json::to_value(store.status().unwrap()).unwrap(),
    ));
    docs.push((
        "accounts",
        serde_json::to_value(frontend(&s.mock).accounts().unwrap().bounded(false)).unwrap(),
    ));
    docs.push((
        "league list",
        serde_json::to_value(account.league_list(false).unwrap()).unwrap(),
    ));

    // the search: an answer cut at one row, so it names its
    // continuation; a route counted on the corpus before the second
    // fetch, read back; the removed ring under membership all; `show`
    let scope = Some(Scope::One("pc".into()));
    let corpus = Corpus::load(&store, &intent, scope.as_ref()).unwrap();
    let request = |text: &str, membership: Option<&str>, limit: usize| -> Request {
        let mut scope = json!({ "realm": "pc" });
        if let Some(m) = membership {
            scope["membership"] = json!(m);
        }
        serde_json::from_value(json!({ "scope": scope, "query": { "text": text },
                                       "view": { "rows": { "limit": limit } } }))
        .unwrap()
    };
    let first = answer(&before, &request("base=\"Iron Ring\"", None, 1)).unwrap();
    let first = serde_json::to_value(&first).unwrap();
    docs.push(("search", first.clone()));
    let route = json!({ "count": first["total"]["matched"], "counted_at": first["basis"],
                        "request": serde_json::to_value(request("base=\"Iron Ring\"", None, 1)).unwrap() });
    let read_back = Asked::read(&route).unwrap().answer(&corpus).unwrap();
    docs.push((
        "search, a route read back",
        serde_json::to_value(&read_back).unwrap(),
    ));
    let all = Corpus::load_of(&store, &intent, scope.as_ref(), Membership::All).unwrap();
    let removed = answer(&all, &request("base=\"Iron Ring\"", Some("all"), 10)).unwrap();
    docs.push(("search, removed", serde_json::to_value(&removed).unwrap()));
    docs.push((
        "show",
        serde_json::to_value(acquisition_search::show(&store, &intent, "i2", false, None).unwrap())
            .unwrap(),
    ));

    // the listing state's views and the shop render
    let status = pricing::report(&store, &intent, Realm::Pc, "Standard")
        .unwrap()
        .status(true, now);
    docs.push((
        "price status",
        serde_json::to_value(
            Held::read(status, &store, &intent, Realm::Pc, "Standard", false).unwrap(),
        )
        .unwrap(),
    ));
    docs.push((
        "price list",
        serde_json::to_value(
            pricing::list(
                &store,
                &intent,
                Some(Realm::Pc),
                Some("Standard"),
                &ListArgs::default(),
                &Selector::typed(USER),
            )
            .unwrap(),
        )
        .unwrap(),
    ));
    for (name, target) in [
        ("price show, an item", "item/i1"),
        ("price show, a tab", "tab/pc/t1"),
        ("price show, a folder", "tab/pc/f1"),
        ("price show, a parent tab", "tab/pc/m1"),
    ] {
        docs.push((
            name,
            serde_json::to_value(
                pricing::show(
                    &store,
                    &intent,
                    target,
                    Some(Realm::Pc),
                    Some("Standard"),
                    Bound::default(),
                    &Selector::typed(USER),
                )
                .unwrap(),
            )
            .unwrap(),
        ));
    }
    let rendered = pricing::shop_render(
        &store,
        &intent,
        "mock",
        Realm::Pc,
        "Standard",
        &ShopArgs {
            size: acquisition_plan::shop::DEFAULT_PAGE_SIZE,
            template: None,
            now,
            expand: true,
        },
    )
    .unwrap();
    docs.push((
        "shop render",
        serde_json::to_value(
            Held::read(rendered, &store, &intent, Realm::Pc, "Standard", false).unwrap(),
        )
        .unwrap(),
    ));

    // the plan, quoted, as `refresh --plan` answers it
    let opened = account.open().unwrap();
    let bare = opened.compile(Realm::Pc, "Standard", now, None).unwrap();
    let work = bare
        .actions
        .iter()
        .map(|a| {
            let (kind, params) = a.job();
            acquisition_protocol::protocol::QuoteJob {
                kind: kind.into(),
                params,
            }
        })
        .collect();
    let plan = bare
        .clone()
        .with_quote(acquisition_protocol::protocol::Quote {
            observed_at: now,
            provider: bare.provider.clone(),
            account: Some(bare.account_uuid.clone()),
            halted: None,
            work,
            scopes: vec![acquisition_protocol::protocol::QuoteScope {
                key: "stash".into(),
                endpoints: vec!["stash".into()],
                requests: bare.logical_requests,
                queued_ahead: 0,
                policy: None,
                rules: Vec::new(),
                observed_seconds_ago: None,
                eta_seconds: None,
                notes: Vec::new(),
            }],
            not_covered: Vec::new(),
        })
        .unwrap();
    docs.push((
        "plan",
        serde_json::to_value(
            acquisition_verbs::refresh::Planned {
                plan,
                ages: Default::default(),
                quote_note: None,
                notes: Default::default(),
                uncovered_tabs: None,
            }
            .aged(now),
        )
        .unwrap(),
    ));

    // a refresh request's plan, its head saying how old its selection is
    let asked = requested(&account, Realm::Pc, "Standard", json!({ "tabs": {} }), None);
    let planned = account.open().unwrap().plan_requested(&asked).await;
    docs.push((
        "plan, a request's",
        serde_json::to_value(planned.unwrap()).unwrap(),
    ));

    // a plan for the league the list lacks, as `refresh --plan` makes it
    // (no daemon runs, so it stands unquoted), its league note beside it
    let lacking = account
        .open()
        .unwrap()
        .plan(Realm::Pc, "Mirage", None)
        .await
        .unwrap();
    docs.push((
        "plan, a league the list lacks",
        serde_json::to_value(&lacking).unwrap(),
    ));

    // the ledger: the open rows, one job on disk, the daemon's report
    let ledger = acquisition_store::jobs::Persisted {
        jobs: vec![persisted_job("waiting")],
        written_at: Some(20),
    };
    docs.push((
        "jobs, the ledger's",
        serde_json::to_value(Jobs::Absent {
            persisted: Some(acquisition_verbs::PersistedJobs::of(
                ledger.clone(),
                false,
                now,
            )),
        })
        .unwrap(),
    ));
    docs.push((
        "job, on disk",
        serde_json::to_value(Job::Absent {
            persisted: persisted_job("done").aged(now),
            next: "n".into(),
        })
        .unwrap(),
    ));
    docs.push((
        "daemon, absent",
        serde_json::to_value(DaemonReport::Absent {
            persisted: Some(PersistedSummary::of(&ledger, now)),
            log: None,
        })
        .unwrap(),
    ));

    // the saved search's documents (C167): the list, a row shown, a
    // replace's receipt, a clear's, and a conflict over a row standing
    {
        use acquisition_verbs::saved;
        let world = frontend(&s.mock);
        let id = saved_create(&world, "rings", "rarity=rare");
        docs.push((
            "saved searches",
            serde_json::to_value(saved::list(&world, None, false).unwrap()).unwrap(),
        ));
        docs.push((
            "saved search",
            serde_json::to_value(saved::show(&world, &id).unwrap()).unwrap(),
        ));
        let replaced = saved::set(
            &world,
            None,
            &rename(&id, Expect::Current, "amulets"),
            &mut no_mint,
        )
        .unwrap();
        docs.push((
            "saved receipt",
            serde_json::to_value(receipt::saved(&replaced, None, &Plain)).unwrap(),
        ));
        let refused = saved::set(
            &world,
            None,
            &rename(&id, Expect::Exactly(1), "x"),
            &mut no_mint,
        )
        .unwrap_err();
        docs.push(("saved conflict", refusal::document(&refused, &Plain)));
        let cleared = saved::clear(&world, &id, Expect::Current).unwrap();
        docs.push((
            "saved clear receipt",
            serde_json::to_value(receipt::saved(&cleared, None, &Plain)).unwrap(),
        ));
    }
    docs
}

/// C163's inventory: every time a document a verb returns carries, as
/// (document, the time's path, its words' path), `[]` every element of
/// an array. A words path that is not the time's own name and `_age` is
/// a wrapper row: the time sits in a value that is identity (C98, the
/// search's basis, carried whole by a continuation and by a route read
/// back) or in a bound envelope (C38, the plan's), or in a header
/// flattened into its document, and the document declares where its
/// words stand. The walk's exemptions are these rows and nothing else.
const INVENTORY: &[(&str, &str, &str)] = &[
    ("tabs", "rows[].listed_at", "rows[].listed_at_age"),
    ("tabs", "rows[].fetched_at", "rows[].fetched_at_age"),
    ("tabs", "rows[].removed_at", "rows[].removed_at_age"),
    ("characters", "rows[].listed_at", "rows[].listed_at_age"),
    ("characters", "rows[].fetched_at", "rows[].fetched_at_age"),
    ("events", "rows[].at", "rows[].at_age"),
    ("event summary", "rows[].first", "rows[].first_age"),
    ("event summary", "rows[].last", "rows[].last_age"),
    (
        "event summary, an empty window",
        "newest_on_record.at",
        "newest_on_record.at_age",
    ),
    (
        "refused bodies",
        "rows[].fetched_at",
        "rows[].fetched_at_age",
    ),
    (
        "store status",
        "league_list_latest.fetched_at",
        "league_list_latest.fetched_at_age",
    ),
    (
        "accounts",
        "accounts[].last_login",
        "accounts[].last_login_age",
    ),
    ("league list", "fetched_at", "fetched_at_age"),
    ("search", "basis.snapshot.at", "snapshot_at_age"),
    (
        "search",
        "view.rows.next.request.basis.snapshot.at",
        "snapshot_at_age",
    ),
    (
        "search",
        "rows[].place.fetched_at",
        "rows[].place.fetched_at_age",
    ),
    ("search", "scope.oldest_fetch", "scope.oldest_fetch_age"),
    ("search", "scope.newest_fetch", "scope.newest_fetch_age"),
    ("search", "scope.list_seen", "scope.list_seen_age"),
    ("search", "total.oldest_fetch", "total.oldest_fetch_age"),
    ("search", "total.newest_fetch", "total.newest_fetch_age"),
    ("search", "total.list_seen", "total.list_seen_age"),
    (
        "search, a route read back",
        "basis.snapshot.at",
        "snapshot_at_age",
    ),
    (
        "search, a route read back",
        "before.counted_at.snapshot.at",
        "before_snapshot_at_age",
    ),
    ("search, removed", "basis.snapshot.at", "snapshot_at_age"),
    (
        "search, removed",
        "rows[].removed_at",
        "rows[].removed_at_age",
    ),
    ("show", "basis.snapshot.at", "snapshot_at_age"),
    ("show", "place.fetched_at", "place.fetched_at_age"),
    ("show", "item.facts.first_seen", "item.facts.first_seen_age"),
    ("show", "item.facts.last_seen", "item.facts.last_seen_age"),
    ("show", "item.facts.removed_at", "item.facts.removed_at_age"),
    (
        "jobs, the ledger's",
        "persisted.written_at",
        "persisted.written_at_age",
    ),
    (
        "jobs, the ledger's",
        "persisted.jobs[].submitted_at",
        "persisted.jobs[].submitted_at_age",
    ),
    (
        "jobs, the ledger's",
        "persisted.jobs[].updated_at",
        "persisted.jobs[].updated_at_age",
    ),
    (
        "job, on disk",
        "persisted.submitted_at",
        "persisted.submitted_at_age",
    ),
    (
        "job, on disk",
        "persisted.updated_at",
        "persisted.updated_at_age",
    ),
    (
        "daemon, absent",
        "persisted.written_at",
        "persisted.written_at_age",
    ),
    ("policy shown", "policy.created_at", "policy.created_at_age"),
    ("policy shown", "policy.updated_at", "policy.updated_at_age"),
    ("policy receipt", "created_at", "created_at_age"),
    ("policy receipt", "updated_at", "updated_at_age"),
    (
        "policy receipt",
        "written.created_at",
        "written.created_at_age",
    ),
    (
        "policy receipt",
        "written.updated_at",
        "written.updated_at_age",
    ),
    ("policy receipt", "prior.created_at", "prior.created_at_age"),
    ("policy receipt", "prior.updated_at", "prior.updated_at_age"),
    (
        "policy conflict",
        "current.created_at",
        "current.created_at_age",
    ),
    (
        "policy conflict",
        "current.updated_at",
        "current.updated_at_age",
    ),
    (
        "price receipt",
        "written.created_at",
        "written.created_at_age",
    ),
    (
        "price receipt",
        "written.updated_at",
        "written.updated_at_age",
    ),
    ("price receipt", "prior.created_at", "prior.created_at_age"),
    ("price receipt", "prior.updated_at", "prior.updated_at_age"),
    (
        "price clear receipt",
        "prior.created_at",
        "prior.created_at_age",
    ),
    (
        "price clear receipt",
        "prior.updated_at",
        "prior.updated_at_age",
    ),
    (
        "price conflict",
        "current.updated_at",
        "current.updated_at_age",
    ),
    ("price status", "taken_at", "taken_at_age"),
    (
        "price status",
        "stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "price status",
        "character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "price status",
        "rows.unmatched[].updated_at",
        "rows.unmatched[].updated_at_age",
    ),
    (
        "price status",
        "facts.oldest_fetch",
        "facts.oldest_fetch_age",
    ),
    (
        "price status",
        "facts.newest_fetch",
        "facts.newest_fetch_age",
    ),
    ("price status", "facts.list_seen", "facts.list_seen_age"),
    ("price list", "taken_at", "taken_at_age"),
    (
        "price list",
        "stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "price list",
        "character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "price list",
        "containers[].basis.at",
        "containers[].basis.at_age",
    ),
    (
        "price list",
        "containers[].manual.updated_at",
        "containers[].manual.updated_at_age",
    ),
    ("price list", "items[].basis.at", "items[].basis.at_age"),
    (
        "price list",
        "items[].manual.updated_at",
        "items[].manual.updated_at_age",
    ),
    ("price show, an item", "taken_at", "taken_at_age"),
    (
        "price show, an item",
        "stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "price show, an item",
        "character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "price show, an item",
        "listing.basis.at",
        "listing.basis.at_age",
    ),
    (
        "price show, an item",
        "listing.manual.updated_at",
        "listing.manual.updated_at_age",
    ),
    (
        "price show, an item",
        "container.basis.at",
        "container.basis.at_age",
    ),
    (
        "price show, an item",
        "container.manual.updated_at",
        "container.manual.updated_at_age",
    ),
    ("price show, a tab", "taken_at", "taken_at_age"),
    (
        "price show, a tab",
        "stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "price show, a tab",
        "character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "price show, a tab",
        "listing.basis.at",
        "listing.basis.at_age",
    ),
    (
        "price show, a tab",
        "listing.manual.updated_at",
        "listing.manual.updated_at_age",
    ),
    (
        "price show, a tab",
        "items_here[].basis.at",
        "items_here[].basis.at_age",
    ),
    (
        "price show, a tab",
        "items_here[].manual.updated_at",
        "items_here[].manual.updated_at_age",
    ),
    ("price show, a folder", "taken_at", "taken_at_age"),
    (
        "price show, a folder",
        "stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "price show, a folder",
        "character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "price show, a folder",
        "listing.basis.at",
        "listing.basis.at_age",
    ),
    (
        "price show, a folder",
        "items_covered_below[].basis.at",
        "items_covered_below[].basis.at_age",
    ),
    (
        "price show, a folder",
        "items_covered_below[].manual.updated_at",
        "items_covered_below[].manual.updated_at_age",
    ),
    ("price show, a parent tab", "taken_at", "taken_at_age"),
    (
        "price show, a parent tab",
        "stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "price show, a parent tab",
        "character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "price show, a parent tab",
        "listing.basis.at",
        "listing.basis.at_age",
    ),
    (
        "price show, a parent tab",
        "items_covered_below[].basis.at",
        "items_covered_below[].basis.at_age",
    ),
    (
        "price show, a parent tab",
        "items_covered_below[].manual.updated_at",
        "items_covered_below[].manual.updated_at_age",
    ),
    (
        "policy receipt",
        "league_notes[].list_fetched_at",
        "league_notes[].list_fetched_at_age",
    ),
    (
        "plan, a league the list lacks",
        "plan.generated_at",
        "generated_at_age",
    ),
    (
        "plan, a league the list lacks",
        "plan.basis.snapshot_taken_at",
        "snapshot_taken_at_age",
    ),
    (
        "plan, a league the list lacks",
        "plan.basis.character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "plan, a league the list lacks",
        "notes.league.list_fetched_at",
        "notes.league.list_fetched_at_age",
    ),
    ("shop render", "rendered_at", "rendered_at_age"),
    ("shop render", "listing.taken_at", "listing.taken_at_age"),
    (
        "shop render",
        "listing.stash_listing.fetched_at",
        "listing.stash_listing_fetched_at_age",
    ),
    (
        "shop render",
        "listing.character_listing.fetched_at",
        "listing.character_listing_fetched_at_age",
    ),
    (
        "shop render",
        "freshness.facts.oldest_fetch",
        "freshness.facts.oldest_fetch_age",
    ),
    (
        "shop render",
        "freshness.facts.newest_fetch",
        "freshness.facts.newest_fetch_age",
    ),
    (
        "shop render",
        "freshness.facts.list_seen",
        "freshness.facts.list_seen_age",
    ),
    ("plan", "plan.generated_at", "generated_at_age"),
    (
        "plan",
        "plan.basis.snapshot_taken_at",
        "snapshot_taken_at_age",
    ),
    (
        "plan",
        "plan.basis.stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "plan",
        "plan.basis.character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    ("plan", "plan.quote.observed_at", "quote_observed_at_age"),
    ("plan, a request's", "plan.generated_at", "generated_at_age"),
    (
        "plan, a request's",
        "plan.basis.snapshot_taken_at",
        "snapshot_taken_at_age",
    ),
    (
        "plan, a request's",
        "plan.basis.stash_listing.fetched_at",
        "stash_listing_fetched_at_age",
    ),
    (
        "plan, a request's",
        "plan.basis.character_listing.fetched_at",
        "character_listing_fetched_at_age",
    ),
    (
        "plan, a request's",
        "plan.head.oldest_fetch",
        "head_oldest_fetch_age",
    ),
    (
        "plan, a request's",
        "plan.head.newest_fetch",
        "head_newest_fetch_age",
    ),
    (
        "saved searches",
        "searches[].created_at",
        "searches[].created_at_age",
    ),
    (
        "saved searches",
        "searches[].updated_at",
        "searches[].updated_at_age",
    ),
    ("saved search", "created_at", "created_at_age"),
    ("saved search", "updated_at", "updated_at_age"),
    (
        "saved receipt",
        "written.created_at",
        "written.created_at_age",
    ),
    (
        "saved receipt",
        "written.updated_at",
        "written.updated_at_age",
    ),
    ("saved receipt", "prior.created_at", "prior.created_at_age"),
    ("saved receipt", "prior.updated_at", "prior.updated_at_age"),
    (
        "saved conflict",
        "current.created_at",
        "current.created_at_age",
    ),
    (
        "saved conflict",
        "current.updated_at",
        "current.updated_at_age",
    ),
    (
        "saved clear receipt",
        "prior.created_at",
        "prior.created_at_age",
    ),
    (
        "saved clear receipt",
        "prior.updated_at",
        "prior.updated_at_age",
    ),
];

/// The rows no verb's document populates: a tab `tabs` lists is live, so
/// its `removed_at` is null on every row it carries; the words stand
/// where it is not.
const NULL_ON_EVERY_ROW: [(&str, &str); 1] = [("tabs", "rows[].removed_at")];

/// C163, the inventory: over a world that populates them, every time of
/// the inventory has its words at its words' path, in the vocabulary,
/// and a null time says `never` or carries none, as its maker says; every
/// row names a time its document carries, and every document is one of
/// the world's.
#[tokio::test]
async fn c163_every_time_of_the_inventory_has_its_words() {
    let docs = populated().await;
    let mut bare = Vec::new();
    for (document, time, words) in INVENTORY {
        let Some((_, doc)) = docs.iter().find(|(name, _)| name == document) else {
            bare.push(format!("{document}: no such document in the world"));
            continue;
        };
        // a path the inventory names is found whether or not its value is
        // null; the null-only exemption applies to the values found
        let found = at(doc, time);
        if found.is_empty() {
            bare.push(format!("{document}: no {time} in the document"));
            continue;
        }
        if !found.iter().any(|(_, v)| !v.is_null())
            && !NULL_ON_EVERY_ROW.contains(&(document, time))
        {
            bare.push(format!(
                "{document}: {time} is null on every row the world gives it"
            ));
            continue;
        }
        for (taken, value) in found {
            let said_here = at_taken(doc, words, &taken);
            let holds = match value {
                Value::Null => said_here.is_none_or(|w| w == "never"),
                _ => said_here.is_some_and(said),
            };
            if !holds {
                bare.push(format!(
                    "{document}: {time} {value} → {words} {}",
                    said_here.map_or("absent".into(), Value::to_string)
                ));
            }
        }
    }
    assert!(bare.is_empty(), "{} bare:\n{}", bare.len(), bare.join("\n"));
}

/// C163, the walk (a supplement to the inventory): no document a verb
/// returns carries a time, under a name that says so, without its words
/// beside it or at the path the inventory declares; and the walk fails
/// on a bare time under a name the inventory does not hold.
#[tokio::test]
async fn c163_no_document_carries_a_time_without_its_words() {
    let mut bare = Vec::new();
    for (document, doc) in populated().await {
        bare.extend(
            bare_times(document, &doc, INVENTORY)
                .into_iter()
                .map(|path| format!("{document}: {path}")),
        );
    }
    assert!(bare.is_empty(), "{} bare:\n{}", bare.len(), bare.join("\n"));

    /// A document of this test's own, with a time no maker words.
    #[derive(serde::Serialize)]
    struct Stamped {
        name: &'static str,
        stamped_at: i64,
        stamped_at_age: Option<String>,
        nested: Vec<Value>,
    }
    let stamped = serde_json::to_value(Stamped {
        name: "x",
        stamped_at: 1_000,
        stamped_at_age: None,
        nested: vec![json!({ "seen_at": 5, "last": null })],
    })
    .unwrap();
    assert_eq!(
        bare_times("stamped", &stamped, INVENTORY),
        ["stamped_at", "nested.0.seen_at"],
        "the walk fails on a bare time and never on a null one"
    );
}

// ---- the saved search (C167) --------------------------------------------

use acquisition_store::{SAVED_SEARCH_SCOPE, SavedQuery, SavedSearch, User, user_path};
use acquisition_verbs::refusal::{Pointed, document};
use acquisition_verbs::saved::{self, SavedRow, Set};

/// The mint of a write that names its id: never called.
fn no_mint() -> Result<String, String> {
    panic!("a write that names its id minted one")
}

/// A mint handing out `ids` in order, counting its calls in `calls`.
fn minting<'a>(
    ids: &'a [&'a str],
    calls: &'a std::cell::Cell<usize>,
) -> impl FnMut() -> Result<String, String> + 'a {
    move || {
        let at = calls.get();
        calls.set(at + 1);
        Ok(ids[at].to_string())
    }
}

/// A saved search created through the verbs over pc, its id.
fn saved_create(world: &Frontend, name: &str, text: &str) -> String {
    saved::set(
        world,
        None,
        &Set {
            id: None,
            expect: Expect::Create,
            name: Some(name.into()),
            query: Some(SavedQuery::Text(text.into())),
            realm: Some("pc".into()),
            membership: None,
        },
        &mut saved::mint,
    )
    .unwrap()
    .target
    .id
}

/// A saved search's value as the store door takes it.
fn saved_value(name: &str, text: &str) -> Value {
    json!({ "version": 2, "name": name, "query": { "text": text },
            "scope": { "realm": "pc", "membership": "live" } })
}

/// A saved search of `name` written through the store's door at `id`,
/// as another writer would: no verb, no check of names.
fn saved_put(dir: &Path, id: &str, name: &str) {
    User::open_for(dir)
        .unwrap()
        .put::<SavedSearch>(
            SAVED_SEARCH_SCOPE,
            id,
            &saved_value(name, "rarity=rare"),
            None,
            &acquisition_store::Provenance::via("test"),
        )
        .unwrap();
}

/// A write of `id`'s name alone under `expect`: a rename.
fn rename(id: &str, expect: Expect, name: &str) -> Set {
    Set {
        id: Some(id.into()),
        expect,
        name: Some(name.into()),
        query: None,
        realm: None,
        membership: None,
    }
}

/// The ways a verbs' refusal offers, as the verbs made them.
fn ways(e: &anyhow::Error) -> Vec<Way> {
    e.downcast_ref::<Pointed>()
        .unwrap_or_else(|| panic!("not a pointed refusal: {e:#}"))
        .ways
        .iter()
        .map(|(way, _)| way.clone())
        .collect()
}

/// A saved search's way sent back through the verbs, as a surface sends
/// it: its answer as JSON.
fn dispatch(world: &Frontend, way: &Way) -> anyhow::Result<Value> {
    Ok(match way {
        Way::SavedSearches { expand } => serde_json::to_value(saved::list(world, None, *expand)?)?,
        Way::SavedSearchShow { id } => serde_json::to_value(saved::show(world, id)?)?,
        Way::SavedSearchRun { id, account } => {
            serde_json::to_value(saved::request_of(world, id, account.as_deref())?)?
        }
        Way::SavedSearchSet(set) => {
            serde_json::to_value(saved::set(world, None, set, &mut saved::mint)?)?
        }
        Way::SavedSearchClear { id, if_revision } => {
            serde_json::to_value(saved::clear(world, id, Expect::Exactly(*if_revision))?)?
        }
        other => panic!("not a saved search's way: {other:?}"),
    })
}

/// A readable row's facts, as a test reads them.
fn read_row(row: &SavedRow) -> &saved::ReadRow {
    match row {
        SavedRow::Read(row) => row,
        SavedRow::Unreadable(row) => panic!("unreadable: {row:?}"),
    }
}

/// C167, the one write shape: a create (a name and a text, the name
/// trimmed, live by default), a replace at exactly the revision named, a
/// replace at the revision read, and a rename that keeps the text and
/// the scope, each receipt with its prior and its undo; the rename's
/// undo, sent back through the verbs, lands. Every other pairing of an
/// id and an expectation, and a name or id that cannot be one, is
/// refused as `arguments` before anything is written.
#[test]
fn c167_set_creates_replaces_and_renames_in_one_write_shape() {
    let s = scratch();
    let world = frontend(&s.mock);
    let created = saved::set(
        &world,
        None,
        &Set {
            id: None,
            expect: Expect::Create,
            name: Some(" rings ".into()),
            query: Some(SavedQuery::Text("rarity=rare".into())),
            realm: Some("pc".into()),
            membership: None,
        },
        &mut saved::mint,
    )
    .unwrap();
    let id = created.target.id.clone();
    assert!(saved::is_id(&id), "{id}");
    let row = read_row(created.written.as_ref().unwrap());
    assert_eq!(
        (
            row.name.as_str(),
            row.scope.realm.as_str(),
            row.scope.membership.as_str(),
            row.revision
        ),
        ("rings", "pc", "live", 1)
    );
    assert!(created.prior.is_none());
    assert_eq!(
        created.undo().unwrap().0,
        Way::SavedSearchClear {
            id: id.clone(),
            if_revision: 1
        }
    );

    let mut text = rename(&id, Expect::Exactly(1), "rings");
    text.name = None;
    text.query = Some(SavedQuery::Text("rarity=unique".into()));
    let edited = saved::set(&world, None, &text, &mut no_mint).unwrap();
    assert_eq!(edited.revision, 2);
    assert_eq!(
        read_row(edited.prior.as_ref().unwrap()).text.as_deref(),
        Some("rarity=rare")
    );
    assert_eq!(
        read_row(edited.written.as_ref().unwrap()).text.as_deref(),
        Some("rarity=unique")
    );
    assert_eq!(
        edited.undo().unwrap().0,
        Way::SavedSearchSet(Box::new(Set {
            id: Some(id.clone()),
            expect: Expect::Exactly(2),
            name: Some("rings".into()),
            query: Some(SavedQuery::Text("rarity=rare".into())),
            realm: Some("pc".into()),
            membership: Some("live".into()),
        }))
    );

    let mut scope = rename(&id, Expect::Current, "rings");
    scope.name = None;
    scope.membership = Some("all".into());
    let current = saved::set(&world, None, &scope, &mut no_mint).unwrap();
    assert_eq!(
        (current.revision, current.prior.as_ref().unwrap().revision()),
        (3, 2)
    );

    let renamed = saved::set(
        &world,
        None,
        &rename(&id, Expect::Current, "unique rings"),
        &mut no_mint,
    )
    .unwrap();
    let row = read_row(renamed.written.as_ref().unwrap());
    assert_eq!(
        (
            row.name.as_str(),
            row.text.as_deref().unwrap_or_default(),
            row.scope.realm.as_str(),
            row.scope.membership.as_str()
        ),
        ("unique rings", "rarity=unique", "pc", "all"),
        "a rename keeps the text and the scope"
    );
    assert_eq!(row.id, id, "the id is the identity across a rename");
    let undone = dispatch(&world, &renamed.undo().unwrap().0).unwrap();
    assert_eq!(
        (&undone["written"]["name"], &undone["revision"]),
        (&json!("rings"), &json!(5))
    );

    let refused = |set: Set| {
        let e = saved::set(&world, None, &set, &mut no_mint).unwrap_err();
        assert_eq!(document(&e, &Plain)["kind"], "arguments", "{set:?}: {e:#}");
    };
    let none = Set {
        id: None,
        expect: Expect::Create,
        name: None,
        query: None,
        realm: None,
        membership: None,
    };
    refused(Set {
        expect: Expect::Exactly(1),
        name: Some("x".into()),
        ..none.clone()
    });
    refused(Set {
        expect: Expect::Current,
        name: Some("x".into()),
        ..none.clone()
    });
    refused(Set {
        name: Some("x".into()),
        ..none.clone()
    });
    refused(rename(&id, Expect::Create, "partial"));
    refused(Set {
        id: Some(id.clone()),
        expect: Expect::Current,
        ..none.clone()
    });
    refused(rename("not-an-id", Expect::Current, "x"));
    refused(rename(&id, Expect::Current, "two\nlines"));
    refused(rename(&id, Expect::Current, &"n".repeat(65)));
    assert_eq!(
        saved::list(&world, None, false).unwrap().revision,
        5,
        "nothing landed"
    );
}

/// C167, C35: a row read at 4, another writer landing 5 through the
/// store's door, a write naming 4 refused as `conflict` with the
/// revision and the row that stand (C11), and the write it offers again
/// — naming 5 — merging over 5: the fields it does not name are 5's, and
/// its receipt's prior is 5, never 4 (as `set_policy` reads its row).
#[test]
fn c167_a_write_naming_a_moved_revision_conflicts_and_one_naming_the_new_merges_over_it() {
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "rings", "rarity=rare");
    for name in ["a", "b", "c"] {
        saved::set(
            &world,
            None,
            &rename(&id, Expect::Current, name),
            &mut no_mint,
        )
        .unwrap();
    }
    let read = saved::show(&world, &id).unwrap();
    assert_eq!(read.revision(), 4);
    User::open_for(&s.mock)
        .unwrap()
        .put::<SavedSearch>(
            SAVED_SEARCH_SCOPE,
            &id,
            &saved_value("theirs", "rarity=magic"),
            Some(4),
            &acquisition_store::Provenance::via("other"),
        )
        .unwrap();
    let e = saved::set(
        &world,
        None,
        &rename(&id, Expect::Exactly(4), "mine"),
        &mut no_mint,
    )
    .unwrap_err();
    let doc = document(&e, &Plain);
    assert_eq!(
        (
            &doc["kind"],
            &doc["revision"],
            &doc["current"]["revision"],
            &doc["current"]["name"]
        ),
        (&json!("conflict"), &json!(5), &json!(5), &json!("theirs")),
        "{doc}"
    );
    let [again] = ways(&e).try_into().unwrap();
    assert_eq!(
        again,
        Way::SavedSearchSet(Box::new(rename(&id, Expect::Exactly(5), "mine")))
    );
    let merged = dispatch(&world, &again).unwrap();
    assert_eq!(
        (
            &merged["written"]["name"],
            &merged["written"]["text"],
            &merged["written"]["written_via"],
            &merged["prior"]["revision"],
            &merged["prior"]["name"],
            &merged["revision"],
        ),
        (
            &json!("mine"),
            &json!("rarity=magic"),
            &json!("test"),
            &json!(5),
            &json!("theirs"),
            &json!(6)
        ),
        "{merged}"
    );
}

/// C113, C167: a stale write naming a trade URL of another realm than the
/// row's is offered again over the revision that stands, since it would
/// land: the URL's realm is the row's from there.
#[test]
fn c167_a_stale_write_of_another_realms_url_is_offered_again_and_lands_there() {
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "rings", "rarity=rare");
    let renamed = rename(&id, Expect::Current, "a");
    saved::set(&world, None, &renamed, &mut no_mint).unwrap();
    let stale = Set {
        query: Some(SavedQuery::Trade(json!(trade_url("xbox")))),
        name: None,
        ..rename(&id, Expect::Exactly(1), "")
    };
    let e = saved::set(&world, None, &stale, &mut no_mint).unwrap_err();
    assert_eq!(document(&e, &Plain)["kind"], "conflict", "{e:#}");
    let [again] = ways(&e).try_into().unwrap();
    assert_eq!(
        again,
        Way::SavedSearchSet(Box::new(Set {
            expect: Expect::Exactly(2),
            ..stale
        }))
    );
    let landed = dispatch(&world, &again).unwrap();
    assert_eq!(landed["written"]["scope"]["realm"], "xbox", "{landed}");
}

/// C104, C167: the text is stored as the language prints it, and a text
/// the language refuses is the language's refusal before any file is
/// opened: a world with no user file still has none, and one with a file
/// keeps its revision.
#[test]
fn c167_the_text_is_stored_canonical_and_a_refused_text_touches_no_file() {
    let s = scratch();
    let world = frontend(&s.mock);
    let typed = "rarity=rare   class:rings";
    let canonical = acquisition_search::answer::QueryInput {
        text: Some(typed.into()),
        tree: None,
        trade: None,
    }
    .read(None)
    .unwrap()
    .query
    .text();
    assert_ne!(
        canonical, typed,
        "the case must differ from its canonical form"
    );
    let create = |text: &str| Set {
        id: None,
        expect: Expect::Create,
        name: Some("rings".into()),
        query: Some(SavedQuery::Text(text.into())),
        realm: Some("pc".into()),
        membership: None,
    };
    let e = saved::set(&world, None, &create("rarity=="), &mut no_mint).unwrap_err();
    let kind = document(&e, &Plain)["kind"].clone();
    assert!(
        kind != "arguments" && kind != "refused",
        "the language's own word: {kind}"
    );
    assert!(
        !user_path(&s.mock).exists(),
        "a refused text opened the file"
    );
    let written = saved::set(&world, None, &create(typed), &mut saved::mint).unwrap();
    assert_eq!(
        read_row(written.written.as_ref().unwrap()).text.as_deref(),
        Some(canonical.as_str())
    );
    assert!(saved::set(&world, None, &create("rarity=="), &mut no_mint).is_err());
    assert_eq!(saved::list(&world, None, false).unwrap().revision, 1);
}

/// C96: a create names its realm, `all` among them, or takes the one the
/// account's store holds, as a search resolves one: over a store of no
/// realm, and with no account at all, `all`; over a store of several it
/// is refused as the search refuses it, each realm offered as the same
/// create there, and an offer sent back lands.
#[test]
fn c167_a_creates_realm_is_named_or_resolved_as_a_search_resolves_one() {
    let create = |realm: Option<&str>| Set {
        id: None,
        expect: Expect::Create,
        name: Some("rings".into()),
        query: Some(SavedQuery::Text("rarity=rare".into())),
        realm: realm.map(str::to_string),
        membership: None,
    };
    let realm_of = |written: &saved::SavedWritten| {
        read_row(written.written.as_ref().unwrap())
            .scope
            .realm
            .clone()
    };
    let s = scratch();
    let world = frontend(&s.mock);
    let named = saved::set(&world, None, &create(Some("all")), &mut saved::mint).unwrap();
    assert_eq!(realm_of(&named), "all");
    let nobody = saved::set(&world, None, &create(None), &mut saved::mint).unwrap();
    assert_eq!(realm_of(&nobody), "all", "no account is known");
    profiled(&s.mock);
    let empty = saved::set(&world, Some(USER), &create(None), &mut saved::mint).unwrap();
    assert_eq!(realm_of(&empty), "all", "a store of no realm");
    let mut store = FactsWriter::open(&account_path(&s.mock, USER)).unwrap();
    three_leagues(&mut store, 1_000);
    let e = saved::set(&world, Some(USER), &create(None), &mut no_mint).unwrap_err();
    assert_eq!(document(&e, &Plain)["kind"], "realm_needed");
    let offered = ways(&e);
    let realms: Vec<String> = offered
        .iter()
        .map(|way| match way {
            Way::SavedSearchSet(set) => set.realm.clone().unwrap(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(realms, ["pc", "xbox", "all"]);
    let landed = dispatch(&world, &offered[1]).unwrap();
    assert_eq!(landed["written"]["scope"]["realm"], "xbox");
}

/// C167: a saved search is the world's, so a create naming no realm and
/// no account among several known accounts settles its realm over every
/// account's: none held is `all`, one held lands, several are
/// `realm_needed` with each realm and `all` as the same create, naming
/// no account; an account named narrows to its own realms, and a name
/// matching two accounts is `ambiguous_account`, as everywhere.
#[test]
fn c167_a_create_among_several_accounts_settles_its_realm_over_the_world() {
    let create = Set {
        id: None,
        expect: Expect::Create,
        name: Some("rings".into()),
        query: Some(SavedQuery::Text("rarity=rare".into())),
        realm: None,
        membership: None,
    };
    let realm_of = |written: &saved::SavedWritten| {
        read_row(written.written.as_ref().unwrap())
            .scope
            .realm
            .clone()
    };
    let tab = |id: &str| json!([{ "id": id, "name": id, "type": "PremiumStash", "index": 0 }]);
    let held = |dir: &Path, username: &str, realm: &str, id: &str| {
        FactsWriter::open(&account_path(dir, username))
            .unwrap()
            .record(
                &Endpoint::Stashes {
                    realm: realm.into(),
                    league: "Standard".into(),
                },
                &json!({ "league": "Standard" }),
                200,
                &json!({ "stashes": tab(id) }),
                1_000,
            )
            .unwrap();
    };
    let s = scratch();
    let world = frontend(&s.mock);
    login(&s.mock, USER, UUID);
    login(&s.mock, "Bob#9", "u-bob");
    let none = saved::set(&world, None, &create, &mut saved::mint).unwrap();
    assert_eq!(realm_of(&none), "all", "accounts known, no realm held");
    held(&s.mock, USER, "pc", "a1");
    held(&s.mock, "Bob#9", "pc", "b1");
    let one = saved::set(&world, None, &create, &mut saved::mint).unwrap();
    assert_eq!(realm_of(&one), "pc", "one realm across the accounts");
    held(&s.mock, "Bob#9", "xbox", "b2");
    let e = saved::set(&world, None, &create, &mut no_mint).unwrap_err();
    let refused = document(&e, &Plain);
    assert_eq!(refused["kind"], "realm_needed", "{refused}");
    let offered = ways(&e);
    let realms: Vec<String> = offered
        .iter()
        .map(|way| match way {
            Way::SavedSearchSet(set) => set.realm.clone().unwrap(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(realms, ["pc", "xbox", "all"]);
    let landed = dispatch(&world, &offered[1]).unwrap();
    assert_eq!(landed["written"]["scope"]["realm"], "xbox");
    let narrowed = saved::set(&world, Some(USER), &create, &mut saved::mint).unwrap();
    assert_eq!(
        realm_of(&narrowed),
        "pc",
        "the account named holds pc alone"
    );
    let e = saved::set(&world, Some("Bob#9"), &create, &mut no_mint).unwrap_err();
    assert_eq!(document(&e, &Plain)["kind"], "realm_needed");
    // a name that matches two accounts is ambiguous, never every account
    login(&s.mock, "Bob#7", "u-bob7");
    let e = saved::set(&world, Some("Bob"), &create, &mut no_mint).unwrap_err();
    assert_eq!(document(&e, &Plain)["kind"], "ambiguous_account");
}

/// C78, C167: a clear's receipt names the prior and the revision its
/// tombstone took, and its undo — the prior whole, created again at the
/// id — sent back through the verbs, lands over the tombstone, the
/// revision continuing past it.
#[test]
fn c167_a_clears_undo_lands_over_the_tombstone() {
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "rings", "rarity=rare");
    let cleared = saved::clear(&world, &id, Expect::Current).unwrap();
    assert_eq!((cleared.revision, cleared.written.is_none()), (2, true));
    let doc =
        serde_json::to_value(acquisition_verbs::receipt::saved(&cleared, None, &Plain)).unwrap();
    assert!(
        doc.get("undo").is_some() && doc.get("no_undo").is_none(),
        "{doc}"
    );
    let undo = cleared.undo().unwrap().0;
    assert_eq!(
        undo,
        Way::SavedSearchSet(Box::new(Set {
            id: Some(id.clone()),
            expect: Expect::Create,
            name: Some("rings".into()),
            query: Some(SavedQuery::Text("rarity=rare".into())),
            realm: Some("pc".into()),
            membership: Some("live".into()),
        }))
    );
    let landed = dispatch(&world, &undo).unwrap();
    assert_eq!(
        (&landed["revision"], &landed["written"]["id"]),
        (&json!(3), &json!(id))
    );
}

/// A trade site search's id (the search crate's own fixture): a pc URL
/// over it translates partially, its count a clause not run.
const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";

fn trade_url(realm: &str) -> String {
    match realm {
        "pc" => format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}"),
        console => {
            format!("https://www.pathofexile.com/trade/search/{console}/Standard/{TRADE_ID}")
        }
    }
}

/// A create of the site search `trade`, over `realm` where one is named.
fn trade_create(name: &str, trade: Value, realm: Option<&str>) -> Set {
    Set {
        id: None,
        expect: Expect::Create,
        name: Some(name.into()),
        query: Some(SavedQuery::Trade(trade)),
        realm: realm.map(str::to_string),
        membership: None,
    }
}

/// C194, the row keeps its source: a site search is stored as given — a
/// URL as its string, trimmed; a JSON text as its object, so a pasted
/// JSON and the form's envelope are one spelling; an object as sent, a
/// key the translation does not run kept — and the list derives its text
/// and fidelity at the read, its request the source; a URL naming a realm
/// lands in that realm where the write names none.
#[test]
fn c194_a_site_search_is_stored_as_given_and_its_text_derived_at_the_read() {
    let s = scratch();
    let world = frontend(&s.mock);
    let envelope = json!({ "league": "Standard", "query": {
        "status": { "option": "online" },
        "filters": { "type_filters": { "filters": { "category": { "option": "accessory.ring" } } } },
        "stats": [{ "type": "and", "filters": [{ "id": "explicit.stat_9999999999" }] }]
    } });
    let url = trade_url("xbox");
    for (sent, stored, realm) in [
        (json!(format!("  {url} ")), json!(url), "xbox"),
        (json!(envelope.to_string()), envelope.clone(), "pc"),
        (envelope.clone(), envelope.clone(), "pc"),
    ] {
        let named = (realm == "pc").then_some("pc");
        let written = saved::set(
            &world,
            None,
            &trade_create("t", sent, named),
            &mut saved::mint,
        )
        .unwrap();
        let row = read_row(written.written.as_ref().unwrap()).clone();
        assert_eq!(row.query, SavedQuery::Trade(stored.clone()));
        assert_eq!(row.scope.realm, realm, "a URL's realm is the row's");
        let read = acquisition_search::answer::QueryInput {
            trade: Some(stored.clone()),
            ..Default::default()
        }
        .read(acquisition_search::Realm::parse(realm).ok().as_ref())
        .unwrap();
        assert_eq!(row.text.as_deref(), Some(read.query.text().as_str()));
        assert_eq!(
            row.fidelity,
            read.translation.as_ref().map(|t| t.fidelity),
            "{row:?}"
        );
        assert!(row.fault.is_none());
        assert_eq!(row.request.query.trade.as_ref(), Some(&stored));
        assert_eq!(row.request.query.text, None, "the request is the source");
        let stood = User::open_for(&s.mock)
            .unwrap()
            .get(SAVED_SEARCH_SCOPE, &row.id, "saved-search")
            .unwrap()
            .unwrap();
        assert_eq!(stood.value["query"], json!({ "trade": stored }));
        assert_eq!(stood.value["version"], 2);
        assert_eq!(
            saved::request_of(&world, &row.id, None).unwrap(),
            row.request
        );
    }
}

/// C194's door, two moments: a site search that does not read, or a URL
/// beside another realm, is refused in the language's words before any
/// file is opened; a write that keeps a stored URL and moves the row to
/// another realm is refused after the prior row is read, nothing written;
/// a source that never named a realm keeps the one the write names.
#[test]
fn c194_a_source_is_read_before_the_file_and_again_as_it_lands() {
    let s = scratch();
    let world = frontend(&s.mock);
    for (trade, realm) in [
        (json!("not a site search"), Some("pc")),
        (json!(trade_url("xbox")), Some("pc")),
        (json!(trade_url("pc")), Some("all")),
        (json!(7), Some("pc")),
    ] {
        let e = saved::set(
            &world,
            None,
            &trade_create("t", trade.clone(), realm),
            &mut no_mint,
        )
        .unwrap_err();
        let kind = document(&e, &Plain)["kind"].clone();
        assert!(kind != "arguments" && kind != "refused", "{trade}: {kind}");
        assert!(!user_path(&s.mock).exists(), "{trade} opened the file");
    }
    let id = saved::set(
        &world,
        None,
        &trade_create("t", json!(trade_url("pc")), None),
        &mut saved::mint,
    )
    .unwrap()
    .target
    .id;
    let moved = Set {
        id: Some(id.clone()),
        expect: Expect::Exactly(1),
        name: None,
        query: None,
        realm: Some("xbox".into()),
        membership: None,
    };
    let e = saved::set(&world, None, &moved, &mut no_mint).unwrap_err();
    assert_eq!(document(&e, &Plain)["kind"], "trade", "{e:#}");
    assert_eq!(saved::list(&world, None, false).unwrap().revision, 1);
    // a text, or JSON, names no realm: the row's moves with the write
    let both = saved::set(
        &world,
        None,
        &Set {
            id: Some(id.clone()),
            expect: Expect::Exactly(1),
            name: None,
            query: Some(SavedQuery::Text("class:rings".into())),
            realm: Some("xbox".into()),
            membership: None,
        },
        &mut no_mint,
    )
    .unwrap();
    let row = read_row(both.written.as_ref().unwrap());
    assert_eq!(
        (row.scope.realm.as_str(), &row.query),
        ("xbox", &SavedQuery::Text("class:rings".into()))
    );
    // its undo puts the site search back whole
    let (undo, _) = both.undo().unwrap();
    dispatch(&world, &undo).unwrap();
    let back = saved::show(&world, &id).unwrap();
    let back = read_row(&back);
    assert_eq!(
        (back.scope.realm.as_str(), &back.query),
        ("pc", &SavedQuery::Trade(json!(trade_url("pc"))))
    );
}

/// C194, C151's rule: a stored source this build cannot read is listed
/// with its name, its query and its fault and no text, and refused when
/// run, offering the list; a version 1 row, the text alone, lists with
/// its text derived and runs, and no read rewrites it.
#[test]
fn c194_a_source_that_does_not_read_is_listed_with_its_fault_and_a_version_1_row_runs() {
    let s = scratch();
    let world = frontend(&s.mock);
    let mut user = User::open_for(&s.mock).unwrap();
    let via = acquisition_store::Provenance::via("test");
    user.put::<SavedSearch>(
        SAVED_SEARCH_SCOPE,
        "0000000000b1",
        &json!({ "version": 2, "name": "lost", "query": { "trade": "not a site search" },
                 "scope": { "realm": "pc", "membership": "live" } }),
        None,
        &via,
    )
    .unwrap();
    #[derive(serde::Serialize)]
    #[serde(transparent)]
    struct Before(Value);
    impl acquisition_store::IntentValue for Before {
        const KIND: &'static str = "saved-search";
        const VERSION: i64 = 1;
        fn parse(value: &Value) -> Result<Self, String> {
            Ok(Before(value.clone()))
        }
    }
    let v1 = json!({ "version": 1, "name": "old rings", "text": "class:rings   rarity=rare",
                     "scope": { "realm": "pc", "membership": "live" } });
    user.put::<Before>(SAVED_SEARCH_SCOPE, "0000000000b2", &v1, None, &via)
        .unwrap();
    drop(user);
    let listed = saved::list(&world, None, false).unwrap();
    let [SavedRow::Read(lost), SavedRow::Read(old)] = listed.searches.as_slice() else {
        panic!("{listed:?}")
    };
    assert_eq!(
        (lost.name.as_str(), old.name.as_str()),
        ("lost", "old rings")
    );
    assert_eq!(lost.text, None);
    assert!(lost.fault.is_some(), "{lost:?}");
    assert_eq!(lost.query, SavedQuery::Trade(json!("not a site search")));
    let refused = saved::request_of(&world, "0000000000b1", None).unwrap_err();
    let refused = document(&refused, &Plain);
    assert_eq!(refused["kind"], "refused", "{refused}");
    assert!(
        refused["error"]
            .as_str()
            .unwrap()
            .contains(lost.fault.as_deref().unwrap()),
        "{refused}"
    );
    let canonical = acquisition_search::parse_query("class:rings   rarity=rare")
        .unwrap()
        .text();
    assert_eq!(old.text.as_deref(), Some(canonical.as_str()));
    assert_eq!(
        old.query,
        SavedQuery::Text("class:rings   rarity=rare".into())
    );
    let request = saved::request_of(&world, "0000000000b2", None).unwrap();
    assert_eq!(
        request.query.text.as_deref(),
        Some("class:rings   rarity=rare")
    );
    let stood = User::open_for(&s.mock)
        .unwrap()
        .get(SAVED_SEARCH_SCOPE, "0000000000b2", "saved-search")
        .unwrap()
        .unwrap();
    assert_eq!(stood.value, v1, "no read rewrote it");
}

/// C151: a row a later build wrote is listed and shown, named by its id
/// and revision with why this build cannot read it; it is refused when
/// run, and never replaced blind; a clear naming its revision lands and
/// answers `no_undo` with its reason in place of an undo.
#[test]
fn c167_a_later_versions_row_is_named_refused_when_run_and_cleared_at_its_revision() {
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "rings", "rarity=rare");
    rusqlite::Connection::open(user_path(&s.mock))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = ?1 WHERE key = ?2",
            rusqlite::params![
                json!({ "version": 3, "name": "rings", "query": { "text": "x" }, "scope": {} })
                    .to_string(),
                id
            ],
        )
        .unwrap();
    let listed = saved::list(&world, None, false).unwrap();
    let [SavedRow::Unreadable(row)] = listed.searches.as_slice() else {
        panic!("{listed:?}")
    };
    assert_eq!((row.id.as_str(), row.revision), (id.as_str(), 1));
    assert!(row.unreadable.contains("version 3"), "{}", row.unreadable);
    assert!(matches!(
        saved::show(&world, &id).unwrap(),
        SavedRow::Unreadable(_)
    ));
    let run = saved::request_of(&world, &id, None).unwrap_err();
    assert_eq!(document(&run, &Plain)["kind"], "refused");
    let blind = saved::set(
        &world,
        None,
        &rename(&id, Expect::Current, "x"),
        &mut no_mint,
    )
    .unwrap_err();
    assert_eq!(document(&blind, &Plain)["kind"], "refused");
    let partial = saved::set(
        &world,
        None,
        &rename(&id, Expect::Exactly(1), "x"),
        &mut no_mint,
    )
    .unwrap_err();
    assert_eq!(document(&partial, &Plain)["kind"], "arguments");
    // a stale write is offered again over it only where the writer would
    // take it: one that names the whole, a URL's realm being none named
    let stale = |realm: Option<&str>| Set {
        id: Some(id.clone()),
        expect: Expect::Exactly(0),
        name: Some("x".into()),
        query: Some(SavedQuery::Trade(json!(trade_url("xbox")))),
        realm: realm.map(str::to_string),
        membership: Some("live".into()),
    };
    for (realm, lands) in [(None, false), (Some("xbox"), true)] {
        let again = Set {
            expect: Expect::Exactly(1),
            ..stale(realm)
        };
        let e = saved::set(&world, None, &stale(realm), &mut no_mint).unwrap_err();
        let offered = ways(&e);
        let want = match lands {
            true => Way::SavedSearchSet(Box::new(again.clone())),
            false => Way::SavedSearchShow { id: id.clone() },
        };
        assert_eq!(offered, [want], "{realm:?}");
        if !lands {
            let e = saved::set(&world, None, &again, &mut no_mint).unwrap_err();
            assert_eq!(document(&e, &Plain)["kind"], "arguments");
        }
    }
    let cleared = saved::clear(&world, &id, Expect::Exactly(1)).unwrap();
    let doc =
        serde_json::to_value(acquisition_verbs::receipt::saved(&cleared, None, &Plain)).unwrap();
    assert!(doc.get("undo").is_none(), "{doc}");
    assert_eq!(
        doc["no_undo"],
        "the cleared search cannot be put back: this build cannot read it"
    );
    assert_eq!(doc["prior"]["unreadable"], json!(row.unreadable));
    assert_eq!(saved::list(&world, None, false).unwrap().total, 0);
}

/// The id's mint, forced: a create meeting a standing id mints once more
/// and lands, the mint called twice; meeting two standing ids it is
/// refused, the mint called exactly twice and never a third time; a mint
/// that fails is the structured failure, nothing written. No id is
/// drawn: each is the mint's argument (C137).
#[test]
fn c167_a_minted_id_meeting_one_standing_mints_once_more_and_never_a_third_time() {
    let s = scratch();
    let world = frontend(&s.mock);
    let create = Set {
        id: None,
        expect: Expect::Create,
        name: Some("rings".into()),
        query: Some(SavedQuery::Text("rarity=rare".into())),
        realm: Some("pc".into()),
        membership: None,
    };
    let calls = std::cell::Cell::new(0);
    saved::set(
        &world,
        None,
        &create,
        &mut minting(&["0000000000c1"], &calls),
    )
    .unwrap();
    calls.set(0);
    let landed = saved::set(
        &world,
        None,
        &create,
        &mut minting(&["0000000000c1", "0000000000c2"], &calls),
    )
    .unwrap();
    assert_eq!(
        (landed.target.id.as_str(), calls.get()),
        ("0000000000c2", 2)
    );
    calls.set(0);
    let e = saved::set(
        &world,
        None,
        &create,
        &mut minting(&["0000000000c1", "0000000000c2", "0000000000c3"], &calls),
    )
    .unwrap_err();
    assert_eq!(calls.get(), 2, "the mint is called at most twice");
    let doc = document(&e, &Plain);
    assert_eq!(doc["kind"], "refused");
    assert!(
        doc["error"].as_str().unwrap().contains("two minted ids"),
        "{doc}"
    );
    let e = saved::set(&world, None, &create, &mut || Err("no entropy".to_string())).unwrap_err();
    let doc = document(&e, &Plain);
    assert_eq!(
        (&doc["kind"], &doc["error"]),
        (
            &json!("refused"),
            &json!("no id could be minted: no entropy")
        )
    );
    assert_eq!(saved::list(&world, None, false).unwrap().total, 2);
}

/// A name is a label and the id the identity. Two rows of one name,
/// written through the store's door, are both listed; opening the name
/// is refused as `ambiguous_saved_search` naming both ids, and each
/// offer, sent back through the verbs, opens its row; each id opens its
/// own; a third search of that name lands as a third row with its undo;
/// one of the two cleared has an undo that lands.
#[test]
fn c167_two_rows_of_one_name_are_both_listed_and_refused_only_when_opened_by_the_name() {
    let s = scratch();
    let world = frontend(&s.mock);
    saved_put(&s.mock, "0000000000a1", "rings");
    saved_put(&s.mock, "0000000000a2", "rings");
    let listed = saved::list(&world, None, false).unwrap();
    let ids: Vec<&str> = listed.searches.iter().map(SavedRow::id).collect();
    assert_eq!(ids, ["0000000000a1", "0000000000a2"]);

    let e = saved::request_of(&world, "rings", Some(USER)).unwrap_err();
    let doc = document(&e, &Plain);
    assert_eq!(
        (
            &doc["kind"],
            &doc["searches"],
            &doc["total"],
            &doc["left_out"]
        ),
        (
            &json!("ambiguous_saved_search"),
            &json!([{ "id": "0000000000a1", "name": "rings" },
                    { "id": "0000000000a2", "name": "rings" }]),
            &json!(2),
            &json!(0)
        ),
        "{doc}"
    );
    for way in ways(&e) {
        assert!(matches!(&way, Way::SavedSearchRun { account: Some(a), .. } if a.as_str() == USER));
        let request = dispatch(&world, &way).unwrap();
        assert_eq!(request["query"]["text"], "rarity=rare", "{way:?}");
    }
    let shown = saved::show(&world, "rings").unwrap_err();
    for way in ways(&shown) {
        assert!(matches!(way, Way::SavedSearchShow { .. }));
        assert_eq!(dispatch(&world, &way).unwrap()["name"], "rings");
    }
    for id in ["0000000000a1", "0000000000a2"] {
        assert_eq!(
            saved::request_of(&world, id, None)
                .unwrap()
                .query
                .text
                .as_deref(),
            Some("rarity=rare")
        );
    }

    let third = saved_create(&world, "rings", "rarity=unique");
    let written = saved::show(&world, &third).unwrap();
    assert_eq!(written.name(), Some("rings"));
    assert_eq!(saved::list(&world, None, false).unwrap().total, 3);

    let cleared = saved::clear(&world, "0000000000a1", Expect::Current).unwrap();
    let undo = cleared.undo().unwrap().0;
    dispatch(&world, &undo).unwrap();
    assert_eq!(saved::list(&world, None, false).unwrap().total, 3);
}

/// C53, C149: eleven rows of one name are refused naming ten beside
/// `total` and `left_out`, ten offers and the whole list's; the list
/// itself names ten, counts eleven and says what lists them all.
#[test]
fn c167_eleven_rows_of_one_name_answer_ten_with_their_counts() {
    let s = scratch();
    let world = frontend(&s.mock);
    for n in 0..11 {
        saved_put(&s.mock, &format!("0000000000{n:02}"), "rings");
    }
    let e = saved::request_of(&world, "rings", None).unwrap_err();
    let doc = document(&e, &Plain);
    assert_eq!(
        (
            doc["searches"].as_array().unwrap().len(),
            &doc["total"],
            &doc["left_out"]
        ),
        (10, &json!(11), &json!(1)),
        "{doc}"
    );
    let offered = ways(&e);
    assert_eq!(offered.len(), 11);
    assert_eq!(offered[10], Way::SavedSearches { expand: true });
    let listed = saved::list(&world, None, false).unwrap();
    assert_eq!(
        (
            listed.searches.len(),
            listed.total,
            listed.left_out,
            listed.left_out_needs
        ),
        (10, 11, 1, Some("expand"))
    );
    assert_eq!(saved::list(&world, None, true).unwrap().searches.len(), 11);
}

/// `saved_search_not_found`: a name no row holds, and an id whose row
/// was cleared, each offering the list, which answers when sent back.
#[test]
fn c167_a_name_none_holds_and_a_cleared_id_are_not_found() {
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "rings", "rarity=rare");
    saved::clear(&world, &id, Expect::Current).unwrap();
    for asked in ["amulets", id.as_str()] {
        let e = saved::request_of(&world, asked, None).unwrap_err();
        assert_eq!(
            document(&e, &Plain)["kind"],
            "saved_search_not_found",
            "{asked}"
        );
        let [list] = ways(&e).try_into().unwrap();
        assert_eq!(dispatch(&world, &list).unwrap()["total"], 0);
    }
    let e = saved::set(
        &world,
        None,
        &rename(&id, Expect::Current, "x"),
        &mut no_mint,
    )
    .unwrap_err();
    assert_eq!(document(&e, &Plain)["kind"], "saved_search_not_found");
}

/// The facts of an account named `user` at the literal `<dir>/user.db`, as
/// a build before the account path's escape kept them, written through
/// the store's facts door.
fn legacy_user_facts(dir: &std::path::Path) {
    let mut store = acquisition_store::FactsWriter::open(&dir.join("user.db")).unwrap();
    store
        .record(
            &acquisition_store::Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u", "name": "user" }),
            1_000,
        )
        .unwrap();
}

/// A `user.db` holding an earlier build's account facts is the refusal
/// `user_file_holds_account`, its field the file, its words the file
/// and the deletion that frees it, for every saved-search verb; nothing
/// is written to the file.
#[test]
fn c167_a_user_file_holding_account_facts_is_refused_naming_the_move() {
    let s = scratch();
    legacy_user_facts(&s.mock);
    let file = s.mock.join("user.db");
    let bytes = std::fs::read(&file).unwrap();
    let world = frontend(&s.mock);
    for e in [
        saved::list(&world, None, false).map(|_| ()).unwrap_err(),
        saved::show(&world, "rings").map(|_| ()).unwrap_err(),
        saved::set(
            &world,
            None,
            &Set {
                id: None,
                expect: Expect::Create,
                name: Some("rings".into()),
                query: Some(SavedQuery::Text("rarity=rare".into())),
                realm: Some("pc".into()),
                membership: None,
            },
            &mut no_mint,
        )
        .map(|_| ())
        .unwrap_err(),
        saved::clear(&world, "0123456789ab", Expect::Current)
            .map(|_| ())
            .unwrap_err(),
    ] {
        let doc = document(&e, &Plain);
        assert_eq!(doc["kind"], "user_file_holds_account", "{doc}");
        assert_eq!(doc["file"], file.display().to_string(), "{doc}");
        let words = doc["error"].as_str().unwrap();
        assert!(
            words.contains(&file.display().to_string()) && words.contains("move it"),
            "{words}"
        );
        assert!(doc.get("offers").is_none(), "{doc}");
    }
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
}

/// C121: a world whose provider directory does not exist has no user
/// file: `not_logged_in` naming the directory, and nothing is created.
#[test]
fn c167_a_world_with_no_provider_directory_is_not_logged_in_naming_it() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("mock");
    let world = frontend(&dir);
    let fault = saved::list(&world, None, false).unwrap_err();
    assert_eq!(document(&fault, &Plain)["kind"], "not_logged_in");
    assert!(
        fault.to_string().contains(&dir.display().to_string()),
        "{fault}"
    );
    assert!(!dir.exists(), "the directory was made");
}

/// A recovery write is offered only where it would pass the writer's own
/// checks as this build writes. A conflict over a row this build cannot
/// read offers the row's show, never the partial write again, and a
/// whole write again at the revision that stands, which lands; a prior
/// whose stored text the language refuses answers `no_undo` with that
/// reason, on a replace and on a clear.
#[test]
fn c167_a_recovery_write_is_offered_only_where_it_would_pass() {
    let s = scratch();
    let world = frontend(&s.mock);
    let id = saved_create(&world, "rings", "rarity=rare");
    saved::set(
        &world,
        None,
        &rename(&id, Expect::Current, "amulets"),
        &mut no_mint,
    )
    .unwrap();
    rusqlite::Connection::open(user_path(&s.mock))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = ?1 WHERE key = ?2",
            rusqlite::params![
                json!({ "version": 3, "name": "rings", "query": { "text": "x" }, "scope": {} })
                    .to_string(),
                id
            ],
        )
        .unwrap();
    let e = saved::set(
        &world,
        None,
        &rename(&id, Expect::Exactly(1), "x"),
        &mut no_mint,
    )
    .unwrap_err();
    let doc = document(&e, &Plain);
    assert_eq!(
        (&doc["kind"], &doc["revision"]),
        (&json!("conflict"), &json!(2)),
        "{doc}"
    );
    let [show] = ways(&e).try_into().unwrap();
    assert_eq!(show, Way::SavedSearchShow { id: id.clone() });
    assert_eq!(dispatch(&world, &show).unwrap()["revision"], 2);
    let whole = Set {
        id: Some(id.clone()),
        expect: Expect::Exactly(1),
        name: Some("rings".into()),
        query: Some(SavedQuery::Text("rarity=rare".into())),
        realm: Some("pc".into()),
        membership: Some("live".into()),
    };
    let e = saved::set(&world, None, &whole, &mut no_mint).unwrap_err();
    let [again] = ways(&e).try_into().unwrap();
    assert!(matches!(&again, Way::SavedSearchSet(set) if set.expect == Expect::Exactly(2)));
    let landed = dispatch(&world, &again).unwrap();
    assert_eq!(landed["revision"], 3, "{landed}");

    // a prior whose stored text the language refuses: no undo, on a
    // replace and on a clear
    for key in ["0000000000d1", "0000000000d2"] {
        User::open_for(&s.mock)
            .unwrap()
            .put::<SavedSearch>(
                SAVED_SEARCH_SCOPE,
                key,
                &saved_value("broken", "rarity=="),
                None,
                &acquisition_store::Provenance::via("other"),
            )
            .unwrap();
    }
    let mut replace = rename("0000000000d1", Expect::Exactly(1), "mended");
    replace.query = Some(SavedQuery::Text("rarity=rare".into()));
    let replaced = saved::set(&world, None, &replace, &mut no_mint).unwrap();
    let cleared = saved::clear(&world, "0000000000d2", Expect::Exactly(1)).unwrap();
    for (written, said) in [
        (
            &replaced,
            "the prior cannot be put back: this build would refuse it as a write",
        ),
        (
            &cleared,
            "the cleared search cannot be put back: this build would refuse it as a write",
        ),
    ] {
        let doc =
            serde_json::to_value(acquisition_verbs::receipt::saved(written, None, &Plain)).unwrap();
        assert!(doc.get("undo").is_none(), "{doc}");
        assert!(
            doc["no_undo"].as_str().unwrap().starts_with(said)
                && doc["no_undo"].as_str().unwrap().contains('='),
            "{doc}"
        );
    }
}

/// A name is compared trimmed on both sides, so a row another writer
/// stored with a padded name, which the store accepts, opens by its
/// trimmed spelling, and the stored value is not rewritten: a write that
/// names no name keeps it as stored.
#[test]
fn c167_a_padded_name_opens_by_its_trimmed_spelling() {
    let s = scratch();
    let world = frontend(&s.mock);
    saved_put(&s.mock, "0000000000e1", " spaced ");
    for asked in ["spaced", " spaced "] {
        let request = saved::request_of(&world, asked, None).unwrap();
        assert_eq!(
            request.query.text.as_deref(),
            Some("rarity=rare"),
            "{asked:?}"
        );
    }
    assert_eq!(
        saved::show(&world, "spaced").unwrap().name(),
        Some(" spaced ")
    );
    let membership = Set {
        name: None,
        membership: Some("all".into()),
        ..rename("0000000000e1", Expect::Current, "")
    };
    saved::set(&world, None, &membership, &mut no_mint).unwrap();
    assert_eq!(
        saved::show(&world, "0000000000e1").unwrap().name(),
        Some(" spaced ")
    );
}

/// pc's character list: two in Rehearsal and one with no league.
fn rehearsing(store: &mut FactsWriter) {
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({}),
            200,
            &json!({ "characters": [
                { "id": "c1", "name": "R1", "class": "Witch", "level": 1, "league": "Rehearsal" },
                { "id": "c2", "name": "R2", "class": "Witch", "level": 1, "league": "Rehearsal" },
                { "id": "c3", "name": "None", "class": "Witch", "level": 1 },
            ] }),
            1_000,
        )
        .unwrap();
}

/// [`profiled`], its files made as a login in a window makes them.
fn signed_in(dir: &Path) -> Account {
    let account = profiled(dir);
    account.open().unwrap();
    account
}

/// The stored policy's revision.
fn policy_revision(account: &Account) -> Option<i64> {
    let opened = account.open_read_only().unwrap();
    PolicyRead::read(&opened.intent).unwrap().revision
}

/// C168 (a page writes intent as the verbs do): a click on a league of a
/// first run that is over writes nothing and says why: over by facts that
/// arrived another way, a tab listed or a character fetched, in a league
/// or in none, with nothing
/// of the window's read between; or by a click before it.
#[test]
fn a_click_on_a_league_of_a_first_run_that_is_over_writes_nothing() {
    let a_tab = |store: &mut FactsWriter| {
        let tab = json!([{ "id": "s1", "name": "s1", "type": "PremiumStash", "index": 0 }]);
        listing(store, 2_000, tab);
    };
    let a_character = |store: &mut FactsWriter| {
        store
            .record(
                &Endpoint::Character {
                    realm: "pc".into(),
                    name: "R1".into(),
                },
                &json!({ "name": "R1" }),
                200,
                &json!({ "character": { "id": "c1", "name": "R1", "class": "Witch", "level": 1,
                                        "league": "Rehearsal", "equipment": [], "inventory": [] } }),
                2_000,
            )
            .unwrap();
    };
    let one_of_no_league = |store: &mut FactsWriter| {
        store
            .record(
                &Endpoint::Character {
                    realm: "pc".into(),
                    name: "R2".into(),
                },
                &json!({ "name": "R2" }),
                200,
                &json!({ "character": { "id": "c2", "name": "R2", "class": "Witch", "level": 1,
                                        "equipment": [], "inventory": [] } }),
                2_000,
            )
            .unwrap();
    };
    let arrivals: [&dyn Fn(&mut FactsWriter); 3] = [&a_tab, &a_character, &one_of_no_league];
    for arrive in arrivals {
        let s = scratch();
        let account = signed_in(&s.mock);
        let mut store = ingest(&account);
        rehearsing(&mut store);
        let mut first = account.first_run().unwrap();
        let offered = first.document(&Debugged).expect("a listed character alone");
        arrive(&mut store);
        let refused = first
            .keep(Realm::Pc, "Rehearsal", offered.revision)
            .map(|_| ())
            .expect_err("facts arrived");
        assert!(
            refused.to_string().contains("on this computer already"),
            "{refused}"
        );
        assert_eq!(policy_revision(&account), None);
        assert!(first.document(&Debugged).is_none());
    }

    let s = scratch();
    let account = signed_in(&s.mock);
    let mut first = account.first_run().unwrap();
    assert!(first.keep(Realm::Pc, "Standard", 4).is_err());
    assert_eq!(policy_revision(&account), None);
    assert!(
        first.document(&Debugged).is_some(),
        "a stale offer ends nothing"
    );
    let kept = first.keep(Realm::Pc, "Standard", 0).unwrap();
    assert!(matches!(kept, Kept::Written(_)));
    let refused = first
        .keep(Realm::Pc, "Hardcore", 1)
        .map(|_| ())
        .expect_err("a second click");
    assert!(
        refused
            .to_string()
            .contains("picked in this window already"),
        "{refused}"
    );
    assert_eq!(policy_revision(&account), Some(1));
}

/// C168: a click on a league the policy names already leaves its entry as
/// it is, narrower than all of it, and is answered with what stands: what
/// its offer said is kept of it, where another league's says nothing.
#[test]
fn a_click_on_a_league_already_named_leaves_its_narrower_entry() {
    let s = scratch();
    let account = signed_in(&s.mock);
    account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    ingest(&account)
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": [{ "id": "Standard", "realm": "pc" }, { "id": "Mirage", "realm": "pc" }] }),
            1_000,
        )
        .unwrap();
    let mut first = account.first_run().unwrap();
    let offered = first.document(&Debugged).expect("it stands");
    let keeps = |league: &str| {
        let offer = offered.leagues.iter().find(|one| one.league == league);
        offer.expect("its offer").keeps.clone()
    };
    assert_eq!(keeps("Mirage"), None);
    let Kept::Stood(stood) = first.keep(Realm::Pc, "Standard", offered.revision).unwrap() else {
        panic!("a league the policy names was written");
    };
    let [kept] = stood.said.as_slice() else {
        panic!("one league's line: {:?}", stood.said);
    };
    assert!(
        kept.contains("every stash tab and no characters")
            && keeps("Standard").is_some_and(|keeps| keeps.contains(kept)),
        "{kept}: {:?}",
        keeps("Standard")
    );
    assert!(offered.says.contains("set up before"), "{}", offered.says);
    assert_eq!(stood.stands.revision, 1);
    assert_eq!(policy_revision(&account), Some(1), "nothing was written");
}

/// C232: a first run offers each league a character of the player's is in,
/// one GGG's list does not name too, and folds the other listed leagues
/// away; with no character known those are offered as they are.
#[test]
fn a_first_run_offers_the_leagues_of_the_players_characters() {
    let s = scratch();
    let account = signed_in(&s.mock);
    let mut store = ingest(&account);
    let mut first = account.first_run().unwrap();
    let names = |offers: &[Offer]| -> Vec<(Realm, String)> {
        offers.iter().map(|o| (o.realm, o.league.clone())).collect()
    };
    let bare = first.document(&Debugged).expect("it stands");
    assert!(
        bare.leagues.is_empty() && bare.look_up.is_some(),
        "{bare:?}"
    );

    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": [
                { "id": "Standard", "realm": "pc", "startAt": "2013-01-23T21:00:00Z" },
                { "id": "Mirage", "realm": "pc", "startAt": "2026-11-02T20:00:00Z" },
            ] }),
            1_000,
        )
        .unwrap();
    let listed = first.document(&Debugged).expect("it stands");
    let two = [
        (Realm::Pc, "Mirage".to_string()),
        (Realm::Pc, "Standard".to_string()),
    ];
    assert_eq!(names(&listed.leagues), two);
    assert!(listed.more.is_empty(), "{listed:?}");

    rehearsing(&mut store);
    let theirs = first.document(&Debugged).expect("it stands");
    assert_eq!(
        names(&theirs.leagues),
        [(Realm::Pc, "Rehearsal".to_string())],
        "a league GGG's list does not name"
    );
    assert_eq!(theirs.leagues[0].has, "2 characters: R1, R2");
    assert_eq!(names(&theirs.more), two);
}

// ---- a refresh request (C240) and the lists under its filter (C241) -----

/// One league and another, as a long-lived account has them: tabs in and
/// out of a folder, a folder holding a map tab, a map tab and a unique tab
/// with their pages, one page of the map tab empty, a page whose tab a
/// later listing retired and one whose tab was never held; and characters
/// of the league, of none, of no class, and one fetched and never listed.
fn listed_world(account: &Account) {
    let mut store = ingest(account);
    let tab = |id: &str, name: &str, kind: &str| json!({ "id": id, "name": name, "type": kind });
    let folder = json!({ "id": "f1", "name": "Old sales", "type": "Folder",
        "children": [tab("c1", "Rings", "PremiumStash"), tab("m1", "Maps", "MapStash")] });
    let kept = vec![
        tab("t1", "Sale", "PremiumStash"),
        tab("t2", "Dump", "QuadStash"),
        folder,
        tab("u1", "Uniques", "UniqueStash"),
    ];
    let mut first = kept.clone();
    first.push(tab("r1", "Retired maps", "MapStash"));
    listing(&mut store, 100, json!(first));
    let page = |id: &str, name: &str, kind: &str, items: i64| json!({ "id": id, "name": name, "type": kind, "metadata": { "items": items } });
    let fetches = [
        ("t1", None, "PremiumStash", vec![]),
        (
            "m1",
            None,
            "MapStash",
            vec![
                page("p1", "Sale of maps", "MapStash", 2),
                page("p2", "Tier 2", "MapStash", 5),
                page("p3", "Tier 3", "MapStash", 0),
            ],
        ),
        ("m1", Some("p1"), "MapStash", vec![]),
        (
            "u1",
            None,
            "UniqueStash",
            vec![page("q1", "Rings", "UniqueStash", 1)],
        ),
        (
            "r1",
            None,
            "MapStash",
            vec![page("o1", "Tier 1", "MapStash", 4)],
        ),
        ("nowhere", Some("o2"), "MapStash", vec![]),
    ];
    for (at, (id, sub, kind, children)) in (110..).step_by(10).zip(fetches) {
        let endpoint = Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: id.into(),
            sub: sub.map(str::to_string),
        };
        let mut stash = tab(sub.unwrap_or(id), id, kind);
        stash["items"] = json!([]);
        stash["children"] = json!(children);
        let body = json!({ "stash": stash });
        let league = json!({ "league": "Standard" });
        store.record(&endpoint, &league, 200, &body, at).unwrap();
    }
    listing(&mut store, 200, json!(kept));

    let character = |id: &str, class: Option<&str>, league: Option<&str>| {
        let mut character = json!({ "id": id, "name": format!("Exile{id}"), "level": 1 });
        for (key, value) in [("class", class), ("league", league)] {
            if let Some(value) = value {
                character[key] = json!(value);
            }
        }
        character
    };
    let (league, witch) = (Some("Standard"), Some("Witch"));
    let characters = Endpoint::Characters { realm: "pc".into() };
    let listed = json!({ "characters": [
        character("w1", witch, league),
        character("w2", witch, league),
        character("a1", Some("Ranger"), league),
        character("n1", None, league),
        character("x1", witch, None),
        character("l1", witch, Some("Later")),
    ] });
    store
        .record(&characters, &json!({}), 200, &listed, 200)
        .unwrap();
    for (id, class) in [("w1", "Witch"), ("s1", "Witch")] {
        let mut fetched = character(id, Some(class), league);
        fetched["equipment"] = json!([]);
        fetched["inventory"] = json!([]);
        let name = format!("Exile{id}");
        let endpoint = Endpoint::Character {
            realm: "pc".into(),
            name: name.clone(),
        };
        let body = json!({ "character": fetched });
        store
            .record(&endpoint, &json!({ "name": name }), 200, &body, 210)
            .unwrap();
    }
    holding(account, "pc", "Later");
}

/// The ids a request's no-budget plan selects of each facet, before its
/// skips: what it fetches and what it skips, but, under the never fetched,
/// what is skipped as fetched.
fn plan_selects(plan: &RefreshPlan) -> (Vec<String>, Vec<String>) {
    assert_eq!(plan.budget, None);
    let (mut tabs, mut characters) = (Vec::new(), Vec::new());
    for action in &plan.actions {
        match action {
            RefreshAction::FetchTab { id, .. } | RefreshAction::FetchSubstash { id, .. } => {
                tabs.push(id.clone());
            }
            RefreshAction::FetchCharacter { id, .. } => characters.push(id.clone()),
            RefreshAction::ListStashes { .. } | RefreshAction::ListCharacters { .. } => {}
        }
    }
    let skips = serde_json::to_value((&plan.skipped_tabs, &plan.skipped_characters)).unwrap();
    for (skips, ids) in [(&skips[0], &mut tabs), (&skips[1], &mut characters)] {
        for skip in skips.as_array().unwrap() {
            if skip["reason"]["kind"] != "fetched" {
                ids.push(skip["id"].as_str().unwrap().to_string());
            }
        }
    }
    assert!(plan.unknown_tabs.is_empty() && plan.unknown_characters.is_empty());
    tabs.sort();
    characters.sort();
    (tabs, characters)
}

/// C241 (a list under a filter is its refresh's dry run): over one store
/// at one time, the tabs `acq tabs` counts under a filter, their pages
/// apart and before any display limit, are those a refresh under it
/// selects before its skips and its budget, and with pages those and their
/// pages on record; the same for characters. Each row names its place and
/// the ids both must give, so a row fails where either side misses one or
/// adds one.
#[test]
fn c241_a_list_under_a_filter_is_what_its_refresh_selects() {
    use acquisition_search::tabs::Tabs;
    use acquisition_verbs::{Characters, lists};
    let s = scratch();
    let account = profiled(&s.mock);
    listed_world(&account);
    let opened = account.open().unwrap();
    let store = &opened.facts;
    let now = 1_000;
    // the store holds what the rows are about: the page of the tab never
    // held is a row of the list, and is chosen by none of them
    let held = store.tabs("pc", "Standard").unwrap();
    assert!(held.iter().any(|t| t.id == "o2"), "{held:?}");
    let snapshot = store
        .refresh_facts("pc", "Standard", &opened.intent)
        .unwrap();
    assert!(snapshot.tabs.iter().any(|t| t.id == "o1"), "{snapshot:?}");

    type Row<'a> = (&'a str, Value, bool, &'a [&'a str], &'a [&'a str]);
    let maps: &[&str] = &["p1", "p2", "p3"];
    let tabs: &[Row] = &[
        (
            "Standard",
            json!({ "type": "mapstash" }),
            false,
            &["m1"],
            maps,
        ),
        (
            "Standard",
            json!({ "type": "UniqueStash" }),
            false,
            &["u1"],
            &["q1"],
        ),
        ("Standard", json!({ "type": "Folder" }), false, &[], &[]),
        // a folder's name is its children's word, and a page's own name is
        // none of its tab's
        ("Standard", json!({ "name": "sale" }), false, &["t1"], &[]),
        (
            "Standard",
            json!({ "folder": "SALES" }),
            false,
            &["c1", "m1"],
            maps,
        ),
        (
            "Standard",
            json!({ "folder": "sales", "not_type": "MapStash" }),
            false,
            &["c1"],
            &[],
        ),
        (
            "Standard",
            json!({ "not_folder": "sales" }),
            false,
            &["t1", "t2", "u1"],
            &["q1"],
        ),
        (
            "Standard",
            json!({ "not_type": ["MapStash", "UniqueStash"] }),
            false,
            &["c1", "t1", "t2"],
            &[],
        ),
        (
            "Standard",
            json!({ "type": ["QuadStash", "MapStash"], "not_name": "dump" }),
            false,
            &["m1"],
            maps,
        ),
        ("Standard", json!({ "name": "tier" }), false, &[], &[]),
        // the never fetched, a page judged apart from its fetched tab
        (
            "Standard",
            json!({ "type": "MapStash" }),
            true,
            &[],
            &["p2", "p3"],
        ),
        (
            "Standard",
            json!({ "not_type": "UniqueStash" }),
            true,
            &["c1", "t2"],
            &["p2", "p3"],
        ),
        // an age word alone, with no filter word, chooses the same way
        (
            "Standard",
            json!({}),
            true,
            &["c1", "t2"],
            &["p2", "p3", "q1"],
        ),
        ("Later", json!({}), true, &["Later-1", "both"], &[]),
        (
            "Later",
            json!({ "type": "PremiumStash" }),
            false,
            &["Later-1", "both"],
            &[],
        ),
        ("Later", json!({ "name": "one" }), true, &["Later-1"], &[]),
    ];
    let sorted = |ids: &[&str]| {
        let mut ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
        ids.sort();
        ids
    };
    for (league, filter, never_fetched, tabs, pages) in tabs {
        let row = format!("{league} {filter} never fetched {never_fetched}");
        let read = serde_json::from_value(filter.clone()).unwrap();
        let select = lists::tabs_asked(read, None, *never_fetched).unwrap();
        let (listed, _) = Tabs::read(store, "pc", league, &select, None, true, now).unwrap();
        let mut ids: Vec<String> = listed.rows.iter().map(|t| t.id.clone()).collect();
        ids.sort();
        assert_eq!(ids, sorted(tabs), "listed: {row}");
        assert_eq!(listed.selected, Some(tabs.len()), "{row}");
        assert_eq!(listed.selected_pages, Some(pages.len()), "{row}");
        for with_pages in [false, true] {
            let request = json!({
                "tabs": filter, "never_fetched": never_fetched, "pages": with_pages,
            });
            let asked = requested(&account, Realm::Pc, league, request, None);
            let plan = opened.compile_requested(&asked, now).unwrap();
            let expected = match with_pages {
                true => sorted(&[*tabs, *pages].concat()),
                false => sorted(tabs),
            };
            assert_eq!(plan_selects(&plan), (expected, vec![]), "refreshed: {row}");
        }
    }

    type Listed<'a> = (&'a str, Value, bool, &'a [&'a str]);
    let characters: &[Listed] = &[
        (
            "Standard",
            json!({ "class": "witch" }),
            false,
            &["s1", "w1", "w2"],
        ),
        (
            "Standard",
            json!({ "not_class": "Witch" }),
            false,
            &["a1", "n1"],
        ),
        (
            "Standard",
            json!({ "class": ["Ranger", "Witch"], "not_name": "w1" }),
            false,
            &["a1", "s1", "w2"],
        ),
        (
            "Standard",
            json!({ "name": "EXILE" }),
            false,
            &["a1", "n1", "s1", "w1", "w2"],
        ),
        (
            "Standard",
            json!({ "name": "exile" }),
            true,
            &["a1", "n1", "w2"],
        ),
        ("Standard", json!({ "name": "x1" }), false, &[]),
        ("Standard", json!({}), true, &["a1", "n1", "w2"]),
        ("Later", json!({ "class": "Witch" }), false, &["l1"]),
    ];
    for (league, filter, never_fetched, ids) in characters {
        let row = format!("{league} {filter} never fetched {never_fetched}");
        let read = serde_json::from_value(filter.clone()).unwrap();
        let select = lists::characters_asked(read, None, *never_fetched).unwrap();
        let rows = store.characters(Some("pc"), Some(league)).unwrap();
        let (pc, at) = (Some("pc"), Some(*league));
        let listed = Characters::of(pc, at, rows, &select, None, true, now);
        let mut found: Vec<String> = listed.rows.iter().map(|c| c.id.clone()).collect();
        found.sort();
        assert_eq!(found, sorted(ids), "listed: {row}");
        assert_eq!(listed.counts.characters, ids.len(), "{row}");
        let request = json!({ "characters": filter, "never_fetched": never_fetched });
        let asked = requested(&account, Realm::Pc, league, request, None);
        let plan = opened.compile_requested(&asked, now).unwrap();
        assert_eq!(
            plan_selects(&plan),
            (vec![], sorted(ids)),
            "refreshed: {row}"
        );
    }
}

/// C240: a request that names no place is answered in the only one the
/// store holds, whatever a stored policy names, and compiles there; a
/// policy row that reads and does not compile, and one that does not read,
/// change neither. A request that is none is refused with no file read.
#[test]
fn c240_a_request_takes_the_stores_place_and_reads_no_policy() {
    let s = scratch();
    let account = profiled(&s.mock);
    let words = |request: Value| serde_json::from_value(request).unwrap();
    let refused = account
        .requested(
            None,
            None,
            words(json!({ "tabs": {}, "older_than": 60, "never_fetched": true })),
            None,
        )
        .unwrap_err();
    assert!(refused.to_string().contains("`older_than`"), "{refused}");
    // none held: the refusal speaks of the store alone
    let refused = account
        .requested(None, None, words(json!({ "tabs": {} })), None)
        .unwrap_err();
    let doc = acquisition_verbs::refusal::document(&refused, &Plain).to_string();
    assert!(!doc.contains("policy"), "{doc}");

    holding(&account, "pc", "Settlers");
    account
        .set_policy(&policy(), Expect::Create, PolicyWrite::Replace)
        .unwrap();
    let row = |value: &str| {
        rusqlite::Connection::open(annotations_path(&s.mock, UUID))
            .unwrap()
            .execute(
                "UPDATE annotations SET value = ?1 WHERE kind = ?2",
                [value, SYNC_POLICY_KIND],
            )
            .unwrap()
    };
    for stored in [None, Some("{\"version\": 99}"), Some("{nope")] {
        if let Some(value) = stored {
            assert_eq!(row(value), 1);
        }
        let asked = account
            .requested(None, None, words(json!({ "tabs": {} })), None)
            .unwrap();
        assert_eq!(
            (asked.realm, asked.league.as_str()),
            (Realm::Pc, "Settlers"),
            "{stored:?}"
        );
        let opened = account.open().unwrap();
        let plan = opened.compile_requested(&asked, 20).unwrap();
        assert_eq!(plan.league, "Settlers", "{stored:?}");
        assert_eq!(
            plan.head.as_ref().map(|h| h.selected),
            Some(2),
            "{stored:?}"
        );
        assert_eq!(plan.basis.policy_revision, None, "{stored:?}");
        // the policy's next plan never follows a request's
        let sent = acquisition_verbs::refresh::Sent::default();
        let next = opened.plan_after(&plan, &sent).unwrap_err().to_string();
        assert!(next.contains("the sync policy did not make"), "{next}");
    }
}

/// C240 and C238 (a next step has one home): what a request's answers
/// offer is the same command, its account, its place and its own budget
/// named: a plan compiled for review, to apply it; an apply or a command
/// that its budget cut, to go on; one that left nothing, no command. A
/// plan file read is applied as that file, and an envelope this build does
/// not read is the request's plan again, never the policy's.
#[test]
fn c240_a_requests_answers_offer_its_own_command() {
    use acquisition_verbs::onward::{self, PlanFrom};
    use acquisition_verbs::refresh::read_plan;
    let s = scratch();
    let account = profiled(&s.mock);
    listed_world(&account);
    let opened = account.open().unwrap();
    let selector = Selector::typed(USER);
    let request = json!({ "tabs": { "not_type": ["MapStash", "UniqueStash"] } });
    let asked = requested(&account, Realm::Pc, "Standard", request.clone(), Some(2));
    let whole = requested(&account, Realm::Pc, "Standard", request, None);
    let cut = opened.compile_requested(&asked, 1_000).unwrap();
    let uncut = opened.compile_requested(&whole, 1_000).unwrap();
    assert_eq!(cut.budget.map(|b| b.left_out), Some(2), "{cut:?}");
    let refresh = |asked: &Requested, plan: bool| Way::Refresh {
        account: selector.clone(),
        asked: Box::new(asked.clone()),
        plan,
    };
    let ways = |said: Vec<onward::Said>| said.into_iter().map(|(way, _)| way).collect::<Vec<_>>();
    let notes = acquisition_plan::PlanNotes::default();
    let planned =
        |plan: &RefreshPlan, from| ways(onward::planned(plan, &notes, Some(&selector), from));
    assert_eq!(planned(&cut, PlanFrom::Compiled), [refresh(&asked, false)]);
    assert_eq!(
        planned(&uncut, PlanFrom::Compiled),
        [refresh(&whole, false)]
    );
    assert!(matches!(
        &planned(&cut, PlanFrom::File("p.json"))[..],
        [Way::RefreshApply { plan: Some(path), .. }] if path == "p.json"
    ));
    assert_eq!(
        ways(onward::applied(&cut, &[], None, &selector)),
        [refresh(&asked, false)]
    );
    assert_eq!(ways(onward::applied(&uncut, &[], None, &selector)), []);
    assert_eq!(
        ways(onward::requested(&asked, 4, &[], &selector)),
        [refresh(&asked, false)]
    );
    assert_eq!(ways(onward::requested(&asked, 0, &[], &selector)), []);

    // submitted and not waited on: its job first, then the command, once
    let submitted = |plan: &RefreshPlan| {
        let answer = Apply::Submitted(acquisition_verbs::Submitted {
            job_id: 7,
            account: UUID.into(),
            requests: plan.actions.len(),
            spent: Vec::new(),
            skipped: acquisition_verbs::Skipped::of(plan),
            left_out: plan.budget.map(|b| b.left_out),
            since: opened.facts.mark().unwrap(),
        });
        ways(onward::apply_answered(plan, &answer, &selector))
    };
    let job = [Way::Job { id: 7 }, Way::Result { id: 7, wait: true }];
    assert_eq!(submitted(&uncut), job);
    assert_eq!(submitted(&cut)[..2], job);
    assert_eq!(submitted(&cut)[2..], [refresh(&asked, false)]);

    let mut envelope = serde_json::to_value(&cut).unwrap();
    envelope["logical_requests"] = json!(0);
    let unread = |envelope: &Value| {
        let fault = read_plan(envelope).unwrap_err();
        ways(acquisition_verbs::refusal::fault_ways(&fault, false))
    };
    assert_eq!(unread(&envelope), [refresh(&asked, true)]);
    envelope["basis"]["request"]["tabs"]["ids"] = json!([]);
    assert_eq!(unread(&envelope), [], "no request to compile again");
}

/// C240 in words, each sentence the verbs make of a request's plan, over
/// [`listed_world`]: the request, its facts, its selection's head, the
/// pages left out a tab, the skips, why a plan holds nothing, and what a
/// budget leaves, spent or not. None speaks of a policy or of what one covers.
/// The golden is `tests/fixtures/request_words.txt`; regenerate it with
/// `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-verbs c240`.
#[test]
fn c240_a_requests_plan_is_said_in_its_own_words() {
    use acquisition_verbs::words;
    let s = scratch();
    let account = profiled(&s.mock);
    listed_world(&account);
    let opened = account.open().unwrap();
    let now = 7_400;
    let mut told = String::new();
    for request in [
        json!({ "tabs": {} }),
        json!({ "tabs": { "type": "MapStash" }, "pages": true, "older_than": 3_600 }),
        json!({ "tabs": { "not_type": ["MapStash", "UniqueStash"], "name": "a" } }),
        json!({ "tabs": { "ids": ["t1", "nope"] }, "never_fetched": true }),
        json!({ "tabs": { "type": "MapStash" }, "never_fetched": true }),
        json!({ "tabs": { "name": "sale" }, "older_than": 86_400 }),
        json!({ "tabs": { "folder": "nothing so named" }, "never_fetched": true }),
        json!({ "characters": { "class": "Witch" }, "older_than": 5_400 }),
        json!({ "tabs": {}, "characters": { "ids": ["w1"] }, "never_fetched": true }),
    ] {
        let said = request.to_string();
        let asked = requested(&account, Realm::Pc, "Standard", request, None);
        let plan = opened.compile_requested(&asked, now).unwrap();
        told += &format!("== {said}\n{}\n", words::request_said(&asked.request));
        told += &words::facts_line(&plan, now);
        told += &format!("{}\n", words::head_said(&plan).unwrap());
        told += &words::pages_left_out_said(&plan, false, Some("--pages"));
        told += &words::render_skips(&plan, false, None);
        told += &words::render_skips(&plan, true, Some("the plan"));
        if plan.actions.is_empty() {
            told += &format!(
                "-- applied\n{}",
                words::render_nothing_to_do(&plan, now, true)
            );
            told += &format!(
                "-- applied an hour on\n{}",
                words::render_nothing_to_do(&plan, now + 3_600, false)
            );
        }
        told += "\n";
    }
    // totals no store holds, as an edited plan file can say, saturate
    let every = requested(&account, Realm::Pc, "Standard", json!({ "tabs": {} }), None);
    let mut edited = opened.compile_requested(&every, now).unwrap();
    assert!(edited.pages_left_out.len() > 1, "{edited:?}");
    for tab in &mut edited.pages_left_out {
        (tab.pages, tab.items) = (u64::MAX, i64::MAX);
    }
    let said = words::pages_left_out_said(&edited, false, None);
    let most = format!("pages left out: {0} pages, {0} items", i64::MAX);
    assert!(said.starts_with(&most), "{said}");
    let three = std::num::NonZeroU64::new(3).unwrap();
    for (title, spent) in [
        ("a budget spent", Some(three)),
        ("a budget not spent", None),
    ] {
        told += &format!("== {title}\n");
        for (left, command) in [(4, Some("the command")), (1, None)] {
            let said = words::request_left_said(left, spent, command).unwrap();
            assert_eq!(said.contains("budget"), spent.is_some(), "{said}");
            told += &format!("{said}\n");
        }
        assert_eq!(words::request_left_said(0, spent, None), None);
    }

    assert!(
        !told.contains("policy") && !told.contains("covered"),
        "{told}"
    );
    // the never fetched leave out the map tab's page that was fetched
    for fact in [
        "8 items by GGG's count",
        "Maps: 1 page, 5 items",
        "never fetched",
        "1h",
        "nope",
    ] {
        assert!(told.contains(fact), "{fact}: {told}");
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/request_words.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &told).unwrap();
    }
    assert_eq!(told, std::fs::read_to_string(&path).unwrap_or_default());
}
