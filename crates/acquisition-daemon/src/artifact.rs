//! The daemon's half of the artifact dimension (C84): the executable this
//! process runs from, identified and hashed once at startup, reported in
//! `hello`, the startup identity line in the log and the journal header.
//!
//! The identity's definition is the protocol crate's
//! (`acquisition_protocol::artifact::FileIdentity`), so the client
//! computes the same thing of the sibling it would spawn, and the hashing
//! is the store's (`world::sha256_of_open`), which the client calls too. A
//! daemon that cannot read its own executable does not start: without an
//! artifact no client can use it, and the failure is named in the log
//! rather than discovered as a mismatch.

use acquisition_protocol::artifact::{Artifact, FileIdentity};
use acquisition_store::world::sha256_of_open;
use anyhow::{Context, Result};

/// This process's executable: `current_exe()` canonicalised, opened
/// once, its identity from that handle's metadata and its hash from the
/// same handle — one snapshot. Once per lifetime, at startup.
pub fn of_current_exe() -> Result<Artifact> {
    let exe = std::env::current_exe().context("resolving the daemon's own executable")?;
    let canonical = acquisition_store::world::canonical(&exe)
        .with_context(|| format!("resolving the daemon's executable {}", exe.display()))?;
    let mut handle = std::fs::File::open(&canonical)
        .with_context(|| format!("opening the daemon's executable {}", canonical.display()))?;
    let meta = handle.metadata().with_context(|| {
        format!(
            "identifying the daemon's executable {}",
            canonical.display()
        )
    })?;
    let id = acquisition_store::world::file_id(&handle).with_context(|| {
        format!(
            "identifying the daemon's executable {}",
            canonical.display()
        )
    })?;
    let file = FileIdentity::of_open(&canonical, &meta, id);
    let sha256 = sha256_of_open(&mut handle)
        .with_context(|| format!("hashing the daemon's executable {}", file.path))?;
    Ok(Artifact { file, sha256 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_store::world::sha256_of;
    use std::path::Path;

    /// C84: the daemon's artifact is its own executable — the canonical
    /// path, a 64-hex SHA-256 of exactly that file — and the same file
    /// stat'ed twice is the same identity.
    #[test]
    fn c84_the_artifact_is_this_executable_identified_and_hashed() {
        let artifact = of_current_exe().unwrap();
        let exe = acquisition_store::world::canonical(&std::env::current_exe().unwrap()).unwrap();
        assert_eq!(Path::new(&artifact.file.path), exe.as_path());
        assert_eq!(artifact.sha256.len(), 64);
        assert!(artifact.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(artifact.sha256, sha256_of(&exe).unwrap());
        assert!(artifact.file.same_file_as(&of_current_exe().unwrap().file));
        assert!(artifact.file.len > 0);
        // The digest is SHA-256, checked against the standard's own
        // vector and not against this module's function twice.
        let temp = tempfile::tempdir().unwrap();
        let known = temp.path().join("abc");
        std::fs::write(&known, b"abc").unwrap();
        assert_eq!(
            sha256_of(&known).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
