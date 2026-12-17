Reviewed by a model of the author's family (Claude Opus), no outside reviewer being installed (C177).

- `roadmap/briefs/interlock-design.md` at `b40ccaa6b`: a builder could not start from it as it stands. Four of its nine rules, as written, let through sends GGG's stated limits would refuse (rules 2, 4, 6, 8). Decision 2 asks the judge at an instant earlier than the send's handoff, so rule 1 does not hold invariant 1's 200 ms on the wire.

## Findings

1. **The rules, rule 6 (an unlearned route): the rule does not require the HEAD, so any caller gets one blind counted send on every route, after a restart too.** Changes what gets built.
   - Reading: "A counted send may start only alone on its route, and never within 60 s of a counted send on it that ended with no report." Nothing requires an uncounted send to have gone first.
   - Sequence 1: learned route R1 fills counter X. R2 has never been sent on, but GGG has it on X (N6: two leagues' stash routes share one counter). A caller that skips C223's HEAD sends a counted GET on R2. It is alone on R2, so rule 6 lets it start, and GGG answers 429.
   - Sequence 2: decision 7 starts every route unlearned. The limiter's wait outlives a restart (C211, "a wait … across a restart"); the interlock's does not. A counted GET in the first second after a restart can therefore land on a window that is still full.
   - The design's goal ("a bug in the limiter then costs a wait and never a request GGG would refuse") is false for every route the daemon has not yet sent on. Limiter mutants M6/M7/M10 are the shape that breaks it.
   - "For the owner" says rule 6 as written "keeps C223's ruling that a failed HEAD opens its route". It is looser than C223: C223 opens a route only after a HEAD. So the owner is offered the wrong pair of choices.
   - Smallest change: a counted send on an unlearned route may start only after an uncounted send on it ended with no usable report, or when the route is declared to need no HEAD (C32's `NO_HEAD_ROUTES` and the token route). The declared list is a new input the interlock trusts, as the prototype's `declare_alone` was. Name it under Decisions, and restate the owner's question as "a failed HEAD opens one blind GET a minute" against "HEADs alone until learned".

2. **The rules, rule 8 (forgetting): it drops a report while its restriction still stands, and drops a send that has no named counters before rule 6's 60 s.** Changes what gets built.
   - Reading: a send or a report is dropped once "ended, and older than the longest period any report has named for its counters, with the 100 ms".
   - Restriction sequence: a report on `stash-list-request-limit` (`10:15:60`, ground truth N23's table) shows a restriction of 60 s. Rule 8 drops that report 15.1 s after it was heard. Rule 5 then holds nothing, a start at 16 s goes, and GGG answers 429.
   - Blind-send sequence: a blind counted send that ended with no report has no counters, so no period is named for it. Rule 8 can drop it at once, which erases rule 6's 60 s. That is the prototype's hole 1 (unbounded blind GETs) back again.
   - Rule 8's opening clause ("only when it can change no answer") would cover both cases. Its concrete test is the one a builder codes.
   - Smallest change: keep a report until both its windows and its restriction have expired, and keep a send with no named counters 60 s after its end. Better still, make the concrete test "dropped only when every rule's own horizon for it has passed", naming rules 4, 5 and 6.

3. **The rules, rules 4 and 7 (a full window, the newer report): together they lose a hit GGG counted, which the prototype kept.** Changes what gets built.
   - Readings: rule 4 counts "the counted sends permitted since that report's request". Rule 7 drops "a report from a request older than the held one's".
   - Sequence (window max 2):
     1. Blind send B on R2 starts at t0. It is on X, which nobody yet knows.
     2. Send A on R1, known to be on X, starts at t0+200 ms. A arrives first, and its report says 1 hit.
     3. B arrives and is counted, so the server holds 2. B's report says 2, but its request is older than A's, so rule 7 drops it.
     4. Rule 4 counts 1 hit, plus no sends permitted since A's request (B started before it). That is 1 < 2, so a third send C goes, and GGG refuses it.
   - This is not C219's "one over". The one over is the two sends already out. C starts after both were answered.
   - The prototype counted every own send that was "heard or ended at or after the report's request" (`poc/acquisition-pacing/src/interlock.rs`, `may_start`). Its section 8.2 credits it with removing the one-over 429s.
   - Rule 7 also has to keep a dropped report's counters. Rule 3 adds them to the open sends, and B's lane is learned only from its own report.
   - Smallest change:
     - Rule 4: "the counted sends not heard or ended before that report's request started".
     - Rule 7: "an older report's hits are dropped; the counters it names are still added (rule 3)".

4. **The rules, rule 2 (scope): a documented scope makes a route unlearned, and an unlearned route that gets reports has no window at all.** Changes what gets built.
   - `Client` is one of GGG's three documented scopes (N8). The daemon's `rule_label` names it, and its `policy_state_key` shares any scope that is not `Account`.
   - Under rule 2, a report naming `Client` "teaches nothing", so the route stays unlearned.
   - Rule 6's 60 s holds only after a send that "ended with no report". A `Client` report is a report, so the route's counted GETs go one after another, each as soon as the last is answered, 200 ms apart and with no window. GGG refuses them once its `Client` limit is reached.
   - Smallest change: a rule named anything but `Account` counts once for every account, as `Ip` does. It may over-wait but never floods, which is the limiter's own choice.

5. **Decisions, decision 2, with rule 1 (spacing): the interlock is asked before the ladder and before `begin`, but the send's start is read after them.** Changes what gets built.
   - `Lanes::step` reads `at = choke.now()` after `ladder.admit` (which may write the trial out, C217) and after `begin` (the job's row, C225). Its doc says this is "so the spacing counts from the request's leaving".
   - The interlock's `now` is earlier by that I/O. Sequence:
     1. GET A is permitted at t=0 and handed off at t=0+io.
     2. HEAD B, which has no `begin`, is permitted and handed off at t=200 ms.
     3. The two starts are 200 − io ms apart. The limiter's own spacing stops this today, but the interlock does not, and it is the judge the design means to rely on.
   - A permit the ladder (`Wait`, `Trial`) or `begin` (`false`) then refuses has no way back but `ended`. That counts as a counted send that ended with no report:
     - it uses up a window slot until period + 100 ms;
     - it moves the spacing;
     - on an unlearned route it starts rule 6's 60 s hold.
     
     Each retry while another trial is out adds another such permit.
   - Smallest change: split the call in two.
     - A pure `check(endpoint, counted, now)`, asked where decision 2 puts it.
     - A `start` that mints the permit at the handoff instant.
     
     Every rule only frees with time, and both calls run under the one hold of the limiter's lock, so a check passed at `now` still passes at `at`. A `start` that refuses after a passed check is then a bug, and fails closed.

6. **Decisions, decision 3 (the permit is the proof): `counted` is still the caller's word.** Changes what gets built.
   - Problem 1: a caller that passes `counted = false` for a GET skips rules 4 and 6. Section 8.6 of `poc-kernel.md` names this trust as the first one a type removes. The design says only that counted "is read from the permit", not that the method sent is.
   - Problem 2: the league route's HEAD is counted (N39). An uncounted start that a full window does not refuse therefore spends a hit GGG counts.
   - Smallest change:
     - Step 3 sends HEAD exactly when the permit is uncounted, and a POST only under a counted permit.
     - Rule 4 refuses an uncounted start too while the report that filled the window stands. HEADs stay allowed once that report expires, so a window reported at max 0 cannot stop its route for good.

7. **The rules, rule 3 (one a lane): "unanswered" is not defined, and it decides when a lane frees.** Changes what gets built.
   - Invariant 1 is pinned by `c222_each_send_holds_its_lane_until_its_body_completes`, and the prototype held the lane until `ended`.
   - Rule 4 speaks of "heard or ended" and the interface has both calls, so a builder could free the lane at `heard`.
   - Smallest change: "unanswered: not yet `ended`".

8. **"Not in this design": the discovery overlap is not on the list of excuses, but rule 6 as written produces it.** Changes what gets built in steps 1 and 2.
   - Two unlearned routes on one counter may each have a blind send out: C219's one over, and C222's "two sends already out".
   - The simulation counts these as excused. `interlock-1`'s and `interlock-2`'s done-when lines judge "no refusal but an excused one" and "shared a counter with an unanswered one" without saying so.
   - Smallest change: add "the one over C219 names, at discovery, and a send's overlap with one on a counter no report had named for it" to the excused list, or take finding 1's rule, which leaves only that overlap.

9. **The rules, rules 3 and 6: "route" and "endpoint" are used for one notion.** Wording.
   - Rule 3 says a *route* is learned, then speaks of sends on its *endpoint*. Rule 6 says "alone on its route".
   - `Account` counters differ per account (N37), so learning has to be per endpoint (`route@account`), as the prototype's `known` map was.
   - Say "endpoint" throughout.

10. **Decisions, decision 6: C32's `/profile` is never learned.** Wording.
    - `/profile` is declared policyless and answers without headers. Under rule 6, every GET on it after the first waits 60 s in the interlock, which the limiter waives.
    - So refusals in production will not be "rare enough to log" on that route until step 3 settles it.
    - Name it, or take the declared list from finding 1.

11. **Inputs: counts with no command beside them** ("163 lines", "15 bugs", "10,000 seeded runs", "625 to 282"; C174). Wording.
    - Cite `poc-kernel.md` sections 8.2 to 8.5 as the measurement's home, or drop the figures.

12. **The rules: whether the nine rules enter the registry, and when, is left open.** Wording.
    - The code of step 1 depends on them. Step 3 moves how invariant 1 is held, which is the owner's class (C170).
    - Say whether they become a `decisions/network.md` entry before `interlock-1`'s code or only at step 3.

## What I did not check

- I did not run the prototype or its simulation (read-only brief), so the sequences above are worked by hand against the rules' text, not replayed.
- I did not read `decisions/network.md` beyond the named entries and C211. A ruling on `Client` scope elsewhere could change finding 4.
- I did not check N23's restriction figures against live captures.

## Form and prompt

- The design brief has no "Find first", "Done when" or "Rules" sections. For a design that carries rules into two briefs this is reasonable, but the template does not say so, and a reviewer has nothing in the brief to check those sections against.
- The prompt asks for the most severe finding first, but several findings here interact (1, 3 and 8). I ordered them by how directly each lets a refused send through.
