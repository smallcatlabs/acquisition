use super::*;
use acquisition_store::{FactsWriter, Selector};

/// The account a refusal's offers carry: words a test types, with no
/// index behind them.
fn account() -> Selector {
    Selector::typed("a")
}

/// One account's facts in memory: pc Standard's tab `t1` fetched with
/// two unpriced items, `i1` and `i2`; and its intent file, empty.
fn priced() -> (FactsWriter, Annotations) {
    use acquisition_store::Endpoint;
    let mut store = FactsWriter::open_memory().unwrap();
    let item = |id: &str, x: i64| {
        json!({ "id": id, "name": "", "typeLine": "Iron Ring", "baseType": "Iron Ring",
                    "frameType": 2, "x": x, "y": 0, "w": 1, "h": 1, "inventoryId": "Stash1" })
    };
    let pc = json!({ "realm": "pc", "league": "Standard" });
    store
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-1", "name": "A" }),
            1,
        )
        .unwrap();
    store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: "Standard".into(),
                },
                &pc,
                200,
                &json!({ "stashes": [{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }] }),
                10,
            )
            .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t1".into(),
                sub: None,
            },
            &pc,
            200,
            &json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0,
                                    "items": [item("i1", 0), item("i2", 1)] } }),
            20,
        )
        .unwrap();
    (store, Annotations::open_memory_for("u-1").unwrap())
}

/// `price list --limit N` holds the first N in listing order and says
/// how many the selection holds and how many it lists; the containers
/// are the listed items' alone (unbounded, a league's conflicts were
/// 49 to 67 KB, cut by a harness after the first item).
#[test]
fn a_list_is_bounded_by_its_limit_and_counts_the_selection() {
    let (store, a) = priced();
    let args = |limit| ListArgs {
        effective: Some("none".into()),
        limit,
        ..ListArgs::default()
    };
    let whole = list(&store, &a, None, None, &args(None), &account()).unwrap();
    assert_eq!((whole.total, whole.listed, whole.items.len()), (2, 2, 2));
    let limited = list(&store, &a, None, None, &args(Some(1)), &account()).unwrap();
    assert_eq!((limited.total, limited.listed), (2, 1));
    assert_eq!(limited.items, whole.items[..1].to_vec());
    assert_eq!(limited.filter.limit, Some(1));
    let chain = serde_json::to_value(&limited.items[0]).unwrap()["chain"].clone();
    for c in &limited.containers {
        let target = serde_json::to_value(c).unwrap()["subject"]["target"].clone();
        assert!(chain.as_array().unwrap().contains(&target), "{target}");
    }
}

/// A write refused for its revision is `conflict` with the row's
/// revision now, in the verb's words, never the store's: a stale
/// revision over a live row; a revision named over a cleared one; a
/// clear of a cleared row. A target the facts do not hold is
/// `not_found`.
/// C151 — a stale write over a row this build cannot read is a
/// `conflict` with the row's revision, in the verb's words naming the
/// `if_revision` that goes through, never the store's generic
/// refusal; the write
/// naming the revision then lands. The damage is staged through a
/// second connection on a file-backed intent store.
#[test]
fn c151_a_stale_write_over_an_unreadable_row_is_a_conflict_naming_its_revision() {
    let (store, _) = priced();
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let mut a = Annotations::open_for(&dir, "u-1").unwrap();
    let via = Provenance::via("test");
    let refused = |e: anyhow::Error| {
        Refused::find(&e)
            .cloned()
            .unwrap_or_else(|| panic!("{e:#}"))
    };
    set(
        &store,
        &mut a,
        "item/i1",
        "exact",
        Some("2"),
        Some("divine"),
        Expect::Current,
        &via,
        &account(),
    )
    .unwrap();
    rusqlite::Connection::open(acquisition_store::annotations_path(&dir, "u-1"))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{nope' WHERE key = 'i1'",
            [],
        )
        .unwrap();

    let r = refused(
        clear(
            Ok(&store),
            &mut a,
            "item/i1",
            Expect::Exactly(6),
            &via,
            &account(),
        )
        .unwrap_err(),
    );
    assert!(
        matches!(
            r.kind,
            RefusedKind::Conflict {
                revision: Some(1),
                current: None,
                retry: None,
                shown: Some(_),
            }
        ),
        "{:?}",
        r.kind
    );
    assert!(
        r.message
            .starts_with("item/i1 holds a value this build cannot read (revision 1: ")
            && r.message
                .contains("`if_revision` 1 clears it deliberately, its show names it"),
        "{}",
        r.message
    );
    assert_eq!(r.fields()["kind"], json!("conflict"));
    assert_eq!(r.fields()["revision"], json!(1));
    let r = refused(
        set(
            &store,
            &mut a,
            "item/i1",
            "exact",
            Some("7"),
            Some("divine"),
            Expect::Exactly(6),
            &via,
            &account(),
        )
        .unwrap_err(),
    );
    assert!(
        r.message
            .contains("`if_revision` 1 replaces it deliberately"),
        "{}",
        r.message
    );
    // Naming the revision goes through.
    clear(
        Ok(&store),
        &mut a,
        "item/i1",
        Expect::Exactly(1),
        &via,
        &account(),
    )
    .unwrap();
    assert_eq!(a.get("item", "i1", BUYOUT_KIND).unwrap(), None);
}

