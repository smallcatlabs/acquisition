# An inventory of the tests: the first cut, and the buckets proposed

The owner, 2026-12-18, turning the question round:

> Instead of thinking backwards from a testing approach, I want to
> reason forward from (a) the product, (b) the code, and (c) the
> existing tests. What if we looked at the distribution of what the
> test code does now and use that to help us brainstorm changes. [...]
> How might we inventory and "bucket" the test code we have now? I
> suspect there are some places where there are a large number of small
> tests, and some places with a small number of large tests, and some
> patterns running across all this that we might be able to do
> something with.

This file holds what a script could count at once (sections 1 to 3),
what counting cannot say (section 4), and the buckets proposed for the
part that needs a reader (section 5). The reading has not been done.

The table behind it is `data/inventory/tests.csv`, one row per test,
made by `data/inventory/inventory.py` at `3adfdd857`. Seconds are from
one full gate run on a 4-core cloud machine.

## 1. The shape

2,173 tests hold 130,500 lines. Beside them stand 58,500 lines of
support code: harnesses, builders, models and fixtures written as code.

| Crate | Tests | Lines in tests | Median | 90th percentile | Largest | Support code | Its share of the test files | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| search | 556 | 31,679 | 47 | 107 | 313 | 15,627 | 35% | 242 |
| cli | 371 | 30,939 | 62 | 164 | 775 | 7,169 | 20% | 221 |
| daemon | 397 | 23,452 | 49 | 102 | 539 | 13,207 | 38% | 16 |
| store | 198 | 9,363 | 38 | 98 | 185 | 2,440 | 21% | 7 |
| plan | 154 | 9,133 | 49 | 113 | 216 | 3,507 | 28% | 3 |
| verbs | 151 | 8,826 | 45 | 113 | 339 | 2,751 | 26% | 32 |
| mcp | 104 | 5,785 | 37 | 122 | 339 | 3,197 | 36% | 33 |
| window | 72 | 3,773 | 43 | 97 | 183 | 883 | 23% | 17 |
| desktop | 43 | 3,174 | 62 | 134 | 256 | 1,647 | 34% | 115 |
| client | 42 | 2,319 | 43 | 90 | 224 | 3,526 | 71% | 9 |
| pacing | 59 | 1,198 | 19 | 32 | 80 | 3,884 | 76% | 42 |
| protocol | 22 | 738 | 29 | 47 | 174 | 548 | 48% | 0 |
| loopback | 3 | 141 | 20 | 113 | 113 | 71 | 33% | 0 |
| all | 2,173 | 130,532 | 46 | 115 | 775 | 58,457 | 33% | 737 |

By size, over the whole workspace:

| A test of | Tests | Lines |
| --- | --- | --- |
| 25 lines or fewer | 464 (21%) | 7,766 (6%) |
| 26 to 75 | 1,175 (54%) | 55,216 (42%) |
| 76 to 200 | 493 (23%) | 55,026 (42%) |
| over 200 | 41 (2%) | 12,524 (10%) |

By time:

| A test taking | Tests | Summed seconds |
| --- | --- | --- |
| under 0.1 s | 1,478 (68%) | 26 (3%) |
| 0.1 to 1 s | 537 (25%) | 146 (20%) |
| 1 to 5 s | 129 (6%) | 286 (39%) |
| 5 s or more | 26 (1%) | 279 (38%) |

## 2. What the text shows

Crude signals read from each test's text; the script's doc says how
each is read.

| Crate | Named for a ruling | Cites a ruling | Loops over a table | Uses a golden or fixture | Share of its text inside string literals |
| --- | --- | --- | --- | --- | --- |
| search | 34% | 35% | 37% | 11% | 23% |
| cli | 22% | 48% | 37% | 26% | 27% |
| daemon | 39% | 71% | 28% | 3% | 18% |
| store | 40% | 56% | 19% | 14% | 16% |
| plan | 51% | 77% | 23% | 40% | 13% |
| verbs | 34% | 66% | 28% | 5% | 15% |
| mcp | 7% | 39% | 48% | 3% | 25% |
| window | 10% | 0% | 40% | 0% | 15% |
| desktop | 0% | 23% | 28% | 0% | 33% |
| client | 67% | 69% | 10% | 5% | 15% |
| pacing | 0% | 5% | 7% | 8% | 16% |
| protocol | 73% | 45% | 36% | 0% | 18% |
| all | 32% | 50% | 31% | 13% | 21% |

## 3. What the first cut says

