//! Policies, windows and the timing buckets (N5, N11-N13, N23, N33, N39).
//!
//! Time is an integer number of milliseconds everywhere in this crate.

pub type Ms = i64;

/// N12: the first (initial) window of a rule is bucketed in 5 s.
pub const INITIAL_BUCKET: Ms = 5_000;
/// N12: every later (sustained) window is bucketed in 60 s.
pub const SUSTAINED_BUCKET: Ms = 60_000;
/// N13 plus the shipped client's extra second (`limiter.rs` `BUFFER`).
pub const BUFFER: Ms = 1_000;

/// One `hits:period:restriction` triplet (N5), in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Window {
    pub max: u32,
    pub period: Ms,
    pub restriction: Ms,
}

/// A policy as the model knows it: one rule's windows. The model keeps one
/// rule per policy (every policy the ledger saw has one, but N23's legacy
/// `backend-item-request-limit` has two; out of scope).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PolicyDef {
    pub name: &'static str,
    pub windows: Vec<Window>,
}

/// `limiter.rs` `bucket_for_policy`: positional (first window initial,
/// later sustained), except N33's single-window token policy, which takes
/// the 60 s bucket.
pub fn bucket_for_policy(name: &str, window_count: usize, index: usize) -> Ms {
    if name == "token-request-limit" && window_count == 1 {
        SUSTAINED_BUCKET
    } else if index == 0 {
        INITIAL_BUCKET
    } else {
        SUSTAINED_BUCKET
    }
}

/// The buckets the real journals fit (README, "Replay", part 2): 5 s for a
/// rule's first window and 60 s for every later one, on a grid at
/// multiples of the bucket of UTC. The token policy's single window fits
/// 5 s and 10 s (60 s is refuted); 5 s is taken, the finer grid, which
/// keeps a hit longer under the floor reading and so is the stricter
/// server and the safer client belief. Windows the data did not separate
/// (character 5:10, character-list 5:300, league) take the positional
/// sizes.
pub fn fitted_bucket(index: usize) -> Ms {
    if index == 0 { INITIAL_BUCKET } else { SUSTAINED_BUCKET }
}

impl PolicyDef {
    pub fn fitted_bucket(&self, i: usize) -> Ms {
        fitted_bucket(i)
    }

    /// `"15:10:60,30:300:300"`, seconds as GGG writes them.
    pub fn parse(name: &'static str, spec: &str) -> PolicyDef {
        let windows = spec
            .split(',')
            .map(|t| {
                let v: Vec<i64> = t.split(':').map(|x| x.trim().parse().unwrap()).collect();
                Window {
                    max: v[0] as u32,
                    period: v[1] * 1000,
                    restriction: v[2] * 1000,
                }
            })
            .collect();
        PolicyDef { name, windows }
    }

    pub fn bucket(&self, i: usize) -> Ms {
        bucket_for_policy(self.name, self.windows.len(), i)
    }

    pub fn spec(&self) -> String {
        self.windows
            .iter()
            .map(|w| format!("{}:{}:{}", w.max, w.period / 1000, w.restriction / 1000))
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Every policy definition `grep -n -E '[0-9]+:[0-9]+:[0-9]+' RUN-LEDGER.md`
/// shows (state triplets and clock times filtered out by hand).
pub fn seen() -> Vec<PolicyDef> {
    vec![
        PolicyDef::parse("stash-request-limit", "15:10:60,30:300:300"),
        PolicyDef::parse("stash-list-request-limit", "10:15:60,30:60:300"),
        PolicyDef::parse("character-request-limit", "5:10:60,30:300:300"),
        PolicyDef::parse("character-list-request-limit", "2:10:60,5:300:300"),
        PolicyDef::parse("league-request-limit", "5:10:60,10:60:300"),
        PolicyDef::parse("token-request-limit", "60:30:30"),
    ]
}

pub fn by_name(name: &str) -> Option<PolicyDef> {
    if let Some(p) = seen().into_iter().find(|p| p.name == name) {
        return Some(p);
    }
    synthetic().into_iter().find(|p| p.name == name)
}

/// Small policies for the exhaustive search, each named for what it lets a
/// short sequence reach. Not GGG's; see the README's bounds.
pub fn synthetic() -> Vec<PolicyDef> {
    vec![
        // one hit per 10 s window (5 s bucket): any second hit in the window is over.
        PolicyDef::parse("syn-1-10", "1:10:60"),
        // two per 10 s window.
        PolicyDef::parse("syn-2-10", "2:10:60"),
        PolicyDef::parse("syn-2-10-r10", "2:10:10"),
        // a sustained window with the 60 s bucket and one hit: what a lane no
        // report has reached meets after one 60 s wait.
        PolicyDef::parse("syn-9-10-1-60", "9:10:60,1:60:60"),
    ]
}
