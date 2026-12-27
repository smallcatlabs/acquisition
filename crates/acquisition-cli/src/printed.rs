//! The search's ways on as this terminal prints them (C143: a shared
//! value, spelled by the surface that prints it). A request, a
//! continuation, a route, the tabs an answer never fetched and an item
//! to show are values the search crate makes; the command lines here are
//! the CLI's alone, as the MCP's tools are its own.
//! Every line is the one way the CLI prints a command, and every command
//! printed runs as printed: the `*_runs_as_printed` tests run each one
//! (`price_json.rs`, `saved_json.rs`, `plan_json.rs`, `seat_faults.rs`),
//! each word quoted for the declared shell (C156).

use acquisition_search::answer::{
    Answer, Context, Membership, Next, PlaceKind, Request, Route, ScopePlace, Shape, TabsPointer,
    shell_quoted,
};
use acquisition_search::corpus::Realm;

use crate::terminal::{option_words, printed_line};

/// A value of the search's as the command line this terminal prints.
pub(crate) trait Printed {
    /// The command a terminal takes for it.
    fn command(&self) -> String;
}

/// A command a terminal takes: the one way the search prints one, which
/// runs as printed. It names the account it was answered for, since a
/// second account makes a command without one an error, and a last word
/// that starts with `-` — the language's not, a terminal's flag — is
/// printed after a space inside its quotes, or `-has:note` is read as `-h`:
/// the query reads the space as nothing, and the word reads the same in
/// every shell C156 names, with no `--` to carry.
pub(crate) fn command(
    verb: &str,
    account: Option<&str>,
    realm: Option<&str>,
    last: &str,
) -> String {
    command_with(verb, account, realm, last, "")
}

/// [`command`] with the flags a view and a context add: after the query,
/// as a reader types them.
fn command_with(
    verb: &str,
    account: Option<&str>,
    realm: Option<&str>,
    last: &str,
    flags: &str,
) -> String {
    let mut out = opening(verb, account, realm);
    out.push(' ');
    if last.starts_with('-') {
        out.push_str(&shell_quoted(&format!(" {last}")));
    } else {
        out.push_str(&shell_quoted(last));
    }
    out.push_str(flags);
    out
}

/// How every command the search prints opens — `show`'s `price show`
/// pointer too: the verb, the account it was answered for, the realm.
pub(crate) fn opening(verb: &str, account: Option<&str>, realm: Option<&str>) -> String {
    let mut out = format!("acq {verb}");
    if let Some(account) = account {
        option(&mut out, "--account", account);
    }
    if let Some(realm) = realm {
        option(&mut out, "--realm", realm);
    }
    out
}

/// An option and its value after the words `out` holds, spelled by the one
/// rule every printed command takes ([`option_words`]): a value that opens
/// with a hyphen is one word with its option, or the parser reads it as an
/// option of its own.
fn option(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(&printed_line(&option_words(name, value)));
}

impl Printed for Next {
    /// The continuation as a command a terminal takes: the token whole,
    /// and the account it was answered for (`command`).
    fn command(&self) -> String {
        // the realm is the token's to carry
        let mut out = opening("search", self.request.scope.account.as_deref(), None);
        option(&mut out, "--next", &self.request.token());
        out
    }
}

impl Printed for Route {
    /// The route as a command a terminal takes: its request's.
    fn command(&self) -> String {
        self.request.command()
    }
}

impl Printed for Request {
    /// The request as a command a terminal takes: the query, then the
    /// view where it is not the default rows, then the context where it
    /// is not the matches. A request that carries a tree and no text has
    /// none of its own: an answer returns the text. One that carries a
    /// site search is `--trade` and that search, and no realm where its
    /// URL names one: `--realm` beside a URL is a conflict (C113).
    fn command(&self) -> String {
        let scope = &self.scope;
        let mut out = String::new();
        for place in &scope.places {
            option(&mut out, "--place", &place_word(place));
        }
        if scope.membership != Membership::Live {
            option(&mut out, "--membership", scope.membership.as_str());
        }
        view_flags(self, &mut out);
        if self.context == Context::Corpus {
            option(&mut out, "--context", "corpus");
        }
        if let Some(word) = self
            .query
            .trade
            .as_ref()
            .map(acquisition_verbs::saved::trade_word)
        {
            // the realm the site search names by itself, read where every
            // reader reads it
            let url = self.query.read(None).ok().and_then(|read| read.realm);
            let mut command = opening(
                "search",
                scope.account.as_deref(),
                match url {
                    Some(_) => None,
                    None => scope.realm.as_ref().map(Realm::as_str),
                },
            );
            option(&mut command, "--trade", &word);
            command.push_str(&out);
            return command;
        }
        command_with(
            "search",
            scope.account.as_deref(),
            scope.realm.as_ref().map(Realm::as_str),
            self.query.text.as_deref().unwrap_or_default(),
            &out,
        )
    }
}

/// A scope's place as `--place` takes it: `[<realm>/]stash/<league>/<id>`
/// or `[<realm>/]character/<id>` — the realm where the place names one,
/// under `--realm all`. [`read_place`] reads it back, so a printed
/// command runs with the scope it was printed from.
pub(crate) fn place_word(place: &ScopePlace) -> String {
    let mut word = String::new();
    if let Some(realm) = &place.realm {
        word.push_str(realm);
        word.push('/');
    }
    word.push_str(place.kind.as_str());
    word.push('/');
    if let Some(league) = &place.league {
        word.push_str(league);
        word.push('/');
    }
    word.push_str(&place.id);
    word
}

