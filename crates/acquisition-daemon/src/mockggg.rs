//! The mock GGG: OAuth (the authorize page, a PKCE-checked token
//! exchange, refresh rotation) and the API's routes with real-shaped
//! bodies and counting policies (`MockPolicy`), served on a listener on
//! 127.0.0.1 or in-process to the daemon's tests, so nothing leaves the
//! machine.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::ratelimit::{Clock, SystemClock};
use anyhow::Result;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::auth;

/// The default mock account; the login page takes any other name, so a
/// two-account test is hermetic. Access and refresh tokens carry the
/// username (`at-<random>.<user>`), which is how data requests are
/// attributed and counted per account (N37: `Account` rules are per
/// account on real GGG).
pub(crate) const USERNAME: &str = "ExileTester";
/// C226: ten minutes, so a mock token outlives a send's deadline (60 s)
/// as GGG's does (ten hours, N33): one that lived no longer would be
/// due at every send, and no job would go.
const ACCESS_TOKEN_TTL_SECONDS: u64 = 600;

/// The user-agent the registration is known by (invariant 4), the shipped
/// app's shape with this package's version.
const REGISTERED_USER_AGENT: &str = concat!(
    "acquisition/",
    env!("CARGO_PKG_VERSION"),
    " (contact: gerwaric@gmail.com)"
);

struct PendingCode {
    challenge: String,
    redirect_uri: String,
    username: String,
}

fn token_for(prefix: &str, username: &str) -> String {
    format!("{}.{username}", auth::random_token(prefix))
}

/// The username a mock token was issued to. A token without one (tests
/// hand the mock bare tokens) is attributed to itself, so it is still one
/// distinct account for counting.
fn token_user(token: &str) -> Option<&str> {
    Some(token.split_once('.').map_or(token, |(_, user)| user))
}

/// A server-side rate-limit policy, simulated truthfully enough to test the
/// limiter against: real sliding windows, real restrictions, real 429s with
/// `Retry-After`, state headers that are post-increment and 1:1 (N25), and
/// HEADs that report but don't count (N24). Not simulated: the server's
/// timing-bucket quantization (N11–N12).
struct MockPolicy {
    name: &'static str,
    /// `Account` (counted per account: one policy instance per username)
    /// or `Ip` (shared by everyone behind this mock, like the real token
    /// endpoint — N33).
    scope: &'static str,
    /// `(max_hits, period, restriction)` per window, initial first (N23),
    /// in seconds once divided ([`MockPolicy::divided`]).
    windows: Vec<(u32, u64, u64)>,
    hits: VecDeque<Instant>,
    restricted_until: Option<Instant>,
}

impl MockPolicy {
    fn new(name: &'static str, windows: &'static [(u32, u64, u64)]) -> Self {
        Self::scoped(name, "Account", windows)
    }

    fn scoped(
        name: &'static str,
        scope: &'static str,
        windows: &'static [(u32, u64, u64)],
    ) -> Self {
        MockPolicy {
            name,
            scope,
            windows: windows.to_vec(),
            hits: VecDeque::new(),
            restricted_until: None,
        }
    }

    /// Every window's period and restriction divided by `divisor`, each
    /// floored at one second; the hit counts kept. At 1, the windows as
    /// the table writes them.
    fn divided(mut self, divisor: u64) -> Self {
        for window in &mut self.windows {
            window.1 = (window.1 / divisor).max(1);
            window.2 = (window.2 / divisor).max(1);
        }
        self
    }

    fn hits_within(&self, period: u64, now: Instant) -> u32 {
        self.hits
            .iter()
            .filter(|&&h| now.duration_since(h) < Duration::from_secs(period))
            .count() as u32
    }

    /// Apply one request. Returns `(ok, extra response headers)`; when
    /// `!ok` the caller answers 429. `counts` is false for HEAD.
    fn request(&mut self, counts: bool, now: Instant) -> (bool, String) {
        let longest = self.windows.iter().map(|w| w.1).max().unwrap_or(0);
        while self
            .hits
            .front()
            .is_some_and(|&h| now.duration_since(h) >= Duration::from_secs(longest))
        {
            self.hits.pop_front();
        }
        if self.restricted_until.is_some_and(|t| t <= now) {
            self.restricted_until = None;
        }
        let mut ok = true;
        if self.restricted_until.is_some() {
            ok = false;
        } else if counts {
            // The request that would exceed a window is rejected and starts
            // that window's restriction.
            if let Some(w) = self
                .windows
                .iter()
                .find(|w| self.hits_within(w.1, now) >= w.0)
            {
                self.restricted_until = Some(now + Duration::from_secs(w.2));
                ok = false;
            } else {
                self.hits.push_back(now);
            }
        }
        let limits: Vec<String> = self
            .windows
            .iter()
            .map(|w| format!("{}:{}:{}", w.0, w.1, w.2))
            .collect();
        let restricted_for = self
            .restricted_until
            .map(|t| t.saturating_duration_since(now).as_secs_f64().ceil() as u64)
            .unwrap_or(0);
        let state: Vec<String> = self
            .windows
            .iter()
            .map(|w| format!("{}:{}:{}", self.hits_within(w.1, now), w.1, restricted_for))
            .collect();
        let mut headers = format!(
            "X-Rate-Limit-Policy: {}\r\nX-Rate-Limit-Rules: {scope}\r\nX-Rate-Limit-{scope}: {}\r\nX-Rate-Limit-{scope}-State: {}\r\n",
            self.name,
            limits.join(","),
            state.join(","),
            scope = self.scope,
        );
        if !ok {
            headers.push_str(&format!("Retry-After: {restricted_for}\r\n"));
        }
        (ok, headers)
    }
}

/// Live policy instances keyed by `"<path key>"` for `Ip` rules and
/// `"<path key>\n<username>"` for `Account` rules, created on first use
/// from `policy_template`, divided by the start's window divisor.
struct PolicyBook {
    divisor: u64,
    live: Mutex<HashMap<String, MockPolicy>>,
}

type Policies = Arc<PolicyBook>;

/// The knob that shortens the mock's rate-limit windows, for a test run
/// that would otherwise wait them out in real time.
const WINDOW_DIVISOR: &str = "ACQ_MOCK_WINDOW_DIVISOR";

/// `ACQ_MOCK_WINDOW_DIVISOR=<n>`, read once at the mock's start: every
/// policy's period and restriction divided by `n`, each floored at one
/// second, and nothing else. Unset, 1: the windows as GGG's. A value that
/// is not a whole number of 1 or more is refused, in words that say the
/// form, and the mock does not start.
fn window_divisor(value: Option<&std::ffi::OsStr>) -> Result<u64> {
    let Some(value) = value else {
        return Ok(1);
    };
    match value.to_str().and_then(|v| v.parse::<u64>().ok()) {
        Some(n) if n >= 1 => Ok(n),
        _ => anyhow::bail!(
            "{WINDOW_DIVISOR}={} is refused: it takes a whole number of 1 or more, \
             the divisor of the mock's rate-limit windows (unset, 1)",
            value.to_string_lossy()
        ),
    }
}

