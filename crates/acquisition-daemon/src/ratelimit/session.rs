//! Where a send goes, as the credentials it may carry see it, and the
//! one session GGG issued that the daemon sends back.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::sync::Mutex;

use http::header::{COOKIE, HeaderMap, HeaderValue, SET_COOKIE};

use crate::provider::Provider;

/// Where a send goes, judged once from its URL against the provider.
/// Each credential the choke point attaches reads this, and nothing else
/// of the URL (C128, C205).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Destination {
    /// The provider's API origin: scheme, host and port.
    Api,
    /// The provider's token endpoint, by its whole URL, where it is off
    /// the API origin (GGG's is on `www.`).
    Token,
    /// Anywhere else, and a URL that does not parse.
    Elsewhere,
}

impl Destination {
    /// C128 — a bearer goes to the API origin alone.
    pub(super) fn takes_bearer(self) -> bool {
        self == Destination::Api
    }

    /// C205 — the session goes to the API origin and the token endpoint.
    pub(super) fn takes_session(self) -> bool {
        self != Destination::Elsewhere
    }
}

/// The provider's two destinations. A base that does not parse is an
/// opaque origin, which equals no URL's, so every send is
/// [`Destination::Elsewhere`] and no credential goes anywhere.
pub(super) struct Destinations {
    api: url::Origin,
    token: Option<url::Url>,
}

impl Destinations {
    pub(super) fn of(provider: &Provider) -> Self {
        Destinations {
            api: url::Url::parse(&provider.api_base)
                .map(|base| base.origin())
                .unwrap_or_else(|_| url::Origin::new_opaque()),
            token: url::Url::parse(&provider.token_url).ok(),
        }
    }

    pub(super) fn of_url(&self, url: &str) -> Destination {
        match url::Url::parse(url) {
            Ok(url) if url.origin() == self.api => Destination::Api,
            Ok(url) if self.token.as_ref() == Some(&url) => Destination::Token,
            _ => Destination::Elsewhere,
        }
    }

    /// The API origin, in words for a refusal.
    pub(super) fn api_words(&self) -> String {
        self.api.ascii_serialization()
    }
}

/// C205 — the anonymous session GGG issued, kept for the daemon's
/// lifetime in memory alone: none until a reply sets one, and then the
/// last one any reply set. Whatever GGG set last goes out next, so a
/// session GGG ended is replaced by the one it issues in its place; no
/// expiry is read. Kept as the `Cookie` value it is sent as, marked
/// sensitive; nothing formats it, as the prepared request it is written
/// on has no `Debug` and no journal or log line reads a request header.
#[derive(Default)]
pub(super) struct SiteSession(Mutex<Option<HeaderValue>>);

/// The cookie GGG names its session with.
const NAME: &str = "POESESSID";

impl SiteSession {
    /// The session, if one was issued, written on `headers` as `Cookie`.
    pub(super) fn stamp(&self, headers: &mut HeaderMap) {
        if let Some(cookie) = self.0.lock().unwrap().clone() {
            headers.insert(COOKIE, cookie);
        }
    }

    /// The last session `headers` set, if any, in place of the one held.
    /// Every other cookie is dropped.
    pub(super) fn hear(&self, headers: &HeaderMap) {
        if let Some(cookie) = headers
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(issued)
            .next_back()
        {
            *self.0.lock().unwrap() = Some(cookie);
        }
    }
}

/// Whether a reply's `headers` set a session: what a send's journal line
/// says, so a run's sessions are counted from the journal (C205). The
/// value itself is never recorded.
pub(crate) fn sets_session(headers: &HeaderMap) -> bool {
    headers
        .get_all(SET_COOKIE)
        .iter()
        .any(|value| issued(value).is_some())
}