/// A `--place` word as the place it names ([`place_word`]'s spelling): a
/// realm first where one is named, the kind, then for a stash place its
/// league — every word up to the last `/`, so a league may hold one —
/// and its id; refused in words that spell the form.
pub(crate) fn read_place(word: &str) -> Result<ScopePlace, String> {
    let refused = || {
        format!(
            "`{word}` is no place: a place is `stash/<league>/<id>`, a tab or a page of one, or `character/<id>`, with its realm before it under `--realm all` (`pc/stash/Standard/<id>`)"
        )
    };
    let (realm, rest) = match word.split_once('/') {
        Some((first, rest)) => match Realm::parse(first) {
            Ok(Realm::One(realm)) => (Some(realm), rest),
            _ => (None, word),
        },
        None => return Err(refused()),
    };
    let (kind, rest) = rest.split_once('/').ok_or_else(refused)?;
    let kind = PlaceKind::parse(kind).ok_or_else(refused)?;
    let (league, id) = match kind {
        PlaceKind::Stash => {
            let (league, id) = rest.rsplit_once('/').ok_or_else(refused)?;
            (Some(league.to_string()), id)
        }
        PlaceKind::Character if !rest.contains('/') => (None, rest),
        PlaceKind::Character => return Err(refused()),
    };
    if id.is_empty() || league.as_deref() == Some("") {
        return Err(refused());
    }
    Ok(ScopePlace {
        realm,
        kind,
        id: id.to_string(),
        league,
    })
}

fn view_flags(request: &Request, out: &mut String) {
    shape_flags(request, out);
    if request.view.routes {
        out.push_str(" --routes");
    }
}

fn shape_flags(request: &Request, out: &mut String) {
    let (flag, counts) = match &request.view.shape {
        Shape::Rows(rows) => {
            if let Some(sort) = &rows.sort {
                option(out, "--sort", sort);
                if rows.desc {
                    out.push_str(" --desc");
                }
            }
            for value in &rows.values {
                option(out, "--value", value);
            }
            if let Some(limit) = rows.limit {
                option(out, "--limit", &limit.to_string());
            }
            return;
        }
        Shape::Explain(explain) => {
            option(out, "--explain", &explain.path);
            return;
        }
        Shape::Counts(c) => ("--count", c),
        Shape::Cross(c) => ("--cross", c),
    };
    for list in counts.lists() {
        option(out, flag, &list);
    }
    if let Some(sum) = &counts.sum {
        option(out, "--sum", sum);
    }
    if let Some(limit) = counts.limit {
        option(out, "--limit", &limit.to_string());
    }
}

/// The never-fetched tabs an answer points at, as the `tabs` command a
/// terminal takes: opened as every command is, its league and the
/// never-fetched filter after.
pub(crate) fn tabs_command(pointer: &TabsPointer) -> String {
    let mut command = opening("tabs", Some(&pointer.account), Some(&pointer.realm));
    option(&mut command, "--league", &pointer.league);
    command.push_str(" --never-fetched");
    command
}

/// The command that shows one of this answer's items whole: where a
/// bounded block of a row sends its reader.
pub(crate) fn show_command(answer: &Answer, id: &str) -> String {
    command("show", Some(&answer.account_named()), None, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(value: serde_json::Value) -> Request {
        serde_json::from_value(value).unwrap()
    }

    /// The lines each search value prints as: a membership other than live
    /// is spelled after the query and live left unsaid; a request from its
    /// start is its scope, its empty query and its limit; the tabs an
    /// answer never fetched are `tabs` over the league with the
    /// never-fetched filter.
    #[test]
    fn c143_a_search_value_is_the_command_this_terminal_prints() {
        let scope = |membership: &str| {
            json!({ "query": { "text": "id:t2" },
                    "scope": { "account": "u-1", "realm": "pc", "membership": membership } })
        };
        assert_eq!(
            request(scope("all")).command(),
            "acq search --account u-1 --realm pc id:t2 --membership all"
        );
        assert_eq!(
            request(scope("removed")).command(),
            "acq search --account u-1 --realm pc id:t2 --membership removed"
        );
        assert_eq!(
            request(scope("live")).command(),
            "acq search --account u-1 --realm pc id:t2"
        );
        assert_eq!(
            request(json!({ "query": { "text": "" },
                            "scope": { "account": "A", "realm": "pc" },
                            "view": { "rows": { "limit": 3 } } }))
            .command(),
            "acq search --account A --realm pc '' --limit 3"
        );
        // a place is printed as `--place` reads it back
        assert_eq!(
            request(json!({ "query": { "text": "rarity=rare" },
                            "scope": { "account": "A", "realm": "all", "places": [
                                { "realm": "pc", "kind": "stash", "id": "t1", "league": "Old/New" },
                                { "realm": "poe2", "kind": "character", "id": "c1" } ] } }))
            .command(),
            "acq search --account A --realm all rarity=rare --place pc/stash/Old/New/t1 --place poe2/character/c1"
        );
        for word in [
            "stash/Standard/t1",
            "pc/stash/Old/New/t1",
            "character/c1",
            "poe2/character/c1",
        ] {
            assert_eq!(place_word(&read_place(word).unwrap()), word);
        }
        for word in [
            "t1",
            "stash/t1",
            "tab/Standard/t1",
            "character/a/b",
            "stash/Standard/",
            "pc/character/",
        ] {
            assert!(read_place(word).is_err(), "{word}");
        }
        assert_eq!(
            tabs_command(&TabsPointer {
                account: "A".into(),
                realm: "pc".into(),
                league: "Allflame".into(),
                tabs: 1,
                pages: 0,
                other_leagues: 1,
            }),
            "acq tabs --account A --realm pc --league Allflame --never-fetched"
        );
    }
}