/// A revision of 0 is the create-only form under either frontend's
/// default: no row carries it, so the CLI's `--if-revision 0` and
/// the MCP's `if_revision: 0` both create where no price stands and are
/// refused naming the stored revision where one does.
#[test]
fn a_revision_of_0_creates_only_where_no_price_stands_under_either_default() {
    let (store, mut a) = priced();
    let via = Provenance::via("test");
    for default in [Expect::Current, Expect::Create] {
        assert_eq!(Expect::or(Some(0), default), Expect::Create);
        assert_eq!(Expect::or(Some(4), default), Expect::Exactly(4));
        assert_eq!(Expect::or(None, default), default);
    }
    let zero = |a: &mut Annotations| {
        set(
            &store,
            a,
            "item/i1",
            "exact",
            Some("2"),
            Some("divine"),
            Expect::or(Some(0), Expect::Current),
            &via,
            &account(),
        )
    };
    assert_eq!(zero(&mut a).unwrap().write.revision, 1);
    let r = Refused::find(&zero(&mut a).unwrap_err()).cloned().unwrap();
    assert!(
        matches!(
            r.kind,
            RefusedKind::Conflict {
                revision: Some(1),
                ..
            }
        ),
        "{r:?}"
    );
}

#[test]
fn a_write_refused_for_its_revision_is_a_conflict_naming_it_in_the_verbs_words() {
    let (store, mut a) = priced();
    let via = Provenance::via("test");
    let refused = |e: anyhow::Error| {
        Refused::find(&e)
            .cloned()
            .unwrap_or_else(|| panic!("{e:#}"))
    };
    set(
        &store,
        &mut a,
        "item/i1",
        "exact",
        Some("2"),
        Some("divine"),
        Expect::Current,
        &via,
        &account(),
    )
    .unwrap();
    set(
        &store,
        &mut a,
        "item/i1",
        "exact",
        Some("3"),
        Some("divine"),
        Expect::Exactly(1),
        &via,
        &account(),
    )
    .unwrap();
    let r = refused(
        set(
            &store,
            &mut a,
            "item/i1",
            "exact",
            Some("7"),
            Some("divine"),
            Expect::Exactly(1),
            &via,
            &account(),
        )
        .unwrap_err(),
    );
    // the read-back the words name, as the account the write ran as
    let RefusedKind::Conflict {
        revision: Some(2),
        shown: Some(shown),
        ..
    } = &r.kind
    else {
        panic!("{r:?}")
    };
    assert_eq!(
        (shown.target.to_string(), shown.account.as_str()),
        ("item/i1".to_string(), "a")
    );
    assert_eq!(
        r.message,
        "item/i1 has a price at revision 2, not the revision named: `if_revision` 2 writes \
         over it as it stands (its show reads it)"
    );
    let r = refused(
        clear(
            Err("no facts"),
            &mut a,
            "item/i1",
            Expect::Exactly(1),
            &via,
            &account(),
        )
        .unwrap_err(),
    );
    assert!(matches!(
        r.kind,
        RefusedKind::Conflict {
            revision: Some(2),
            ..
        }
    ));

    clear(
        Err("no facts"),
        &mut a,
        "item/i1",
        Expect::Exactly(2),
        &via,
        &account(),
    )
    .unwrap();
    let r = refused(
        set(
            &store,
            &mut a,
            "item/i1",
            "exact",
            Some("1"),
            Some("divine"),
            Expect::Exactly(99),
            &via,
            &account(),
        )
        .unwrap_err(),
    );
    assert!(matches!(
        r.kind,
        RefusedKind::Conflict {
            revision: Some(3),
            ..
        }
    ));
    assert_eq!(
        r.message,
        "item/i1's price was cleared (revision 3); a new price names revision 0, or none"
    );
    let r = refused(
        clear(
            Err("no facts"),
            &mut a,
            "item/i1",
            Expect::Current,
            &via,
            &account(),
        )
        .unwrap_err(),
    );
    assert!(matches!(
        r.kind,
        RefusedKind::Conflict {
            revision: Some(3),
            ..
        }
    ));
    assert!(
        r.message
            .starts_with("item/i1's price was cleared (revision 3)"),
        "{}",
        r.message
    );
    for word in ["annotation", "buyout"] {
        assert!(!r.message.contains(word), "{}", r.message);
    }

    let e = show(
        &store,
        &a,
        "item/i-nowhere",
        None,
        None,
        Bound::default(),
        &account(),
    )
    .unwrap_err();
    assert!(matches!(refused(e).kind, RefusedKind::NotFound(_)));
}