/// The mock's policy table. Real shapes from the first capture (N23):
/// `/character` is the real character-list policy; `/fetch` borrows its
/// shape under a mock name so the limiter sees two independent policies.
fn policy_template(path_key: &str) -> Option<MockPolicy> {
    Some(match path_key {
        "/character" => MockPolicy::new(
            "character-list-request-limit",
            &[(2, 10, 60), (5, 300, 300)],
        ),
        "/stash" => MockPolicy::new("stash-list-request-limit", &[(10, 15, 60), (30, 60, 300)]),
        "/stash/tab" => MockPolicy::new("stash-request-limit", &[(15, 10, 60), (30, 300, 300)]),
        "/fetch" => MockPolicy::new("mock-fetch-request-limit", &[(5, 10, 60), (30, 300, 300)]),
        // Real shape (N40).
        "/character/name" => {
            MockPolicy::new("character-request-limit", &[(5, 10, 60), (30, 300, 300)])
        }
        // `/profile` has no policy on the wire (N38: GET answers without
        // rate headers, HEAD is 403) — handled before the policy step, so
        // it has no template.
        // `/account/leagues`: real shape (N39); the real endpoint counts
        // HEAD too, and so does the mock.
        "/account/leagues" => {
            MockPolicy::new("league-request-limit", &[(5, 10, 60), (10, 60, 300)])
        }
        "/token" => MockPolicy::scoped("token-request-limit", "Ip", &[(60, 30, 30)]),
        _ => return None,
    })
}

/// The mock profile: a stable per-username uuid, the shape GGG returns.
fn profile_body(bearer_user: Option<&str>) -> serde_json::Value {
    let hash = bearer_user.map_or(0, |u| {
        u.bytes()
            .fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64))
            & 0xffff_ffff_ffff
    });
    json!({
        "uuid": format!("00000000-0000-4000-8000-{hash:012x}"),
        "name": bearer_user.unwrap_or(USERNAME),
        "realm": "pc",
        "guild": { "name": "Playground" },
        "twitch": { "name": "exiletester" },
    })
}

/// Apply one request to the policy for `path_key` as `username` (`None`
/// for the unauthenticated `/fetch` and the `Ip`-scoped token endpoint).
fn apply_policy(
    policies: &Policies,
    path_key: &str,
    username: Option<&str>,
    counts: bool,
    now: Instant,
) -> (bool, String) {
    let template = policy_template(path_key).expect("policy for path");
    let key = match (template.scope, username) {
        ("Account", Some(user)) => format!("{path_key}\n{user}"),
        _ => path_key.to_string(),
    };
    let mut live = policies.live.lock().unwrap();
    live.entry(key)
        .or_insert_with(|| template.divided(policies.divisor))
        .request(counts, now)
}

/// The mock account's stash tree, shaped like the real API answered on
/// 2026-08-20: folders carry their children in the *list*; map/unique tabs
/// reveal substash stubs (with `metadata.items` counts and `parent`) only
/// when fetched; substashes carry the items. `(id, name, type, items,
/// parent)`; folders and map/unique parents have no items of their own.
const MOCK_TABS: &[(&str, &str, &str, usize, Option<&str>)] = &[
    ("cur1", "Currency", "CurrencyStash", 3, None),
    ("dump", "Dump", "PremiumStash", 5, None),
    ("fold", "Old leagues", "Folder", 0, None),
    ("old1", "Old 1", "PremiumStash", 2, Some("fold")),
    ("old2", "Old 2", "QuadStash", 2, Some("fold")),
    ("uniq", "Uniques", "UniqueStash", 0, None),
    ("u001", "", "UniqueStash", 2, Some("uniq")),
    ("u002", "", "UniqueStash", 3, Some("uniq")),
    ("u003", "", "UniqueStash", 4, Some("uniq")),
    ("maps", "Maps", "MapStash", 0, None),
    ("m001", "", "MapStash", 1, Some("maps")),
    ("m002", "", "MapStash", 2, Some("maps")),
    ("m003", "", "MapStash", 3, Some("maps")),
    ("m004", "", "MapStash", 4, Some("maps")),
    ("mape", "Maps (empty)", "MapStash", 0, None),
];

/// The mock account's leagues on pc, as `/account/leagues` lists them:
/// `(id, description, category, tab id prefix)`. Standard holds the
/// fixture's tree and items. Every other league holds the same tree of
/// names, types and the folder, its ids prefixed so none is Standard's,
/// every tab empty and no substash stub under the map and unique tabs, as
/// GGG appears to list only non-empty substashes: the account's purchased
/// tabs, present and bare, as a league is on its first morning.
/// `Rehearsal` is the fixture's challenge league, named so nobody takes it
/// for a real one. A league this table does not list is answered 404 on
/// its stash list and on its tabs: the mock's convention, as it answers a
/// tab it does not hold, and not GGG's. What GGG answers a stash list for
/// a league that does not exist is unrecorded; it is never provoked
/// (N27, the invalid-request budget).
/// Each league's `startAt` as GGG gives it, ISO 8601 UTC: the permanent
/// two on one made-up day, the challenge league later, so the stored list
/// reads it as the newest start.
const MOCK_LEAGUES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "Standard",
        "The default game mode.",
        "Standard",
        "",
        "2013-01-23T21:00:00Z",
    ),
    (
        "Hardcore",
        "A character killed in Hardcore is moved to Standard.",
        "Standard",
        "hc-",
        "2013-01-23T21:00:00Z",
    ),
    (
        "Rehearsal",
        "The mock's challenge league, empty on its first morning.",
        "Rehearsal",
        "rh-",
        "2026-10-30T20:00:00Z",
    ),
];

/// A listed league's tab id prefix, `""` for Standard; `None` for a
/// league the mock does not list. The league arrives as the path segment
/// (`%20` for a space, undecoded), so a name with a space is unlisted.
fn league_prefix(league: &str) -> Option<&'static str> {
    MOCK_LEAGUES.iter().find(|l| l.0 == league).map(|l| l.3)
}

/// `GET /account/leagues`: the three of [`MOCK_LEAGUES`], each in the
/// shape the real endpoint gives (`id`, `realm`, `description`,
/// `category.id`, `startAt`).
fn mock_league_list() -> serde_json::Value {
    let leagues: Vec<serde_json::Value> = MOCK_LEAGUES
        .iter()
        .map(|(id, description, category, _, start)| {
            json!({ "id": id, "realm": "pc", "description": description,
                    "category": { "id": category }, "startAt": start })
        })
        .collect();
    json!({ "leagues": leagues })
}

/// Tabs the listing marks `public`, whose notes the game itself lists
/// for sale (C81, the effective price: only a public tab's game side is
/// a statement). `old1` holds the fixture's noted jewel.
const PUBLIC_TABS: &[&str] = &["old1"];

fn mock_tab(
    id: &str,
) -> Option<&'static (
    &'static str,
    &'static str,
    &'static str,
    usize,
    Option<&'static str>,
)> {
    MOCK_TABS.iter().find(|t| t.0 == id)
}

/// C123 (the mock's real-shaped items): the fixture, compiled into
/// `acqd`, never a path read at run time. An
/// object from a location key to the whole item array GGG would send
/// there: a tab id (`dump`), or `{character}-equipment` and
/// `{character}-inv`. Its bodies are the owner's own items as his store
/// exported them, changed in two ways only: `x` and `y` set to fit the
/// mock tab, and the armour's six gems nested back into its
/// `socketedItems` in socket order, as GGG sends them (the store lifts
/// each gem into a row of its own, so the export carried them apart).
/// Fake Items fill each held array to its location's count, so a listing
/// count never moves; the stored item count does, by the gems.
const MOCK_ITEMS_JSON: &str = include_str!("mock-items.json");

/// The fixture, parsed once. A fixture that does not parse is a broken
/// build, never input (C47), so the panic says so in words.
static MOCK_ITEMS: LazyLock<serde_json::Map<String, serde_json::Value>> = LazyLock::new(|| {
    serde_json::from_str(MOCK_ITEMS_JSON)
        .expect("the mock's compiled-in item fixture, mock-items.json, is a JSON object")
});

