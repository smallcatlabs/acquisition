//! The world (C83; C1: "the store holds … the world (root, locks, socket
//! name)"): pure path functions, the two lock files and a file's id and
//! digest (C84), no IPC. A world is a canonical, provider-neutral store
//! root — `ACQ_STORE_DIR` or the platform data directory, canonicalised
//! — above the `<provider>/` directories the store keeps facts, intent
//! and `daemon.db` in. Every
//! side of the socket computes the same paths from the same environment:
//! the daemon (`acquisition-daemon`) to create, lock and write, the
//! client (`acquisition-client`) to compare the world a daemon reports
//! with its own and to read the log after a failed spawn, the frontends
//! to print them.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C83** (a world is a canonical root):
//!   - **The root.** [`intended_root`] is the path the environment names:
//!     `ACQ_STORE_DIR` (a relative value made absolute against the current
//!     directory, so the same spelling crosses into a spawned `acqd`), else
//!     the build's default ([`default_root`]; C88): the platform data
//!     directory's `store` in a released build, `target/dev-world` of its
//!     own tree in a development build — the base [`store_dir`] has
//!     always put the provider directories under. [`World::create`] is the
//!     use path: it creates the root (mode 0700 on Unix) and canonicalises
//!     it; [`World::observe`] is the observation path: it canonicalises
//!     what exists and creates nothing, so a missing root is an absent
//!     world, never a new one; the use path sets the root to mode 0700 on
//!     every start, not only when it creates it, and refuses if it cannot
//!     (a root that drifted, or was made before this rule, is brought to
//!     the documented state).
//!     `fs::canonicalize` is what makes two spellings of one directory one
//!     world — a symlinked data directory, macOS's `/var` and
//!     `/private/var` — and what a daemon reports in `hello` (`world`),
//!     which a client compares with its own before any other dimension. A
//!     root that is not valid UTF-8 is refused rather than carried lossily:
//!     the name crosses the wire as a string, and two distinct byte paths
//!     must never read as one world.
//!   - **The world lock.** [`World::lock_path`] is `<root>/daemon.lock`;
//!     [`Lock::acquire`] takes an exclusive advisory lock on it (`flock`,
//!     through `std::fs::File::try_lock`) and writes the holder's pid into
//!     the file; the lock lives as long as the [`Lock`] — the daemon keeps
//!     it for its lifetime, and the kernel releases it however the process
//!     ends. A second daemon on the root fails to acquire, reads the pid,
//!     and refuses to start naming the holder ([`LockError`]). This is what
//!     makes C6's "one daemon per store directory" structure rather than a
//!     sentence: two daemons on one `daemon.db` would each restore and run
//!     the same queue.
//!   - **The real-mode lock** (C132, below). [`real_mode_lock_path`] is
//!     `ggg.lock` in a private `run` directory of the user's own data
//!     directory, under the home the system records for this OS user —
//!     `pw_dir` from the password database on Unix, the process token's
//!     profile directory on Windows — and never a variable:
//!     `~/Library/Application Support/com.smallcatlabs.acq/run` on macOS,
//!     `~/.local/share/acq/run` on Linux,
//!     `<profile>\AppData\Local\smallcatlabs\acq\run` on Windows. `run` is
//!     held to [`private_dir`]'s checks (made 0700 in the creating call, no
//!     symlink, this user's, exactly 0700 or restored or refused). Every
//!     real-mode daemon takes it whatever its root and whatever its
//!     environment, so two live-test roots, or a terminal and a cron job
//!     with different `TMPDIR` or `XDG_RUNTIME_DIR`, cannot make two GGG
//!     gates (C31's Cloudflare bound is per-process state). Per user, not
//!     per machine: another OS user, another mount namespace or sandbox
//!     (each its own home), the C++ Acquisition and other machines behind
//!     the same address are outside it — C31 names them as external
//!     concurrency. A home that cannot hold it (no
//!     entry, no directory, a `run` refused, a lock the filesystem refuses)
//!     is no real-mode daemon, refused by name; there is no fallback. The
//!     mock never takes it.
//!   - **Durable state in the world.** `daemon.db` (`jobs::daemon_db_path`)
//!     and the rails state ([`World::rails_state_path`]:
//!     `<root>/<provider>/rails.json`) live beside the account files, where
//!     a reboot cannot clear them, and so does `user.db`
//!     ([`crate::user::user_path`]), the world's user-scoped intent
//!     (C167).
//!   - **Diagnostics elsewhere, bounded.** The daemon log and the default
//!     send journal live under [`log_base_dir`] — `ACQ_LOG_DIR`, else the
//!     platform's log directory (`~/Library/Logs/acq` on
//!     macOS, the XDG state directory's `log` on Linux), a development
//!     build's being `target/dev-logs` of its tree — one subdirectory
//!     per world ([`World::id`], twelve hex digits of the canonical root's
//!     SHA-256, beside a `world` file naming the root for a human browsing
//!     there) and provider: [`World::log_path`] is
//!     `<base>/<id>/<provider>/daemon.log`, [`World::journal_path`]
//!     `<base>/<id>/<provider>/sends.jsonl`. They are append-only and
//!     never durable state; the daemon bounds them (rotated once at its
//!     start past a cap — the mechanism and the size are the daemon's,
//!     `daemon/start.rs`). `ACQ_JOURNAL` still overrides the journal — a live run
//!     points it into its evidence directory, where the ledger cites it —
//!     and `0` disables it (`rails.rs`).
//!   - **The socket.** [`World::socket_path`] is `<runtime>/<id>.sock` —
//!     the world's twelve-hex id in the private per-user runtime directory.
//!     Nothing chooses it by hand, and two spellings
//!     of one root reach one socket because the id is the canonical root's. Short under the platform's defaults: the
//!     runtime directory is `$XDG_RUNTIME_DIR` (`/run/user/<uid>`) or
//!     macOS's fixed-shape `$TMPDIR`, so the whole path is about 75 bytes
//!     under the macOS fallback — but both variables are the
//!     environment's, so the derivation ([`World::socket_path_under`])
//!     refuses by name a path over [`SOCKET_PATH_MAX`] or one that is not
//!     valid UTF-8 (the socket is named in every report; Linux permits
//!     other bytes in `XDG_RUNTIME_DIR`), rather than leaving the first to
//!     `bind`'s `ENAMETOOLONG` and the second to a report that cannot be
//!     built. The daemon creates the runtime directory
//!     ([`app_runtime_dir`]) before it binds; a client only verifies it
//!     ([`existing_private_dir`]: this user's, 0700, no symlink) before it
//!     connects, so a socket in a directory another user made is never
//!     used, and an observation creates nothing — no runtime directory yet
//!     is no daemon yet. A world that does not exist has no socket: a use
//!     door creates the root first, an observer reports absence.
//! - **C112** (the endpoint derives from the world): on Unix the arm is
//!   the socket under C83 above, in the private per-user runtime directory
//!   a client verifies before it connects; the Windows arm is a named pipe
//!   under a user-only ACL whose server's process user a client checks:
//!   - **The endpoint** is a named pipe, not a socket (C112;
//!     [`World::socket_path`], `world_windows`).
//!   - **The runtime directory** is `%TEMP%\acq` — per user, under the
//!     profile — and is not made by the daemon: the endpoint is a pipe and the
//!     real-mode lock is in the profile's `AppData\Local` (C132), its
//!     profile directory read from the process token
//!     (`world_windows::profile_dir`); the owner and mode checks of
//!     [`private_dir`] are Unix-only.
//!   - **The locks** are `std`'s file locks, which on Windows are mandatory:
//!     the holder's pid is written to `<lock>.pid` beside each lock as well,
//!     where [`Lock::holder`] reads it.
//!   - **The root** is canonicalised without the verbatim `\\?\` prefix
//!     where a plain spelling exists, so the name a user types is the name
//!     `hello` carries and the id hashes.
//!   - **Every reported path** is spelled the same way ([`canonical`]), and
//!     a file's id ([`file_id`]) is its volume serial number and file
//!     index, read from the open handle.
//! - **C132** (the real-mode lock's path): the real-mode lock under C83
//!   above.
//! - **C193** (a frontend reads the facts through a type that cannot
//!   write them): the lock a daemon holds for its build ([`BuildLock`],
//!   [`World::build_lock_path`]), which a frontend's writing door looks
//!   at, and never takes, to tell this build's daemon from any other
//!   holder of the world.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use directories::{BaseDirs, ProjectDirs};
use sha2::{Digest, Sha256};

