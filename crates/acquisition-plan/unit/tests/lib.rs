use super::*;
use acquisition_store::{Annotations, Endpoint, FactsWriter, Fetched, SYNC_POLICY_KIND, Store};

fn item(id: &str) -> Value {
    json!({ "id": id, "name": "Foo", "typeLine": "Imperial Bow", "baseType": "Imperial Bow", "x": 0, "y": 0 })
}

/// The policy written over the row at `expected_revision`, read and checked
/// as `Account::set_policy` reads it.
fn put_sync_policy(
    a: &mut Annotations,
    value: &Value,
    expected_revision: Option<i64>,
    write: PolicyWrite,
    provenance: &Provenance,
) -> Result<AnnotationRow, PutPolicyError> {
    let prior = expected_revision
        .map(|r| a.at_revision(SYNC_POLICY_SCOPE, SYNC_POLICY_KEY, SYNC_POLICY_KIND, r))
        .transpose()
        .map_err(PutPolicyError::Store)?;
    super::put_sync_policy(a, value, prior.as_ref(), write, provenance)
}

/// A store with its account identity on record, as every real store's
/// is after one login.
fn store() -> FactsWriter {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": "u-1", "name": "tom" }),
        1,
    )
    .unwrap();
    s
}

fn list(s: &mut FactsWriter, stashes: Value, at: i64) {
    s.record(
        &Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        &json!({ "league": "Standard" }),
        200,
        &json!({ "stashes": stashes }),
        at,
    )
    .unwrap();
}

fn fetch(s: &mut FactsWriter, stash: Value, at: i64) {
    let id = stash["id"].as_str().unwrap().to_string();
    s.record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id,
            sub: None,
        },
        &json!({ "league": "Standard" }),
        200,
        &json!({ "stash": stash }),
        at,
    )
    .unwrap();
}

fn policy(value: Value) -> SyncPolicy {
    SyncPolicy::from_value(&value).unwrap()
}

fn all_policy_value(max_age_seconds: u32) -> Value {
    json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": max_age_seconds } } } }
    })
}

fn snapshot(s: &Store) -> RefreshSnapshot {
    let a = Annotations::open_memory_for("u-1").unwrap();
    s.refresh_snapshot("pc", "Standard", &a).unwrap()
}

/// Snapshot with `policy` installed as the stored sync-policy row —
/// the only way plans are made: from stored intent, at its revision.
fn snapshot_with(s: &Store, policy: &Value) -> RefreshSnapshot {
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    store_policy(&mut a, policy);
    s.refresh_snapshot("pc", "Standard", &a).unwrap()
}

/// The provenance every test write carries.
fn via_test() -> Provenance {
    Provenance::via("test")
}

/// Land `policy` as the stored sync-policy row through the typed door
/// — the only door there is.
fn store_policy(a: &mut Annotations, policy: &Value) -> AnnotationRow {
    a.put::<SyncPolicy>(
        SYNC_POLICY_SCOPE,
        SYNC_POLICY_KEY,
        policy,
        None,
        &via_test(),
    )
    .unwrap()
}

fn plan(s: &Store, policy: &Value, now: i64) -> RefreshPlan {
    plan_refresh("mock", &snapshot_with(s, policy), now, None).unwrap()
}

/// C36 (the sync policy; retired, its rule and reason are this
/// comment): the sync policy is the first annotation, a per-account
/// declaration of desired coverage and freshness, compiled by the
/// frontend's planner into minimal requests. It is not a scheduler (C34,
/// the daemon runs no schedule). A `metadata.items` count can prove a tab
/// changed, never that it did not. A `policy set` replaces only the
/// realms it names, and a realm named with no leagues is dropped;
/// `--replace` (MCP `replace`) replaces the whole; `policy clear` (MCP
/// `policy_clear`) leaves none, as before the first write; the MCP names
/// the revision it replaces or clears (C52, no blind replace). The
/// C++ app's tracked set and its clean refresh describe this one object.
/// This file holds the strict parse (this test: a value that half-parses
/// never lands), minimal requests under the window
/// (`fresh_facts_compile_to_an_empty_plan_that_still_cites_its_basis`,
/// `staleness_forces_fetches_and_a_stale_listing_relists`), the count
/// (`a_disagreeing_count_proves_change_and_an_agreeing_one_proves_nothing`)
/// and the write kinds (`a_poe2_policy_set_alone_leaves_the_pc_policy_standing`,
/// `a_first_merge_drops_a_realm_named_with_no_leagues`);
/// `acquisition-cli/tests/plan_json.rs` holds them through `policy set`
/// and `--replace`, `acquisition-mcp/tests/plan_loop.rs` through the MCP
/// tool, `replace` and the revision it names.
#[test]
fn the_policy_parses_strictly_and_versions_are_refused_not_guessed() {
    // The valid shapes: "all" and an explicit id list.
    let p = policy(json!({
        "version": 3,
        "realms": { "pc": { "leagues": {
            "Standard": { "tabs": "all", "max_age_seconds": 3600 },
            "Hardcore": { "tabs": ["t1", "s1"], "max_age_seconds": 60 },
        } } }
    }));
    assert_eq!(p.version, SYNC_POLICY_VERSION);
    let pc = &p.realms[&Realm::Pc].leagues;
    assert_eq!(pc["Standard"].tabs, Some(Selection::All));
    assert_eq!(
        pc["Hardcore"].tabs,
        Some(Selection::Ids(vec!["t1".into(), "s1".into()]))
    );
    // Leagues under each realm.
    let v2 = policy(json!({
        "version": 3,
        "realms": {
            "pc": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 3600 } } },
            "xbox": { "leagues": { "Standard": { "tabs": ["x1"], "max_age_seconds": 60 } } },
        }
    }));
    assert_eq!(
        v2.realms[&Realm::Xbox].leagues["Standard"].tabs,
        Some(Selection::Ids(vec!["x1".into()]))
    );
    // Tabs under poe2 name a URL shape the stash endpoints do not
    // have (PoE1 only): a parse error, never a request.
    let err = SyncPolicy::from_value(&json!({
            "version": 3,
            "realms": { "poe2": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 60 } } } }
        }))
        .unwrap_err();
    assert!(err.to_string().contains("poe2"), "{err}");
    // An unknown realm key, leagues outside a realm, and a stray
    // top-level field are all malformed — the strict parse holds the
    // top level too.
    for bad in [
        json!({ "version": 3, "realms": { "ps5": { "leagues": {} } } }),
        json!({ "version": 3, "leagues": {} }),
        json!({ "version": 3, "realms": {}, "typo": true }),
        json!({ "version": 3, "realms": {}, "leagues": {} }),
    ] {
        let err = SyncPolicy::from_value(&bad).unwrap_err();
        assert!(
            matches!(err, PlanError::MalformedPolicy { .. }),
            "{bad}: {err}"
        );
    }
    // A typo'd field is malformed, never silently ignored — the policy
    // is intent, and intent that half-parses is worse than an error.
    let err = SyncPolicy::from_value(&json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": "all", "max_age_secs": 60 } } } }
    }))
    .unwrap_err();
    assert!(matches!(err, PlanError::MalformedPolicy { .. }), "{err}");
    // So is a selection word that isn't "all", and a missing version.
    let err = SyncPolicy::from_value(&json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": "everything", "max_age_seconds": 60 } } } }
    }))
    .unwrap_err();
    assert!(matches!(err, PlanError::MalformedPolicy { .. }), "{err}");
    let err = SyncPolicy::from_value(&json!({ "leagues": {} })).unwrap_err();
    assert!(matches!(err, PlanError::MalformedPolicy { .. }), "{err}");
    // An older version is refused with its remedy, whatever its shape:
    // never upgraded (C66).
    for older in [
        json!({ "version": 1, "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 60 } } }),
        json!({ "version": 2, "realms": { "pc": { "leagues": { "Standard": {
            "tabs": "all", "max_age_seconds": 60 } } } } }),
    ] {
        let err = SyncPolicy::from_value(&older).unwrap_err();
        // the words whole: the version, the floor and the remedy, and no
        // claim on where the value came from (a release stored one too)
        let v = older["version"].as_i64().unwrap();
        assert_eq!(
            err,
            PlanError::MalformedPolicy {
                detail: format!(
                    "sync policy declares version {v}, older than this build's v3, which \
                     reads no older one: write the whole policy again (`replace`)"
                )
            },
            "{older}"
        );
    }
    // A newer version is refused as such — checked before the shape,
    // so a v3 policy with v3 fields is not misreported as a typo.
    let err = SyncPolicy::from_value(&json!({
        "version": 4,
        "realms": {},
        "some_v4_field": true
    }))
    .unwrap_err();
    assert_eq!(
        err,
        PlanError::PolicyVersionUnsupported {
            found: 4,
            supported: 3
        }
    );
    // The policy round-trips: what a frontend writes is inspectable.
    let back: SyncPolicy = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
    assert_eq!(back, p);
}

/// C66 — the policy through the store's generic: a v3 value must
/// re-serialize to exactly what was read, so the spellings the parse
/// normalizes away (`tabs: []` beside a facet that names work,
/// `characters: null`) are refused naming the path, never stored as a
/// second spelling of one intent; an older stamp is refused and never
/// lands. The owner's stored row (both facets, an id list, v3) is
/// canonical and unaffected.
#[test]
fn c66_a_current_schema_policy_must_be_canonical_and_older_ones_are_refused() {
    let canonical = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": {
            "characters": "all", "max_age_seconds": 3600, "tabs": ["5ba2e1880a", "421496994e"]
        } } } } });
    let p = SyncPolicy::from_value(&canonical).unwrap();
    assert_eq!(serde_json::to_value(&p).unwrap(), canonical);
    for (bad, path) in [
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": {
                    "tabs": [], "characters": "all", "max_age_seconds": 60 } } } } }),
            "/realms/pc/leagues/Standard/tabs",
        ),
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": {
                    "tabs": "all", "characters": null, "max_age_seconds": 60 } } } } }),
            "/realms/pc/leagues/Standard/characters",
        ),
    ] {
        let err = SyncPolicy::from_value(&bad).unwrap_err();
        assert!(
            matches!(&err, PlanError::MalformedPolicy { detail }
                    if detail.contains("canonical") && detail.contains(path)),
            "{bad}: {err}"
        );
        let mut a = Annotations::open_memory_for("u-1").unwrap();
        assert!(put_sync_policy(&mut a, &bad, None, PolicyWrite::Replace, &via_test()).is_err());
        assert!(a.get("account", "", SYNC_POLICY_KIND).unwrap().is_none());
    }
    // A v2 value is refused at the write door, and nothing lands.
    let v2 = json!({ "version": 2, "realms": { "pc": { "leagues": { "Standard": {
            "tabs": "all", "max_age_seconds": 60 } } } } });
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    let err = put_sync_policy(&mut a, &v2, None, PolicyWrite::Replace, &via_test()).unwrap_err();
    assert!(matches!(err, PutPolicyError::Invalid(_)), "{err}");
    assert!(a.get("account", "", SYNC_POLICY_KIND).unwrap().is_none());
}

#[test]
fn no_policy_and_uncovered_league_are_distinct_structured_errors() {
    let s = store();
    // No sync-policy row: nothing declared, nothing to compile.
    let err = plan_refresh("mock", &snapshot(&s), 1000, None).unwrap_err();
    assert_eq!(err, PlanError::NoSyncPolicy);
    // A policy that does not name the league authorizes nothing there.
    let hc_only = json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Hardcore": { "tabs": "all", "max_age_seconds": 60 } } } }
    });
    let err = plan_refresh("mock", &snapshot_with(&s, &hc_only), 1000, None).unwrap_err();
    assert_eq!(
        err,
        PlanError::LeagueNotCovered {
            realm: Realm::Pc,
            league: "Standard".into(),
            covered: vec!["Hardcore".into()],
        }
    );
    // Coverage is per (realm, league): Standard on xbox does not cover
    // Standard on pc.
    let xbox_only = json!({
        "version": 3,
        "realms": { "xbox": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 60 } } } }
    });
    let err = plan_refresh("mock", &snapshot_with(&s, &xbox_only), 1000, None).unwrap_err();
    assert!(
        matches!(
            err,
            PlanError::LeagueNotCovered {
                realm: Realm::Pc,
                ..
            }
        ),
        "{err}"
    );
    // A stored policy row a newer build wrote surfaces its version,
    // and the version gate is not bypassable by deserializing the
    // type directly instead of calling from_value. This build's own
    // write door refuses a v4 value (C66), so the row is placed on the
    // snapshot by hand, as a newer build would have stored it.
    let v4 = json!({ "version": 4, "realms": {} });
    let mut newer = snapshot(&s);
    newer.policy = Some(AnnotationRow {
        scope: SYNC_POLICY_SCOPE.into(),
        key: SYNC_POLICY_KEY.into(),
        kind: SYNC_POLICY_KIND.into(),
        value: v4.clone(),
        revision: 1,
        created_at: 1,
        created_at_age: None,
        updated_at: 1,
        updated_at_age: None,
        written_via: "future-build".into(),
        actor: None,
    });
    let err = plan_refresh("mock", &newer, 1000, None).unwrap_err();
    assert_eq!(
        err,
        PlanError::PolicyVersionUnsupported {
            found: 4,
            supported: 3
        }
    );
    let err = serde_json::from_value::<SyncPolicy>(v4).unwrap_err();
    assert!(err.to_string().contains("version 4"), "{err}");
}

/// C38 — plans act only on facts on record: without a listing basis the plan has no membership authority, and discovery waits for the next plan.
#[test]
fn a_never_listed_league_plans_the_listing_alone() {
    let mut s = store();
    // A tab on record from a direct fetch, stale by any window — and
    // still not fetched: with no listing basis the plan has no
    // membership authority, so the listing goes alone and the tab is
    // reported as waiting (C38).
    fetch(
        &mut s,
        json!({ "id": "x1", "name": "Fetched", "type": "PremiumStash", "items": [item("i1")] }),
        10,
    );
    let plan = plan(&s, &all_policy_value(3600), 100_000);
    assert_eq!(
        plan.actions,
        vec![RefreshAction::ListStashes {
            realm: Realm::Pc,
            league: "Standard".into(),
            reason: ListingReason::NeverListed,
        }]
    );
    assert_eq!(
        plan.skipped_tabs,
        vec![SkippedTab {
            id: "x1".into(),
            name: "Fetched".into(),
            reason: SkipReason::AwaitingListing,
        }]
    );
    assert_eq!(plan.basis.stash_listing, None);
    assert_eq!(plan.logical_requests, 1);
    assert_eq!((plan.wire_sends.min, plan.wire_sends.max), (1, 3));
    assert_eq!(plan.wire_sends.prerequisites.len(), 2);
}

/// C36 — coverage plus freshness compile to minimal requests (here none); C38 — the envelope carries provider, uuid, operation, schema stamp, fact basis and the policy revision even when empty.
///
/// C77 (freshness at compile; retired, its rule and reason are this
/// comment): freshness is judged at compile time against the window, and
/// a plan does not pre-fetch what is fresh at compile; a later replan
/// that refetches facts which aged past the window during a long cycle
/// is correct, not a fault. An offline plan has no honest estimate of
/// its cycle, and a handle "fresh as of every run" is the C++ app's
/// model, which the sync policy replaced (C36). So the same facts
/// compiled a cycle later, past the window, fetch the tab the first
/// compile skipped.
#[test]
fn fresh_facts_compile_to_an_empty_plan_that_still_cites_its_basis() {
    let mut s = store();
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [item("i1")] }),
        1010,
    );
    let row = store_policy(
        &mut a,
        &json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 3600 } } } } }),
    );
    let snap = s.refresh_snapshot("pc", "Standard", &a).unwrap();
    let plan = plan_refresh("mock", &snap, 1100, None).unwrap();
    assert!(plan.actions.is_empty());
    assert_eq!(plan.logical_requests, 0);
    assert_eq!((plan.wire_sends.min, plan.wire_sends.max), (0, 0));
    assert!(plan.wire_sends.prerequisites.is_empty());
    // The plan shows its reasoning: the fresh tab is named as skipped.
    assert_eq!(
        plan.skipped_tabs,
        vec![SkippedTab {
            id: "t1".into(),
            name: "One".into(),
            reason: SkipReason::Fresh { age_seconds: 90 },
        }]
    );
    // And its basis: uuid, provider, listing row, policy revision.
    assert_eq!(plan.account_uuid, "u-1");
    assert_eq!(plan.provider, "mock");
    assert_eq!(plan.basis.stash_listing, snap.stash_listing);
    assert_eq!(plan.basis.policy_revision, Some(row.revision));
    assert_eq!(plan.basis.snapshot_taken_at, snap.taken_at);
    assert_eq!(plan.plan_schema, REFRESH_PLAN_SCHEMA);
    assert_eq!(plan.operation, "refresh");
    // C77: the fresh fact is not pre-fetched at T; the same snapshot
    // compiled at T + a cycle that outlasts the window (the tab fetched
    // at 1010, its window 3600) fetches it, the replan correct
    let later = plan_refresh("mock", &snap, 1010 + 3600 + 1, None).unwrap();
    assert!(
        later.actions.iter().any(|a| matches!(
            a,
            RefreshAction::FetchTab { id, .. } if id == "t1"
        )),
        "{:?}",
        later.actions
    );
    assert!(later.skipped_tabs.is_empty(), "{:?}", later.skipped_tabs);
}

/// C36 — the policy's window, not a schedule, decides what is fetched.
#[test]
fn staleness_forces_fetches_and_a_stale_listing_relists() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
        ]),
        1000,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [item("i1")] }),
        1010,
    );
    // At t=5000 with a 3600s window: the listing (age 4000) is stale,
    // t1 (age 3990) is stale, t2 was never fetched, and goes before it
    // (C42, the order).
    let edge = plan(&s, &all_policy_value(4000), 5000);
    let plan = plan(&s, &all_policy_value(3600), 5000);
    assert_eq!(
        plan.actions,
        vec![
            RefreshAction::ListStashes {
                realm: Realm::Pc,
                league: "Standard".into(),
                reason: ListingReason::Stale { age_seconds: 4000 },
            },
            RefreshAction::FetchTab {
                realm: Realm::Pc,
                league: "Standard".into(),
                id: "t2".into(),
                name: "Two".into(),
                tab_type: "PremiumStash".into(),
                reason: FetchReason::NeverFetched,
            },
            RefreshAction::FetchTab {
                realm: Realm::Pc,
                league: "Standard".into(),
                id: "t1".into(),
                name: "One".into(),
                tab_type: "PremiumStash".into(),
                reason: FetchReason::Stale { age_seconds: 3990 },
            },
        ]
    );
    assert_eq!(plan.logical_requests, 3);
    assert_eq!((plan.wire_sends.min, plan.wire_sends.max), (3, 9));
    // An age equal to the window is inside it: under a 4000s window the
    // listing (age 4000) and t1 (age 3990) are fresh, and only t2 is due.
    assert_eq!(edge.actions, plan.actions[1..2]);
}

/// C36 — `metadata.items` counts are heuristic evidence: they prove a tab changed, never that it didn't.
#[test]
fn a_disagreeing_count_proves_change_and_an_agreeing_one_proves_nothing() {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 }]),
        1000,
    );
    // Fetching the map tab lands the substash stub (metadata.items 2),
    // then the substash itself is fetched and holds one item.
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 2, "map": { "name": "Tier 16" } } } ] }),
        1010,
    );
    s.record(
            &Endpoint::Stash { realm: "pc".into(),
                league: "Standard".into(),
                id: "m1".into(),
                sub: Some("s1".into()),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "s1", "name": "", "type": "MapStash", "parent": "m1", "items": [item("map1")] } }),
            1020,
        )
        .unwrap();
    // Everything is fresh at t=1100 — the stub's count (2 vs 1 held)
    // predates our fetch, so it proves nothing.
    let quiet = plan(&s, &all_policy_value(3600), 1100);
    assert!(quiet.actions.is_empty(), "{:?}", quiet.actions);
    // Re-fetching the parent stamps a newer stub whose count disagrees
    // with what we hold: proof of change, fetched though fresh by age —
    // and under the parent, as a substash.
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 3, "map": { "name": "Tier 16" } } } ] }),
        1050,
    );
    let changed = plan(&s, &all_policy_value(3600), 1100);
    assert_eq!(
        changed.actions,
        vec![RefreshAction::FetchSubstash {
            realm: Realm::Pc,
            league: "Standard".into(),
            parent: "m1".into(),
            id: "s1".into(),
            name: "".into(),
            tab_type: "MapStash".into(),
            reason: FetchReason::ListedCountDisagrees { listed: 3, held: 1 },
        }]
    );
    // An agreeing count proves nothing either way. A newer stub now
    // counts what we hold (1 and 1): inside the window nothing is
    // fetched for it, and past the window it cannot skip the stale
    // fetch — the heuristic proves change, never freshness.
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 1, "map": { "name": "Tier 16" } } } ] }),
        1060,
    );
    let agreeing = plan(&s, &all_policy_value(3600), 1100);
    assert!(agreeing.actions.is_empty(), "{:?}", agreeing.actions);
    let stale = plan(&s, &all_policy_value(3600), 9000);
    assert!(stale.actions.iter().any(|a| matches!(
        a,
        RefreshAction::FetchSubstash { id, reason: FetchReason::Stale { .. }, .. } if id == "s1"
    )));
}

#[test]
fn an_orphaned_substash_is_skipped_never_rendered_by_the_wrong_path() {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 }]),
        1000,
    );
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 2 } } ] }),
        1010,
    );
    // A later listing retires m1; the store keeps the never-listed
    // substash row, whose recorded parent is now off the record. A
    // fetch by its own id would hit /stash/{league}/s1 — the wrong
    // endpoint — so the plan reports it instead of guessing.
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        2000,
    );
    let plan = plan(&s, &all_policy_value(3600), 2100);
    assert!(
        !plan
            .actions
            .iter()
            .any(|a| matches!(a, RefreshAction::FetchTab { id, .. } if id == "s1")),
        "orphaned substash must not become a top-level fetch: {:?}",
        plan.actions
    );
    assert!(
        plan.skipped_tabs.contains(&SkippedTab {
            id: "s1".into(),
            name: "".into(),
            reason: SkipReason::OrphanedParent {
                parent: "m1".into()
            },
        }),
        "{:?}",
        plan.skipped_tabs
    );
}

#[test]
fn corrupt_store_timestamps_read_as_stale_never_panic_or_wrap() {
    let mut s = store();
    // Absurd timestamps a damaged file could hold: pre-fix, the age
    // subtraction overflowed (panic in debug, wrap-to-fresh in
    // release). They must saturate into "very stale".
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        i64::MIN,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [] }),
        i64::MIN,
    );
    let plan = plan(&s, &all_policy_value(3600), 100);
    assert!(matches!(
        plan.actions[0],
        RefreshAction::ListStashes {
            realm: Realm::Pc,
            reason: ListingReason::Stale {
                age_seconds: i64::MAX
            },
            ..
        }
    ));
    assert!(plan.actions.iter().any(|a| matches!(
            a,
            RefreshAction::FetchTab { id, reason: FetchReason::Stale { age_seconds: i64::MAX }, .. } if id == "t1"
        )));
}

fn ids_policy_value(ids: &[&str], max_age_seconds: u32) -> Value {
    json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": ids, "max_age_seconds": max_age_seconds } } } }
    })
}