/// A mock character's array sizes: one equipped item, four in the
/// inventory.
const EQUIPMENT_SLOTS: usize = 1;
const INVENTORY_SLOTS: usize = 4;

/// The items at a location: the fixture's array where it holds the key,
/// else `n` Fake Items. A held array's length is the location's count, a
/// property the fixture test holds.
fn mock_items(key: &str, n: usize) -> Vec<serde_json::Value> {
    if let Some(serde_json::Value::Array(held)) = MOCK_ITEMS.get(key) {
        return held.clone();
    }
    // the slot word GGG gives an item where it sits: a stash item reads
    // `Stash1` (T13), a character's `MainInventory` or its slot's name
    let inventory = if key.ends_with("-inv") {
        "MainInventory"
    } else if key.ends_with("-equipment") {
        "Helm"
    } else {
        "Stash1"
    };
    (0..n)
        .map(|i| {
            json!({
                "id": format!("{key}-item{i}"), "name": "", "typeLine": format!("Fake Item {i}"),
                "baseType": format!("Fake Item {i}"), "w": 1, "h": 1, "x": i, "y": 0,
                "inventoryId": inventory, "league": "Standard", "frameType": 0, "frameTypeId": "Normal",
                "identified": true,
            })
        })
        .collect()
}

/// Substash stubs as the real API lists them on a fetched map/unique tab.
fn mock_children_stubs(parent: &str) -> Vec<serde_json::Value> {
    MOCK_TABS
        .iter()
        .filter(|t| t.4 == Some(parent) && t.3 > 0)
        .map(|t| {
            let mut md = json!({ "items": t.3 });
            if t.2 == "MapStash" {
                md["map"] = json!({ "index": 0, "name": format!("Map (Tier {})", t.3), "section": format!("tier{}", t.3) });
            }
            json!({ "id": t.0, "name": t.1, "type": t.2, "parent": parent, "metadata": md })
        })
        .collect()
}

/// The stash list: top-level tabs, folders with nested children, no items.
/// A data path as GGG reads it: the policy it falls under, the realm (pc
/// by omission — the second segment of `/character/...` or `/stash/...`
/// is a realm only when it is a legal segment value, so a character
/// named `pc` is a name), and the segments after the realm.
struct DataRoute<'a> {
    policy_key: &'a str,
    realm: acquisition_protocol::realm::Realm,
    parts: Vec<&'a str>,
}

/// `None` for a realm the family does not take: GGG has no such route
/// (the stash endpoints are PoE1 only), so the mock answers 404 rather
/// than inventing one — a daemon that renders it is the bug this catches.
fn classify_data_path(path: &str) -> Option<DataRoute<'_>> {
    use acquisition_protocol::realm::{Family, Realm};
    fn split(rest: &str) -> (Realm, Vec<&str>) {
        let mut parts: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
        match parts.first().and_then(|s| Realm::parse(s)) {
            Some(realm) if realm.segment().is_some() => {
                parts.remove(0);
                (realm, parts)
            }
            _ => (Realm::Pc, parts),
        }
    }
    if let Some(rest) = path.strip_prefix("/character") {
        let (realm, parts) = split(rest);
        if !Family::Characters.accepts(realm) {
            return None;
        }
        // `/character[/realm]` lists; `/character[/realm]/{name}` fetches.
        let policy_key = if parts.is_empty() {
            "/character"
        } else {
            "/character/name"
        };
        return Some(DataRoute {
            policy_key,
            realm,
            parts,
        });
    }
    if let Some(rest) = path.strip_prefix("/stash") {
        let (realm, parts) = split(rest);
        if !Family::Stashes.accepts(realm) || parts.is_empty() {
            return None;
        }
        // `/stash[/realm]/{league}` is the list; `/stash[/realm]/{league}/{id}[/{sub}]`
        // is one tab, under its own policy (N7).
        let policy_key = if parts.len() >= 2 {
            "/stash/tab"
        } else {
            "/stash"
        };
        return Some(DataRoute {
            policy_key,
            realm,
            parts,
        });
    }
    Some(DataRoute {
        policy_key: path,
        realm: Realm::Pc,
        parts: Vec::new(),
    })
}

/// `GET /character[/realm]`. The mock account plays PoE1 on pc and has
/// one PoE2 character; the console realms list nothing. Each entry's
/// `realm` field says the realm it was listed under, as live: the docs
/// give the field as `pc|xbox|sony`, and a PoE2 listing reports `poe2`
/// (N42; the store stamps the request's realm regardless, C60).
fn mock_character_list(realm: acquisition_protocol::realm::Realm) -> serde_json::Value {
    use acquisition_protocol::realm::Realm;
    // `experience` rides on every entry as it does live (N42), matching
    // the fetched body's, so a plan's freshness heuristic sees an
    // agreeing listing and the loop closes.
    let characters = match realm {
        Realm::Pc => json!([
            { "id": "fake0001", "name": "StashHoarder", "realm": "pc",
              "class": "Scion", "league": "Standard", "level": 97, "experience": MOCK_EXPERIENCE },
            { "id": "fake0002", "name": "MuleQuadTab", "realm": "pc",
              "class": "Witch", "league": "Standard", "level": 12, "experience": MOCK_EXPERIENCE },
        ]),
        Realm::Poe2 => json!([
            { "id": "fake2001", "name": "SecondExile", "realm": "poe2",
              "class": "Monk", "league": "Standard", "level": 41, "experience": MOCK_EXPERIENCE },
        ]),
        Realm::Xbox | Realm::Sony => json!([]),
    };
    json!({ "characters": characters })
}

/// One experience value for every mock character, list entry and body
/// alike: the mock account never plays, so nothing ever proves change.
const MOCK_EXPERIENCE: u64 = 4_250_334_444;

