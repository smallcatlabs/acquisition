//! Frontend-side reads of the shared store: no daemon round-trip. The CLI
//! opens the same SQLite file the daemon writes; WAL makes that safe.

use crate::printed::Printed as _;

use acquisition_protocol::realm::Realm;
use acquisition_store::age::ago;
use acquisition_store::{Selector, Store};
use acquisition_verbs::AccountRow;
use acquisition_verbs::events::LocationChanges;
use acquisition_verbs::words::{realm_prefix, tabs_head};
use anyhow::Result;
use serde_json::{Value, json};

use crate::run::Ctx;

/// After `auth status`: the other accounts the index knows, those no
/// live session's id names (C210: of two accounts under one name with
/// one logged in, the other is listed).
pub fn print_other_accounts(cx: &Ctx, live: Vec<String>) -> Result<()> {
    let accounts = cx.frontend.accounts()?;
    let others: Vec<&AccountRow> = accounts
        .accounts
        .iter()
        .filter(|e| !e.uuid.as_ref().is_some_and(|id| live.contains(id)))
        .collect();
    if others.is_empty() {
        return Ok(());
    }
    println!(
        "other accounts: {}",
        others
            .iter()
            .map(|e| format!(
                "{}{}",
                e.username,
                if e.persisted { "" } else { " (not persisted)" }
            ))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

/// `auth status` with no daemon to ask: sessions live in a daemon, so
/// none is live, and what the index on disk says of each account is what
/// a daemon would start from — an account in the keyring is restored by
/// the next job command, one that is not needs `acq auth` again. An
/// observation: nothing is spawned (C10), and the answer is a state,
/// never an error.
pub fn auth_status_absent(cx: &Ctx, json: bool) -> Result<()> {
    let accounts = cx.frontend.accounts()?;
    if json {
        let rows: Vec<Value> = accounts
            .accounts
            .iter()
            .map(|e| {
                json!({ "username": e.username, "persisted": e.persisted,
                             "last_login": e.last_login, "uuid": e.uuid })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "running": false, "accounts": rows }))?
        );
        return Ok(());
    }
    println!("daemon is not running, so no session is live (it spawns on demand for job commands)");
    if accounts.accounts.is_empty() {
        println!(
            "no accounts known for {} — run `acq auth`",
            accounts.provider
        );
    }
    for e in &accounts.accounts {
        println!(
            "{}: {}",
            e.username,
            if e.persisted {
                "in the keyring — a job command restores the session"
            } else {
                "not persisted — `acq auth` logs in again"
            }
        );
    }
    Ok(())
}

/// Every account the index knows, with its store file (C12): the JSON is
/// the layer's document, the MCP's `accounts` (C149: it was the inner
/// array), ten accounts beside the count of all, every one under
/// `--expand` (C53); the text reads it.
pub fn accounts(cx: &Ctx, expand: bool, json: bool) -> Result<()> {
    let accounts = cx.frontend.accounts()?.bounded(expand);
    if json {
        println!("{}", serde_json::to_string_pretty(&accounts)?);
        return Ok(());
    }
    if accounts.accounts.is_empty() {
        println!(
            "no accounts known for {} (run `acq auth`)",
            accounts.provider
        );
        return Ok(());
    }
    let now = acquisition_store::now();
    for e in &accounts.accounts {
        let size = std::fs::metadata(&e.store).map(|m| m.len()).unwrap_or(0);
        println!(
            "{:<24} last sign-in or token refresh {:<10} {:<14} store {:.1} MB{}",
            e.username,
            ago(now, Some(e.last_login)),
            if e.persisted {
                "in keyring"
            } else {
                "not persisted"
            },
            size as f64 / 1e6,
            e.uuid
                .as_deref()
                .map(|u| format!("  uuid {u}"))
                .unwrap_or_default()
        );
    }
    if accounts.left_out > 0 {
        println!(
            "{} of {} accounts listed: `acq accounts --expand` lists every one",
            accounts.accounts.len(),
            accounts.total
        );
    }
    Ok(())
}

/// No tabs on record for a league, and the two jobs that would list
/// them, each as `account` in the realm and league asked, so each runs
/// as printed.
pub(crate) fn no_tabs_text(realm: Realm, league: &str, store: &Store, account: &str) -> String {
    let scope = [
        crate::terminal::option_words("--account", account),
        crate::terminal::option_words("--realm", realm.as_str()),
        crate::terminal::option_words("--league", league),
    ]
    .concat();
    let job = |verb: &[&str]| {
        let words: Vec<String> = verb.iter().map(|w| w.to_string()).collect();
        crate::terminal::printed_line(&[words, scope.clone()].concat())
    };
    format!(
        "no tabs known for {}{league} in {} (run `{}` or `{}`)",
        realm_prefix(realm),
        store.path().display(),
        job(&["acq", "stashes"]),
        job(&["acq", "refresh", "--all"])
    )
}

/// The command that lists one league's characters, as `account`, in the
/// quoting every printed command takes (C156).
fn characters_line(account: &str, realm: Realm, league: &str) -> String {
    crate::terminal::printed_line(
        &[
            ["acq", "store", "characters"].map(String::from).to_vec(),
            crate::terminal::option_words("--account", account),
            crate::terminal::option_words("--realm", realm.as_str()),
            crate::terminal::option_words("--league", league),
        ]
        .concat(),
    )
}

/// Cut a label to `max` characters with a marker, never silently.
pub(crate) fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max - 1).collect();
        out.push('…');
        out
    }
}

