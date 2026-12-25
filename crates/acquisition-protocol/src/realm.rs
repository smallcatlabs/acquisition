//! Realm: the coordinate above league (C58).
//!
//! PoE2 shares league names with PoE1 (`Standard` exists in both), so a
//! league alone does not locate anything. On the wire the realm is a path
//! segment that precedes the league or name (`/stash/xbox/Standard`,
//! `/character/poe2/Name`) and **pc is expressed by omission** — `pc` is
//! not a legal segment value — so every pc URL is byte-identical to what
//! was sent before realms existed.
//!
//! Rulings: `decisions/store.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C58** (realm is a coordinate above league): realm is an explicit
//!   param on all four data kinds (`stashes`, `stash`, `characters`,
//!   `character`), pc where it is absent ([`Realm::from_params`]), so
//!   persisted pre-realm jobs still decode. The store stays string-typed:
//!   it records the request's realm and never validates it.
//! - **C59** (which realms each route accepts is declared once):
//!   [`Family::accepts`] is the table, read by the daemon (rendering and
//!   admission), the mock (path classification) and the planner (a policy
//!   naming tabs under `poe2` is a parse error). When a family gains a
//!   realm, the change is one arm there plus a first contact under the
//!   live-run skill's standing rule: an unobserved URL shape is never sent.

use serde_json::Value;

wire_words! {
    #[derive(PartialOrd, Ord, Hash)]
    pub enum Realm {
        Pc = "pc",
        Xbox = "xbox",
        Sony = "sony",
        Poe2 = "poe2",
    }
}

impl Realm {
    pub fn parse(s: &str) -> Option<Realm> {
        Realm::ALL.into_iter().find(|r| r.as_str() == s)
    }

    /// What goes on the wire: `None` for pc (omitted), the segment
    /// otherwise.
    pub fn segment(self) -> Option<&'static str> {
        match self {
            Realm::Pc => None,
            other => Some(other.as_str()),
        }
    }

    /// The realm's contribution to a path or a route label, ready to
    /// splice: `""` for pc, `"/poe2"` otherwise. Used for URLs
    /// (`/character{infix}/{name}`) and for the limiter's route labels
    /// (`character-list{infix}`), so a realm's URL shape gets its own
    /// opening HEAD before its first counted send — whether it shares the pc
    /// policy is learned from headers, never assumed.
    pub fn infix(self) -> String {
        self.segment()
            .map_or_else(String::new, |segment| format!("/{segment}"))
    }

    /// The `realm` entry of a job's params. Absent means pc — the decode
    /// default that keeps pre-realm persisted jobs valid; a value that is
    /// not a realm is a structured refusal, never a guess.
    pub fn from_params(params: &Value) -> Result<Realm, String> {
        match params.get("realm") {
            None | Some(Value::Null) => Ok(Realm::Pc),
            Some(Value::String(s)) => Realm::parse(s).ok_or_else(|| {
                format!(
                    "unknown realm {s:?} (one of {})",
                    Realm::ALL.map(Realm::as_str).join(", ")
                )
            }),
            Some(other) => Err(format!("realm must be a string, not {other}")),
        }
    }
}

/// An endpoint family with its own documented realm acceptance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// `/character[/realm]` and `/character[/realm]/{name}`.
    Characters,
    /// `/stash[/realm]/{league}[/{id}[/{sub}]]` — PoE1 only.
    Stashes,
    /// `/account/leagues`, sent with no realm.
    Leagues,
}

impl Family {
    /// Whether this build asks the family's endpoints for this realm: as
    /// GGG documents them for characters and stashes, and pc alone for
    /// leagues, whose other URLs this build never sends. The one place that
    /// knowledge lives.
    pub fn accepts(self, realm: Realm) -> bool {
        match (self, realm) {
            (_, Realm::Pc) => true,
            (Family::Characters, _) => true,
            (Family::Stashes, Realm::Xbox | Realm::Sony) => true,
            (Family::Stashes, Realm::Poe2) => false,
            (Family::Leagues, _) => false,
        }
    }

    /// The family's realm from a job's params, refused when the params
    /// name one the family does not take — so no code path can render a
    /// stash URL under `poe2`.
    pub fn realm_of(self, params: &Value) -> Result<Realm, String> {
        let realm = Realm::from_params(params)?;
        if !self.accepts(realm) {
            if self == Family::Leagues {
                return Err(format!(
                    "this build asks GGG for the pc league list alone, so a leagues job takes no \
                     realm but pc, not {realm}; a characters job for {realm} lists its \
                     characters, each with its league"
                ));
            }
            return Err(format!(
                "the stashes endpoints do not take realm {realm} (documented: {})",
                Realm::ALL
                    .into_iter()
                    .filter(|r| self.accepts(*r))
                    .map(Realm::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        Ok(realm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pc_is_omitted_on_the_wire_and_every_other_realm_is_a_segment() {
        assert_eq!(Realm::Pc.segment(), None);
        assert_eq!(Realm::Pc.infix(), "");
        for realm in [Realm::Xbox, Realm::Sony, Realm::Poe2] {
            assert_eq!(realm.segment(), Some(realm.as_str()));
            assert_eq!(realm.infix(), format!("/{realm}"));
        }
        // `pc` is not a legal segment value, but it is the name of the
        // realm: parse accepts it and a param may say it explicitly.
        assert_eq!(Realm::parse("pc"), Some(Realm::Pc));
        assert_eq!(Realm::from_params(&json!({ "realm": "pc" })), Ok(Realm::Pc));
        assert_eq!(Realm::from_params(&json!({})), Ok(Realm::Pc));
        assert_eq!(Realm::from_params(&json!({ "realm": null })), Ok(Realm::Pc));
    }

    #[test]
    fn an_unknown_realm_is_refused_not_defaulted() {
        assert!(
            Realm::from_params(&json!({ "realm": "ps5" }))
                .unwrap_err()
                .contains("unknown realm")
        );
        assert!(
            Realm::from_params(&json!({ "realm": 2 }))
                .unwrap_err()
                .contains("must be a string")
        );
        assert_eq!(Realm::parse("PC"), None);
    }

    #[test]
    fn acceptance_is_per_family_as_documented() {
        for realm in [Realm::Pc, Realm::Xbox, Realm::Sony] {
            assert!(Family::Characters.accepts(realm));
            assert!(Family::Stashes.accepts(realm));
            assert_eq!(Family::Leagues.accepts(realm), realm == Realm::Pc);
        }
        assert!(Family::Characters.accepts(Realm::Poe2));
        assert!(!Family::Stashes.accepts(Realm::Poe2));
        assert!(!Family::Leagues.accepts(Realm::Poe2));
        let refused = Family::Stashes
            .realm_of(&json!({ "realm": "poe2" }))
            .unwrap_err();
        assert!(
            refused.contains("stashes endpoints do not take realm poe2"),
            "{refused}"
        );
        assert!(refused.contains("pc, xbox, sony"), "{refused}");
        assert!(
            Family::Leagues
                .realm_of(&json!({ "realm": "poe2" }))
                .is_err()
        );
        assert_eq!(
            Family::Characters.realm_of(&json!({ "realm": "poe2" })),
            Ok(Realm::Poe2)
        );
    }

    #[test]
    fn serializes_as_its_lowercase_name() {
        assert_eq!(serde_json::to_value(Realm::Poe2).unwrap(), json!("poe2"));
        assert_eq!(
            serde_json::from_value::<Realm>(json!("xbox")).unwrap(),
            Realm::Xbox
        );
        assert!(serde_json::from_value::<Realm>(json!("PC")).is_err());
    }
}
