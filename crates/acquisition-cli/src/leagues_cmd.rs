//! What the store holds beyond the league an answer took, as text: the
//! `leagues:` line `price status`, `shop render` and `tabs` print beside
//! the league they read, the `held:` line of `policy show`, and
//! `acq leagues --stored`, the stored league list with no daemon.
//! Each line is a function of the verbs' document it renders
//! ([`LeaguesHeld`], [`LeagueListShown`]), whose `--json` is that
//! document (C53); the ten the document lists are named and the rest
//! counted, with the flag that lists them.

use acquisition_verbs::leagues::{HeldLeague, PolicyState};
use acquisition_verbs::onward::{self, Offered, Offers};
use acquisition_verbs::refusal::Way;
use acquisition_verbs::{LeagueListShown, LeaguesHeld};
use anyhow::Result;

use crate::run::Ctx;
use crate::terminal::Terminal;
use acquisition_search::words::plural;

/// The rest a bounded list left out, and `every`, the answer's own command
/// that lists them, where it offers one.
fn more(left_out: usize, every: Option<&str>) -> String {
    match (left_out, every) {
        (0, _) => String::new(),
        (n, Some(every)) => format!(" … and {n} more: `{every}` lists them"),
        (n, None) => format!(" … and {n} more"),
    }
}

/// What the store holds of one league: its tabs and characters, zeros
/// left out.
fn holding(tabs: i64, characters: i64) -> Vec<String> {
    let mut out = Vec::new();
    if tabs > 0 {
        out.push(plural(tabs as usize, "tab", "tabs"));
    }
    if characters > 0 {
        out.push(plural(characters as usize, "character", "characters"));
    }
    out
}

/// The policy's word on a league named or not, as its state allows.
fn coverage(policy: PolicyState, named: bool) -> &'static str {
    match (policy, named) {
        (PolicyState::None, _) => "no policy",
        (PolicyState::Unreadable, _) => "policy unreadable",
        (PolicyState::Set, true) => "named",
        (PolicyState::Set, false) => "not named",
    }
}

/// The `leagues:` line: the league the answer read, then every other
/// league the realm holds on disk with its counts and the policy's word.
pub(crate) fn held_line(h: &LeaguesHeld, every: Option<&str>) -> String {
    let read = h.league.as_deref().unwrap_or("");
    let others: Vec<String> = h
        .leagues
        .iter()
        .filter(|l| l.league.as_deref() != Some(read))
        .map(|l| {
            let mut words = holding(l.tabs, l.characters);
            match &l.league {
                Some(league) => {
                    words.push(coverage(h.policy, l.named).to_string());
                    format!("{league} ({})", words.join(", "))
                }
                None => format!("no league ({})", words.join(", ")),
            }
        })
        .collect();
    if others.is_empty() && h.left_out == 0 {
        return format!("leagues: {read} (this); none other\n");
    }
    format!(
        "leagues: {read} (this); also held: {}{}\n",
        others.join(", "),
        more(h.left_out, every)
    )
}

/// One league of `policy show`'s `held:` line: its name and the policy's
/// word in its realm.
fn policy_held_league(h: &LeaguesHeld, l: &HeldLeague) -> String {
    let Some(league) = &l.league else {
        return "characters with no league".into();
    };
    let word = match h.policy {
        PolicyState::Set if !h.policy_names_realm => format!("no policy for {}", h.realm.as_str()),
        state => coverage(state, l.named).to_string(),
    };
    format!("{league} ({word})")
}

/// `policy show`'s `held:` line: each realm the store holds, its leagues
/// with the policy's word on each.
pub(crate) fn policy_held_line(held: &[LeaguesHeld], every: Option<&str>) -> String {
    if held.is_empty() {
        return "held: no tabs or characters on disk in any realm\n".into();
    }
    let realms: Vec<String> = held
        .iter()
        .map(|h| {
            let leagues: Vec<String> = h.leagues.iter().map(|l| policy_held_league(h, l)).collect();
            format!(
                "{} {}{}",
                h.realm.as_str(),
                leagues.join(", "),
                more(h.left_out, every)
            )
        })
        .collect();
    format!("held: {}\n", realms.join("; "))
}