/// C53: readable stash fields lead; the exact policy handle is the final
/// column, matching the character table and never clipped.
fn render_tabs_table(tabs: &[acquisition_store::TabRow], now: i64) -> String {
    let names: Vec<String> = tabs
        .iter()
        .map(|t| {
            let name = if t.name.is_empty() {
                "(unnamed)"
            } else {
                t.name.as_str()
            };
            let indent = if t.parent.is_some() { "  " } else { "" };
            clip(&format!("{indent}{name}"), 40)
        })
        .collect();
    let name_w = names
        .iter()
        .map(|n| n.chars().count())
        .max()
        .unwrap_or(4)
        .max(4);
    let type_w = tabs
        .iter()
        .map(|t| t.r#type.chars().count())
        .max()
        .unwrap_or(4)
        .max(4);
    let mut out = format!(
        "{:<name_w$} {:<type_w$} {:>6}  {:<12} {:<12} id\n",
        "name", "type", "items", "fetched", "parent"
    );
    for (t, name) in tabs.iter().zip(&names) {
        out.push_str(&format!(
            "{:<name_w$} {:<type_w$} {:>6}  {:<12} {:<12} {}\n",
            name,
            t.r#type,
            acquisition_search::words::facts::items_cell(t.fetched_at, t.item_count),
            ago(now, t.fetched_at),
            t.parent.as_deref().unwrap_or(""),
            t.id,
        ));
    }
    out
}

/// `acq tabs`: the league's tabs counted first and then listed — the ten
/// with the most items, `--limit` more or fewer, `--expand` every one,
/// whole where they fit (C53). The document is the search crate's, one maker for this
/// text, `--json` and the MCP's `tabs` (C115).
pub fn tabs(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    select: &acquisition_search::tabs::Selection,
    limit: Option<usize>,
    expand: bool,
    json: bool,
) -> Result<()> {
    let account = cx.account()?;
    // what each printed command names the account by (#479)
    let selector = account.selector().clone();
    let (realm, league) = account.place(realm, league, &acquisition_verbs::Asks::Tabs)?;
    let league = league.as_str();
    let store = account.facts()?;
    let now = acquisition_store::now();
    let (listed, holdings) = acquisition_search::tabs::Tabs::read(
        &store,
        realm.as_str(),
        league,
        select,
        limit,
        expand,
        now,
    )?;
    // what the store holds beyond this league, beside it, read in the
    // document's snapshot: `tabs` lists one league, and the line names
    // the others to ask for
    let held = acquisition_verbs::Held::of(
        listed,
        holdings,
        &acquisition_verbs::leagues::PolicyRead::of_account(&account),
        realm,
        league,
        expand,
    );
    if json {
        println!("{}", serde_json::to_string_pretty(&held)?);
        return Ok(());
    }
    let leagues = crate::leagues_cmd::held_line(&held.leagues_held);
    let listed = held.answer;
    if listed.counts.tabs == 0 {
        println!("{}", no_tabs_text(realm, league, &store, &selector));
        print!(
            "{}",
            acquisition_search::words::facts::tabs_facts_line(&listed.counts, now)
        );
        print!("{leagues}");
        return Ok(());
    }
    // The answer first (C53), so it is never under a screen of rows.
    let characters = characters_line(&selector, realm, league);
    println!(
        "{}",
        tabs_head(&listed.counts, realm, league, Some(&characters))
    );
    print!(
        "{}",
        acquisition_search::words::facts::tabs_facts_line(&listed.counts, now)
    );
    print!("{leagues}");
    // a selection is the answer under the league's counts: its rows,
    // whole or the ten, and the command that lists the rest (else a
    // reader asks which never-fetched tabs of a type to refresh)
    if let (Some(selected), Some(selection)) = (listed.selected, &listed.selection) {
        println!("{selected} {}", selection.words());
        if !listed.rows.is_empty() {
            print!("{}", render_tabs_table(&listed.rows, now));
        }
        print!("{}", remove_only_said(&listed.rows));
        if listed.left_out > 0 {
            let (expand, _) = tabs_next(&selector, realm, league);
            let mut expand = expand;
            if let Some(kind) = &selection.kind {
                expand.push_str(&format!(" --type {kind}"));
            }
            if selection.never_fetched {
                expand.push_str(" --never-fetched");
            }
            println!(
                "{} of {selected} shown: `{expand}` lists all",
                listed.rows.len()
            );
        }
        return Ok(());
    }
    if listed.left_out == 0 {
        print!("{}", render_tabs_table(&listed.rows, now));
        print!("{}", remove_only_said(&listed.rows));
        return Ok(());
    }
    let width = listed
        .counts
        .by_type
        .iter()
        .map(|t| t.kind.len())
        .max()
        .unwrap_or(4)
        .max(4);
    println!(
        "{:<width$}  {:>5}  {:>7}  {:>6}",
        "type", "tabs", "fetched", "items"
    );
    for t in &listed.counts.by_type {
        println!(
            "{:<width$}  {:>5}  {:>7}  {:>6}",
            t.kind, t.tabs, t.fetched, t.items
        );
    }
    // none listed (`--limit 0`): the counts stand alone, no header over
    // an empty table
    if !listed.rows.is_empty() {
        println!("the {} with the most items:", listed.rows.len());
        print!("{}", render_tabs_table(&listed.rows, now));
    }
    print!("{}", remove_only_said(&listed.rows));
    let (expand, count) = tabs_next(&selector, realm, league);
    println!(
        "next: `{expand}` lists all {}; `{count}` counts what a query matches by tab",
        listed.counts.tabs
    );
    Ok(())
}

/// What GGG's ` (Remove-only)` mark on a name is, said once under the
/// rows where a listed tab carries it (C117; unsaid, a reader never
/// finds out what it means).
fn remove_only_said(rows: &[acquisition_store::TabRow]) -> &'static str {
    if rows
        .iter()
        .any(|t| t.name.trim_end().ends_with("(Remove-only)"))
    {
        "a name ending (Remove-only) is GGG's mark on a tab whose items can only be taken out; a search asks it as tab.remove_only\n"
    } else {
        ""
    }
}

/// The large league's next commands, as `account`, over the league and
/// realm just shown: `tabs` as the refusal's way to the tabs spells it
/// (the account, realm and league named) with `--expand`, and the search,
/// whose scope is the account and a realm, takes the league as a term —
/// printed as every route is, so each runs as printed with a second
/// account known.
fn tabs_next(account: &Selector, realm: Realm, league: &str) -> (String, String) {
    use acquisition_search::answer::{Counts, QueryInput, Request, Scope, Shape};
    use acquisition_search::tree::{Node, Op, Value as Term};
    let mut words = crate::terminal::way_words(&acquisition_verbs::refusal::Way::Tabs {
        account: account.clone(),
        realm,
        league: league.to_string(),
    });
    words.push("--expand".to_string());
    let expand = crate::terminal::printed_line(&words);
    let term = Node::Test {
        field: "league".into(),
        op: Op::Eq,
        value: Term::Text(league.into()),
    };
    let count = Request {
        scope: Scope {
            account: Some(account.to_string()),
            realm: Some(acquisition_search::corpus::Realm::One(
                realm.as_str().into(),
            )),
            ..Scope::default()
        },
        query: QueryInput {
            text: Some(acquisition_search::print::print(&term)),
            tree: None,
            trade: None,
        },
        view: Shape::Counts(Counts {
            keys: vec!["tab".into()],
            sum: None,
            limit: None,
        })
        .into(),
        ..Request::default()
    }
    .command();
    (expand, count)
}

