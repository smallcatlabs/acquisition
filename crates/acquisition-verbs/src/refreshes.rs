//! The refreshes of one account a window shows: the one its last click
//! started, how its last in each other league ended, those it offers, and
//! those started elsewhere, by an agent, a
//! terminal or the window before it was started again (C232, a click in the
//! window is a command typed at the terminal; C233, when a window asks the
//! daemon). Each started is a [`Round`], so each is read, stopped and ended in one way and
//! in the terminal's sentences.
//!
//! The window's own goes on to its end as it is read ([`Round`]), whatever
//! daemon answers for its job: each send passes the daemon's one gate. One
//! found is read and never advanced: what it is a round of is its
//! submitter's to know (C38). The window's own becomes one found once its
//! daemon is gone long enough to end it, and waits for a click once a later
//! daemon takes it up.
//!
//! Which request each click is stands here once ([`Command::request`]). A
//! click whose requests are more than its button says is offered first
//! ([`OfferDocument`]): a map or unique tab with its pages, and a league
//! with nothing old enough for Update. A league's refresh leaves out the
//! pages of its map and unique tabs, which can be thousands, so once it has
//! landed those over a day old are offered too, as one command. An offer is the request and what
//! was said of it, never a plan: its click compiles it again.
//!
//! C233, the whole of when a daemon is contacted, by an observation that
//! starts none (C10) but for the click's own door:
//!
//! - at a click: the refresh it starts, then a look, where one that offers
//!   compiles offline and looks alone; Stop's cancel;
//! - at a reading that finds a refresh open: each open one read, then a
//!   look, so a second is found while a first is watched;
//! - at a reading that finds none open: a look, where the facts moved
//!   since the last reading of them, which the first always finds.
//!
//! No other reading contacts one, so a window left open never keeps a
//! daemon from its idle exit (C3). The facts are asked, never the intent
//! beside them: a price written moves the intent with no daemon at work,
//! and a look at each would restart an idle daemon's hour.

use acquisition_plan::{
    After, FacetWords, PlanError, RefreshPlan, RefreshRequest, RequestWords, Sent,
};
use acquisition_protocol::job::JobInfo;
use acquisition_protocol::protocol::ListState;
use acquisition_protocol::realm::Realm;
use acquisition_store::Revision;
use serde::{Deserialize, Serialize};

use crate::fault::Fault;
use crate::frontend::{Account, Opened};
use crate::refresh::{Requested, Round, RoundDocument, UPDATED_WITHIN};

/// Why the other buttons wait while the window's own refresh is open: a
/// window runs one, as a terminal does.
const ALONE: &str = "One download runs at a time: Update and the Refresh buttons work again when \
                     this one ends or you press Stop.";

/// What a place's own control fetches: the word a page sends back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fetch {
    /// A tab, or one page of a map or unique tab, alone.
    Tab,
    /// A map or unique tab with its pages.
    Pages,
    Character,
}

/// A command a click names, in the league it is asked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command<'a> {
    /// The league whole, what is over a day old: `acq refresh
    /// --older-than 1d`.
    Update,
    /// The league whole, whatever its age: `acq refresh`.
    Download,
    /// The one place whose id is `id`: `acq refresh tabs ID`, with
    /// `--pages`, or `acq refresh characters ID`.
    Place { id: &'a str, fetch: Fetch },
}

impl Command<'_> {
    /// C232 (a click is a command) and C240: the request this command is in
    /// `league` of `realm`, the one its terminal command's words read to.
    pub fn request(&self, realm: Realm, league: &str) -> Result<Requested, Fault> {
        let (id, fetch) = match self {
            Command::Update => return Ok(Requested::whole(realm, league, Some(UPDATED_WITHIN))),
            Command::Download => return Ok(Requested::whole(realm, league, None)),
            Command::Place { id, fetch } => (id, fetch),
        };
        let named = Some(FacetWords {
            ids: Some(vec![id.to_string()]),
            ..FacetWords::default()
        });
        let words = match fetch {
            Fetch::Character => RequestWords {
                characters: named,
                ..RequestWords::default()
            },
            Fetch::Tab | Fetch::Pages => RequestWords {
                tabs: named,
                pages: *fetch == Fetch::Pages,
                ..RequestWords::default()
            },
        };
        let request =
            RefreshRequest::read(words).map_err(|e| Fault::Plan(PlanError::Request(e)))?;
        Ok(Requested {
            request,
            realm,
            league: league.to_string(),
            max_requests: None,
        })
    }
}

