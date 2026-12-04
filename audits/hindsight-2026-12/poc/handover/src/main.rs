//! PROTOTYPE for `roadmap/briefs/hindsight-4-design.md`, doubt 3 (the
//! hand-over under kills). One process that wants `n` GETs on one route,
//! sending with no daemon: an OS file lock taken for each send, and the
//! limiter's state passed to the next sender in a hand-over file.
//!
//! The principle under test: a sender's knowledge of the server is inherited
//! whole from a clean hand-over, or learned again by a HEAD probe; never
//! rebuilt from records.
//!
//! A hold (one per send): take `ggg.lock`; read the pid the lock file holds,
//! then write our own; read `handover`; decide whether the lifetime goes on;
//! write `handover` with the word `held` (the state as it stood before this
//! send); send; fold the answer's headers; write the state and the word
//! `handed over`; release. Waiting for a window happens with the lock
//! released. Only a SIGKILL leaves `held`; SIGINT and SIGTERM drain.
//!
//! Usage: handover <world-dir> <host:port> <div> <who> <route> <n> [--control trust-held|no-lock|no-pad]...
//! The controls are deliberate defects for the trial's control arms.
//! Every event is one line appended to `<world-dir>/events.log`.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::time::Duration;

/// Seconds on CLOCK_BOOTTIME: shared by every process on this boot, counts
/// through a suspend, restarts at a boot (which is why the boot id is beside it).
fn boot_now() -> f64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

fn boot_id() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").expect("boot id").trim().to_string()
}

// An interrupt is no death: the handler only marks it (and when, by a clock
// that is async-signal-safe to read); the send in flight finishes.
static STOP: AtomicBool = AtomicBool::new(false);
static STOP_AT: AtomicU64 = AtomicU64::new(0);
extern "C" fn on_signal(_: libc::c_int) {
    if !STOP.swap(true, SeqCst) {
        STOP_AT.store(boot_now().to_bits(), SeqCst);
    }
}
fn catch_interrupts() {
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        sa.sa_flags = libc::SA_RESTART; // a read in flight goes on; the send completes
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
        libc::sigaction(libc::SIGTERM, &sa, std::ptr::null_mut());
    }
}

#[derive(Default)]
struct Controls {
    trust_held: bool, // DEFECT: continue a lifetime whose last holder left `held`
    no_lock: bool,    // DEFECT: never take the lock
    no_pad: bool,     // DEFECT: no bucket padding
}

/// What the limiter knows of one route: GGG's rules as the headers state
/// them, a restriction's end, and the hits of this lifetime (boot seconds).
#[derive(Clone, Default)]
struct RouteState {
    rules: String,
    hold_until: f64,
    hits: Vec<f64>,
}
type State = BTreeMap<String, RouteState>;

struct HandOver {
    held: bool,
    boot: String,
    pid: u32,
    state: State,
}

struct Rule {
    max: usize,
    period: f64,
    pad: f64,
}

struct Sender {
    dir: PathBuf,
    origin: String,
    div: f64,
    who: String,
    route: String,
    ctl: Controls,
    boot: String,
    pid: u32,
    log: File,
    last_get: Option<(usize, f64, f64)>, // (i, sent, done)
}

impl Sender {
    fn log(&mut self, event: &str) {
        let line = format!("{:.6} {} {} {event}\n", boot_now(), self.pid, self.who);
        let _ = self.log.write_all(line.as_bytes()); // O_APPEND, one write a line
    }

    /// Rules by position, as the daemon classifies them: the first window's
    /// hidden bucket is 5 s, every later one's 60 s (N12); the pad is the
    /// whole bucket (N13).
    fn rules(&self, text: &str) -> Vec<Rule> {
        text.split(',')
            .enumerate()
            .filter_map(|(i, t)| {
                let mut p = t.split(':');
                let (max, period) = (p.next()?.parse().ok()?, p.next()?.parse::<f64>().ok()?);
                let pad = if self.ctl.no_pad { 0.0 } else { (if i == 0 { 5.0 } else { 60.0 }) / self.div };
                Some(Rule { max, period: period / self.div, pad })
            })
            .collect()
    }