/// The `Cookie` value a `Set-Cookie` that names the session sends back:
/// its first pair, the name and the value, without the attributes.
fn issued(set_cookie: &HeaderValue) -> Option<HeaderValue> {
    let (name, value) = set_cookie
        .to_str()
        .ok()?
        .split(';')
        .next()?
        .split_once('=')?;
    if name.trim() != NAME {
        return None;
    }
    let mut cookie = HeaderValue::from_str(&format!("{NAME}={}", value.trim())).ok()?;
    cookie.set_sensitive(true);
    Some(cookie)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_cookies(values: &[&[u8]]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(SET_COOKIE, HeaderValue::from_bytes(value).unwrap());
        }
        headers
    }

    fn sent(session: &SiteSession) -> Option<String> {
        let mut headers = HeaderMap::new();
        session.stamp(&mut headers);
        headers
            .get(COOKIE)
            .map(|value| value.to_str().unwrap().to_string())
    }

    /// C205: what a reply's `Set-Cookie` headers leave the session as,
    /// from none: the session's pair alone, the last of several, every
    /// other cookie and an unreadable value dropped, and a reply that sets
    /// none keeping the one held.
    #[test]
    fn c205_a_reply_sets_the_session_the_next_send_carries() {
        let table: &[(&[&[u8]], Option<&str>)] = &[
            (&[], None),
            (
                &[b"POESESSID=a1; path=/; domain=.pathofexile.com; HttpOnly"],
                Some("POESESSID=a1"),
            ),
            (&[b"__cf_bm=x; path=/", b"cf_clearance=y"], None),
            (
                &[
                    b"POESESSID=a1; path=/",
                    b"__cf_bm=x",
                    b"POESESSID=b2; path=/",
                ],
                Some("POESESSID=b2"),
            ),
            (&[b"POESESSIDX=a1", b"XPOESESSID=a1"], None),
            (&[b"POESESSID=\xff\xfe; path=/"], None),
            (&[b"POESESSID"], None),
        ];
        for (values, expected) in table {
            let session = SiteSession::default();
            session.hear(&set_cookies(values));
            assert_eq!(sent(&session).as_deref(), *expected, "{values:?}");
        }

        let session = SiteSession::default();
        session.hear(&set_cookies(&[b"POESESSID=a1"]));
        session.hear(&set_cookies(&[b"__cf_bm=x"]));
        assert_eq!(sent(&session).as_deref(), Some("POESESSID=a1"));
        session.hear(&set_cookies(&[b"POESESSID=b2"]));
        assert_eq!(sent(&session).as_deref(), Some("POESESSID=b2"));
        let mut headers = HeaderMap::new();
        session.stamp(&mut headers);
        assert!(headers[COOKIE].is_sensitive());
    }

    /// C128 and C205: where each credential goes, from GGG's two hosts.
    #[test]
    fn each_destination_takes_its_credentials() {
        let ggg = Destinations::of(&Provider::ggg());
        let table = [
            ("https://api.pathofexile.com/profile", Destination::Api),
            (
                "https://www.pathofexile.com/oauth/token",
                Destination::Token,
            ),
            ("https://www.pathofexile.com/forum", Destination::Elsewhere),
            ("http://api.pathofexile.com/profile", Destination::Elsewhere),
            ("https://api.pathofexile.com:8443/x", Destination::Elsewhere),
            ("https://web.poecdn.com/x", Destination::Elsewhere),
            ("not a url", Destination::Elsewhere),
        ];
        for (url, destination) in table {
            assert_eq!(ggg.of_url(url), destination, "{url}");
        }
        let takes = |d: Destination| (d.takes_bearer(), d.takes_session());
        assert_eq!(takes(Destination::Api), (true, true));
        assert_eq!(takes(Destination::Token), (false, true));
        assert_eq!(takes(Destination::Elsewhere), (false, false));

        let unparsed = Destinations::of(&Provider {
            api_base: "not a url".into(),
            token_url: "nor this".into(),
            ..Provider::ggg()
        });
        assert_eq!(unparsed.of_url("not a url"), Destination::Elsewhere);
        assert_eq!(unparsed.api_words(), "null");
    }
}
