//! Which provider a process is for — part of the handshake (C10): a
//! daemon's `hello` names the provider it serves, and a client uses only
//! a daemon on the provider it wants itself. The names and the one knob
//! that selects between them live here; the providers themselves (URLs,
//! client id, user-agent, keyring service) are the daemon's
//! (`acquisition-daemon/src/provider.rs`), because only the daemon sends.
//!
//! C88 — the build decides the default: `ACQ_PROVIDER=mock` selects the
//! in-process mock and `ACQ_PROVIDER=ggg` the real API in any build;
//! unset, a released build ([`RELEASED`]) wants the real API and a
//! development build the mock. What the default guards is unproven code
//! meeting GGG, which is a property of the build and never of who
//! typed: a build made in a tree has not passed the gate that a release
//! has, so it reaches GGG only when someone names the provider. A
//! released build's offline reads of its user's own facts stay behind
//! no flag. The old knob, `ACQ_GGG`, is refused rather than ignored
//! ([`check_environment`]): a stale export or an old script fails loudly
//! at start, never silently in the wrong mode.

/// The in-process mock provider: the test double and the rehearsal
/// stage, selected by `ACQ_PROVIDER=mock`.
pub const MOCK: &str = "mock";

/// The real GGG API, under the existing "acquisition" registration: a
/// released build's default.
pub const GGG: &str = "ggg";

/// The knob: `mock`, `ggg`, or unset (the build's default, [`RELEASED`]).
/// Any other value is refused at start.
pub const KNOB: &str = "ACQ_PROVIDER";

/// The retired knob (C88): its presence in the environment, whatever the
/// value, is refused at start.
const RETIRED_KNOB: &str = "ACQ_GGG";

/// Whether this build is a released one (C88): `ACQ_RELEASE_BUILD` was
/// set when it was compiled, which the release workflow's build step
/// does and nothing in the tree does. Every other build is a development
/// build wherever its file is copied, the profile it was built under
/// included. The store reads the same stamp for its default root
/// (`acquisition_store::world::default_root`); neither crate links the
/// other (C1), and `acq`'s `c88_` test through the binary holds that
/// they agree.
pub const RELEASED: bool = option_env!("ACQ_RELEASE_BUILD").is_some();

/// True when this process (daemon or CLI) is in real-GGG mode:
/// `ACQ_PROVIDER=ggg`, or the knob unset in a released build.
pub fn ggg_mode() -> bool {
    real(std::env::var(KNOB).ok().as_deref(), RELEASED)
}

/// [`ggg_mode`] of a knob's value in a build: the mock where it is
/// named, the real API where any other word is (only `ggg` passes
/// [`check_environment`]), and the build's default where none is.
fn real(knob: Option<&str>, released: bool) -> bool {
    match knob {
        Some(word) => word != MOCK,
        None => released,
    }
}

/// The provider a build wants when the knob names none.
fn default_provider(released: bool) -> &'static str {
    if released { GGG } else { MOCK }
}

/// The provider this process wants a daemon to serve: the one
/// `ACQ_PROVIDER` names, else the build's default. What the client
/// compares the daemon's `hello` against.
pub fn wanted() -> &'static str {
    if ggg_mode() { GGG } else { MOCK }
}

/// The refusal every binary makes at start (C88), before it reads the
/// knob: `ACQ_GGG` present at all — the knob is gone, so a leftover
/// export must not run in the wrong mode silently — or `ACQ_PROVIDER`
/// set to a word that names no
/// provider. `Ok` means [`wanted`] reads exactly what was asked.
pub fn check_environment() -> Result<(), String> {
    if std::env::var_os(RETIRED_KNOB).is_some() {
        return Err(format!(
            "{RETIRED_KNOB} is no longer read: {KNOB}={GGG} selects the real provider and \
             {KNOB}=mock the mock; unset {RETIRED_KNOB}"
        ));
    }
    match std::env::var(KNOB) {
        Err(std::env::VarError::NotPresent) => Ok(()),
        Ok(v) if v == MOCK || v == GGG => Ok(()),
        Ok(v) => Err(format!(
            "{KNOB}={v:?} names no provider: {MOCK} or {GGG} (unset is {})",
            default_provider(RELEASED)
        )),
        Err(e) => Err(format!("{KNOB} is unreadable: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV: Mutex<()> = Mutex::new(());

    /// C88: unset is the build's default, the real provider in a released
    /// build and the mock in any other; either word names its provider
    /// in both; the retired knob and an unknown word are refused, each
    /// naming the remedy.
    #[test]
    fn c88_the_build_decides_the_default_either_is_named_and_the_old_knob_is_refused() {
        assert!(real(None, true) && !real(None, false));
        for released in [true, false] {
            assert!(real(Some(GGG), released) && !real(Some(MOCK), released));
        }
        assert_eq!(default_provider(true), GGG);
        assert_eq!(default_provider(false), MOCK);

        let _env = ENV.lock().unwrap();
        // SAFETY: `ENV` is held; this is the module's only environment test.
        unsafe {
            std::env::remove_var(RETIRED_KNOB);
            std::env::remove_var(KNOB);
        }
        assert_eq!(wanted(), default_provider(RELEASED));
        assert_eq!(ggg_mode(), RELEASED);
        assert_eq!(check_environment(), Ok(()));
        unsafe { std::env::set_var(KNOB, "mock") };
        assert_eq!(wanted(), MOCK);
        assert!(!ggg_mode());
        assert_eq!(check_environment(), Ok(()));
        unsafe { std::env::set_var(KNOB, "ggg") };
        assert_eq!(wanted(), GGG);
        assert!(ggg_mode());
        assert_eq!(check_environment(), Ok(()));
        unsafe { std::env::set_var(KNOB, "Mock") };
        let err = check_environment().unwrap_err();
        assert!(
            err.contains("names no provider") && err.contains("unset is"),
            "{err}"
        );
        unsafe {
            std::env::remove_var(KNOB);
            std::env::set_var(RETIRED_KNOB, "0");
        }
        let err = check_environment().unwrap_err();
        assert!(
            err.contains("ACQ_GGG is no longer read") && err.contains("ACQ_PROVIDER=mock"),
            "{err}"
        );
        unsafe { std::env::remove_var(RETIRED_KNOB) };
    }
}
