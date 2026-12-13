//! The reload mode of `corpus-bytes.rs`, copied, under a chosen allocator:
//! default the system's, `--features mi` mimalloc, `--features trace` the
//! system's behind a recorder of every allocation of at least TRACE_MIN
//! bytes (its size, address and stack) written to $TRACE_FILE.
//!
//! reloadx <store-dir> [--loads N] [--hold] [--collect]

use std::io::{BufRead, Write};
use std::sync::Arc;
use std::time::Instant;

use acquisition_search::Holder;
use acquisition_search::Request;
use acquisition_search::answer::Membership;
use acquisition_store::{Annotations, Index, Store, annotations_path};
use serde_json::{Value, json};

type Failed = Box<dyn std::error::Error>;

#[cfg(feature = "mi")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "trace")]
#[global_allocator]
static ALLOCATOR: trace::Tracing = trace::Tracing;

#[cfg(feature = "trace")]
mod trace {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};

    pub const TRACE_MIN: usize = 8 * 1024;
    static FD: AtomicI32 = AtomicI32::new(-2);
    const SEEN: usize = 1 << 14;
    static SEEN_TABLE: [AtomicU64; SEEN] = [const { AtomicU64::new(0) }; SEEN];

    thread_local! {
        static INSIDE: Cell<bool> = const { Cell::new(false) };
    }

    fn fd() -> i32 {
        let f = FD.load(Ordering::Relaxed);
        if f != -2 {
            return f;
        }
        let name = b"TRACE_FILE\0";
        let path = unsafe { libc::getenv(name.as_ptr() as *const _) };
        let f = if path.is_null() {
            -1
        } else {
            unsafe { libc::open(path, libc::O_WRONLY | libc::O_CREAT | libc::O_APPEND | libc::O_TRUNC, 0o644) }
        };
        FD.store(f, Ordering::Relaxed);
        f
    }

    struct Line {
        buf: [u8; 96],
        n: usize,
    }
    impl Line {
        fn new() -> Line {
            Line { buf: [0; 96], n: 0 }
        }
        fn byte(&mut self, b: u8) {
            if self.n < self.buf.len() {
                self.buf[self.n] = b;
                self.n += 1;
            }
        }
        fn num(&mut self, mut v: u64, radix: u64) {
            let mut tmp = [0u8; 24];
            let mut i = 0;
            loop {
                let d = (v % radix) as u8;
                tmp[i] = if d < 10 { b'0' + d } else { b'a' + d - 10 };
                i += 1;
                v /= radix;
                if v == 0 {
                    break;
                }
            }
            while i > 0 {
                i -= 1;
                self.byte(tmp[i]);
            }
        }
        fn write(&self, fd: i32) {
            unsafe { libc::write(fd, self.buf.as_ptr() as *const _, self.n) };
        }
    }

    pub fn mark(n: u64) {
        let f = fd();
        if f < 0 {
            return;
        }
        let mut l = Line::new();
        l.byte(b'C');
        l.byte(b' ');
        l.num(n, 10);
        l.byte(b'\n');
        l.write(f);
    }

    fn event(kind: u8, ptr: *mut u8, size: usize, stack: bool) {
        let f = fd();
        if f < 0 {
            return;
        }
        let mut hash = 0u64;
        if stack {
            let mut frames = [std::ptr::null_mut::<libc::c_void>(); 28];
            let n = unsafe { libc::backtrace(frames.as_mut_ptr(), frames.len() as i32) } as usize;
            // frames 0..3 are this recorder and the allocator's shim
            let skip = 3.min(n);
            let mut h: u64 = 0xcbf29ce484222325;
            for fr in &frames[skip..n] {
                h ^= *fr as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            hash = h | 1;
            let mut slot = (hash as usize) & (SEEN - 1);
            let mut first = false;
            for _ in 0..SEEN {
                let cur = SEEN_TABLE[slot].load(Ordering::Relaxed);
                if cur == hash {
                    break;
                }
                if cur == 0 {
                    if SEEN_TABLE[slot]
                        .compare_exchange(0, hash, Ordering::Relaxed, Ordering::Relaxed)
                        .is_ok()
                    {
                        first = true;
                        break;
                    }
                    continue;
                }
                slot = (slot + 1) & (SEEN - 1);
            }
            if first {
                let mut l = Line::new();
                l.byte(b'S');
                l.byte(b' ');
                l.num(hash, 16);
                l.byte(b' ');
                l.num((n - skip) as u64, 10);
                l.byte(b'\n');
                l.write(f);
                unsafe { libc::backtrace_symbols_fd(frames[skip..].as_ptr(), (n - skip) as i32, f) };
            }
        }
        let mut l = Line::new();
        l.byte(kind);
        l.byte(b' ');
        l.num(ptr as u64, 16);
        l.byte(b' ');
        l.num(size as u64, 10);
        if stack {
            l.byte(b' ');
            l.num(hash, 16);
        }
        l.byte(b'\n');
        l.write(f);
    }

    fn guarded(f: impl FnOnce()) {
        let ok = INSIDE.try_with(|c| {
            if c.get() {
                false
            } else {
                c.set(true);
                true
            }
        });
        if ok == Ok(true) {
            f();
            let _ = INSIDE.try_with(|c| c.set(false));
        }
    }

    pub struct Tracing;

    unsafe impl GlobalAlloc for Tracing {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(l) };
            if l.size() >= TRACE_MIN {
                guarded(|| event(b'A', p, l.size(), true));
            }
            p
        }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            let p = unsafe { System.alloc_zeroed(l) };
            if l.size() >= TRACE_MIN {
                guarded(|| event(b'A', p, l.size(), true));
            }
            p
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            if l.size() >= TRACE_MIN {
                guarded(|| event(b'F', p, l.size(), false));
            }
            unsafe { System.dealloc(p, l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
            let q = unsafe { System.realloc(p, l, new) };
            if l.size() >= TRACE_MIN {
                guarded(|| event(b'F', p, l.size(), false));
            }
            if new >= TRACE_MIN {
                guarded(|| event(b'A', q, new, true));
            }
            q
        }
    }
}