1. **The suite is not many small tests and a few large ones. It is
   about 2,000 medium ones.** The median test is 46 lines and nine in
   ten are under 115. Three quarters of the tests are between 26 and
   200 lines and hold 84% of the lines. The owner's two shapes exist
   only at the edges: the pacing crate has small tests (median 19)
   over a large engine, and the CLI has the giants (18 tests over 200
   lines hold a fifth of its lines; four wording tests of `web.rs` are
   400 to 775 lines each).
2. **A third of the test code is not tests.** 58,500 lines of support
   code that no earlier report looked at. Each crate has built its own
   world: the pacing crate's is three quarters of its test code, the
   client's (the shared process harness) seven tenths, the daemon's
   and search's over a third.
3. **Time and volume are two different populations.** 155 tests (7%)
   take 77% of the time; 26 of them take 38%. The other 2,000 tests
   take the rest between them. A change that shortens the gate works
   on about 150 tests. A change that lightens the code works on the
   2,000.
4. **Every test is built by hand, one at a time.** By a crude measure
   (same file, same set of helper calls) only 31 tests belong to a
   family of three or more of one shape. The repetition is inside the
   tests: a third of them loop over a table of cases.
5. **Half the tests cite a ruling, and a third are named for one.**
   In the plan crate, the daemon and the client it is two thirds to
   three quarters. This is the measured size of what the ruling
   registry asks of the tests.
6. **A fifth of the test code's text is string literals**: wording,
   JSON and queries typed into code. A third in the desktop, over a
   quarter in the CLI and the MCP.
7. **Twelve files hold 610 of the tests**, among them the verbs'
   `documents.rs` (72), the CLI's `seat_faults.rs` (71) and the
   limiter's `spec.rs` (60).

One correction to an earlier report: `types-and-proofs.md` took its
test sizes from an inventory whose reading of where a test ends was
fooled by braces in strings. It counted 2,128 tests and called
`a_tool_refusal_is_a_result_marked_is_error_with_its_kind` a 972-line
test; it is 194 lines. Its conclusions do not rest on those sizes.

## 4. What counting cannot say

A script sees where a test is and how long. It does not see what the
test is for. The questions that would drive new ideas are of that
second kind:

- How much test code stands behind each thing the product promises?
- How much of it would break if an internal changed and no user could
  tell?
- How much reaches a rare event on purpose, and how much walks the
  ordinary path?
- How much exists because a ruling asked, and how much because a
  fault was found?

## 5. The buckets proposed

One row per test, as now, with six judged columns beside the counted
ones. Each has a short closed list, so the rows can be pivoted.

**From the product: what would a user lose if this test were gone and
the bug shipped?** (`protects`)

- `ggg`: the standing with GGG (pacing, blocks, identity).
- `secrets-and-data`: a token, an annotation, the facts' history.
- `right-answer`: an answer the user acts on (what a search matches,
  a price, a plan's actions).
- `words`: what the user or an agent reads (wording, layout, help,
  offers, sizes).
- `keeps-working`: start, stop, recovery, upgrade, a refusal where a
  crash would be.
- `nothing`: the test machinery or a rule of the development process.

**From the code: what must stand still for it to keep passing?**
(`holds-still`)

- `boundary`: a process, the protocol, a public function, a file
  format.
- `inside`: a private field, a test-only door, the SQL schema, a
  helper's signature.
- `exact-text`: a sentence or a layout, character for character.

**From the test: how does it know the right answer?** (`oracle`)

- `typed`: a value written by hand.
- `recorded`: a golden or a fixture.
- `second-statement`: another implementation, or parity with another
  surface.
- `rule`: something true of every run.
- `capture`: a recording of the real site or the real API.
- `no-failure`: it only asks that nothing fail or hang.

**How does it get there?** (`path`)

- `ordinary`, `refusal` (an error the user caused), `forced` (a
  crash, a race, a corrupt file, a clock), `generated`.

**Why does it exist?** (`origin`)

- `ruling`, `fault` (a seat, a review, a live run, a bug),
  `feature`, `unknown`.

**Is the same thing held elsewhere?** (`overlap`)

- `no`, `lower-crate`, `other-frontend`, `same-crate`.

**How the columns would be filled.** About fifteen readers, each
given some 150 tests whole and the definitions above with worked
examples. One test in twenty is read by two readers, to measure how
far they agree; a bucket they cannot agree on is a bad bucket and is
redrawn. The lead checks a sample. The support code gets a smaller
pass of its own: which harness, who uses it, what it stands in for.

**What comes out.** The table with its judged columns, and the
pivots: lines and seconds by what is protected; what is protected
against how the answer is known; the share that holds internals
still; the share that takes a forced path; the share that a ruling or
a fault produced. The brainstorm starts from those.