/// A row this build cannot read (a newer build's value) is never
/// replaced or cleared blind: both refuse naming its revision and the
/// reviewed path, and the row is untouched; a named revision replaces
/// it deliberately.
#[test]
fn a_row_this_build_cannot_read_is_never_written_blind() {
    #[derive(Serialize)]
    #[serde(transparent)]
    struct NewerBuyout(Value);
    impl IntentValue for NewerBuyout {
        const KIND: &'static str = "buyout";
        const VERSION: i64 = 99;
        fn parse(value: &Value) -> Result<Self, String> {
            Ok(NewerBuyout(value.clone()))
        }
    }
    let (store, mut a) = priced();
    let via = Provenance::via("test");
    let newer = json!({ "version": 2, "type": "auction", "reserve": "5 chaos" });
    a.put::<NewerBuyout>("item", "i1", &newer, None, &Provenance::via("future"))
        .unwrap();
    let said = [
        "item/i1 holds a value this build cannot read (revision 1: buyout declares version 2, newer than this build's v1)",
        "`if_revision` 1 replaces it deliberately, its show names it",
    ];
    let blind = [
        set(
            &store,
            &mut a,
            "item/i1",
            "skip",
            None,
            None,
            Expect::Current,
            &via,
            &account(),
        )
        .map(|_| ())
        .unwrap_err(),
        clear(
            Ok(&store),
            &mut a,
            "item/i1",
            Expect::Current,
            &via,
            &account(),
        )
        .map(|_| ())
        .unwrap_err(),
    ];
    for e in blind {
        let kind = &Refused::find(&e).unwrap().kind;
        assert!(matches!(kind, RefusedKind::Blind(_)), "{kind:?}");
        let e = format!("{e:#}");
        for words in said {
            assert!(e.contains(words), "{words}: {e}");
        }
    }
    let row = a.get("item", "i1", BUYOUT_KIND).unwrap().unwrap();
    assert_eq!((row.revision, &row.value), (1, &newer), "untouched");
    let written = set(
        &store,
        &mut a,
        "item/i1",
        "skip",
        None,
        None,
        Expect::Exactly(1),
        &via,
        &account(),
    )
    .unwrap();
    assert_eq!(written.write.prior.map(|r| r.revision), Some(1));
}

/// A tab or substash address carries its realm; a realm given beside
/// it must agree; an item or character takes the given realm, and names
/// none of its own.
#[test]
fn the_realm_comes_from_the_address_and_a_disagreement_refuses() {
    let xbox = PriceTarget::Tab {
        realm: Realm::Xbox,
        id: "t".into(),
    };
    let item = PriceTarget::Item { id: "i".into() };
    assert_eq!(realm_of(&[&xbox], None).unwrap(), Some(Realm::Xbox));
    assert_eq!(
        realm_of(&[&xbox], Some(Realm::Xbox)).unwrap(),
        Some(Realm::Xbox)
    );
    assert_eq!(realm_of(&[&item], None).unwrap(), None);
    assert_eq!(
        realm_of(&[&item], Some(Realm::Sony)).unwrap(),
        Some(Realm::Sony)
    );
    assert_eq!(realm_of(&[&item, &xbox], None).unwrap(), Some(Realm::Xbox));
    let err = realm_of(&[&xbox], Some(Realm::Pc)).unwrap_err().to_string();
    assert!(
        err.contains("tab/xbox/t is a xbox address; pc was given"),
        "{err}"
    );
    let pc = PriceTarget::Tab {
        realm: Realm::Pc,
        id: "u".into(),
    };
    assert!(realm_of(&[&xbox, &pc], None).is_err());
}