/// `acq store characters`: the characters on record, from the shared
/// store (no daemon, no network) — the CLI's twin of the MCP `characters`
/// tool, one document for both (C149): the counts over every character
/// the selection holds, then ten of them, `--limit` more or fewer,
/// `--expand` every one (C53). The readable columns first; the full id
/// last (policy ids match exactly, C55, so it is never cut).
pub fn characters(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    limit: Option<usize>,
    expand: bool,
    json: bool,
) -> Result<()> {
    let account = cx.account()?;
    let store = account.facts()?;
    let now = acquisition_store::now();
    let listed = acquisition_verbs::Characters::of(
        realm.map(Realm::as_str),
        league,
        store.characters(realm.map(Realm::as_str), league)?,
        limit,
        expand,
        now,
    );
    if json {
        println!("{}", serde_json::to_string_pretty(&listed)?);
        return Ok(());
    }
    if listed.counts.characters == 0 {
        println!(
            "{}",
            no_characters_text(realm, league, &store, account.selector())?
        );
        return Ok(());
    }
    print!("{}", characters_text(&listed, account.selector(), now));
    Ok(())
}

/// The line for a selection that holds no character: the league or realm
/// asked about, as a line about a league names it, or the file when the
/// whole store holds none. Where a league holds none and its realm holds
/// some, it says how many are known and in which leagues, so a listing that
/// ran is not read as one that never did. Its cause is the characters
/// page's sentence too ([`no_characters_cause`]); the command in
/// parentheses is the terminal's alone, the fetch as `account` in the
/// realm asked, so it runs as printed (C156).
pub(crate) fn no_characters_text(
    realm: Option<Realm>,
    league: Option<&str>,
    store: &Store,
    account: &str,
) -> Result<String> {
    let (cause, elsewhere) = no_characters(realm, league, store)?;
    let fetch = crate::terminal::printed_line(
        &[
            vec!["acq".to_string(), "characters".into()],
            crate::terminal::option_words("--account", account),
            realm
                .map(|realm| crate::terminal::option_words("--realm", realm.as_str()))
                .unwrap_or_default(),
        ]
        .concat(),
    );
    Ok(format!(
        "{cause} ({})",
        match elsewhere {
            false => format!("run `{fetch}` or cover them in the sync policy"),
            true => format!("run `{fetch}` again for one made since"),
        }
    ))
}

/// [`no_characters_text`]'s cause alone, no command: what the web UI's
/// characters page says where the league holds none, beside its listing
/// button.
pub(crate) fn no_characters_cause(
    realm: Option<Realm>,
    league: Option<&str>,
    store: &Store,
) -> Result<String> {
    Ok(no_characters(realm, league, store)?.0)
}

/// The cause of an empty selection of characters, and whether its realm
/// holds some elsewhere.
fn no_characters(
    realm: Option<Realm>,
    league: Option<&str>,
    store: &Store,
) -> Result<(String, bool)> {
    let place = match (realm, league) {
        (None, None) => store.path().display().to_string(),
        (realm, Some(league)) => {
            format!("{}{league}", realm.map(realm_prefix).unwrap_or_default())
        }
        (Some(realm), None) => format!("realm {realm}"),
    };
    let elsewhere = match league {
        Some(_) => store.characters(realm.map(Realm::as_str), None)?,
        None => Vec::new(),
    };
    if elsewhere.is_empty() {
        return Ok((format!("no characters known in {place}"), false));
    }
    // each league they are in, in the order first met, with its count
    let mut leagues: Vec<(String, usize)> = Vec::new();
    for c in &elsewhere {
        let prefix = match realm {
            Some(_) => String::new(),
            None => Realm::parse(&c.realm).map(realm_prefix).unwrap_or_default(),
        };
        let name = format!("{prefix}{}", c.league.as_deref().unwrap_or("no league"));
        match leagues.iter_mut().find(|(l, _)| *l == name) {
            Some((_, n)) => *n += 1,
            None => leagues.push((name, 1)),
        }
    }
    let in_them = match leagues.as_slice() {
        [(league, _)] => league.clone(),
        many => many
            .iter()
            .map(|(league, n)| format!("{league} ({n})"))
            .collect::<Vec<_>>()
            .join(", "),
    };
    let known = match elsewhere.len() {
        1 => "the 1 known is".to_string(),
        n => format!("the {n} known are"),
    };
    Ok((
        format!("no characters in {place}: {known} in {in_them}"),
        true,
    ))
}

/// `store characters`' text, a function of its document (C53, C149): the
/// rows listed, the footer's counts read from the document, and where
/// some are left out the command that lists every one, carrying the
/// account and the selection it ran over so it runs as printed.
pub(crate) fn characters_text(
    listed: &acquisition_verbs::Characters,
    account: &str,
    now: i64,
) -> String {
    let rows = &listed.rows;
    let name_w = rows
        .iter()
        .map(|c| c.name.chars().count())
        .max()
        .unwrap_or(4)
        .clamp(4, 32);
    let league_w = rows
        .iter()
        .map(|c| c.league.as_deref().unwrap_or("-").chars().count())
        .max()
        .unwrap_or(6)
        .max(6);
    // The answer first (C53), as `tabs` has it: the counts over every
    // character, then the rows
    let mut out = acquisition_search::words::facts::characters_counts_line(&listed.counts);
    if !rows.is_empty() {
        out.push_str(&format!(
            "{:<name_w$} {:<5} {:<league_w$} {:>5} {:>6}  {:<9} {:<9} id\n",
            "name", "realm", "league", "level", "items", "fetched", "listed"
        ));
    }
    for c in rows {
        out.push_str(&format!(
            "{:<name_w$} {:<5} {:<league_w$} {:>5} {:>6}  {:<9} {:<9} {}\n",
            clip(&c.name, 32),
            c.realm,
            c.league.as_deref().unwrap_or("-"),
            c.level.map(|l| l.to_string()).unwrap_or_default(),
            acquisition_search::words::facts::items_cell(c.fetched_at, c.item_count),
            ago(now, c.fetched_at),
            ago(now, c.listed_at),
            c.id,
        ));
    }
    if listed.left_out > 0 {
        let mut every = format!(
            "acq store characters {}",
            crate::price_cmd::write_flags(account)
        );
        if let Some(realm) = &listed.realm {
            every.push_str(&format!(" --realm {realm}"));
        }
        if let Some(league) = &listed.league {
            every.push_str(&format!(
                " {}",
                crate::terminal::printed_line(&crate::terminal::option_words("--league", league))
            ));
        }
        out.push_str(&format!(
            "{} of {} listed: `{every} --expand` lists every one\n",
            rows.len(),
            listed.counts.characters
        ));
    }
    out
}