/// C37 (a tab id covers its children; retired, its rule and reason are
/// this comment): a tab id in the sync policy covers that tab and its
/// children. A map or unique tab's substashes are planned once their
/// stubs are on record, the cycle after the parent's first fetch; a
/// folder's children at once; a stub counting 0 over no item the store
/// holds is skipped with a named reason. The intent behind naming a map tab is its contents, and an
/// exact id match would leave its substashes uncovered. This test holds
/// a map tab and a unique tab, the next one a folder.
#[test]
fn a_named_map_tab_covers_its_substashes_the_cycle_after_its_first_fetch() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 },
            { "id": "t1", "name": "Other", "type": "PremiumStash", "index": 1 },
        ]),
        1000,
    );
    let policy = ids_policy_value(&["m1"], 3600);
    // Cycle 1: the parent alone — no stubs are on record yet, and a
    // plan never expands itself (binding). t1 is outside the policy.
    let plan1 = plan(&s, &policy, 1100);
    assert_eq!(
        plan1.actions,
        vec![RefreshAction::FetchTab {
            realm: Realm::Pc,
            league: "Standard".into(),
            id: "m1".into(),
            name: "Maps".into(),
            tab_type: "MapStash".into(),
            reason: FetchReason::NeverFetched,
        }]
    );
    // The parent's fetch lands two stubs: one with items, one empty.
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 2, "map": { "name": "Tier 16" } } },
                { "id": "s0", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 0, "map": { "name": "Tier 1" } } } ] }),
        1100,
    );
    // Cycle 2: the same policy now covers the substashes through their
    // parent; the empty stub is skipped with its reason, the parent is
    // fresh.
    let plan2 = plan(&s, &policy, 1200);
    assert_eq!(
        plan2.actions,
        vec![RefreshAction::FetchSubstash {
            realm: Realm::Pc,
            league: "Standard".into(),
            parent: "m1".into(),
            id: "s1".into(),
            name: "".into(),
            tab_type: "MapStash".into(),
            reason: FetchReason::NeverFetched,
        }]
    );
    assert_eq!(
        plan2.skipped_tabs,
        vec![
            SkippedTab {
                id: "m1".into(),
                name: "Maps".into(),
                reason: SkipReason::Fresh { age_seconds: 100 },
            },
            SkippedTab {
                id: "s0".into(),
                name: "".into(),
                reason: SkipReason::EmptyStub,
            },
        ]
    );
    // The new skip kind travels through the strict wire parse.
    let round = RefreshPlan::from_value(&serde_json::to_value(&plan2).unwrap()).unwrap();
    assert_eq!(round, plan2);
    // A child named directly is covered as before.
    let direct = plan(&s, &ids_policy_value(&["s1"], 3600), 1200);
    assert_eq!(direct.actions, plan2.actions);
    assert!(direct.skipped_tabs.is_empty());
    // An empty stub that nevertheless holds items (a stale 0 against a
    // real fetch) is not "empty": the disagreement arm decides.
    let mut s2 = store();
    list(
        &mut s2,
        json!([{ "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 }]),
        1000,
    );
    fetch(
        &mut s2,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s0", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 1 } } ] }),
        1100,
    );
    s2.record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "m1".into(),
            sub: Some("s0".into()),
        },
        &json!({ "league": "Standard" }),
        200,
        &json!({ "stash": { "id": "s0", "name": "", "type": "MapStash", "parent": "m1",
                                "metadata": { "items": 1 }, "items": [item("x")] } }),
        1110,
    )
    .unwrap();
    fetch(
        &mut s2,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s0", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 0 } } ] }),
        1120,
    );
    let p = plan(&s2, &ids_policy_value(&["m1"], 3600), 1200);
    assert!(
        matches!(
            p.actions.as_slice(),
            [RefreshAction::FetchSubstash { id, reason: FetchReason::ListedCountDisagrees { listed: 0, held: 1 }, .. }] if id == "s0"
        ),
        "{:?}",
        p.actions
    );
    // A unique tab is a map tab's kind: its pages wait for its first
    // fetch, and an empty page is skipped with its reason.
    let mut s3 = store();
    list(
        &mut s3,
        json!([{ "id": "u1", "name": "Uniques", "type": "UniqueStash", "index": 0 }]),
        1000,
    );
    let uniques = ids_policy_value(&["u1"], 3600);
    let first = plan(&s3, &uniques, 1100);
    assert!(
        matches!(first.actions.as_slice(), [RefreshAction::FetchTab { id, .. }] if id == "u1"),
        "{:?}",
        first.actions
    );
    fetch(
        &mut s3,
        json!({ "id": "u1", "name": "Uniques", "type": "UniqueStash", "items": [], "children": [
                { "id": "b1", "name": "Belts", "type": "UniqueStash", "parent": "u1",
                  "metadata": { "items": 2 } },
                { "id": "b0", "name": "Rings", "type": "UniqueStash", "parent": "u1",
                  "metadata": { "items": 0 } } ] }),
        1100,
    );
    let next = plan(&s3, &uniques, 1200);
    assert!(
        matches!(next.actions.as_slice(), [RefreshAction::FetchSubstash { parent, id, .. }] if parent == "u1" && id == "b1"),
        "{:?}",
        next.actions
    );
    assert!(
        next.skipped_tabs
            .iter()
            .any(|t| t.id == "b0" && t.reason == SkipReason::EmptyStub),
        "{:?}",
        next.skipped_tabs
    );
}

/// C37 — a folder's children are covered at once, since the listing carries them.
#[test]
fn a_named_folder_covers_its_children_at_once() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "f1", "name": "Folder", "type": "Folder", "index": 0,
              "children": [ { "id": "c1", "name": "In folder", "type": "PremiumStash", "index": 1 } ] },
            { "id": "t1", "name": "Other", "type": "PremiumStash", "index": 2 },
        ]),
        1000,
    );
    // Folder children are in the listing, so naming the folder plans
    // them in the same cycle; the folder itself is skipped as before
    // and t1 stays outside the policy.
    let plan = plan(&s, &ids_policy_value(&["f1"], 3600), 1100);
    assert_eq!(
        plan.actions,
        vec![RefreshAction::FetchTab {
            realm: Realm::Pc,
            league: "Standard".into(),
            id: "c1".into(),
            name: "In folder".into(),
            tab_type: "PremiumStash".into(),
            reason: FetchReason::NeverFetched,
        }]
    );
    assert_eq!(
        plan.skipped_tabs,
        vec![SkippedTab {
            id: "f1".into(),
            name: "Folder".into(),
            reason: SkipReason::Folder,
        }]
    );
    assert!(plan.unknown_tabs.is_empty());
}

#[test]
fn folders_are_never_fetched_and_their_children_go_by_own_id() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "f1", "name": "Folder", "type": "Folder", "index": 0,
              "children": [ { "id": "c1", "name": "In folder", "type": "PremiumStash", "index": 1 } ] },
        ]),
        1000,
    );
    let plan = plan(&s, &all_policy_value(3600), 1100);
    // The folder is skipped with its reason; the child is a plain tab
    // fetch by its own id (folders group, they don't contain).
    assert_eq!(
        plan.actions,
        vec![RefreshAction::FetchTab {
            realm: Realm::Pc,
            league: "Standard".into(),
            id: "c1".into(),
            name: "In folder".into(),
            tab_type: "PremiumStash".into(),
            reason: FetchReason::NeverFetched,
        }]
    );
    assert_eq!(
        plan.skipped_tabs,
        vec![SkippedTab {
            id: "f1".into(),
            name: "Folder".into(),
            reason: SkipReason::Folder,
        }]
    );
}

/// C38 — never an unreviewed addition: an id the facts lack is reported, not fetched.
#[test]
fn ids_the_facts_do_not_know_are_reported_never_invented() {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let p = json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": ["t1", "ghost"], "max_age_seconds": 3600 } } } }
    });
    let plan = plan(&s, &p, 1100);
    // The known tab gets its action; the vanished (or mistyped) id is
    // reported, and no action names it (C38: reported skipped).
    assert_eq!(plan.actions.len(), 1);
    assert!(matches!(
        &plan.actions[0],
        RefreshAction::FetchTab { id, .. } if id == "t1"
    ));
    assert_eq!(plan.unknown_tabs, vec!["ghost".to_string()]);
}

/// C43 — a plan's actions render as the daemon's own `(kind, params)` tuples, and a fetch never fans out.
#[test]
fn actions_decode_through_the_stores_job_vocabulary_decoder() {
    // Not literals-vs-literals: `Endpoint::from_job` is the store's
    // production decoder of the daemon's job vocabulary (it is what
    // `Daemon::record` classifies through), so a vocabulary change
    // that moves the store breaks this test even if this crate's
    // strings were left behind.
    let listing = RefreshAction::ListStashes {
        realm: Realm::Pc,
        league: "Standard".into(),
        reason: ListingReason::NeverListed,
    };
    let (kind, params) = listing.job();
    assert_eq!(
        Endpoint::from_job(kind, &params),
        Some(Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into()
        })
    );
    let tab = RefreshAction::FetchTab {
        realm: Realm::Pc,
        league: "Standard".into(),
        id: "t1".into(),
        name: "One".into(),
        tab_type: "PremiumStash".into(),
        reason: FetchReason::NeverFetched,
    };
    let (kind, params) = tab.job();
    assert_eq!(
        Endpoint::from_job(kind, &params),
        Some(Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "t1".into(),
            sub: None,
        })
    );
    // `deep` is not part of the endpoint; assert it separately — a
    // plan's fetch must never fan out (C38).
    assert_eq!(params["deep"], json!(false));
    let substash = RefreshAction::FetchSubstash {
        realm: Realm::Pc,
        league: "Standard".into(),
        parent: "m1".into(),
        id: "s1".into(),
        name: "".into(),
        tab_type: "MapStash".into(),
        reason: FetchReason::NeverFetched,
    };
    let (kind, params) = substash.job();
    assert_eq!(
        Endpoint::from_job(kind, &params),
        Some(Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "m1".into(),
            sub: Some("s1".into()),
        })
    );
    assert_eq!(params["deep"], json!(false));
}

/// C38 — applying exactly the listed actions satisfies the plan (the offline half of the loop).
#[test]
fn applying_a_plans_actions_through_the_store_satisfies_the_plan() {
    // The offline half of apply: each action's job tuple, decoded by
    // the store's own vocabulary and recorded, produces facts that
    // the next plan finds fresh. If job() rendered anything the
    // record pipeline does not recognize as the planned tab, the
    // replan would still want work.
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let p = all_policy_value(3600);
    let first = plan(&s, &p, 8000);
    assert_eq!(first.logical_requests, 2, "{:?}", first.actions);
    for action in &first.actions {
        let (kind, params) = action.job();
        let endpoint = Endpoint::from_job(kind, &params).unwrap();
        let body = match action {
            RefreshAction::ListStashes { .. } => {
                json!({ "stashes": [ { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 } ] })
            }
            _ => {
                json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": [item("i1")] } })
            }
        };
        s.record(&endpoint, &params, 200, &body, 8000).unwrap();
    }
    let second = plan(&s, &p, 8000);
    assert!(second.actions.is_empty(), "{:?}", second.actions);
}

/// C38 — a Plan is serializable and immutable: what crosses a socket or lands in a journal parses back equal.
#[test]
fn the_plan_round_trips_through_serde_unchanged() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            { "id": "f1", "name": "Folder", "type": "Folder", "index": 1,
              "children": [ { "id": "c1", "name": "In folder", "type": "PremiumStash", "index": 2 } ] },
        ]),
        1000,
    );
    let p = json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": ["t1", "f1", "c1", "ghost"], "max_age_seconds": 60 } } } }
    });
    let plan = plan(&s, &p, 5000);
    // A plan crosses sockets and lands in journals; serialization is
    // part of its contract, not a debug convenience.
    let json = serde_json::to_value(&plan).unwrap();
    assert_eq!(RefreshPlan::from_value(&json).unwrap(), plan);
    let back: RefreshPlan = serde_json::from_value(json).unwrap();
    assert_eq!(back, plan);
}

/// C38 — a plan an earlier build saved is refused by its schema stamp,
/// never read under this build's words: a one-action plan as schema 7
/// wrote it (its prerequisite said "a HEAD probe") answers the schema
/// refusal, naming the stamp it carries and the one this build reads.
/// `wire_estimate`'s words are part of what a saved plan claims, so they
/// change only with the plan's schema.
#[test]
fn a_plan_an_earlier_build_saved_is_refused_by_its_schema() {
    let saved = json!({
        "plan_schema": 7, "operation": "refresh", "provider": "mock",
        "account_uuid": "u-1", "account_name": "tom", "realm": "pc", "league": "Standard",
        "generated_at": 100000,
        "basis": { "snapshot_taken_at": 1796999096, "snapshot_response": 2,
                   "stash_listing": null, "character_listing": null, "policy_revision": 1 },
        "max_age_seconds": 3600,
        "actions": [{ "action": "list_stashes", "realm": "pc", "league": "Standard",
                      "reason": { "kind": "never_listed" } }],
        "skipped_tabs": [{ "id": "x1", "name": "Fetched", "reason": { "kind": "awaiting_listing" } }],
        "unknown_tabs": [], "skipped_characters": [], "unknown_characters": [],
        "logical_requests": 1,
        "wire_sends": { "min": 1, "max": 3, "prerequisites": [
            "a HEAD probe on first contact with each route this daemon lifetime",
            "an OAuth token refresh if the access token has expired"
        ] }
    });
    let refused = RefreshPlan::from_value(&saved).unwrap_err();
    assert_eq!(
        refused,
        PlanError::PlanSchemaUnsupported {
            found: 7,
            supported: 9
        }
    );
    assert_eq!(
        refused.to_string(),
        "refresh plan declares schema 7, not this build's v9"
    );
}

/// C40 — the quote is optional enrichment with its own observation time; C38 — it must speak about exactly this plan's work.
#[test]
fn a_quote_enriches_a_plan_optionally_and_must_speak_about_it() {
    use acquisition_protocol::protocol::{QuoteJob, QuoteScope};
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let bare = plan(&s, &all_policy_value(60), 5000);
    assert_eq!(bare.quote, None, "compiling never fills the quote");
    assert_eq!(bare.logical_requests, 2, "{:?}", bare.actions);
    assert_eq!(bare.account_uuid, "u-1", "the plan is account-bound");
    // The quote's verifiable work basis: exactly the plan's actions
    // rendered as job tuples, in order.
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
    let quote = Quote {
        observed_at: 5000,
        provider: bare.provider.clone(),
        // C210: a quote names its account by its id, as the plan does
        account: Some(bare.account_uuid.clone()),
        halted: None,
        work: work.clone(),
        scopes: vec![QuoteScope {
            key: "stash-list".into(),
            endpoints: vec!["stash-list".into(), "stash".into()],
            requests: 2,
            queued_ahead: 0,
            policy: None,
            rules: Vec::new(),
            observed_seconds_ago: None,
            eta_seconds: None,
            notes: vec!["policy not yet learned".into()],
        }],
        not_covered: vec!["a HEAD before the first request (N16)".into()],
    };
    let enriched = bare.clone().with_quote(quote.clone()).unwrap();
    assert_eq!(enriched.quote.as_ref(), Some(&quote));
    // The enriched plan round-trips like everything else it carries.
    let json = serde_json::to_value(&enriched).unwrap();
    assert_eq!(RefreshPlan::from_value(&json).unwrap(), enriched);
    // A smuggled field inside the carried quote refuses at parse.
    let mut nested = json.clone();
    nested["quote"]["extra"] = json!(true);
    assert!(RefreshPlan::from_value(&nested).is_err());
    let mut nested = json.clone();
    nested["quote"]["scopes"][0]["surprise"] = json!(true);
    assert!(RefreshPlan::from_value(&nested).is_err());
    // A quote about another provider or account refuses — at attach
    // and at parse alike: it would mislead the review the plan is for.
    let mut foreign = quote.clone();
    foreign.provider = "ggg".into();
    assert!(matches!(
        bare.clone().with_quote(foreign),
        Err(PlanError::MalformedPlan { .. })
    ));
    let mut tampered = json.clone();
    tampered["quote"]["provider"] = json!("ggg");
    assert!(RefreshPlan::from_value(&tampered).is_err());
    let mut other_account = quote.clone();
    other_account.account = Some("u-mallory".into());
    assert!(bare.clone().with_quote(other_account).is_err());
    // The plan's own account by its name is no quote for its id: an
    // earlier build's quote, and what no daemon answers now.
    let mut by_name = quote.clone();
    by_name.account = bare.account_name.clone();
    assert!(by_name.account.is_some());
    let err = bare.clone().with_quote(by_name).unwrap_err();
    assert!(err.to_string().contains("the account with the id"), "{err}");
    // An accountless quote on an account-bound plan refuses too: it
    // projects someone else's limiter state (`null` is not a wildcard).
    let mut accountless = quote.clone();
    accountless.account = None;
    assert!(bare.clone().with_quote(accountless).is_err());
    // A quote that projects fewer requests than the plan authorizes
    // cannot dress the plan up — at attach and at parse alike.
    let mut partial = quote.clone();
    partial.scopes[0].requests = 1;
    let err = bare.clone().with_quote(partial).unwrap_err();
    assert!(err.to_string().contains("authorizes 2"), "{err}");
    let mut shrunk = json.clone();
    shrunk["quote"]["scopes"][0]["requests"] = json!(1);
    let err = RefreshPlan::from_value(&shrunk).unwrap_err();
    assert!(err.to_string().contains("authorizes 2"), "{err}");
    // Equal counts are not coverage: a quote for two *other* jobs of
    // the same size — or the right jobs in a different order — is not
    // a quote for this plan.
    let mut foreign_work = quote.clone();
    foreign_work.work = vec![
        QuoteJob {
            kind: "fetch".into(),
            params: json!({}),
        },
        QuoteJob {
            kind: "fetch".into(),
            params: json!({}),
        },
    ];
    let err = bare.clone().with_quote(foreign_work).unwrap_err();
    assert!(err.to_string().contains("not the plan's action"), "{err}");
    let mut reordered = quote.clone();
    reordered.work.swap(0, 1);
    assert!(bare.clone().with_quote(reordered).is_err());
    let mut swapped = json.clone();
    swapped["quote"]["work"] = serde_json::to_value([&work[1], &work[0]]).unwrap();
    assert!(RefreshPlan::from_value(&swapped).is_err());
    // Scope totals that overflow are a structured refusal, never a
    // wrap past validation or a panic (the no-panic rule covers a
    // malformed envelope too).
    let mut overflowing = quote;
    let extra = QuoteScope {
        requests: u64::MAX,
        ..overflowing.scopes[0].clone()
    };
    overflowing.scopes.push(extra);
    let err = bare.with_quote(overflowing).unwrap_err();
    assert!(err.to_string().contains("overflows"), "{err}");
}

/// C38 — a newer stamp, a smuggled field at any depth, a foreign league or realm refuse whole; C42 — a forged logical bound cannot be trusted past a budget.
#[test]
fn a_tampered_or_newer_plan_does_not_parse_into_a_trusted_envelope() {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let good = serde_json::to_value(plan(&s, &all_policy_value(60), 5000)).unwrap();
    // Sanity: 2 actions (re-list + fetch), and the untampered form parses.
    assert_eq!(good["logical_requests"], json!(2));
    assert!(RefreshPlan::from_value(&good).is_ok());
    // A newer schema reports as such — before any shape complaint —
    // and raw serde refuses it too (the validation is in the type,
    // not only in from_value).
    let mut newer = good.clone();
    newer["plan_schema"] = json!(REFRESH_PLAN_SCHEMA + 1);
    assert_eq!(
        RefreshPlan::from_value(&newer).unwrap_err(),
        PlanError::PlanSchemaUnsupported {
            found: REFRESH_PLAN_SCHEMA + 1,
            supported: REFRESH_PLAN_SCHEMA
        }
    );
    assert!(serde_json::from_value::<RefreshPlan>(newer).is_err());
    // Derived counts recompute or the envelope is refused: a forged
    // logical bound is exactly what a budget's check (C42) must not be
    // able to trust away.
    let mut forged = good.clone();
    forged["logical_requests"] = json!(1);
    let err = RefreshPlan::from_value(&forged).unwrap_err();
    assert!(matches!(err, PlanError::MalformedPlan { .. }), "{err}");
    let mut forged = good.clone();
    forged["wire_sends"]["max"] = json!(999);
    assert!(RefreshPlan::from_value(&forged).is_err());
    // The prerequisites are part of the reviewed wire projection, not
    // display text: an emptied (or reworded) list refuses too.
    let mut forged = good.clone();
    forged["wire_sends"]["prerequisites"] = json!([]);
    let err = RefreshPlan::from_value(&forged).unwrap_err();
    assert!(err.to_string().contains("prerequisites"), "{err}");
    // A stray operation, a smuggled field, and an action for another
    // league are each refused whole.
    let mut wrong_op = good.clone();
    wrong_op["operation"] = json!("delete-everything");
    assert!(RefreshPlan::from_value(&wrong_op).is_err());
    let mut smuggled = good.clone();
    smuggled["extra_authorization"] = json!(true);
    assert!(RefreshPlan::from_value(&smuggled).is_err());
    // Unknown fields refuse at every depth, not only the top level:
    // inside the wire estimate, an action, a reason, and the basis
    // (its listing included).
    for path in [
        &["wire_sends", "extra"][..],
        &["actions", "0", "surprise"],
        &["actions", "0", "reason", "surprise"],
        &["basis", "extra"],
        &["basis", "stash_listing", "extra"],
    ] {
        let mut nested = good.clone();
        let mut spot = &mut nested;
        for key in &path[..path.len() - 1] {
            spot = match key.parse::<usize>() {
                Ok(i) => &mut spot[i],
                Err(_) => &mut spot[*key],
            };
        }
        spot[*path.last().unwrap()] = json!(true);
        assert!(
            RefreshPlan::from_value(&nested).is_err(),
            "smuggled field at {path:?} was accepted"
        );
    }
    let mut stray = good.clone();
    stray["actions"][0]["league"] = json!("Hardcore");
    let err = RefreshPlan::from_value(&stray).unwrap_err();
    assert!(err.to_string().contains("Hardcore"), "{err}");
    // …and an action for another realm: the envelope's realm binds
    // every action, so a pc plan cannot smuggle a console fetch.
    let mut stray = good.clone();
    stray["actions"][0]["realm"] = json!("xbox");
    let err = RefreshPlan::from_value(&stray).unwrap_err();
    assert!(err.to_string().contains("xbox"), "{err}");
    let mut unknown = good.clone();
    unknown["realm"] = json!("ps5");
    assert!(RefreshPlan::from_value(&unknown).is_err());
}

/// C52 — no blind replace: creating over a live row conflicts naming the revision to review; C36 — validated before it lands.
#[test]
fn put_sync_policy_validates_before_it_stores_and_is_a_cas() {
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    // A typo'd value is refused by the strict parse and nothing lands:
    // intent is never half-honored, on any frontend's write surface.
    let typo = json!({
        "version": 3,
        "realms": { "pc": { "leagues": { "Standard": { "tabs": "all", "max_age_secs": 60 } } } }
    });
    let err = put_sync_policy(&mut a, &typo, None, PolicyWrite::Replace, &via_test()).unwrap_err();
    assert!(matches!(err, PutPolicyError::Invalid(_)), "{err}");
    assert!(a.get("account", "", SYNC_POLICY_KIND).unwrap().is_none());
    // `None` creates; a second `None` over a live row is a conflict
    // naming the current revision — a caller (an agent especially)
    // never replaces intent it has not read.
    let value = all_policy_value(3600);
    let first = put_sync_policy(&mut a, &value, None, PolicyWrite::Replace, &via_test()).unwrap();
    assert_eq!(first.revision, 1);
    assert_eq!(first.written_via, "test");
    let err = put_sync_policy(&mut a, &value, None, PolicyWrite::Replace, &via_test()).unwrap_err();
    // the create-only refusal, carrying the row that stands (its words
    // are the CLI's golden, seat_faults/a_policy_write_refused_for_its_revision)
    match &err {
        PutPolicyError::Standing(row) => assert_eq!(**row, first),
        other => panic!("not the create-only refusal: {other}"),
    }
    // Naming the reviewed revision replaces it; naming a stale one
    // conflicts and the stored value is untouched.
    let second =
        put_sync_policy(&mut a, &value, Some(1), PolicyWrite::Replace, &via_test()).unwrap();
    assert_eq!(second.revision, 2);
    let err = put_sync_policy(
        &mut a,
        &all_policy_value(60),
        Some(1),
        PolicyWrite::Replace,
        &via_test(),
    )
    .unwrap_err();
    assert!(err.to_string().contains("revision 2"), "{err}");
    let held = a.get("account", "", SYNC_POLICY_KIND).unwrap().unwrap();
    assert_eq!(held.value, value);
}

