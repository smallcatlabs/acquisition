Reviewer: a Claude model, the author's family; no outside reviewer was installed.

- ad019b95c (interlock-1, #595). The done-when holds only in part. The grep line, the daemon line and the rule 8 tests hold as written, and each named line sits at the number the message gives (288, 376, 283, 261 with 252–253, 343, 424). The adversary line holds only against three excuses that decision 6 does not grant and "Not in scope" rules out (finding 1). The tests failing with their lines taken out, the seed batches and the gate are not verified, because they need execution.

**Findings**

1. **P2.** `crates/acquisition-pacing/tests/sim/mod.rs:537-546` and the module doc at :40-56. Shape 1.
   - **What is wrong:** decision 6 grants one excuse, and "Not in scope" forbids "a change to pacing-3's checkers or excuses beyond decision 6". Yet the adversary batches pass only because three more refusals are excused under an adversary: a restriction no state shows, after a refusal whose answer never came, and a probe on an unlearned endpoint.
   - **The reading:** the message counts 7, 4, 4, 2 and 2 refusals under these three names across the four batches. By its own account seeds 1513 and 11773 fail without them. So the line "seeds 0 to 999 pass under each adversary" is met only against a wider judge than the brief set.
   - **The rule a fix must hold:** keep each new excuse only once a ruling or the owner accepts it as something the interlock does not hold. Otherwise strengthen the interlock until the excuse can go.
   - **Who meets it:** only the simulation's adversaries now. Step 3 meets it when the limiter is wrong in front of the judge.
   - The message discloses all of this, which is why this is P2 and not P1. It still has to be decided before interlock-2 is written against these checkers.

2. **P3.** `crates/acquisition-pacing/src/interlock.rs:48-67`. Shape 3 (sibling sentence) and shape 7 (one fact read in two places). Same cause as finding 1.
   - **What is wrong:** the module's "What it does not hold" leaves out two gaps the simulation excuses as "where the interlock is told less than GGG knows".
     - A probe on an unlearned endpoint, refused inside a restriction no report had placed it under (the model's reading 5). The file's first bullet covers only the counted send.
     - A start after a refusal whose answer never came. On a learned endpoint, a send that is cut or that meets N35 has no 60 s hold under rule 6. The next start then meets a restriction the interlock never heard of. Under the model's reading 4 that start's 429 also restarts the restriction.
   - **The reading:** the file lists `Retry-After` and rule 7's dropped report, but neither of these two. Decision 8 makes this doc the statement step 3's registry entry is drafted from.
   - **The rule a fix must hold:** the file's list and the simulation's excuses name the same set.
   - **Who meets it:** a real account whenever an answer is lost after GGG refused it. That is rare, because it needs an earlier send let into a window the interlock did not know was full.

3. **P3.** `crates/acquisition-pacing/tests/sim/mod.rs:537-542`. Shape 1.
   - **What is wrong:** the excuse "a restriction no state shows" is keyed only on "no third field above zero in any `-State` header". It is not keyed on the case its comment names, a restriction whose window a reshape took away (reading 10).
   - **The reading:** every generated and observed window has a restriction of 5 s or more (`generate.rs:31,36`, `world.rs`), so an over-limit 429 always shows one and the excuse fires only in the reading-10 case. A world with a zero-second restriction would excuse an ordinary full-window 429, which is exactly the fault rule 4 exists to catch.
   - **The rule a fix must hold:** require a reshape on the refused send's counters before the excuse applies.
   - **Who meets it:** only a hand-made world.

4. **P3.** `crates/acquisition-pacing/tests/sim/mod.rs:319-327`. Shape 1.
   - **What is wrong:** the veto's "refusals by rule" does not count what its label says. `No::Until` carries the latest instant any rule names, so a refusal is filed under whichever rule waits longest.
   - **The reading:**
     - A refusal by spacing together with a window is filed under rule 4, which is why "rule 1: none" will always print.
     - `WhenASendEnds` on a learned endpoint is filed under rule 3 even when rule 4's busy set it: a window filled by sends that are open and not yet heard.
     - `told` is never pruned and is matched by exact millisecond, so a window that ends at the same millisecond as an earlier restriction is filed under rule 5.
     - Everything else falls through to "rule 6".
   - **The rule a fix must hold:** label the table "the rule naming the latest instant", or have the test read the rule some other way. The 2,462 refusals under "rule 6" in particular are a fall-through count, not rule 6's.
   - **Who meets it:** only the reader of the message.

5. **P3.** `crates/acquisition-pacing/tests/sim/seeds.rs:228-235`. Shape 2.
   - **What is wrong:** `a_fresher_report_of_an_older_request_is_dropped_on_record` asserts only that seed 62593 under the eager adversary fails with some "refused: ".
   - **The reading:** if rule 7 were fixed, it stays green on any other refusal fault that lands on that seed. If the generator changes, it goes red without saying that rule 7 is the reason.
   - **The rule a fix must hold:** assert the refused send's number, or that a report dropped by rule 7 preceded it on its counter, the way the failure text could name it.
   - **Who meets it:** a later worker on the generator or on rule 7.

**Cases the brief accepts**

- The first counted send on an endpoint no report has named, and a start on a learned endpoint beside a blind send on another endpoint that shares a counter (the design's first "does not hold", C219's one over).
- Foreign hits, a reshape and a remap before the next report. This includes the two seeds (357, 814) where the limiter's C219 dating from the end of a send with no report holds longer than rule 4.
- A lifetime's start begins unlearned.
- The gap between `check` and `start` across the ladder, which is interlock-3's to show (decision 7).
- The mutation run's file is left untouched, including its header comment, which does not name the interlock its glob now examines. "Not in scope" covers this. The weekly `test ! -s missed.txt` will judge the three pins the message says were not run again.
- The veto was not run in the mixed world. The done-when names no world for it.
- An `Instant` overflow from a period longer than `Policy::parse` bounds. It arises only from a hand-made `Policy`, and the file's doc states it.

**What I did not check, and why**

- Every execution claim, because the review was read-only and nothing was to be run. That covers the seed batches and their excuse counts, the veto's 3,033 refusals and its mean times, the tests failing with each line removed, rule 8's peak of 42, the mutation results and the gate.
- Whether the sim's `taught` and the interlock's `learned` agree in every state. A report with a policy mismatch, for one, might differ.
- Whether a HEAD the model counts (`Head::Counted`, after a remap) can go uncounted by rule 4 when rule 7 drops its report.
- The weekly mutation run's extra time, now that the five new pacing batches judge every mutant.

**Nitpicks for cases unlikely in practice**

Findings 3, 4 and 5.

**About the brief, the plan or this prompt**

- Decision 6 ("the checkers' one new excuse") and "Not in scope" left no room for what the adversaries actually needed. The brief should have said how a worker brings a needed excuse to the owner: stop, or build and flag. Instead the worker did both at once.
- The brief asks for "the mean wait of a job", but what was measured is the mean time from submission to end. The message says what it counts, but the brief's word should match it.
- The design's "What it does not hold" and the file's own list now differ (`Retry-After`, rule 7). The prompt's shape 7 helped here, but the brief could have named the file's doc as the list the simulation's excuses must equal.