    /// The lock, polled, never waited on forever; then the pid found in its
    /// file, read before ours is written over it.
    fn take_lock(&self) -> (File, Option<u32>) {
        let mut f = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(self.dir.join("ggg.lock")).expect("open lock");
        if !self.ctl.no_lock {
            let deadline = boot_now() + 120.0;
            loop {
                match f.try_lock() {
                    Ok(()) => break,
                    Err(std::fs::TryLockError::WouldBlock) if boot_now() < deadline => {
                        std::thread::sleep(Duration::from_millis(1))
                    }
                    Err(e) => panic!("lock not taken: {e:?}"),
                }
            }
        }
        let mut text = String::new();
        let _ = f.read_to_string(&mut text);
        let found = text.trim().parse().ok();
        f.set_len(0).expect("truncate lock");
        f.seek(SeekFrom::Start(0)).expect("seek lock");
        writeln!(f, "{}", self.pid).expect("write pid");
        (f, found)
    }

    fn read_handover(&self) -> Result<Option<HandOver>, &'static str> {
        let text = match std::fs::read_to_string(self.dir.join("handover")) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("unreadable"),
        };
        let mut lines = text.lines();
        if lines.next() != Some("handover v1") {
            return Err("unknown-form");
        }
        let mut field = |k: &str| lines.next().and_then(|l| l.strip_prefix(k)).and_then(|l| l.strip_prefix(' ')).map(str::to_string);
        let held = match field("word").as_deref() {
            Some("held") => true,
            Some("handed over") => false,
            _ => return Err("unparsable"),
        };
        let boot = field("boot").ok_or("unparsable")?;
        let _time: f64 = field("time").and_then(|t| t.parse().ok()).ok_or("unparsable")?;
        let pid = field("pid").and_then(|t| t.parse().ok()).ok_or("unparsable")?;
        let mut state = State::new();
        for l in lines {
            let mut it = l.split(' ');
            let (Some("route"), Some(route), Some(rules), Some(hold)) = (it.next(), it.next(), it.next(), it.next()) else {
                return Err("unparsable");
            };
            let hold_until = hold.parse().map_err(|_| "unparsable")?;
            let hits = it.map(|h| h.parse::<f64>()).collect::<Result<_, _>>().map_err(|_| "unparsable")?;
            state.insert(route.into(), RouteState { rules: rules.into(), hold_until, hits });
        }
        Ok(Some(HandOver { held, boot, pid, state }))
    }

    /// Replaced whole (write, then rename). Not synced: a loss of power is a
    /// boot, and a boot is a new lifetime.
    fn write_handover(&self, held: bool, state: &State) {
        let mut s = format!(
            "handover v1\nword {}\nboot {}\ntime {:.6}\npid {}\n",
            if held { "held" } else { "handed over" }, self.boot, boot_now(), self.pid
        );
        for (route, r) in state {
            s += &format!("route {route} {} {:.6}", r.rules, r.hold_until);
            for h in &r.hits {
                s += &format!(" {h:.6}");
            }
            s += "\n";
        }
        let tmp = self.dir.join(format!("handover.{}.tmp", self.pid));
        std::fs::write(&tmp, s).expect("write hand-over");
        std::fs::rename(&tmp, self.dir.join("handover")).expect("rename hand-over");
    }

    /// The lifetime goes on only from a clean hand-over of this boot whose
    /// writer is the pid the lock's file named. Otherwise: why not.
    fn decide(&self, lock_pid: Option<u32>) -> Result<State, String> {
        let ho = match self.read_handover() {
            Ok(Some(ho)) => ho,
            Ok(None) => return Err("no-handover".into()),
            Err(why) => return Err(why.into()),
        };
        if ho.boot != self.boot {
            return Err("other-boot".into());
        }
        if ho.held && !self.ctl.trust_held {
            return Err(format!("held handover-pid={}", ho.pid));
        }
        if lock_pid != Some(ho.pid) {
            return Err(format!("pid-mismatch lock-pid={} handover-pid={}", lock_pid.map_or("none".into(), |p| p.to_string()), ho.pid));
        }
        Ok(ho.state)
    }

    /// Headers are the truth: rules replaced, a restriction held, and hits
    /// the server counts that this lifetime never saw added as of `now`.
    /// The local count is taken as of `sent`, the instant the request left
    /// (and a margin of 1/div), since the server counted as of its arrival:
    /// counting as of the answer made the short rule's fold add phantom hits
    /// for the wire's latency, which then counted in the long rule too.
    fn fold(&self, state: &mut State, h: &Headers, sent: f64, now: f64) {
        let (Some(rules), Some(st)) = (h.get("x-rate-limit-account"), h.get("x-rate-limit-account-state")) else { return };
        let parsed = self.rules(rules);
        let r = state.entry(self.route.clone()).or_default();
        r.rules = rules.clone();
        for (rule, s) in parsed.iter().zip(st.split(',')) {
            let server: usize = s.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let local = r.hits.iter().filter(|&&t| t > sent - rule.period - rule.pad - 1.0 / self.div).count();
            for _ in local..server {
                r.hits.push(now);
            }
            let restricted: f64 = s.split(':').nth(2).and_then(|x| x.parse().ok()).unwrap_or(0.0);
            if restricted > 0.0 {
                r.hold_until = r.hold_until.max(now + restricted / self.div + rule.pad);
            }
        }
        let keep = parsed.iter().map(|r| r.period + r.pad).fold(0.0, f64::max);
        r.hits.retain(|&t| t > now - keep);
        r.hits.sort_by(f64::total_cmp);
    }

    /// Seconds until the route admits one more send.
    fn wait(&self, r: &RouteState, now: f64) -> f64 {
        let mut until = r.hold_until;
        for rule in self.rules(&r.rules) {
            let span = rule.period + rule.pad;
            let inside: Vec<f64> = r.hits.iter().copied().filter(|&t| t > now - span).collect();
            if inside.len() >= rule.max {
                until = until.max(inside[inside.len() - rule.max] + span + 1.0 / self.div);
            }
        }
        (until - now).max(0.0)
    }

    /// One GET, in as many holds as the windows ask. `None`: stopped before
    /// it was sent.
    fn get(&mut self, i: usize) -> Option<u16> {
        loop {
            if STOP.load(SeqCst) {
                return None;
            }
            let (lock, lock_pid) = self.take_lock();
            let mut state = match self.decide(lock_pid) {
                Ok(state) => state,
                Err(why) => {
                    self.log(&format!("lifetime-new reason={why}"));
                    State::new()
                }
            };
            if !state.contains_key(&self.route) {
                // a new lifetime owes a probe before its first GET
                self.write_handover(true, &state);
                let sent = boot_now();
                let (status, h) = http(&self.origin, "HEAD", &format!("/{}/{}/{}/probe", self.route, self.who, self.pid)).expect("probe");
                self.fold(&mut state, &h, sent, boot_now());
                let seen = h.get("x-rate-limit-account-state").cloned().unwrap_or_default();
                self.log(&format!("probe status={status} state={seen}"));
            }
            let now = boot_now();
            let w = self.wait(&state[&self.route], now);
            if w > 0.0 || STOP.load(SeqCst) {
                self.write_handover(false, &state);
                drop(lock);
                if w > 0.0 && !STOP.load(SeqCst) {
                    std::thread::sleep(Duration::from_secs_f64(w.min(1.0 / self.div)));
                }
                continue;
            }
            self.write_handover(true, &state); // the state as it stood before this send
            state.get_mut(&self.route).unwrap().hits.push(now); // counted before it leaves
            self.log(&format!("get-sent i={i}"));
            let sent = boot_now();
            let path = format!("/{}/{}/{}/{i}", self.route, self.who, self.pid);
            let status = match http(&self.origin, "GET", &path) {
                Ok((status, h)) => {
                    let now = boot_now();
                    self.fold(&mut state, &h, sent, now);
                    if status == 429 {
                        let after: f64 = h.get("retry-after").and_then(|x| x.parse().ok()).unwrap_or(60.0);
                        let r = state.get_mut(&self.route).unwrap();
                        r.hold_until = r.hold_until.max(now + (after + 60.0 + 1.0) / self.div);
                    }
                    let seen = h.get("x-rate-limit-account-state").cloned().unwrap_or_default();
                    self.log(&format!("get-done i={i} status={status} state={seen}"));
                    status
                }
                Err(e) => {
                    // lost in transport: the hit stays counted
                    self.log(&format!("get-done i={i} status=0 wire={}", e.replace(' ', "_")));
                    0
                }
            };
            self.last_get = Some((i, sent, boot_now()));
            self.write_handover(false, &state);
            drop(lock);
            return Some(status);
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 7 {
        eprintln!("usage: handover <world-dir> <host:port> <div> <who> <route> <n> [--control trust-held|no-lock|no-pad]...");
        std::process::exit(2);
    }
    let mut ctl = Controls::default();
    let mut rest = a[7..].iter();
    while let Some(flag) = rest.next() {
        match (flag.as_str(), rest.next().map(String::as_str)) {
            ("--control", Some("trust-held")) => ctl.trust_held = true,
            ("--control", Some("no-lock")) => ctl.no_lock = true,
            ("--control", Some("no-pad")) => ctl.no_pad = true,
            (f, v) => panic!("unknown flag {f} {v:?}"),
        }
    }
    catch_interrupts();
    let dir = PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).expect("world dir");
    let log = OpenOptions::new().create(true).append(true).open(dir.join("events.log")).expect("log");
    let n: usize = a[6].parse().expect("n");
    let mut s = Sender {
        dir, origin: a[2].clone(), div: a[3].parse().expect("div"), who: a[4].clone(), route: a[5].clone(), ctl,
        boot: boot_id(), pid: std::process::id(), log, last_get: None,
    };
    let controls: Vec<&str> = [(s.ctl.trust_held, "trust-held"), (s.ctl.no_lock, "no-lock"), (s.ctl.no_pad, "no-pad")]
        .iter().filter(|c| c.0).map(|c| c.1).collect();
    s.log(&format!("start n={n} controls={}", if controls.is_empty() { "none".into() } else { controls.join(",") }));
    let mut done = 0;
    for i in 0..n {
        if s.get(i).is_none() {
            break;
        }
        done += 1;
        if STOP.load(SeqCst) {
            break;
        }
    }
    if STOP.load(SeqCst) {
        let at = f64::from_bits(STOP_AT.load(SeqCst));
        let drained = match s.last_get {
            Some((i, sent, end)) if sent <= at && at <= end => i.to_string(),
            _ => "none".into(),
        };
        s.log(&format!("interrupt at={at:.6} drained={drained}"));
        s.log(&format!("exit how=interrupted gets={done}"));
    } else {
        s.log(&format!("exit how=normal gets={done}"));
    }
}

type Headers = std::collections::HashMap<String, String>;
fn http(origin: &str, method: &str, path: &str) -> Result<(u16, Headers), String> {
    let mut s = TcpStream::connect(origin).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let req = format!("{method} {path} HTTP/1.1\r\nHost: {origin}\r\nUser-Agent: handover-prototype\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).map_err(|e| e.to_string())?;
    let head = buf.split_once("\r\n\r\n").map_or(buf.as_str(), |(h, _)| h);
    let mut lines = head.split("\r\n");
    let status = lines.next().and_then(|l| l.split(' ').nth(1)).and_then(|x| x.parse().ok()).ok_or("no status")?;
    let headers = lines.filter_map(|l| l.split_once(": ").map(|(k, v)| (k.to_ascii_lowercase(), v.to_string()))).collect();
    Ok((status, headers))
}
