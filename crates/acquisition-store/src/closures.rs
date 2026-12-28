//! The closures a world keeps on disk (C217), as
//! [`crate::world::World::closures_path`] holds them: the file's one
//! format, its one read and its one write, and the bound an end read is
//! held to.
//!
//! The daemon's ladder (`ladder.rs`) alone writes the file and acts on
//! it. A diagnosis reads it to say what stands where no daemon runs
//! (C243), and neither ends nor changes a closure. A closure on the wire
//! is the protocol crate's type, and each reader makes its own from this
//! one (C1: this crate links neither).
//!
//! Rulings: `decisions/store.md`, `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// C216: the longest closure, in seconds. The help, the MCP's text and
/// the refusals say it in words, which the CLI's
/// `c216_a_closures_trial_and_cap_are_said_from_its_facts` holds it to.
pub const CAP_SECS: u64 = 3600;

/// What made a closure, and so what ends it (the ladder's `next_secs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Cloudflare answered in GGG's place (C129). Over every route.
    Block,
    /// A 429 of GGG's own, or a report of a restriction. Over its lane.
    Limited,
    /// Five sends in a row that failed, answered as failed or not at all
    /// (C190). Over its lane.
    Run,
}

/// One closure, as the file holds it. Times are unix seconds on the
/// daemon's wall clock. Whether its trial is out is no field: the file
/// holds a closure as it stands if no answer comes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closure {
    pub kind: Kind,
    /// The endpoint keys it is over (`stash@<account id>`, C211), the
    /// routes on its lane when it was made. None: every route.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<String>,
    /// When it last closed.
    pub since: i64,
    /// How long it lasts: its rung.
    pub secs: u64,
    /// When one send goes as its trial.
    pub until: i64,
}

/// The whole file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closures {
    #[serde(default)]
    pub closures: Vec<Closure>,
}

impl Closures {
    /// The file at `path`: `None` where there is none, an error in words
    /// where it cannot be read, or its bytes are not the format. A field
    /// this build does not know is read past.
    pub fn read(path: &Path) -> Result<Option<Closures>, String> {
        match std::fs::read_to_string(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("{} could not be read ({error})", path.display())),
            Ok(text) => serde_json::from_str(&text)
                .map(Some)
                .map_err(|error| format!("{} is not readable ({error})", path.display())),
        }
    }

    /// Write the file at `path` whole ([`crate::world::replace_file`]),
    /// or remove it where no closure stands.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        if self.closures.is_empty() {
            return match std::fs::remove_file(path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        crate::world::replace_file(path, &text)
    }
}

/// A closure's end and length as they are held at `now`: an end at most
/// the cap from now, whatever the wall clock did since it was set, and a
/// length at most the cap.
pub fn bounded(until: i64, secs: u64, now: i64) -> (i64, u64) {
    let latest = now.saturating_add(CAP_SECS as i64);
    (until.min(latest), secs.min(CAP_SECS))
}

#[cfg(test)]
#[path = "../unit/tests/closures.rs"]
mod tests;