/// The `directories` identity every platform path derives from.
const QUALIFIER: &str = "com";
const ORGANIZATION: &str = "smallcatlabs";
const APPLICATION: &str = "acq";

fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
}

/// The world's root before canonicalisation: `ACQ_STORE_DIR` made
/// absolute, else the build's default ([`default_root`]). What
/// [`store_dir`] has always put the provider directories under; the
/// daemon and the frontends read the same value.
pub fn intended_root() -> PathBuf {
    match std::env::var_os("ACQ_STORE_DIR") {
        Some(d) => absolute(Path::new(&d)),
        None => default_root(),
    }
}

/// The root a world has when `ACQ_STORE_DIR` names none (C88, the build
/// decides its world). A released build's is the platform data
/// directory's `store` (or `store` under the current directory with no
/// home at all — a bare service account), made absolute. A development
/// build's is `target/dev-world` of the tree it was compiled in, fixed
/// at compile time: a build that has not passed a release's gate opens
/// no user's store unless someone names it, and two trees are two
/// worlds.
pub fn default_root() -> PathBuf {
    if !RELEASED {
        return development_dir("dev-world");
    }
    absolute(
        &project_dirs()
            .map(|p| p.data_dir().join("store"))
            .unwrap_or_else(|| PathBuf::from("store")),
    )
}

/// Whether this build is a released one (C88): the stamp the protocol
/// crate reads for its default provider
/// (`acquisition_protocol::provider::RELEASED`), read here too because
/// neither crate links the other (C1).
const RELEASED: bool = option_env!("ACQ_RELEASE_BUILD").is_some();

/// `name` under `target/` of the workspace this crate was compiled in:
/// where a development build keeps what a released one keeps in its
/// user's directories. This crate's manifest is two levels below the
/// workspace's.
fn development_dir(name: &str) -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest.ancestors().nth(2).unwrap_or(manifest);
    workspace.join("target").join(name)
}

/// `path` made absolute against the current directory, lexically —
/// nothing is resolved or created.
fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    match std::env::current_dir() {
        Ok(cwd) => cwd.join(path),
        Err(_) => path.to_path_buf(),
    }
}

/// The provider's store directory: `<intended root>/<provider>`, the
/// path the daemon writes under and the frontends read; not
/// canonicalised (a read needs no world). One directory per provider so
/// mock data never mixes with real.
pub fn store_dir(provider: &str) -> PathBuf {
    intended_root().join(provider)
}

/// Why a world could not be resolved: the path the environment named
/// and what went wrong with it.
#[derive(Debug, Clone)]
pub struct WorldError {
    pub intended: PathBuf,
    pub io: String,
    /// True when the root does not exist and this was an observation,
    /// which creates nothing.
    pub absent: bool,
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.absent {
            write!(
                f,
                "no world at {} (the store root does not exist; a job command creates it)",
                self.intended.display()
            )
        } else {
            write!(
                f,
                "could not resolve the store root {}: {}",
                self.intended.display(),
                self.io
            )
        }
    }
}

impl std::error::Error for WorldError {}

/// A world: a canonical store root. Constructed only by [`World::create`]
/// (the use path) or [`World::observe`] (creates nothing), so a `World`
/// in hand is a directory that exists, named the one way the OS names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    root: PathBuf,
    /// The root as a string: exact, since a root is valid UTF-8 by
    /// construction.
    name: String,
}

impl World {
    /// The use path (C83): create the intended root if it is missing,
    /// set it to mode 0700 on Unix every time (the store holds intent and
    /// `daemon.db`; a root that drifted is brought back to that state),
    /// then canonicalise it. A failure to create or to set the mode is a
    /// refusal, never ignored.
    pub fn create() -> Result<World, WorldError> {
        Self::create_at(&intended_root())
    }

