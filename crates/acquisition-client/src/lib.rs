//! The client side of the daemon protocol (C1, C12's first surface as a
//! frontend reaches it), which every frontend links: the IPC over tokio,
//! the policy doors, the `acqd` locator and the identity comparison.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! A crate of its own because a client or locator edit must not recompile
//! the daemon, and the GUI and the MCP server need typed failures rather
//! than strings. It links the store for the world: the socket, the log and
//! the root every side reads are one definition there
//! (`acquisition_store::world`).

pub mod artifact;
pub mod client;
mod door;
pub mod endpoint;
// The daemon's own file, compiled here too: a shared source, no crate edge.
#[path = "../../acquisition-daemon/src/frame.rs"]
pub mod frame;
#[cfg(test)]
#[path = "tests/generated.rs"]
mod generated;
pub mod locator;
