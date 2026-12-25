//! The build a basis names (C98): a digest of the sources an answer is
//! computed by, injected as `ACQ_SEARCH_BUILD` (`corpus.rs`,
//! `Basis::build`). Two builds that could answer one request differently
//! carry different names, so a token is refused across them and a route
//! read back reports both counts.
//!
//! Inputs, whole files as the contract revision's are (C84; the routine is
//! the protocol crate's `digest.rs`, included, and which files of a
//! directory it takes is its rule): this crate and every workspace crate it
//! links — the planner resolves the price a query reads, the store's read
//! fixes the order a continuation's place is a place in, and the protocol
//! crate is how the planner reads a realm — and the root manifest and the
//! lock, for the dependencies, their features and the matcher. Any edit to
//! one is another build, and a false one costs a search asked again from
//! its start. Features, rustc, profile and target are not inputs: a debug
//! and a release build of one tree answer alike and share the name.

include!("../acquisition-protocol/digest.rs");

pub(crate) const DOMAIN: &[u8] = b"acq-search-build/1";

pub(crate) const INPUTS: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "crates/acquisition-search/Cargo.toml",
    "crates/acquisition-search/src",
    "crates/acquisition-search/reference",
    "crates/acquisition-plan/Cargo.toml",
    "crates/acquisition-plan/src",
    "crates/acquisition-plan/reference",
    "crates/acquisition-store/Cargo.toml",
    "crates/acquisition-store/src",
    "crates/acquisition-protocol/Cargo.toml",
    "crates/acquisition-protocol/src",
];

fn main() {
    let build = digest(DOMAIN, INPUTS);
    println!("cargo:rustc-env=ACQ_SEARCH_BUILD={build}");
}
