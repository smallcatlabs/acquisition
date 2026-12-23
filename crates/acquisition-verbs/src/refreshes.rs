//! The refreshes of one account a window shows: the round its Update
//! started, and those started elsewhere, by an agent, a terminal or the
//! window before it was started again (C232, a click in the window is a
//! command typed at the terminal; C233, when a window asks the daemon).
//! Each is a [`Round`], so each is read, stopped and ended in one way and
//! in the terminal's sentences.
//!
//! C233, the whole of when a daemon is contacted, by an observation that
//! starts none (C10) but for the click's own door:
//!
//! - at a click: Update's apply, then a look; Stop's cancel;
//! - at a reading that finds a refresh open: each open one read, then a
//!   look, so a second is found while a first is watched;
//! - at a reading that finds none open: a look, where the facts moved
//!   since the last reading of them, which the first always finds.
//!
//! No other reading contacts one, so a window left open never keeps a
//! daemon from its idle exit (C3). The facts are asked, never the intent
//! beside them: a price written moves the intent with no daemon at work,
//! and a look at each would restart an idle daemon's hour.

use acquisition_protocol::job::JobInfo;
use acquisition_protocol::protocol::ListState;
use acquisition_store::Revision;
use serde::Serialize;

use crate::fault::Fault;
use crate::frontend::{Account, Opened};
use crate::refresh::{Round, RoundDocument};

/// The refreshes of one account a window shows (the module doc).
pub struct Refreshes {
    /// The account, and its facts for their revision alone.
    opened: Opened,
    /// The facts as the last reading of them found them.
    seen: Option<Revision>,
    /// The round the last accepted click started.
    own: Option<Round>,
    /// The refreshes a look found, in the order found.
    found: Vec<Round>,
}

/// All a page is handed of a [`Refreshes`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RefreshesDocument {
    /// The round the last accepted click started; absent before one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<RoundDocument>,
    /// The refreshes started elsewhere, in the order found.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<RoundDocument>,
    /// The seconds to the next reading, the soonest any open refresh asks
    /// for; absent while none is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<u64>,
}

impl Account {
    /// The refreshes of this account, none yet known: opened read-only, so
    /// no ask of a frontend waits behind it, and no daemon contacted.
    pub fn refreshes(&self) -> Result<Refreshes, Fault> {
        Ok(Refreshes {
            opened: self.open_read_only()?,
            seen: None,
            own: None,
            found: Vec::new(),
        })
    }
}

/// The open `apply` jobs of `account`, oldest first; none with no daemon.
async fn open_applies(account: &Account) -> Result<Vec<JobInfo>, Fault> {
    let id = account.id()?;
    let Some(mut client) = account.frontend.observe().await? else {
        return Ok(Vec::new());
    };
    let mut open = crate::jobs::every(&mut client, ListState::Open).await?;
    open.retain(|job| job.kind == "apply" && job.account.as_deref() == Some(id));
    open.sort_by_key(|job| job.id);
    Ok(open)
}

impl Refreshes {
    fn shown(&self) -> impl Iterator<Item = &Round> {
        self.own.iter().chain(&self.found)
    }

    fn shown_mut(&mut self) -> impl Iterator<Item = &mut Round> {
        self.own.iter_mut().chain(&mut self.found)
    }

    /// C232 and C233: a click on Update, then a look, whatever came of the
    /// click: the one way in, so no refusal is answered without it. The
    /// look comes last, so it asks the daemon the click started or
    /// replaced. `league` is the realm and the league the window stands in,
    /// or what its surface refuses a click for where it stands in none.
    pub async fn update(&mut self, league: Result<(&str, &str), Fault>) -> Result<(), Fault> {
        self.clicked_then_look(league, false).await
    }

    /// [`Refreshes::update`], its round the first of a refresh to its end
    /// ([`Account::round_to_end`]). No window's Update calls it (#658).
    pub async fn update_to_end(
        &mut self,
        league: Result<(&str, &str), Fault>,
    ) -> Result<(), Fault> {
        self.clicked_then_look(league, true).await
    }

