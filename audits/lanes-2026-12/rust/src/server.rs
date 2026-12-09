//! The server: independent of the client. One policy counter (N6: routes
//! reporting the same policy name share it), windows counted in buckets
//! (by default the reading the real journals fit: floored to a grid of
//! the fitted bucket; the old S3 readings are switches), the client's own
//! arrivals and foreign arrivals (N23) kept apart, and a report that gives
//! only the total, post-increment (N5, N25).

use crate::policy::{Ms, PolicyDef};

/// When a hit leaves a window (N31 leaves it open; a model choice).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Expiry {
    /// N31's ratified convention: a hit whose adversarial expiry equals an
    /// arrival instant is no longer counted at that arrival.
    Exclusive,
    /// The other reading: still counted at that instant.
    Inclusive,
    /// The reading the real journals fit (replay/real): the hit's time is
    /// rounded DOWN to its bucket's start, so it counts for between
    /// `period - bucket` and `period`; exclusive. The default since round
    /// 3, with the fitted buckets (`policy::fitted_bucket`).
    Floor,
    /// An exact sliding window: a hit counts for exactly `period` (the
    /// mock's reading; refuted by the real journals, kept to price a wrong
    /// grid).
    Sliding,
    /// The sliding window with an inclusive end: a hit still counts at
    /// exactly `arrival + period`.
    SlidingInclusive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Src {
    /// The daemon's send `send`, from `route`, in `lifetime`.
    Own { send: u64, route: u8, lifetime: u8 },
    Foreign,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hit {
    pub t: Ms,
    /// Arrival order; arrivals in the same millisecond are ordered by it.
    pub seq: u32,
    pub src: Src,
}

/// What the server answers a request: always the full header set (the
/// adversary decides elsewhere whether the client gets it).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ServerAnswer {
    pub status: u16,
    pub hits: Vec<u32>,
    pub restricted: Vec<Ms>,
    pub retry_after: Option<Ms>,
    pub seq: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Server {
    pub policy: PolicyDef,
    /// Per window: the bucket grid's offset on the client's clock. Under the
    /// floor reading it is the client's clock skew (the grid is at
    /// multiples of the bucket of UTC, and the client takes it there on its
    /// own clock); under the old readings, an unknown phase.
    pub phase: Vec<Ms>,
    pub expiry: Expiry,
    pub hits: Vec<Hit>,
    pub restricted_until: Vec<Ms>,
    /// When each window's current restriction began.
    pub restricted_from: Vec<Ms>,
    pub next_seq: u32,
    /// Whether a request answered 429 is counted in the windows (unknown;
    /// N27 says it spends the invalid-request budget; the daemon assumes it
    /// counts; `mock_ggg.py` does not count it). A model choice.
    pub count_429: bool,
    /// A wrong grid to price (round 3): these bucket sizes in place of the
    /// fitted ones.
    pub buckets: Option<Vec<Ms>>,
}

impl Server {
    pub fn new(policy: PolicyDef, phase: Vec<Ms>, expiry: Expiry) -> Server {
        let n = policy.windows.len();
        Server { policy, phase, expiry, hits: Vec::new(), restricted_until: vec![0; n], restricted_from: vec![0; n], next_seq: 0, count_429: true, buckets: None }
    }

    /// The server's bucket in window `w`: the fitted size under the floor
    /// and sliding readings, the daemon's `bucket_for_policy` under the old
    /// S3 readings (so they stay as they were).
    pub fn bucket(&self, w: usize) -> Ms {
        if let Some(v) = &self.buckets {
            return v[w];
        }
        match self.expiry {
            Expiry::Floor | Expiry::Sliding | Expiry::SlidingInclusive => self.policy.fitted_bucket(w),
            Expiry::Exclusive | Expiry::Inclusive => self.policy.bucket(w),
        }
    }

    /// The end of the bucket holding `t`: buckets are half-open
    /// `[g, g + b)`, so an arrival exactly on a grid point takes the full
    /// following bucket (N31).
    pub fn bucket_end(&self, w: usize, t: Ms) -> Ms {
        let b = self.bucket(w);
        let ph = self.phase[w];
        (t - ph).div_euclid(b) * b + b + ph
    }

    /// The instant a hit at `t` stops counting in window `w`: its bucket's
    /// end plus the period (the request's timestamp rounds up to the bucket
    /// end; the entry itself is never quantized).
    pub fn expiry_of(&self, w: usize, t: Ms) -> Ms {
        let p = self.policy.windows[w].period;
        match self.expiry {
            Expiry::Sliding | Expiry::SlidingInclusive => t + p,
            Expiry::Floor => self.bucket_end(w, t) - self.bucket(w) + p,
            Expiry::Exclusive | Expiry::Inclusive => self.bucket_end(w, t) + p,
        }
    }

    pub fn counted_at(&self, w: usize, h: &Hit, t: Ms) -> bool {
        let e = self.expiry_of(w, h.t);
        match self.expiry {
            Expiry::Exclusive | Expiry::Floor | Expiry::Sliding => e > t,
            Expiry::Inclusive | Expiry::SlidingInclusive => e >= t,
        }
    }

    /// Hits counted in window `w` at `t` that satisfy `f`.
    pub fn count_where(&self, w: usize, t: Ms, f: impl Fn(&Hit) -> bool) -> u32 {
        self.hits.iter().filter(|h| self.counted_at(w, h, t) && f(h)).count() as u32
    }

    /// A request arrives at `now`. `counted` is false for a free HEAD
    /// (N24). Every counted arrival is counted, a 429's too (N27, and the
    /// daemon's own conservative reading). Over a limit: 429, the window's
    /// restriction starts, `Retry-After` is the longest restriction left.
    /// N35's other reading: the request reaches the origin, is answered
    /// with a headerless 503, and is not counted.
    pub fn arrive_uncounted_503(&mut self, now: Ms) -> ServerAnswer {
        let seq = self.next_seq;
        self.next_seq += 1;
        let n = self.policy.windows.len();
        let hits: Vec<u32> = (0..n).map(|w| self.count_where(w, now, |_| true)).collect();
        ServerAnswer { status: 503, hits, restricted: vec![0; n], retry_after: None, seq }
    }

    pub fn arrive(&mut self, now: Ms, src: Src, counted: bool) -> ServerAnswer {
        let seq = self.next_seq;
        self.next_seq += 1;
        let n = self.policy.windows.len();
        let restricted_before = (0..n).any(|w| self.restricted_until[w] > now);
        let prior: Vec<u32> = (0..n).map(|w| self.count_where(w, now, |_| true)).collect();
        let mut hits: Vec<u32> = prior.iter().map(|h| h + u32::from(counted)).collect();
        let mut status = 200;
        if restricted_before {
            status = 429;
        } else if counted {
            for (w, win) in self.policy.windows.iter().enumerate() {
                if hits[w] > win.max {
                    status = 429;
                    if self.restricted_until[w] <= now {
                        self.restricted_from[w] = now;
                    }
                    self.restricted_until[w] = self.restricted_until[w].max(now + win.restriction);
                }
            }
        }
        if counted && (status == 200 || self.count_429) {
            self.hits.push(Hit { t: now, seq, src });
        } else {
            hits = prior;
        }
        let restricted: Vec<Ms> = (0..n).map(|w| (self.restricted_until[w] - now).max(0)).collect();
        let retry_after = (status == 429).then(|| {
            let ms = restricted.iter().copied().max().unwrap_or(0);
            // whole seconds, rounded up, as a header carries them
            (ms + 999) / 1000 * 1000
        });
        ServerAnswer { status, hits, restricted, retry_after, seq }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_on_a_grid_point_counts_a_full_bucket_longer() {
        let p = PolicyDef::parse("x", "1:10:60");
        let s = Server::new(p, vec![0], Expiry::Exclusive);
        assert_eq!(s.bucket_end(0, 0), 5_000);
        assert_eq!(s.bucket_end(0, 4_999), 5_000);
        assert_eq!(s.bucket_end(0, 5_000), 10_000);
        assert_eq!(s.expiry_of(0, 0), 15_000);
    }

    #[test]
    fn over_the_limit_is_a_429_with_a_restriction() {
        let p = PolicyDef::parse("x", "1:10:60");
        let mut s = Server::new(p, vec![0], Expiry::Exclusive);
        assert_eq!(s.arrive(0, Src::Foreign, true).status, 200);
        let a = s.arrive(14_999, Src::Foreign, true);
        assert_eq!(a.status, 429);
        assert_eq!(a.retry_after, Some(60_000));
        assert_eq!(s.arrive(15_000, Src::Foreign, false).status, 429);
    }
}