/// C36 — a set replaces the realms it names and
/// keeps the rest: a poe2 policy written alone leaves the pc one
/// standing, a realm named with no leagues goes, and only `Replace`
/// writes the whole; one write is one revision, and the merge never
/// reaches past the compare-and-swap (C52).
#[test]
fn a_poe2_policy_set_alone_leaves_the_pc_policy_standing() {
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    let pc = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
            { "tabs": "all", "max_age_seconds": 3600 } } } } });
    let poe2 = json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard":
            { "characters": "all", "max_age_seconds": 600 } } } } });
    let first = put_sync_policy(&mut a, &pc, None, PolicyWrite::Merge, &via_test()).unwrap();
    // Nothing to merge into: the first write is stored as written.
    assert_eq!(first.value, pc);
    let both = put_sync_policy(&mut a, &poe2, Some(1), PolicyWrite::Merge, &via_test()).unwrap();
    assert_eq!(both.revision, 2);
    let policy = SyncPolicy::from_value(&both.value).unwrap();
    assert!(
        policy.league(Realm::Pc, "Standard").is_some(),
        "{}",
        both.value
    );
    assert_eq!(
        policy
            .league(Realm::Poe2, "Standard")
            .unwrap()
            .max_age_seconds,
        600
    );
    // The realm named replaces that realm whole, its other leagues too.
    let pc_hc = json!({ "version": 3, "realms": { "pc": { "leagues": { "Hardcore":
            { "tabs": "all", "max_age_seconds": 3600 } } } } });
    let row = put_sync_policy(&mut a, &pc_hc, Some(2), PolicyWrite::Merge, &via_test()).unwrap();
    let policy = SyncPolicy::from_value(&row.value).unwrap();
    assert!(
        policy.league(Realm::Pc, "Standard").is_none(),
        "{}",
        row.value
    );
    assert!(
        policy.league(Realm::Pc, "Hardcore").is_some(),
        "{}",
        row.value
    );
    assert!(
        policy.league(Realm::Poe2, "Standard").is_some(),
        "{}",
        row.value
    );
    // A realm named with no leagues is removed; the others stay.
    let no_poe2 = json!({ "version": 3, "realms": { "poe2": { "leagues": {} } } });
    let row = put_sync_policy(&mut a, &no_poe2, Some(3), PolicyWrite::Merge, &via_test()).unwrap();
    assert_eq!(row.revision, 4);
    assert_eq!(row.value, pc_hc);
    // A stale or missing revision is the conflict it always was, and
    // nothing lands: the merge is made from the reviewed row alone.
    for stale in [None, Some(3), Some(5)] {
        let err =
            put_sync_policy(&mut a, &poe2, stale, PolicyWrite::Merge, &via_test()).unwrap_err();
        match stale {
            None => assert!(matches!(err, PutPolicyError::Standing(_)), "{err}"),
            Some(_) => assert!(matches!(err, PutPolicyError::Store(_)), "{err}"),
        }
        assert!(err.to_string().contains("revision 4"), "{err}");
    }
    // `Replace` writes the whole: the pc realm the value omits is gone.
    let row = put_sync_policy(&mut a, &poe2, Some(4), PolicyWrite::Replace, &via_test()).unwrap();
    assert_eq!(row.revision, 5);
    assert_eq!(row.value, poe2);
}

/// A sync policy at the
/// last revision an `i64` holds is refused in the policy's words,
/// never the store's, and nothing is written.
#[test]
fn a_policy_at_the_last_revision_is_refused_in_the_policys_words() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = Annotations::open_for(dir.path(), "u-1").unwrap();
    let pc = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
            { "tabs": "all", "max_age_seconds": 3600 } } } } });
    put_sync_policy(&mut a, &pc, None, PolicyWrite::Replace, &via_test()).unwrap();
    rusqlite::Connection::open(acquisition_store::annotations_path(dir.path(), "u-1"))
        .unwrap()
        .execute("UPDATE annotations SET revision = ?1", [i64::MAX])
        .unwrap();
    let err =
        put_sync_policy(&mut a, &pc, Some(i64::MAX), PolicyWrite::Merge, &via_test()).unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "the sync policy is at revision {}, the last a row can take: nothing was written",
            i64::MAX
        )
    );
    let row = a
        .get(SYNC_POLICY_SCOPE, SYNC_POLICY_KEY, SYNC_POLICY_KIND)
        .unwrap()
        .unwrap();
    assert_eq!((row.revision, row.value), (i64::MAX, pc));
}

/// A policy write over a row read beforehand names that row's revision,
/// so a row read at 1 and moved to 2 by another writer is the
/// conflict carrying 2 — never a write that lands and reports the row
/// read as replaced; the merge is made from the row passed, read once.
#[test]
fn a_policy_write_over_a_row_that_moved_since_it_was_read_is_the_conflict() {
    let mut a = Annotations::open_memory().unwrap();
    let pc = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
            { "tabs": "all", "max_age_seconds": 3600 } } } } });
    let poe2 = json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard":
            { "characters": "all", "max_age_seconds": 3600 } } } } });
    let read = put_sync_policy(&mut a, &pc, None, PolicyWrite::Merge, &via_test()).unwrap();
    let moved = put_sync_policy(&mut a, &poe2, Some(1), PolicyWrite::Replace, &via_test()).unwrap();
    let err = super::put_sync_policy(&mut a, &poe2, Some(&read), PolicyWrite::Merge, &via_test())
        .unwrap_err();
    match err {
        PutPolicyError::Store(AnnotationError::Conflict { current }) => {
            assert_eq!(current.as_deref(), Some(&moved));
        }
        other => panic!("not the conflict: {other}"),
    }
    let landed =
        super::put_sync_policy(&mut a, &pc, Some(&moved), PolicyWrite::Merge, &via_test()).unwrap();
    assert_eq!(landed.revision, 3);
    let both = SyncPolicy::from_value(&landed.value).unwrap();
    assert_eq!(
        both.realms.len(),
        2,
        "merged into the row passed: {}",
        landed.value
    );
}

/// C36 — a realm named with no leagues goes from a
/// merge whether or not a policy is stored: the first write drops it
/// as a later one does.
#[test]
fn a_first_merge_drops_a_realm_named_with_no_leagues() {
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    let pc = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
            { "tabs": "all", "max_age_seconds": 3600 } } } } });
    let mut with_empty = pc.clone();
    with_empty["realms"]["poe2"] = json!({ "leagues": {} });
    let first =
        put_sync_policy(&mut a, &with_empty, None, PolicyWrite::Merge, &via_test()).unwrap();
    assert_eq!(first.revision, 1);
    assert_eq!(first.value, pc);
}

/// A stored policy this build cannot read is never merged into: the
/// refusal names the whole write that still replaces it.
#[test]
fn a_policy_this_build_cannot_read_is_replaced_whole_never_merged() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let mut a = Annotations::open_for(&dir, "u-newer").unwrap();
    let pc = all_policy_value(3600);
    put_sync_policy(&mut a, &pc, None, PolicyWrite::Merge, &via_test()).unwrap();
    // The store's own door refuses a newer version at put, so the
    // newer build's value is planted under it, as that build would.
    rusqlite::Connection::open(acquisition_store::annotations_path(&dir, "u-newer"))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{\"version\":99,\"realms\":{}}' \
                 WHERE kind = ?1",
            [SYNC_POLICY_KIND],
        )
        .unwrap();
    let err = put_sync_policy(&mut a, &pc, Some(1), PolicyWrite::Merge, &via_test()).unwrap_err();
    assert!(matches!(err, PutPolicyError::StoredUnreadable(_)), "{err}");
    assert!(
        err.to_string()
            .contains("write the whole policy instead (`replace`)"),
        "{err}"
    );
    let row = put_sync_policy(&mut a, &pc, Some(1), PolicyWrite::Replace, &via_test()).unwrap();
    assert_eq!(row.revision, 2);
}

/// C44 — apply refuses a plan whose policy revision is no longer the stored one, checked against a fresh read; wrong uuid or provider never spends.
#[test]
fn check_spendable_is_the_shared_staleness_and_identity_gate() {
    // The plan derives from a rev-1 policy for account u-1 on mock.
    let plan = plan(&store(), &all_policy_value(3600), 2_000);
    assert_eq!(plan.basis.policy_revision, Some(1));
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    // Intent gone since the plan: refused, citing the derivation.
    let err = plan.check_spendable("mock", Some("u-1"), &a).unwrap_err();
    assert!(matches!(err, SpendError::PolicyGone { .. }), "{err}");
    // Intent standing at the plan's revision: spendable.
    put_sync_policy(
        &mut a,
        &all_policy_value(3600),
        None,
        PolicyWrite::Replace,
        &via_test(),
    )
    .unwrap();
    plan.check_spendable("mock", Some("u-1"), &a).unwrap();
    // Intent moved since the plan: refused with
    // both revisions named, remedy = replan.
    put_sync_policy(
        &mut a,
        &all_policy_value(60),
        Some(1),
        PolicyWrite::Replace,
        &via_test(),
    )
    .unwrap();
    let err = plan.check_spendable("mock", Some("u-1"), &a).unwrap_err();
    assert!(matches!(err, SpendError::PolicyMoved { .. }), "{err}");
    let msg = err.to_string();
    assert!(
        msg.contains("revision 1") && msg.contains("revision 2") && msg.contains("replan"),
        "{msg}"
    );
    // A plan for another identity is never spent: wrong uuid (or no
    // uuid at all), wrong provider.
    let err = plan
        .check_spendable("mock", Some("u-other"), &a)
        .unwrap_err();
    assert!(matches!(err, SpendError::WrongAccount { .. }), "{err}");
    let err = plan.check_spendable("mock", None, &a).unwrap_err();
    assert!(err.to_string().contains("unmapped"), "{err}");
    let err = plan.check_spendable("ggg", Some("u-1"), &a).unwrap_err();
    assert!(matches!(err, SpendError::WrongProvider { .. }), "{err}");
}

/// C44 — a plan compiled from an explicit selection
/// carries no policy revision and the apply checks none: it applies
/// with no policy row at all, while a policy plan whose row moved is
/// still refused; each named tab is fetched however fresh, under deep
/// a named map tab's pages with it; the envelope round-trips, and
/// naming both authorities, or neither, is refused.
#[test]
fn c44_a_selection_plan_is_authorized_by_its_selection() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 },
            { "id": "t1", "name": "Other", "type": "PremiumStash", "index": 1 },
        ]),
        1000,
    );
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
                { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                  "metadata": { "items": 2, "map": { "name": "Tier 16" } } } ] }),
        1100,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "Other", "type": "PremiumStash", "items": [] }),
        1100,
    );
    let a = Annotations::open_memory_for("u-1").unwrap();
    let snap = s.refresh_snapshot("pc", "Standard", &a).unwrap();
    // both tabs fresh a second ago, and named: fetched all the same
    let selection = PlanSelection {
        tabs: Some(Selection::Ids(vec!["m1".into(), "t1".into()])),
        characters: Vec::new(),
        deep: false,
    };
    let plan = plan_selection("mock", &snap, &selection, 1101, None).unwrap();
    // C76: over a listed league the listing it selects from comes first,
    // refreshed on every run, the named tabs fetched beside it
    assert_eq!(
        plan.actions[0],
        RefreshAction::ListStashes {
            realm: Realm::Pc,
            league: "Standard".into(),
            reason: ListingReason::Selected,
        }
    );
    let fetched: Vec<&str> = plan.actions[1..]
        .iter()
        .map(|a| match a {
            RefreshAction::FetchTab { id, reason, .. } => {
                assert_eq!(*reason, FetchReason::Selected);
                id.as_str()
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(fetched, ["m1", "t1"]);
    assert_eq!(plan.basis.policy_revision, None);
    assert_eq!(plan.basis.selection.as_ref(), Some(&selection));
    // no policy row: spendable all the same
    plan.check_spendable("mock", Some("u-1"), &a).unwrap();
    // under deep, the named map tab's page on record comes with it
    let deep = PlanSelection {
        deep: true,
        ..selection.clone()
    };
    let plan = plan_selection("mock", &snap, &deep, 1101, None).unwrap();
    assert!(
        plan.actions.iter().any(|a| matches!(
            a,
            RefreshAction::FetchSubstash { parent, id, .. } if parent == "m1" && id == "s1"
        )),
        "{:?}",
        plan.actions
    );
    // a page named by its own id is fetched alone, under deep or not
    for deep in [false, true] {
        let page = PlanSelection {
            tabs: Some(Selection::Ids(vec!["s1".into()])),
            characters: Vec::new(),
            deep,
        };
        let plan = plan_selection("mock", &snap, &page, 1101, None).unwrap();
        assert!(
            matches!(
                &plan.actions[..],
                [RefreshAction::ListStashes { .. }, RefreshAction::FetchSubstash { parent, id, .. }]
                    if parent == "m1" && id == "s1"
            ),
            "{:?}",
            plan.actions
        );
        assert!(plan.unknown_tabs.is_empty());
    }
    // C76: a never-fetched map tab has no page on record, so a deep plan
    // fetches the tab alone; its fetch lands the pages, and the next
    // plan of the same selection fetches them
    let mut fresh = store();
    list(
        &mut fresh,
        json!([{ "id": "m2", "name": "New maps", "type": "MapStash", "index": 0 }]),
        1000,
    );
    let named = PlanSelection {
        tabs: Some(Selection::Ids(vec!["m2".into()])),
        characters: Vec::new(),
        deep: true,
    };
    let selected = |s: &Store| {
        let snap = s.refresh_snapshot("pc", "Standard", &a).unwrap();
        plan_selection("mock", &snap, &named, 1101, None)
            .unwrap()
            .actions
            .iter()
            .filter_map(|a| match a {
                RefreshAction::FetchTab { id, .. } => Some(format!("tab {id}")),
                RefreshAction::FetchSubstash { parent, id, .. } => {
                    Some(format!("page {parent}/{id}"))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&fresh), ["tab m2"]);
    fetch(
        &mut fresh,
        json!({ "id": "m2", "name": "New maps", "type": "MapStash", "items": [], "children": [
                { "id": "s2", "name": "", "type": "MapStash", "parent": "m2",
                  "metadata": { "items": 3, "map": { "name": "Tier 1" } } } ] }),
        1100,
    );
    // C42: the page never fetched first, the tab fetched once after it
    assert_eq!(selected(&fresh), ["page m2/s2", "tab m2"]);
    // the envelope round-trips; both authorities, or neither, refused
    let value = serde_json::to_value(&plan).unwrap();
    assert_eq!(RefreshPlan::from_value(&value).unwrap(), plan);
    let mut both = value.clone();
    both["basis"]["policy_revision"] = json!(1);
    assert!(RefreshPlan::from_value(&both).is_err());
    let mut neither = value;
    neither["basis"]
        .as_object_mut()
        .unwrap()
        .shift_remove("selection");
    assert!(RefreshPlan::from_value(&neither).is_err());
    // a policy plan whose row moved is still refused
    let mut a = a;
    put_sync_policy(
        &mut a,
        &all_policy_value(3600),
        None,
        PolicyWrite::Replace,
        &via_test(),
    )
    .unwrap();
    let policy_plan = plan_refresh(
        "mock",
        &s.refresh_snapshot("pc", "Standard", &a).unwrap(),
        1200,
        None,
    )
    .unwrap();
    put_sync_policy(
        &mut a,
        &all_policy_value(60),
        Some(1),
        PolicyWrite::Replace,
        &via_test(),
    )
    .unwrap();
    let err = policy_plan
        .check_spendable("mock", Some("u-1"), &a)
        .unwrap_err();
    assert!(matches!(err, SpendError::PolicyMoved { .. }), "{err}");
}

/// C76 (one door; retired, its rule and reason are this comment): an
/// explicit selection (`--tabs`, `--all`, `--characters`)
/// compiles to a plan through the same envelope and apply as a policy's,
/// and the ad hoc `refresh` kind is gone (the daemon's admission table
/// refuses it, under C127). A selection plan derives from no stored
/// intent, so it carries no policy revision and the apply checks none
/// (C44, the revision check); it refreshes the listing it selects from on
/// every run, and under `deep` a never-fetched map or unique tab's pages
/// take the next plan. Two doors to one task is one door too many. This file holds the
/// selection's plan, its listing and the pages
/// (`c44_a_selection_plan_is_authorized_by_its_selection`), characters
/// (this test) and the realm rule (the next);
/// `acquisition-cli/tests/apply_loop.rs` holds `--characters` through
/// the apply, and `acquisition-mcp/tests/plan_loop.rs` the MCP
/// `selection`.
///
/// C76 with C55 (a character's id is its identity, its name its
/// address): a
/// selection naming characters by id compiles to the realm's
/// character listing, refreshed as a selection's listing is, and a
/// fetch of each named character that the listing holds in the
/// league, addressed by its name, however fresh; a character not
/// named is not fetched, and an id the facts do not hold is reported,
/// never fetched.
#[test]
fn c76_a_selection_naming_characters_fetches_each_by_its_id() {
    let mut s = store();
    list_characters(
        &mut s,
        "pc",
        json!([
            entry("c1", "Alpha", "Standard", 10),
            entry("c2", "Beta", "Standard", 20),
        ]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c1", "Alpha", "Standard", 10), 1100);
    let a = Annotations::open_memory_for("u-1").unwrap();
    let snap = s.refresh_snapshot("pc", "Standard", &a).unwrap();
    let selection = PlanSelection {
        tabs: None,
        characters: vec!["c1".into(), "gone".into()],
        deep: false,
    };
    let plan = plan_selection("mock", &snap, &selection, 1101, None).unwrap();
    assert_eq!(
        plan.actions,
        [
            RefreshAction::ListCharacters {
                realm: Realm::Pc,
                reason: ListingReason::Selected,
            },
            RefreshAction::FetchCharacter {
                realm: Realm::Pc,
                league: "Standard".into(),
                id: "c1".into(),
                name: "Alpha".into(),
                reason: FetchReason::Selected,
            },
        ]
    );
    assert_eq!(plan.unknown_characters, ["gone"]);
    assert_eq!(plan.basis.selection.as_ref(), Some(&selection));
    assert_eq!(plan.basis.policy_revision, None);
}

/// C76 under the realm rule a policy keeps: a selection naming tabs
/// under a realm the stash endpoints do not take (poe2) is refused
/// before a plan exists, in the policy's own words, so no plan holds
/// stash work the daemon would refuse whole at the apply; characters
/// alone under that realm still compile.
#[test]
fn c76_a_selection_naming_tabs_under_poe2_is_refused_as_a_policy_is() {
    let s = store();
    let a = Annotations::open_memory_for("u-1").unwrap();
    let snap = s.refresh_snapshot("poe2", "Standard", &a).unwrap();
    for tabs in [Selection::All, Selection::Ids(vec!["t1".into()])] {
        let selection = PlanSelection {
            tabs: Some(tabs),
            characters: vec!["c1".into()],
            deep: false,
        };
        let err = plan_selection("mock", &snap, &selection, 1, None).unwrap_err();
        assert_eq!(err, PlanError::TabsNotTaken { realm: Realm::Poe2 });
        assert_eq!(
            err.to_string(),
            "tabs under realm poe2: the stash endpoints do not take it (PoE1 only)"
        );
    }
    let characters = PlanSelection {
        tabs: None,
        characters: vec!["c1".into()],
        deep: false,
    };
    let plan = plan_selection("mock", &snap, &characters, 1, None).unwrap();
    assert!(
        plan.actions
            .iter()
            .all(|a| matches!(a, RefreshAction::ListCharacters { .. })),
        "{:?}",
        plan.actions
    );
}

/// C111 over a selection plan, by response and never the
/// clock: a tab fetched, then a selection compiled from a snapshot
/// taken in that same second, still sends it — the fetch landed in the
/// response the snapshot was read under, not after it; once the apply's
/// own fetches land, in later responses of the same second, the same
/// envelope applied again sends nothing. The second is staged, the
/// snapshot's `taken_at` set to the fetch's: no clock is read, and the
/// responses keep their real order.
#[test]
fn c111_a_selection_sends_what_was_fetched_in_its_own_second_and_once() {
    const SECOND: i64 = 2000;
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let a = Annotations::open_memory_for("u-1").unwrap();
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [] }),
        SECOND,
    );
    let in_its_second = |s: &Store| {
        let mut snapshot = s.refresh_snapshot("pc", "Standard", &a).unwrap();
        snapshot.taken_at = SECOND;
        snapshot
    };
    let selection = PlanSelection {
        tabs: Some(Selection::Ids(vec!["t1".into()])),
        characters: Vec::new(),
        deep: false,
    };
    let plan = plan_selection("mock", &in_its_second(&s), &selection, SECOND, None).unwrap();
    assert_eq!(plan.basis.snapshot_taken_at, SECOND);
    let (unspent, spent) = plan.unspent(&in_its_second(&s), &[]);
    assert_eq!((unspent.len(), spent.len()), (2, 0), "{spent:?}");
    // the apply's fetches land, in later responses, in the same second
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        SECOND,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [] }),
        SECOND,
    );
    let (unspent, spent) = plan.unspent(&in_its_second(&s), &[]);
    assert_eq!((unspent.len(), spent.len()), (0, 2));
}

/// C44 — **fact drift does not refuse**: the authorization is the
/// bounded action set, not a world-state assertion. A listing that
/// lands between compile and apply changes what the next plan will
/// say, never whether this one may be spent.
#[test]
fn c44_fact_drift_never_refuses() {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    put_sync_policy(
        &mut a,
        &all_policy_value(3600),
        None,
        PolicyWrite::Replace,
        &via_test(),
    )
    .unwrap();
    let plan = plan_refresh(
        "mock",
        &s.refresh_snapshot("pc", "Standard", &a).unwrap(),
        1100,
        None,
    )
    .unwrap();
    assert_eq!(plan.logical_requests, 1, "{:?}", plan.actions);
    // The world moves: a newer listing drops t1 and adds t2, and t1's
    // fetch lands. The plan's basis is now stale on every axis.
    list(
        &mut s,
        json!([{ "id": "t2", "name": "Two", "type": "PremiumStash", "index": 0 }]),
        1200,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [] }),
        1300,
    );
    let fresh = s.refresh_snapshot("pc", "Standard", &a).unwrap();
    assert_ne!(fresh.stash_listing, plan.basis.stash_listing);
    // Still spendable: only intent gates. The next plan reconciles.
    plan.check_spendable("mock", Some("u-1"), &a).unwrap();
    let next = plan_refresh("mock", &fresh, 1400, None).unwrap();
    assert!(
        next.actions
            .iter()
            .any(|x| matches!(x, RefreshAction::FetchTab { id, .. } if id == "t2")),
        "{:?}",
        next.actions
    );
}

