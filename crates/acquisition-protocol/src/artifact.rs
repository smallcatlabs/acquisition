//! The daemon artifact — the executable a daemon runs from — as the
//! bootstrap plane carries it (C84): the file's identity and its hash.
//!
//! An equal identity is the same file; any difference is settled by
//! comparing hashes (the client's `artifact.rs`). It is defined here, on
//! the contract, because both sides must compute the identity the same way
//! for equality to mean anything; the hashing itself is elsewhere, since
//! this crate links serde alone.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// A file as the filesystem identifies it: enough to tell "the same
/// file" from "another file at the same path" without reading it. `dev`
/// and `ino` are the file's id, read from its open handle by whoever
/// identifies it (`acquisition_store::world::file_id`): the device and
/// inode on Unix, the volume serial number and file index on Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileIdentity {
    /// The canonical path, as resolved by whoever opened it.
    pub path: String,
    pub len: u64,
    /// Modification time, nanoseconds since the Unix epoch (0 when the
    /// filesystem reports none).
    pub mtime_ns: u64,
    pub dev: u64,
    pub ino: u64,
}

impl FileIdentity {
    /// The identity of an open file, from its handle's metadata and its
    /// id (`dev`, `ino`); `path` is the canonical path it was opened by.
    /// Whoever hashes the same handle afterwards has hashed exactly this
    /// file.
    pub fn of_open(path: &Path, meta: &std::fs::Metadata, (dev, ino): (u64, u64)) -> FileIdentity {
        let mtime_ns = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
        FileIdentity {
            path: path.to_string_lossy().into_owned(),
            len: meta.len(),
            mtime_ns,
            dev,
            ino,
        }
    }

    /// The same file id with the same length and modification time: the
    /// same file, without reading it.
    pub fn same_file_as(&self, other: &FileIdentity) -> bool {
        self.dev == other.dev
            && self.ino == other.ino
            && self.len == other.len
            && self.mtime_ns == other.mtime_ns
    }
}

/// The daemon's executable as its `hello` reports it: the file identity
/// and the SHA-256 of its bytes, lower-case hex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artifact {
    #[serde(flatten)]
    pub file: FileIdentity,
    pub sha256: String,
}

impl Artifact {
    /// The hash, shortened for prose (the JSON carries it whole).
    pub fn short_hash(&self) -> &str {
        self.sha256.get(..12).unwrap_or(&self.sha256)
    }
}
