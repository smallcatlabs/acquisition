//! The frontends' writing door onto the facts (C193, a frontend reads the
//! facts through a type that cannot write them, and its writes of them go
//! through one door in the verbs crate): the one module of this crate
//! that opens the facts' writer (`acquisition_store::FactsWriter`), which
//! the daemon opens for its ingest and no frontend's source may name
//! (`tools/arch-check.sh`, the door grep). A frontend holds the facts as a
//! reader ([`crate::Account::facts`]), whose type has no method that
//! alters the file, and what it needs written is asked for here:
//!
//! - [`make_current`]: the file made where none stands and migrated where
//!   it is older than this build's format, before a read. What the file
//!   is, is the store's to say (`acquisition_store::FactsFile`): the door
//!   asks it and judges no file itself, so a file at this build's format
//!   is left to its reader with no writer opened on it and no lock taken,
//!   and what stands there and is no file is refused as found, never
//!   taken for a file to make.
//! - [`rebuild`]: the item columns re-extracted from each row's own body
//!   (`acq store rebuild`).
//!
//! A restore writes facts too, under the same lock
//! ([`crate::backup::restore`]). None of these is a daemon job, and none
//! starts a daemon.
//!
//! # Where a daemon could be hurt
//!
//! Each write takes the world lock a daemon's start takes
//! (`acquisition_store::world::Lock`, on the account's own root, as a
//! restore does) before it opens the writer, and holds it while it
//! writes, so no daemon starts under it. Where the lock is held by
//! another:
//!
//! - a rebuild is refused, whoever holds it: it rewrites every item row
//!   in one transaction, under which a daemon's ingest of a response
//!   already sent for would wait, and fail if its wait ran out;
//! - a file to be made or migrated asks whether the lock named for this
//!   build is held (`acquisition_store::world::BuildLock`, which a daemon
//!   alone takes, after the world lock). Held, the holder is this build's
//!   daemon, whose own open of the file would make or migrate it exactly
//!   as this one does, the two serialized by SQLite's lock: the door goes
//!   on. Not held, the holder is not known to be one: it may be a daemon
//!   of another build, which would go on writing a format the file no
//!   longer has, a daemon of this build that could not have its build's
//!   lock, or a command that writes the store. Refused, the file left as
//!   found.
//!
//! A refusal is a [`Fault::Held`]. Its words say what a held world lock
//! shows of its holder and no more ([`crate::fault::WorldHeld`]), and its
//! `next` names both ways on: a daemon, if one is running, stopped from
//! the frontend's world, and otherwise the other command left to finish.
//!
//! # Not closed
//!
//! The look at the build's lock is let go before the write it allows, so
//! the world's holder can change between the two. Neither case of that is
//! closed:
//!
//! - In one installation: a daemon of this build stops, and a restore
//!   takes the world lock, between the door's look and its making of a
//!   file that was absent. The door then makes the file under the
//!   restore, which finds a file standing where it had one to put back,
//!   leaves it and names it. The person moves the empty file aside and
//!   restores again; nothing is lost, since a restore writes nothing to
//!   its backup. Closing it would have the restore and the rebuild each
//!   ask a second lock, for a moment few will meet and a harm
//!   that is one retry.
//! - With a second installation: a daemon of this build ends, and one of
//!   another build starts, between the look and the open of the writer.
//!   It starts beside a file being migrated, and would go on writing the
//!   older format. That takes another installation's daemon on this
//!   world, which is one installation's (C82, at most one installation
//!   targets a world).

use acquisition_protocol::CONTRACT_REVISION;
use acquisition_store::world::{BuildLock, Lock, NotTaken, World};
use acquisition_store::{Behind, FactsFile, FactsWriter};

use crate::fault::{FactsWrite, Fault};
use crate::frontend::{Account, Act};

/// Make `account`'s facts file where none stands, and migrate one older
/// than this build's format, as the writer's open does. A file at this
/// build's format is left as it stands, with no lock taken; one the
/// writer refuses, and what stands there and is no file, is refused in
/// the store's words, as found; and one to be made or migrated in a world
/// another holds, who is not known to be this build's daemon, is refused
/// as found ([`Fault::Held`]; the module doc).
pub fn make_current<S>(account: &Account<S>) -> Result<(), Fault> {
    let path = account.facts_path();
    let write = match FactsFile::at(&path).map_err(Fault::Unopened)? {
        FactsFile::Current => return Ok(()),
        FactsFile::Refused(why) => return Err(Fault::Unopened(why.refusal(&path))),
        FactsFile::Behind(Behind::Absent) => FactsWrite::Make,
        FactsFile::Behind(Behind::Empty) => FactsWrite::Fill,
        FactsFile::Behind(Behind::Older { .. }) => FactsWrite::Migrate,
    };
    let unwritten = |e: &dyn std::fmt::Display| {
        Fault::Unopened(anyhow::anyhow!(
            "{e}; the file of {}'s items was {}",
            account.username(),
            match write {
                FactsWrite::Make => "not made",
                _ => "left as found",
            }
        ))
    };
    let world = World::observe_at(&account.frontend.root).map_err(|e| unwritten(&e))?;
    let _held = match Lock::acquire(&world.lock_path()) {
        Ok(held) => Some(held),
        Err(e) => match e.why {
            NotTaken::Unopened { .. } => return Err(unwritten(&e)),
            // this build's daemon holds the world: its open and this one
            // serialize under SQLite's lock, and make the same file
            NotTaken::Held { .. }
                if world
                    .build_lock_path(CONTRACT_REVISION)
                    .is_some_and(|build| BuildLock::held(&build)) =>
            {
                None
            }
            NotTaken::Held { holder } => return Err(held(account, write, holder)),
        },
    };
    FactsWriter::open(&path).map(drop).map_err(Fault::Unopened)
}

/// Re-extract the item columns of `account`'s facts from each row's own
/// body, and answer how many rows were read. Refused, nothing rebuilt,
/// where the world lock is held by anyone ([`Fault::Held`]; the module
/// doc).
pub fn rebuild(account: &Account) -> anyhow::Result<usize> {
    let world = World::observe_at(&account.frontend.root)
        .map_err(|e| anyhow::anyhow!("{e}; nothing was rebuilt"))?;
    let _held = Lock::acquire(&world.lock_path()).map_err(|e| match e.why {
        NotTaken::Unopened { .. } => anyhow::anyhow!("{e}; nothing was rebuilt"),
        NotTaken::Held { holder } => held(account, FactsWrite::Rebuild, holder).into(),
    })?;
    let mut facts = FactsWriter::open(&account.facts_path()).map_err(Fault::Unopened)?;
    facts.rebuild()
}

/// The refusal of `write` on `account`'s facts in a world whose lock was
/// found held (`NotTaken::Held`, by `holder` where it wrote its pid): the
/// one maker of a [`Fault::Held`], the restore's too. A lock that could
/// not be tried has no holder, and is never this fault.
pub(crate) fn held<S>(account: &Account<S>, write: FactsWrite, holder: Option<u32>) -> Fault {
    Fault::Held {
        write,
        username: account.username().to_string(),
        holder,
        next: account.frontend.act(Act::FreeStore),
    }
}
