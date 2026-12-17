Reviewed by a model of the author's family (a Claude model), which C177 asks a review to say in its first line.

- `f0644cf3d` (interlock-2, #595): the done-when lines a reading can check hold (the worlds' table, the bugs' table, a trace printed, only `crates/acquisition-pacing/tests/` touched); the search's result, the cut's time and the gate are not verified (execution); decision 8 is unmet for B15 and B16 by the message's own word, and finding 1 says why B16's stated reason is not the cause.

**Findings**

1. **P2.** `crates/acquisition-pacing/tests/search.rs:103-107`, with `:647-666`, `:706-708` and the world at `:410-425`. Shapes 1 and 2.
   - **What is wrong:** the search asks `start` only where `check` has just passed, so an answer that forgetting changes (rule 8) has no judge, and the doc puts B16's miss down to path length when it is the client and the world.
   - **The reading:** in "a restriction longer than its period" (1:1:3) both endpoints count on the one counter.
     - `/a` starts at 0 and is answered at once. `/b` starts at 200, is refused, and its report heard at 200 names 3 s.
     - From then every `check` on either endpoint is refused until 3,300 ms and no send is open. With `/a` left unnamed instead, rule 6 holds it 60 s.
     - So no `heard`, `ended` or `start` can fall between 1,300 ms (the report's hits go) and 3,300 ms on a path of any length, not only of four starts.
     - With B16 in, `check(/b)` at 3,200 ms (a time the search visits, 100 ms before the instant named) still says "until 3,300" from the value nothing forgot. `start(/b)` at 3,200 forgets first and permits. The two calls disagree and the search never asks the second.
     - In the daemon another route's `heard` or `ended` falls in that gap in ordinary use. A start at 1,300 ms is then let in and GGG refuses it until 3,200. So B16 does change what the model can see, and decision 8's second arm is not shown for it.
   - **The rule a fix must hold:** where `check` refuses, `start` on a copy at that instant refuses too. This is the converse of the judgement at `:706-708` and is rule 8 judged at every state; it finds B16 after two starts in the cut. The doc's reason then says what the search cannot reach and why.
   - **Who meets it:** a later change to `forget`. Today only `interlock.rs`'s `rule_8_` tests and the simulation hold it.

2. **P2.** `search.rs:84-85` and `:937-943`, against the module's own `:99-102`. Shapes 1 and 7.
   - **What is wrong:** "dropped as older" excuses the whole counter until a later request's report, in a search where, by the doc's own sentence, a dropped report tells nothing the interlock does not count itself. It can only pass a fault.
   - **The reading:** "two routes sharing a policy" (1:1:1 and 2:2:2), four starts.
     - Probe `/a@x` at 0, answered at once.
     - Counted `/a@x` at 200, arriving late at 500.
     - Probe `/b@x` at 400, answered at once; its report is held.
     - At 500 the counted send's report is heard and dropped by rule 7. The search writes `(c, Dropped, 200)`.
     - The interlock as it stands counts that send among rule 4's others and refuses `/a@x` until 1,600 ms.
     - An interlock that left a send out once its report was dropped would let `/a@x` start at 600 ms. The model refuses it for the hit at 500, a send the interlock permitted on a learned endpoint and heard. The search excuses it by name.
     - The same holds in the cut, in the restriction's world: a dropped report's restriction not taken is excused. The count reads zero even there, because the set's order names "unnamed counted" first (finding 6).
     - This fault exists only where the taint stands, so no clean path finds it.
     - The simulation reads the same line narrower (`sim/mod.rs:59-60`: a foreign hit or a reshape only that report told). One line of "What it does not hold" has two readings.
     - A blind send whose own report is dropped also keeps its "unnamed counted" taint (`:937-943` clears nothing), though rule 7 still teaches its counters and rule 5 its restriction.
   - **What could be removed:** the taint. Keep the goal. The whole search's count for this excuse is zero, so nothing else moves. Alternatively grant it only where the remap fell between the two reports. Either way the dropped send's own report should clear its own taint.
   - **Who meets it:** a later change to rule 7 or to rule 4's count, in the either-order case alone.

3. **P3.** `search.rs:76-77`, `:751-755`, `:890`. Shape 1.
   - **What is wrong:** "A blind send rule 6 forbids is excused nothing" is not what the code does. Such a send has `blind` none, and `blind.or(tainted…)` then gives it any taint on its counters, including the taint of the very send whose hold it breaks.
   - **The reading:** the restriction's world, two starts.
     - `/a` starts at 0, is answered with no headers and counted. This writes `(c, Unnamed, 0)` and puts `/a` quiet from 0.
     - An interlock with no 60 s hold lets `/a` start again at 200. The model refuses it (1 of 1). This is C219's fault itself.
     - The search counts it under "unnamed counted" and goes on.
   - B12 is still found (161 states, by the table). That can only be on a path where the first send never reached the server and so left no taint. The path that did reach it is excused.
   - **The rule a fix must hold:** a start rule 6 forbids is a counterexample at its start, as rules 1 and 3 are. The search already keeps `first`, `route_open` and `endpoint_open`. At the least, a flight records that its endpoint was unnamed and no taint excuses it.
   - **Who meets it:** a fault in rule 6 that shows only after a blind send that arrived. In "a declared route of each kind" nothing else shares the counter, so nothing there ever clears the taint.

4. **P3.** `search.rs:65-68`, `:296-301`, `:895-905`, `:946-948`, `:993-1005`. Shape 1. One cause for four widths: a taint says "this counter is excused", not "this fact is unknown to the interlock".
   - **No end in time.** A blind hit lives one period and a restriction its seconds, and the taint stands for the rest of the path when no report comes.
   - **No check of which counter refused.** A send on Account-x is excused by a taint on the Ip counter it shares. The 429's own State shows which window is at its maximum or restricted.
   - **Cleared by the wrong test.** A taint goes only by a report whose request arrived after the taint was written. "Lost refusal" is written at the bare hearing or the end, and "dropped" at the hearing. A report made after the cause but before that write tells the interlock everything and clears nothing.
   - **A refused free probe taints.** One whose answer is lost writes "lost refusal" (`:993-1005`), though by the model's reading 5 it restricted nothing.
   - None of these is reached with a later fault to mask in four starts, findings 2 and 3 aside.
   - **The rule a fix must hold:** an excuse covers a refusal only on the counter the refusal names, only while the excused arrival can still be its cause, and until a report the server made after that arrival is heard and held.
   - **Who meets it:** a deeper search, or a world with a longer restriction.

5. **P3.** `search.rs:657`, `:662`, `:768-782`, `:977-986`, `:1144`. Shape 2 (checklist: a stress that never reaches what it claims).
   - **What is wrong:** each goal is weaker than its name.
     - "A refusal until an instant" is met by spacing after the first start in every world.
     - "Until a send ends" is met at the first state of every undeclared world, by rule 6's "needs its probe". So U and W show no refusal by rule 3, 4 or 5 was reached.
     - The rule-3 judgement itself is not vacuous: a probe open with a late end on a named endpoint and a start asked 200 ms later reaches it, and B4 can be found no other way, since rule 4 still counts an open counted send. But no goal would fail if it stopped being reached.
     - "A probe with no report, then a counted send" and "the hold ending" do not ask that the endpoint was still unnamed. A bare probe, a probe with a report, then an ordinary counted start meets S.
     - "Filled, freed and filled again" does not ask that the second fill's send was let in by the server.
     - In the whole search a world's goals are the union of its eleven bucket jobs (`:1144`), so the ten one-second-bucket jobs are judged by nothing they reach.
   - **The rule a fix must hold:** a goal names its rule. W on a learned endpoint beside an open send. U past spacing on a full window and inside a restriction. S and H at a start with `blind == Some(Unnamed)`. F with a 200. Each job has its own list.
   - **Who meets it:** a later edit to the fates or the time moves that stops reaching a rule, with the test still green.

6. **P3.** `search.rs:884-893`, `:757-765`, and the message's "Excuses used". Shape 1.
   - **What is wrong:** the counts by name do not say what they count, and "excused nothing" is not what a zero shows.
   - **The reading:**
     - A refusal is filed under `blind` first, then under the first taint in the set's order (counter, then the enum's order). "Dropped as older" beside "unnamed counted" on one counter always reads as the latter.
     - The counts are edges of the state graph summed over the bucket jobs.
     - "Beside an open send" counts starts, refused or not, including beside a send that never reaches the server. The others count refusals.
     - Three of the seven excuses fire nowhere, so nothing runs their code on a refusal. No test shows that taking a used excuse out turns the search red (checklist: a breaker on each side).
   - **The rule a fix must hold:** a count says its unit. A refusal is counted under every excuse that covers it, or under the one without which it fails.

7. **P3.** `search.rs:487-532` and `:15-16`.
   - **What is wrong:** the visited set keeps 128 bits from two lanes of one rotate-xor-multiply hasher of the search's own, fed the same words. A collision skips a state and its subtree unseen. The message says so; the doc's "keeps each once" and its "The cuts" do not, though decision 4 asks every cut be named there.
   - **The rule a fix must hold:** name it under "The cuts", and pin on the cut that a set of whole states counts the same 427,056.
   - **Who meets it:** nobody at these sizes if the lanes behave. Nothing shows they do.

8. **P3.** `search.rs:91-94` (shape 11) and `:892` (done-when "the rule broken").
   - "Sixteen of nineteen bugs" is a build's count written into a code comment. Its list is in the commit message alone and cannot be run again from the tree.
   - A model refusal's trace names no rule, only "the model refused a send no excuse covers". The answer's State line is printed, which is what a blind judge has.

**Cases the brief accepts**

- An interlock that refuses for ever passes ("Not in scope": whether jobs end).
- No other tool's hit, no reshape, no wrong claim ("Not in scope").
- The cuts the doc names (decision 4): each fate alone, one length of late, three or four starts, one tick, the 66 s horizon, a bucket of one size.
- The gate's cut tries the sliding window alone (decision 9).
- No workflow: the whole search runs on request.
- The excuses that are lines of "What it does not hold" (decision 5): the unnamed counted send and the one beside it, a lost refusal until a later request's report, the remap until the next report on its endpoint. Each is counted. The cost is wrong only where findings 2 to 4 say.
- B9 not found: the model's clock is the interlock's. Decision 8's second arm is shown for this one.
- The bugs were applied by the orchestrating session and not a sub-agent, and three of them (B16b, B17, B18) were written by it. The message says so. The cost is that those three were not written blind.
- The builder saw `5e19afa83`'s message, which names the simulation's excuses, and one private type name. The message says so. The brief forbids the simulation's code, not that message.

**What I did not check, and why**

- Anything that needs a run: no counterexample, the 248,777,150 states and each world's row, the nineteen bugs' results and state counts, the three "fails N tests" lines, the cut's 5.0 s, the gate, and whether the printed `EXH=1` command runs as printed.
- By which judgement each bug was found. That B4 and B5 fall to rule 3's and B12 to a send lost before it arrived is my reading of the code, not a trace.
- The model against `docs/design/network-ground-truth.md`. I read the model's code and its stated readings, not the claims.
- Windows: the message says it was not run there.
- The limiter and the daemon: the commit touches neither.

**Nitpicks for cases unlikely in practice**

Findings 4, 6, 7 and 8, and finding 5's S, H and F.

**About the brief, the plan or this prompt**

- Decision 5 makes every line of "What it does not hold" an excuse, while "Not in scope" removes other tools' hits; rule 7's line then has nothing to excuse here, and the brief should have said an excuse whose count must be zero is to be left out.
- The interlock's line on rule 7 does not say what is lost; the simulation reads it as a foreign hit or a reshape and the search as the counter, so it wants one wording in `interlock.rs`.
- The goal names three judgements; rules 6 and 8 can be judged at the start from what the search already keeps, and the brief could have asked for that.
- Decision 7's "a refusal of each kind" is met before any report is heard, because the interface has two kinds; it should name the rule refusing.
- Decision 8 gives no way to show "changes nothing the model can see", and two of three bugs ended as "nothing in any state reached".
- The bug list lives in the message alone, so decision 8 cannot be run again from the tree.
- The prompt's P scale is written for a product's faults; for a commit that is a judge I graded by whether a later fault in the interlock would pass it wholly (P2) or on some paths (P3).
- The first line this answer carries is C177's, not this prompt's; the prompt could state it.