pub fn status(cx: &Ctx, json: bool) -> Result<()> {
    let account = cx.account()?;
    let store = account.facts()?;
    let st = store.status()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&st)?);
    } else {
        print!("{}", status_text(&st, Some(account.selector())));
    }
    Ok(())
}

/// What a granted-skill count counts: entries, not skills (one skill
/// shown twice counts two, which the word "skills" would misname).
const SKILL_ENTRIES: &str = "GGG shows a granted skill once in each place it appears, the item's sockets and the character's skills, so one skill can be two entries";

fn counted(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `store status`'s text. Each count beyond the first line says what it
/// counted, where it came from and what the reader can do next (C146, a
/// count says what it counts): a bare `withheld`, `unlifted` or `granted`
/// names a mechanism a reader cannot resolve. Each command it prints
/// names `account` where the text is one account's answer (#479: an
/// account in hand is named, so the line runs as printed); `diagnose`,
/// whose rows are pasted into an issue and never run, names none.
pub(crate) fn status_text(st: &acquisition_store::Status, account: Option<&str>) -> String {
    let flags = account
        .map(|account| format!(" {}", crate::price_cmd::write_flags(account)))
        .unwrap_or_default();
    let mut out = format!("{}  ({:.1} MB)\n", st.path, st.bytes as f64 / 1e6);
    // the counts say what they count: `leagues 0` beside tabs in seven
    // leagues, and 3,444 tabs beside `tabs`'s 3,347 in one, read as a
    // contradiction
    // the kept count names its set, a union across every fetch, beside
    // the latest list's count and age (C146)
    let latest = &st.league_list_latest;
    out.push_str(&format!(
        "responses {}  league ids seen across every league fetch: {} ({})  characters {}  tabs {} (every realm and league)  items {} (+{} removed)  events {}\n",
        st.responses,
        st.leagues,
        match latest.count {
            None => format!("never fetched: `acq leagues{flags}`"),
            Some(n) => format!(
                "the latest fetch: {}, {}",
                counted(n as i64, "league", "leagues"),
                latest.fetched_at_age
            ),
        },
        st.characters,
        st.tabs,
        st.items,
        st.items_removed,
        st.events
    ));
    out.push_str(&status_facts_line(&st.facts));
    if st.withheld_responses > 0 {
        out.push_str(&format!(
            "withheld: {} of tabs or characters the latest list no longer named, carrying {}: kept as evidence, in no search or count; nothing to do unless a list names the place again\n",
            counted(st.withheld_responses, "fetch", "fetches"),
            counted(st.withheld_items, "item", "items"),
        ));
    }
    if st.unlifted_items > 0 {
        // The drift tripwire: an item array the store does not lift.
        out.push_str(&format!(
            "drift: {} in characters' data under a key this build does not read as items, so no search counts them: GGG added a kind of item list, which a newer acq reads (kept as `_unlifted` in the stored responses)\n",
            counted(st.unlifted_items, "item-shaped object", "item-shaped objects"),
        ));
    }
    if st.next_fetch_items > 0 {
        // Stored as unread before this build lifted their key:
        // not drift, and the way on is the character's fetch, not a
        // newer acq.
        out.push_str(&format!(
            "next fetch: {} in characters' data, stored before this build read their kind of item list, so no search counts them yet: each becomes an item at its character's next fetch (`{}`, the ids as `acq store characters{flags}` lists them)\n",
            counted(st.next_fetch_items, "item-shaped object", "item-shaped objects"),
            next_fetch(&flags),
        ));
    }
    if st.granted_skills > 0 {
        out.push_str(&format!(
            "granted: {} that PoE2 characters' items grant ({SKILL_ENTRIES}), kept with their characters and not counted as items (they have no id of their own); nothing to do\n",
            counted(st.granted_skills, "skill entry", "skill entries"),
        ));
    }
    if st.refused_bodies > 0 {
        out.push_str(&format!(
            "refused: {} the store would not ingest, kept verbatim as evidence{} (`acq store refused{flags}`)\n",
            counted(st.refused_bodies, "body", "bodies"),
            st.refused_latest_at_age
                .as_deref()
                .map(|age| format!(", the newest {age}"))
                .unwrap_or_default(),
        ));
    }
    out
}

/// The way on for the counts stored before this build read their kind
/// of item list: the command with its argument shown, the ids
/// the sentence says where to find. Its test parses it with an id in
/// place of `<ids>`, so the printed step runs once filled in; `flags`
/// the account's, each with its leading space, or none.
fn next_fetch(flags: &str) -> String {
    format!("acq refresh{flags} --characters <ids>")
}

/// `store status`'s facts line: every realm and league's
/// locations, how many were fetched and their extremes, and when the
/// oldest of the location lists was seen, in the words the other facts
/// lines print ([`acquisition_search::words::facts::fetched_words`]) and a search's scope
/// line says the lists in.
fn status_facts_line(facts: &acquisition_store::coverage::Coverage) -> String {
    let places = facts.fetched + facts.never_fetched;
    let lists = match &facts.span.list_seen_age {
        Some(age) if facts.span.list_seen.is_some() => {
            format!("location lists seen, the oldest {age}")
        }
        _ => "no location list seen".to_string(),
    };
    if places == 0 {
        return format!("facts: no locations; {lists}\n");
    }
    format!(
        "facts: {}, {}; {lists}\n",
        acquisition_search::words::plural(places, "location", "locations"),
        acquisition_search::words::facts::fetched_words(
            facts.fetched,
            &facts.span,
            acquisition_store::now()
        )
    )
}

/// Bodies the store refused as malformed: the list, or one body in full.
pub fn refused(cx: &Ctx, id: Option<i64>, limit: Option<usize>, json: bool) -> Result<()> {
    let account = cx.account()?;
    let store = account.facts()?;
    if let Some(id) = id {
        let now = acquisition_store::now();
        let row = acquisition_verbs::RefusedBodies::one(&store, id, now, account.selector())?;
        if json {
            println!("{}", serde_json::to_string_pretty(&row)?);
        } else {
            println!(
                "refused {}  {} {}  fetched {}  status {}",
                row.id,
                row.endpoint,
                row.params,
                ago(now, Some(row.fetched_at)),
                row.status
            );
            println!("reason: {}", row.reason);
            println!("{}", serde_json::to_string_pretty(&row.body)?);
        }
        return Ok(());
    }
    // one document (C149): the rows under `rows`, `returned`, `limit` and
    // `total` beside them
    let now = acquisition_store::now();
    let listed = acquisition_verbs::RefusedBodies::read(&store, limit, now)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&listed)?);
        return Ok(());
    }
    let rows = listed.rows;
    for r in &rows {
        println!(
            "{:>5}  {:<10} {:<40} {:<9}  {}",
            r.id,
            r.endpoint,
            clip(&r.params.to_string(), 40),
            ago(now, Some(r.fetched_at)),
            r.reason
        );
    }
    // C146: the rows shown of the whole on record, and where they are
    // part of it the command that lists them all, carrying the account
    // read (C156: a printed command runs as printed)
    let bodies = |n: usize| acquisition_search::words::plural(n, "refused body", "refused bodies");
    let counted = if listed.returned < listed.total {
        format!(
            "{} shown of {} on record; `acq store refused {} --limit {}` lists them all",
            bodies(listed.returned),
            listed.total,
            crate::price_cmd::write_flags(account.selector()),
            listed.total
        )
    } else {
        format!("{} on record", bodies(listed.total))
    };
    println!(
        "{counted}{}",
        if rows.is_empty() {
            String::new()
        } else {
            format!(
                " — `acq store refused {} <id>` prints one in full",
                crate::price_cmd::write_flags(account.selector())
            )
        }
    );
    Ok(())
}

