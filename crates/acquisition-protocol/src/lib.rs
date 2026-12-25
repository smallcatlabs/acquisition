//! The daemon's contract as a frontend sees it (C12's first surface), with
//! nothing in it that can change for a client-side reason: the wire
//! ([`protocol`]: `Request`/`Response`, the bootstrap plane, `ErrorKind`,
//! `Quote`, the frame bound), the job model ([`job`]), the job vocabulary
//! ([`realm`]), the status documents the daemon reports ([`status`]), the
//! provider names and which provider this process wants ([`provider`]),
//! the daemon artifact's identity as `hello` carries it ([`artifact`]),
//! and the shared-contract revision the handshake compares
//! ([`CONTRACT_REVISION`], computed by `build.rs`; C84). Both sides of the
//! socket link this crate; the IPC that carries the frames does not live
//! here — the client and the daemon each own theirs — so this crate links
//! serde and serde_json and nothing else, and `tools/arch-check.sh`
//! refuses more.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

// The lint ratchet (C47, "Panics are for broken internal invariants
// only"): the wire crate's production code panics on nothing external — a
// malformed frame or document is a structured error. Tests may unwrap;
// `build.rs` is a separate target the attribute does not reach, and
// panics on purpose.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

/// An enum that goes by one word per variant, on the wire and in print:
/// each variant's word is given once, beside it.
macro_rules! wire_words {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$of_variant:meta])* $variant:ident = $word:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub enum $name {
            $( $(#[$of_variant])* #[serde(rename = $word)] $variant, )+
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: [$name; [$($word),+].len()] = [$($name::$variant),+];

            /// The variant's word, the wire's.
            pub fn as_str(self) -> &'static str {
                match self {
                    $( $name::$variant => $word, )+
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub mod artifact;
pub mod job;
pub mod protocol;
pub mod provider;
pub mod realm;
pub mod status;

/// The package version, which moves only at a release, so the handshake
/// never compares it: it compares [`CONTRACT_REVISION`] and the daemon
/// artifact (C84).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The shared-contract revision (C84): twelve hex digits of the digest
/// `build.rs` computes, whose doc says what it covers and why. Written
/// into the send journal
/// header and the daemon's startup line beside the artifact hash: the
/// rails verify behavior, these are the two values that say *which code*
/// behaved; a run record maps them to HEAD.
pub const CONTRACT_REVISION: &str = env!("ACQ_CONTRACT_REVISION");

/// `<version> (contract <revision>)`: what `acq --version` prints and
/// what the versioned status documents carry as `version`. The handshake
/// compares the parts — [`CONTRACT_REVISION`] and the artifact — not this
/// string (C10, C84). Both binaries link this crate, so a client whose
/// contract sources differ from the daemon's finds it stale and — being
/// a use verb of the interactive CLI — replaces it (kill-and-respawn is
/// the whole migration mechanism). The structured form is
/// `acq version --json`.
pub const VERSION_WITH_CONTRACT: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (contract ",
    env!("ACQ_CONTRACT_REVISION"),
    ")"
);
