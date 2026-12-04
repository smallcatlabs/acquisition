//! One line of JSON: every clock and every boot identity this platform
//! offers, read at one instant. Run before and after a suspend, a
//! hibernation, a shutdown and a restart; `README.md` says what each
//! pair of lines is expected to show.

use std::time::{SystemTime, UNIX_EPOCH};

fn wall() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn q(s: &str) -> String {
    format!(
        "\"{}\"",
        s.trim().replace('\\', "\\\\").replace('"', "\\\"")
    )
}

#[cfg(unix)]
mod sys {
    #[repr(C)]
    pub struct Timespec {
        pub sec: i64,
        pub nsec: i64,
    }
    extern "C" {
        pub fn clock_gettime(id: i32, ts: *mut Timespec) -> i32;
    }
    pub fn clock(id: i32) -> Option<f64> {
        let mut ts = Timespec { sec: 0, nsec: 0 };
        // SAFETY: `ts` is a valid timespec for the call to fill.
        let rc = unsafe { clock_gettime(id, &mut ts) };
        (rc == 0).then(|| ts.sec as f64 + ts.nsec as f64 / 1e9)
    }
}

#[cfg(target_os = "linux")]
fn fields() -> Vec<(&'static str, String)> {
    let num = |v: Option<f64>| v.map(|x| format!("{x:.6}")).unwrap_or("null".into());
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let btime = read("/proc/stat")
        .lines()
        .find_map(|l| l.strip_prefix("btime ").map(str::to_owned))
        .unwrap_or_default();
    vec![
        ("platform", q("linux")),
        ("boot_id", q(&read("/proc/sys/kernel/random/boot_id"))),
        ("proc_stat_btime", q(&btime)),
        ("clock_monotonic", num(sys::clock(1))),
        ("clock_monotonic_raw", num(sys::clock(4))),
        ("clock_boottime", num(sys::clock(7))),
    ]
}

#[cfg(target_os = "macos")]
fn fields() -> Vec<(&'static str, String)> {
    #[repr(C)]
    struct Timebase {
        numer: u32,
        denom: u32,
    }
    extern "C" {
        fn mach_absolute_time() -> u64;
        fn mach_continuous_time() -> u64;
        fn mach_timebase_info(info: *mut Timebase) -> i32;
        fn sysctlbyname(
            name: *const u8,
            old: *mut u8,
            oldlen: *mut usize,
            new: *const u8,
            newlen: usize,
        ) -> i32;
    }
    let num = |v: Option<f64>| v.map(|x| format!("{x:.6}")).unwrap_or("null".into());
    let mut tb = Timebase { numer: 0, denom: 0 };
    // SAFETY: `tb` is a valid struct for the call to fill.
    unsafe { mach_timebase_info(&mut tb) };
    let secs = |ticks: u64| ticks as f64 * tb.numer as f64 / tb.denom.max(1) as f64 / 1e9;
    let raw = |name: &str| -> Vec<u8> {
        let mut buf = vec![0u8; 256];
        let mut len = buf.len();
        let c = format!("{name}\0");
        // SAFETY: the name is NUL-terminated and `buf` holds `len` bytes.
        let rc =
            unsafe { sysctlbyname(c.as_ptr(), buf.as_mut_ptr(), &mut len, std::ptr::null(), 0) };
        if rc != 0 {
            return Vec::new();
        }
        buf.truncate(len);
        buf
    };
    let text = |name: &str| {
        let b = raw(name);
        String::from_utf8_lossy(&b)
            .trim_end_matches('\0')
            .to_owned()
    };
    // A `struct timeval`: two 64-bit words on every Mac this runs on.
    let timeval = |name: &str| {
        let b = raw(name);
        if b.len() < 12 {
            return "null".to_owned();
        }
        let sec = i64::from_ne_bytes(b[0..8].try_into().unwrap_or([0; 8]));
        let usec = i32::from_ne_bytes(b[8..12].try_into().unwrap_or([0; 4]));
        format!("{:.6}", sec as f64 + usec as f64 / 1e6)
    };
    vec![
        ("platform", q("macos")),
        ("kern_bootsessionuuid", q(&text("kern.bootsessionuuid"))),
        ("kern_uuid", q(&text("kern.uuid"))),
        ("kern_boottime", timeval("kern.boottime")),
        ("kern_sleeptime", timeval("kern.sleeptime")),
        ("kern_waketime", timeval("kern.waketime")),
        ("clock_monotonic", num(sys::clock(6))),
        ("clock_monotonic_raw", num(sys::clock(4))),
        ("clock_uptime_raw", num(sys::clock(8))),
        // SAFETY: both take no argument and only read a counter.
        (
            "mach_absolute",
            format!("{:.6}", secs(unsafe { mach_absolute_time() })),
        ),
        (
            "mach_continuous",
            format!("{:.6}", secs(unsafe { mach_continuous_time() })),
        ),
    ]
}

#[cfg(windows)]
fn fields() -> Vec<(&'static str, String)> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTickCount64() -> u64;
        fn QueryPerformanceCounter(count: *mut i64) -> i32;
        fn QueryPerformanceFrequency(freq: *mut i64) -> i32;
        fn QueryUnbiasedInterruptTime(time: *mut u64) -> i32;
    }
    #[link(name = "mincore")]
    extern "system" {
        fn QueryInterruptTime(time: *mut u64);
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn NtQuerySystemInformation(class: u32, info: *mut u8, len: u32, ret: *mut u32) -> i32;
    }
    let (mut biased, mut unbiased, mut qpc, mut freq) = (0u64, 0u64, 0i64, 1i64);
    // SAFETY: each pointer is to a live local of the type the call fills.
    unsafe {
        QueryInterruptTime(&mut biased);
        QueryUnbiasedInterruptTime(&mut unbiased);
        QueryPerformanceCounter(&mut qpc);
        QueryPerformanceFrequency(&mut freq);
    }
    // SystemTimeOfDayInformation (class 3): BootTime is its first
    // 64-bit word, a FILETIME (100 ns since 1601).
    let mut tod = [0u8; 48];
    let mut ret = 0u32;
    // SAFETY: `tod` is 48 writable bytes, the length passed.
    let rc = unsafe { NtQuerySystemInformation(3, tod.as_mut_ptr(), 48, &mut ret) };
    let boot_ft = i64::from_ne_bytes(tod[0..8].try_into().unwrap_or([0; 8]));
    let boot_unix = boot_ft as f64 / 1e7 - 11_644_473_600.0;
    // SAFETY: takes no argument.
    let tick = unsafe { GetTickCount64() };
    vec![
        ("platform", q("windows")),
        ("interrupt_time", format!("{:.6}", biased as f64 / 1e7)),
        (
            "unbiased_interrupt_time",
            format!("{:.6}", unbiased as f64 / 1e7),
        ),
        ("tick_count64", format!("{:.3}", tick as f64 / 1e3)),
        ("qpc", format!("{:.6}", qpc as f64 / freq.max(1) as f64)),
        ("nt_boot_time_rc", format!("{rc}")),
        ("nt_boot_time_unix", format!("{boot_unix:.6}")),
    ]
}

fn main() {
    let w = wall();
    let mut out = vec![("wall", format!("{w:.6}"))];
    out.extend(fields());
    // What a derived boot time would be: the wall clock less each
    // clock that claims to count from boot.
    let body: Vec<String> = out.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
    println!("{{{}}}", body.join(","));
}