/// C35 — `set` reads everything it reports before the write and
/// nothing after it: a facts read that fails refuses naming the facts
/// before anything changes, so no write lands whose receipt was lost.
#[test]
fn a_set_whose_facts_cannot_be_read_refuses_before_the_write() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let path = dir.join("facts.db");
    let store = FactsWriter::open(&path).unwrap();
    // The facts made unreadable under the open store: their item table
    // gone, through a second connection.
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("DROP TABLE items")
        .unwrap();
    let mut a = Annotations::open_memory_for("u-1").unwrap();
    let via = Provenance::via("test");
    let first = set(
        &store,
        &mut a,
        "item/i1",
        "exact",
        Some("30"),
        Some("chaos"),
        Expect::Create,
        &via,
        &account(),
    );
    let err = first.unwrap_err();
    assert!(format!("{err:#}").contains("reading the facts"), "{err:#}");
    assert!(
        a.get("item", "i1", BUYOUT_KIND).unwrap().is_none(),
        "a create landed"
    );
    a.put::<Buyout>(
        "item",
        "i1",
        &read_buyout("exact", Some("30"), Some("chaos"))
            .unwrap()
            .to_value(),
        None,
        &via,
    )
    .unwrap();
    for expect in [Expect::Exactly(1), Expect::Current] {
        let err = set(
            &store,
            &mut a,
            "item/i1",
            "skip",
            None,
            None,
            expect,
            &via,
            &account(),
        )
        .unwrap_err();
        assert!(format!("{err:#}").contains("reading the facts"), "{err:#}");
        let row = a.get("item", "i1", BUYOUT_KIND).unwrap().unwrap();
        assert_eq!(row.revision, 1, "{expect:?}: a replace landed");
    }
}

/// `set`'s value words are one grammar with the value's own: the
/// C67 type words and the game's, an amount tolerated as a human
/// types it and stored canonical, and every refusal in the value's
/// words — a priced type without its two words, an amount on `skip`,
/// an alias that is not a tag.
#[test]
fn set_reads_the_value_words_through_the_value_s_own_parse() {
    let exact = |amount: &str, currency: &str| {
        Buyout::Exact(crate::price::Price {
            amount: amount.parse().unwrap(),
            currency: currency.into(),
        })
    };
    assert_eq!(
        read_buyout("exact", Some("12.50"), Some("chaos")).unwrap(),
        exact("12.5", "chaos")
    );
    assert_eq!(
        read_buyout("~price", Some("1"), Some("divine")).unwrap(),
        exact("1", "divine")
    );
    assert_eq!(
        read_buyout("b/o", Some("1/5"), Some("divine"))
            .unwrap()
            .to_string(),
        "1/5 divine b/o"
    );
    assert_eq!(read_buyout("skip", None, None).unwrap(), Buyout::Skip);
    assert_eq!(read_buyout("~skip", None, None).unwrap(), Buyout::Skip);
    assert_eq!(
        read_buyout("no-price", None, None).unwrap(),
        Buyout::NoPrice
    );
    for (words, said) in [
        (("bogus", None, None), "is not a price type"),
        (
            ("exact", Some("1"), None),
            "takes an amount and a currency tag",
        ),
        (
            ("negotiable", None, None),
            "takes an amount and a currency tag",
        ),
        (("skip", Some("1"), Some("chaos")), "carries no amount"),
        (
            ("exact", Some("1"), Some("exa")),
            "resolves to tag \"exalted\"",
        ),
        (
            ("exact", Some("1"), Some("c")),
            "is not in currency table v1",
        ),
        (
            ("exact", Some("1.23456"), Some("chaos")),
            "four fractional digits",
        ),
        (("exact", Some("0"), Some("chaos")), "positive"),
    ] {
        let err = read_buyout(words.0, words.1, words.2).unwrap_err();
        assert!(err.to_string().contains(said), "{words:?}: {err}");
    }
}