    /// C147, a door takes the world it acts on: [`World::create`] at a
    /// root the caller names (made absolute against the current
    /// directory) rather than the one the environment names.
    pub fn create_at(root: &Path) -> Result<World, WorldError> {
        let intended = absolute(root);
        let failed = |io: std::io::Error| WorldError {
            intended: intended.clone(),
            io: io.to_string(),
            absent: false,
        };
        if !intended.is_dir() {
            std::fs::create_dir_all(&intended).map_err(failed)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&intended, std::fs::Permissions::from_mode(0o700))
                .map_err(failed)?;
        }
        Self::canonical(intended)
    }

    /// The observation path (C83): the world as it exists, or an error
    /// saying it does not — nothing is created.
    pub fn observe() -> Result<World, WorldError> {
        Self::observe_at(&intended_root())
    }

    /// C147, a door takes the world it acts on: [`World::observe`] at a
    /// root the caller names (made absolute against the current
    /// directory) — a daemon, a frontend or a test that names its world
    /// rather than reading the environment's. Creates nothing.
    pub fn observe_at(root: &Path) -> Result<World, WorldError> {
        let intended = absolute(root);
        if !intended.exists() {
            return Err(WorldError {
                intended,
                io: "not found".into(),
                absent: true,
            });
        }
        Self::canonical(intended)
    }

    fn canonical(intended: PathBuf) -> Result<World, WorldError> {
        let root = intended.canonicalize().map_err(|e| WorldError {
            intended: intended.clone(),
            io: e.to_string(),
            absent: e.kind() == std::io::ErrorKind::NotFound,
        })?;
        let root = without_verbatim_prefix(root);
        if !root.is_dir() {
            return Err(WorldError {
                intended,
                io: "not a directory".into(),
                absent: false,
            });
        }
        let Some(name) = root.to_str().map(str::to_string) else {
            return Err(WorldError {
                intended,
                io: "the store root is not valid UTF-8; it names the world on the wire and must be"
                    .into(),
                absent: false,
            });
        };
        Ok(World { root, name })
    }

    /// The canonical root: what `hello` carries and a client compares.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The root as `hello` carries it: exact, since a root is valid UTF-8
    /// by construction.
    pub fn name(&self) -> String {
        self.name.clone()
    }

    /// Twelve hex digits of the SHA-256 of the canonical root's exact
    /// bytes: the world's short id, which names its subdirectory under the
    /// log base directory and its socket.
    pub fn id(&self) -> String {
        let digest = Sha256::digest(self.name.as_bytes());
        digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
    }

    /// `<root>/<provider>`: the provider's directory in this world,
    /// where the account files, `accounts.json`, `daemon.db` and the
    /// rails state live.
    pub fn provider_dir(&self, provider: &str) -> PathBuf {
        self.root.join(provider)
    }

    /// `<root>/daemon.lock`: the world lock's file.
    pub fn lock_path(&self) -> PathBuf {
        self.root.join("daemon.lock")
    }

    /// C193 (a frontend reads the facts through a type that cannot write
    /// them): `<root>/daemon.<build>.lock`, the file of the lock a daemon
    /// holds for its build ([`BuildLock`]). `build` is the word that says
    /// which build it is, a contract revision (the daemon and the verbs
    /// give theirs; the store links neither and knows only the form,
    /// `build_named`). `None` for a word of any other form: the name is
    /// made and then read back, so this makes no name the clean-up would
    /// not know for a build's ([`World::forget_other_builds`]), and the
    /// clean-up knows none this could not have made.
    pub fn build_lock_path(&self, build: &str) -> Option<PathBuf> {
        let name = format!("daemon.{build}.lock");
        (build_named(&name) == Some(build)).then(|| self.root.join(name))
    }

    /// C193: remove from this world every build's lock file but
    /// `build`'s, each the leaving of a daemon of another build that no
    /// longer runs. For a daemon that holds the world lock, under which
    /// no other daemon runs here. Only a name [`World::build_lock_path`]
    /// could have made is a build's: any other file is someone else's,
    /// whatever it is called, and stays with what it holds. A file that
    /// cannot be removed is left, and nothing is said of it: it is held
    /// by no one, so no reader of another build is misled by it.
    pub fn forget_other_builds(&self, build: &str) {
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name
                .to_str()
                .and_then(build_named)
                .is_some_and(|other| other != build)
            {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    /// `<root>/<provider>/rails.json`: the refresh-failed marks, durable
    /// in the world, in the format [`RailsState`] owns (`rails.rs` reads
    /// and writes it).
    pub fn rails_state_path(&self, provider: &str) -> PathBuf {
        self.provider_dir(provider).join("rails.json")
    }

    /// `<root>/<provider>/closures.json`: the closures,
    /// each saying whether its trial is out (C217), beside the rails
    /// state. Its format is the daemon's ladder's (`ladder.rs`), which
    /// alone reads and writes it; no verb does.
    pub fn closures_path(&self, provider: &str) -> PathBuf {
        self.provider_dir(provider).join("closures.json")
    }

    /// `<log base>/<id>/<provider>`: where this world's diagnostics for
    /// one provider live.
    pub fn log_dir(&self, provider: &str) -> PathBuf {
        log_base_dir().join(self.id()).join(provider)
    }

    /// The daemon log: `<log dir>/daemon.log`.
    pub fn log_path(&self, provider: &str) -> PathBuf {
        self.log_dir(provider).join("daemon.log")
    }

    /// The default send journal: `<log dir>/sends.jsonl` (`ACQ_JOURNAL`
    /// overrides it; `0` disables it — read in `rails.rs`).
    pub fn journal_path(&self, provider: &str) -> PathBuf {
        self.log_dir(provider).join("sends.jsonl")
    }

    /// `<log base>/<id>/world`: a file naming this world's root, written
    /// by the daemon beside its logs so a person browsing the log
    /// directory can tell the hashed subdirectories apart.
    pub fn log_marker_path(&self) -> PathBuf {
        log_base_dir().join(self.id()).join("world")
    }

    /// `<id>.sock`: the socket's file name, derived from the canonical
    /// root and nothing else.
    pub fn socket_name(&self) -> String {
        format!("{}.sock", self.id())
    }

    /// The socket this world's daemon listens on and its clients connect
    /// to (C83): [`socket_name`](Self::socket_name) in the private
    /// per-user runtime directory, which must be nameable
    /// ([`Self::socket_path_under`]: valid UTF-8, under the cap) and must
    /// already exist and be this user's ([`existing_private_dir`]) —
    /// nothing is created here, so an observer that finds no runtime
    /// directory finds no daemon (`NotFound`), and a socket in a directory
    /// someone else made is never used. The daemon makes the directory
    /// first ([`app_runtime_dir`]).
    #[cfg(unix)]
    pub fn socket_path(&self) -> std::io::Result<PathBuf> {
        let runtime = runtime_dir_path();
        let path = self.socket_path_under(&runtime)?;
        existing_private_dir(&runtime)?;
        Ok(path)
    }

    /// The Windows arm (C112): the named pipe
    /// `\\.\pipe\acq-<SID>-<world id>` — this user's SID and this
    /// world's id, so two users on one world and two worlds of one user
    /// never meet (`world_windows`). A pipe has no directory to verify;
    /// its privacy is its DACL and the client's check of the server.
    #[cfg(windows)]
    pub fn socket_path(&self) -> std::io::Result<PathBuf> {
        let sid = crate::world_windows::current_user_sid()?;
        Ok(PathBuf::from(format!(r"\\.\pipe\acq-{sid}-{}", self.id())))
    }

    /// The pure derivation: this world's socket under `runtime`, refused
    /// by name when the path is not valid UTF-8 (it names the socket in
    /// every report, on the wire as a string — a runtime directory the
    /// environment names in other bytes cannot) or longer than
    /// [`SOCKET_PATH_MAX`]. Nothing is looked at or created.
    pub fn socket_path_under(&self, runtime: &Path) -> std::io::Result<PathBuf> {
        let path = runtime.join(self.socket_name());
        if path.to_str().is_none() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "the runtime directory {} is not valid UTF-8 (XDG_RUNTIME_DIR or TMPDIR); it names the socket in every report and must be",
                    runtime.display()
                ),
            ));
        }
        let len = path.as_os_str().len();
        if len > SOCKET_PATH_MAX {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "the socket path {} is {len} bytes; a Unix socket path may be at most {SOCKET_PATH_MAX} (the runtime directory is too deep)",
                    path.display()
                ),
            ));
        }
        Ok(path)
    }
}