/// `GET /character[/realm]/{name}`: equipment + inventory (+ `skills`
/// for a PoE2 character, the array the docs add there).
fn mock_character(realm: acquisition_protocol::realm::Realm, name: &str) -> serde_json::Value {
    // The id is the listed one for a listed name, so a fetch lands on the
    // list's row; a name the list does not carry gets its own id — a
    // recreated character, as the real API would answer.
    let listed = mock_character_list(realm);
    let id = listed["characters"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["name"] == name)
        .and_then(|c| c["id"].as_str().map(str::to_string))
        .unwrap_or_else(|| format!("fake-{name}"));
    let mut character = json!({
        "id": id, "name": name, "realm": realm.as_str(), "class": "Scion", "league": "Standard", "level": 97,
        "experience": MOCK_EXPERIENCE,
        "equipment": mock_items(&format!("{name}-equipment"), EQUIPMENT_SLOTS),
        "inventory": mock_items(&format!("{name}-inv"), INVENTORY_SLOTS),
        "jewels": [],
    });
    if realm == acquisition_protocol::realm::Realm::Pc && name == "StashHoarder" {
        // The animate guardian's gear (N43): its own array, slot-named
        // `inventoryId`s at x/y 0 — the item alone cannot say which array
        // it sits in.
        character["guardian"] = json!([
            { "id": format!("{name}-guardian-helm"), "name": "", "typeLine": "Iron Hat", "baseType": "Iron Hat",
              "w": 2, "h": 2, "x": 0, "y": 0, "inventoryId": "Helm", "league": "Standard", "frameType": 0, "frameTypeId": "Normal", "identified": true },
            { "id": format!("{name}-guardian-weapon"), "name": "", "typeLine": "Rusted Sword", "baseType": "Rusted Sword",
              "w": 1, "h": 3, "x": 0, "y": 0, "inventoryId": "Weapon", "league": "Standard", "frameType": 0, "frameTypeId": "Normal", "identified": true },
        ]);
    }
    if realm == acquisition_protocol::realm::Realm::Poe2 {
        character["class"] = json!("Monk");
        // An item-granted skill (N44): the weapon carries it id-less in
        // its `socketedItems` with no socket of its own, and the identical
        // object is repeated as `skills[0]`; a support socketed into it is
        // id-less too. Never a row.
        let granted = json!({ "typeLine": "Skeletal Warrior", "baseType": "Skeletal Warrior", "frameType": 4, "frameTypeId": "Gem",
            "support": false, "realm": "poe2", "sockets": [ { "group": 0, "type": "gem" } ],
            "socketedItems": [ { "typeLine": "Meat Shield I", "baseType": "Meat Shield I", "frameType": 4, "frameTypeId": "Gem", "support": true, "realm": "poe2" } ] });
        character["equipment"].as_array_mut().unwrap().push(json!(
            { "id": format!("{name}-sceptre"), "name": "", "typeLine": "Rattling Sceptre", "baseType": "Rattling Sceptre",
              "w": 2, "h": 3, "x": 0, "y": 0, "inventoryId": "Weapon", "league": "Standard", "realm": "poe2", "frameType": 0, "frameTypeId": "Normal",
              "sockets": [], "socketedItems": [ granted.clone() ] }
        ));
        character["skills"] = json!([
            granted,
            { "id": format!("{name}-skill0"), "typeLine": "Falling Thunder", "baseType": "Falling Thunder",
              "w": 1, "h": 1, "x": 0, "y": 0, "inventoryId": "SkillSlots", "league": "Standard", "realm": "poe2", "frameType": 4, "frameTypeId": "Gem" },
        ]);
    }
    json!({ "character": character })
}

/// The stash list of a listed league (`None` for one the mock does not
/// list): Standard's ids as the tab table gives them, another league's
/// under its prefix ([`MOCK_LEAGUES`]).
fn mock_stash_list(league: &str) -> Option<serde_json::Value> {
    let prefix = league_prefix(league)?;
    let top: Vec<serde_json::Value> = MOCK_TABS
        .iter()
        .enumerate()
        .filter(|(_, t)| t.4.is_none())
        .map(|(i, t)| {
            let mut v = json!({ "id": format!("{prefix}{}", t.0), "name": t.1, "type": t.2, "index": i, "metadata": { "colour": "7c5436" }, "league": league });
            if acquisition_store::is_folder_type(t.2) {
                v["children"] = json!(MOCK_TABS
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.4 == Some(t.0))
                    .map(|(j, c)| {
                        let mut child = json!({ "id": format!("{prefix}{}", c.0), "name": c.1, "type": c.2, "index": j, "folder": format!("{prefix}{}", t.0), "metadata": { "colour": "7c5436", "folder": true } });
                        if PUBLIC_TABS.contains(&c.0) {
                            child["metadata"]["public"] = json!(true);
                        }
                        child
                    })
                    .collect::<Vec<_>>());
            }
            v
        })
        .collect();
    Some(json!({ "stashes": top }))
}

/// One fetched tab or substash of a listed league. Standard's tabs hold
/// the fixture's items and its map and unique tabs list their substash
/// stubs; another league's tab, its id under the league's prefix, is
/// empty, lists no stub and has no substash to fetch.
fn mock_stash(league: &str, id: &str, sub: Option<&str>) -> Option<serde_json::Value> {
    let prefix = league_prefix(league)?;
    if !prefix.is_empty() {
        let t = mock_tab(id.strip_prefix(prefix)?)?;
        if sub.is_some()
            || t.4.is_some_and(|p| {
                mock_tab(p).is_some_and(|p| !acquisition_store::is_folder_type(p.2))
            })
        {
            return None;
        }
        return Some(json!({ "stash": {
            "id": id, "name": t.1, "type": t.2, "index": 0, "metadata": { "colour": "7c5436" }, "items": [],
        } }));
    }
    let t = mock_tab(sub.unwrap_or(id))?;
    if sub.is_some() && t.4 != Some(id) {
        return None; // a substash is only reachable under its own parent
    }
    let mut v = json!({ "id": t.0, "name": t.1, "type": t.2, "index": 0, "metadata": { "colour": "7c5436" }, "items": mock_items(t.0, t.3) });
    if let Some(p) = t.4 {
        v["parent"] = json!(p);
        v["metadata"]["items"] = json!(t.3);
    }
    if matches!(t.2, "MapStash" | "UniqueStash") && t.4.is_none() {
        let stubs = mock_children_stubs(t.0);
        if !stubs.is_empty() {
            v["children"] = json!(stubs);
        }
    }
    Some(json!({ "stash": v }))
}

/// Start the provider on an ephemeral port; returns its base URL.
/// Start the mock on the system clock (the daemon's default provider),
/// its windows divided by `ACQ_MOCK_WINDOW_DIVISOR`, the one place the
/// environment is read for them.
pub async fn start() -> Result<String> {
    let divisor = window_divisor(std::env::var_os(WINDOW_DIVISOR).as_deref())?;
    start_with_clock(Arc::new(SystemClock), divisor).await
}

/// Start the mock with its rate-limit counters on `clock`. A test that
/// drives the daemon on a manual clock must give the mock the same one,
/// or the mock's windows expire in real time while the limiter's expire in
/// virtual time and every hold looks like a violation. Its windows are
/// divided by `divisor`, the caller's, never the environment's: a test's
/// mock takes its windows from the test (1, GGG's).
pub(crate) async fn start_with_clock(clock: Arc<dyn Clock>, divisor: u64) -> Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
    let mock = Mock::new(clock, divisor);
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(handle(stream, mock.clone()));
        }
    });
    Ok(base)
}

/// The mock's TCP face: a request read, answered, and the answer written.
async fn handle(mut stream: TcpStream, mock: Mock) {
    let Some(req) = read_request(&mut stream).await else {
        return;
    };
    let answer = mock.answer(&req);
    let _ = stream.write_all(answer.text().as_bytes()).await;
}

/// The mock's state, shared by its faces: the codes it issued, its
/// policies' windows, the clock they run on, and the sessions it issued.
#[derive(Clone)]
pub(crate) struct Mock {
    codes: Arc<Mutex<HashMap<String, PendingCode>>>,
    policies: Policies,
    clock: Arc<dyn Clock>,
    /// N61 (a session per cookieless request): every anonymous session
    /// the mock issued, in order.
    sessions: Arc<Mutex<Vec<String>>>,
}

/// One answer of the mock: its status, its content type (none for the
/// approval's redirect, which carries a bare head), its extra headers
/// (zero or more whole `Name: value\r\n` lines) and its body.
pub(crate) struct MockAnswer {
    status: &'static str,
    content_type: Option<&'static str>,
    headers: String,
    body: String,
}

impl MockAnswer {
    fn of(status: &'static str, content_type: &'static str, headers: &str, body: &str) -> Self {
        MockAnswer {
            status,
            content_type: Some(content_type),
            headers: headers.to_string(),
            body: body.to_string(),
        }
    }

    fn plain(status: &'static str, content_type: &'static str, body: &str) -> Self {
        MockAnswer::of(status, content_type, "", body)
    }