/// C43 — what apply submits is exactly the plan's tuples; C42 — and no
/// budget, which cut the plan where it was compiled.
#[test]
fn apply_params_renders_exactly_the_plans_actions() {
    let plan = plan(&store(), &all_policy_value(3600), 2_000);
    assert!(!plan.actions.is_empty());
    let params = apply_params_of(&plan.actions);
    let jobs = params["jobs"].as_array().unwrap();
    assert_eq!(jobs.len(), plan.actions.len());
    for (job, action) in jobs.iter().zip(&plan.actions) {
        let (kind, action_params) = action.job();
        assert_eq!(job["kind"], json!(kind));
        assert_eq!(job["params"], action_params);
    }
    assert_eq!(
        params
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect::<Vec<_>>()),
        Some(vec!["jobs"])
    );
}

/// C111 — an open apply of the account holds the requests its
/// `params.jobs` lists before its fan-out submits them, compared as
/// the store decodes a job; a child holding the same request is named
/// before it; a finished apply and another account's spend nothing.
#[test]
fn an_open_apply_spends_the_requests_it_lists_and_a_child_is_named_first() {
    use acquisition_protocol::job::JobState;
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
            { "id": "t3", "name": "Three", "type": "PremiumStash", "index": 2 },
        ]),
        1000,
    );
    let policy = all_policy_value(3600);
    let plan = plan(&s, &policy, 1400);
    assert_eq!(plan.actions.len(), 3, "{:?}", plan.actions);
    let facts = snapshot_with(&s, &policy);
    let id_of = |action: &RefreshAction| match action {
        RefreshAction::FetchTab { id, .. } => id.clone(),
        other => panic!("{other:?}"),
    };
    let (t1, t2, t3) = (
        id_of(&plan.actions[0]),
        id_of(&plan.actions[1]),
        id_of(&plan.actions[2]),
    );
    let job = |id, kind: &str, account: &str, state, parent, params| JobInfo {
        id,
        kind: kind.into(),
        state,
        priority: 0,
        submitted_by: "test".into(),
        eta_seconds: None,
        parent,
        retries: 0,
        account: Some(account.into()),
        params,
        times: Default::default(),
    };
    // The defaults omitted (realm, deep), as another door may spell it.
    let listed = |ids: &[&str]| {
        let jobs: Vec<Value> = ids
            .iter()
            .map(|id| json!({ "kind": "stash", "params": { "league": "Standard", "id": id } }))
            .collect();
        json!({ "jobs": jobs })
    };
    let live = [
        job(
            20,
            "apply",
            "u-1",
            JobState::Waiting,
            None,
            listed(&[&t1, &t2]),
        ),
        job(
            21,
            "stash",
            "u-1",
            JobState::Waiting,
            Some(20),
            plan.actions[1].job().1,
        ),
        job(22, "apply", "u-1", JobState::Done, None, listed(&[&t3])),
        // C210: a job is its account's by the id; one under the account's
        // name, as no door sends, is another account's to the plan
        job(23, "apply", "tom", JobState::Running, None, listed(&[&t3])),
    ];
    let (unspent, spent) = plan.unspent(&facts, &live);
    assert_eq!(unspent, plan.actions[2..].to_vec());
    assert_eq!(
        spent,
        vec![
            Spent {
                action: plan.actions[0].clone(),
                by: SpentBy::Queued {
                    job_id: 20,
                    parent: None
                },
            },
            Spent {
                action: plan.actions[1].clone(),
                by: SpentBy::Queued {
                    job_id: 21,
                    parent: Some(20)
                },
            },
        ]
    );
}

/// C111 — an action is spent by its target's fetch in a response after
/// the one the plan's snapshot was read under, or by an open job of
/// the same account holding the same request; a fetch in the
/// snapshot's own response (whatever its second), a finished job and
/// another account's job spend nothing.
#[test]
fn an_action_is_spent_by_a_later_fetch_or_an_open_job_and_by_nothing_else() {
    use acquisition_protocol::job::JobState;
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
            { "id": "t3", "name": "Three", "type": "PremiumStash", "index": 2 },
        ]),
        1000,
    );
    let policy = all_policy_value(3600);
    let plan = plan(&s, &policy, 1400);
    assert_eq!(plan.actions.len(), 3, "{:?}", plan.actions);
    let taken = plan.basis.snapshot_taken_at;

    let facts = snapshot_with(&s, &policy);
    let (unspent, spent) = plan.unspent(&facts, &[]);
    assert_eq!((unspent.len(), spent.len()), (3, 0));

    // C111, by response and never the clock: t1's fetch
    // landed in a response after the snapshot's; t2's in the snapshot's
    // own response, in the snapshot's own second — not after it
    let mut facts = facts;
    let key = |id: &str| format!("stash/pc/Standard/{id}/");
    let read_under = plan.basis.snapshot_response;
    let landed = |response_id| Fetched {
        response_id,
        fetched_at: taken,
    };
    facts.fetches.insert(key("t1"), landed(read_under + 1));
    facts.fetches.insert(key("t2"), landed(read_under));
    let job = |id, account: &str, state| JobInfo {
        id,
        kind: "stash".into(),
        state,
        priority: 0,
        submitted_by: "test".into(),
        eta_seconds: None,
        parent: Some(7),
        retries: 0,
        account: Some(account.into()),
        params: plan.actions[2].job().1,
        times: Default::default(),
    };
    let live = [
        job(8, "u-1", JobState::Done),
        job(9, "tom", JobState::Waiting),
    ];
    let (unspent, spent) = plan.unspent(&facts, &live);
    assert_eq!(unspent, plan.actions[1..].to_vec());
    assert_eq!(
        spent,
        vec![Spent {
            action: plan.actions[0].clone(),
            by: SpentBy::Fetched {
                fetched_at: taken,
                fetched_at_age: None
            },
        }]
    );

    let live = [job(10, "u-1", JobState::Waiting)];
    let (unspent, spent) = plan.unspent(&facts, &live);
    assert_eq!(unspent, plan.actions[1..2].to_vec());
    assert_eq!(
        spent[1].by,
        SpentBy::Queued {
            job_id: 10,
            parent: Some(7)
        }
    );
    assert_eq!(
        serde_json::to_value(&spent[1]).unwrap(),
        json!({ "action": plan.actions[2], "job_id": 10, "parent": 7 })
    );
}

/// C111 — a spent entry names the time of the response it was spent
/// by, never its target's current location's: a tab fetched after the
/// plan, then retired by a listing, is spent by that fetch, at the
/// fetch's own time.
#[test]
fn a_retired_tab_is_spent_at_its_real_fetch_time() {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]),
        1000,
    );
    let policy = all_policy_value(3600);
    let plan = plan(&s, &policy, 1400);
    assert_eq!(plan.actions.len(), 1, "{:?}", plan.actions);
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [] }),
        1500,
    );
    list(&mut s, json!([]), 1600);
    let facts = snapshot_with(&s, &policy);
    // the case staged: the retired tab is in no location to read
    assert!(facts.tabs.iter().all(|t| t.id != "t1"), "{:?}", facts.tabs);
    let (unspent, spent) = plan.unspent(&facts, &[]);
    assert!(unspent.is_empty(), "{unspent:?}");
    assert_eq!(
        spent,
        vec![Spent {
            action: plan.actions[0].clone(),
            by: SpentBy::Fetched {
                fetched_at: 1500,
                fetched_at_age: None
            },
        }]
    );
}

/// C111 — a job is read by the request it names, not by how its params
/// are spelt: `acq stash <tab>` queues `"sub": null` where a plan's
/// action names no sub, and that open job spends the action (else an
/// apply behind a waiting stash fetch queues it again).
#[test]
fn an_open_job_spelling_no_sub_as_null_spends_the_action_naming_none() {
    use acquisition_protocol::job::JobState;
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
        ]),
        1000,
    );
    let policy = all_policy_value(3600);
    let plan = plan(&s, &policy, 1400);
    assert_eq!(plan.actions.len(), 2, "{:?}", plan.actions);
    let (kind, mut params) = plan.actions[0].job();
    assert!(params.get("sub").is_none(), "{params}");
    params["sub"] = Value::Null;
    let live = [JobInfo {
        id: 30,
        kind: kind.into(),
        state: JobState::Waiting,
        priority: 0,
        submitted_by: "cli".into(),
        eta_seconds: None,
        parent: None,
        retries: 0,
        account: Some("u-1".into()),
        params,
        times: Default::default(),
    }];
    let facts = snapshot_with(&s, &policy);
    let (unspent, spent) = plan.unspent(&facts, &live);
    assert_eq!(unspent, plan.actions[1..].to_vec());
    assert_eq!(
        spent,
        vec![Spent {
            action: plan.actions[0].clone(),
            by: SpentBy::Queued {
                job_id: 30,
                parent: None
            },
        }]
    );
}

/// Realm rides through: a plan for Standard on xbox lists and fetches
/// under xbox and its tuples say so explicitly; the pc snapshot of
/// the same league is not covered by an xbox-only policy.
#[test]
fn a_plan_is_for_one_realm_and_its_tuples_say_which() {
    let mut s = store();
    s.record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Standard".into(),
            },
            &json!({ "realm": "xbox", "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "x1", "name": "Console", "type": "PremiumStash", "index": 0 } ] }),
            1000,
        )
        .unwrap();
    let policy = json!({
        "version": 3,
        "realms": { "xbox": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 60 } } } }
    });
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    store_policy(&mut a, &policy);
    let snap = s.refresh_snapshot("xbox", "Standard", &a).unwrap();
    let plan = plan_refresh("mock", &snap, 1500, None).unwrap();
    assert_eq!(plan.realm, Realm::Xbox);
    let jobs: Vec<(String, Value)> = plan
        .actions
        .iter()
        .map(|a| {
            let (k, p) = a.job();
            (k.into(), p)
        })
        .collect();
    assert_eq!(
        jobs,
        vec![
            (
                "stashes".into(),
                json!({ "realm": "xbox", "league": "Standard" })
            ),
            (
                "stash".into(),
                json!({ "realm": "xbox", "league": "Standard", "id": "x1", "deep": false })
            ),
        ]
    );
    assert_eq!(
        Endpoint::from_job(&jobs[1].0, &jobs[1].1),
        Some(Endpoint::Stash {
            realm: "xbox".into(),
            league: "Standard".into(),
            id: "x1".into(),
            sub: None
        })
    );
    let pc = s.refresh_snapshot("pc", "Standard", &a).unwrap();
    assert!(matches!(
        plan_refresh("mock", &pc, 1500, None).unwrap_err(),
        PlanError::LeagueNotCovered {
            realm: Realm::Pc,
            ..
        }
    ));
    // The envelope round-trips with its realm.
    let json = serde_json::to_value(&plan).unwrap();
    assert_eq!(json["realm"], "xbox");
    assert_eq!(RefreshPlan::from_value(&json).unwrap(), plan);
}

/// A tab a listing dropped and a later listing revived has no live
/// facts (they were retired with it) and no fetch on record, so the
/// plan fetches it again — the loop, not a manual step, restores it.
#[test]
fn a_revived_tab_is_planned_as_never_fetched() {
    let mut s = store();
    let t1 = json!([{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }]);
    list(&mut s, t1.clone(), 1000);
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [item("i1")] }),
        1100,
    );
    list(&mut s, json!([]), 1200);
    list(&mut s, t1, 1300);
    let plan = plan(&s, &all_policy_value(3600), 1400);
    assert!(
        matches!(
            plan.actions[..],
            [RefreshAction::FetchTab { ref id, reason: FetchReason::NeverFetched, .. }] if id == "t1"
        ),
        "{:?}",
        plan.actions
    );
}

/// A map tab a listing dropped and a later listing revived: its
/// substashes kept their rows (orphaned, then re-parented) but lost
/// their facts with the parent, so the plan fetches the parent *and*
/// each substash again — nothing waits out a freshness window empty.
#[test]
fn a_revived_parent_replans_its_substashes() {
    let mut s = store();
    let m1 = json!([{ "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 }]);
    list(&mut s, m1.clone(), 1000);
    fetch(
        &mut s,
        json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                "children": [ { "id": "s1", "name": "", "type": "MapStash", "parent": "m1", "metadata": { "items": 1 } } ] }),
        1100,
    );
    s.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "m1".into(),
                sub: Some("s1".into()),
            },
            &json!({ "league": "Standard", "id": "m1", "sub": "s1" }),
            200,
            &json!({ "stash": { "id": "s1", "name": "", "type": "MapStash", "parent": "m1", "items": [item("map1")] } }),
            1200,
        )
        .unwrap();
    list(&mut s, json!([]), 1300);
    list(&mut s, m1, 1400);
    let plan = plan(&s, &all_policy_value(3600), 1500);
    let mut kinds: Vec<(String, String)> = plan
        .actions
        .iter()
        .map(|a| match a {
            RefreshAction::FetchTab { id, reason, .. } => {
                (format!("tab {id}"), format!("{reason:?}"))
            }
            RefreshAction::FetchSubstash { id, reason, .. } => {
                (format!("sub {id}"), format!("{reason:?}"))
            }
            RefreshAction::ListStashes { .. } => ("list".into(), String::new()),
            other => panic!("no character work in a tabs-only policy: {other:?}"),
        })
        .collect();
    kinds.sort();
    assert_eq!(
        kinds,
        vec![
            ("sub s1".to_string(), "NeverFetched".to_string()),
            ("tab m1".to_string(), "NeverFetched".to_string()),
        ],
        "{:?}",
        plan.actions
    );
}

// ---- characters ------------------------------------------------------------

fn list_characters(s: &mut FactsWriter, realm: &str, entries: Value, at: i64) {
    s.record(
        &Endpoint::Characters {
            realm: realm.into(),
        },
        &json!({ "realm": realm }),
        200,
        &json!({ "characters": entries }),
        at,
    )
    .unwrap();
}

fn fetch_character(s: &mut FactsWriter, realm: &str, character: Value, at: i64) {
    let name = character["name"].as_str().unwrap().to_string();
    s.record(
        &Endpoint::Character {
            realm: realm.into(),
            name: name.clone(),
        },
        &json!({ "realm": realm, "name": name }),
        200,
        &json!({ "character": character }),
        at,
    )
    .unwrap();
}

fn entry(id: &str, name: &str, league: &str, experience: i64) -> Value {
    json!({ "id": id, "name": name, "league": league, "class": "Witch", "level": 90, "experience": experience })
}

fn body(id: &str, name: &str, league: &str, experience: i64) -> Value {
    let mut b = entry(id, name, league, experience);
    b["inventory"] = json!([item(&format!("{id}-i1"))]);
    b["equipment"] = json!([]);
    b
}

/// A v3 policy for pc/Standard with the given facets (`None` leaves
/// the facet out).
fn v3_policy_value(tabs: Option<Value>, characters: Option<Value>, max_age_seconds: u32) -> Value {
    let mut league = json!({ "max_age_seconds": max_age_seconds });
    if let Some(t) = tabs {
        league["tabs"] = t;
    }
    if let Some(c) = characters {
        league["characters"] = c;
    }
    json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": league } } } })
}

fn character_actions(plan: &RefreshPlan) -> Vec<(String, String)> {
    plan.actions
        .iter()
        .filter_map(|a| match a {
            RefreshAction::ListCharacters { reason, .. } => {
                Some(("list".to_string(), format!("{reason:?}")))
            }
            RefreshAction::FetchCharacter { id, reason, .. } => {
                Some((id.clone(), format!("{reason:?}")))
            }
            _ => None,
        })
        .collect()
}

fn character_skips(plan: &RefreshPlan) -> Vec<(String, CharacterSkipReason)> {
    plan.skipped_characters
        .iter()
        .map(|s| (s.id.clone(), s.reason.clone()))
        .collect()
}

#[test]
fn policy_v3_covers_per_facet_and_refuses_an_entry_that_names_no_work() {
    // Both facets; a character-only entry; a tab-only entry — and a
    // character-only PoE2 entry is the ordinary shape.
    let p = policy(json!({
        "version": 3,
        "realms": {
            "pc": { "leagues": {
                "Standard": { "tabs": "all", "characters": ["c1"], "max_age_seconds": 60 },
                "Hardcore": { "characters": "all", "max_age_seconds": 60 },
                "Ruthless": { "tabs": ["t1"], "max_age_seconds": 60 },
            } },
            "poe2": { "leagues": { "Standard": { "characters": "all", "max_age_seconds": 60 } } },
        }
    }));
    assert_eq!(p.version, SYNC_POLICY_VERSION);
    let pc = &p.realms[&Realm::Pc].leagues;
    assert_eq!(
        (&pc["Standard"].tabs, &pc["Standard"].characters),
        (
            &Some(Selection::All),
            &Some(Selection::Ids(vec!["c1".into()]))
        )
    );
    assert_eq!(
        (&pc["Hardcore"].tabs, &pc["Hardcore"].characters),
        (&None, &Some(Selection::All))
    );
    assert_eq!(
        (&pc["Ruthless"].tabs, &pc["Ruthless"].characters),
        (&Some(Selection::Ids(vec!["t1".into()])), &None)
    );
    assert_eq!(p.realms[&Realm::Poe2].leagues["Standard"].tabs, None);
    // The in-memory form serializes as v3 without the absent facets,
    // and parses back equal.
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(json["version"], 3);
    assert!(
        json["realms"]["pc"]["leagues"]["Hardcore"]
            .get("tabs")
            .is_none()
    );
    assert_eq!(serde_json::from_value::<SyncPolicy>(json).unwrap(), p);
    // Malformed shapes, each a structured error and never half-honored.
    for (bad, why) in [
        // Tabs under poe2 name a URL shape the stash endpoints lack,
        // whether alone or beside characters.
        (
            json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard": { "tabs": "all", "max_age_seconds": 60 } } } } }),
            "poe2",
        ),
        (
            json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard": { "tabs": ["t"], "characters": "all", "max_age_seconds": 60 } } } } }),
            "poe2",
        ),
        // Names no work: neither facet, both empty, one empty and the
        // other absent — judged after normalization.
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "max_age_seconds": 60 } } } } }),
            "names no work",
        ),
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "tabs": [], "characters": [], "max_age_seconds": 60 } } } } }),
            "names no work",
        ),
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "tabs": [], "max_age_seconds": 60 } } } } }),
            "names no work",
        ),
        // A selection word other than "all", and a stray field in the
        // entry.
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "characters": "everything", "max_age_seconds": 60 } } } } }),
            "everything",
        ),
        (
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": { "characters": "all", "max_age_secs": 60 } } } } }),
            "max_age_secs",
        ),
    ] {
        let err = SyncPolicy::from_value(&bad).unwrap_err();
        assert!(
            matches!(&err, PlanError::MalformedPolicy { detail } if detail.contains(why)),
            "{bad}: {err}"
        );
    }
}

/// Facets are independent: a character-only policy on a never-listed
/// league plans the character listing alone — no stash listing, and a
/// character on record from a direct fetch waits for the basis.
#[test]
fn a_never_listed_realm_plans_the_character_listing_alone() {
    let mut s = store();
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 100), 500);
    let p = v3_policy_value(None, Some(json!("all")), 60);
    let plan = plan(&s, &p, 9000);
    assert_eq!(
        character_actions(&plan),
        vec![("list".to_string(), "NeverListed".to_string())]
    );
    assert_eq!(plan.actions.len(), 1, "{:?}", plan.actions);
    assert_eq!(
        character_skips(&plan),
        vec![("c1".to_string(), CharacterSkipReason::AwaitingListing)]
    );
    assert!(plan.skipped_tabs.is_empty() && plan.unknown_tabs.is_empty());
    assert_eq!(
        (plan.basis.stash_listing, plan.basis.character_listing),
        (None, None)
    );
}

#[test]
fn characters_are_covered_by_exact_id_and_unknown_ids_are_reported() {
    let mut s = store();
    list_characters(
        &mut s,
        "pc",
        json!([
            entry("c1", "Hero", "Standard", 100),
            entry("c2", "Mule", "Standard", 5)
        ]),
        1000,
    );
    let p = v3_policy_value(None, Some(json!(["c1", "ghost"])), 3600);
    let plan = plan(&s, &p, 1500);
    assert_eq!(
        character_actions(&plan),
        vec![("c1".to_string(), "NeverFetched".to_string())]
    );
    assert!(
        character_skips(&plan).is_empty(),
        "{:?}",
        plan.skipped_characters
    );
    assert_eq!(plan.unknown_characters, vec!["ghost".to_string()]);
    assert_eq!(plan.basis.character_listing.unwrap().fetched_at, 1000);
    // The action's tuple is the listed name on the character route.
    let RefreshAction::FetchCharacter { name, league, .. } = &plan.actions[0] else {
        panic!("{:?}", plan.actions);
    };
    assert_eq!((name.as_str(), league.as_str()), ("Hero", "Standard"));
}

/// C62 (a character's freshness arms; retired, its rule and reason are
/// this comment): a character changed when a listing newer than our
/// fetch reports a different `experience` or `league`. The listing's
/// experience is the cheapest evidence of play, as a tab's count is of
/// change. This test holds the experience arm, the next the league's.
///
/// The three arms and the window, for a character: fresh inside the
/// window with an agreeing listing; a newer listing whose
/// `experience` differs proves play since; a same-second listing
/// proves nothing; a body without `experience` proves nothing; past
/// the window is stale whatever the listing says.
#[test]
fn character_freshness_reads_experience_forward_from_a_newer_listing() {
    let mut s = store();
    let p = v3_policy_value(None, Some(json!("all")), 3600);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100)]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 100), 1100);
    assert_eq!(
        character_skips(&plan(&s, &p, 1200)),
        vec![(
            "c1".to_string(),
            CharacterSkipReason::Fresh { age_seconds: 100 }
        )]
    );
    // A newer listing reporting more experience: play since the fetch.
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 150)]),
        1300,
    );
    assert_eq!(
        character_actions(&plan(&s, &p, 1400)),
        vec![(
            "c1".to_string(),
            "ListedExperienceDisagrees { listed: 150, held: 100 }".to_string()
        )]
    );
    // Fetched again, the listing agrees: fresh.
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 150), 1500);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 150)]),
        1600,
    );
    assert!(character_actions(&plan(&s, &p, 1700)).is_empty());
    // Same second as the fetch: the listing is not newer, so a
    // different value is no proof (the fetch may have landed after).
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 999)]),
        1500,
    );
    assert!(character_actions(&plan(&s, &p, 1700)).is_empty());
    // A body without `experience` (an older build's fetch, a field GGG
    // dropped): no comparison, no proof.
    let mut no_exp = body("c1", "Hero", "Standard", 0);
    no_exp.as_object_mut().unwrap().shift_remove("experience");
    fetch_character(&mut s, "pc", no_exp, 1800);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 1234)]),
        1900,
    );
    assert!(character_actions(&plan(&s, &p, 2000)).is_empty());
    // Past the window: stale, plainly.
    assert_eq!(
        character_actions(&plan(&s, &p, 1800 + 3601)),
        vec![("c1".to_string(), "Stale { age_seconds: 3601 }".to_string())]
    );
}