/// The longest path a Unix socket may have: `sun_path` is 104 bytes on
/// macOS including its terminator (108 on Linux), so 103 is the bound
/// that holds on both. [`World::socket_path`] refuses a longer one by
/// name instead of letting `bind` fail with `ENAMETOOLONG`.
pub const SOCKET_PATH_MAX: usize = 103;

/// Where this application's private per-user runtime directory is,
/// computed and not touched: `$XDG_RUNTIME_DIR/acq` where the platform
/// provides that directory (Linux; it is per user by the XDG spec), else
/// `<temp dir>/acq-<uid>` — the temp directory is shared on Linux
/// (`/tmp`) and per user on macOS (`$TMPDIR`), and the uid in the name
/// keeps the fallback per user either way.
fn runtime_dir_path() -> PathBuf {
    match BaseDirs::new().and_then(|b| b.runtime_dir().map(Path::to_path_buf)) {
        Some(runtime) => runtime.join("acq"),
        // Windows: `%TEMP%` is under the user's profile, per user by
        // construction; it holds nothing the daemon makes — C112 puts the
        // endpoint in the pipe namespace, and C132 the real-mode lock in
        // the profile's `AppData\Local`.
        None if cfg!(windows) => std::env::temp_dir().join("acq"),
        None => std::env::temp_dir().join(format!("acq-{}", current_uid())),
    }
}

/// `\\?\C:\…` as `C:\…` and `\\?\UNC\server\share` as
/// `\\server\share` (Windows; elsewhere the path as given):
/// `canonicalize` returns the verbatim form, and the world's name — what
/// `hello` carries, what the id hashes, what every report prints — is the
/// form a user types. A verbatim path with no plain spelling (a component
/// the plain form cannot carry) stays verbatim.
fn without_verbatim_prefix(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let plain = match path.components().next() {
            Some(Component::Prefix(p)) => match p.kind() {
                Prefix::VerbatimDisk(_) => path.to_str().map(|s| s[4..].to_string()),
                Prefix::VerbatimUNC(..) => path.to_str().map(|s| format!(r"\\{}", &s[8..])),
                _ => None,
            },
            _ => None,
        };
        if let Some(plain) = plain
            && plain.len() < 260
            && !plain.split('\\').any(|c| c == "." || c == "..")
        {
            return PathBuf::from(plain);
        }
    }
    path
}

/// `path` canonicalised, in the form a user types
/// (`without_verbatim_prefix`): the spelling of every path a report
/// prints — the world's root, the daemon's executable, the sibling it is
/// judged against.
pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    Ok(without_verbatim_prefix(path.canonicalize()?))
}

/// The id of an open file, which `FileIdentity` (the protocol crate)
/// carries as `dev` and `ino` (C84): the device and inode on Unix, the
/// volume serial number and file index on Windows — so a copy is another
/// file on both, however its length and modification time compare.
pub fn file_id(file: &File) -> std::io::Result<(u64, u64)> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = file.metadata()?;
        Ok((meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    {
        crate::world_windows::file_id(file)
    }
}

/// The SHA-256 of the file at `path`, lower-case hex: the digest
/// `Artifact` (the protocol crate) carries (C84), which the daemon takes
/// of its own executable and a client of the sibling it would spawn.
pub fn sha256_of(path: &Path) -> std::io::Result<String> {
    sha256_of_open(&mut File::open(path)?)
}

/// [`sha256_of`] of an open file, read in chunks from its start, so the
/// bytes hashed are the handle's whose identity was taken.
pub fn sha256_of_open(file: &mut File) -> std::io::Result<String> {
    use std::io::Seek as _;
    file.seek(std::io::SeekFrom::Start(0))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// This application's private per-user runtime directory
/// (`runtime_dir_path`), created on demand and verified on every use.
/// Holds every world's socket on Unix (C112); the daemon does not make
/// it on Windows, where the endpoint is a pipe; never the real-mode lock, which lives in
/// the user's data directory ([`real_mode_lock_path`], C132). [`private_dir`]
/// does the creating and the checking; the daemon calls this before it
/// binds, a client never creates it ([`World::socket_path`]).
pub fn app_runtime_dir() -> std::io::Result<PathBuf> {
    let runtime = runtime_dir_path();
    // Nameable before it is made: a runtime directory in other bytes
    // could not name a socket in any report.
    if runtime.to_str().is_none() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "the runtime directory {} is not valid UTF-8 (XDG_RUNTIME_DIR or TMPDIR); it names the socket in every report and must be",
                runtime.display()
            ),
        ));
    }
    private_dir(&runtime)
}

