//! C117 (what the seller's item search shows of an item, by the captured
//! rule alone): each row of [`RULES`] has its case, named for the claims
//! it rests on, and decides it; the case of a row the table lacks is
//! answered otherwise; and where two rows' order changes an answer a case
//! holds the order.

use super::*;
use crate::currency::table;
use crate::game_side::{Source, read};

/// What a text says to the site, read as the facts read it.
fn said(source: Source, text: &str) -> Said {
    let t = table().unwrap();
    Said::of(source, text, &read(source, text, t), t)
}

fn note(text: &str) -> Said {
    said(Source::Note, text)
}

fn name(text: &str) -> Said {
    said(Source::TabName, text)
}

/// An item of PC in the public tab named `tab`, its note `note`, no
/// stack, socketed in nothing.
fn public<'a>(tab: Said, note: Note) -> Facts<'a> {
    Facts {
        realm: Realm::Pc,
        place: Place::Tab {
            public: true,
            name: tab,
            substash_of: None,
        },
        socketed: false,
        stack: Stack::No,
        note,
    }
}

/// The same item in a ratio-named public tab.
fn in_ratio_tab<'a>(note: Note) -> Facts<'a> {
    Facts {
        place: Place::Tab {
            public: true,
            name: Said::Ratio,
            substash_of: None,
        },
        ..public(Said::Plain, note)
    }
}

/// The same item in a substash of a tab of type `parent` named `tab`.
fn in_substash(parent: &str, tab: Said) -> Facts<'_> {
    Facts {
        place: Place::Tab {
            public: true,
            name: tab,
            substash_of: Some(parent),
        },
        ..public(tab, Note::Absent)
    }
}

/// One case: the row it is a case of, what it is, its facts, the answer
/// and the row that gives it — its own, but for the shown stack row's,
/// which hands the stack to the rows below.
struct Case<'a> {
    of: Rule,
    what: &'static str,
    facts: Facts<'a>,
    site: Site,
    rule: Rule,
}

