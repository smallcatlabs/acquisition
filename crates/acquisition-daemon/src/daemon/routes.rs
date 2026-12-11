//! The routes a job sends on, and the per-route knowledge headers cannot
//! teach.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C32** (per-route knowledge headers cannot teach): the knowledge is
//!   in two declarations here and one acceptance in the limiter.
//!   `declare_route_knowledge` declares `/profile` policyless (N38), and
//!   declares excused from a route's opening HEAD (C223) the routes
//!   `NO_PROBE_ROUTES` names, `/profile` and `/account/leagues` (N39). A
//!   route declared policyless accepts a 2xx with **no** rate-limit header
//!   (a partial set is still a failure; a policy that later appears is
//!   learned strictly), becomes `EndpointState::Policyless`
//!   (`ratelimit/limiter.rs`), and is paced by nothing but its lane and
//!   the spacing (C222); a declared excused route goes straight to its
//!   GET.

use super::*;

impl Daemon {
    /// The route label and URL a job sends on, if it sends at all. Routes,
    /// not URLs, key the limiter: every league shares `stash-list`. A
    /// realm other than pc is a segment on the URL *and* on the label
    /// (`stash-list/xbox`): a realm's URL shape gets its own free opening
    /// HEAD before its first counted send (C223), and whether it shares the pc
    /// policy is learned from its headers (same-name policies already
    /// share state, N6). pc adds nothing to either, so every pc URL and
    /// journal route is byte-identical to the pre-realm ones. A param on
    /// the URL is one percent-encoded segment, or there is no URL (C127,
    /// `with_segments`): params the client's door would refuse
    /// (`admit_segments`) render none, and `why_no_url` says why. `fetch`
    /// is a fake data endpoint that exists only on the mock.
    pub(super) fn route_for(&self, kind: &str, params: &Value) -> Option<(String, String)> {
        admit_segments(kind, params).ok()?;
        let base = &self.provider.api_base;
        // Admission (`admit_realm`) refused anything a family does not
        // take before a job existed; a row that still fails here (a
        // persisted job from a build with a different table) sends nothing.
        let realm = |family: Family| family.realm_of(params).ok().map(Realm::infix);
        match kind {
            "characters" => {
                let r = realm(Family::Characters)?;
                Some((format!("character-list{r}"), format!("{base}/character{r}")))
            }
            // One character with its inventory/equipment: its own policy.
            "character" => {
                let r = realm(Family::Characters)?;
                let name = params.get("name").and_then(Value::as_str)?;
                Some((
                    format!("character{r}"),
                    with_segments(&format!("{base}/character{r}"), &[name])?,
                ))
            }
            // The account's leagues: `GET /account/leagues` (account:leagues).
            // `/league` is the public league list and needs `service:leagues`,
            // which the registration does not have (N39: 403
            // `insufficient_scope`). Not realm-aware: no
            // consumer asks, and the plan never lists leagues.
            "leagues" => Some(("league".into(), format!("{base}/account/leagues"))),
            // The account profile (account:profile).
            "profile" => Some(("profile".into(), format!("{base}/profile"))),
            "stashes" => {
                let r = realm(Family::Stashes)?;
                let league = params
                    .get("league")
                    .and_then(Value::as_str)
                    .unwrap_or("Standard");
                Some((
                    format!("stash-list{r}"),
                    with_segments(&format!("{base}/stash{r}"), &[league])?,
                ))
            }
            // One tab, or one substash of a map/unique tab: same route, same
            // policy (stash-request-limit), one opening HEAD for all of them.
            "stash" => {
                let r = realm(Family::Stashes)?;
                let league = params
                    .get("league")
                    .and_then(Value::as_str)
                    .unwrap_or("Standard");
                let id = params.get("id").and_then(Value::as_str)?;
                let prefix = format!("{base}/stash{r}");
                let url = match params.get("sub").and_then(Value::as_str) {
                    Some(sub) => with_segments(&prefix, &[league, id, sub])?,
                    None => with_segments(&prefix, &[league, id])?,
                };
                Some((format!("stash{r}"), url))
            }
            "fetch" if !self.provider.is_real() => Some(("fetch".into(), format!("{base}/fetch"))),
            _ => None,
        }
    }