/// A conflict carries the
/// live row it was refused over as it stands — `show`'s `manual` less
/// the age words an answer adds — so an
/// agent reads the current value without a second call; over a
/// cleared row `current` is absent and `revision` the tombstone's,
/// and where no row was ever written `revision` stays null (C11).
#[test]
fn a_conflict_carries_the_live_row_as_show_prints_it() {
    let (store, mut a) = priced();
    let via = Provenance::via("test");
    let write = |a: &mut Annotations, expect| {
        set(
            &store,
            a,
            "item/i1",
            "exact",
            Some("3"),
            Some("divine"),
            expect,
            &via,
            &account(),
        )
    };
    write(&mut a, Expect::Current).unwrap();
    let shown = show(
        &store,
        &a,
        "item/i1",
        None,
        None,
        Bound::default(),
        &account(),
    )
    .unwrap()
    .listing
    .manual
    .unwrap();
    // each side less its words beside its `updated_at` (C163), made at
    // each answer's own time: the refusal carries them as `show` does
    let shown = ManualSide {
        updated_at_age: None,
        ..shown
    };
    for e in [
        write(&mut a, Expect::Exactly(9)).unwrap_err(),
        write(&mut a, Expect::Create).unwrap_err(),
        clear(
            Err("no facts"),
            &mut a,
            "item/i1",
            Expect::Create,
            &via,
            &account(),
        )
        .unwrap_err(),
    ] {
        let r = Refused::find(&e).unwrap();
        let fields = r.fields();
        assert_eq!(fields["revision"], json!(1), "{e:#}");
        let mut current = fields["current"].clone();
        let words = current
            .as_object_mut()
            .unwrap()
            .shift_remove("updated_at_age");
        assert!(words.is_some_and(|w| w.is_string()), "{e:#}");
        assert_eq!(current, json!(shown), "{e:#}");
    }
    clear(
        Err("no facts"),
        &mut a,
        "item/i1",
        Expect::Exactly(1),
        &via,
        &account(),
    )
    .unwrap();
    let e = write(&mut a, Expect::Exactly(9)).unwrap_err();
    let fields = Refused::find(&e).unwrap().fields();
    assert_eq!(fields["revision"], json!(2));
    assert!(!fields.contains_key("current"), "{fields:?}");
    let e = clear(
        Err("no facts"),
        &mut a,
        "item/i2",
        Expect::Current,
        &via,
        &account(),
    )
    .unwrap_err();
    let fields = Refused::find(&e).unwrap().fields();
    assert_eq!(fields["revision"], Value::Null);
    assert!(!fields.contains_key("current"), "{fields:?}");
}

/// A target the facts do not hold is refused with the target
/// and the scope the verb resolved — the account it ran as, the realm
/// the address carries or the request named, the league where one place
/// settled, else the places held whose pricing state lists its row — and
/// the leagues that do hold it, from which the offers are made.
#[test]
fn a_not_found_carries_its_target_and_the_scope_it_was_looked_for_in() {
    let (store, a) = priced();
    let places = |realm, league| Places::new(vec![Place::at(realm, Some(league))]);
    let missing = |target: &str, league: Option<&str>| {
        let e = show(
            &store,
            &a,
            target,
            None,
            league,
            Bound::default(),
            &account(),
        )
        .unwrap_err();
        let r = Refused::find(&e).unwrap().clone();
        match r.kind {
            RefusedKind::NotFound(m) => *m,
            other => panic!("{other:?}"),
        }
    };
    let m = missing("tab/xbox/nope", None);
    assert_eq!(
        m,
        Missing {
            target: read_target("tab/xbox/nope").unwrap(),
            account: account(),
            realm: Some(Realm::Xbox),
            league: None,
            elsewhere: Places::default(),
            own_row: None,
            listed_in: places(Realm::Xbox, "Standard"),
        }
    );
    // each place it is held in as the facts count it: its one tab
    let held = Places::new(vec![Place {
        tabs: 1,
        ..Place::at(Realm::Pc, Some("Standard"))
    }]);
    let m = missing("item/i1", Some("Other"));
    assert_eq!(
        (m.realm, m.league.as_deref(), &m.elsewhere),
        (Some(Realm::Pc), Some("Other"), &held)
    );
    // an item's address names no realm: one held in another is found
    // there
    let e = show(
        &store,
        &a,
        "item/i1",
        Some(Realm::Xbox),
        None,
        Bound::default(),
        &account(),
    )
    .unwrap_err();
    let r = Refused::find(&e).unwrap();
    let RefusedKind::NotFound(m) = &r.kind else {
        panic!("{r:?}")
    };
    assert_eq!(m.elsewhere, held);
}