/// The calling user's uid (Unix); 0 elsewhere, where the checks below
/// are not made.
fn current_uid() -> u32 {
    #[cfg(unix)]
    {
        // SAFETY: getuid has no preconditions and cannot fail.
        unsafe { libc::getuid() }
    }
    #[cfg(not(unix))]
    {
        0
    }
}

/// A directory private to this user at `path`: created with mode 0700
/// in the creating call if missing (its parent must exist: the runtime
/// or temp directory, or the data directory the real-mode lock's `run`
/// sits in); refused if it is a symlink or not a directory,
/// if another user owns it, or if its mode is not exactly 0700 and
/// cannot be made so — the pre-creation attack on a shared temp
/// directory, where a path the attacker made first, or made loose
/// between creation and a later chmod, would be used as ours. On a
/// non-Unix platform only the existence check
/// is made. The checks after creation, never the create, are what hold
/// that attack, so a create that meets AlreadyExists is not refused: it
/// is two of our own starts at once (a cold CI runner's first tests),
/// and the directory the other made is checked as made. Every other
/// create error is a refusal.
pub fn private_dir(path: &Path) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    if let Err(e) = std::fs::symlink_metadata(path)
        && e.kind() == ErrorKind::NotFound
    {
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(path) {
            Ok(()) => {}
            // two of our own starts at once: the other made it first, and
            // the checks below hold it as they hold any directory found
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(Error::new(
                    e.kind(),
                    format!(
                        "could not create the private directory {}: {e}",
                        path.display()
                    ),
                ));
            }
        }
    }
    existing_private_dir(path)
}

/// [`private_dir`]'s checks alone, on a directory that must already
/// exist: a missing one is `NotFound`, nothing is created. What a client
/// uses before it connects to a socket in the runtime directory.
pub fn existing_private_dir(path: &Path) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    match std::fs::symlink_metadata(path) {
        Err(e) => return Err(e),
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{} is a symlink; a private directory must be a plain directory this user made",
                    path.display()
                ),
            ));
        }
        Ok(meta) if !meta.is_dir() => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("{} exists and is not a directory", path.display()),
            ));
        }
        Ok(_) => {}
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let meta = std::fs::symlink_metadata(path)?;
        let uid = current_uid();
        if meta.uid() != uid {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                format!(
                    "{} is owned by uid {}, not this user ({uid}); refusing to use it",
                    path.display(),
                    meta.uid()
                ),
            ));
        }
        if meta.mode() & 0o7777 != 0o700 {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
            let again = std::fs::symlink_metadata(path)?;
            if again.mode() & 0o7777 != 0o700 {
                return Err(Error::new(
                    ErrorKind::PermissionDenied,
                    format!(
                        "{} is mode {:04o}, not 0700, and could not be made so; refusing to use it",
                        path.display(),
                        again.mode() & 0o7777
                    ),
                ));
            }
        }
    }
    Ok(path.to_path_buf())
}

/// How a user's data directory sits under the home, per platform: the
/// fixed shape the platform's convention gives with no variable set
/// (C132). The default store's directory ([`intended_root`]) has the same
/// shape on macOS and Linux, so a user who moved nothing finds the lock's
/// `run` beside `store`; on Windows the lock takes the local, never
/// roaming, application data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HomeLayout {
    /// `<home>/Library/Application Support/com.smallcatlabs.acq`
    MacOs,
    /// `<home>/.local/share/acq`, the XDG default (Linux and every other
    /// Unix)
    Xdg,
    /// `<profile>\AppData\Local\smallcatlabs\acq`
    Windows,
}

impl HomeLayout {
    const HERE: HomeLayout = if cfg!(target_os = "macos") {
        HomeLayout::MacOs
    } else if cfg!(windows) {
        HomeLayout::Windows
    } else {
        HomeLayout::Xdg
    };
}

/// C132: the real-mode lock's private `run` directory under `home`, a
/// pure function of the home and the platform's layout — nothing here
/// reads the environment, so nothing a process sets can move it.
fn real_mode_run_dir_in(home: &Path, layout: HomeLayout) -> PathBuf {
    let data = match layout {
        HomeLayout::MacOs => home
            .join("Library")
            .join("Application Support")
            .join(format!("{QUALIFIER}.{ORGANIZATION}.{APPLICATION}")),
        HomeLayout::Xdg => home.join(".local").join("share").join(APPLICATION),
        HomeLayout::Windows => home
            .join("AppData")
            .join("Local")
            .join(ORGANIZATION)
            .join(APPLICATION),
    };
    data.join("run")
}

/// C132: this OS user's home as the system records it, never as a
/// variable names it — on Unix `pw_dir` of the password database's entry
/// for the real uid (`getpwuid_r`), never `HOME`; on Windows the profile
/// directory of the process token's user (`GetUserProfileDirectoryW`),
/// never `%USERPROFILE%` or `%LOCALAPPDATA%`.
fn user_home() -> std::io::Result<PathBuf> {
    #[cfg(unix)]
    {
        password_database_home()
    }
    #[cfg(windows)]
    {
        crate::world_windows::profile_dir()
    }
    #[cfg(not(any(unix, windows)))]
    {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "this platform has no home directory the real-mode lock can be derived from",
        ))
    }
}