    /// The answer as the TCP face writes it.
    pub(crate) fn text(&self) -> String {
        match self.content_type {
            Some(content_type) => {
                response_text(self.status, content_type, &self.headers, &self.body)
            }
            None => format!(
                "HTTP/1.1 {}\r\n{}Content-Length: 0\r\nConnection: close\r\n\r\n",
                self.status, self.headers
            ),
        }
    }
}

impl Mock {
    /// The mock's state with its rate-limit counters on `clock`, its
    /// windows divided by `divisor` ([`start_with_clock`]).
    pub(crate) fn new(clock: Arc<dyn Clock>, divisor: u64) -> Self {
        Mock {
            codes: Arc::default(),
            policies: Arc::new(PolicyBook {
                divisor,
                live: Mutex::default(),
            }),
            clock,
            sessions: Arc::default(),
        }
    }

    /// The anonymous sessions the mock issued to the daemon, in order
    /// (N61): one per request that carried none of them.
    #[cfg(test)]
    pub(crate) fn sessions(&self) -> Vec<String> {
        self.sessions.lock().unwrap().clone()
    }

    /// The mock's answer to `req`, whichever face read it: the TCP face's
    /// [`handle`], or an in-process transport in the daemon's tests. A
    /// request of the daemon's (every one but the two pages the browser
    /// opens, outside the daemon's boundary, invariant 1) that sends back
    /// no session the mock issued is issued a new one, as GGG issues one
    /// to every request that carries none (N61).
    pub(crate) fn answer(&self, req: &HttpRequest) -> MockAnswer {
        let daemons = !matches!(req.path.as_str(), "/authorize" | "/approve");
        let mut answer = self.reply(req, daemons);
        if daemons && !self.issued(req) {
            let mut sessions = self.sessions.lock().unwrap();
            let session = format!("mock-session-{}", sessions.len() + 1);
            answer.headers.push_str(&format!(
                "Set-Cookie: POESESSID={session}; path=/; HttpOnly\r\n"
            ));
            sessions.push(session);
        }
        answer
    }

    /// Whether `req` sends back a session the mock issued.
    fn issued(&self, req: &HttpRequest) -> bool {
        let sessions = self.sessions.lock().unwrap();
        req.headers.get("cookie").is_some_and(|cookie| {
            cookie
                .split(';')
                .filter_map(|pair| pair.trim().strip_prefix("POESESSID="))
                .any(|value| sessions.iter().any(|session| session == value))
        })
    }

    /// The answer itself, `daemons` when `req` is the daemon's.
    fn reply(&self, req: &HttpRequest, daemons: bool) -> MockAnswer {
        let Mock {
            codes,
            policies,
            clock,
            sessions: _,
        } = self;
        // Invariant 4, held where GGG would see it: every request the daemon
        // sends carries the registration's user-agent, written out here rather
        // than read from `provider::USER_AGENT`, so a change to either side is
        // refused by every test that faces the mock. The two pages the browser
        // opens carry the browser's own.
        if daemons
            && req.headers.get("user-agent").map(String::as_str) != Some(REGISTERED_USER_AGENT)
        {
            return MockAnswer::plain(
                "400 Bad Request",
                "application/json",
                &json!({ "error": "the request does not carry the registration's user-agent" })
                    .to_string(),
            );
        }
        match (req.method.as_str(), req.path.as_str()) {
            ("GET", "/authorize") => {
                let client_id = req.query.get("client_id").cloned().unwrap_or_default();
                let page = format!(
                    "<h1>Fake GGG OAuth</h1>\
                 <p>This is Acquisition's mock provider — no real accounts here.</p>\
                 <p>Authorize <b>{client_id}</b> as:</p>\
                 <form action=\"/approve\" method=\"get\">\
                 {hidden}\
                 <input name=\"user\" value=\"{USERNAME}\"> <button>Log in</button>\
                 </form>\
                 <p><a href=\"/approve?{}\">…or just authorize as {USERNAME}</a></p>",
                    req.raw_query,
                    hidden = req
                        .query
                        .iter()
                        .map(|(k, v)| format!(
                            "<input type=\"hidden\" name=\"{}\" value=\"{}\">",
                            html_escape(k),
                            html_escape(v)
                        ))
                        .collect::<String>(),
                );
                MockAnswer::plain("200 OK", "text/html", &page)
            }
            ("GET", "/approve") => {
                let (Some(redirect_uri), Some(state), Some(challenge)) = (
                    req.query.get("redirect_uri"),
                    req.query.get("state"),
                    req.query.get("code_challenge"),
                ) else {
                    return MockAnswer::plain("400 Bad Request", "text/plain", "missing params");
                };
                // `user` is the login page's field (any name); scripted logins
                // pass it on the approve URL. Default: the mock account.
                let username = req
                    .query
                    .get("user")
                    .filter(|u| !u.trim().is_empty())
                    .cloned()
                    .unwrap_or_else(|| USERNAME.to_string());
                let code = auth::random_token("code");
                codes.lock().unwrap().insert(
                    code.clone(),
                    PendingCode {
                        challenge: challenge.clone(),
                        redirect_uri: redirect_uri.clone(),
                        username,
                    },
                );
                let location = format!("{redirect_uri}?code={code}&state={}", urlencode(state));
                MockAnswer {
                    status: "302 Found",
                    content_type: None,
                    headers: format!("Location: {location}\r\n"),
                    body: String::new(),
                }
            }
            // Fake data endpoints mirroring GGG's `GET /character` (same job code
            // path in mock and real mode) plus `/fetch`, each behind its own
            // truthfully simulated rate-limit policy.
            ("GET" | "HEAD", path)
                if path == "/character"
                    || path == "/fetch"
                    || path == "/account/leagues"
                    || path == "/profile"
                    || path.starts_with("/character/")
                    || path.starts_with("/stash/") =>
            {
                // A realm a family does not take is a route GGG does not have.
                let Some(DataRoute {
                    policy_key,
                    realm,
                    parts,
                }) = classify_data_path(path)
                else {
                    return MockAnswer::plain(
                        "404 Not Found",
                        "application/json",
                        &json!({ "error": "Resource not found" }).to_string(),
                    );
                };
                let bearer_user = req
                    .headers
                    .get("authorization")
                    .and_then(|v| v.strip_prefix("Bearer "))
                    .and_then(|t| token_user(t.trim()))
                    .map(str::to_string);
                let authed = bearer_user.is_some();
                if policy_key != "/fetch" && !authed {
                    return MockAnswer::plain(
                        "401 Unauthorized",
                        "application/json",
                        &json!({ "error": "no bearer token" }).to_string(),
                    );
                }
                // `/profile` as GGG serves it (N38): HEAD is refused
                // outright, GET carries no `X-Rate-Limit-*` at all.
                if policy_key == "/profile" {
                    if req.method == "HEAD" {
                        return MockAnswer::plain(
                            "403 Forbidden",
                            "application/json",
                            &json!({ "error": "forbidden" }).to_string(),
                        );
                    }
                    let body = profile_body(bearer_user.as_deref());
                    return MockAnswer::plain("200 OK", "application/json", &body.to_string());
                }
                // HEAD is uncounted (N24) except on `/account/leagues`, where
                // GGG counts it (N39).
                let head_counts = policy_key == "/account/leagues";
                let (ok, extra) = apply_policy(
                    policies,
                    policy_key,
                    bearer_user.as_deref(),
                    req.method == "GET" || head_counts,
                    clock.now(),
                );
                if req.method == "HEAD" {
                    // ACQ_MOCK_DEGRADED_HEAD=1 reproduces the Dec-2023 regression
                    // (N20): policy name present, every other header missing.
                    let extra = if std::env::var_os("ACQ_MOCK_DEGRADED_HEAD").is_some() {
                        extra
                            .lines()
                            .filter(|l| l.starts_with("X-Rate-Limit-Policy"))
                            .map(|l| format!("{l}\r\n"))
                            .collect()
                    } else {
                        extra
                    };
                    // A counted HEAD is answered 200 where the free ones are
                    // 204 — the one tell observed on `/account/leagues`.
                    let status = if head_counts {
                        "200 OK"
                    } else {
                        "204 No Content"
                    };
                    return MockAnswer::of(status, "application/json", &extra, "");
                }
                if !ok {
                    return MockAnswer::of(
                        "429 Too Many Requests",
                        "application/json",
                        &extra,
                        &json!({ "error": "rate limited" }).to_string(),
                    );
                }
                // The mock account's stashes live on pc, as the owner's do:
                // a console listing is empty and a console tab is 404. Tab
                // and item ids are GGG-unique, so the mock never reuses pc's
                // under another realm.
                let body = if policy_key == "/stash/tab" {
                    match mock_stash(parts[0], parts[1], parts.get(2).copied())
                        .filter(|_| realm == acquisition_protocol::realm::Realm::Pc)
                    {
                        Some(v) => v,
                        None => {
                            return MockAnswer::plain(
                                "404 Not Found",
                                "application/json",
                                &json!({ "error": "no such stash" }).to_string(),
                            );
                        }
                    }
                } else if policy_key == "/stash" {
                    if realm != acquisition_protocol::realm::Realm::Pc {
                        json!({ "stashes": [] })
                    } else if let Some(list) = mock_stash_list(parts[0]) {
                        list
                    } else {
                        // the mock's convention for a league it does not
                        // list (`MOCK_LEAGUES`), never GGG's recorded answer
                        return MockAnswer::plain(
                            "404 Not Found",
                            "application/json",
                            &json!({ "error": "no such league" }).to_string(),
                        );
                    }
                } else if policy_key == "/character/name" {
                    mock_character(realm, parts[0])
                } else if req.path == "/account/leagues" {
                    mock_league_list()
                } else if policy_key == "/character" {
                    mock_character_list(realm)
                } else {
                    json!({
                        "items": [
                            { "name": "Headhunter", "type": "Leather Belt" },
                            { "name": "Tabula Rasa", "type": "Simple Robe" },
                        ],
                    })
                };
                MockAnswer::of("200 OK", "application/json", &extra, &body.to_string())
            }
            ("POST", "/token") => {
                let (ok, extra) = apply_policy(policies, "/token", None, true, clock.now());
                if !ok {
                    return MockAnswer::of(
                        "429 Too Many Requests",
                        "application/json",
                        &extra,
                        &json!({ "error": "rate limited" }).to_string(),
                    );
                }
                let form: HashMap<String, String> =
                    url::form_urlencoded::parse(req.body.as_bytes())
                        .into_owned()
                        .collect();
                let reply = token_reply(&form, codes);
                match reply {
                    Ok(body) => MockAnswer::of("200 OK", "application/json", &extra, &body),
                    Err(msg) => {
                        let body = json!({ "error": msg }).to_string();
                        MockAnswer::of("400 Bad Request", "application/json", &extra, &body)
                    }
                }
            }
            _ => MockAnswer::plain("404 Not Found", "text/plain", "not found"),
        }
    }
}