/// Over two places held, a target held in neither is `not_found`, never
/// a place to choose: which was meant is not the mistake. It carries the
/// revision of the row it has of its own and the places whose pricing
/// state lists it: each the request could mean, a league named kept. A
/// list of nothing named is what a place is chosen for.
#[test]
fn a_target_no_place_holds_is_not_found_whatever_is_held() {
    use acquisition_store::Endpoint;
    let (mut store, mut a) = priced();
    let big = json!({ "realm": "xbox", "league": "Big" });
    store
        .record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Big".into(),
            },
            &big,
            200,
            &json!({ "stashes": [{ "id": "t2", "name": "Two", "type": "PremiumStash", "index": 0 }] }),
            10,
        )
        .unwrap();
    set(
        &store,
        &mut a,
        "item/gone",
        "exact",
        Some("1"),
        Some("chaos"),
        Expect::Create,
        &Provenance::via("test"),
        &account(),
    )
    .unwrap();
    let refused = |e: anyhow::Error| Refused::find(&e).cloned().unwrap();
    let shown = |target: &str, league: Option<&str>| {
        let bound = Bound::default();
        refused(show(&store, &a, target, None, league, bound, &account()).unwrap_err())
    };
    for (league, listed_in) in [
        (None, [(Realm::Pc, "Standard"), (Realm::Xbox, "Big")]),
        (Some("New"), [(Realm::Pc, "New"), (Realm::Xbox, "New")]),
    ] {
        let r = shown("item/gone", league);
        let RefusedKind::NotFound(m) = &r.kind else {
            panic!("{r:?}")
        };
        assert_eq!((m.realm, &m.league, m.own_row), (None, &None, Some(1)));
        let (places, left_out) = m.listed_in.listed();
        let places: Vec<_> = places
            .iter()
            .map(|p| (p.realm, p.league.as_deref().unwrap()))
            .collect();
        assert_eq!((places.as_slice(), left_out), (&listed_in[..], 0));
    }
    // held, it is read where it is held
    let bound = Bound::default();
    let view = show(&store, &a, "tab/xbox/t2", None, None, bound, &account()).unwrap();
    assert_eq!(
        (view.header.realm, view.header.league.as_str()),
        (Realm::Xbox, "Big")
    );
    // and nothing named is a place to choose
    let r = refused(list(&store, &a, None, None, &ListArgs::default(), &account()).unwrap_err());
    let fields = r.fields();
    assert_eq!(fields["kind"], "several_places", "{r:?}");
    assert_eq!(fields["total"], 2, "{r:?}");
}

/// C236 (where a place is held): a character the listing gave no league is
/// held in each league its realm holds, as every league's report carries
/// it, and is resolved from there as anything is: a league named reads
/// it, one league held is taken, several are refused with each. In a realm
/// that holds no league it is no `not_found`: no league is held there to
/// read it in, and one named reads it.
#[test]
fn c236_a_character_with_no_league_is_held_in_each_its_realm_holds() {
    use acquisition_store::Endpoint;
    let mut store = FactsWriter::open_memory().unwrap();
    let mut record = |endpoint: Endpoint, body: Value| {
        store.record(&endpoint, &json!({}), 200, &body, 10).unwrap();
    };
    record(Endpoint::Profile, json!({ "uuid": "u-1", "name": "A" }));
    for (realm, id) in [("pc", "c"), ("sony", "s")] {
        record(
            Endpoint::Characters {
                realm: realm.into(),
            },
            json!({ "characters": [{ "id": id, "name": id }] }),
        );
    }
    let tabs = |realm: &str, league: &str| {
        (
            Endpoint::Stashes {
                realm: realm.into(),
                league: league.into(),
            },
            json!({ "stashes": [{ "id": "t", "name": "T", "type": "PremiumStash", "index": 0 }] }),
        )
    };
    for (realm, league) in [("pc", "New"), ("xbox", "New")] {
        let (endpoint, body) = tabs(realm, league);
        record(endpoint, body);
    }
    let a = Annotations::open_memory_for("u-1").unwrap();
    let read = |store: &Store, target: &str, league: Option<&str>| {
        show(
            store,
            &a,
            target,
            None,
            league,
            Bound::default(),
            &account(),
        )
        .map(|view| (view.header.realm, view.header.league))
    };
    let new = (Realm::Pc, "New".to_string());
    assert_eq!(read(&store, "character/c", Some("New")).unwrap(), new);
    assert_eq!(read(&store, "character/c", None).unwrap(), new);
    // a league no realm holds, over two realms held, as `realm` pc reads it
    let missing = (Realm::Pc, "Missing".to_string());
    assert_eq!(
        read(&store, "character/c", Some("Missing")).unwrap(),
        missing
    );
    let sony = (Realm::Sony, "New".to_string());
    assert_eq!(read(&store, "character/s", Some("New")).unwrap(), sony);
    let e = read(&store, "character/s", None).unwrap_err();
    let refused = Refused::find(&e).unwrap().fields();
    assert_eq!(refused["kind"], "refused", "{e:#}");
    // asked for in another realm, it is held elsewhere
    let bound = Bound::default();
    let xbox = Some(Realm::Xbox);
    let e = show(&store, &a, "character/s", xbox, None, bound, &account()).unwrap_err();
    let refused = Refused::find(&e).unwrap().fields();
    assert_eq!(refused["kind"], "not_found", "{e:#}");
    let (endpoint, body) = tabs("pc", "Old");
    store.record(&endpoint, &json!({}), 200, &body, 10).unwrap();
    let e = read(&store, "character/c", None).unwrap_err();
    let refused = Refused::find(&e).unwrap().fields();
    assert_eq!(refused["kind"], "several_places", "{e:#}");
    assert_eq!(refused["total"], 2, "{e:#}");
}