/// `pw_dir` of this real uid's password database entry (`getpwuid_r`):
/// no entry, or an empty home, is an error naming the uid.
#[cfg(unix)]
fn password_database_home() -> std::io::Result<PathBuf> {
    use std::ffi::{CStr, OsStr};
    use std::io::{Error, ErrorKind};
    use std::os::unix::ffi::OsStrExt;
    let uid = current_uid();
    // SAFETY: sysconf has no preconditions; -1 (no limit) falls back below.
    let hint = unsafe { libc::sysconf(libc::_SC_GETPW_R_SIZE_MAX) };
    let mut size = usize::try_from(hint)
        .ok()
        .filter(|n| *n > 0)
        .unwrap_or(1024);
    loop {
        let mut buf: Vec<libc::c_char> = vec![0; size];
        // SAFETY: an all-zero passwd is a valid value (null pointers,
        // zero ids); getpwuid_r fills it on success.
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: `entry`, `buf` (of `buf.len()` bytes) and `found` live
        // across the call; the strings `entry` points to are in `buf`.
        let rc =
            unsafe { libc::getpwuid_r(uid, &mut entry, buf.as_mut_ptr(), buf.len(), &mut found) };
        if rc == libc::ERANGE && size < 1 << 20 {
            size *= 2;
            continue;
        }
        if rc != 0 {
            let e = Error::from_raw_os_error(rc);
            return Err(Error::new(
                e.kind(),
                format!("could not read the password database entry for uid {uid}: {e}"),
            ));
        }
        if found.is_null() || entry.pw_dir.is_null() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("the password database has no home directory for uid {uid}"),
            ));
        }
        // SAFETY: a non-null `pw_dir` from a successful call is a
        // NUL-terminated string in `buf`, which is still alive.
        let dir = unsafe { CStr::from_ptr(entry.pw_dir) }.to_bytes();
        if dir.is_empty() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("the password database's home directory for uid {uid} is empty"),
            ));
        }
        return Ok(PathBuf::from(OsStr::from_bytes(dir)));
    }
}

/// C132: the real-mode lock under `home`: `ggg.lock` in the private
/// `run` directory of the user's own data directory — pure, as
/// [`real_mode_run_dir_in`] is, and the one derivation both the lock and
/// its test use.
fn real_mode_lock_in(home: &Path) -> PathBuf {
    real_mode_run_dir_in(home, HomeLayout::HERE).join("ggg.lock")
}

/// Where the real-mode lock is for this OS user, computed and not
/// touched: [`real_mode_lock_in`] the home the system records
/// ([`user_home`]). No variable moves it, so every real-mode daemon of
/// this user meets the same file, whatever its environment. The tests'
/// view of [`real_mode_lock_path`], which creates nothing in the home.
#[cfg(test)]
fn real_mode_lock_location() -> std::io::Result<PathBuf> {
    Ok(real_mode_lock_in(&user_home()?))
}

/// The real-mode lock's file, per OS user, whatever the root and whatever
/// the environment (C31, C83, C132): `real_mode_lock_in` the home the
/// system records (`user_home`), its
/// `run` directory made private ([`private_dir`]: 0700, no symlink, this
/// user's) and its data directory created if missing. A home that is not
/// a directory is never created; it, and a data directory or `run` that
/// cannot be made, is an error naming the path — the daemon refuses real
/// mode on it rather than lock anywhere else.
pub fn real_mode_lock_path() -> std::io::Result<PathBuf> {
    real_mode_lock_made_under(&user_home()?)
}

/// [`real_mode_lock_path`]'s making and refusals for a given `home`, the
/// seam its tests drive with a scratch home, never the user's own.
fn real_mode_lock_made_under(home: &Path) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    if !home.is_dir() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!(
                "this OS user's home directory {} is missing or not a directory; the real-mode lock lives under it",
                home.display()
            ),
        ));
    }
    let lock = real_mode_lock_in(home);
    let run = lock.parent().unwrap_or(home);
    if let Some(data) = run.parent() {
        std::fs::create_dir_all(data).map_err(|e| {
            Error::new(
                e.kind(),
                format!(
                    "could not create the data directory {} for the real-mode lock: {e}",
                    data.display()
                ),
            )
        })?;
    }
    private_dir(run)?;
    Ok(lock)
}

/// Where the daemon log and the default journal live: `ACQ_LOG_DIR`
/// (made absolute), else in a released build the platform's log
/// directory — `~/Library/Logs/acq` on macOS, the XDG state
/// directory's `log` on Linux, the local data directory's `logs`
/// elsewhere; `logs` under the current directory with no home at all —
/// and in a development build `target/dev-logs` of its tree, beside its
/// default world (C88), so a bare run writes nothing outside the tree.
/// One subdirectory per world and provider under it ([`World::log_dir`]).
pub fn log_base_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("ACQ_LOG_DIR") {
        return absolute(Path::new(&d));
    }
    if !RELEASED {
        return development_dir("dev-logs");
    }
    if cfg!(target_os = "macos")
        && let Some(home) = BaseDirs::new().map(|b| b.home_dir().to_path_buf())
    {
        return home.join("Library").join("Logs").join(APPLICATION);
    }
    match project_dirs() {
        Some(p) => match p.state_dir() {
            Some(state) => state.join("log"),
            None => p.data_local_dir().join("logs"),
        },
        None => PathBuf::from("logs"),
    }
}

/// C193: the build a lock file's name is of, where `name` is a build
/// lock's: `daemon.<revision>.lock`, the revision twelve lowercase hex
/// digits, which is what a contract revision is. `None` for every other
/// name. The one statement of the form in this crate, which links no
/// crate that knows a revision: [`World::build_lock_path`] makes a name
/// through it and the daemon's clean-up reads one by it, and
/// `acquisition-client/tests/contract.rs` holds it to the protocol
/// crate's digest, where a started daemon's lock is looked for under
/// this build's own revision.
fn build_named(name: &str) -> Option<&str> {
    let build = name.strip_prefix("daemon.")?.strip_suffix(".lock")?;
    let revision = build.len() == 12
        && build
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    revision.then_some(build)
}

/// An exclusive advisory lock on a file, held while this value lives; the
/// holder's pid is written into the file for the refusal that names it.
#[derive(Debug)]
pub struct Lock {
    _file: File,
    path: PathBuf,
}

/// The lock at `path` was not taken, and why.
#[derive(Debug, Clone)]
pub struct LockError {
    pub path: PathBuf,
    pub why: NotTaken,
}

/// Why a lock was not taken: the one telling of a lock another holds
/// from a lock that could not be tried. A caller's words follow it: what
/// is said of a holder, and a remedy that frees the lock from one, only
/// for [`NotTaken::Held`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotTaken {
    /// Another process holds it: the pid it wrote, when the file could
    /// be read and parsed.
    Held { holder: Option<u32> },
    /// The lock's file could not be opened or locked, for a cause that
    /// is no holder: what stands at the path where that is no file (the
    /// store's one look, [`crate::file_stands`]), and the system's error.
    Unopened { cause: String },
}

impl LockError {
    /// The holder's pid, where the lock was found held and its holder
    /// had written one.
    pub fn holder(&self) -> Option<u32> {
        match self.why {
            NotTaken::Held { holder } => holder,
            NotTaken::Unopened { .. } => None,
        }
    }
}