fn token_reply(
    form: &HashMap<String, String>,
    codes: &Mutex<HashMap<String, PendingCode>>,
) -> Result<String, String> {
    match form.get("grant_type").map(String::as_str) {
        Some("authorization_code") => {
            let (Some(code), Some(verifier), Some(redirect_uri)) = (
                form.get("code"),
                form.get("code_verifier"),
                form.get("redirect_uri"),
            ) else {
                return Err("invalid_request".into());
            };
            let Some(pending) = codes.lock().unwrap().remove(code) else {
                return Err("invalid_grant: unknown or reused code".into());
            };
            if auth::s256(verifier) != pending.challenge {
                return Err("invalid_grant: PKCE verification failed".into());
            }
            if *redirect_uri != pending.redirect_uri {
                return Err("invalid_grant: redirect_uri mismatch".into());
            }
            Ok(tokens(&pending.username))
        }
        // Stateless on purpose: any well-shaped refresh token survives a
        // provider restart, so keyring persistence works across daemon lives.
        // The username rides in the token.
        Some("refresh_token") => match form.get("refresh_token") {
            Some(rt) if rt.starts_with("rt-") => Ok(tokens(
                rt.split_once('.').map_or(USERNAME, |(_, user)| user),
            )),
            _ => Err("invalid_grant: bad refresh token".into()),
        },
        _ => Err("unsupported_grant_type".into()),
    }
}

fn tokens(username: &str) -> String {
    json!({
        "access_token": token_for("at", username),
        "refresh_token": token_for("rt", username),
        "expires_in": ACCESS_TOKEN_TTL_SECONDS,
        "token_type": "Bearer",
        "username": username,
    })
    .to_string()
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// ---- minimal HTTP plumbing (shared with the daemon's loopback listener) --

pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub raw_query: String,
    pub query: HashMap<String, String>,
    /// Lowercased header names.
    pub headers: HashMap<String, String>,
    pub body: String,
}