/// A click that asks for a refresh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click<'a> {
    /// `command`, in the league named.
    Command {
        realm: &'a str,
        league: &'a str,
        command: Command<'a>,
    },
    /// The offer of this number.
    Offer(u64),
}

/// A refresh offered and not started.
struct Offered {
    number: u64,
    asked: Requested,
    /// Its first round's requests, as it was offered.
    requests: u64,
    says: String,
}

/// An offer, as a page draws it: its words, and the button that sends its
/// number back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OfferDocument {
    pub number: u64,
    pub realm: Realm,
    pub league: String,
    pub requests: u64,
    pub says: String,
    /// The button's words.
    pub button: &'static str,
}

/// The refreshes of one account a window shows (the module doc).
pub struct Refreshes {
    /// The account, and its facts for their revision alone.
    opened: Opened,
    /// The facts as the last reading of them found them.
    seen: Option<Revision>,
    /// The refresh the last accepted click started, by its round in hand.
    own: Option<Round>,
    /// The window's own that are over, each the last of its league, once
    /// a click in another took `own`: an end is read when its league is
    /// next looked at.
    ended: Vec<Round>,
    /// The refreshes a look found, in the order found.
    found: Vec<Round>,
    /// The offers standing, made by the last click that asks for a refresh
    /// and what came of it.
    offered: Vec<Offered>,
    /// The league whose pages are offered once `own` lands: one it
    /// refreshes whole.
    pages_of: Option<(Realm, String)>,
    /// The offers made, so no number is given twice.
    made: u64,
}

