//! The integration tests of the window's rules, one binary (C122): each
//! file under `tests/` is a module here. Every test below runs a window
//! over the seeded world (`acquisition-client/tests/harness/seeded.rs`)
//! through its one function, an ask in and a document out.
//!
//! The tests marked ignored state what the build of the rules must
//! hold (`roadmap/briefs/desktop-window-w1.md`): each is whole, and
//! fails today on a body not yet built. The build is done when none is
//! ignored.

mod world;

mod fold;
mod kept;
mod list;
mod update;
