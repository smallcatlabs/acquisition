//! The seeded world (C122, the process tests share one harness): one
//! world file, `acquisition-client/tests/worlds/seeded.world`, describing a
//! store shaped like an owner's, read and put on disk by the one reader of
//! such files (`world.rs`, C239), its variations, and the counts the world
//! decides, read by every door that asserts them. Each crate whose tests
//! read it, and the verbs crate's `seeded-world` example, includes this
//! file by `#[path]`; the client's own harness never does, since the
//! intent is written through the plan crate's typed writes and the client
//! does not link the planner (C1).
//!
//! The world is for reads. The mock gives every user the same stash and
//! a login overwrites the uuid an account was seeded under, which orphans
//! the seeded intent (the annotation file is named by the uuid, C35): a
//! test that logs in or applies runs over the mock's own world.
//!
//! A variation is a method on the table that drops, adds or changes
//! rows and returns a table, so a test that means one account, or one
//! league, says so by name.
#![allow(dead_code)] // each consumer reads the slice it asserts

use acquisition_store::Endpoint;
use serde_json::{Value, json};

#[path = "world.rs"]
mod world;
use world::Account;
pub use world::Response;

/// The table: a world read from its file, and the variations below.
pub type Seeded = world::World;

/// The owner: two realms, three leagues, prices and a sync policy.
pub const ALICE: &str = "Alice#1234";
pub const ALICE_UUID: &str = "u-alice";
/// The second account, with a handful of items.
pub const BOB: &str = "Bob#9";
/// The third account, which only logged in.
pub const CAROL: &str = "Carol#77";
pub const CAROL_UUID: &str = "u-carol";

pub const PC: &str = "pc";
pub const POE2: &str = "poe2";
pub const STANDARD: &str = "Standard";
pub const HARDCORE: &str = "Hardcore";
/// Listed by the account's league list and named by the policy, with
/// nothing on disk.
pub const SETTLERS: &str = "Settlers";

/// Alice's pc Standard tab listed and never fetched.
pub const NEVER_FETCHED_TAB: &str = "t3";
pub const NEVER_FETCHED_NAME: &str = "Never";

/// The hostile row: a pc Hardcore tab and an item note holding markup.
pub const HOSTILE_TAB: &str = "h1";
pub const HOSTILE_TAB_NAME: &str = r#"<script>alert("tab")</script> & <b>"Loot"</b>"#;
pub const HOSTILE_ITEM: &str = "i-hostile";
pub const HOSTILE_NOTE: &str = r#"<script>alert("note")</script> & "quoted" <i>"#;
/// A pc Hardcore tab fetched and then left out of the league's listing.
pub const GONE_TAB: &str = "t-gone";

/// The two prices on things the world holds: an item's exact price and a
/// folder's skip.
pub const PRICED_ITEM: &str = "i-plain";
pub const PRICED_TAB: &str = "pc/f1";

/// The plain orbs' price by hand, as the world writes it on `i-plain`.
pub const PRICED_AMOUNT: &str = "3";
pub const PRICED_CURRENCY: &str = "chaos";

/// Alice's pc Standard tab `t1` and the two rings it holds, each with its
/// life summed over its lines: `r1`'s one line, `r2`'s implicit 20 and
/// explicit 75.
pub const RINGS_TAB_NAME: &str = "Rings";
pub const DOOM_LOOP: &str = "Doom Loop";
pub const DOOM_LOOP_LIFE: u64 = 95;
pub const RUNE_COIL: &str = "Rune Coil";
pub const RUNE_COIL_LIFE: u64 = 95;
/// Tab `t2`'s unique, its one life line and its sockets as (group,
/// colour): three linked, one apart.
pub const KAOM: &str = "Kaom's Heart";
pub const KAOM_LIFE: u64 = 500;
/// [`KAOM_LIFE`] as its line reads.
pub const KAOM_LIFE_LINE: &str = "+500 to maximum Life";
pub const KAOM_SOCKETS: [(u64, &str); 4] = [(0, "R"), (0, "R"), (0, "G"), (1, "B")];
/// Tab `t2`'s ring whose implicit lines cannot be read, so its life total
/// is undecided.
pub const HEX_BAND: &str = "Hex Band";
pub const HEX_BAND_ID: &str = "r3";

/// The world's one saved search (C167: the world's, in `user.db`).
pub const SAVED_ID: &str = "5eed5eed5eed";
pub const SAVED_NAME: &str = "Life rings";
pub const SAVED_TEXT: &str = "line(template:life arg1>=90)";

/// What a refresh of the league whole fetches, tabs then characters, by
/// every door that asks one: of [`Seeded::elsewhere`], its map tab's page
/// left out and its folder no tab, and of [`Seeded::mage`].
pub const ELSEWHERE_WHOLE: (&[&str], &[&str]) = (&["c1", "m1", "t1", "t2", "t3"], &["ch1"]);
pub const MAGE_WHOLE: (&[&str], &[&str]) = (&[], &["mage"]);