/// The teaching refusal: a write naming a revision the
/// target's own row does not stand at is refused as a `conflict`
/// naming the target's own revision. `price_show`'s `manual.revision`
/// is a container's when the row is inherited, and a write over the
/// item naming it is refused naming the item's own revision — none
/// while it has no row of its own, its own once it has one — never
/// landed over the container's row. Revisions count per target, so
/// where the item's own row stands at the container's number the
/// write lands: a revision cannot say where it was read. The
/// refusal's read-back carries the account the write ran as (a write
/// resolves no realm or league, so the account alone).
#[test]
fn a_write_naming_a_containers_revision_is_a_conflict_naming_the_targets_own() {
    let (store, mut a) = priced();
    let via = Provenance::via("test");
    let refused = |e: anyhow::Error| {
        Refused::find(&e)
            .cloned()
            .unwrap_or_else(|| panic!("{e:#}"))
    };
    for _ in 0..3 {
        let rev = show(
            &store,
            &a,
            "tab/pc/t1",
            None,
            None,
            Bound::default(),
            &account(),
        )
        .unwrap()
        .listing
        .manual
        .map(|m| m.revision);
        set(
            &store,
            &mut a,
            "tab/pc/t1",
            "exact",
            Some("1"),
            Some("chaos"),
            Expect::or(rev, Expect::Create),
            &via,
            &account(),
        )
        .unwrap();
    }
    let manual = show(
        &store,
        &a,
        "item/i1",
        None,
        None,
        Bound::default(),
        &account(),
    )
    .unwrap()
    .listing
    .manual
    .unwrap();
    assert!(manual.inherited);
    assert_eq!(manual.revision, 3, "the tab's");
    let over = |a: &mut Annotations| {
        refused(
            set(
                &store,
                a,
                "item/i1",
                "skip",
                None,
                None,
                Expect::Exactly(manual.revision),
                &via,
                &Selector::typed("A#1"),
            )
            .unwrap_err(),
        )
    };
    let r = over(&mut a);
    assert!(
        matches!(
            r.kind,
            RefusedKind::Conflict {
                revision: None,
                current: None,
                retry: Some(_),
                shown: None,
            }
        ),
        "{r:?}"
    );
    assert_eq!(
        r.message,
        "item/i1 has no price of its own; a new price names revision 0, or none"
    );
    set(
        &store,
        &mut a,
        "item/i1",
        "skip",
        None,
        None,
        Expect::Create,
        &via,
        &account(),
    )
    .unwrap();
    let r = over(&mut a);
    assert!(
        matches!(
            r.kind,
            RefusedKind::Conflict {
                revision: Some(1),
                ..
            }
        ),
        "{r:?}"
    );
    // The equal-number case: the item's own row moved to 3, the tab's
    // number, and a write naming 3 lands over the item's own row —
    // the number is the item's own revision, whatever it was read from.
    for revision in [1, 2] {
        set(
            &store,
            &mut a,
            "item/i1",
            "skip",
            None,
            None,
            Expect::Exactly(revision),
            &via,
            &account(),
        )
        .unwrap();
    }
    let landed = set(
        &store,
        &mut a,
        "item/i1",
        "no_price",
        None,
        None,
        Expect::Exactly(manual.revision),
        &via,
        &account(),
    )
    .unwrap();
    assert_eq!(
        landed.write.prior.map(|row| (row.key, row.revision)),
        Some(("i1".to_string(), 3)),
        "the item's own row replaced, never the tab's"
    );
    // the write refusals' read-back: `price show` as the account
    let r = refused(
        clear(
            Ok(&store),
            &mut a,
            "item/i2",
            Expect::Current,
            &via,
            &Selector::typed("A#1"),
        )
        .unwrap_err(),
    );
    assert!(
        r.message.contains("its show reads what covers it"),
        "{}",
        r.message
    );
    let RefusedKind::Conflict {
        shown: Some(shown), ..
    } = &r.kind
    else {
        panic!("{r:?}")
    };
    assert_eq!(shown.account.as_str(), "A#1");
}

