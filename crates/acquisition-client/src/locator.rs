//! Where `acqd` is: beside the calling executable, and nowhere else.
//!
//! # Rulings held here
//!
//! - **C82** (at most one installation targets a world): [`acqd`] is the
//!   sibling of this process's canonicalised executable, so a symlink on
//!   `PATH` (the shipped CLI's shape) resolves to the installation
//!   directory that holds the daemon. There is no search order: no `PATH`,
//!   no configured path, no daemon embedded in a frontend (C13). A missing
//!   sibling is refused, naming what puts one there.
//!
//! `current_exe()` is documented as platform-specific around symlinks and
//! renames, so the layout is a contract the packaging must meet, checked
//! by `tools/release-smoke.sh`.

use std::fmt;
use std::path::{Path, PathBuf};

/// The daemon executable's file name beside every frontend.
pub const ACQD: &str = if cfg!(windows) { "acqd.exe" } else { "acqd" };

/// No `acqd` beside the executable that wanted one.
#[derive(Debug, Clone)]
pub struct LocateError {
    /// The executable whose sibling was wanted.
    pub exe: PathBuf,
    /// Where the daemon was looked for.
    pub looked_for: PathBuf,
    /// Why the executable itself could not be resolved, when that is the
    /// failure (`current_exe()` or its canonicalisation).
    pub io: Option<String>,
}

impl fmt::Display for LocateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.io {
            Some(io) => write!(
                f,
                "could not resolve this executable ({}) to find the daemon beside it: {io}",
                self.exe.display()
            ),
            None => write!(
                f,
                "no {ACQD} beside {} (looked for {}): Acquisition's installation places the \
                 daemon beside every frontend; in a source tree, `cargo build --workspace` \
                 builds it",
                self.exe.display(),
                self.looked_for.display()
            ),
        }
    }
}

impl std::error::Error for LocateError {}

/// The `acqd` beside `exe`: the file named [`ACQD`] in `exe`'s directory,
/// which must exist. The rule itself, on a path the caller names.
pub fn beside(exe: &Path) -> Result<PathBuf, LocateError> {
    let dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let looked_for = dir.join(ACQD);
    if looked_for.is_file() {
        Ok(looked_for)
    } else {
        Err(LocateError {
            exe: exe.to_path_buf(),
            looked_for,
            io: None,
        })
    }
}

/// The `acqd` beside this process's own executable, canonicalised first
/// (a symlinked CLI resolves to its installation directory).
pub fn acqd() -> Result<PathBuf, LocateError> {
    let exe = std::env::current_exe().map_err(|e| LocateError {
        exe: PathBuf::from("<current_exe>"),
        looked_for: PathBuf::new(),
        io: Some(e.to_string()),
    })?;
    let canonical = acquisition_store::world::canonical(&exe).map_err(|e| LocateError {
        exe: exe.clone(),
        looked_for: PathBuf::new(),
        io: Some(e.to_string()),
    })?;
    beside(&canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C82: the sibling is the rule — the file named `acqd` in the
    /// executable's directory, and nothing else; absent, the error names
    /// the executable, the path looked for, and the build step.
    #[test]
    fn c82_the_daemon_is_the_sibling_named_acqd_or_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().to_path_buf();
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        let exe = dir.join("bin").join("acq");
        std::fs::write(&exe, b"").unwrap();

        let err = beside(&exe).unwrap_err();
        assert_eq!(err.looked_for, dir.join("bin").join(ACQD));
        let text = err.to_string();
        assert!(
            text.contains(&format!("no {ACQD} beside"))
                && text.contains("cargo build --workspace")
                && text.contains(&exe.display().to_string()),
            "{text}"
        );

        // A daemon elsewhere — on a PATH-like directory, one level up —
        // is not found: only the sibling counts.
        std::fs::write(dir.join(ACQD), b"").unwrap();
        assert!(beside(&exe).is_err());
        std::fs::write(dir.join("bin").join(ACQD), b"").unwrap();
        assert_eq!(beside(&exe).unwrap(), dir.join("bin").join(ACQD));
        // A directory named acqd is not the daemon.
        std::fs::remove_file(dir.join("bin").join(ACQD)).unwrap();
        std::fs::create_dir(dir.join("bin").join(ACQD)).unwrap();
        assert!(beside(&exe).is_err());
    }
}