/// The tabs and the characters a plan document fetches, each in order, held
/// to `whole`, a refresh of a league whole.
pub fn assert_fetches_whole(document: &Value, whole: (&[&str], &[&str])) {
    let fetched = |action: &str| -> Vec<&str> {
        let actions = document["plan"]["actions"].as_array().expect("actions");
        let of = actions.iter().filter(|a| a["action"] == action);
        let mut ids: Vec<&str> = of.map(|a| a["id"].as_str().expect("an id")).collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(fetched("fetch_tab"), whole.0, "{document}");
    assert_eq!(fetched("fetch_character"), whole.1, "{document}");
    assert!(fetched("fetch_substash").is_empty(), "{document}");
}

/// An instant to write the world at when a test then records facts of
/// its own at fixed instants after it (40, 50 …), so that its records are
/// the newer fetches.
pub const EARLY: i64 = 30;

/// Counts the world decides, read by both doors. Alice's pc Standard
/// items: the priced tab's two, the substash's one, the six search items
/// and the character's one.
pub const ALICE_PC_STANDARD_ITEMS: usize = 10;
/// The places holding them: the folder, the priced tab, the map tab and
/// its substash, the three search tabs (one never fetched) and the
/// character.
pub const ALICE_PC_STANDARD_CONTAINERS: usize = 8;
/// What the site search of explicit life summing to 70 or more
/// (`sum(line("# to maximum Life" source=explicit).arg1)>=70`) matches in
/// Alice's pc Standard: `r1` (95), `r2` (75 explicit) and `kaom` (500).
pub const EXPLICIT_LIFE_70: usize = 3;

/// A currency stack, its note given, for a test that records one of its
/// own.
pub fn orb(id: &str, note: Option<&str>) -> Value {
    let mut v = json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                        "x": 0, "y": 0, "stackSize": 5 });
    if let Some(n) = note {
        v["note"] = json!(n);
    }
    v
}

impl Seeded {
    /// The owner's world, `worlds/seeded.world`.
    ///
    /// Alice holds pc Standard, pc Hardcore and poe2 Standard, lists
    /// Settlers too, and prices and syncs:
    ///
    /// | tab | name | holds |
    /// | --- | --- | --- |
    /// | `f1` | Sale (folder) | `c1` |
    /// | `c1` | ~price 3 chaos (public) | `i-noted` (noted `~price 5 chaos`), `i-plain` |
    /// | `m1` | Maps | substash `s1`: `i-map` |
    /// | `t1` | Rings | `r1` (life 95, fire res 65), `r2` (life 20 implicit and 75, fire res 40) |
    /// | `t2` | Dump | `kaom` (life 500, sockets R-R-G B), `r3` (implicit unread, life 40), `plain` (mana 20), `str` (strength 25) |
    /// | `t3` | Never | never fetched |
    /// | poe2 `p1` | Rings | `two` (spirit 30), `twin` (life 10, 20, 10) |
    /// | Hardcore `h1` | the hostile name | `i-hostile`, noted with markup |
    /// | Hardcore `t-gone` | Old | `i-gone`; fetched, then left out of the listing |
    ///
    /// The character Exile (pc Standard) wears `i-worn`. The prices: `i-plain`
    /// at 3 chaos, the folder `pc/f1` skipped, and `i-elsewhere`, held
    /// nowhere, skipped. The policy syncs pc Standard and Settlers.
    /// Bob holds one pc Standard tab of three items; Carol only logged in.
    pub fn owner() -> Seeded {
        Seeded::read("seeded")
    }

    /// The owner alone in her pc Standard, the league she plays: one
    /// account and one league, what the pricing and search tests read.
    pub fn home() -> Seeded {
        Seeded::owner().alone(ALICE).scopes(&[(PC, STANDARD)])
    }

    /// Alice alone where the two places a bare request could mean are
    /// apart, neither of them pc Standard: her facts hold pc Hardcore and
    /// nothing else, and her policy names pc Settlers alone.
    pub fn split() -> Seeded {
        let mut split = Seeded::owner().alone(ALICE).scopes(&[(PC, HARDCORE)]);
        for a in &mut split.accounts {
            a.policy = Some(json!({ "version": 3, "realms": { PC: { "leagues": {
                SETTLERS: { "tabs": "all", "max_age_seconds": 86400 } } } } }));
        }
        split
    }

    /// [`Seeded::home`] under a policy that names another league alone, which
    /// a refresh of her league whole never reads.
    pub fn elsewhere() -> Seeded {
        let mut elsewhere = Seeded::home();
        elsewhere.accounts[0].policy = Seeded::split().accounts[0].policy.clone();
        elsewhere
    }