    async fn clicked_then_look(
        &mut self,
        league: Result<(&str, &str), Fault>,
        to_end: bool,
    ) -> Result<(), Fault> {
        let answered = self.clicked(league, to_end).await;
        self.look().await;
        answered
    }

    /// The click alone: a round of the league ([`Account::round`]), the
    /// first of a refresh to its end where `to_end`, or the
    /// surface's refusal where it names none, a round open or not; with
    /// this window's own open, that one and nothing started, as a terminal
    /// runs one command at a time. An accepted click clears the refreshes
    /// that are over.
    async fn clicked(
        &mut self,
        league: Result<(&str, &str), Fault>,
        to_end: bool,
    ) -> Result<(), Fault> {
        let (realm, league) = league?;
        if self.own.as_ref().is_some_and(Round::open) {
            return Ok(());
        }
        let account = &self.opened.account;
        self.own = Some(match to_end {
            true => account.round_to_end(realm, league).await?,
            false => account.round(realm, league).await?,
        });
        self.found.retain(Round::open);
        Ok(())
    }

    /// One reading: each open refresh read ([`Round::read`]), and a look
    /// where one was open or the facts moved since the last reading.
    pub async fn read(&mut self) {
        // before the look, so what lands during it is looked at again
        let facts = self.opened.facts.revision().ok();
        let moved = facts.is_some() && facts != self.seen;
        let watching = self.shown().any(Round::open);
        for round in self.shown_mut() {
            round.read().await;
        }
        if watching || moved {
            self.look().await;
        }
        // whatever the look met: one made again until a daemon answers
        // would be a contact at every reading
        self.seen = facts.or(self.seen);
    }

    /// The account's open refreshes on the daemon's list, each not yet
    /// shown added; one whose daemon stopped under it, that this daemon
    /// goes on with, takes the place of what was shown of it, this window's
    /// own too. No daemon, another build's, or one that does not answer
    /// adds none: nobody asked, so nothing is said.
    async fn look(&mut self) {
        let Ok(open) = open_applies(&self.opened.account).await else {
            return;
        };
        for job in &open {
            let left = |round: &Round| round.unfinished() && round.job_id() == Some(job.id);
            self.own.take_if(|round| left(round));
            self.found.retain(|round| !left(round));
            if !self.shown().any(|round| round.is_of(job.id)) {
                self.found.push(Round::found(&self.opened.account, job));
            }
        }
    }

    /// A click on Stop of job `id` ([`Round::stop`]), the job of any round
    /// of its refresh, since a page can show an earlier one; false, and
    /// nothing contacted, where no refresh shown is of it: a look finds this
    /// account's alone, so none stops another's.
    pub async fn stop(&mut self, id: u64) -> bool {
        match self.shown_mut().find(|round| round.is_of(id)) {
            Some(round) => {
                round.stop().await;
                true
            }
            None => false,
        }
    }

    /// The refresh found as job `id` no longer shown, once it is over; an
    /// open one stands. Nothing is contacted.
    pub fn dismiss(&mut self, id: u64) {
        self.found
            .retain(|round| round.open() || round.job_id() != Some(id));
    }

    /// The refreshes as they stand, all a page is handed ([`Round::document`]).
    pub fn document(&self, spelling: &dyn crate::ways::Spelling) -> RefreshesDocument {
        let said = |round: &Round| round.document(spelling);
        let round = self.own.as_ref().map(said);
        let others: Vec<RoundDocument> = self.found.iter().map(said).collect();
        RefreshesDocument {
            again: round.iter().chain(&others).filter_map(|r| r.again).min(),
            round,
            others,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They stand behind a lock a server's handler holds across its calls,
    /// so they and each call's future move between threads.
    #[test]
    fn the_refreshes_and_their_calls_are_send() {
        fn send<T: Send>(_: &T) {}
        let _ = |refreshes: &mut Refreshes| {
            send(&refreshes.update(Ok(("pc", "Standard"))));
            send(&refreshes.update_to_end(Ok(("pc", "Standard"))));
            send(&refreshes.read());
            send(&refreshes.stop(1));
            send(refreshes);
        };
    }
}