/// Every case, a row's first named for the claims the row rests on. Each
/// row of [`RULES`] has at least one, and the cases of each row are
/// listed under it in the table's order.
fn cases<'a>(texts: &'a Texts) -> Vec<Case<'a>> {
    let plain_tab = texts.plain_tab;
    let priced_tab = texts.priced_tab;
    let with = |facts: Facts<'a>, f: &dyn Fn(&mut Facts<'a>)| {
        let mut facts = facts;
        f(&mut facts);
        facts
    };
    let stack = |classes: &[&'static str]| Stack::Of(classes.to_vec());
    let undecided = Site::Undecided;
    vec![
        // 1, T4: the site read was PoE1's; whether PoE2 has one was not read
        Case {
            of: Rule::Realm,
            what: "t4: an item in realm poe2 is undecided",
            facts: with(public(plain_tab, Note::Absent), &|f| f.realm = Realm::Poe2),
            site: undecided(Undecided::Realm),
            rule: Rule::Realm,
        },
        // 2, T1 and T25: the item search is the public stash tabs' alone
        Case {
            of: Rule::NotPublic,
            what: "t1, t25: an item on a character is none",
            facts: with(public(plain_tab, Note::Absent), &|f| {
                f.place = Place::Character
            }),
            site: Site::None,
            rule: Rule::NotPublic,
        },
        Case {
            of: Rule::NotPublic,
            what: "t25: an item priced in a tab that is not public is none",
            facts: with(public(priced_tab, Note::Read(texts.price_note)), &|f| {
                f.place = Place::Tab {
                    public: false,
                    name: priced_tab,
                    substash_of: None,
                }
            }),
            site: Site::None,
            rule: Rule::NotPublic,
        },
        // 3, T26: a socketed item is never listed on its own
        Case {
            of: Rule::Socketed,
            what: "t26: an item socketed in another is none",
            facts: with(public(plain_tab, Note::Absent), &|f| f.socketed = true),
            site: Site::None,
            rule: Rule::Socketed,
        },
        // 4, T26: a currency-class stack is not in the item search
        Case {
            of: Rule::CurrencyStack,
            what: "t26: a stack of Stackable Currency is none",
            facts: with(public(plain_tab, Note::Read(texts.price_note)), &|f| {
                f.stack = stack(&[STACKABLE_CURRENCY])
            }),
            site: Site::None,
            rule: Rule::CurrencyStack,
        },
        // a stack that is Stackable Currency and another class too (the
        // Divine Vessel, a map fragment as well) goes on, undecided
        Case {
            of: Rule::CurrencyStack,
            what: "t26: a stack of Stackable Currency and of another class too goes on to the other stacks",
            facts: with(public(plain_tab, Note::Absent), &|f| {
                f.stack = stack(&["Map Fragments", STACKABLE_CURRENCY])
            }),
            site: undecided(Undecided::Stack),
            rule: Rule::OtherStack,
        },
        // 5, the capture's incubator: taken as an item from here on
        Case {
            of: Rule::ShownStack,
            what: "an incubator stack in a public tab is taken as an item",
            facts: with(public(plain_tab, Note::Absent), &|f| {
                f.stack = stack(&["Incubators"])
            }),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
        Case {
            of: Rule::ShownStack,
            what: "an incubator stack is taken as an item, so its ~skip note is undecided",
            facts: with(public(plain_tab, Note::Read(texts.skip_note)), &|f| {
                f.stack = stack(&["Incubators"])
            }),
            site: undecided(Undecided::NoteSkip),
            rule: Rule::NoteRatioOrSkip,
        },
        // 6, Q10: which stacks the item search shows is open
        Case {
            of: Rule::OtherStack,
            what: "q10: a stack of another class is undecided",
            facts: with(public(plain_tab, Note::Absent), &|f| {
                f.stack = stack(&["Divination Cards"])
            }),
            site: undecided(Undecided::Stack),
            rule: Rule::OtherStack,
        },
        Case {
            of: Rule::OtherStack,
            what: "q10: a stack whose class is not established is undecided",
            facts: with(public(plain_tab, Note::Absent), &|f| f.stack = stack(&[])),
            site: undecided(Undecided::Stack),
            rule: Rule::OtherStack,
        },
        Case {
            of: Rule::OtherStack,
            what: "q10: an item whose stack size cannot be read is undecided",
            facts: with(public(plain_tab, Note::Absent), &|f| {
                f.stack = Stack::Unread
            }),
            site: undecided(Undecided::StackUnread),
            rule: Rule::OtherStack,
        },
        Case {
            of: Rule::OtherStack,
            what: "q10: a stack whose body does not say what it is is undecided, its class not known",
            facts: with(public(plain_tab, Note::Absent), &|f| {
                f.stack = Stack::ClassUnread
            }),
            site: undecided(Undecided::StackClassUnread),
            rule: Rule::OtherStack,
        },
        // 7, T29: an item's own note decides over its tab, and this one
        // could not be read
        Case {
            of: Rule::NoteUnread,
            what: "t29: an item whose note cannot be read is undecided, its own note deciding over its tab",
            facts: public(plain_tab, Note::Unread),
            site: undecided(Undecided::NoteUnread),
            rule: Rule::NoteUnread,
        },
        // 8, T19: one item with a ratio note was seen not listed, which
        // does not establish another; T10: `~skip` is the game's "do not
        // index" by the owner's word, and no item with it was seen there
        Case {
            of: Rule::NoteRatioOrSkip,
            what: "t19: an item whose note is a ratio is undecided, one such item seen not listed establishing no other",
            facts: public(plain_tab, Note::Read(texts.ratio_note)),
            site: undecided(Undecided::NoteRatio),
            rule: Rule::NoteRatioOrSkip,
        },
        Case {
            of: Rule::NoteRatioOrSkip,
            what: "t10: an item whose note is ~skip is undecided, the game's do not index never seen on the site",
            facts: public(priced_tab, Note::Read(texts.skip_note)),
            site: undecided(Undecided::NoteSkip),
            rule: Rule::NoteRatioOrSkip,
        },
        // 9, T11: a ratio in a tab's name lists nothing of the tab's own
        Case {
            of: Rule::TabRatio,
            what: "t11: an item with no note in a ratio-named tab is none",
            facts: in_ratio_tab(Note::Absent),
            site: Site::None,
            rule: Rule::TabRatio,
        },
        Case {
            of: Rule::TabRatio,
            what: "t11: an item noted as no price in a ratio-named tab is undecided",
            facts: in_ratio_tab(Note::Read(texts.free_note)),
            site: undecided(Undecided::TabRatio),
            rule: Rule::TabRatio,
        },
        Case {
            of: Rule::TabRatio,
            what: "t11: an item noted invalidly in a ratio-named tab is undecided",
            facts: in_ratio_tab(Note::Read(texts.invalid_note)),
            site: undecided(Undecided::TabRatio),
            rule: Rule::TabRatio,
        },
        Case {
            of: Rule::TabRatio,
            what: "t11, t32: an item noted in a word the site does not read, in a ratio-named tab, is undecided",
            facts: in_ratio_tab(Note::Read(texts.facetor_note)),
            site: undecided(Undecided::TabRatio),
            rule: Rule::TabRatio,
        },
        Case {
            of: Rule::Otherwise,
            what: "t11: an item with its own valid note in a ratio-named tab is search",
            facts: in_ratio_tab(Note::Read(texts.price_note)),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
        // 10
        Case {
            of: Rule::TabSkipOrInvalid,
            what: "an item in a tab named ~skip is undecided",
            facts: public(texts.skip_tab, Note::Absent),
            site: undecided(Undecided::TabSkip),
            rule: Rule::TabSkipOrInvalid,
        },
        Case {
            of: Rule::TabSkipOrInvalid,
            what: "an item in a tab whose name is a price that does not read, and no ratio, is undecided",
            facts: public(texts.invalid_tab, Note::Absent),
            site: undecided(Undecided::TabInvalid),
            rule: Rule::TabSkipOrInvalid,
        },
        Case {
            of: Rule::TabSkipOrInvalid,
            what: "t32: an item in a tab priced in a word the site does not read is undecided",
            facts: public(texts.facetor_tab, Note::Absent),
            site: undecided(Undecided::TabInvalid),
            rule: Rule::TabSkipOrInvalid,
        },
        Case {
            of: Rule::TabSkipOrInvalid,
            what: "t11, t32: an item in a tab named a ratio in a word the site does not read is undecided, not none",
            facts: public(texts.facetor_ratio_tab, Note::Absent),
            site: undecided(Undecided::TabInvalid),
            rule: Rule::TabSkipOrInvalid,
        },
        Case {
            of: Rule::TabSkipOrInvalid,
            what: "t11: an item in a tab named a ratio in a word the table does not read is undecided, not none",
            facts: public(texts.unknown_ratio_tab, Note::Absent),
            site: undecided(Undecided::TabInvalid),
            rule: Rule::TabSkipOrInvalid,
        },
        Case {
            of: Rule::TabSkipOrInvalid,
            what: "an item with its own valid note in a tab whose name is a price that does not read is undecided",
            facts: public(texts.invalid_tab, Note::Read(texts.price_note)),
            site: undecided(Undecided::TabInvalid),
            rule: Rule::TabSkipOrInvalid,
        },
        // 11, T30: a priced public unique tab's pages were seen listed at
        // its price; no other tab's pages were seen
        Case {
            of: Rule::Substash,
            what: "t30: an item in a substash of a priced map tab is undecided, only a unique tab's pages seen",
            facts: in_substash("MapStash", priced_tab),
            site: undecided(Undecided::Substash),
            rule: Rule::Substash,
        },
        Case {
            of: Rule::Substash,
            what: "t30: an item in a substash of an unpriced unique tab is undecided, only a priced one's pages seen",
            facts: in_substash(UNIQUE_TAB, plain_tab),
            site: undecided(Undecided::Substash),
            rule: Rule::Substash,
        },
        // 12, T30, T18, T11, T29: what a public tab lists, priced or not
        Case {
            of: Rule::Otherwise,
            what: "t30: an item in a substash of a priced unique tab is search",
            facts: in_substash(UNIQUE_TAB, priced_tab),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
        Case {
            of: Rule::Otherwise,
            what: "t30: an unpriced item in a public tab is search, as a folder's public child lists its items unpriced",
            facts: public(plain_tab, Note::Absent),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
        Case {
            of: Rule::Otherwise,
            what: "t29: an item noted with a price in a priced public tab is search",
            facts: public(priced_tab, Note::Read(texts.price_note)),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
        Case {
            of: Rule::Otherwise,
            what: "t32: an item noted in a word the site does not read, in a public tab, is search: the site shows it with no price",
            facts: public(plain_tab, Note::Read(texts.facetor_note)),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
        Case {
            of: Rule::Otherwise,
            what: "t18: an item noted with no effect in a priced public tab is search",
            facts: public(priced_tab, Note::Read(texts.invalid_note)),
            site: Site::Search,
            rule: Rule::Otherwise,
        },
    ]
}

/// The texts the cases read, each as the game side reads it.
struct Texts {
    plain_tab: Said,
    priced_tab: Said,
    skip_tab: Said,
    invalid_tab: Said,
    facetor_tab: Said,
    facetor_ratio_tab: Said,
    unknown_ratio_tab: Said,
    facetor_note: Said,
    price_note: Said,
    ratio_note: Said,
    skip_note: Said,
    free_note: Said,
    invalid_note: Said,
}

fn texts() -> Texts {
    Texts {
        plain_tab: name("Sale"),
        priced_tab: name("~price 4554 chaos"),
        skip_tab: name("~skip"),
        invalid_tab: name("~price chaos"),
        facetor_tab: name("~price 999 facetors"),
        facetor_ratio_tab: name("~price 1000/2 facetors"),
        unknown_ratio_tab: name("~price 1000/2 nosuchword"),
        facetor_note: note("~price 999 facetors"),
        price_note: note("~price 1999 chaos"),
        ratio_note: note("~price 3/1 chaos"),
        skip_note: note("~skip"),
        free_note: note("for a friend"),
        invalid_note: note("~c/o 5 chaos"),
    }
}

/// C117: the table walked row by row, each row with its cases, each case
/// answered as it says and by the row it names; every row has a case. A
/// case's name leads with the claims its row rests on, as `t25:` names
/// T25.
#[test]
fn c117_each_row_of_the_rule_decides_its_own_cases() {
    let texts = texts();
    let cases = cases(&texts);
    for rule in RULES {
        let mine: Vec<&Case> = cases.iter().filter(|c| c.of == rule).collect();
        assert!(!mine.is_empty(), "{rule:?} has no case");
        for case in &mine {
            assert_eq!(
                of(&case.facts),
                Ruled {
                    site: case.site,
                    rule: case.rule
                },
                "{}",
                case.what
            );
        }
    }
}

/// C117: each row decides: with that row alone taken out of the table,
/// some case of it is answered otherwise, or by no row.
#[test]
fn c117_a_table_without_any_one_row_answers_that_rows_case_otherwise() {
    let texts = texts();
    let cases = cases(&texts);
    for (at, rule) in RULES.iter().enumerate() {
        let mut without = RULES.to_vec();
        without.remove(at);
        let moved = cases
            .iter()
            .filter(|c| c.of == *rule)
            .any(|c| of_by(&without, &c.facts).map(|r| r.site) != Some(c.site));
        assert!(moved, "{rule:?}: no case moves without it");
    }
}

/// C117: where two rows' order changes an answer, a case holds it: with
/// the two swapped, the case is answered otherwise. An unread note in a
/// ratio-named tab is undecided, never none; a socketed stack is none; a
/// character's item in realm poe2 is undecided.
#[test]
fn c117_the_rows_order_is_held_where_it_changes_an_answer() {
    let texts = texts();
    let plain_tab = texts.plain_tab;
    let swapped = |a: Rule, b: Rule| -> Vec<Rule> {
        RULES
            .iter()
            .map(|r| match r {
                r if *r == a => b,
                r if *r == b => a,
                r => *r,
            })
            .collect()
    };
    let on_character = Facts {
        realm: Realm::Poe2,
        place: Place::Character,
        ..public(plain_tab, Note::Absent)
    };
    let socketed_stack = Facts {
        socketed: true,
        stack: Stack::Of(vec!["Divination Cards"]),
        ..public(plain_tab, Note::Absent)
    };
    let incubators = Facts {
        stack: Stack::Of(vec!["Incubators"]),
        ..public(plain_tab, Note::Absent)
    };
    let stack_unread_note = Facts {
        stack: Stack::Of(vec!["Divination Cards"]),
        ..public(plain_tab, Note::Unread)
    };
    let skip_note_ratio_tab = in_ratio_tab(Note::Read(texts.skip_note));
    let skip_named_unique = in_substash(UNIQUE_TAB, texts.skip_tab);
    let map_page = in_substash("MapStash", texts.priced_tab);
    let invalid_named_unique = in_substash(UNIQUE_TAB, texts.invalid_tab);
    let unread_in_ratio_tab = in_ratio_tab(Note::Unread);
    for (a, b, facts, site) in [
        (
            Rule::Realm,
            Rule::NotPublic,
            &on_character,
            Site::Undecided(Undecided::Realm),
        ),
        (
            Rule::Socketed,
            Rule::OtherStack,
            &socketed_stack,
            Site::None,
        ),
        (
            Rule::ShownStack,
            Rule::OtherStack,
            &incubators,
            Site::Search,
        ),
        (
            Rule::OtherStack,
            Rule::NoteUnread,
            &stack_unread_note,
            Site::Undecided(Undecided::Stack),
        ),
        (
            Rule::NoteRatioOrSkip,
            Rule::TabRatio,
            &skip_note_ratio_tab,
            Site::Undecided(Undecided::NoteSkip),
        ),
        (
            Rule::TabSkipOrInvalid,
            Rule::Substash,
            &skip_named_unique,
            Site::Undecided(Undecided::TabSkip),
        ),
        (
            Rule::TabSkipOrInvalid,
            Rule::Substash,
            &invalid_named_unique,
            Site::Undecided(Undecided::TabInvalid),
        ),
        (
            Rule::Substash,
            Rule::Otherwise,
            &map_page,
            Site::Undecided(Undecided::Substash),
        ),
        (
            Rule::NoteUnread,
            Rule::TabRatio,
            &unread_in_ratio_tab,
            Site::Undecided(Undecided::NoteUnread),
        ),
    ] {
        assert_eq!(of(facts).site, site, "{a:?} before {b:?}");
        assert_ne!(
            of_by(&swapped(a, b), facts).map(|r| r.site),
            Some(site),
            "{a:?} and {b:?} swapped answer alike"
        );
    }
}

/// C117: a reason claims no more than was seen. Where one case was seen
/// (T19, a ratio note; T11, an invalid tab price seen only as a ratio),
/// the reason says it does not establish this item, never that the site
/// was not read; and the realm's says no PoE2 site was read, not that
/// one exists.
#[test]
fn c117_a_reason_says_what_was_seen_and_no_more() {
    for why in [Undecided::NoteRatio, Undecided::TabInvalid] {
        let said = why.reason();
        assert!(!said.contains("never read"), "{why:?}: {said}");
        assert!(
            said.contains("seen") && said.contains("establish"),
            "{why:?}: {said}"
        );
    }
    assert!(
        !Undecided::Realm.reason().contains("whose trade site"),
        "{}",
        Undecided::Realm.reason()
    );
}

/// C117, T30: two substashes alike but for their tab's type differ: a
/// priced unique tab's page is search, a priced map tab's undecided.
#[test]
fn c117_two_substashes_alike_but_for_their_tabs_type_differ() {
    let priced = name("~price 4554 chaos");
    assert_eq!(of(&in_substash(UNIQUE_TAB, priced)).site, Site::Search);
    // T32: a unique tab priced in a word the site does not read is no
    // valid parent for row 11, whatever row 10 says first
    let facetors = name("~price 999 facetors");
    assert_eq!(
        Rule::Substash.applies(&in_substash(UNIQUE_TAB, facetors)),
        Some(Step::Is(Site::Undecided(Undecided::Substash)))
    );
    assert_eq!(
        of(&in_substash("MapStash", priced)).site,
        Site::Undecided(Undecided::Substash)
    );
}

/// C117: the facts are filled from the listing state's game side as the
/// search's two joins fill them: a ratio in the C80 tab's name is told
/// apart by type, a note unread from one absent, a substash's tab's type
/// carried, and a stash item whose tab has no `public` on record is no
/// facts at all.
#[test]
fn c117_the_facts_are_read_from_the_game_side() {
    use crate::listing::{GameSide, Reading};
    use crate::price::PriceTarget;
    let t = table().unwrap();
    let side = |tab: &str, public: Option<bool>, note: Option<&str>, unread: bool| GameSide {
        reading: GamePrice::None,
        source: None,
        note: note.map(|n| Reading {
            text: n.into(),
            reading: read(Source::Note, n, t),
        }),
        tab: Some("u1".into()),
        tab_name: Some(Reading {
            text: tab.into(),
            reading: read(Source::TabName, tab, t),
        }),
        substash_name: None,
        public,
        residue: false,
        note_unread: unread,
    };
    let tab = PriceTarget::Tab {
        realm: Realm::Pc,
        id: "u1".into(),
    };
    let page = PriceTarget::Substash {
        realm: Realm::Pc,
        parent: "u1".into(),
        id: "p1".into(),
    };
    let ratio = side("~price 1000/2 chaos", Some(true), None, false);
    let facts = Facts::of(Realm::Pc, &tab, None, &ratio, t, false, Stack::No).unwrap();
    assert_eq!(
        facts.place,
        Place::Tab {
            public: true,
            name: Said::Ratio,
            substash_of: None
        }
    );
    assert_eq!(facts.note, Note::Absent);
    // a ratio is a price the game side calls invalid, typed apart, so the
    // ratio row answers it and the row of a name that does not read never
    // meets it
    assert_eq!(
        of(&facts),
        Ruled {
            site: Site::None,
            rule: Rule::TabRatio
        }
    );
    let unreadable = side("~price chaos", Some(true), None, false);
    let facts = Facts::of(Realm::Pc, &tab, None, &unreadable, t, false, Stack::No).unwrap();
    assert!(
        matches!(
            facts.place,
            Place::Tab {
                name: Said::Unreadable,
                ..
            }
        ),
        "{:?}",
        facts.place
    );
    assert_eq!(
        of(&facts),
        Ruled {
            site: Site::Undecided(Undecided::TabInvalid),
            rule: Rule::TabSkipOrInvalid
        }
    );
    // T32: a price in a word the game reads and the site does not is a
    // text that does not read, in a tab's name and a note alike, a ratio
    // among them; and a ratio in a word no table reads is one too
    for (name_text, note_text, name, note) in [
        ("~price 999 facetors", None, Said::Unreadable, Note::Absent),
        (
            "~price 1000/2 facetors",
            None,
            Said::Unreadable,
            Note::Absent,
        ),
        (
            "~price 1000/2 nosuchword",
            None,
            Said::Unreadable,
            Note::Absent,
        ),
        (
            "Sale",
            Some("~price 999 facetors"),
            Said::Plain,
            Note::Read(Said::Unreadable),
        ),
        (
            "Sale",
            Some("~price 3/1 facetors"),
            Said::Plain,
            Note::Read(Said::Unreadable),
        ),
    ] {
        let game = side(name_text, Some(true), note_text, false);
        let facts = Facts::of(Realm::Pc, &tab, None, &game, t, false, Stack::No).unwrap();
        assert_eq!(
            (facts.place, facts.note),
            (
                Place::Tab {
                    public: true,
                    name,
                    substash_of: None
                },
                note
            ),
            "{name_text:?} {note_text:?}"
        );
    }
    let unread = side("Sale", Some(true), None, true);
    let facts = Facts::of(Realm::Pc, &tab, None, &unread, t, false, Stack::No).unwrap();
    assert_eq!(facts.note, Note::Unread);
    let unique = side(
        "~price 4554 chaos",
        Some(true),
        Some("~price 1 chaos"),
        false,
    );
    let facts = Facts::of(
        Realm::Pc,
        &page,
        Some(UNIQUE_TAB),
        &unique,
        t,
        false,
        Stack::No,
    )
    .unwrap();
    assert!(matches!(
        facts.place,
        Place::Tab {
            substash_of: Some(UNIQUE_TAB),
            ..
        }
    ));
    assert!(matches!(facts.note, Note::Read(Said::Price)));
    // a page whose tab is not on record, and a tab with no `public`
    assert_eq!(
        Facts::of(Realm::Pc, &page, None, &unique, t, false, Stack::No),
        None
    );
    let unknown = side("Sale", None, None, false);
    assert_eq!(
        Facts::of(Realm::Pc, &tab, None, &unknown, t, false, Stack::No),
        None
    );
    // a character's item reads no tab
    let worn = PriceTarget::Character { id: "c1".into() };
    let none = GameSide {
        tab: None,
        tab_name: None,
        public: None,
        ..unknown.clone()
    };
    assert_eq!(
        Facts::of(Realm::Pc, &worn, None, &none, t, false, Stack::No)
            .unwrap()
            .place,
        Place::Character
    );
}