    /// Alice alone with a PoE2 character and nothing else: a league with no
    /// stash tabs.
    pub fn mage() -> Seeded {
        let mut mage = Seeded::owner().alone(ALICE).scopes(&[]);
        mage.add(&format!("as {ALICE}"));
        mage.add(concat!(
            r#"characters poe2"#,
            "\n",
            r#"  {"id":"mage","name":"Mage","league":"Standard"}"#,
            "\n",
            r#"character poe2/Mage {"id":"mage","name":"Mage","league":"Standard","equipment":[],"inventory":[]}"#,
        ));
        mage
    }

    /// The same facts with no sync policy, so a request that names no
    /// place is settled over what the facts hold.
    pub fn no_policy(mut self) -> Seeded {
        for a in &mut self.accounts {
            a.policy = None;
        }
        self
    }

    /// What this table holds beyond `written`, a table already on disk:
    /// the responses `written` lacks, of the accounts that have any, with
    /// no intent and no saved search. Written after `written`, it brings
    /// the store to this table's facts.
    pub fn beyond(&self, written: &Seeded) -> Seeded {
        let accounts = self
            .accounts
            .iter()
            .filter_map(|a| {
                let before = written.accounts.iter().find(|w| w.name == a.name);
                let responses: Vec<Response> = a
                    .responses
                    .iter()
                    .filter(|r| before.is_none_or(|w| !w.responses.contains(r)))
                    .cloned()
                    .collect();
                (!responses.is_empty()).then(|| Account {
                    responses,
                    prices: Vec::new(),
                    policy: None,
                    ..a.clone()
                })
            })
            .collect();
        let mut beyond = self.clone();
        beyond.accounts = accounts;
        beyond.saved.clear();
        beyond
    }

    /// The accounts named, in the table's order; every other one dropped.
    pub fn accounts(mut self, names: &[&str]) -> Seeded {
        self.accounts.retain(|a| names.contains(&a.name.as_str()));
        self
    }

    /// The one account named, alone: what a test that means one account
    /// reads.
    pub fn alone(self, name: &str) -> Seeded {
        self.accounts(&[name])
    }

    /// Only the facts of the scopes named, each a realm and a league: a
    /// league listing and its tabs outside them dropped, a character in a
    /// league outside them left out of its realm's listing, and a realm no
    /// scope names dropped whole. The league list, the profiles and the
    /// intent stay.
    pub fn scopes(mut self, kept: &[(&str, &str)]) -> Seeded {
        let keeps = |realm: &str, league: Option<&str>| {
            kept.iter()
                .any(|(r, l)| *r == realm && league.is_none_or(|league| *l == league))
        };
        for a in &mut self.accounts {
            for r in &mut a.responses {
                if let Endpoint::Characters { realm } = &r.endpoint
                    && let Some(listed) = r.body["characters"].as_array_mut()
                {
                    listed.retain(|c| keeps(realm, c["league"].as_str()));
                }
            }
            a.responses.retain(|r| match &r.endpoint {
                Endpoint::Stashes { realm, league } | Endpoint::Stash { realm, league, .. } => {
                    keeps(realm, Some(league))
                }
                Endpoint::Characters { realm } => keeps(realm, None),
                Endpoint::Character { realm, .. } => {
                    keeps(realm, r.body["character"]["league"].as_str())
                }
                Endpoint::Leagues | Endpoint::Profile => true,
            });
        }
        self
    }

    /// The tabs named listed and never fetched: their fetches dropped, on
    /// every account.
    pub fn unfetched(mut self, tabs: &[&str]) -> Seeded {
        for a in &mut self.accounts {
            a.responses.retain(
                |r| !matches!(&r.endpoint, Endpoint::Stash { id, .. } if tabs.contains(&id.as_str())),
            );
        }
        self
    }

    /// No saved search.
    pub fn without_saved(mut self) -> Seeded {
        self.saved.clear();
        self
    }

    /// No account's league list: never fetched.
    pub fn without_league_list(mut self) -> Seeded {
        for a in &mut self.accounts {
            a.responses.retain(|r| r.endpoint != Endpoint::Leagues);
        }
        self
    }

    /// No intent on any account: no price, no policy.
    pub fn without_intent(mut self) -> Seeded {
        for a in &mut self.accounts {
            a.prices.clear();
            a.policy = None;
        }
        self
    }

    /// Alice's pc Standard tab `t3` fetched, holding what the category
    /// tests ask for (`worlds/categories.world`).
    pub fn with_categories(self) -> Seeded {
        self.and("categories")
    }

    /// Alice's pc Standard tab `t3` fetched, holding `many`, a ring with
    /// eight Spirit lines: more lines than a row shows
    /// (`worlds/many-lines.world`).
    pub fn with_many_lines(self) -> Seeded {
        self.and("many-lines")
    }

    /// The world, then what the file `<name>.world` says, recorded last.
    fn and(mut self, name: &str) -> Seeded {
        self.add(&format!("use {name}"));
        self
    }
}