/// A price row at the
/// last revision an `i64` holds is refused in the price's words,
/// never the store's, and nothing is written. A write refused there for
/// the revision it names, over a row or over what a clear left, is
/// offered no write again, and its words say that none can follow.
#[test]
fn a_price_at_the_last_revision_is_refused_in_the_prices_words() {
    let (store, _) = priced();
    let dir = tempfile::tempdir().unwrap();
    let mut a = Annotations::open_for(dir.path(), "u-1").unwrap();
    let via = Provenance::via("test");
    set(
        &store,
        &mut a,
        "item/i1",
        "skip",
        None,
        None,
        Expect::Create,
        &via,
        &account(),
    )
    .unwrap();
    rusqlite::Connection::open(acquisition_store::annotations_path(dir.path(), "u-1"))
        .unwrap()
        .execute("UPDATE annotations SET revision = ?1", [i64::MAX])
        .unwrap();
    let said = format!(
        "item/i1's price is at revision {}, the last a row can take: nothing was written",
        i64::MAX
    );
    let e = set(
        &store,
        &mut a,
        "item/i1",
        "no_price",
        None,
        None,
        Expect::Current,
        &via,
        &account(),
    )
    .unwrap_err();
    assert_eq!(format!("{e:#}"), said);
    let e = clear(
        Err("no facts"),
        &mut a,
        "item/i1",
        Expect::Current,
        &via,
        &account(),
    )
    .unwrap_err();
    assert_eq!(format!("{e:#}"), said);
    let row = a.get("item", "i1", BUYOUT_KIND).unwrap().unwrap();
    assert_eq!(
        (row.revision, row.value),
        (i64::MAX, json!({ "version": 1, "type": "skip" }))
    );

    let plant = |change: &str| {
        rusqlite::Connection::open(acquisition_store::annotations_path(dir.path(), "u-1"))
            .unwrap()
            .execute(&format!("UPDATE annotations SET {change}"), [])
            .unwrap();
    };
    let refused = |a: &mut Annotations, word: Option<&str>, expect: Expect| {
        let who = account();
        let e = match word {
            Some(word) => set(&store, a, "item/i1", word, None, None, expect, &via, &who).err(),
            None => clear(Ok(&store), a, "item/i1", expect, &via, &who).err(),
        };
        Refused::find(&e.unwrap()).cloned().unwrap()
    };
    let none_follows = |r: Refused| {
        let why = format!("revision {} is the last a row can take", i64::MAX);
        assert!(r.message.contains(&why), "{}", r.message);
        assert!(!r.message.contains("if_revision"), "{}", r.message);
        assert!(
            !matches!(r.kind, RefusedKind::Conflict { retry: Some(_), .. }),
            "{r:?}"
        );
    };
    let stale = Expect::Exactly(7);
    let price = Some("no_price");
    for (word, expect) in [(price, stale), (price, Expect::Create), (None, stale)] {
        none_follows(refused(&mut a, word, expect));
    }
    // a newer build's row, named at another revision and at none, and one
    // that is not JSON
    plant("value = '{\"version\":99}'");
    none_follows(refused(&mut a, price, stale));
    none_follows(refused(&mut a, price, Expect::Current));
    plant("value = '{nope'");
    none_follows(refused(&mut a, None, stale));
    // what a clear left at the last revision takes no create
    plant("value = '{\"version\":1,\"type\":\"skip\"}', revision = 1");
    clear(
        Err("no facts"),
        &mut a,
        "item/i1",
        Expect::Exactly(1),
        &via,
        &account(),
    )
    .unwrap();
    plant(&format!("revision = {}", i64::MAX));
    none_follows(refused(&mut a, price, stale));
}

/// C146 (a count says what it counts, on every surface it stands): the
/// receipt's `in_facts` is taken over every league, removed included,
/// and the status's unmatched rows over this league's facts alone — two
/// extents, two phrases; the skip count is the public tabs' game-side
/// statements, a nearer hand row applying over them (C81).
#[test]
fn c146_the_glosses_name_the_extent_each_count_is_taken_over() {
    let gloss = |name: &str| {
        described()
            .into_iter()
            .find(|d| d.name == name)
            .unwrap_or_else(|| panic!("no {name}"))
            .what
    };
    let undo = gloss("undo");
    assert!(
        undo.contains("`in_facts` is whether the address exists in these facts in any league, removed included"),
        "{undo}"
    );
    let status = gloss("status counts");
    assert!(
        status.contains("which name nothing in this league's facts (`unmatched`"),
        "{status}"
    );
    assert!(
        status.contains("`counts.by_game_statement` the items by the game side's statement in a public tab (exact, negotiable, skip, none; a hand row nearer the item still applies over a skip), and under unresolved"),
        "{status}"
    );
}
