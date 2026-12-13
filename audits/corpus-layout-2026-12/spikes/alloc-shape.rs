//! A model of the proposed corpus: N immutable buffers (one a location)
//! plus chunked append-only tables that survive, replaced `--loads` times.
//! Prints a checkpoint line after each reload and, under `--hold`, waits
//! for a line on stdin (drive.py reads the process there).
//!
//! shape model [--mix owner|synth] [--total-mb 400] [--tables-mb 50]
//!       [--order overlap|dropfirst] [--carry PCT] [--cure none|mmap|arena]
//!       [--mmap-min-kb 16] [--relief] [--grow] [--scratch-mb N] [--loads 40] [--hold]
//! shape probe <bytes> <count> [--hold]

use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

#[cfg(feature = "mi")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const PAGE: usize = 16 * 1024;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.unit().max(1e-12), self.unit());
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mix {
    Owner,
    Synth,
}

fn draw(mix: Mix, r: &mut Rng) -> usize {
    match mix {
        // median 3 KB, a tail to 100 KB
        Mix::Owner => ((3000.0 * (1.1 * r.normal()).exp()) as usize).clamp(128, 100 * 1024),
        Mix::Synth => 36 * 1024 + (r.next() % (8 * 1024)) as usize,
    }
}

fn round_page(n: usize) -> usize {
    n.div_ceil(PAGE) * PAGE
}

unsafe fn map(len: usize) -> *mut u8 {
    let p = unsafe {
        libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0)
    };
    assert!(p != libc::MAP_FAILED, "mmap failed");
    p as *mut u8
}

/// One generation's arena: chunks from mmap, bump-allocated, all unmapped
/// when the last buffer in it is dropped.
struct Arena {
    chunks: Mutex<(Vec<(usize, usize)>, usize, usize)>, // chunks, current ptr, left
}
const CHUNK: usize = 4 << 20;
impl Arena {
    fn new() -> Arc<Arena> {
        Arc::new(Arena { chunks: Mutex::new((Vec::new(), 0, 0)) })
    }
    fn take(&self, len: usize) -> *mut u8 {
        let mut g = self.chunks.lock().unwrap();
        let need = len.next_multiple_of(16);
        if need > CHUNK / 4 {
            let l = round_page(need);
            let p = unsafe { map(l) };
            g.0.push((p as usize, l));
            return p;
        }
        if g.2 < need {
            let p = unsafe { map(CHUNK) };
            g.0.push((p as usize, CHUNK));
            g.1 = p as usize;
            g.2 = CHUNK;
        }
        let p = g.1;
        g.1 += need;
        g.2 -= need;
        p as *mut u8
    }
}
impl Drop for Arena {
    fn drop(&mut self) {
        for &(p, l) in &self.chunks.lock().unwrap().0 {
            unsafe { libc::munmap(p as *mut _, l) };
        }
    }
}

enum Store {
    Heap(Box<[u8]>),
    Map(usize, usize),
    Arena(usize, usize, Arc<Arena>),
}