#[cfg(not(feature = "trace"))]
mod trace {
    pub fn mark(_: u64) {}
}

fn out(line: Value) {
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
}

fn checkpoint(hold: bool, name: &str, mut more: Value) {
    more["checkpoint"] = json!(name);
    more["pid"] = json!(std::process::id());
    out(more);
    if hold {
        let mut line = String::new();
        let _ = std::io::stdin().lock().read_line(&mut line);
    }
}

fn opened(dir: &str) -> Result<(std::path::PathBuf, Annotations), Failed> {
    let mock = std::path::Path::new(dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let intent = match std::fs::symlink_metadata(annotations_path(&mock, uuid)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Annotations::open_memory_for(uuid)?,
        _ => Annotations::open_read_only_for(&mock, uuid)?,
    };
    Ok((account.facts_path(&mock), intent))
}

fn request(membership: Membership) -> Result<Request, Failed> {
    let r = json!({ "scope": { "realm": "pc", "membership": membership.as_str() } });
    Ok(serde_json::from_value(r)?)
}

#[cfg(feature = "mi")]
fn collect() {
    unsafe extern "C" {
        fn mi_collect(force: bool);
    }
    unsafe { mi_collect(true) };
}

#[cfg(not(feature = "mi"))]
fn collect() {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut libc::c_void, goal: libc::size_t) -> libc::size_t;
    }
    unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
}

fn main() -> Result<(), Failed> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: reloadx <store-dir> [--loads N] [--hold] [--collect]")?;
    let (mut loads, mut hold, mut coll) = (40usize, false, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--loads" => loads = args.next().ok_or("--loads N")?.parse()?,
            "--hold" => hold = true,
            "--collect" => coll = true,
            other => return Err(format!("{other}?").into()),
        }
    }
    let (path, intent) = opened(&dir)?;
    let store = Store::open_read_only(&path)?;
    checkpoint(hold, "open", json!({}));
    let holder = Holder::new();
    for n in 0..loads {
        let membership = if n % 2 == 0 { Membership::Live } else { Membership::All };
        let r = request(membership)?;
        trace::mark(n as u64 + 1);
        let t = Instant::now();
        let corpus: Arc<_> = holder.corpus(&r, &store, &intent)?;
        let items = corpus.items().len();
        drop(corpus);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if coll {
            collect();
        }
        checkpoint(hold, "reload", json!({ "load": n + 1, "membership": membership.as_str(), "items": items, "ms": ms }));
    }
    Ok(())
}