impl std::fmt::Display for LockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.why {
            NotTaken::Unopened { cause } => {
                write!(
                    f,
                    "could not take the lock {}: {cause}",
                    self.path.display()
                )
            }
            NotTaken::Held { holder: Some(pid) } => write!(
                f,
                "{} is held by another process (pid {pid})",
                self.path.display()
            ),
            NotTaken::Held { holder: None } => write!(
                f,
                "{} is held by another process (its pid is not recorded yet)",
                self.path.display()
            ),
        }
    }
}

impl std::error::Error for LockError {}

impl Lock {
    /// Where a lock's holder pid is read: the lock file itself on Unix,
    /// `<lock>.pid` beside it on Windows ([`Lock::acquire`]).
    pub fn pid_path(lock: &Path) -> PathBuf {
        if cfg!(windows) {
            lock.with_extension("pid")
        } else {
            lock.to_path_buf()
        }
    }

    /// The pid the holder wrote into the lock file at `path`, read
    /// without contending for the lock: what a client names when the
    /// daemon on a world accepts a connection and never answers (C86).
    /// `None` when there is no file, or no pid in it yet.
    pub fn holder(path: &Path) -> Option<u32> {
        std::fs::read_to_string(Lock::pid_path(path))
            .ok()?
            .trim()
            .parse()
            .ok()
    }

    /// Take the lock at `path` (created if missing), or say why it was
    /// not taken: who holds it, or what kept its file from being opened
    /// or locked ([`NotTaken`]). Never blocks.
    pub fn acquire(path: &Path) -> Result<Lock, LockError> {
        let io_error = |e: std::io::Error| LockError {
            path: path.to_path_buf(),
            why: NotTaken::Unopened {
                cause: match crate::stands_at(path) {
                    crate::Stands::NoFile(what) => format!("it {what} ({e})"),
                    _ => e.to_string(),
                },
            },
        };
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(io_error)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let holder = if cfg!(windows) {
                    Lock::holder(path)
                } else {
                    let mut text = String::new();
                    let _ = file.read_to_string(&mut text);
                    text.trim().parse().ok()
                };
                return Err(LockError {
                    path: path.to_path_buf(),
                    why: NotTaken::Held { holder },
                });
            }
            Err(TryLockError::Error(e)) => return Err(io_error(e)),
        }
        // Held: record who, for the next contender's refusal.
        let _ = file.set_len(0);
        let _ = writeln!(file, "{}", std::process::id());
        let _ = file.flush();
        // Windows locks are mandatory (`LockFileEx` over the whole file):
        // no other process can read the pid above, so it is written again
        // beside the lock, where `holder` reads it.
        if cfg!(windows) {
            let _ = std::fs::write(Lock::pid_path(path), format!("{}\n", std::process::id()));
        }
        Ok(Lock {
            _file: file,
            path: path.to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// C193 (a frontend reads the facts through a type that cannot write
/// them, and its writes go through one door that refuses where a daemon
/// could be hurt): the lock a daemon holds for its build, beside the
/// world lock and after it, for as long as it runs, on the file
/// [`World::build_lock_path`] names. Only a daemon takes it. It answers
/// what the world lock cannot: whether the daemon that holds this world
/// is of the asker's own build, whose open of a facts file would make or
/// migrate it exactly as the asker's would. The kernel says who holds it
/// now, where a word written into the world lock's file would outlive
/// its writer.
///
/// The file is empty: a holder records nothing in it, and the pid a
/// refusal names is the world lock's ([`Lock`]).
///
/// On Windows the lock is `LockFileEx` over the whole file, mandatory
/// where Unix's `flock` is advisory. Neither side reads or writes the
/// file, so the difference is not met: the look opens it for reading,
/// which a locked range does not refuse, and asks for a shared lock.
#[derive(Debug)]
pub struct BuildLock {
    _file: File,
    path: PathBuf,
}

/// How often a daemon tries for its build's lock, and how long it pauses
/// between tries: about half a second in all.
const BUILD_LOCK_TRIES: u32 = 50;
const BUILD_LOCK_PAUSE: std::time::Duration = std::time::Duration::from_millis(10);

impl BuildLock {
    /// Take the lock at `path` (created if missing) exclusively, waiting
    /// a bounded instant for it: a reader's look holds it shared for the
    /// length of one system call, and a daemon's start that met one tries
    /// again. `Err` where it could not be had within the bound, which the
    /// caller goes on without.
    pub fn acquire(path: &Path) -> std::io::Result<BuildLock> {
        Self::acquire_within(path, BUILD_LOCK_TRIES, BUILD_LOCK_PAUSE)
    }

    /// [`BuildLock::acquire`] under a bound the caller names: `tries`
    /// tries, `pause` apart. The wait is this function's own effect, its
    /// bound inside it.
    fn acquire_within(
        path: &Path,
        tries: u32,
        pause: std::time::Duration,
    ) -> std::io::Result<BuildLock> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        let mut tried = 0;
        loop {
            tried += 1;
            match file.try_lock() {
                Ok(()) => {
                    return Ok(BuildLock {
                        _file: file,
                        path: path.to_path_buf(),
                    });
                }
                Err(TryLockError::WouldBlock) if tried < tries => std::thread::sleep(pause),
                Err(TryLockError::WouldBlock) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::WouldBlock,
                        format!("it stayed held through {tried} tries"),
                    ));
                }
                Err(TryLockError::Error(e)) => return Err(e),
            }
        }
    }

    /// Whether a daemon holds the lock at `path` now: a shared try on a
    /// handle of this call's own, let go as the call returns. Two looks
    /// never meet each other, since shared locks stand together, and a
    /// look makes no file. `false` where it cannot tell (no file, one
    /// that cannot be opened, a filesystem that refuses the lock): "not
    /// known to be held", which a caller takes for the side that writes
    /// nothing.
    pub fn held(path: &Path) -> bool {
        let Ok(file) = File::open(path) else {
            return false;
        };
        matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The world's rails state, as [`World::rails_state_path`] holds it: the
/// file's one format, read and written by the daemon's rails. It holds
/// `refresh_failed_by_id`, the dead-grant marks (C24), filed under the
/// account's id (C211, what a daemon remembers is filed under the id),
/// which persist across restarts and clear on login or logout.
///
/// An earlier build's persisted halt (`"tripped"`), block mark
/// (`blocked`) and closed routes (`closed_routes_by_id`) are read and
/// dropped: no daemon honours them, they are not carried, and the next
/// write leaves them out. A closure is the daemon's ladder's, in its own
/// file ([`World::closures_path`], C216). An earlier build's marks filed under the account's name
/// (`refresh_failed_by_account`, `closed_routes`) are honoured by no
/// daemon and ride with the unknown fields.
///
/// A field this build does not know is a later build's owner, or an
/// earlier build's: it is carried in [`RailsState::unknown`] and written
/// back unchanged, so an older daemon never erases it.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(from = "RailsFile")]
pub struct RailsState {
    /// Per account (id → cause). The file of an earlier build had
    /// `refresh_failed_by_account` (username → cause), and before it one
    /// `refresh_failed` string; each is honoured by no daemon (one
    /// re-login) and carried with the unknown fields.
    #[serde(default)]
    pub refresh_failed_by_id: std::collections::HashMap<String, String>,
    /// Every field this build does not know, kept for the build that does.
    #[serde(flatten)]
    pub unknown: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Why a world's rails state could not be read, and what a person does
/// about it. The daemon refuses to start over it (fail closed: a dead
/// grant's mark, C24, is never absent from a lifetime for want of a
/// read), and the diagnosis says the same; both read through
/// [`RailsState::read`] (C1: neither links the other).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailsStateUnread {
    /// What failed, naming the file.
    pub cause: String,
    /// Whether the read itself failed, as against bytes that are not the
    /// format.
    pub read_failed: bool,
}

impl RailsStateUnread {
    /// The remedy, by what failed. A read that failed failed for a cause
    /// outside the file (its access, a resource the system ran short of,
    /// a directory in its place): the cause is mended and the start tried
    /// again, and the file is never removed for it, for removing it costs
    /// its marks and mends nothing. Bytes that are not the format are
    /// removed by hand, which costs them: each such account's next refresh
    /// is sent, rejected and marked again.
    pub fn remedy(&self) -> &'static str {
        if self.read_failed {
            "mend what kept it from being read, as named above, and start again: the file is kept, and its dead-grant marks with it"
        } else {
            "with no daemon running, remove the file by hand: its dead-grant marks go with it, and each such account's next refresh is rejected and marked again"
        }
    }
}