/// A Hardcore death: the listing moves the character to Standard (the
/// row's league is listing-owned), so the Hardcore plan no longer
/// sees it and the Standard plan fetches it — the body still says
/// Hardcore, and that disagreement is the arm.
#[test]
fn a_league_move_forces_a_fetch_in_the_new_league_and_leaves_the_old() {
    let mut s = store();
    let both = json!({ "version": 3, "realms": { "pc": { "leagues": {
            "Standard": { "characters": "all", "max_age_seconds": 3600 },
            "Hardcore": { "characters": "all", "max_age_seconds": 3600 },
        } } } });
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Hardcore", 100)]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c1", "Hero", "Hardcore", 100), 1100);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100)]),
        1200,
    );
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    store_policy(&mut a, &both);
    let hc = plan_refresh(
        "mock",
        &s.refresh_snapshot("pc", "Hardcore", &a).unwrap(),
        1300,
        None,
    )
    .unwrap();
    assert!(
        hc.actions.is_empty() && hc.skipped_characters.is_empty(),
        "{hc:?}"
    );
    let std = plan_refresh(
        "mock",
        &s.refresh_snapshot("pc", "Standard", &a).unwrap(),
        1300,
        None,
    )
    .unwrap();
    assert_eq!(
        character_actions(&std),
        vec![(
            "c1".to_string(),
            "ListedLeagueDisagrees { listed: \"Standard\", held: \"Hardcore\" }".to_string()
        )]
    );
    let RefreshAction::FetchCharacter { league, .. } = &std.actions[0] else {
        panic!("{:?}", std.actions);
    };
    assert_eq!(league, "Standard");
}

/// Listed `deleted` / `expired` flags skip with a named reason, never
/// a fetch (a 404 hunt counts against the invalid-request threshold);
/// a character the listing gave no league is outside every league's
/// coverage and is reported as such — by id too, never as unknown.
#[test]
fn deleted_expired_and_league_less_characters_are_skipped_never_fetched() {
    let mut s = store();
    let mut gone = entry("c-del", "Gone", "Standard", 1);
    gone["deleted"] = json!(true);
    let mut old = entry("c-exp", "Old", "Standard", 1);
    old["expired"] = json!(true);
    let nowhere = json!({ "id": "c-none", "name": "Nowhere", "level": 1 });
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100), gone, old, nowhere]),
        1000,
    );
    let plan_all = plan(&s, &v3_policy_value(None, Some(json!("all")), 3600), 1500);
    assert_eq!(
        character_actions(&plan_all),
        vec![("c1".to_string(), "NeverFetched".to_string())]
    );
    let mut skips = character_skips(&plan_all);
    skips.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        skips,
        vec![
            ("c-del".to_string(), CharacterSkipReason::Deleted),
            ("c-exp".to_string(), CharacterSkipReason::Expired),
            ("c-none".to_string(), CharacterSkipReason::NoLeague),
        ]
    );
    let by_id = plan(
        &s,
        &v3_policy_value(None, Some(json!(["c-none"])), 3600),
        1500,
    );
    assert!(by_id.actions.is_empty());
    assert_eq!(
        character_skips(&by_id),
        vec![("c-none".to_string(), CharacterSkipReason::NoLeague)]
    );
    assert!(by_id.unknown_characters.is_empty());
    // The Hardcore plan of the same realm reports the league-less
    // character too — it is a realm fact no league key reaches.
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    let hc_policy = json!({ "version": 3, "realms": { "pc": { "leagues": {
            "Hardcore": { "characters": "all", "max_age_seconds": 3600 } } } } });
    store_policy(&mut a, &hc_policy);
    let hc = plan_refresh(
        "mock",
        &s.refresh_snapshot("pc", "Hardcore", &a).unwrap(),
        1500,
        None,
    )
    .unwrap();
    assert_eq!(
        character_skips(&hc),
        vec![("c-none".to_string(), CharacterSkipReason::NoLeague)]
    );
}

/// Dropped by one listing, revived by the next, no fetch between: the
/// store cleared `fetched_at`, so the plan fetches again — the loop
/// restores the facts, not a manual step. And a late fetch under the
/// retired row's name meanwhile is withheld and changes nothing here.
#[test]
fn a_revived_character_is_planned_as_never_fetched() {
    let mut s = store();
    let p = v3_policy_value(None, Some(json!("all")), 3600);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100)]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 100), 1100);
    list_characters(&mut s, "pc", json!([]), 1200);
    let gone = plan(&s, &p, 1250);
    assert!(
        gone.actions.is_empty() && gone.skipped_characters.is_empty(),
        "{gone:?}"
    );
    // The late fetch at the retired location: withheld by the store.
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 120), 1260);
    let still_gone = plan(&s, &p, 1270);
    assert!(still_gone.actions.is_empty(), "{:?}", still_gone.actions);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 120)]),
        1300,
    );
    assert_eq!(
        character_actions(&plan(&s, &p, 1400)),
        vec![("c1".to_string(), "NeverFetched".to_string())]
    );
}

/// A deleted-and-recreated name: the listing names a new id, the old
/// row is retired with its facts, and the plan fetches the new id
/// (never fetched) by the same name — the old id is gone, and a
/// policy still naming it reports it unknown.
#[test]
fn a_recreated_name_plans_the_new_id_only() {
    let mut s = store();
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100)]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 100), 1100);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c2", "Hero", "Standard", 0)]),
        1200,
    );
    let all = plan(&s, &v3_policy_value(None, Some(json!("all")), 3600), 1300);
    assert_eq!(
        character_actions(&all),
        vec![("c2".to_string(), "NeverFetched".to_string())]
    );
    let RefreshAction::FetchCharacter { name, .. } = &all.actions[0] else {
        panic!("{:?}", all.actions);
    };
    assert_eq!(name, "Hero");
    let old = plan(&s, &v3_policy_value(None, Some(json!(["c1"])), 3600), 1300);
    assert!(old.actions.is_empty());
    assert_eq!(old.unknown_characters, vec!["c1".to_string()]);
}

/// A pre-v4 row: no listed entry on record (the migration could not
/// recompute one), a fetched body present. It plans by the window
/// alone — no flags to read, no experience to compare — and panics on
/// nothing.
#[test]
fn a_character_row_without_a_listed_entry_plans_by_the_window_alone() {
    let mut s = store();
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100)]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c1", "Hero", "Standard", 100), 1100);
    let p = v3_policy_value(None, Some(json!("all")), 3600);
    let mut snap = snapshot_with(&s, &p);
    snap.characters[0].listed = Value::Null;
    snap.characters[0].listed_at = Some(1200);
    let fresh = plan_refresh("mock", &snap, 1300, None).unwrap();
    assert_eq!(
        character_skips(&fresh),
        vec![(
            "c1".to_string(),
            CharacterSkipReason::Fresh { age_seconds: 200 }
        )]
    );
    let stale = plan_refresh("mock", &snap, 1100 + 3601, None).unwrap();
    assert_eq!(
        character_actions(&stale),
        vec![
            (
                "list".to_string(),
                "Stale { age_seconds: 3701 }".to_string()
            ),
            ("c1".to_string(), "Stale { age_seconds: 3601 }".to_string()),
        ]
    );
}

/// The character actions decode through the store's own job
/// vocabulary decoder, and a mixed plan's loop closes through the
/// store: two listings, then the fetches each facet owes, then empty.
#[test]
fn a_mixed_plan_closes_through_the_stores_vocabulary() {
    let list = RefreshAction::ListCharacters {
        realm: Realm::Poe2,
        reason: ListingReason::NeverListed,
    };
    let (kind, params) = list.job();
    assert_eq!(
        Endpoint::from_job(kind, &params),
        Some(Endpoint::Characters {
            realm: "poe2".into()
        })
    );
    let fetch = RefreshAction::FetchCharacter {
        realm: Realm::Pc,
        league: "Standard".into(),
        id: "c1".into(),
        name: "Hero".into(),
        reason: FetchReason::NeverFetched,
    };
    let (kind, params) = fetch.job();
    assert_eq!(params, json!({ "realm": "pc", "name": "Hero" }));
    assert_eq!(
        Endpoint::from_job(kind, &params),
        Some(Endpoint::Character {
            realm: "pc".into(),
            name: "Hero".into()
        })
    );

    let mut s = store();
    let p = v3_policy_value(Some(json!("all")), Some(json!("all")), 3600);
    let first = plan(&s, &p, 1000);
    assert!(
        matches!(
            first.actions[..],
            [
                RefreshAction::ListStashes { .. },
                RefreshAction::ListCharacters { .. }
            ]
        ),
        "{:?}",
        first.actions
    );
    let answer = |action: &RefreshAction| match action {
        RefreshAction::ListStashes { .. } => {
            json!({ "stashes": [ { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 } ] })
        }
        RefreshAction::ListCharacters { .. } => {
            json!({ "characters": [ entry("c1", "Hero", "Standard", 100) ] })
        }
        RefreshAction::FetchTab { .. } | RefreshAction::FetchSubstash { .. } => {
            json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": [item("i1")] } })
        }
        RefreshAction::FetchCharacter { .. } => {
            json!({ "character": body("c1", "Hero", "Standard", 100) })
        }
    };
    let apply = |s: &mut FactsWriter, plan: &RefreshPlan, at: i64| {
        for action in &plan.actions {
            let (kind, params) = action.job();
            let endpoint = Endpoint::from_job(kind, &params).unwrap();
            s.record(&endpoint, &params, 200, &answer(action), at)
                .unwrap();
        }
    };
    apply(&mut s, &first, 1000);
    let second = plan(&s, &p, 1001);
    assert!(
        matches!(
            second.actions[..],
            [
                RefreshAction::FetchTab { .. },
                RefreshAction::FetchCharacter { .. }
            ]
        ),
        "{:?}",
        second.actions
    );
    // The envelope round-trips with both facets' bases and lists.
    let json = serde_json::to_value(&second).unwrap();
    assert!(
        json["basis"]["stash_listing"].is_object()
            && json["basis"]["character_listing"].is_object()
    );
    assert_eq!(RefreshPlan::from_value(&json).unwrap(), second);
    apply(&mut s, &second, 1001);
    let third = plan(&s, &p, 1002);
    assert!(third.actions.is_empty(), "{:?}", third.actions);
    assert_eq!(third.skipped_tabs.len(), 1);
    assert_eq!(third.skipped_characters.len(), 1);
}

/// The envelope's league check: a realm-wide `list_characters` is in
/// envelope for any league of its realm; a `fetch_character` for
/// another league is refused; a tab skip kind on a character skip is
/// malformed, as is a smuggled field there.
#[test]
fn realm_wide_actions_are_in_envelope_and_character_skips_parse_strictly() {
    let mut s = store();
    let mut gone = entry("c-del", "Gone", "Standard", 1);
    gone["deleted"] = json!(true);
    list_characters(
        &mut s,
        "pc",
        json!([entry("c1", "Hero", "Standard", 100), gone]),
        1000,
    );
    let p = v3_policy_value(None, Some(json!("all")), 60);
    let plan = plan(&s, &p, 5000);
    let good = serde_json::to_value(&plan).unwrap();
    assert_eq!(good["actions"][0]["action"], "list_characters");
    assert!(good["actions"][0].get("league").is_none());
    assert_eq!(good["skipped_characters"][0]["reason"]["kind"], "deleted");
    assert!(RefreshPlan::from_value(&good).is_ok());
    let mut stray = good.clone();
    stray["actions"][1]["league"] = json!("Hardcore");
    let err = RefreshPlan::from_value(&stray).unwrap_err();
    assert!(err.to_string().contains("Hardcore"), "{err}");
    let mut stray = good.clone();
    stray["actions"][0]["realm"] = json!("poe2");
    assert!(RefreshPlan::from_value(&stray).is_err());
    let mut wrong_kind = good.clone();
    wrong_kind["skipped_characters"][0]["reason"] = json!({ "kind": "folder" });
    assert!(RefreshPlan::from_value(&wrong_kind).is_err());
    for path in [
        &["skipped_characters", "0", "surprise"][..],
        &["skipped_characters", "0", "reason", "surprise"],
        &["basis", "character_listing", "extra"],
        &["actions", "0", "surprise"],
    ] {
        let mut nested = good.clone();
        let mut spot = &mut nested;
        for key in &path[..path.len() - 1] {
            spot = match key.parse::<usize>() {
                Ok(i) => &mut spot[i],
                Err(_) => &mut spot[*key],
            };
        }
        spot[*path.last().unwrap()] = json!(true);
        assert!(
            RefreshPlan::from_value(&nested).is_err(),
            "smuggled field at {path:?} was accepted"
        );
    }
}

/// C42 — a target past the window that a newer listing disputes says the
/// dispute, a character's experience before its league, and the plan is
/// in one order: the listings, then the disputed, the never fetched and
/// the rest, oldest fetch first, tabs before characters.
#[test]
fn c42_a_disputed_target_past_the_window_says_the_dispute_and_ranks_first() {
    let mut s = store();
    let tabs = |count: i64| {
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0, "metadata": { "items": count } },
            { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
            { "id": "t3", "name": "Three", "type": "PremiumStash", "index": 2, "metadata": { "items": 0 } },
        ])
    };
    list(&mut s, tabs(1), 1000);
    fetch(
        &mut s,
        json!({ "id": "t3", "name": "Three", "type": "PremiumStash", "items": [] }),
        1050,
    );
    fetch(
        &mut s,
        json!({ "id": "t1", "name": "One", "type": "PremiumStash", "items": [item("i1")] }),
        1100,
    );
    // c1's listing moves in experience and league, c2's in league alone;
    // c3's agrees, and was fetched first
    list_characters(
        &mut s,
        "pc",
        json!([
            entry("c1", "Hero", "Standard", 100),
            entry("c2", "Other", "Standard", 50),
            entry("c3", "Third", "Standard", 10),
        ]),
        1000,
    );
    fetch_character(&mut s, "pc", body("c3", "Third", "Standard", 10), 1040);
    fetch_character(&mut s, "pc", body("c1", "Hero", "Hardcore", 100), 1100);
    fetch_character(&mut s, "pc", body("c2", "Other", "Hardcore", 50), 1090);
    list(&mut s, tabs(3), 1200);
    list_characters(
        &mut s,
        "pc",
        json!([
            entry("c1", "Hero", "Standard", 150),
            entry("c2", "Other", "Standard", 50),
            entry("c3", "Third", "Standard", 10),
        ]),
        1200,
    );
    let p = v3_policy_value(Some(json!("all")), Some(json!("all")), 3600);
    let plan = plan(&s, &p, 9000);
    let said: Vec<(String, FetchReason)> = plan
        .actions
        .iter()
        .filter_map(|a| match a {
            RefreshAction::FetchTab { id, reason, .. }
            | RefreshAction::FetchCharacter { id, reason, .. } => {
                Some((id.clone(), reason.clone()))
            }
            _ => None,
        })
        .collect();
    assert!(
        matches!(
            plan.actions[..2],
            [
                RefreshAction::ListStashes { .. },
                RefreshAction::ListCharacters { .. }
            ]
        ),
        "{:?}",
        plan.actions
    );
    assert_eq!(
        said,
        [
            // disputed: c2's fetch is the oldest, then t1's and c1's in
            // one second, the tab first
            (
                "c2".to_string(),
                FetchReason::ListedLeagueDisagrees {
                    listed: "Standard".into(),
                    held: "Hardcore".into()
                }
            ),
            (
                "t1".to_string(),
                FetchReason::ListedCountDisagrees { listed: 3, held: 1 }
            ),
            (
                "c1".to_string(),
                FetchReason::ListedExperienceDisagrees {
                    listed: 150,
                    held: 100
                }
            ),
            // never fetched
            ("t2".to_string(), FetchReason::NeverFetched),
            // the rest, oldest first
            ("c3".to_string(), FetchReason::Stale { age_seconds: 7960 }),
            ("t3".to_string(), FetchReason::Stale { age_seconds: 7950 }),
        ]
    );
}

