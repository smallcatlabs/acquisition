# What wiring the interlock bought

The lead's report, saved whole, after the owner said on 2026-12-17:

> yes, let's proceed with item one and see what it it allows us to
> retire before we decide to keep it or not.

The owner's answer to it, on 2026-12-18, was to leave the interlock as
it is and step back (`../ideas.md`, section 2). The measurement behind
the report follows it, in more detail than the report gave.

---

The interlock is wired in and works, but it does not pay for itself in deleted tests. It retired six tests (426 lines), and a measurement shows there is very little more to take. I recommend keeping it as safety insurance on the GGG registration, not as a way to shrink the test suite.

### What was done
- **Wired:** every send now needs the interlock's permit, asked after the limiter. A send the interlock refuses just waits.
- **Checked:** the full gate is green (2,194 tests). An outside review found nothing serious, only seven minor points; I fixed three and recorded why the other four wait.
- **Pushed:** all of it is on `claude/elegant-fermat-2nhy15`, nothing on `main`. GitHub's CI on the last commit was still running when I stopped.

### What it let us remove
| | Before wiring | Now |
| --- | --- | --- |
| Limiter test file (`spec.rs`) | 4,959 lines | 4,602 lines |
| Tests in the gate | 2,196 | 2,194 |
| Gate's test stage | 201 s | 191 s (within noise) |

- Two tests went because the interlock made what they asserted untrue.
- Four more went on evidence from the mutation run below.
- Three new tests pin the wiring itself.

### Why there is little more to take
I planted 107 faults in the limiter with a mutation tool and checked which tests notice.
- **Start decisions:** the pacing crate's own tests (simulation, model, interlock) catch every fault in the code that decides when a send starts, except one boundary case that only `pacing_table` catches and one equivalent case that nothing can catch.
- **Estimates and status:** the daemon's tables are the only tests that catch 28 faults in the ETAs, the liveness read and the status reads. Those tables have to stay.
- **Everything else in the file:** most of `spec.rs` tests the transport seam, bearer, session and response classification, which the interlock does not touch.

One more test (`account_rules_are_paced_per_account`, about 60 lines) meets the same bar, but ruling C31 names it as its pin, so that is yours to decide. The audit's estimate of 2,500 to 3,500 removable lines is not supported: the measured figure is about 430.

### What it buys instead
- A limiter bug now costs a wait instead of a request GGG would refuse.
- The known "one over" send during lane discovery no longer goes out.

### What it costs
- **Code:** 454 lines of interlock and 131 of wiring in production, plus about 1,900 lines of its own tests.
- **Stricter pacing in four places:**
  - the "one over" is gone;
  - a send whose route moves lanes holds both lanes until it ends;
  - two accounts' profile fetches, and their first league fetches, no longer overlap;
  - after a counted send with no report, the route's other unlearned accounts wait 60 s.
- **A new failure mode:** if the two judges ever disagreed about which routes are opened, a job would wait forever or the daemon would stop. No production path can reach this today, but no code guards it.
- **Estimates:** ETAs do not foresee a wait that only the interlock asks for.

### Loose ends
- The last commit message has one garbled sentence about the three start-decision faults. The correct reading: one is caught by nothing, one by four tests, one by `pacing_table` alone.
- The review was done by another Claude model, not an independent one.
- The review suggested two small removals I have not made: dropping the route parameter from the token POST, and putting both judges under one lock.

If you keep it, landing on `main` needs a local session and I will give you one paste-ready prompt for that. If you drop it, the wiring comes out and the interlock stays an unused judge in its crate.

---

## The measurement in detail

A mutation run plants one small fault at a time and asks which tests
notice. This one ran cargo-mutants 27.1.0 over
`crates/acquisition-pacing/src/limiter.rs` at commit `5049f6370`.

- 124 faults planted, 107 of them viable (the rest did not compile).
- **The pacing crate's own tests alone** (simulation, model,
  timelines, interlock): 76 caught, 5 of those as hangs, and 31 missed.
- **The 31 judged again by the daemon's `ratelimit` tests:** 29 caught,
  2 missed by both.
- **Where the 31 are:** 28 in reporting and estimate code
  (`eta_for`, `etas_for`, `simulate`, `lane_alone` and `policy_for`: 11;
  `is_live`: 8; `policyless_endpoints`: 4; `statuses` and
  `rule_statuses`: 2; `in_flight`: 2; `lane`: 1), one in the tests'
  own door `observe`, one in a `Display`, and three in the code that
  decides when a send starts.
- **The three start-decision faults:** one (`>` to `>=` in
  `Limiter::take`) is caught by nothing, one by four tests, and one by
  `pacing_table` alone. Commit `1b44abc64`'s message garbles this
  sentence; this is the correct reading.

What it means: the daemon's tables are the only holders of the
estimates, the liveness read and the status reads, so they stay. The
first audit's estimate of 2,500 to 3,500 removable lines became about
430 when measured.

How to repeat it: `cargo mutants --no-config --file <path>
--test-tool nextest`, with `-p acquisition-daemon` passed after `--`
to judge by the daemon's tests (the tool's own `--test-package` option
was ignored in this setup).

## The review's points left open

The cold review of the wiring is saved whole at
`roadmap/reviews/interlock-3-5049f637.md`: no serious finding, seven
minor. Not taken, with the reasons in commit `058a872eb`:

- the two judges could come to disagree about which routes are open,
  and a job would then wait for ever or the daemon stop; no production
  path reaches it, and removing the route parameter from the token
  POST is the structural cure;
- the wording of two rulings, which is the owner's;
- the tests' teaching door treats the two judges unequally;
- the scenario harness's journal check replays the limiter and the
  ladder alone, so it would accept the "one over";
- one lock over both judges would make the lock order a type.
