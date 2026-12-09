//! lanes-0, the porter's instrument: rules 1, 3 and 4 of
//! `roadmap/briefs/lanes-design.md` as pure functions (no IO, no clock:
//! time is milliseconds passed in), a server model independent of the
//! client, an exhaustive search of event sequences (question 1 and the
//! timing guards of question 5) and the tightness tables (question 6).

pub mod ladder;
pub mod lane;
pub mod pad;
pub mod policy;
pub mod search;
pub mod server;
pub mod surprise;
pub mod tight;
pub mod when;
pub mod world;