/// One location's counts as text: nonzero kinds only.
fn counts(changes: &LocationChanges) -> String {
    let mut parts = Vec::new();
    if changes.added > 0 {
        parts.push(format!("+{} added", changes.added));
    }
    if changes.changed > 0 {
        parts.push(format!("~{} changed", changes.changed));
    }
    if changes.moved_in > 0 {
        parts.push(format!(">{} moved in", changes.moved_in));
    }
    if changes.moved_out > 0 {
        parts.push(format!("<{} moved out", changes.moved_out));
    }
    if changes.removed > 0 {
        parts.push(format!("-{} removed", changes.removed));
    }
    parts.join(", ")
}

/// `acq store events`: the text default is one line per location with
/// counts; the JSON default is the event list (what the driver reads).
/// `--expand` alone selects the event list in either mode, `--summary` the
/// locations, and `--summary --expand` every location (the legibility
/// ruling's one stated divergence). Each form is one document of the verbs
/// crate's (C149), ten by default (C53): the events' `limit`, the
/// locations' `expand`.
pub fn events(
    cx: &Ctx,
    since_hours: f64,
    limit: Option<usize>,
    expand: bool,
    summary: bool,
    json: bool,
) -> Result<()> {
    use acquisition_verbs::events::{EventSummary, Events};
    let account = cx.account()?;
    let store = account.facts()?;
    let now = acquisition_store::now();
    let ev = Events::read(&store, now, since_hours, limit)?;
    let summarize = summary || (!expand && !json);
    if summarize {
        let listed = EventSummary::read(&store, &ev, summary && expand, now)?;
        if json {
            println!("{}", serde_json::to_string_pretty(&listed)?);
            return Ok(());
        }
        print!("{}", event_summary_text(&listed, account.selector(), now));
        return Ok(());
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&ev)?);
        return Ok(());
    }
    for e in &ev.rows {
        let label = match (&e.name, &e.type_line) {
            (Some(n), Some(t)) if !n.is_empty() => format!("{n} {t}"),
            (_, Some(t)) => t.clone(),
            _ => "?".into(),
        };
        let loc = match e.kind.as_str() {
            "moved" => format!(
                "{} -> {}",
                e.from_location.as_deref().unwrap_or("?"),
                e.to_location.as_deref().unwrap_or("?")
            ),
            "removed" => format!("from {}", e.from_location.as_deref().unwrap_or("?")),
            _ => format!("at {}", e.to_location.as_deref().unwrap_or("?")),
        };
        println!(
            "{:<9} {:<8} {:<40} {loc}",
            ago(now, Some(e.at)),
            e.kind,
            clip(&label, 40)
        );
    }
    println!(
        "{} event(s){}",
        ev.returned,
        if ev.limit_reached {
            format!(" (limit reached: {MAY_HOLD_MORE})")
        } else {
            String::new()
        }
    );
    Ok(())
}

/// C146: what a limit met says of the window — not proof of more, and
/// what reads more.
const MAY_HOLD_MORE: &str = "the window may hold more; a larger `--limit` reads more events";

/// The window's hours as the text says them: whole, or to a tenth.
fn hours_words(hours: f64) -> String {
    if hours == hours.trunc() {
        format!("{}", hours as i64)
    } else {
        format!("{hours:.1}")
    }
}