    /// `route_for`, keyed by the job's account: the limiter paces
    /// `Account`-scoped policies per account (N37) and serializes per
    /// `(account, policy)`; a route is opened per `(account, route)`.
    pub(super) fn keyed_route_for(
        &self,
        kind: &str,
        params: &Value,
        account: Option<&str>,
    ) -> Option<(String, String)> {
        let (route, url) = self.route_for(kind, params)?;
        Some((endpoint_key(&route, account), url))
    }

    /// Whether a route needs the bearer token. The mock's `fetch` is open;
    /// everything on the real API is not.
    pub(super) fn needs_auth(&self, route: &str) -> bool {
        self.provider.is_real() || route != "fetch"
    }

    /// What a job must not overlap with: network jobs with anything under
    /// the same policy, everything else only with itself.
    pub(super) fn serial_key(&self, e: &Entry) -> String {
        match self.keyed_route_for(
            &e.info().kind,
            &e.info().params,
            e.info().account.as_deref(),
        ) {
            Some((route, _)) => self.choke.serial_key(&route),
            None => format!("solo:{}", e.info().id),
        }
    }

    /// Per-route knowledge about GGG that headers cannot teach, in two
    /// declarations, both given to the choke point here: the policyless
    /// route, and in `NO_PROBE_ROUTES` the routes excused from a route's
    /// opening HEAD (C223):
    /// - `/profile`: HEAD is answered 403, and GET answers 200 with no
    ///   `X-Rate-Limit-*` headers at all — excused, declared policyless.
    /// - `/account/leagues`: HEAD is answered 200 and **counted** as a hit
    ///   (state `1:10:0` after the HEAD; N24's free HEAD is per endpoint),
    ///   so a HEAD costs what the GET costs — excused; the GET teaches.
    ///
    /// Every other route is opened by a HEAD (uncounted) and observed
    /// strictly. GGG's word on both is recorded: N38 (`/profile`) and N39
    /// (`/account/leagues`).
    pub(super) fn declare_route_knowledge(choke: &ChokePoint) {
        for route in Self::POLICYLESS_ROUTES {
            choke.declare_policyless(route);
        }
        for route in Self::NO_PROBE_ROUTES {
            choke.declare_excused(route);
        }
    }

    /// The routes declared policyless (see `declare_route_knowledge`).
    pub(super) const POLICYLESS_ROUTES: &'static [&'static str] = &["profile"];

    /// Routes excused from a route's opening HEAD (C223; see
    /// `declare_route_knowledge`).
    pub(super) const NO_PROBE_ROUTES: &'static [&'static str] = &["profile", "league"];

    /// Whether a job of `kind`, routed or not, may send, and so is held
    /// by a halt (C25): every routed job, and the kind with no route of
    /// its own that may still send, the mock's `whoami` (a refresh when
    /// its token is due). The dispatcher's pick, its run and the estimate
    /// each ask this, so none can hold a job the others let go.
    pub(super) fn may_send(routed: bool, kind: &str) -> bool {
        routed || kind == "whoami"
    }
}

/// C127 — `prefix` with each param appended as one percent-encoded path
/// segment (`%`, `/`, `?` and `#` among the encoded), so a param can
/// neither leave its segment nor start a query. It only encodes: the one
/// gate is `admit_segments`, which `route_for` runs on the same params
/// first, so a param that is not one segment never reaches here.
fn with_segments(prefix: &str, segments: &[&str]) -> Option<String> {
    let mut url = url::Url::parse(prefix).ok()?;
    url.path_segments_mut().ok()?.extend(segments);
    Some(url.into())
}

/// C127 — Why `route_for` rendered no URL for a row that never passed the
/// client's door (a restored row, or a child whose params came from a
/// response), in the door's own words: the realm refusal, or the segment
/// refusal. A job that cannot render its URL fails with these words.
pub(super) fn why_no_url(kind: &str, params: &Value) -> String {
    if let Err(refusal) = admit_realm(kind, params) {
        return refusal.message;
    }
    if let Err(words) = admit_segments(kind, params) {
        return words;
    }
    format!("{kind}: no URL renders from these params")
}