impl std::fmt::Display for RailsStateUnread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.cause)
    }
}

impl std::error::Error for RailsStateUnread {}

/// The fields an earlier build wrote that this one drops unread: its
/// persisted halt, for no halt outlives its lifetime (C25), and the
/// block mark and the closed routes, the ladder's to hold now (C216).
const RETIRED_RAILS_FIELDS: [&str; 3] = ["tripped", "blocked", "closed_routes_by_id"];

/// [`RailsState`] as the file holds it, before the retired fields are
/// dropped.
#[derive(serde::Deserialize)]
struct RailsFile {
    #[serde(default)]
    refresh_failed_by_id: std::collections::HashMap<String, String>,
    #[serde(flatten)]
    unknown: std::collections::BTreeMap<String, serde_json::Value>,
}

impl From<RailsFile> for RailsState {
    fn from(file: RailsFile) -> RailsState {
        let mut unknown = file.unknown;
        for retired in RETIRED_RAILS_FIELDS {
            unknown.remove(retired);
        }
        RailsState {
            refresh_failed_by_id: file.refresh_failed_by_id,
            unknown,
        }
    }
}

impl RailsState {
    /// The state at `path`, read strictly: `None` when there is no file,
    /// the state when its bytes are the format, and why not otherwise. The
    /// bytes are read first and parsed after, so a read that failed is
    /// never taken for a file that is not the format, nor the reverse.
    pub fn read(path: &Path) -> Result<Option<RailsState>, RailsStateUnread> {
        let bytes = match std::fs::read(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(RailsStateUnread {
                    cause: format!(
                        "the world's rails state {} could not be read ({e})",
                        path.display()
                    ),
                    read_failed: true,
                });
            }
            Ok(bytes) => bytes,
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| RailsStateUnread {
                cause: format!(
                    "the world's rails state {} is not the format this build reads ({e})",
                    path.display()
                ),
                read_failed: false,
            })
    }

    /// No owner holds anything: the file is removed rather than written.
    pub fn holds_nothing(&self) -> bool {
        self.refresh_failed_by_id.is_empty() && self.unknown.is_empty()
    }

    /// Write the state to `path`, or remove the file when it holds
    /// nothing. The write is atomic ([`replace_file`]), so a crash leaves
    /// the old state or the new, never a torn one the next daemon refuses
    /// to start over (and a person would remove, marks and all).
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        if self.holds_nothing() {
            return match std::fs::remove_file(path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            };
        }
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        replace_file(path, &text)
    }
}

/// Write `text` as the whole of the file at `path`, atomically: it goes
/// to a file beside it, is flushed to disk, and is moved over it, so a
/// crash leaves the old text or the new, never a torn one, and the new
/// one once this returns (`replace_durably`). A file already there
/// keeps its permissions: the new text takes them before it is written,
/// so a file its owner narrowed stays narrowed. The one write of the
/// world's small state files: the rails state's and the daemon's
/// closures' (`World::closures_path`).
pub fn replace_file(path: &Path, text: &str) -> std::io::Result<()> {
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let written = (|| {
        {
            let mut file = std::fs::File::create(&partial)?;
            match std::fs::metadata(path) {
                Ok(held) => file.set_permissions(held.permissions())?,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
        }
        replace_durably(&partial, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written
}

/// Move the file at `from` into `to`'s place and return once the move is
/// on disk: without that a power loss can bring the old file back after
/// the write returned. On unix the rename is on disk once its directory
/// is flushed, the working one for a bare file name. Windows has no
/// directory to flush, and its move takes the flag that waits for the
/// disk (`world_windows::replace_through`).
fn replace_durably(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        crate::world_windows::replace_through(from, to)
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(from, to)?;
        #[cfg(unix)]
        {
            let dir = to
                .parent()
                .filter(|dir| !dir.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            std::fs::File::open(dir)?.sync_all()?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../unit/tests/world.rs"]
mod tests;
