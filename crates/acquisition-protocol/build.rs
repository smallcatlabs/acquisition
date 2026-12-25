//! The shared-contract revision: a digest of the two surfaces every
//! frontend shares (C12) — the protocol crate and the store crate — as
//! checked-in sources, injected as `ACQ_CONTRACT_REVISION` (C84, C10).
//! Computed in the protocol crate so both sides of the socket carry it. The
//! daemon's own sources are not inputs: a daemon-only edit moves the daemon
//! artifact, the identity's other half, and nothing else.
//!
//! The lock is an input on purpose: a frontend rebuilt alone after a lock
//! change has new dependencies against an old sibling, and nothing else
//! would see it. The inputs are whole files, not the parts the wire uses,
//! so the revision moves on changes a peer cannot feel: a false mismatch
//! that respawns a daemon is cheap, and a missed contract change is
//! invisible. Features, rustc, profile and target are not inputs; they are
//! the artifact's to tell.
//!
//! The routine and its rule for which files count are `digest.rs`'s, which
//! the search crate's build script includes too.

include!("digest.rs");

fn main() {
    let revision = digest(
        b"acq-contract-revision/1",
        &[
            "Cargo.toml",
            "Cargo.lock",
            "crates/acquisition-protocol/Cargo.toml",
            "crates/acquisition-store/Cargo.toml",
            "crates/acquisition-protocol/src",
            "crates/acquisition-store/src",
        ],
    );
    println!("cargo:rustc-env=ACQ_CONTRACT_REVISION={revision}");
}