/// The summary's text, a function of its document (C53, C149): the line
/// of counts read from it, the locations listed, and where some are left
/// out the command that lists every one, carrying the account and the
/// window it ran over so it runs as printed.
pub(crate) fn event_summary_text(
    listed: &acquisition_verbs::events::EventSummary,
    account: &str,
    now: i64,
) -> String {
    let hours = hours_words(listed.hours);
    // C146: the counts are the returned events'; where the limit was met
    // they are the window's newest, and the window may hold more
    if listed.events == 0 {
        return if listed.limit_reached {
            format!("the newest 0 events in the last {hours} h ({MAY_HOLD_MORE})\n")
        } else {
            // which none, and the way to read further (C146)
            match &listed.newest_on_record {
                Some(acquisition_verbs::events::NewestOnRecord {
                    at: Some(_),
                    at_age,
                }) => format!(
                    "0 events in the last {hours} h; the newest on record {at_age} (`--hours N` widens the window)\n"
                ),
                _ => format!("0 events in the last {hours} h; none on record\n"),
            }
        };
    }
    let total = LocationChanges {
        added: listed.by_kind.added,
        changed: listed.by_kind.changed,
        moved_in: listed.by_kind.moved,
        removed: listed.by_kind.removed,
        ..Default::default()
    };
    let summed = counts(&total).replace(" moved in", " moved");
    let mut out = format!(
        "{}{} event{} at {} location{} in the last {hours} h{}: {summed}\n",
        if listed.limit_reached {
            "the newest "
        } else {
            ""
        },
        listed.events,
        if listed.events == 1 { "" } else { "s" },
        listed.locations,
        if listed.locations == 1 { "" } else { "s" },
        if listed.limit_reached {
            format!(" ({MAY_HOLD_MORE})")
        } else {
            String::new()
        }
    );
    let rows = &listed.rows;
    let loc_w = rows
        .iter()
        .map(|r| r.location.chars().count())
        .max()
        .unwrap_or(0);
    let name_w = rows
        .iter()
        .map(|r| {
            r.name
                .as_deref()
                .map_or(0, |n| n.chars().count().max(7) + 2)
        })
        .max()
        .unwrap_or(0);
    for r in rows {
        let name = match r.name.as_deref() {
            Some("") => "(unnamed)".to_string(),
            Some(n) => format!("{n:?}"),
            None => String::new(),
        };
        out.push_str(&format!(
            "  {:<loc_w$}  {:<name_w$}  {:<28}  {}\n",
            r.location,
            name,
            counts(r),
            ago(now, Some(r.last))
        ));
    }
    // a printed command carries the request's values exactly, never
    // their display rounding (`--hours 0.04` printed as `--hours 0.0`
    // reads an empty window): the hours as the
    // request held them, shortest round-trip
    let every = format!(
        "`acq store events {} --hours {} --limit {} --summary --expand`",
        crate::price_cmd::write_flags(account),
        listed.hours,
        listed.limit
    );
    // the command is said once: with the count of the locations left
    // out where there are some, else as the footer
    if listed.left_out > 0 {
        out.push_str(&format!(
            "{} of {} locations listed: {every} lists every one\n",
            rows.len(),
            listed.locations,
        ));
    } else {
        out.push_str(&format!(
            "({every} lists every location the returned events touched)\n"
        ));
    }
    out
}

pub fn rebuild(cx: &Ctx, json: bool) -> Result<()> {
    let n = acquisition_verbs::facts_door::rebuild(&cx.account()?)?;
    if json {
        println!("{}", json!({ "reextracted": n }));
    } else {
        println!("re-extracted columns for {n} items");
    }
    Ok(())
}

/// `acq leagues` in text: the list GGG returned, one league a line with
/// its realm, its category and when it started, ready to copy a name
/// from; `--json` prints the job's answer as it came. A payload of
/// another shape prints whole.
pub fn leagues_text(payload: &Value) -> String {
    leagues_text_at(payload, acquisition_store::now())
}

fn leagues_text_at(payload: &Value, now: i64) -> String {
    // the job's payload carries GGG's body under `body`
    let body = payload.get("body").unwrap_or(payload);
    let Some(leagues) = body.get("leagues").and_then(Value::as_array) else {
        return format!(
            "{}\n",
            serde_json::to_string_pretty(payload).unwrap_or_default()
        );
    };
    let field = |l: &Value, path: &[&str]| -> String {
        let mut v = l;
        for key in path {
            v = &v[*key];
        }
        v.as_str().unwrap_or("-").to_string()
    };
    // when each started, in the one vocabulary of ages (without it
    // nothing marks the new league)
    let started = |l: &Value| match l["startAt"]
        .as_str()
        .and_then(acquisition_store::age::parse_utc)
    {
        Some(at) => acquisition_store::age::ago(now, Some(at)),
        None => "-".into(),
    };
    let rows: Vec<[String; 4]> = leagues
        .iter()
        .map(|l| {
            [
                field(l, &["id"]),
                field(l, &["realm"]),
                field(l, &["category", "id"]),
                started(l),
            ]
        })
        .collect();
    let w = rows
        .iter()
        .map(|r| r[0].chars().count())
        .chain([6])
        .max()
        .unwrap_or(6);
    let c = rows
        .iter()
        .map(|r| r[2].chars().count())
        .chain([8])
        .max()
        .unwrap_or(8);
    let mut out = format!(
        "{} {}\n{:<w$}  realm  {:<c$}  started\n",
        rows.len(),
        if rows.len() == 1 { "league" } else { "leagues" },
        "league",
        "category"
    );
    for [id, realm, category, started] in &rows {
        out.push_str(&format!(
            "{id:<w$}  {realm:<5}  {category:<c$}  {started}\n"
        ));
    }
    out
}

// ---- backup and restore -------------------------------------------------------

/// `store backup`: the account backed up into `dir` (C201, C35), the
/// document under `--json`, its words otherwise.
pub fn backup(cx: &Ctx, dir: &std::path::Path, json: bool) -> Result<()> {
    let account = cx.account()?;
    let made = acquisition_verbs::backup::backup(&account, dir, acquisition_store::now())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&made)?);
    } else {
        print!("{}", backup_text(&made, account.selector()));
    }
    Ok(())
}

/// `store restore`: what the backup at `dir` put back and what it left
/// standing, the document under `--json`, its words otherwise.
pub fn restore(cx: &Ctx, dir: &std::path::Path, json: bool) -> Result<()> {
    let account = cx.account()?;
    let restored = acquisition_verbs::backup::restore(&account, dir, acquisition_store::now())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&restored)?);
    } else {
        print!("{}", restored_text(&restored, account.selector()));
    }
    Ok(())
}

