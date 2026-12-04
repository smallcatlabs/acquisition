# bootclock — a boot's identity and the clocks, on three platforms

The first doubt of `roadmap/briefs/hindsight-4-design.md`. A hand-over
carries a clock reading and the boot it was taken in, and the next
sender must know two things: that the machine has not booted since,
and how long ago the reading was taken.

`bootclock` prints one line of JSON: the wall clock, every clock the
platform offers that claims to count from boot, and every candidate
for a boot's identity. It has no dependency, so it builds anywhere
with `cargo build --release --offline`.

## What is required, and what is only wanted

- **Required:** a reading that never runs ahead of real time within a
  boot, and one boot told from the next. A reader that says "another
  boot" when there was none costs one HEAD; one that misses a boot
  compares readings from two unrelated counters.
- **Wanted:** a clock that counts through a suspend. One that stops
  makes old hits look young, which only waits longer than it must.

## The predictions, written before any run but Linux's first line

| Platform | Across a suspend | Across a restart |
| --- | --- | --- |
| Linux | `boot_id` the same; `clock_boottime` grows by the suspend, `clock_monotonic` does not | `boot_id` new; both clocks start again |
| macOS | `kern_bootsessionuuid` the same; `mach_continuous` and `clock_monotonic_raw` grow by the sleep, `mach_absolute` and `clock_uptime_raw` do not; `clock_monotonic` not known | the uuid new; every clock starts again |
| Windows | `nt_boot_time_unix` the same; `interrupt_time` and `tick_count64` grow by the sleep, `unbiased_interrupt_time` does not; `qpc` not known | the boot time new; every clock starts again |

Windows has two more cases, and no prediction is held firmly for
either: a hibernation, and a shutdown under fast startup, which
hibernates the kernel and is expected to look like a resume, not a
boot. And one more for the boot time there: whether stepping the wall
clock moves it.

Linux is not run through a suspend or a restart here: the lead works
on the only Linux machine at hand. Its row rests on the kernel's own
documentation of `boot_id` and `CLOCK_BOOTTIME`.

## The results (2026-12-03)

**Windows 11** (a KVM guest, `win-dev`; `bootclock` built there with
no change, `mincore` linked for `QueryInterruptTime`):

| Reading | `interrupt_time` | NT boot time (unix) | Registry `BootId` |
| --- | ---: | ---: | ---: |
| after a boot | 38.2 | …103.500 | 12 |
| wall clock stepped an hour on | 39.2 | …703.498 (+3,600) | |
| wall clock stepped back | 40.0 | …103.496 (3.7 ms off) | |
| before a restart | 51.7 | …103.496 | 12 |
| after the restart | 17.1 | …159.500 | 13 |
| after a shutdown and a start, twice | 20.7 | …261.500 | 15 |

- A restart starts every clock again, as predicted.
- The NT boot time is no identity: it is the wall clock less the
  uptime, it moved an hour when the wall clock did, and it came back
  3.7 ms from where it was. An equality on it would call every
  correction of the wall clock a boot.
- `BootId` (`HKLM\SYSTEM\CurrentControlSet\Control\Session
  Manager\Memory Management\PrefetchParameters`, readable by any
  user) steps by one a boot, a restart or a shutdown and start alike.
- **A sleep was not measured.** The guest went to S3 and hung on
  waking, one processor spinning and no display, so the row for a
  suspend rests on Microsoft's documentation that the interrupt time
  counts a sleep and the unbiased one does not. Hibernation and fast
  startup are not offered by this guest's firmware and were not run.
- The guest's wall clock stood two hours ahead of the host's
  throughout, which is its own argument for trusting no wall clock.

**macOS 27.2.1** (an M4 MacBook Air, up 24 days, 38 sleeps in its
power log), from one reading and no sleep forced:

| Clock | Reading (s) | |
| --- | ---: | --- |
| `mach_continuous`, `clock_monotonic_raw` | 2,104,469.16 | count through a sleep |
| `mach_absolute`, `clock_uptime_raw` | 2,056,098.20 | do not: 13.4 hours behind |
| `clock_monotonic` | 2,104,461.55 | the wall clock less `kern.boottime`, to 0.1 ms; 7.6 s behind the continuous clock |

- The prediction held: the continuous clock is the one that counts a
  sleep, and `Instant`'s clock (`clock_uptime_raw`) does not.
- `clock_monotonic`, which was not known, follows the wall clock's
  corrections and is not wanted.
- **Across a restart** (the owner's, the same evening):
  `kern.bootsessionuuid` read `6B08C408…` on three runs before it and
  `13D2F369…` after, and every clock started again (98 s on each,
  92 s on `clock_monotonic`), as predicted. `kern.uuid` did not
  change: it names the kernel, not the boot.

**Linux**: not run through a suspend or a restart, as said above.

## What the runs changed in the reasoning

A clock that counts from boot errs safely across a boot nobody
noticed. A reading taken in an earlier boot, compared with one taken
in this boot, gives an elapsed time shorter than the real one by the
gap between the two boots, or a negative one, which is itself the
sign of a boot (the restart above: 17.1 after 51.7). Shorter makes
old hits look young, the side that only waits. So a boot's identity
is not what keeps the clock honest. What it is for is a loss of
power: a hand-over's last writes may never have reached the disk, so
the file can be older than the last sends, and only "another boot"
says so.
