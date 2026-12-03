//! The integration tests of the window's rules, one binary (C122): each
//! file under `tests/` is a module here. Every test below runs a window
//! over the seeded world (`acquisition-client/tests/harness/seeded.rs`)
//! through its one function, an ask in and a document out.

mod world;

mod fold;
mod kept;
mod list;
mod stats;
mod update;