/// `acq leagues --stored`'s text: the list's line, then the line of the
/// leagues known from disk alone ([`on_disk_text`]).
pub(crate) fn list_text(l: &LeagueListShown, offers: &Offers) -> String {
    fetched_text(l, offers) + &on_disk_text(l, offers.whole())
}

/// The leagues of the realms GGG's list as fetched here is not of, known
/// from the tabs and characters on disk: each with its realm, the
/// policy's word and what is on disk. Nothing where there is none.
pub(crate) fn on_disk_text(l: &LeagueListShown, every: Option<&str>) -> String {
    let leagues: Vec<String> = l
        .leagues
        .iter()
        .filter(|league| league.known_from.is_some())
        .map(|league| {
            let mut words: Vec<String> = league.realm.iter().cloned().collect();
            words.push(coverage(l.policy, league.named).to_string());
            words.extend(holding(league.held.tabs, league.held.characters));
            format!("{} ({})", league.id, words.join(", "))
        })
        .collect();
    if leagues.is_empty() {
        return String::new();
    }
    format!(
        "not in the league list, fetched for pc alone; known from what is on disk: {}{}\n",
        leagues.join(", "),
        more(l.on_disk_left_out, every)
    )
}

/// The league list's age, then each league of it, the newest start first,
/// with its realm, when it started, the policy's word and what the store
/// holds of it, "on disk" said once; the fetch it names where the list
/// holds none is the document's offer.
fn fetched_text(l: &LeagueListShown, offers: &Offers) -> String {
    let fetch = offers
        .line(|way| matches!(way, Way::Submit { .. }))
        .unwrap_or_default();
    if l.fetched_at.is_none() {
        return format!("no league list on record; `{fetch}` fetches it\n");
    }
    let listed = || {
        l.leagues
            .iter()
            .filter(|league| league.known_from.is_none())
    };
    if listed().next().is_none() {
        return format!(
            "league list fetched {}: no leagues; `{fetch}` fetches it again\n",
            l.fetched_at_age
        );
    }
    let mut on_disk_said = false;
    let leagues: Vec<String> = listed()
        .map(|league| {
            let mut words = Vec::new();
            if let Some(realm) = &league.realm {
                words.push(realm.clone());
            }
            // which league started last (without it nothing marks the new
            // league)
            words.push(match league.started_at {
                Some(_) => format!("started {}", league.started_at_age),
                None => "no start given".into(),
            });
            words.push(coverage(l.policy, league.named).to_string());
            let held = holding(league.held.tabs, league.held.characters);
            if held.is_empty() {
                words.push("nothing on disk".into());
            } else {
                let mut held = held.join(", ");
                if !on_disk_said {
                    held.push_str(" on disk");
                    on_disk_said = true;
                }
                words.push(held);
            }
            format!("{} ({})", league.id, words.join(", "))
        })
        .collect();
    format!(
        "league list fetched {}: {}{}\n",
        l.fetched_at_age,
        leagues.join(", "),
        more(l.left_out - l.on_disk_left_out, offers.whole())
    )
}

/// `acq leagues --stored`: the stored list read with no daemon.
pub fn stored(cx: &Ctx, expand: bool, json: bool) -> Result<()> {
    let account = cx.account()?;
    let shown = account.league_list(expand)?;
    let ways = onward::league_list_shown(&shown, account.selector());
    let shown = Offered::with(shown, ways, &Terminal::this_command());
    if json {
        println!("{}", serde_json::to_string_pretty(&shown)?);
    } else {
        print!("{}", list_text(&shown.answer, &shown.offers));
    }
    Ok(())
}