pub async fn read_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut tmp).await.ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if buf.len() > 65536 {
            return None;
        }
    };
    let head = std::str::from_utf8(&buf[..header_end]).ok()?.to_string();
    let mut lines = head.lines();
    let mut parts = lines.next()?.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let headers: HashMap<String, String> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let content_length = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = buf[header_end + 4..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut tmp).await.ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_length);
    let (path, raw_query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };
    let query = url::form_urlencoded::parse(raw_query.as_bytes())
        .into_owned()
        .collect();
    Some(HttpRequest {
        method,
        path,
        raw_query,
        query,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

pub async fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    respond_with(stream, status, content_type, "", body).await;
}

/// `extra_headers` must be zero or more full "Name: value\r\n" lines.
pub async fn respond_with(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &str,
    body: &str,
) {
    let response = response_text(status, content_type, extra_headers, body);
    let _ = stream.write_all(response.as_bytes()).await;
}

/// A response as [`respond_with`] writes it on the wire, whole: what an
/// in-process face of a fixture answers as the same bytes.
pub(crate) fn response_text(
    status: &str,
    content_type: &str,
    extra_headers: &str,
    body: &str,
) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}; charset=utf-8\r\n{extra_headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub fn urlencode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_protocol::realm::Realm;

    /// `ACQ_MOCK_WINDOW_DIVISOR`: unset is 1, the windows as GGG's; a
    /// whole number of 1 or more divides each period and restriction,
    /// floored at one second, the hit counts kept; anything else is
    /// refused at start in words that say the form.
    /// A test's mock takes its windows from the test, never from the
    /// environment: run as a child of this test binary with
    /// `ACQ_MOCK_WINDOW_DIVISOR=10` in its environment (the variable is
    /// never set in a test's own process), an in-process mock built with
    /// the divisor 1 answers GGG's windows. The child's half is
    /// [`an_in_process_mock_under_the_variable_answers_ggg_windows`].
    #[test]
    fn an_in_process_mocks_windows_are_the_tests_not_the_environments() {
        let module = module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest);
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                format!("{module}::an_in_process_mock_under_the_variable_answers_ggg_windows"),
                "--exact".into(),
                "--ignored".into(),
                "--nocapture".into(),
                "--test-threads=1".into(),
            ])
            .env(WINDOW_DIVISOR, "10")
            .output()
            .unwrap();
        assert!(
            child.status.success() && String::from_utf8_lossy(&child.stdout).contains("1 passed"),
            "the child, under {WINDOW_DIVISOR}=10: {}\n{}\n{}",
            child.status,
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
    }

    /// The child's half of the test above, run only by it (`--ignored`),
    /// with the variable its parent supplied.
    #[tokio::test]
    #[ignore = "a child of an_in_process_mocks_windows_are_the_tests_not_the_environments"]
    async fn an_in_process_mock_under_the_variable_answers_ggg_windows() {
        let base = start_with_clock(Arc::new(SystemClock), 1).await.unwrap();
        let answer = reqwest::Client::new()
            .get(format!("{base}/fetch"))
            .header("user-agent", REGISTERED_USER_AGENT)
            .send()
            .await
            .unwrap();
        assert_eq!(
            answer.headers()["x-rate-limit-account"],
            "5:10:60,30:300:300"
        );
    }

    #[test]
    fn the_window_divisor_defaults_to_one_divides_and_refuses_a_bad_value() {
        use std::ffi::OsStr;
        assert_eq!(window_divisor(None).unwrap(), 1);
        assert_eq!(window_divisor(Some(OsStr::new("10"))).unwrap(), 10);
        for bad in ["0", "-1", "ten", "1.5", ""] {
            let words = window_divisor(Some(OsStr::new(bad)))
                .unwrap_err()
                .to_string();
            assert_eq!(
                words,
                format!(
                    "ACQ_MOCK_WINDOW_DIVISOR={bad} is refused: it takes a whole number of 1 or more, \
                     the divisor of the mock's rate-limit windows (unset, 1)"
                ),
            );
        }
        let stash = policy_template("/stash").unwrap();
        assert_eq!(stash.windows, [(10, 15, 60), (30, 60, 300)]);
        assert_eq!(stash.divided(1).windows, [(10, 15, 60), (30, 60, 300)]);
        let stash = policy_template("/stash").unwrap().divided(10);
        assert_eq!(stash.windows, [(10, 1, 6), (30, 6, 30)]);
        let token = policy_template("/token").unwrap().divided(100);
        assert_eq!(token.windows, [(60, 1, 1)]);
    }

    /// The mock reads realm segments the way the documented API does: pc
    /// by omission, a legal segment before the league or name, and no
    /// route at all for a realm the family does not take.
    #[test]
    fn data_paths_classify_with_realm_before_league_or_name() {
        fn c(path: &str) -> Option<(String, Realm, String)> {
            classify_data_path(path).map(|r| (r.policy_key.to_string(), r.realm, r.parts.join("/")))
        }
        assert_eq!(
            c("/character"),
            Some(("/character".into(), Realm::Pc, String::new()))
        );
        assert_eq!(
            c("/character/poe2"),
            Some(("/character".into(), Realm::Poe2, String::new()))
        );
        assert_eq!(
            c("/character/Exile"),
            Some(("/character/name".into(), Realm::Pc, "Exile".into()))
        );
        assert_eq!(
            c("/character/poe2/Exile"),
            Some(("/character/name".into(), Realm::Poe2, "Exile".into()))
        );
        // `pc` is not a legal segment: it reads as a character's name.
        assert_eq!(
            c("/character/pc"),
            Some(("/character/name".into(), Realm::Pc, "pc".into()))
        );
        assert_eq!(
            c("/stash/Standard"),
            Some(("/stash".into(), Realm::Pc, "Standard".into()))
        );
        assert_eq!(
            c("/stash/xbox/Standard"),
            Some(("/stash".into(), Realm::Xbox, "Standard".into()))
        );
        assert_eq!(
            c("/stash/sony/Standard/t1/s1"),
            Some(("/stash/tab".into(), Realm::Sony, "Standard/t1/s1".into()))
        );
        assert_eq!(c("/stash/poe2/Standard"), None, "stashes are PoE1 only");
        assert_eq!(c("/stash/"), None);
        assert_eq!(
            c("/profile"),
            Some(("/profile".into(), Realm::Pc, String::new()))
        );
    }

    /// GGG's `frameTypeId` words, capitalised as every real body spells
    /// them (N43's nine and N54's two).
    const FRAME_WORDS: &[&str] = &[
        "Normal",
        "Magic",
        "Rare",
        "Unique",
        "Gem",
        "Currency",
        "DivinationCard",
        "Quest",
        "SupporterFoil",
        "CocoonedItem",
        "Viscera",
    ];

    /// What is wrong with a fixture, in words; empty when nothing is. Every
    /// item, socketed ones included, has an id unique across the fixture
    /// (the store refuses an id-less item and rolls back its whole tab), a
    /// frame word from `FRAME_WORDS`, and `explicitMods` and `implicitMods`
    /// lines that are `{description}` objects (S50); each key is a mock
    /// location whose array has that location's count.
    fn fixture_faults(fixture: &serde_json::Value) -> Vec<String> {
        fn walk(
            item: &serde_json::Value,
            at: &str,
            ids: &mut std::collections::HashSet<String>,
            faults: &mut Vec<String>,
        ) {
            match item["id"].as_str() {
                None => faults.push(format!("{at}: an item without an id")),
                Some(id) if !ids.insert(id.to_string()) => {
                    faults.push(format!("{at}: the id {id} is held twice"))
                }
                Some(_) => {}
            }
            match item["frameTypeId"].as_str() {
                Some(word) if FRAME_WORDS.contains(&word) => {}
                other => faults.push(format!("{at}: the frame word {other:?} is none of GGG's")),
            }
            for array in ["explicitMods", "implicitMods"] {
                for line in item[array].as_array().into_iter().flatten() {
                    if line["description"].as_str().is_none() {
                        faults.push(format!(
                            "{at}: a line of {array} that is not an object with a description: {line}"
                        ));
                    }
                }
            }
            for (i, gem) in item["socketedItems"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                walk(gem, &format!("{at} socketed {i}"), ids, faults);
            }
        }
        let mut faults = Vec::new();
        let mut ids = std::collections::HashSet::new();
        let Some(keys) = fixture.as_object() else {
            return vec!["the fixture is not an object".into()];
        };
        for (key, items) in keys {
            let count = match mock_tab(key) {
                Some(tab) => Some(tab.3),
                None if key.ends_with("-equipment") => Some(EQUIPMENT_SLOTS),
                None if key.ends_with("-inv") => Some(INVENTORY_SLOTS),
                None => None,
            };
            let items = items.as_array().map(Vec::as_slice).unwrap_or_default();
            match count {
                None => faults.push(format!("{key}: no mock location has this key")),
                Some(n) if n != items.len() => faults.push(format!(
                    "{key}: holds {} items where the location counts {n}",
                    items.len()
                )),
                Some(_) => {}
            }
            for (i, item) in items.iter().enumerate() {
                walk(item, &format!("{key} {i}"), &mut ids, &mut faults);
            }
        }
        faults
    }

    /// C123 (the mock's real-shaped items): the compiled-in fixture is
    /// real-shaped and fills each location to its count, its real items
    /// are the thirteen the owner's export named, and each of the four
    /// faults a hand edit could bring is refused.
    #[test]
    fn every_fixture_item_is_real_shaped_and_each_location_holds_its_count() {
        let fixture = serde_json::Value::Object(MOCK_ITEMS.clone());
        assert_eq!(fixture_faults(&fixture), Vec::<String>::new());
        let mut keys: Vec<&str> = MOCK_ITEMS.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "StashHoarder-equipment",
                "StashHoarder-inv",
                "cur1",
                "dump",
                "m001",
                "old1"
            ]
        );

        // the real items, by their 64-hex ids' prefixes; the rest are Fake Items
        fn real(item: &serde_json::Value, out: &mut Vec<String>) {
            let id = item["id"].as_str().unwrap_or_default();
            if id.len() == 64 {
                out.push(id[..8].to_string());
            }
            for gem in item["socketedItems"].as_array().into_iter().flatten() {
                real(gem, out);
            }
        }
        let mut prefixes = Vec::new();
        for items in MOCK_ITEMS.values() {
            for item in items.as_array().into_iter().flatten() {
                real(item, &mut prefixes);
            }
        }
        prefixes.sort_unstable();
        assert_eq!(
            prefixes,
            [
                "17472696", "19ae55aa", "21abf694", "23e1a67b", "3c7ca2f1", "3dd01678", "51e6c105",
                "83653ccb", "9ce07db0", "a52a2cd2", "c52162ff", "e7faac8c", "edbee5a2",
            ]
        );
        let armour = &MOCK_ITEMS["dump"][1];
        let sockets: Vec<u64> = armour["socketedItems"]
            .as_array()
            .unwrap()
            .iter()
            .map(|gem| gem["socket"].as_u64().unwrap())
            .collect();
        assert_eq!(sockets, [0, 1, 2, 3, 4, 5], "the gems nest in socket order");

        // each staged fault is refused, in words naming it
        let staged = |edit: &dyn Fn(&mut serde_json::Value), names: &str| {
            let mut broken = fixture.clone();
            edit(&mut broken);
            let faults = fixture_faults(&broken);
            assert!(
                faults.iter().any(|f| f.contains(names)),
                "{names:?} not refused: {faults:?}"
            );
        };
        staged(
            &|f| {
                f["dump"][1]["socketedItems"][2]
                    .as_object_mut()
                    .unwrap()
                    .shift_remove("id");
            },
            "dump 1 socketed 2: an item without an id",
        );
        staged(
            &|f| f["dump"][0]["frameTypeId"] = json!("rare"),
            "the frame word Some(\"rare\") is none of GGG's",
        );
        staged(
            &|f| f["dump"][0]["explicitMods"][1] = json!("+78 to maximum Life"),
            "a line of explicitMods that is not an object",
        );
        staged(
            &|f| {
                let extra = f["m001"][0].clone();
                f["m001"].as_array_mut().unwrap().push(extra);
            },
            "m001: holds 2 items where the location counts 1",
        );
    }

    /// The mock serves the fixture where it holds a location and Fake
    /// Items elsewhere, every inventory item with the real slot word.
    #[test]
    fn the_mock_serves_the_fixture_where_it_holds_a_location() {
        let dump = mock_stash("Standard", "dump", None).unwrap();
        assert_eq!(dump["stash"]["items"][0]["name"], "Empyrean Knot");
        assert_eq!(dump["stash"]["items"].as_array().unwrap().len(), 5);
        let u001 = mock_stash("Standard", "uniq", Some("u001")).unwrap();
        assert_eq!(u001["stash"]["items"][0]["typeLine"], "Fake Item 0");
        let hoarder = mock_character(Realm::Pc, "StashHoarder");
        assert_eq!(hoarder["character"]["equipment"][0]["name"], "Alpha's Howl");
        for name in ["StashHoarder", "MuleQuadTab"] {
            let character = mock_character(Realm::Pc, name);
            for item in character["character"]["inventory"].as_array().unwrap() {
                assert_eq!(item["inventoryId"], "MainInventory", "{name}: {item}");
            }
        }
        let list = mock_stash_list("Standard").unwrap();
        let fold = &list["stashes"].as_array().unwrap()[2];
        assert_eq!(fold["children"][0]["id"], "old1");
        assert_eq!(fold["children"][0]["metadata"]["public"], true);
        assert!(fold["children"][1]["metadata"]["public"].is_null());
    }

    /// Three leagues are listed. Each league but Standard holds Standard's
    /// tree of names and types under ids none of Standard's, every tab
    /// empty and no substash stub on a fetched map or unique tab; a
    /// league the mock does not list has no stash list and no tab.
    #[test]
    fn three_leagues_are_listed_and_each_but_standard_starts_empty() {
        let leagues = mock_league_list();
        let ids: Vec<&str> = leagues["leagues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["Standard", "Hardcore", "Rehearsal"]);
        for l in leagues["leagues"].as_array().unwrap() {
            assert_eq!(l["realm"], "pc");
            assert!(l["category"]["id"].is_string() && l["description"].is_string());
        }

        // every id a listing gives, folder children included, and the type
        fn listed(list: &serde_json::Value) -> Vec<(String, String, String)> {
            let mut out = Vec::new();
            for t in list["stashes"].as_array().unwrap() {
                out.push((
                    t["id"].as_str().unwrap().to_string(),
                    t["name"].as_str().unwrap().to_string(),
                    t["type"].as_str().unwrap().to_string(),
                ));
                for c in t["children"].as_array().into_iter().flatten() {
                    out.push((
                        c["id"].as_str().unwrap().to_string(),
                        c["name"].as_str().unwrap().to_string(),
                        c["type"].as_str().unwrap().to_string(),
                    ));
                }
            }
            out
        }
        let standard = listed(&mock_stash_list("Standard").unwrap());
        let standard_ids: Vec<&String> = standard.iter().map(|t| &t.0).collect();
        for league in ["Hardcore", "Rehearsal"] {
            let tabs = listed(&mock_stash_list(league).unwrap());
            let names = |v: &[(String, String, String)]| {
                v.iter()
                    .map(|t| (t.1.clone(), t.2.clone()))
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                names(&tabs),
                names(&standard),
                "{league}: Standard's tree of names and types"
            );
            for (id, _, kind) in &tabs {
                assert!(
                    !standard_ids.contains(&id),
                    "{league}: {id} is one of Standard's ids"
                );
                if acquisition_store::is_folder_type(kind) {
                    continue;
                }
                let tab = mock_stash(league, id, None)
                    .unwrap_or_else(|| panic!("{league}: {id} is not fetchable"));
                assert_eq!(
                    tab["stash"]["items"],
                    json!([]),
                    "{league}: {id} holds items"
                );
                assert!(
                    tab["stash"]["children"].is_null(),
                    "{league}: {id} lists a substash stub"
                );
            }
            // Standard's ids are not this league's, and no substash is reachable
            assert!(mock_stash(league, "dump", None).is_none());
            assert!(
                mock_stash(
                    league,
                    &format!("{}maps", league_prefix(league).unwrap()),
                    Some("m001")
                )
                .is_none()
            );
        }
        assert!(mock_stash_list("Typo").is_none());
        assert!(mock_stash("Typo", "dump", None).is_none());
        assert!(mock_stash("Standard", "rh-dump", None).is_none());
    }

    #[test]
    fn the_character_list_is_per_realm() {
        let names = |realm| {
            mock_character_list(realm)["characters"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["name"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(Realm::Pc), ["StashHoarder", "MuleQuadTab"]);
        assert_eq!(names(Realm::Poe2), ["SecondExile"]);
        assert!(names(Realm::Xbox).is_empty());
        let poe2 = mock_character(Realm::Poe2, "SecondExile");
        assert_eq!(poe2["character"]["realm"], "poe2");
        assert!(poe2["character"]["skills"].is_array());
        assert!(mock_character(Realm::Pc, "StashHoarder")["character"]["skills"].is_null());
    }
}