/// C42 — a budget's envelope parses only as its cut can be: a budget of
/// none, more actions than the budget, or a count left out beside fewer
/// actions than the budget, are each refused, by `from_value` and by
/// serde alike.
#[test]
fn c42_a_budgets_envelope_refuses_what_its_cut_cannot_be() {
    let mut s = store();
    list(
        &mut s,
        json!([
            { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
        ]),
        1000,
    );
    let snap = snapshot_with(&s, &all_policy_value(60));
    let cut = plan_refresh("mock", &snap, 5000, NonZeroU64::new(2)).unwrap();
    assert_eq!(cut.logical_requests, 2, "{:?}", cut.actions);
    assert_eq!(
        cut.budget,
        Some(PlanBudget {
            max_requests: NonZeroU64::new(2).unwrap(),
            left_out: 1
        })
    );
    let good = serde_json::to_value(&cut).unwrap();
    assert_eq!(good["budget"], json!({ "max_requests": 2, "left_out": 1 }));
    assert_eq!(RefreshPlan::from_value(&good).unwrap(), cut);
    let refused = |value: &Value, words: &str| {
        let err = RefreshPlan::from_value(value).unwrap_err();
        assert!(matches!(err, PlanError::MalformedPlan { .. }), "{err}");
        assert!(err.to_string().contains(words), "{err}");
        assert!(serde_json::from_value::<RefreshPlan>(value.clone()).is_err());
    };
    let mut none = good.clone();
    none["budget"]["max_requests"] = json!(0);
    refused(&none, "nonzero");
    let mut over = good.clone();
    over["budget"]["max_requests"] = json!(1);
    refused(&over, "over its budget of 1");
    let mut short = good.clone();
    short["budget"]["max_requests"] = json!(3);
    refused(&short, "left 1 out");
    // with nothing left out, fewer actions than the budget is a plan the
    // budget did not cut
    let mut room = good.clone();
    room["budget"] = json!({ "max_requests": 3, "left_out": 0 });
    assert!(RefreshPlan::from_value(&room).is_ok());
    // a budget is one object of its two fields, and a plan given none
    // carries none
    let mut smuggled = good.clone();
    smuggled["budget"]["extra"] = json!(true);
    assert!(RefreshPlan::from_value(&smuggled).is_err());
    let mut null = good;
    null["budget"] = Value::Null;
    assert!(RefreshPlan::from_value(&null).is_err());
    let uncut = plan_refresh("mock", &snap, 5000, None).unwrap();
    assert!(
        serde_json::to_value(&uncut)
            .unwrap()
            .get("budget")
            .is_none()
    );
}

// ---- generated snapshots: what a plan fetches, and in what order -----------

/// Snapshots drawn whole, never through a store: tabs, folders and their
/// children, the pages of a map or unique tab and its empty pages, and
/// characters live, deleted, expired and of no league, each never fetched
/// or fetched inside or past the window, under listings older and newer
/// than the fetch that agree with it and dispute it. Each property below
/// reads the snapshot by its own rules, never the planner's.
/// The request `words` say.
fn request(words: Value) -> RefreshRequest {
    serde_json::from_value(words).unwrap()
}

/// The league's facts with no policy row read, as a request's compile
/// takes them.
fn facts(s: &Store) -> RefreshSnapshot {
    let a = Annotations::open_memory_for("u-1").unwrap();
    s.refresh_facts("pc", "Standard", &a).unwrap()
}

/// What a plan sends, a word an action, in its order.
fn sends(plan: &RefreshPlan) -> Vec<String> {
    let said = |a: &RefreshAction| match a {
        RefreshAction::ListStashes { .. } => "list stashes".to_string(),
        RefreshAction::ListCharacters { .. } => "list characters".to_string(),
        RefreshAction::FetchTab { id, .. } => format!("tab {id}"),
        RefreshAction::FetchSubstash { parent, id, .. } => format!("page {parent}/{id}"),
        RefreshAction::FetchCharacter { id, .. } => format!("character {id}"),
    };
    plan.actions.iter().map(said).collect()
}

/// What GGG lists of the league a request's tests read: a folder holding
/// a plain tab and a map tab, a map tab, a unique tab and two plain tabs.
fn league_listing() -> Value {
    json!([
        { "id": "f", "name": "Old stock", "type": "Folder", "index": 0, "children": [
            { "id": "fc", "name": "Dump", "type": "PremiumStash", "index": 1 },
            { "id": "fm", "name": "Spare maps", "type": "MapStash", "index": 2 } ] },
        { "id": "m1", "name": "Maps", "type": "MapStash", "index": 3 },
        { "id": "u1", "name": "Uniques", "type": "UniqueStash", "index": 4 },
        { "id": "t1", "name": "Sale", "type": "PremiumStash", "index": 5 },
        { "id": "q1", "name": "Quad", "type": "QuadStash", "index": 6 },
    ])
}

/// What GGG answers a fetch of that league's tab or page `id` with: the
/// map tab `m1` names three pages, the second counting no item.
fn league_tab(id: &str) -> Value {
    let page = |id: &str, items: i64| {
        json!({ "id": id, "name": "", "type": "MapStash", "parent": "m1",
                "metadata": { "items": items } })
    };
    let (name, kind) = match id {
        "m1" => {
            return json!({ "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                           "children": [page("s1", 2), page("s2", 0), page("s3", 5)] });
        }
        "s1" | "s3" => {
            let held = if id == "s1" { 2 } else { 5 };
            let items: Vec<Value> = (0..held).map(|k| item(&format!("{id}-{k}"))).collect();
            return json!({ "id": id, "name": "", "type": "MapStash", "parent": "m1",
                           "items": items });
        }
        "fc" => ("Dump", "PremiumStash"),
        "fm" => ("Spare maps", "MapStash"),
        "u1" => ("Uniques", "UniqueStash"),
        "t1" => ("Sale", "PremiumStash"),
        "q1" => ("Quad", "QuadStash"),
        other => panic!("no tab {other} in the league"),
    };
    json!({ "id": id, "name": name, "type": kind, "items": [] })
}

/// That league's page `id` of its map tab, fetched at `at`.
fn fetch_page(s: &mut FactsWriter, id: &str, at: i64) {
    let action = RefreshAction::FetchSubstash {
        realm: Realm::Pc,
        league: "Standard".into(),
        parent: "m1".into(),
        id: id.into(),
        name: "".into(),
        tab_type: "MapStash".into(),
        reason: FetchReason::Selected,
    };
    answer(s, &action, at);
}

/// The realm's two characters, both in the league.
fn league_characters() -> Value {
    json!([
        entry("c1", "Std", "Standard", 5),
        entry("c2", "Bank", "Standard", 7)
    ])
}

/// GGG's answer to one action of a plan over that league, recorded at
/// `at` through the store's own vocabulary.
fn answer(s: &mut FactsWriter, action: &RefreshAction, at: i64) {
    let (kind, params) = action.job();
    let endpoint = Endpoint::from_job(kind, &params).unwrap();
    let body = match action {
        RefreshAction::ListStashes { .. } => json!({ "stashes": league_listing() }),
        RefreshAction::FetchTab { id, .. } | RefreshAction::FetchSubstash { id, .. } => {
            json!({ "stash": league_tab(id) })
        }
        RefreshAction::ListCharacters { .. } => json!({ "characters": league_characters() }),
        RefreshAction::FetchCharacter { id, name, .. } => {
            let experience = if id == "c1" { 5 } else { 7 };
            json!({ "character": body(id, name, "Standard", experience) })
        }
    };
    s.record(&endpoint, &params, 200, &body, at).unwrap();
}

/// That league on record: listed at 1000, its map tab fetched at 1100 and
/// one plain tab at 1200, one character fetched at 1300; and `s0`, the
/// page of a map tab the listing no longer names.
fn request_league() -> FactsWriter {
    let mut s = store();
    list(
        &mut s,
        json!([{ "id": "m0", "name": "Old maps", "type": "MapStash", "index": 0 }]),
        900,
    );
    fetch(
        &mut s,
        json!({ "id": "m0", "name": "Old maps", "type": "MapStash", "items": [], "children": [
                { "id": "s0", "name": "", "type": "MapStash", "parent": "m0",
                  "metadata": { "items": 4 } } ] }),
        910,
    );
    list(&mut s, league_listing(), 1000);
    fetch(&mut s, league_tab("m1"), 1100);
    fetch(&mut s, league_tab("t1"), 1200);
    list_characters(&mut s, "pc", league_characters(), 1000);
    fetch_character(&mut s, "pc", body("c1", "Std", "Standard", 5), 1300);
    s
}

/// C240 (a refresh fetches what its request selects, and nothing stored
/// says what to fetch): a request is read against the listing as it
/// stands at each compile, so "every tab but map and unique tabs" is one
/// request and a tab listed later is in it. A filter chooses neither a
/// folder nor a page whose tab is off the record, so a request by filter
/// skips neither, where a selection's `all` over the same facts reports both;
/// by id a request keeps those skips, and says an id the facts lack.
#[test]
fn c240_a_request_fetches_what_its_filter_chooses_of_the_listing_as_it_stands() {
    let mut s = request_league();
    let every_but = request(json!({ "tabs": { "not_type": ["MapStash", "UniqueStash"] } }));
    let plan = plan_request("mock", &facts(&s), &every_but, 2000, None).unwrap();
    // the listing it is read from first, then the never fetched
    assert_eq!(sends(&plan), ["list stashes", "tab fc", "tab q1", "tab t1"]);
    assert_eq!(
        plan.actions[0],
        RefreshAction::ListStashes {
            realm: Realm::Pc,
            league: "Standard".into(),
            reason: ListingReason::Selected,
        }
    );
    for action in &plan.actions[1..] {
        assert!(
            matches!(
                action,
                RefreshAction::FetchTab {
                    reason: FetchReason::Selected,
                    ..
                }
            ),
            "{action:?}"
        );
    }
    assert!(plan.skipped_tabs.is_empty(), "{:?}", plan.skipped_tabs);
    assert!(plan.unknown_tabs.is_empty());
    // the request is the plan's one authority, and its window is none
    assert_eq!(plan.basis.request.as_ref(), Some(&every_but));
    assert_eq!(
        (plan.basis.policy_revision, &plan.basis.selection),
        (None, &None)
    );
    assert_eq!(plan.max_age_seconds, 0);

    // a tab listed later is in the same request
    let mut later = league_listing();
    let new = json!({ "id": "t9", "name": "New", "type": "CurrencyStash", "index": 7 });
    later.as_array_mut().unwrap().push(new);
    list(&mut s, later, 2100);
    let plan = plan_request("mock", &facts(&s), &every_but, 2200, None).unwrap();
    assert_eq!(
        sends(&plan),
        ["list stashes", "tab fc", "tab q1", "tab t9", "tab t1"]
    );

    // every tab, by a filter of no word: what a selection's `all` fetches,
    // and neither of its skips
    let s = request_league();
    let every = request(json!({ "tabs": {} }));
    let plan = plan_request("mock", &facts(&s), &every, 2000, None).unwrap();
    let all = PlanSelection {
        tabs: Some(Selection::All),
        characters: Vec::new(),
        deep: false,
    };
    let by_selection = plan_selection("mock", &snapshot(&s), &all, 2000, None).unwrap();
    assert_eq!(plan.actions, by_selection.actions);
    let skipped = |plan: &RefreshPlan| -> Vec<(String, SkipReason)> {
        let said = |k: &SkippedTab| (k.id.clone(), k.reason.clone());
        plan.skipped_tabs.iter().map(said).collect()
    };
    let folder_and_orphan = vec![
        ("f".to_string(), SkipReason::Folder),
        (
            "s0".to_string(),
            SkipReason::OrphanedParent {
                parent: "m0".into(),
            },
        ),
    ];
    assert_eq!(skipped(&by_selection), folder_and_orphan);
    assert_eq!(skipped(&plan), []);

    // by id: the folder and the orphan are skipped saying so, a page is
    // fetched by its own id, and an id the facts lack is unknown
    let named = request(json!({ "tabs": { "ids": ["f", "s0", "s1", "ghost"] } }));
    let plan = plan_request("mock", &facts(&s), &named, 2000, None).unwrap();
    assert_eq!(sends(&plan), ["list stashes", "page m1/s1"]);
    assert_eq!(skipped(&plan), folder_and_orphan);
    assert_eq!(plan.unknown_tabs, ["ghost"]);
}

/// C240 — a page of a map or unique tab is fetched where it is named by
/// its own id, or where the request asks for pages and selects its tab,
/// never by its tab's selection alone; the tab is fetched either way. A
/// plan that leaves pages out says, per tab, how many and the items GGG
/// counts in them, in its document: those asking for pages would fetch, so
/// neither an empty page nor one the request's age leaves as it is; one
/// that leaves none out says nothing.
#[test]
fn c240_a_page_is_fetched_by_its_id_or_under_pages_and_what_is_left_out_is_said() {
    let mut s = request_league();
    let listed = facts(&s);
    let plan = |words: Value| plan_request("mock", &listed, &request(words), 2000, None).unwrap();
    let left = |parent: &str, name: &str, pages: u64, items: i64| PagesLeftOut {
        parent: parent.into(),
        name: name.into(),
        pages,
        items,
    };

    // its tab selected, and no page: two pages on record left out, the
    // empty one not counted
    let maps = plan(json!({ "tabs": { "type": "MapStash" } }));
    assert_eq!(sends(&maps), ["list stashes", "tab fm", "tab m1"]);
    assert_eq!(maps.pages_left_out, [left("m1", "Maps", 2, 7)]);
    let document = serde_json::to_value(&maps).unwrap();
    assert_eq!(
        document["pages_left_out"],
        json!([{ "parent": "m1", "name": "Maps", "pages": 2, "items": 7 }])
    );
    assert_eq!(RefreshPlan::from_value(&document).unwrap(), maps);

    // under pages, its pages on record with it: the never fetched first
    // (C42), the empty one skipped as ever
    let with_pages = plan(json!({ "tabs": { "type": "MapStash" }, "pages": true }));
    assert_eq!(
        sends(&with_pages),
        [
            "list stashes",
            "tab fm",
            "page m1/s1",
            "page m1/s3",
            "tab m1"
        ]
    );
    assert_eq!(
        with_pages.skipped_tabs,
        [SkippedTab {
            id: "s2".into(),
            name: "".into(),
            reason: SkipReason::EmptyStub,
        }]
    );
    assert_eq!(with_pages.pages_left_out, []);
    let document = serde_json::to_value(&with_pages).unwrap();
    assert!(document.get("pages_left_out").is_none(), "{document}");
    assert_eq!(RefreshPlan::from_value(&document).unwrap(), with_pages);

    // (the request, what it sends, the pages it leaves out of m1 and
    // the items in them)
    for (words, sent, left_out) in [
        // by id as by filter: the tab's id alone names no page
        (
            json!({ "tabs": { "ids": ["m1"] } }),
            &["list stashes", "tab m1"][..],
            Some((2, 7)),
        ),
        (
            json!({ "tabs": { "ids": ["m1"] }, "pages": true }),
            &["list stashes", "page m1/s1", "page m1/s3", "tab m1"],
            None,
        ),
        // a page named beside its tab is not left out, and the other is
        (
            json!({ "tabs": { "ids": ["m1", "s3"] } }),
            &["list stashes", "page m1/s3", "tab m1"],
            Some((1, 2)),
        ),
        // a page named alone is fetched alone: no tab selected leaves none
        (
            json!({ "tabs": { "ids": ["s1"] } }),
            &["list stashes", "page m1/s1"],
            None,
        ),
        // a folder's children by its name, the map tab among them
        (
            json!({ "tabs": { "folder": "old stock" }, "pages": true }),
            &["list stashes", "tab fc", "tab fm"],
            None,
        ),
    ] {
        let plan = plan(words.clone());
        assert_eq!(sends(&plan), sent, "{words}");
        let want: Vec<PagesLeftOut> = left_out
            .map(|(pages, items)| left("m1", "Maps", pages, items))
            .into_iter()
            .collect();
        assert_eq!(plan.pages_left_out, want, "{words}");
    }

    // each page is judged by the request's age, as if `pages` were asked
    // for: what is left out is what asking for them would fetch, no page
    // the age leaves as it is. Both pages fetched, one 500 seconds ago
    // and one 800
    fetch_page(&mut s, "s1", 1500);
    fetch_page(&mut s, "s3", 1200);
    let fetched = facts(&s);
    for (facts, age, left_out) in [
        (&listed, json!({ "never_fetched": true }), Some((2, 7))),
        (&listed, json!({ "older_than": 86_400 }), Some((2, 7))),
        (&fetched, json!({}), Some((2, 7))),
        (&fetched, json!({ "older_than": 600 }), Some((1, 5))),
        (&fetched, json!({ "older_than": 86_400 }), None),
        (&fetched, json!({ "never_fetched": true }), None),
    ] {
        let plan = |pages: bool| {
            let mut words = json!({ "tabs": { "type": "MapStash" }, "pages": pages });
            for (word, value) in age.as_object().unwrap() {
                words[word] = value.clone();
            }
            plan_request("mock", facts, &request(words), 2000, None).unwrap()
        };
        let want: Vec<PagesLeftOut> = left_out
            .map(|(pages, items)| left("m1", "Maps", pages, items))
            .into_iter()
            .collect();
        let without = plan(false);
        assert_eq!(without.pages_left_out, want, "{age}");
        let added = plan(true).logical_requests - without.logical_requests;
        assert_eq!(added, left_out.map_or(0, |(pages, _)| pages), "{age}");
    }
}

/// C240 — an age judges each selected thing alone. With none, everything
/// selected is fetched however fresh. Under `older_than`, what was never
/// fetched or is older, and a listing never fetched or older, so the same
/// request compiled again over what it fetched sends nothing. Under
/// `never_fetched`, the never fetched alone, a page apart from its tab,
/// and a listing only where none is on record; what was fetched is left
/// saying so, whatever its age. The plan's head says its selection's
/// oldest and newest fetch and how many were never fetched, a page with
/// nothing to fetch apart, so none is left once all of it was fetched,
/// whatever the age then takes of it (C162, one derivation of an age).
#[test]
fn c240_an_age_judges_each_selected_thing_alone_and_the_head_says_the_selection() {
    let mut s = request_league();
    let whole = |age: Value| {
        let mut words = json!({ "tabs": {}, "characters": {}, "pages": true });
        for (word, value) in age.as_object().unwrap() {
            words[word] = value.clone();
        }
        request(words)
    };
    let location = |kind: &str, id: &str, name: &str| FetchedLocation {
        kind: kind.into(),
        id: id.into(),
        name: Some(name.into()),
        realm: "pc".into(),
        league: Some("Standard".into()),
    };
    let head = PlanHead {
        selected: 11,
        // s2, the empty page, is selected and is not among them
        never_fetched: 7,
        oldest_fetch: Some(1100),
        oldest_fetch_location: Some(location("stash", "m1", "Maps")),
        newest_fetch: Some(1300),
        newest_fetch_location: Some(location("character", "c1", "Std")),
    };
    let empty_page = SkippedTab {
        id: "s2".into(),
        name: "".into(),
        reason: SkipReason::EmptyStub,
    };

    // no age: all of it, however fresh, the listings first
    let any = plan_request("mock", &facts(&s), &whole(json!({})), 2000, None).unwrap();
    let all_of_it = [
        "list stashes",
        "list characters",
        "tab fc",
        "tab fm",
        "page m1/s1",
        "page m1/s3",
        "tab u1",
        "tab q1",
        "character c2",
        "tab m1",
        "tab t1",
        "character c1",
    ];
    assert_eq!(sends(&any), all_of_it);
    assert_eq!(any.head.as_ref(), Some(&head));
    assert_eq!(any.max_age_seconds, 0);

    // the never fetched alone: no listing, both being on record, and
    // the map tab is not sent again for its pages
    let never = whole(json!({ "never_fetched": true }));
    let plan = plan_request("mock", &facts(&s), &never, 2000, None).unwrap();
    assert_eq!(sends(&plan), all_of_it[2..9]);
    let fetched = |id: &str, name: &str, age_seconds: i64| SkippedTab {
        id: id.into(),
        name: name.into(),
        reason: SkipReason::Fetched { age_seconds },
    };
    assert_eq!(
        plan.skipped_tabs,
        [
            fetched("m1", "Maps", 900),
            empty_page.clone(),
            fetched("t1", "Sale", 800)
        ]
    );
    assert_eq!(
        plan.skipped_characters,
        [SkippedCharacter {
            id: "c1".into(),
            name: "Std".into(),
            reason: CharacterSkipReason::Fetched { age_seconds: 700 },
        }]
    );
    // the head is the selection's, whatever the age takes of it
    assert_eq!(plan.head.as_ref(), Some(&head));
    assert_eq!(plan.max_age_seconds, 0);
    // where nothing was ever listed, the listings alone
    let unlisted = plan_request("mock", &facts(&store()), &never, 2000, None).unwrap();
    assert_eq!(sends(&unlisted), ["list stashes", "list characters"]);
    for action in &unlisted.actions {
        assert!(
            matches!(
                action,
                RefreshAction::ListStashes {
                    reason: ListingReason::NeverListed,
                    ..
                } | RefreshAction::ListCharacters {
                    reason: ListingReason::NeverListed,
                    ..
                }
            ),
            "{action:?}"
        );
    }
    let nothing = PlanHead {
        selected: 0,
        never_fetched: 0,
        oldest_fetch: None,
        oldest_fetch_location: None,
        newest_fetch: None,
        newest_fetch_location: None,
    };
    assert_eq!(unlisted.head, Some(nothing));
    let document = serde_json::to_value(&unlisted).unwrap();
    assert_eq!(
        document["head"],
        json!({ "selected": 0, "never_fetched": 0 })
    );

    // older than ten minutes, at 2000: every fetch and both listings are,
    // so it is all of it, each saying its age
    let stale = whole(json!({ "older_than": 600 }));
    let first = plan_request("mock", &facts(&s), &stale, 2000, None).unwrap();
    assert_eq!(sends(&first), all_of_it);
    assert_eq!(first.max_age_seconds, 600);
    assert_eq!(first.head.as_ref(), Some(&head));
    assert_eq!(
        first.actions[0],
        RefreshAction::ListStashes {
            realm: Realm::Pc,
            league: "Standard".into(),
            reason: ListingReason::Stale { age_seconds: 1000 },
        }
    );
    assert!(
        matches!(
            &first.actions[9],
            RefreshAction::FetchTab { id, reason: FetchReason::Stale { age_seconds: 900 }, .. }
                if id == "m1"
        ),
        "{:?}",
        first.actions[9]
    );
    let document = serde_json::to_value(&first).unwrap();
    assert_eq!(
        document["head"],
        json!({
            "selected": 11, "never_fetched": 7,
            "oldest_fetch": 1100,
            "oldest_fetch_location": { "kind": "stash", "id": "m1", "name": "Maps",
                                       "realm": "pc", "league": "Standard" },
            "newest_fetch": 1300,
            "newest_fetch_location": { "kind": "character", "id": "c1", "name": "Std",
                                       "realm": "pc", "league": "Standard" },
        })
    );
    assert_eq!(RefreshPlan::from_value(&document).unwrap(), first);
    // run, and compiled again: nothing is sent the second time
    for action in &first.actions {
        answer(&mut s, action, 2000);
    }
    let second = plan_request("mock", &facts(&s), &stale, 2000, None).unwrap();
    assert_eq!(sends(&second), [] as [&str; 0]);
    let fresh = |k: &SkippedTab| k.reason == SkipReason::Fresh { age_seconds: 0 };
    let (fresh, other): (Vec<_>, Vec<_>) = second.skipped_tabs.iter().partition(|k| fresh(k));
    assert_eq!((fresh.len(), other), (8, vec![&empty_page]));
    let head = second.head.as_ref().unwrap();
    assert_eq!(
        (
            head.selected,
            head.never_fetched,
            head.oldest_fetch,
            head.newest_fetch
        ),
        (11, 0, Some(2000), Some(2000))
    );
    // and past the window again, it is sent again
    let third = plan_request("mock", &facts(&s), &stale, 2601, None).unwrap();
    assert_eq!(third.logical_requests, 12);
}

/// C240 with C42 (a plan is cut where it is compiled): a request
/// authorizes its rounds, each the same request compiled again less what
/// the command has sent, under its budget less that count. On a league
/// never listed, a budget of 3 sends the listing and two tabs over its
/// rounds and no request twice, then says what is left and sends nothing;
/// the same command run again sends something new, whatever was fetched in
/// one second. A budget its listings alone would spend is refused before
/// anything is sent, saying the smallest that fetches.
#[test]
fn c240_a_budget_bounds_a_requests_rounds_and_one_its_listings_spend_is_refused() {
    let mut s = store();
    let plain = request(json!({ "tabs": { "not_type": ["MapStash", "UniqueStash"] } }));
    let budget = NonZeroU64::new(3);
    let round = |s: &Store, sent: &Sent| {
        plan_request_after("mock", &facts(s), &plain, 2000, sent, budget).unwrap()
    };
    let cut = |max_requests: u64, left_out: u64| {
        Some(PlanBudget {
            max_requests: NonZeroU64::new(max_requests).unwrap(),
            left_out,
        })
    };
    let mut sent = Sent::default();
    let mut all: Vec<String> = Vec::new();
    let mut send = |s: &mut FactsWriter, sent: &mut Sent, plan: &RefreshPlan| {
        for action in &plan.actions {
            assert!(!sent.holds(action), "sent twice: {action:?}");
            answer(s, action, 2000);
        }
        sent.add(&plan.actions);
        all.extend(sends(plan));
        // each round is a plan of its own, as a document too
        let document = serde_json::to_value(plan).unwrap();
        assert_eq!(&RefreshPlan::from_value(&document).unwrap(), plan);
    };

    // never listed: the listing alone, and nothing known to be left
    let After::Next(first) = round(&s, &sent) else {
        panic!("the first round sends");
    };
    assert_eq!(sends(&first), ["list stashes"]);
    assert_eq!(first.budget, cut(3, 0));
    send(&mut s, &mut sent, &first);
    // listed: its listing was sent, so the two the budget has left are tabs
    let After::Next(second) = round(&s, &sent) else {
        panic!("the second round sends");
    };
    assert_eq!(sends(&second), ["tab fc", "tab t1"]);
    assert_eq!(second.budget, cut(2, 1));
    send(&mut s, &mut sent, &second);
    assert_eq!(sent.count(), 3);
    // spent: what is left, under no budget, and it is not sent
    let After::Spent(left) = round(&s, &sent) else {
        panic!("the budget is spent");
    };
    assert_eq!(sends(&left), ["tab q1"]);
    assert_eq!(left.budget, None);
    assert_eq!(all, ["list stashes", "tab fc", "tab t1"]);

    // the same command again: the tab never fetched goes first (C42), so
    // it sends something new
    let After::Next(again) = round(&s, &Sent::default()) else {
        panic!("a new command sends");
    };
    assert_eq!(sends(&again), ["list stashes", "tab q1", "tab fc"]);
    assert_eq!(again.budget, cut(3, 1));
    // and where all it selects was fetched in one second, the earliest
    // response goes first, so each run takes what the last did not, tabs
    // and characters alike, though the clock never moves
    let mut tied = store();
    let named = request(json!({ "tabs": { "ids": ["t1", "q1"] },
                                "characters": { "ids": ["c1"] } }));
    let old_named = PlanSelection {
        tabs: Some(Selection::Ids(vec!["t1".into(), "q1".into()])),
        characters: vec!["c1".into()],
        deep: false,
    };
    let whole = |s: &Store| plan_request("mock", &facts(s), &named, 2000, None).unwrap();
    for _landing in 0..2 {
        for action in &whole(&tied).actions {
            answer(&mut tied, action, 2000);
        }
    }
    let mut taken = Vec::new();
    for _run in 0..4 {
        // the old selection's plan keeps the snapshot's order (C42)
        let old = plan_selection("mock", &facts(&tied), &old_named, 2000, None).unwrap();
        assert_eq!(sends(&old)[2..], ["tab t1", "tab q1", "character c1"]);
        let run = plan_request("mock", &facts(&tied), &named, 2000, budget).unwrap();
        for action in &run.actions {
            answer(&mut tied, action, 2000);
        }
        taken.extend(sends(&run).split_off(2));
    }
    assert_eq!(taken, ["tab t1", "tab q1", "character c1", "tab t1"]);
    // with enough, a command ends with nothing unsent
    let mut sent = Sent::default();
    let enough = NonZeroU64::new(9);
    let After::Next(whole) =
        plan_request_after("mock", &facts(&s), &plain, 2000, &sent, enough).unwrap()
    else {
        panic!("a new command sends");
    };
    assert_eq!(whole.budget, cut(9, 0));
    sent.add(&whole.actions);
    let After::Done(done) =
        plan_request_after("mock", &facts(&s), &plain, 2000, &sent, enough).unwrap()
    else {
        panic!("nothing is unsent");
    };
    assert_eq!((sends(&done), done.budget), (Vec::new(), cut(5, 0)));

    // a budget the listings spend is refused, on the first plan alone
    let never_listed = facts(&store());
    let refused = |words: Value, budget: u64| {
        let budget = NonZeroU64::new(budget);
        plan_request("mock", &never_listed, &request(words), 2000, budget)
            .map(|plan| sends(&plan))
            .map_err(|e| e.to_string())
    };
    assert_eq!(
        refused(json!({ "tabs": {} }), 1).unwrap_err(),
        "a budget of 1 is spent on the listing this refresh sends first, and nothing is \
         fetched: the smallest budget that fetches is 2"
    );
    let both = json!({ "tabs": {}, "characters": {} });
    assert_eq!(
        refused(both.clone(), 2).unwrap_err(),
        "a budget of 2 is spent on the 2 listings this refresh sends first, and nothing is \
         fetched: the smallest budget that fetches is 3"
    );
    assert_eq!(
        refused(both, 3).unwrap(),
        ["list stashes", "list characters"]
    );
    // a request that sends no listing has none to spend it on
    let never = request(json!({ "tabs": {}, "never_fetched": true }));
    let one = NonZeroU64::new(1);
    let plan = plan_request("mock", &facts(&s), &never, 2000, one).unwrap();
    assert_eq!(sends(&plan), ["tab fm"]);
    // and no later round is refused: its budget spent, it says what is left
    let mut listed = Sent::default();
    listed.add(&first.actions);
    let after = plan_request_after("mock", &facts(&s), &plain, 2000, &listed, one).unwrap();
    assert!(matches!(after, After::Spent(_)), "{after:?}");
}

/// C240 — a request reads no stored policy: its plan over the facts is
/// the same whether the policy's row is absent, names another league, or
/// reads and cannot be compiled, each of which refuses the policy's own
/// plan; and with a row that cannot be read at all, which fails the
/// policy's snapshot, the facts are read, planned and spent all the same.
/// A request for tabs where GGG serves no stash is refused as a
/// selection's is.
#[test]
fn c240_no_stored_policy_changes_a_requests_plan_or_its_spend() {
    let s = request_league();
    let every = request(json!({ "tabs": {}, "characters": {} }));
    let facts = facts(&s);
    assert_eq!(facts.policy, None);
    let want = plan_request("mock", &facts, &every, 2000, None).unwrap();
    assert_eq!(want.logical_requests, 10);
    let row = |value: Value| AnnotationRow {
        scope: SYNC_POLICY_SCOPE.into(),
        key: SYNC_POLICY_KEY.into(),
        kind: SYNC_POLICY_KIND.into(),
        value,
        revision: 1,
        created_at: 1,
        created_at_age: None,
        updated_at: 1,
        updated_at_age: None,
        written_via: "test".into(),
        actor: None,
    };
    let hardcore = json!({ "version": 3, "realms": { "pc": { "leagues": {
        "Hardcore": { "tabs": "all", "max_age_seconds": 60 } } } } });
    for value in [hardcore.clone(), json!({ "version": 99, "realms": {} })] {
        // the facts with the row, as the policy's snapshot carries it
        let with_row = RefreshSnapshot {
            policy: Some(row(value.clone())),
            ..facts.clone()
        };
        assert!(
            plan_refresh("mock", &with_row, 2000, None).is_err(),
            "{value}"
        );
        let plan = plan_request("mock", &with_row, &every, 2000, None).unwrap();
        assert_eq!(plan, want, "{value}");
    }

    // on disk: a readable row, then one that reads and cannot be
    // compiled, then one that cannot be read
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let mut a = Annotations::open_for(&dir, "u-1").unwrap();
    store_policy(&mut a, &hardcore);
    for planted in [None, Some("{\"version\":99,\"realms\":{}}"), Some("{nope")] {
        if let Some(value) = planted {
            rusqlite::Connection::open(acquisition_store::annotations_path(&dir, "u-1"))
                .unwrap()
                .execute(
                    "UPDATE annotations SET value = ?1 WHERE kind = ?2",
                    [value, SYNC_POLICY_KIND],
                )
                .unwrap();
        }
        let read = s.refresh_snapshot("pc", "Standard", &a);
        assert_eq!(read.is_err(), planted == Some("{nope"), "{planted:?}");
        let facts = s.refresh_facts("pc", "Standard", &a).unwrap();
        assert_eq!(facts.policy, None);
        let plan = plan_request("mock", &facts, &every, 2000, None).unwrap();
        assert_eq!(plan.actions, want.actions, "{planted:?}");
        plan.check_spendable("mock", Some("u-1"), &a).unwrap();
    }

    // tabs where GGG serves no stash: refused as a selection's are, and
    // its characters are planned
    let poe2 = RefreshSnapshot {
        realm: "poe2".into(),
        ..facts.clone()
    };
    let refused = plan_request("mock", &poe2, &every, 2000, None).unwrap_err();
    assert_eq!(refused, PlanError::TabsNotTaken { realm: Realm::Poe2 });
    let characters = request(json!({ "characters": {} }));
    plan_request("mock", &poe2, &characters, 2000, None).unwrap();
}

/// C240 — a request's plan names its request as its one authority, and
/// what it says of its selection is its alone: a document naming a
/// request beside another authority, a request's with no head or with a
/// window that is not its request's, another plan's with a head or pages
/// left out, and one whose request no reading takes, are each refused,
/// the last in the request's own words.
#[test]
fn c240_a_requests_plan_names_its_request_alone_and_what_it_says_is_its_own() {
    let s = request_league();
    let stale = request(json!({ "tabs": { "type": "MapStash" }, "older_than": 600 }));
    let plan = plan_request("mock", &facts(&s), &stale, 2000, None).unwrap();
    let document = serde_json::to_value(&plan).unwrap();
    assert_eq!(
        document["basis"]["request"],
        json!({ "tabs": { "type": "MapStash" }, "older_than": 600 })
    );
    assert_eq!(document["plan_schema"], json!(9));
    assert_eq!(RefreshPlan::from_value(&document).unwrap(), plan);
    let refused = |document: &Value| {
        let PlanError::MalformedPlan { detail } = RefreshPlan::from_value(document).unwrap_err()
        else {
            panic!("{document}");
        };
        detail
    };
    let one_of_three = "a plan's basis names a request beside a policy revision or a \
                        selection: it names one of the three";
    let mut beside = document.clone();
    beside["basis"]["policy_revision"] = json!(1);
    assert_eq!(refused(&beside), one_of_three);
    let mut beside = document.clone();
    beside["basis"]["selection"] = json!({ "tabs": "all" });
    assert_eq!(refused(&beside), one_of_three);
    let mut none = document.clone();
    none["basis"]
        .as_object_mut()
        .unwrap()
        .shift_remove("request");
    assert_eq!(
        refused(&none),
        "a plan's basis names none of a policy revision, a selection and a request"
    );
    let mut headless = document.clone();
    headless.as_object_mut().unwrap().shift_remove("head");
    assert_eq!(refused(&headless), "a request's plan carries no `head`");
    let mut window = document.clone();
    window["max_age_seconds"] = json!(60);
    assert_eq!(
        refused(&window),
        "max_age_seconds says 60, but the plan's request gives 600"
    );
    let mut unread = document.clone();
    unread["basis"]["request"]["never_fetched"] = json!(true);
    assert!(
        refused(&unread).contains("`older_than` and `never_fetched` are both given"),
        "{}",
        refused(&unread)
    );

    // a policy's plan and a selection's say nothing of a selection's head
    let policy = plan_refresh(
        "mock",
        &snapshot_with(&s, &all_policy_value(600)),
        2000,
        None,
    );
    let policy = serde_json::to_value(policy.unwrap()).unwrap();
    assert!(policy.get("head").is_none() && policy.get("pages_left_out").is_none());
    assert!(policy["basis"].get("request").is_none(), "{policy}");
    let not_its_own = "`head` and `pages_left_out` are a request's plan's, and this plan's \
                       basis names no request";
    let mut headed = policy.clone();
    headed["head"] = document["head"].clone();
    assert_eq!(refused(&headed), not_its_own);
    let mut paged = policy;
    paged["pages_left_out"] = document["pages_left_out"].clone();
    assert_eq!(refused(&paged), not_its_own);
}

mod generated {
    use super::*;
    use proptest::prelude::*;

    /// The clock every generated plan is compiled at.
    pub(super) const NOW: i64 = 100_000;
    /// The window every generated policy declares.
    pub(super) const WINDOW: u32 = 1_000;

    /// One fetchable target's facts: its fetch's age (none: never
    /// fetched), its listing's age (none: never listed), the count or
    /// the experience the listing says and the one the fetch holds.
    #[derive(Debug, Clone)]
    pub(super) struct Facts {
        fetched: Option<i64>,
        listed: Option<i64>,
        says: i64,
        holds: i64,
    }

    fn age() -> impl Strategy<Value = i64> {
        let w = i64::from(WINDOW);
        prop_oneof![Just(w), Just(w + 1), 0..2 * w]
    }

    fn facts() -> impl Strategy<Value = Facts> {
        (
            prop::option::weighted(0.8, age()),
            prop::option::weighted(0.9, age()),
            0..3i64,
            0..3i64,
        )
            .prop_map(|(fetched, listed, says, holds)| Facts {
                fetched,
                listed,
                says,
                holds,
            })
    }

    /// A top-level tab and what hangs under it.
    #[derive(Debug, Clone)]
    pub(super) enum Shape {
        Plain(Facts),
        Folder(Vec<Facts>),
        Container {
            unique: bool,
            own: Facts,
            pages: Vec<Facts>,
        },
    }

    fn shape() -> impl Strategy<Value = Shape> {
        prop_oneof![
            3 => facts().prop_map(Shape::Plain),
            1 => prop::collection::vec(facts(), 0..3).prop_map(Shape::Folder),
            1 => (any::<bool>(), facts(), prop::collection::vec(facts(), 0..4))
                .prop_map(|(unique, own, pages)| Shape::Container { unique, own, pages }),
        ]
    }

    /// One character: its listed league (none: the listing gave none),
    /// its listing's flags, its facts, and the league its fetched body
    /// says when that differs from the listing's.
    #[derive(Debug, Clone)]
    pub(super) struct Character {
        league: bool,
        deleted: bool,
        expired: bool,
        facts: Facts,
        moved: bool,
        no_experience: bool,
    }

    fn character() -> impl Strategy<Value = Character> {
        (
            prop::bool::weighted(0.9),
            prop::bool::weighted(0.1),
            prop::bool::weighted(0.1),
            facts(),
            prop::bool::weighted(0.2),
            prop::bool::weighted(0.1),
        )
            .prop_map(|(league, deleted, expired, facts, moved, no_experience)| {
                Character {
                    league,
                    deleted,
                    expired,
                    facts,
                    moved,
                    no_experience,
                }
            })
    }

    /// A drawn world: the snapshot's facts, and which ids a policy or a
    /// selection names (a mask over the targets, then `all`).
    #[derive(Debug, Clone)]
    pub(super) struct Drawn {
        pub(super) shapes: Vec<Shape>,
        pub(super) characters: Vec<Character>,
        pub(super) stash_listing: Option<i64>,
        pub(super) character_listing: Option<i64>,
        pub(super) tab_mask: Option<Vec<bool>>,
        pub(super) character_mask: Option<Option<Vec<bool>>>,
    }

    pub(super) fn drawn() -> impl Strategy<Value = Drawn> {
        (
            prop::collection::vec(shape(), 0..7),
            prop::collection::vec(character(), 0..5),
            prop::option::weighted(0.9, age()),
            prop::option::weighted(0.9, age()),
            prop::option::of(prop::collection::vec(any::<bool>(), 24)),
            prop::option::of(prop::option::of(prop::collection::vec(any::<bool>(), 8))),
        )
            .prop_map(
                |(
                    shapes,
                    characters,
                    stash_listing,
                    character_listing,
                    tab_mask,
                    character_mask,
                )| Drawn {
                    shapes,
                    characters,
                    stash_listing,
                    character_listing,
                    tab_mask,
                    character_mask,
                },
            )
    }

    fn tab(id: String, parent: Option<String>, kind: &str, f: Option<&Facts>) -> TabSnapshot {
        TabSnapshot {
            id: id.clone(),
            parent,
            name: format!("Tab {id}"),
            r#type: kind.into(),
            idx: None,
            listed_at: f.and_then(|f| f.listed).map(|a| NOW - a),
            listed_response: None,
            fetched_at: f.and_then(|f| f.fetched).map(|a| NOW - a),
            metadata: match f {
                Some(f) if f.listed.is_some() => json!({ "items": f.says }),
                _ => Value::Null,
            },
            item_count: f.map_or(0, |f| f.holds),
        }
    }

    /// The tabs of a drawn world, in the snapshot's order: each top-level
    /// tab, then what hangs under it.
    pub(super) fn tabs(d: &Drawn) -> Vec<TabSnapshot> {
        let mut out = Vec::new();
        for (i, shape) in d.shapes.iter().enumerate() {
            match shape {
                Shape::Plain(f) => out.push(tab(format!("t{i}"), None, "PremiumStash", Some(f))),
                Shape::Folder(children) => {
                    out.push(tab(format!("f{i}"), None, "Folder", None));
                    for (j, f) in children.iter().enumerate() {
                        out.push(tab(
                            format!("f{i}c{j}"),
                            Some(format!("f{i}")),
                            "PremiumStash",
                            Some(f),
                        ));
                    }
                }
                Shape::Container { unique, own, pages } => {
                    let kind = if *unique { "UniqueStash" } else { "MapStash" };
                    out.push(tab(format!("m{i}"), None, kind, Some(own)));
                    for (j, f) in pages.iter().enumerate() {
                        out.push(tab(
                            format!("m{i}p{j}"),
                            Some(format!("m{i}")),
                            kind,
                            Some(f),
                        ));
                    }
                }
            }
        }
        out
    }

    pub(super) fn characters(d: &Drawn) -> Vec<CharacterSnapshot> {
        d.characters
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let league = c.league.then(|| "Standard".to_string());
                let mut listed = json!({ "id": format!("c{i}"), "name": format!("Hero{i}") });
                if let Some(league) = &league {
                    listed["league"] = json!(league);
                }
                if !c.no_experience {
                    listed["experience"] = json!(c.facts.says);
                }
                if c.deleted {
                    listed["deleted"] = json!(true);
                }
                if c.expired {
                    listed["expired"] = json!(true);
                }
                let fetched = match c.facts.fetched {
                    None => Value::Null,
                    Some(_) => json!({
                        "experience": c.facts.holds,
                        "league": if c.moved { "Hardcore" } else { "Standard" },
                    }),
                };
                CharacterSnapshot {
                    id: format!("c{i}"),
                    name: format!("Hero{i}"),
                    league,
                    class: None,
                    listed_at: c.facts.listed.map(|a| NOW - a),
                    listed_response: None,
                    fetched_at: c.facts.fetched.map(|a| NOW - a),
                    listed: if c.facts.listed.is_some() {
                        listed
                    } else {
                        Value::Null
                    },
                    fetched,
                }
            })
            .collect()
    }

    /// The ids a mask names, `ghost` when it names none (a policy's id
    /// list is never empty).
    fn named(ids: &[String], mask: &[bool]) -> Vec<String> {
        let mut out: Vec<String> = ids
            .iter()
            .zip(mask.iter().cycle())
            .filter(|(_, on)| **on)
            .map(|(id, _)| id.clone())
            .collect();
        if out.is_empty() {
            out.push("ghost".into());
        }
        out
    }

    pub(super) fn tab_selection(d: &Drawn, tabs: &[TabSnapshot]) -> Selection {
        let ids: Vec<String> = tabs.iter().map(|t| t.id.clone()).collect();
        match &d.tab_mask {
            None => Selection::All,
            Some(mask) => Selection::Ids(named(&ids, mask)),
        }
    }

    pub(super) fn character_selection(
        d: &Drawn,
        characters: &[CharacterSnapshot],
    ) -> Option<Selection> {
        let ids: Vec<String> = characters.iter().map(|c| c.id.clone()).collect();
        match &d.character_mask {
            None => None,
            Some(None) => Some(Selection::All),
            Some(Some(mask)) => Some(Selection::Ids(named(&ids, mask))),
        }
    }

    fn listing(age: Option<i64>, response_id: i64) -> Option<ListingBasis> {
        age.map(|a| ListingBasis {
            response_id,
            fetched_at: NOW - a,
        })
    }

    /// The drawn world as a snapshot whose stored policy covers what the
    /// draw names, under [`WINDOW`].
    pub(super) fn snapshot(d: &Drawn) -> RefreshSnapshot {
        let tabs = tabs(d);
        let characters = characters(d);
        let mut league = json!({ "tabs": tab_selection(d, &tabs), "max_age_seconds": WINDOW });
        if let Some(c) = character_selection(d, &characters) {
            league["characters"] = serde_json::to_value(c).unwrap();
        }
        let value =
            json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard": league } } } });
        RefreshSnapshot {
            account_uuid: "u-1".into(),
            account_name: Some("tom".into()),
            realm: "pc".into(),
            league: "Standard".into(),
            taken_at: NOW,
            stash_listing: listing(d.stash_listing, 1),
            tabs,
            character_listing: listing(d.character_listing, 2),
            characters,
            league_listings: Default::default(),
            policy: Some(AnnotationRow {
                scope: SYNC_POLICY_SCOPE.into(),
                key: SYNC_POLICY_KEY.into(),
                kind: SYNC_POLICY_KIND.into(),
                value,
                revision: 1,
                created_at: 1,
                created_at_age: None,
                updated_at: 1,
                updated_at_age: None,
                written_via: "test".into(),
                actor: None,
            }),
            response_watermark: 2,
            fetches: Default::default(),
        }
    }

    /// The test's own reading of what the facts say of one target the
    /// checks let through: a listing newer than its fetch that disagrees
    /// with it (a tab's count; a character's experience, else its
    /// league), never fetched, or fetched at a time.
    #[derive(Debug, Clone, PartialEq)]
    pub(super) enum Reading {
        Disputed { at: i64, reason: FetchReason },
        Never,
        At(i64),
    }

    pub(super) fn tab_reading(t: &TabSnapshot) -> Reading {
        let Some(at) = t.fetched_at else {
            return Reading::Never;
        };
        let says = t.metadata.get("items").and_then(Value::as_i64);
        match (t.listed_at, says) {
            (Some(listed_at), Some(listed)) if listed_at > at && listed != t.item_count => {
                Reading::Disputed {
                    at,
                    reason: FetchReason::ListedCountDisagrees {
                        listed,
                        held: t.item_count,
                    },
                }
            }
            _ => Reading::At(at),
        }
    }

    pub(super) fn character_reading(c: &CharacterSnapshot) -> Reading {
        let Some(at) = c.fetched_at else {
            return Reading::Never;
        };
        if c.listed_at.is_some_and(|l| l > at) {
            let listed = c.listed.get("experience").and_then(Value::as_i64);
            let held = c.fetched.get("experience").and_then(Value::as_i64);
            if let (Some(listed), Some(held)) = (listed, held)
                && listed != held
            {
                return Reading::Disputed {
                    at,
                    reason: FetchReason::ListedExperienceDisagrees { listed, held },
                };
            }
            let held = c.fetched.get("league").and_then(Value::as_str);
            if let (Some(listed), Some(held)) = (c.league.as_deref(), held)
                && listed != held
            {
                return Reading::Disputed {
                    at,
                    reason: FetchReason::ListedLeagueDisagrees {
                        listed: listed.into(),
                        held: held.into(),
                    },
                };
            }
        }
        Reading::At(at)
    }

    /// Whether the checks that stand before any reading of freshness let
    /// a covered tab through: its league listed, not a folder, not a
    /// page counting none over nothing held.
    pub(super) fn tab_may_be_fetched(s: &RefreshSnapshot, t: &TabSnapshot) -> bool {
        s.stash_listing.is_some() && t.r#type != "Folder" && !empty_page(s, t)
    }

    /// Whether a tab is a page counting none over nothing held.
    fn empty_page(s: &RefreshSnapshot, t: &TabSnapshot) -> bool {
        let page = t.parent.as_deref().is_some_and(|p| {
            s.tabs
                .iter()
                .any(|o| o.id == p && matches!(o.r#type.as_str(), "MapStash" | "UniqueStash"))
        });
        page && t.metadata.get("items").and_then(Value::as_i64) == Some(0) && t.item_count == 0
    }

    /// The same checks for a covered character: its realm listed, a
    /// league, neither deleted nor expired.
    pub(super) fn character_may_be_fetched(s: &RefreshSnapshot, c: &CharacterSnapshot) -> bool {
        let flag = |k: &str| c.listed.get(k).and_then(Value::as_bool) == Some(true);
        s.character_listing.is_some() && c.league.is_some() && !flag("deleted") && !flag("expired")
    }

    /// A policy plan fetches what is disputed, never fetched, or past
    /// the window, by the test's own reading.
    pub(super) fn due(r: &Reading) -> bool {
        match r {
            Reading::Disputed { .. } | Reading::Never => true,
            Reading::At(at) => NOW - at > i64::from(WINDOW),
        }
    }

    /// The tab or page a fetch action names.
    pub(super) fn fetched_tab(a: &RefreshAction) -> Option<&str> {
        match a {
            RefreshAction::FetchTab { id, .. } | RefreshAction::FetchSubstash { id, .. } => {
                Some(id)
            }
            _ => None,
        }
    }

    pub(super) fn fetched_character(a: &RefreshAction) -> Option<&str> {
        match a {
            RefreshAction::FetchCharacter { id, .. } => Some(id),
            _ => None,
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]

        /// C42 (a plan is cut where it is compiled) rests on this: every
        /// target the policy covers is fetched or skipped, once, and one
        /// the checks let through is fetched exactly where the facts say
        /// it was never fetched, is past the window, or a newer listing
        /// disputes it.
        #[test]
        fn every_covered_target_is_fetched_or_skipped_once_and_fetched_where_due(d in drawn()) {
            let s = snapshot(&d);
            let plan = plan_refresh("mock", &s, NOW, None).unwrap();
            let tab_cover = tab_selection(&d, &s.tabs);
            for t in &s.tabs {
                let fetches = plan.actions.iter().filter(|a| fetched_tab(a) == Some(&t.id)).count();
                let skips = plan.skipped_tabs.iter().filter(|k| k.id == t.id).count();
                if !tab_cover.covers_tab(&t.id, t.parent.as_deref()) {
                    prop_assert_eq!(fetches + skips, 0, "{} is not covered", t.id);
                    continue;
                }
                prop_assert_eq!(fetches + skips, 1, "{}: {:?}", t.id, plan);
                let want = tab_may_be_fetched(&s, t) && due(&tab_reading(t));
                prop_assert_eq!(fetches == 1, want, "{}: {:?} {:?}", t.id, t, plan);
            }
            let character_cover = character_selection(&d, &s.characters);
            for c in &s.characters {
                let fetches = plan.actions.iter().filter(|a| fetched_character(a) == Some(&c.id)).count();
                let skips = plan.skipped_characters.iter().filter(|k| k.id == c.id).count();
                if !character_cover.as_ref().is_some_and(|k| k.covers_id(&c.id)) {
                    prop_assert_eq!(fetches + skips, 0, "{} is not covered", c.id);
                    continue;
                }
                prop_assert_eq!(fetches + skips, 1, "{}: {:?}", c.id, plan);
                let want = character_may_be_fetched(&s, c) && due(&character_reading(c));
                prop_assert_eq!(fetches == 1, want, "{}: {:?} {:?}", c.id, c, plan);
            }
        }

        /// C42: a plan's actions, of a policy plan and a selection plan
        /// alike, are its listings (the stashes', then the characters'),
        /// then its fetches ranked by the test's own reading: disputed,
        /// never fetched, the rest; the oldest fetch first; tabs before
        /// characters; the snapshot's order. A policy plan's fetch says
        /// what the reading says, a dispute over its age; a selection's
        /// says `selected`.
        #[test]
        fn the_actions_are_ranked_likeliest_changed_first(d in drawn(), deep in any::<bool>()) {
            let s = snapshot(&d);
            let policy = plan_refresh("mock", &s, NOW, None).unwrap();
            let selected = plan_selection("mock", &s, &selection(&d, &s, deep), NOW, None).unwrap();
            for (plan, by_policy) in [(&policy, true), (&selected, false)] {
                let listings = plan.actions.iter().take_while(|a| is_listing(a)).count();
                let lists: Vec<u8> = plan.actions[..listings]
                    .iter()
                    .map(|a| u8::from(matches!(a, RefreshAction::ListCharacters { .. })))
                    .collect();
                prop_assert!(lists.windows(2).all(|w| w[0] < w[1]), "{:?}", plan.actions);
                let fetches = &plan.actions[listings..];
                prop_assert!(!fetches.iter().any(is_listing), "{:?}", plan.actions);
                let keys: Vec<_> = fetches.iter().map(|a| key(&s, a)).collect();
                prop_assert!(
                    keys.windows(2).all(|w| w[0] < w[1]),
                    "{:?}\n{:?}",
                    keys,
                    plan.actions
                );
                for a in fetches {
                    let want = match (by_policy, reading(&s, a)) {
                        (false, _) => FetchReason::Selected,
                        (true, Reading::Disputed { reason, .. }) => reason,
                        (true, Reading::Never) => FetchReason::NeverFetched,
                        (true, Reading::At(at)) => FetchReason::Stale { age_seconds: NOW - at },
                    };
                    prop_assert_eq!(fetch_reason(a), &want, "{:?}", a);
                }
            }
        }

        /// C42: for every budget from one to past the plan's length, of
        /// a policy plan and a selection plan alike, the plan under it is
        /// the first that many actions of the plan under none, its
        /// `left_out` the rest, and all else equal but the budget and the
        /// two counts; and it round-trips.
        #[test]
        fn a_budget_keeps_the_first_n_and_counts_the_rest(d in drawn(), deep in any::<bool>()) {
            let s = snapshot(&d);
            let pick = selection(&d, &s, deep);
            let compile = |budget: Option<NonZeroU64>| {
                (
                    plan_refresh("mock", &s, NOW, budget).unwrap(),
                    plan_selection("mock", &s, &pick, NOW, budget).unwrap(),
                )
            };
            let (policy, selected) = compile(None);
            prop_assert_eq!(policy.budget, None);
            prop_assert_eq!(selected.budget, None);
            for uncut in [&policy, &selected] {
                prop_assert!(serde_json::to_value(uncut).unwrap().get("budget").is_none());
            }
            let longest = policy.actions.len().max(selected.actions.len());
            for n in 1..=longest as u64 + 1 {
                let max_requests = NonZeroU64::new(n).unwrap();
                let (cut_policy, cut_selected) = compile(Some(max_requests));
                for (cut, uncut) in [(&cut_policy, &policy), (&cut_selected, &selected)] {
                    let kept = uncut.actions.len().min(n as usize);
                    let want = RefreshPlan {
                        actions: uncut.actions[..kept].to_vec(),
                        logical_requests: kept as u64,
                        wire_sends: wire_estimate(kept as u64),
                        budget: Some(PlanBudget {
                            max_requests,
                            left_out: (uncut.actions.len() - kept) as u64,
                        }),
                        ..uncut.clone()
                    };
                    prop_assert_eq!(cut, &want);
                    let value = serde_json::to_value(cut).unwrap();
                    prop_assert_eq!(&RefreshPlan::from_value(&value).unwrap(), cut);
                    prop_assert_eq!(&serde_json::from_value::<RefreshPlan>(value).unwrap(), cut);
                }
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// C42, the loop: a policy plan under a budget of `n`, each
        /// action's response recorded through the store, planned again
        /// until a plan under no budget is empty, at one clock. No round
        /// sends more than `n`, no request is sent twice, and each round
        /// is the first `n` of the plan its own snapshot compiles under
        /// none.
        #[test]
        fn a_budgets_rounds_close_the_loop_each_the_first_n_of_its_plan(
            w in world(),
            n in 1..6u64,
        ) {
            rounds(&w, NonZeroU64::new(n).unwrap());
        }

        /// C42: over a world already listed, whose responses move no
        /// listing and no count, the rounds under a budget, end to end,
        /// are the first plan under none.
        #[test]
        fn over_a_world_already_listed_the_rounds_are_the_first_plan(
            w in world().prop_map(already_listed),
            n in 1..6u64,
        ) {
            let s = seeded(&w);
            let first = plan_refresh("mock", &snapshot_with(&s, &loop_policy()), NOW, None).unwrap();
            let sent = rounds(&w, NonZeroU64::new(n).unwrap());
            prop_assert_eq!(sent, first.actions);
        }
    }

    /// A world the loop asks: plain tabs, the children of one folder, the
    /// pages of one map tab and characters, each with the count (or the
    /// experience) the world holds and, before the loop, what the store
    /// holds of it; and how long before the loop each listing was taken.
    #[derive(Debug, Clone)]
    pub(super) struct World {
        plain: Vec<(i64, Option<Held>)>,
        children: Vec<(i64, Option<Held>)>,
        pages: Vec<i64>,
        characters: Vec<(i64, Option<Held>)>,
        stash_listed: Option<i64>,
        characters_listed: Option<i64>,
    }

    /// A fetch before the loop: its age, and the count it held.
    #[derive(Debug, Clone)]
    pub(super) struct Held {
        age: i64,
        holds: i64,
    }

    fn held() -> impl Strategy<Value = Option<Held>> {
        prop::option::of((age(), 0..3i64).prop_map(|(age, holds)| Held { age, holds }))
    }

    fn entries() -> impl Strategy<Value = Vec<(i64, Option<Held>)>> {
        prop::collection::vec((0..3i64, held()), 0..4)
    }

    pub(super) fn world() -> impl Strategy<Value = World> {
        (
            entries(),
            entries(),
            prop::collection::vec(0..3i64, 0..3),
            entries(),
            prop::option::weighted(0.7, age()),
            prop::option::weighted(0.7, age()),
        )
            .prop_map(
                |(plain, children, pages, characters, stash_listed, characters_listed)| World {
                    plain,
                    children,
                    pages,
                    characters,
                    stash_listed,
                    characters_listed,
                },
            )
    }

    /// The world listed before the loop, with no map tab to reveal pages,
    /// and every fetch since its listing holding what the listing says:
    /// a response then moves no listing and no count.
    pub(super) fn already_listed(mut w: World) -> World {
        let listed = |l: Option<i64>| l.or(Some(i64::from(WINDOW) / 2));
        w.stash_listed = listed(w.stash_listed);
        w.characters_listed = listed(w.characters_listed);
        w.pages.clear();
        let agree = |entries: &mut Vec<(i64, Option<Held>)>, listed: i64| {
            for (count, held) in entries.iter_mut() {
                if let Some(h) = held
                    && h.age <= listed
                {
                    h.holds = *count;
                }
            }
        };
        agree(&mut w.plain, w.stash_listed.unwrap());
        agree(&mut w.children, w.stash_listed.unwrap());
        agree(&mut w.characters, w.characters_listed.unwrap());
        w
    }

    pub(super) fn loop_policy() -> Value {
        v3_policy_value(Some(json!("all")), Some(json!("all")), WINDOW)
    }

    fn items_of(id: &str, n: i64) -> Vec<Value> {
        (0..n).map(|k| item(&format!("{id}-{k}"))).collect()
    }

    impl World {
        fn stash_listing(&self) -> Value {
            let mut out: Vec<Value> = self
                .plain
                .iter()
                .enumerate()
                .map(|(i, (n, _))| {
                    json!({ "id": format!("t{i}"), "name": format!("Tab {i}"), "type": "PremiumStash",
                            "index": i, "metadata": { "items": n } })
                })
                .collect();
            if !self.children.is_empty() {
                let children: Vec<Value> = self
                    .children
                    .iter()
                    .enumerate()
                    .map(|(j, (n, _))| {
                        json!({ "id": format!("fc{j}"), "name": format!("Child {j}"),
                                "type": "PremiumStash", "index": 20 + j, "metadata": { "items": n } })
                    })
                    .collect();
                out.push(
                    json!({ "id": "f", "name": "Folder", "type": "Folder", "index": 10,
                                 "children": children }),
                );
            }
            if !self.pages.is_empty() {
                out.push(json!({ "id": "m", "name": "Maps", "type": "MapStash", "index": 40 }));
            }
            Value::Array(out)
        }

        fn tab(&self, id: &str, holds: Option<i64>) -> Value {
            if id == "m" {
                let stubs: Vec<Value> = self
                    .pages
                    .iter()
                    .enumerate()
                    .map(|(j, n)| {
                        json!({ "id": format!("mp{j}"), "name": "", "type": "MapStash",
                                "parent": "m", "metadata": { "items": n } })
                    })
                    .collect();
                return json!({ "id": "m", "name": "Maps", "type": "MapStash", "items": [],
                               "children": stubs });
            }
            let (name, count) = match id.strip_prefix("fc") {
                Some(j) => (
                    format!("Child {j}"),
                    self.children[j.parse::<usize>().unwrap()].0,
                ),
                None => {
                    let i = id.strip_prefix('t').unwrap();
                    (
                        format!("Tab {i}"),
                        self.plain[i.parse::<usize>().unwrap()].0,
                    )
                }
            };
            json!({ "id": id, "name": name, "type": "PremiumStash",
                    "items": items_of(id, holds.unwrap_or(count)) })
        }

        fn page(&self, id: &str) -> Value {
            let j: usize = id.strip_prefix("mp").unwrap().parse().unwrap();
            json!({ "id": id, "name": "", "type": "MapStash", "parent": "m",
                    "items": items_of(id, self.pages[j]) })
        }

        fn character_listing(&self) -> Value {
            Value::Array(
                self.characters
                    .iter()
                    .enumerate()
                    .map(|(i, (xp, _))| {
                        entry(&format!("c{i}"), &format!("Hero{i}"), "Standard", *xp)
                    })
                    .collect(),
            )
        }

        fn character(&self, name: &str, holds: Option<i64>) -> Value {
            let i: usize = name.strip_prefix("Hero").unwrap().parse().unwrap();
            body(
                &format!("c{i}"),
                name,
                "Standard",
                holds.unwrap_or(self.characters[i].0),
            )
        }

        /// What the world answers one action with, recorded at `at`.
        fn answer(&self, s: &mut FactsWriter, action: &RefreshAction, at: i64) {
            let (kind, params) = action.job();
            let endpoint = Endpoint::from_job(kind, &params).unwrap();
            let body = match action {
                RefreshAction::ListStashes { .. } => json!({ "stashes": self.stash_listing() }),
                RefreshAction::FetchTab { id, .. } => json!({ "stash": self.tab(id, None) }),
                RefreshAction::FetchSubstash { id, .. } => json!({ "stash": self.page(id) }),
                RefreshAction::ListCharacters { .. } => {
                    json!({ "characters": self.character_listing() })
                }
                RefreshAction::FetchCharacter { name, .. } => {
                    json!({ "character": self.character(name, None) })
                }
            };
            s.record(&endpoint, &params, 200, &body, at).unwrap();
        }
    }

    /// The store before the loop: each facet listed long before, then
    /// its fetches and its last listing in the order of their times.
    pub(super) fn seeded(w: &World) -> FactsWriter {
        let mut s = store();
        enum Seed {
            Stashes,
            Characters,
            Tab(String, i64),
            Character(String, i64),
        }
        let mut seeds: Vec<(i64, Seed)> = Vec::new();
        if let Some(listed) = w.stash_listed {
            list(&mut s, w.stash_listing(), 2);
            seeds.push((NOW - listed, Seed::Stashes));
            let tabs = w
                .plain
                .iter()
                .enumerate()
                .map(|(i, e)| (format!("t{i}"), e));
            let children = w
                .children
                .iter()
                .enumerate()
                .map(|(j, e)| (format!("fc{j}"), e));
            for (id, (_, held)) in tabs.chain(children) {
                if let Some(h) = held {
                    seeds.push((NOW - h.age, Seed::Tab(id, h.holds)));
                }
            }
        }
        if let Some(listed) = w.characters_listed {
            list_characters(&mut s, "pc", w.character_listing(), 2);
            seeds.push((NOW - listed, Seed::Characters));
            for (i, (_, held)) in w.characters.iter().enumerate() {
                if let Some(h) = held {
                    seeds.push((NOW - h.age, Seed::Character(format!("Hero{i}"), h.holds)));
                }
            }
        }
        seeds.sort_by_key(|(at, _)| *at);
        for (at, seed) in seeds {
            match seed {
                Seed::Stashes => list(&mut s, w.stash_listing(), at),
                Seed::Characters => list_characters(&mut s, "pc", w.character_listing(), at),
                Seed::Tab(id, holds) => fetch(&mut s, w.tab(&id, Some(holds)), at),
                Seed::Character(name, holds) => {
                    fetch_character(&mut s, "pc", w.character(&name, Some(holds)), at)
                }
            }
        }
        s
    }

    /// The loop under `budget` over the seeded world, at [`NOW`]: each
    /// round the cut plan of its snapshot, held to the first actions of
    /// the uncut plan of that snapshot and to the budget, each request
    /// sent once; until the uncut plan is empty. What was sent, in order.
    pub(super) fn rounds(w: &World, budget: NonZeroU64) -> Vec<RefreshAction> {
        let mut s = seeded(w);
        let mut sent: Vec<RefreshAction> = Vec::new();
        let mut requests = std::collections::BTreeSet::new();
        for _round in 0..200 {
            let snap = snapshot_with(&s, &loop_policy());
            let uncut = plan_refresh("mock", &snap, NOW, None).unwrap();
            if uncut.actions.is_empty() {
                return sent;
            }
            let cut = plan_refresh("mock", &snap, NOW, Some(budget)).unwrap();
            assert!(cut.logical_requests <= budget.get(), "{cut:?}");
            assert!(!cut.actions.is_empty(), "{cut:?}");
            assert_eq!(cut.actions, uncut.actions[..cut.actions.len()]);
            for action in &cut.actions {
                let (kind, params) = action.job();
                let request = Endpoint::from_job(kind, &params).unwrap();
                assert!(
                    requests.insert(format!("{request:?}")),
                    "sent twice: {action:?}"
                );
                w.answer(&mut s, action, NOW);
                sent.push(action.clone());
            }
        }
        panic!("the loop did not close in 200 rounds: {sent:?}");
    }

    /// A selection over a drawn world: the tabs its mask names (or all),
    /// the characters its mask names (or none), under `deep` or not.
    pub(super) fn selection(d: &Drawn, s: &RefreshSnapshot, deep: bool) -> PlanSelection {
        let characters = match character_selection(d, &s.characters) {
            None => Vec::new(),
            Some(Selection::All) => s.characters.iter().map(|c| c.id.clone()).collect(),
            Some(Selection::Ids(ids)) => ids,
        };
        PlanSelection {
            tabs: Some(tab_selection(d, &s.tabs)),
            characters,
            deep,
        }
    }

    pub(super) fn is_listing(a: &RefreshAction) -> bool {
        matches!(
            a,
            RefreshAction::ListStashes { .. } | RefreshAction::ListCharacters { .. }
        )
    }

    fn fetch_reason(a: &RefreshAction) -> &FetchReason {
        match a {
            RefreshAction::FetchTab { reason, .. }
            | RefreshAction::FetchSubstash { reason, .. }
            | RefreshAction::FetchCharacter { reason, .. } => reason,
            other => panic!("not a fetch: {other:?}"),
        }
    }

    /// The test's own reading of the target a fetch names.
    fn reading(s: &RefreshSnapshot, a: &RefreshAction) -> Reading {
        if let Some(id) = fetched_tab(a) {
            tab_reading(s.tabs.iter().find(|t| t.id == id).unwrap())
        } else {
            let id = fetched_character(a).unwrap();
            character_reading(s.characters.iter().find(|c| c.id == id).unwrap())
        }
    }

    /// The test's own key of a fetch: its reading's class, the fetch it
    /// holds, its facet, its place in the snapshot.
    fn key(s: &RefreshSnapshot, a: &RefreshAction) -> (u8, Option<i64>, u8, usize) {
        let (class, at) = match reading(s, a) {
            Reading::Disputed { at, .. } => (0, Some(at)),
            Reading::Never => (1, None),
            Reading::At(at) => (2, Some(at)),
        };
        let (facet, index) = match fetched_tab(a) {
            Some(id) => (0, s.tabs.iter().position(|t| t.id == id).unwrap()),
            None => {
                let id = fetched_character(a).unwrap();
                (1, s.characters.iter().position(|c| c.id == id).unwrap())
            }
        };
        (class, at, facet, index)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        /// C240, one compile: a request says again what a selection and a
        /// policy say, and plans the same. By id, with `pages` for
        /// `deep`, it is the selection's plan; every one under a window,
        /// with pages, it is the plan of a policy covering all under that
        /// window. They differ where a filter chooses and `all` covers:
        /// a folder and a character of no league, which a selection's
        /// and a policy's plans skip and a filter does not choose. Under
        /// `never_fetched` it fetches exactly what the checks let
        /// through and no fetch holds, and a listing where none is on
        /// record.
        #[test]
        fn a_request_plans_what_the_selection_and_the_policy_it_says_again_plan(
            d in drawn(),
            deep in any::<bool>(),
        ) {
            let s = snapshot(&d);
            let folder = |id: &str| s.tabs.iter().any(|t| t.id == id && t.r#type == "Folder");
            let no_league =
                |id: &str| s.characters.iter().any(|c| c.id == id && c.league.is_none());
            let facet = |selection: Option<&Selection>| match selection {
                None => None,
                Some(Selection::All) => Some(json!({})),
                Some(Selection::Ids(ids)) => Some(json!({ "ids": ids })),
            };
            let asked = |tabs: Option<Value>, characters: Option<Value>, more: Value| {
                let mut words = more;
                for (word, facet) in [("tabs", tabs), ("characters", characters)] {
                    if let Some(facet) = facet {
                        words[word] = facet;
                    }
                }
                plan_request("mock", &s, &request(words), NOW, None).unwrap()
            };
            // what the other plan skips, less what a filter does not choose
            let kept_tabs = |plan: &RefreshPlan, by_filter: bool| -> Vec<SkippedTab> {
                let kept = |k: &&SkippedTab| !(by_filter && folder(&k.id));
                plan.skipped_tabs.iter().filter(kept).cloned().collect()
            };
            let kept_characters = |plan: &RefreshPlan, by_filter: bool| -> Vec<SkippedCharacter> {
                let kept = |k: &&SkippedCharacter| !(by_filter && no_league(&k.id));
                plan.skipped_characters.iter().filter(kept).cloned().collect()
            };

            let pick = selection(&d, &s, deep);
            let selected = plan_selection("mock", &s, &pick, NOW, None).unwrap();
            let characters = (!pick.characters.is_empty()).then(|| json!({ "ids": pick.characters }));
            let plan = asked(facet(pick.tabs.as_ref()), characters, json!({ "pages": deep }));
            let every_tab = matches!(pick.tabs, Some(Selection::All));
            prop_assert_eq!(&plan.actions, &selected.actions);
            prop_assert_eq!(&plan.skipped_tabs, &kept_tabs(&selected, every_tab));
            prop_assert_eq!(&plan.unknown_tabs, &selected.unknown_tabs);
            prop_assert_eq!(&plan.skipped_characters, &selected.skipped_characters);
            prop_assert_eq!(&plan.unknown_characters, &selected.unknown_characters);
            prop_assert_eq!(plan.max_age_seconds, 0);

            let cover = character_selection(&d, &s.characters);
            if d.tab_mask.is_none() {
                let policy = plan_refresh("mock", &s, NOW, None).unwrap();
                let window = json!({ "pages": true, "older_than": WINDOW });
                let plan = asked(Some(json!({})), facet(cover.as_ref()), window);
                let every_character = matches!(cover, Some(Selection::All));
                prop_assert_eq!(&plan.actions, &policy.actions);
                prop_assert_eq!(&plan.skipped_tabs, &kept_tabs(&policy, true));
                prop_assert_eq!(&plan.unknown_tabs, &policy.unknown_tabs);
                prop_assert_eq!(&plan.skipped_characters, &kept_characters(&policy, every_character));
                prop_assert_eq!(&plan.unknown_characters, &policy.unknown_characters);
                prop_assert_eq!(plan.max_age_seconds, policy.max_age_seconds);
            }

            let never = json!({ "pages": true, "never_fetched": true });
            let plan = asked(Some(json!({})), Some(json!({})), never);
            let lists = |a: &RefreshAction, stashes: bool| {
                is_listing(a) && matches!(a, RefreshAction::ListStashes { .. }) == stashes
            };
            for (stashes, basis) in [(true, &s.stash_listing), (false, &s.character_listing)] {
                let listed = plan.actions.iter().any(|a| lists(a, stashes));
                prop_assert_eq!(listed, basis.is_none(), "{:?}", plan.actions);
            }
            for t in s.tabs.iter().filter(|t| t.r#type != "Folder") {
                let fetched = plan.actions.iter().any(|a| fetched_tab(a) == Some(&t.id));
                let skips = plan.skipped_tabs.iter().filter(|k| k.id == t.id).count();
                let want = tab_may_be_fetched(&s, t) && tab_reading(t) == Reading::Never;
                prop_assert_eq!((fetched, skips), (want, usize::from(!want)), "{:?} {:?}", t, plan);
            }
            for c in s.characters.iter().filter(|c| c.league.is_some()) {
                let fetched = plan.actions.iter().any(|a| fetched_character(a) == Some(&c.id));
                let skips = plan.skipped_characters.iter().filter(|k| k.id == c.id).count();
                let want = character_may_be_fetched(&s, c) && character_reading(c) == Reading::Never;
                prop_assert_eq!((fetched, skips), (want, usize::from(!want)), "{:?} {:?}", c, plan);
            }
            // whatever the age, the head is of the whole selection
            let head = plan.head.as_ref().unwrap();
            let chosen_tabs = s.tabs.iter().filter(|t| t.r#type != "Folder");
            let chosen_characters = s.characters.iter().filter(|c| c.league.is_some());
            let fetches: Vec<Option<i64>> = chosen_tabs
                .map(|t| t.fetched_at)
                .chain(chosen_characters.map(|c| c.fetched_at))
                .collect();
            prop_assert_eq!(head.selected, fetches.len() as u64);
            let never_fetched = fetches.iter().filter(|at| at.is_none()).count();
            let no_wait = |t: &&TabSnapshot| t.fetched_at.is_none() && empty_page(&s, t);
            let no_wait = s.tabs.iter().filter(no_wait).count();
            prop_assert_eq!(head.never_fetched, (never_fetched - no_wait) as u64);
            prop_assert_eq!(head.oldest_fetch, fetches.iter().flatten().min().copied());
            prop_assert_eq!(head.newest_fetch, fetches.iter().flatten().max().copied());
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// C240 with C42, the rounds of a command: a request compiled
        /// again each round over what the last round's answers left,
        /// less what the command has sent, at one clock. Each round is
        /// the first of what its own snapshot's plan under no budget
        /// leaves unsent, as many as the budget has left, and says that
        /// remainder; no request is sent twice; the rounds together send
        /// no more than the budget; and the command ends with nothing
        /// unsent, or with its budget spent and what is left said under
        /// none. A budget is refused exactly where the first plan's
        /// listings spend it.
        #[test]
        fn a_requests_rounds_send_each_request_once_within_its_budget(
            w in world(),
            n in 1..9u64,
            age in prop_oneof![
                Just(json!({})),
                Just(json!({ "older_than": WINDOW })),
                Just(json!({ "never_fetched": true })),
            ],
        ) {
            let mut words = json!({ "tabs": {}, "characters": {}, "pages": true });
            for (word, value) in age.as_object().unwrap() {
                words[word] = value.clone();
            }
            let asked = request(words);
            let budget = NonZeroU64::new(n);
            let mut s = seeded(&w);
            let mut sent = Sent::default();
            let mut ended = false;
            for _round in 0..200 {
                let snap = super::facts(&s);
                let uncut = plan_request("mock", &snap, &asked, NOW, None).unwrap();
                let unsent: Vec<RefreshAction> = sent.unsent(&uncut).cloned().collect();
                let left = n - sent.count();
                let after = plan_request_after("mock", &snap, &asked, NOW, &sent, budget);
                // refused before the first send, where the listings spend it
                let listings = uncut.actions.iter().filter(|a| is_listing(a)).count() as u64;
                prop_assert_eq!(after.is_err(), sent.is_empty() && n <= listings, "{:?}", after);
                match after {
                    Err(refused) => {
                        let want = PlanError::BudgetOnListings { budget: n, listings };
                        prop_assert_eq!(refused, want);
                        ended = true;
                        break;
                    }
                    Ok(After::Next(plan)) => {
                        let kept = unsent.len().min(left as usize);
                        prop_assert!(kept > 0, "{:?}", plan);
                        prop_assert_eq!(&plan.actions, &unsent[..kept]);
                        let cut = PlanBudget {
                            max_requests: NonZeroU64::new(left).unwrap(),
                            left_out: (unsent.len() - kept) as u64,
                        };
                        prop_assert_eq!(plan.budget, Some(cut));
                        let value = serde_json::to_value(&plan).unwrap();
                        prop_assert_eq!(&RefreshPlan::from_value(&value).unwrap(), &plan);
                        for action in &plan.actions {
                            w.answer(&mut s, action, NOW);
                        }
                        sent.add(&plan.actions);
                    }
                    Ok(After::Spent(plan)) => {
                        prop_assert!(left == 0 && !unsent.is_empty(), "{:?}", plan);
                        prop_assert_eq!(&plan.actions, &unsent);
                        prop_assert_eq!(plan.budget, None);
                        ended = true;
                        break;
                    }
                    Ok(After::Done(plan)) => {
                        prop_assert!(unsent.is_empty() && plan.actions.is_empty(), "{:?}", plan);
                        ended = true;
                        break;
                    }
                }
                prop_assert!(sent.count() <= n);
            }
            prop_assert!(ended, "the rounds did not end in 200: {:?}", sent);
        }
    }
}
