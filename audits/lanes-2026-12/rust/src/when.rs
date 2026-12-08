//! Rule 3 (the spacing) and the one function that says when a send may
//! start: "the latest of its lane's count, the spacing and the closures in
//! force", with one send in flight per lane and rule 1's wait of a lane no
//! report has reached.

use crate::policy::Ms;

/// Rule 3: no two sends start within `spacing` of each other, whatever
/// their method or route.
pub fn spacing_term(last_start: Option<Ms>, spacing: Ms) -> Option<Ms> {
    last_start.map(|t| t + spacing)
}

/// Everything the decision reads, already reduced to terms.
#[derive(Clone, Copy, Debug, Default)]
pub struct WhenInput {
    pub now: Ms,
    /// The lane has a send in flight.
    pub lane_in_flight: bool,
    /// One send in flight per lane is enforced (a guard question 5 removes).
    pub one_in_flight: bool,
    /// The trial of a closure over this send is in flight.
    pub trial_in_flight: bool,
    pub count: Option<Ms>,
    pub unreached: Option<Ms>,
    pub spacing: Option<Ms>,
    pub closure: Option<Ms>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    At(Ms),
    Blocked,
}

/// When may this send start.
pub fn when_may_start(i: &WhenInput) -> Verdict {
    if (i.one_in_flight && i.lane_in_flight) || i.trial_in_flight {
        return Verdict::Blocked;
    }
    let t = [i.count, i.unreached, i.spacing, i.closure]
        .into_iter()
        .flatten()
        .fold(i.now, Ms::max);
    Verdict::At(t)
}
