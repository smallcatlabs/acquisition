//! The frontends' writing door onto the facts (C193, a frontend reads the
//! facts through a type that cannot write them, and its writes of them go
//! through one door in the verbs crate): the one module of the workspace
//! outside the daemon that opens the facts' writer
//! (`acquisition_store::FactsWriter`). A frontend holds the facts as a
//! reader ([`crate::Account::facts`]), whose type has no method that
//! alters the file, and what it needs written is asked for here:
//!
//! - [`make_current`]: the file made where none stands and migrated where
//!   it is older than this build's format, before a read. What the file
//!   is, is the store's to say (`acquisition_store::FactsFile`): the door
//!   asks it and judges no file itself, so a file at this build's format
//!   is left to its reader with no writer opened on it.
//! - [`rebuild`]: the item columns re-extracted from each row's own body
//!   (`acq store rebuild`).
//!
//! A restore writes facts too ([`crate::backup::restore`]). None of these
//! is a daemon job, and none starts a daemon.

use acquisition_store::{FactsFile, FactsWriter};

use crate::fault::Fault;
use crate::frontend::Account;

/// Make `account`'s facts file where none stands, and migrate one older
/// than this build's format, as the writer's open does. A file at this
/// build's format is left as it stands, and one the writer refuses is
/// refused in the writer's words, as found.
pub fn make_current(account: &Account) -> Result<(), Fault> {
    let path = account.facts_path();
    match FactsFile::at(&path).map_err(Fault::Unopened)? {
        FactsFile::Current => Ok(()),
        FactsFile::Refused(why) => Err(Fault::Unopened(why.refusal(&path))),
        FactsFile::Behind(_) => FactsWriter::open(&path).map(drop).map_err(Fault::Unopened),
    }
}

/// Re-extract the item columns of `account`'s facts from each row's own
/// body, and answer how many rows were read.
pub fn rebuild(account: &Account) -> anyhow::Result<usize> {
    let mut facts = FactsWriter::open(&account.facts_path()).map_err(Fault::Unopened)?;
    facts.rebuild()
}
