//! The integration tests of the desktop program, one binary (C122): each
//! file under `tests/` is a module here, so the shared modules and the
//! crate's own dependencies are compiled and linked once.

mod harness;

mod browser;
mod first;
mod launch;
mod login;
mod refused;
mod served;
mod update;
mod window;