struct Buf(Store);
impl Buf {
    fn len(&self) -> usize {
        match &self.0 {
            Store::Heap(b) => b.len(),
            Store::Map(_, l) | Store::Arena(_, l, _) => *l,
        }
    }
}
impl Drop for Buf {
    fn drop(&mut self) {
        if let Store::Map(p, l) = self.0 {
            unsafe { libc::munmap(p as *mut _, round_page(l)) };
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cure {
    None,
    Mmap,
    Arena,
}

struct Opts {
    mix: Mix,
    total: usize,
    tables: usize,
    overlap: bool,
    carry: u64,
    cure: Cure,
    mmap_min: usize,
    relief: bool,
    grow: bool,
    scratch: usize,
    loads: usize,
    hold: bool,
}

fn make(len: usize, fill: u8, o: &Opts, arena: Option<&Arc<Arena>>) -> Arc<Buf> {
    let store = match (o.cure, arena) {
        (Cure::Arena, Some(a)) => {
            let p = a.take(len);
            unsafe { std::ptr::write_bytes(p, fill, len) };
            Store::Arena(p as usize, len, Arc::clone(a))
        }
        (Cure::Mmap, _) if len >= o.mmap_min => {
            let p = unsafe { map(round_page(len)) };
            unsafe { std::ptr::write_bytes(p, fill, len) };
            Store::Map(p as usize, len)
        }
        _ if o.grow => {
            let mut v: Vec<u8> = Vec::new();
            let piece = [fill; 256];
            while v.len() < len {
                let n = (len - v.len()).min(256);
                v.extend_from_slice(&piece[..n]);
            }
            Store::Heap(v.into_boxed_slice())
        }
        _ => Store::Heap(vec![fill; len].into_boxed_slice()),
    };
    Arc::new(Buf(store))
}

fn build(g: u64, prev: Option<&Vec<Arc<Buf>>>, o: &Opts) -> Vec<Arc<Buf>> {
    let mut r = Rng(0x9E3779B97F4A7C15 ^ (g.wrapping_mul(0x2545F4914F6CDD1D) | 1));
    let arena = (o.cure == Cure::Arena).then(Arena::new);
    let fill = (g % 251) as u8 + 1;
    if let (Some(prev), true) = (prev, o.carry > 0) {
        return prev
            .iter()
            .map(|b| {
                if r.next() % 100 < o.carry {
                    Arc::clone(b)
                } else {
                    make(draw(o.mix, &mut r), fill, o, arena.as_ref())
                }
            })
            .collect();
    }
    let mut out = Vec::new();
    let mut total = 0;
    while total < o.total {
        let len = draw(o.mix, &mut r);
        total += len;
        out.push(make(len, fill, o, arena.as_ref()));
    }
    out.shrink_to_fit();
    out
}

fn relief() {
    #[cfg(feature = "mi")]
    {
        unsafe extern "C" {
            fn mi_collect(force: bool);
        }
        unsafe { mi_collect(true) };
    }
    #[cfg(not(feature = "mi"))]
    {
        unsafe extern "C" {
            fn malloc_zone_pressure_relief(zone: *mut libc::c_void, goal: libc::size_t) -> libc::size_t;
        }
        unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
    }
}

fn checkpoint(hold: bool, line: String) {
    let mut s = std::io::stdout().lock();
    let _ = writeln!(s, "{line}");
    let _ = s.flush();
    if hold {
        let mut l = String::new();
        let _ = std::io::stdin().lock().read_line(&mut l);
    }
}

fn scratch(mb: usize) {
    if mb == 0 {
        return;
    }
    if std::env::var_os("SCRATCH_EXACT").is_some() {
        let mut v: Vec<u64> = Vec::with_capacity((mb << 20) / 8);
        for i in 0..(mb << 20) / 8 {
            v.push(i as u64);
        }
        std::hint::black_box(&v);
        return;
    }
    let mut v: Vec<u64> = Vec::new();
    for i in 0..(mb << 20) / 8 {
        v.push(i as u64);
    }
    std::hint::black_box(&v);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_default();
    if mode == "probe" {
        let size: usize = args.next().unwrap().parse().unwrap();
        let count: usize = args.next().unwrap().parse().unwrap();
        let hold = args.next().as_deref() == Some("--hold");
        let mut keep = Vec::new();
        for _ in 0..count {
            keep.push(vec![1u8; size].into_boxed_slice());
        }
        checkpoint(hold, format!("{{\"checkpoint\":\"held\",\"size\":{size},\"count\":{count}}}"));
        drop(keep);
        checkpoint(hold, format!("{{\"checkpoint\":\"freed\",\"size\":{size},\"count\":{count}}}"));
        std::thread::sleep(std::time::Duration::from_secs(10));
        checkpoint(hold, format!("{{\"checkpoint\":\"later\",\"size\":{size},\"count\":{count}}}"));
        relief();
        checkpoint(hold, format!("{{\"checkpoint\":\"relief\",\"size\":{size},\"count\":{count}}}"));
        return;
    }
    let mut o = Opts {
        mix: Mix::Owner,
        total: 400 << 20,
        tables: 50 << 20,
        overlap: true,
        carry: 0,
        cure: Cure::None,
        mmap_min: 16 * 1024,
        relief: false,
        grow: false,
        scratch: 0,
        loads: 40,
        hold: false,
    };
    while let Some(a) = args.next() {
        let mut val = || args.next().expect("value");
        match a.as_str() {
            "--mix" => o.mix = if val() == "synth" { Mix::Synth } else { Mix::Owner },
            "--total-mb" => o.total = val().parse::<usize>().unwrap() << 20,
            "--tables-mb" => o.tables = val().parse::<usize>().unwrap() << 20,
            "--order" => o.overlap = val() == "overlap",
            "--carry" => o.carry = val().parse().unwrap(),
            "--cure" => {
                o.cure = match val().as_str() {
                    "mmap" => Cure::Mmap,
                    "arena" => Cure::Arena,
                    _ => Cure::None,
                }
            }
            "--mmap-min-kb" => o.mmap_min = val().parse::<usize>().unwrap() * 1024,
            "--relief" => o.relief = true,
            "--grow" => o.grow = true,
            "--scratch-mb" => o.scratch = val().parse().unwrap(),
            "--loads" => o.loads = val().parse().unwrap(),
            "--hold" => o.hold = true,
            x => panic!("{x}?"),
        }
    }
    // the tables: chunks of 256 KiB that survive every reload, one more a reload
    let mut tables: Vec<Box<[u8]>> = (0..o.tables / (256 << 10)).map(|_| vec![7u8; 256 << 10].into_boxed_slice()).collect();
    checkpoint(o.hold, "{\"checkpoint\":\"open\"}".into());
    let mut held: Option<Vec<Arc<Buf>>> = None;
    for g in 1..=o.loads as u64 {
        if !o.overlap && o.carry == 0 {
            held = None;
            if o.relief {
                relief();
            }
        }
        scratch(o.scratch);
        let next = build(g, held.as_ref(), &o);
        held = Some(next); // the old one, where it was alive, drops here
        tables.push(vec![9u8; 256 << 10].into_boxed_slice());
        if o.relief {
            relief();
        }
        let corpus = held.as_ref().unwrap();
        let buf_bytes: usize = corpus.iter().map(|b| b.len()).sum();
        let table_bytes: usize = tables.iter().map(|t| t.len()).sum();
        checkpoint(
            o.hold,
            format!(
                "{{\"checkpoint\":\"reload\",\"load\":{g},\"buffers\":{},\"buffer_bytes\":{buf_bytes},\"table_bytes\":{table_bytes},\"pid\":{}}}",
                corpus.len(),
                std::process::id()
            ),
        );
    }
}