/// One file of a backup in words, with what it holds, counted (C146).
fn held_words(manifest: &acquisition_verbs::backup::Manifest, held: Held) -> String {
    use acquisition_search::words::plural;
    match held {
        Held::Facts => match &manifest.facts {
            Some(f) => format!(
                "its facts ({} on record, {} since removed, {})",
                plural(f.items as usize, "item", "items"),
                f.removed_items,
                plural(f.events as usize, "item event", "item events")
            ),
            None => "its facts".to_string(),
        },
        Held::Intent => match &manifest.intent {
            Some(i) => format!(
                "its intent ({}{}, {} in all{})",
                plural(i.prices, "price", "prices"),
                if i.policy {
                    " and its sync policy"
                } else {
                    ", no sync policy"
                },
                plural(i.rows, "row", "rows"),
                unreadable_words(i.unreadable)
            ),
            None => "its intent".to_string(),
        },
        Held::Saved => match &manifest.saved {
            Some(s) => format!(
                "the world's saved searches ({}{})",
                s.saved_searches,
                unreadable_words(s.unreadable)
            ),
            None => "the world's saved searches".to_string(),
        },
    }
}

use acquisition_verbs::backup::Held;

/// What a count holds that this build cannot read, said apart (C146,
/// C151): nothing where none is.
fn unreadable_words(n: usize) -> String {
    match n {
        0 => String::new(),
        n => format!(", {n} of them unreadable by this build"),
    }
}

/// The three files, in the manifest's order, with whether the backup
/// holds each.
fn held_in(manifest: &acquisition_verbs::backup::Manifest) -> [(Held, bool); 3] {
    [
        (Held::Facts, manifest.facts.is_some()),
        (Held::Intent, manifest.intent.is_some()),
        (Held::Saved, manifest.saved.is_some()),
    ]
}

/// Words joined as a sentence lists them: `a`, `a and b`, `a, b and c`.
fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The command that puts the backup at `dir` back, as `account`, quoted
/// for the declared shell (C156), in the shape the terminal reprints any
/// command in (`terminal::parsed_line`): the options first, then `--`
/// before a directory whose name opens with a hyphen, so it runs as
/// printed for every directory the verb took.
fn restore_line(dir: &str, account: &str) -> String {
    let mut words = ["acq", "store", "restore"].map(String::from).to_vec();
    words.extend(crate::terminal::option_words("--account", account));
    if dir.starts_with('-') {
        words.push("--".to_string());
    }
    words.push(dir.to_string());
    crate::terminal::printed_line(&words)
}

/// `store backup`'s text, a function of its document (C53): what was
/// kept, counted, what the store held none of, what no backup holds, and
/// the command that puts it back, as `account` (#479: the words that pick
/// the account backed up alone).
fn backup_text(made: &acquisition_verbs::backup::BackupMade, account: &Selector) -> String {
    let m = &made.manifest;
    let kept: Vec<String> = held_in(m)
        .into_iter()
        .filter(|(_, held)| *held)
        .map(|(file, _)| held_words(m, file))
        .collect();
    let none: Vec<String> = held_in(m)
        .into_iter()
        .filter(|(_, held)| !*held)
        .map(|(file, _)| held_words(m, file))
        .collect();
    let mut out = match kept.is_empty() {
        true => format!(
            "backed up {} to {}: the store held none of its files, so the backup holds only its manifest\n",
            m.account.name, made.dir
        ),
        false => format!(
            "backed up {} to {}: {}\n",
            m.account.name,
            made.dir,
            listed(&kept)
        ),
    };
    if !kept.is_empty() && !none.is_empty() {
        out.push_str(&format!(
            "the store held none of {}, so the backup holds none\n",
            listed(&none)
        ));
    }
    out.push_str("a backup holds no login and no job queue\n");
    out.push_str(&format!(
        "it puts back what a store lacks: {}\n",
        restore_line(&made.dir, account)
    ));
    out
}