/// All a page is handed of a [`Refreshes`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RefreshesDocument {
    /// The refresh the last accepted click started, by its round in hand;
    /// absent before one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<RoundDocument>,
    /// How the window's last refresh of each other league ended.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ended: Vec<RoundDocument>,
    /// The refreshes started elsewhere, in the order found.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<RoundDocument>,
    /// The refreshes offered since the last click.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<OfferDocument>,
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
            ended: Vec::new(),
            found: Vec::new(),
            offered: Vec::new(),
            pages_of: None,
            made: 0,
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
        self.own.iter().chain(&self.ended).chain(&self.found)
    }

    fn shown_mut(&mut self) -> impl Iterator<Item = &mut Round> {
        let over = self.ended.iter_mut();
        self.own.iter_mut().chain(over).chain(&mut self.found)
    }

    /// Whether the window's own refresh is open, which then answers a click
    /// on a league, a place or an offer.
    pub(crate) fn own_open(&self) -> bool {
        self.own.as_ref().is_some_and(Round::open)
    }

    /// C232 and C233: a click that asks for a refresh, then a look, whatever
    /// came of the click: the one way in, so no refusal is answered without
    /// it. The look comes last, so it asks the daemon the click started or
    /// replaced. `click` is an error where its surface refuses it before it
    /// names a league. The answer is whether the click was taken: `false`
    /// where the window's own refresh was open, which answers it.
    pub async fn click(&mut self, click: Result<Click<'_>, Fault>) -> Result<bool, Fault> {
        let answered = self.clicked(click).await;
        self.look().await;
        answered
    }

    /// The click alone. It ends the offers standing, whatever comes of it,
    /// its own included. With this window's own refresh open it is answered
    /// by that one, nothing started or offered, as a terminal runs one
    /// command at a time. One taken clears the refreshes that are over.
    async fn clicked(&mut self, click: Result<Click<'_>, Fault>) -> Result<bool, Fault> {
        let stood = std::mem::take(&mut self.offered);
        let click = click?;
        if self.own_open() {
            return Ok(false);
        }
        let (asked, command, was) = match click {
            Click::Command {
                realm,
                league,
                command,
            } => {
                let realm =
                    crate::frontend::realm(realm).map_err(|e| Fault::Other(anyhow::anyhow!(e)))?;
                (command.request(realm, league)?, Some(command), None)
            }
            Click::Offer(number) => match stood.into_iter().find(|one| one.number == number) {
                Some(offered) => (offered.asked, None, Some(offered.requests)),
                None => {
                    return Err(Fault::Other(anyhow::anyhow!(
                        "this download is offered no more, so the click started nothing: what is \
                         offered now is on the page"
                    )));
                }
            },
        };
        let opened = self.opened.account.open_read_only()?;
        let first = opened.round_requested(&asked, &Sent::default())?;
        let (After::Next(plan) | After::Spent(plan) | After::Done(plan)) = &first;
        let done = matches!(first, After::Done(_));
        let pages = matches!(
            command,
            Some(Command::Place {
                fetch: Fetch::Pages,
                ..
            })
        );
        let moved = was.is_some_and(|was| was != plan.logical_requests);
        let of = (asked.realm, asked.league.clone());
        self.pages_of = None;
        if !done && (pages || moved) {
            let since = was.filter(|_| moved);
            self.offer(asked, plan, since);
            self.retire(&of);
        } else {
            let whole = (command == Some(Command::Update) && done)
                .then(|| Requested::whole(asked.realm, &asked.league, None));
            // read before the round, which takes the store it is read from
            let whole = whole
                .map(|whole| {
                    let first = opened.round_requested(&whole, &Sent::default())?;
                    Ok::<_, Fault>((whole, first))
                })
                .transpose()?;
            let league_whole =
                asked == Requested::whole(asked.realm, &asked.league, asked.request.age());
            let begun = opened.begin(asked, plan).await?;
            self.retire(&of);
            // a spent plan's work is another refresh's, which offers nothing
            self.pages_of = (league_whole && (done || begun.job_id().is_some())).then_some(of);
            self.own = Some(begun);
            if let Some((whole, After::Next(plan))) = whole {
                self.offer(whole, &plan, None);
            }
            self.offer_pages();
        }
        self.found.retain(Round::open);
        Ok(true)
    }

    /// The window's own refresh no longer the last, as a click in the
    /// league `of` is taken: kept as an end where it is another league's.
    fn retire(&mut self, of: &(Realm, String)) {
        self.ended.extend(self.own.take());
        self.ended.retain(|round| !round.is_in(of.0, &of.1));
    }

    /// The pages of a league's map and unique tabs offered, those over a
    /// day old, once the refresh that left them out has landed or had
    /// nothing to fetch. One stopped or failed offers none, and so does
    /// one whose pages cannot be counted, its end standing without them.
    fn offer_pages(&mut self) {
        if self.own_open() {
            return;
        }
        let Some((realm, league)) = self.pages_of.take() else {
            return;
        };
        let lands = |own: &Round| own.job_id().is_none() || own.succeeded();
        if !self.own.as_ref().is_some_and(lands) {
            return;
        }
        let offered = || {
            let opened = self.opened.account.open_read_only().ok()?;
            let update = Requested::whole(realm, &league, Some(UPDATED_WITHIN));
            let first = opened.round_requested(&update, &Sent::default()).ok()?;
            let (After::Next(plan) | After::Spent(plan) | After::Done(plan)) = &first;
            let pages = Requested::of_pages_left_out(plan)?;
            match opened.round_requested(&pages, &Sent::default()).ok()? {
                After::Next(plan) => Some((pages, plan)),
                _ => None,
            }
        };
        if let Some((pages, plan)) = offered() {
            self.offer(pages, &plan, None);
        }
    }

    /// `asked` offered, `plan` its first round; `was` the count it was
    /// offered at before, where that has moved.
    fn offer(&mut self, asked: Requested, plan: &RefreshPlan, was: Option<u64>) {
        self.made += 1;
        let says = crate::words::offered_said(&asked, plan);
        self.offered.push(Offered {
            number: self.made,
            requests: plan.logical_requests,
            says: match was {
                Some(was) => format!(
                    "Nothing was started: this was offered as {}, and has changed since. {says}",
                    crate::words::requests(was)
                ),
                None => says,
            },
            asked,
        });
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
        self.offer_pages();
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
            self.ended.retain(|round| !left(round));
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
        let round = self.own.as_ref().map(|own| RoundDocument {
            alone: own.open().then_some(ALONE),
            ..said(own)
        });
        let ended = self.ended.iter().map(said).collect();
        let others: Vec<RoundDocument> = self.found.iter().map(said).collect();
        let offer = |offered: &Offered| OfferDocument {
            number: offered.number,
            realm: offered.asked.realm,
            league: offered.asked.league.clone(),
            requests: offered.requests,
            says: offered.says.clone(),
            button: "Download",
        };
        RefreshesDocument {
            again: round.iter().chain(&others).filter_map(|r| r.again).min(),
            offers: self.offered.iter().map(offer).collect(),
            round,
            ended,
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
            send(&refreshes.click(Ok(Click::Offer(1))));
            send(&refreshes.read());
            send(&refreshes.stop(1));
            send(refreshes);
        };
    }
}