/// `store restore`'s text, a function of its document (C53): what was
/// put back, counted, then each file left standing with the three files
/// to move aside and the command to run again, as `account`.
fn restored_text(r: &acquisition_verbs::backup::Restored, account: &Selector) -> String {
    let m = &r.manifest;
    let held = held_in(m).iter().filter(|(_, held)| *held).count();
    let put: Vec<String> = r.restored.iter().map(|p| held_words(m, p.file)).collect();
    let mut out = match put.is_empty() {
        true => format!(
            "put back none of {} from the backup of {} made {}\n",
            acquisition_search::words::plural(held, "file", "files"),
            m.account.name,
            r.made_at_age
        ),
        false => format!(
            "put back {} of {} from the backup of {} made {}: {}\n",
            put.len(),
            acquisition_search::words::plural(held, "file", "files"),
            m.account.name,
            r.made_at_age,
            listed(&put)
        ),
    };
    if r.standing.is_empty() {
        out.push_str("nothing is left to restore\n");
        return out;
    }
    out.push_str(&format!(
        "left standing {}, the store's own: with no Acquisition process running, move each \
         aside, its -wal and -shm with it where they stand, then run it again: {}\n",
        r.standing.len(),
        restore_line(&r.dir, account)
    ));
    for left in &r.standing {
        let what = match left.file {
            Held::Facts => "its facts",
            Held::Intent => "its intent",
            Held::Saved => "the world's saved searches",
        };
        out.push_str(&format!("  {what}: {}\n", left.move_aside.join(", ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_store::EventRow;

    fn ev(at: i64, kind: &str, from: Option<&str>, to: Option<&str>) -> EventRow {
        EventRow {
            at,
            at_age: None,
            item_id: "i".into(),
            kind: kind.into(),
            from_location: from.map(str::to_string),
            to_location: to.map(str::to_string),
            name: None,
            type_line: None,
        }
    }

    /// C146 — a count says what it counts: each of `store status`'s
    /// lines past the first names what it counted, where it came from and
    /// what to do, in words; the JSON's field names stay the contract.
    /// C56 (every item row records its array; retired, its rule and reason
    /// at `acquisition-store/unit/tests/lib.rs`): this test holds the
    /// drift tripwire's count shown in `store status`.
    #[test]
    fn c146_store_status_lines_say_what_they_count() {
        let st = acquisition_store::Status {
            path: "/s/a.db".into(),
            bytes: 100_000,
            responses: 5,
            leagues: 0,
            league_list: "never fetched".into(),
            characters: 2,
            tabs: 3,
            items: 9,
            items_removed: 0,
            events: 9,
            unlifted_items: 2,
            next_fetch_items: 3,
            withheld_responses: 1,
            withheld_items: 4,
            refused_bodies: 1,
            refused_latest_at: None,
            refused_latest_at_age: None,
            granted_skills: 8,
            last_event: 9,
            league_list_latest: Default::default(),
            facts: Default::default(),
        };
        let text = status_text(&st, Some("a"));
        // the kept count names its set, beside the latest list (C146)
        assert!(
            text.contains(
                "league ids seen across every league fetch: 0 (never fetched: `acq leagues --account a`)"
            ),
            "{text}"
        );
        let fetched = status_text(
            &acquisition_store::Status {
                leagues: 5,
                league_list: "fetched".into(),
                league_list_latest: acquisition_store::LeagueListLatest {
                    count: Some(3),
                    fetched_at: Some(100),
                    fetched_at_age: "2d ago".into(),
                },
                ..st.clone()
            },
            None,
        );
        assert!(
            fetched.contains(
                "league ids seen across every league fetch: 5 (the latest fetch: 3 leagues, 2d ago)"
            ),
            "{fetched}"
        );
        for line in [
            "withheld: 1 fetch of tabs or characters the latest list no longer named, carrying 4 items: kept as evidence, in no search or count; nothing to do unless a list names the place again\n",
            "drift: 2 item-shaped objects in characters' data under a key this build does not read as items, so no search counts them: GGG added a kind of item list, which a newer acq reads (kept as `_unlifted` in the stored responses)\n",
            "next fetch: 3 item-shaped objects in characters' data, stored before this build read their kind of item list, so no search counts them yet: each becomes an item at its character's next fetch (`acq refresh --account a --characters <ids>`, the ids as `acq store characters --account a` lists them)\n",
            "granted: 8 skill entries that PoE2 characters' items grant (GGG shows a granted skill once in each place it appears, the item's sockets and the character's skills, so one skill can be two entries), kept with their characters and not counted as items (they have no id of their own); nothing to do\n",
            "refused: 1 body the store would not ingest, kept verbatim as evidence (`acq store refused --account a`)\n",
        ] {
            assert!(text.contains(line), "{text}");
        }
        // diagnose's rows, pasted into an issue, name no account
        assert!(
            status_text(&st, None).contains("evidence (`acq store refused`)\n"),
            "{text}"
        );
        // Only the stored counts this build reads: the new
        // sentence alone, no drift line.
        let only_next = status_text(
            &acquisition_store::Status {
                unlifted_items: 0,
                next_fetch_items: 1,
                ..st.clone()
            },
            None,
        );
        assert!(
            only_next.contains("next fetch: 1 item-shaped object in characters' data, stored before this build read their kind of item list,"),
            "{only_next}"
        );
        assert!(!only_next.contains("drift:"), "{only_next}");
        // The printed step parses once an id fills `<ids>` (the bare flag
        // is a usage error).
        let filled = next_fetch(" --account a").replace("<ids>", "c1");
        assert!(
            <crate::cli::Cli as clap::Parser>::try_parse_from(filled.split(' ')).is_ok(),
            "{filled}"
        );
        let json = serde_json::to_value(&st).unwrap();
        for field in [
            "unlifted_items",
            "next_fetch_items",
            "withheld_responses",
            "withheld_items",
            "granted_skills",
        ] {
            assert!(json.get(field).is_some(), "{field}: {json}");
        }
    }

    #[test]
    fn events_group_by_location_newest_first_with_names() {
        let events = vec![
            ev(10, "added", None, Some("character/pc/c1")),
            ev(11, "added", None, Some("character/pc/c1")),
            ev(
                12,
                "moved",
                Some("stash/pc/Standard/t1"),
                Some("character/pc/c1"),
            ),
            ev(13, "removed", Some("stash/pc/Standard/t1"), None),
            ev(20, "changed", None, Some("stash/pc/Standard/t2")),
        ];
        let mut namer = |loc: &str| match loc {
            "character/pc/c1" => Some("Exile".to_string()),
            "stash/pc/Standard/t1" => Some("Dump".to_string()),
            _ => None,
        };
        let rows = acquisition_verbs::events::summarize(&events, &mut namer);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].location, "stash/pc/Standard/t2");
        assert_eq!(rows[0].changed, 1);
        assert!(rows[0].name.is_none());
        let t1 = rows.iter().find(|r| r.location.ends_with("t1")).unwrap();
        assert_eq!((t1.moved_out, t1.removed), (1, 1));
        assert_eq!(t1.name.as_deref(), Some("Dump"));
        let c1 = rows.iter().find(|r| r.location.ends_with("c1")).unwrap();
        assert_eq!((c1.added, c1.moved_in, c1.first, c1.last), (2, 1, 10, 12));
        assert_eq!(counts(c1), "+2 added, >1 moved in");
    }

    #[test]
    fn a_label_is_clipped_with_a_marker() {
        assert_eq!(clip("abcdef", 4), "abc…");
        assert_eq!(clip("abc", 4), "abc");
    }

    #[test]
    fn c53_stash_tab_ids_are_the_final_column() {
        let tabs = [acquisition_store::TabRow {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "child-id".into(),
            parent: Some("parent-id".into()),
            name: "Child".into(),
            r#type: "PremiumStash".into(),
            idx: Some(1),
            listed_at: Some(90),
            listed_at_age: None,
            fetched_at: Some(90),
            fetched_at_age: None,
            removed_at: None,
            removed_at_age: None,
            item_count: 7,
            fetched_items: Some(7),
        }];
        let text = render_tabs_table(&tabs, 100);
        let mut lines = text.lines();
        assert!(lines.next().unwrap().ends_with(" id"), "{text}");
        let row = lines.next().unwrap();
        assert!(row.starts_with("  Child"), "{text}");
        assert!(row.contains("parent-id"), "{text}");
        assert!(row.ends_with("child-id"), "{text}");
    }
}
