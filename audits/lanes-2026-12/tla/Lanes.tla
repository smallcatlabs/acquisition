------------------------------- MODULE Lanes -------------------------------
(***************************************************************************)
(* lanes-design.md, rules 2, 4 and 5 (with the share of 1 and 6 they need) *)
(* as a state machine, for lanes-0's questions 2 (closures), 3 (no wedge)  *)
(* and 4 (jobs). Time is counted in ticks: one tick is the shortest        *)
(* closure (Retry-After + 60 s with Retry-After 0), and a send's deadline  *)
(* (REQUEST_TIMEOUT, 60 s) is no longer than one tick, so no request is on *)
(* the wire across a tick (a model choice). Counts, spacing, the 60 s wait *)
(* of a lane no report reached and the padding are not modelled: a send   *)
(* is always allowed by its count, which only adds behaviours.             *)
(*                                                                         *)
(* Three copies of the closures:                                           *)
(*   cl  - the daemon's memory (lost at a crash),                          *)
(*   dcl - the closure file on disk,                                       *)
(*   gcl - a ghost: the closures the ladder makes of every answer the      *)
(*         server gave, including answers to requests whose daemon died    *)
(*         before reading them. The ghost never forgets. A send the ghost  *)
(*         says is under a standing closure is a violation of question 2.  *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Lanes,          \* the lanes (routes whose policy is known), e.g. {"A","B"}
    Jobs,           \* the jobs, fixed at the start (finitely many)
    LaneOf,         \* [Jobs -> Lanes]
    Flagged,        \* lanes whose route takes no HEAD (route table flag)
    MaxRung,        \* the cap's rung; Len(r) = r + 1 ticks
    RunLen,         \* "five in a row" (2 here)
    MaxRetry,       \* C26: MAX_429_RETRIES
    MaxCrash,       \* crashes (kill, power loss, panic) allowed
    MaxLoss,        \* starts that find the closure file unreadable
    MaxBad,         \* answers other than a 2xx the server may give
    BudgetKinds,    \* round 2: the kinds MaxBad counts
    MaxCancel,      \* cancels allowed
    Kinds,          \* the answer kinds the server may give
    \* --- guards (TRUE = as designed; FALSE = the guard removed) ---
    GSingleTrial,   \* "one send goes, the trial, and nothing else ... until answered"
    GOnlyTrial,     \* "Only the trial's answer changes a closure."
    GAllClosures,   \* "A send needs every closure over it open."
    GDisk,          \* "A closure is kept on disk."
    GOneInFlight,   \* "One send is in flight per lane."
    \* --- readings and remedies ---
    AtomicPickSend, \* TRUE: the running write and the send start are one step
    RecheckAtSend,  \* TRUE: the send start checks the closures again, and a job
                    \*       written running goes back to waiting if one stands
    WriteOrder,     \* "free" | "closureFirst" | "jobFirst": after an answer
    WriteAhead,     \* remedy: "no" | "rung" | "worst": before the trial starts, the
                    \*   file says closed again at its rung ("rung", the outcome of
                    \*   "none") or for the next rung's length ("worst", the outcome
                    \*   of "the same answer"), so a trial lost to a crash is not
                    \*   re-sent at once by the next lifetime
    CrashStartCloses,\* remedy: a start after a crash (not a clean exit) holds every
                    \*   scope (each lane and every lane) not already closed for the
                    \*   first rung, ended by a 2xx alone, since an answer may be lost
    RestoreFailsAfterCrash,\* remedy: after a crash a running row fails as interrupted
                    \*   instead of being re-queued (its answer may have been a block)
    HeadRunJoins,   \* reading: a HEAD's 5xx or 4xx joins the lane's run
    Head401FailsJob,\* reading: a HEAD's 401 fails the job that waited on it
    StaleKinds,     \* the answers a request whose daemon died may have had
    Mutant,         \* "none", or a deliberate fault that must break a property:
                    \*   "noRunningWrite" (the pick writes no row), "uncountedRetry"
                    \*   (C26's re-send not counted), "extraRetry" (one retry more than
                    \*   C26 allows), "replayDone" (the restore replays a done job)
    Cap             \* saturation of the ghost counters (keeps the state finite)

ALL      == "ALL"
Scopes   == Lanes \cup {ALL}
NoJob    == "none"
Terminal == {"done", "failed", "cancelled"}
OpenSt   == {"waiting", "running"}

(* Answer kinds:                                                           *)
(*  "ok"  a 2xx of GGG's          "q"  a 429 of GGG's (with its report)    *)
(*  "blk" a block (C129's verdict) "f" a 4xx of GGG's but 401 and 429      *)
(*  "cf"  a Cloudflare 5xx         "u"  a 401 of GGG's                     *)
(*  "none" no answer by the deadline                                       *)
AllKinds == {"ok", "q", "blk", "f", "cf", "u", "none"}
GGGOwn   == {"ok", "q", "f", "u"}
RunKinds == {"f", "cf"}

Len(r)   == r + 1
MaxLen   == MaxRung + 1
Min(a,b) == IF a < b THEN a ELSE b
Sat(x)   == Min(x + 1, Cap)

OffC        == [on |-> FALSE, kind |-> "q", rung |-> 0, rem |-> 0, trial |-> FALSE]
NewC(kd)    == [on |-> TRUE, kind |-> kd, rung |-> 0, rem |-> Len(0), trial |-> FALSE]
ScopesOf(l) == {l, ALL}
CheckScopes(l) == IF GAllClosures THEN {l, ALL} ELSE {l}

\* the answer the table names ends it
Ender(kd, k) == IF kd = "b" THEN k \in GGGOwn ELSE k = "ok"
\* "the same answer" closes it again one rung up
\* kind "x": the remedy's hold after a crash, standing in for any closure an
\* answer lost to the crash may have made: ended by a 2xx alone, and climbing
\* on any answer that climbs some kind
Same(kd, k)  == CASE kd = "b" -> k = "blk"
                  [] kd = "q" -> k = "q"
                  [] kd = "r" -> k \in RunKinds
                  [] kd = "x" -> k \in {"blk", "q"} \cup RunKinds

\* rule 4's ladder, applied to the trial's answer
Ladder(c, k) ==
    IF Ender(c.kind, k) THEN OffC
    ELSE IF Same(c.kind, k)
         THEN LET nr == Min(c.rung + 1, MaxRung)
              IN [on |-> TRUE, kind |-> c.kind, rung |-> nr, rem |-> Len(nr), trial |-> FALSE]
         ELSE [c EXCEPT !.rem = Len(c.rung), !.trial = FALSE]

\* the kind of closure an answer opens on scope s (or "" for none)
Opens(s, l, k, runAfter) ==
    IF s = ALL THEN (IF k = "blk" THEN "b" ELSE "")
    ELSE IF s # l THEN ""
    ELSE IF k = "q" THEN "q"
    ELSE IF runAfter >= RunLen THEN "r"
    ELSE ""

\* one closure after an answer of kind k on lane l
Apply(c, s, isTrial, k, l, runAfter, onlyTrial) ==
    IF isTrial /\ c.on THEN Ladder(c, k)
    ELSE IF ~c.on
         THEN (IF Opens(s, l, k, runAfter) # "" THEN NewC(Opens(s, l, k, runAfter)) ELSE c)
    ELSE IF ~onlyTrial /\ s \in ScopesOf(l) THEN Ladder(c, k)
    ELSE c

RunAfter(r0, k, head) ==
    IF k = "ok" THEN 0
    ELSE IF k \in RunKinds /\ (~head \/ HeadRunJoins) THEN Min(r0 + 1, RunLen)
    ELSE r0

\* the closure file holds scope, end and rung; never the trial
Strip(c) == IF ~c.on THEN OffC
            ELSE IF WriteAhead = "rung" /\ c.trial
                 THEN [c EXCEPT !.rem = Len(c.rung), !.trial = FALSE]
            ELSE IF WriteAhead = "worst" /\ c.trial
                 THEN [c EXCEPT !.rung = Min(c.rung + 1, MaxRung),
                                !.rem = Len(Min(c.rung + 1, MaxRung)), !.trial = FALSE]
                 ELSE [c EXCEPT !.trial = FALSE]

VARIABLES
    up,        \* the daemon runs
    cl, dcl, gcl,
    opened,    \* [Lanes -> BOOLEAN]: the route's opening step done this lifetime
    run, grun, \* the lane's run of failed answers (memory, ghost)
    fl,        \* the daemon's requests: picked (written running) or on the wire
    srv,       \* requests on the wire whose daemon died
    mjob, djob,\* the job rows: memory and disk
    pendJ, pendC, \* writes owed: job rows, the closure file
    crashes, losses, bad, cancels,
    \* ghost evidence for the properties
    vUnder,    \* a send started under a standing (ghost) closure
    vSecond,   \* a trial started while another trial of its scope was on the wire
    vBlocked,  \* a job's request reached the wire after a block answered it
    vNotRun,   \* a job's request reached the wire with its row not "running"
    wire,      \* [Jobs -> Nat]: times the job's request reached the wire
    extra,     \* sends whose previous send's answer was never read (restarts)
    c26,       \* C26's re-sends: a 429 read with retries left (granted in memory)
    unans, lastQ, blocked,
    lossMode, lossSends,
    unclean,   \* the last lifetime ended in a crash
    ev         \* the last step, for reading traces (left out of the VIEW)

view == <<unclean, up, cl, dcl, gcl, opened, run, grun, fl, srv, mjob, djob, pendJ, pendC,
          crashes, losses, bad, cancels, vUnder, vSecond, vBlocked, vNotRun,
          wire, extra, c26, unans, lastQ, blocked, lossMode, lossSends>>
vars == <<view, ev>>

JobRec == [st: OpenSt \cup Terminal, retries: 0..(MaxRetry + 1)]
CRec   == [on: BOOLEAN, kind: {"q","r","b","x"}, rung: 0..MaxRung, rem: 0..MaxLen, trial: BOOLEAN]
ReqRec == [lane: Lanes, job: Jobs \cup {NoJob}, head: BOOLEAN, st: {"picked","wire"},
           trialOf: SUBSET Scopes, gtrialOf: SUBSET Scopes]
StaleRec == [lane: Lanes, job: Jobs \cup {NoJob}, head: BOOLEAN, gtrialOf: SUBSET Scopes]

TypeOK ==
    /\ up \in BOOLEAN
    /\ cl \in [Scopes -> CRec] /\ dcl \in [Scopes -> CRec] /\ gcl \in [Scopes -> CRec]
    /\ opened \in [Lanes -> BOOLEAN]
    /\ run \in [Lanes -> 0..RunLen] /\ grun \in [Lanes -> 0..RunLen]
    /\ fl \subseteq ReqRec /\ srv \subseteq StaleRec
    /\ mjob \in [Jobs -> JobRec] /\ djob \in [Jobs -> JobRec]
    /\ pendJ \subseteq Jobs /\ pendC \in BOOLEAN

Init ==
    /\ up = TRUE
    /\ cl = [s \in Scopes |-> OffC] /\ dcl = cl /\ gcl = cl
    /\ opened = [l \in Lanes |-> FALSE]
    /\ run = [l \in Lanes |-> 0] /\ grun = run
    /\ fl = {} /\ srv = {}
    /\ mjob = [j \in Jobs |-> [st |-> "waiting", retries |-> 0]] /\ djob = mjob
    /\ pendJ = {} /\ pendC = FALSE
    /\ crashes = 0 /\ losses = 0 /\ bad = 0 /\ cancels = 0
    /\ vUnder = FALSE /\ vSecond = FALSE /\ vBlocked = FALSE /\ vNotRun = FALSE
    /\ wire = [j \in Jobs |-> 0] /\ extra = wire /\ c26 = wire
    /\ unans = [j \in Jobs |-> FALSE] /\ lastQ = unans /\ blocked = unans
    /\ lossMode = FALSE /\ lossSends = 0
    /\ unclean = FALSE
    /\ ev = <<"Init">>

-----------------------------------------------------------------------------
(* The send function: may a send on lane l start, by the closures c?       *)
Permit(l, c) ==
    \A s \in CheckScopes(l) :
        ~c[s].on \/ (c[s].rem = 0 /\ (~c[s].trial \/ ~GSingleTrial))

LaneBusy(l) ==
    IF GOneInFlight THEN \E r \in fl : r.lane = l
    ELSE Cardinality({r \in fl : r.lane = l}) >= 2

\* the scopes a send on l becomes the trial of
TrialsOf(l) == {s \in CheckScopes(l) : cl[s].on /\ cl[s].rem = 0}

MarkTrials(c, T) == [s \in Scopes |-> IF s \in T THEN [c[s] EXCEPT !.trial = TRUE] ELSE c[s]]

\* the ghost's view of a send starting on l: violations and its own trials
GBad(l)  == {s \in ScopesOf(l) : gcl[s].on /\ gcl[s].rem > 0}
GSec(l)  == {s \in ScopesOf(l) : gcl[s].on /\ gcl[s].rem = 0 /\ gcl[s].trial}
GTri(l)  == {s \in ScopesOf(l) : gcl[s].on /\ gcl[s].rem = 0 /\ ~gcl[s].trial}

\* the closure file, rewritten before the trial when the remedy is on
WriteAheadFor(T) ==
    IF WriteAhead # "no" /\ T # {} /\ GDisk
    THEN [s \in Scopes |-> IF s \in T THEN Strip([cl[s] EXCEPT !.trial = TRUE]) ELSE dcl[s]]
    ELSE dcl

\* bookkeeping common to every send start on lane l (HEAD or GET)
GhostOnSend(l) ==
    /\ vUnder' = (vUnder \/ GBad(l) # {})
    /\ vSecond' = (vSecond \/ GSec(l) # {})
    /\ gcl' = MarkTrials(gcl, GTri(l))
    /\ lossSends' = IF lossMode /\ GBad(l) \cup GSec(l) # {} THEN Sat(lossSends) ELSE lossSends

\* bookkeeping for a job's GET reaching the wire
JobOnSend(j) ==
    /\ wire' = [wire EXCEPT ![j] = Sat(@)]
    /\ extra' = IF unans[j] THEN [extra EXCEPT ![j] = Sat(@)] ELSE extra
    /\ unans' = [unans EXCEPT ![j] = TRUE]
    /\ vBlocked' = (vBlocked \/ blocked[j])

-----------------------------------------------------------------------------
(* Rule 2: a route's first send in a lifetime is one HEAD on its lane.     *)
(* It is no job's request; j is the job that waits on it.                  *)
Head(l, j) ==
    /\ up /\ l \notin Flagged /\ ~opened[l]
    /\ mjob[j].st = "waiting" /\ LaneOf[j] = l
    /\ ~\E r \in fl : r.lane = l
    /\ Permit(l, cl)
    /\ LET T == TrialsOf(l) IN
       /\ fl' = fl \cup {[lane |-> l, job |-> j, head |-> TRUE, st |-> "wire",
                          trialOf |-> T, gtrialOf |-> GTri(l)]}
       /\ cl' = MarkTrials(cl, T)
       /\ dcl' = WriteAheadFor(T)
    /\ GhostOnSend(l)
    /\ UNCHANGED <<unclean, up, opened, run, grun, srv, mjob, djob, pendJ, pendC, crashes,
                   losses, bad, cancels, vBlocked, vNotRun, wire, extra, c26,
                   unans, lastQ, blocked, lossMode>>

(* Rule 5: a lane takes a waiting job; its row is written running.         *)
(* With AtomicPickSend the send starts in the same step.                   *)
Pick(j) ==
    LET l == LaneOf[j] IN
    /\ up /\ mjob[j].st = "waiting"
    /\ (opened[l] \/ l \in Flagged)
    /\ ~LaneBusy(l)
    /\ Permit(l, cl)
    /\ mjob' = [mjob EXCEPT ![j].st = "running"]
    /\ djob' = IF Mutant = "noRunningWrite" THEN djob ELSE [djob EXCEPT ![j] = mjob'[j]]
    /\ pendJ' = IF Mutant = "noRunningWrite" THEN pendJ \cup {j} ELSE pendJ \ {j}
    /\ IF AtomicPickSend
       THEN LET T == TrialsOf(l) IN
            /\ fl' = fl \cup {[lane |-> l, job |-> j, head |-> FALSE, st |-> "wire",
                               trialOf |-> T, gtrialOf |-> GTri(l)]}
            /\ cl' = MarkTrials(cl, T)
            /\ dcl' = WriteAheadFor(T)
            /\ GhostOnSend(l)
            /\ JobOnSend(j)
            /\ vNotRun' = (vNotRun \/ djob'[j].st # "running")
            /\ UNCHANGED <<c26, lastQ>>
       ELSE /\ fl' = fl \cup {[lane |-> l, job |-> j, head |-> FALSE, st |-> "picked",
                               trialOf |-> {}, gtrialOf |-> {}]}
            /\ UNCHANGED <<unclean, cl, dcl, gcl, vUnder, vSecond, lossSends, wire, extra, c26,
                           unans, lastQ, vBlocked, vNotRun>>
    /\ UNCHANGED <<unclean, up, opened, run, grun, srv, pendC, crashes, losses, bad, cancels,
                   blocked, lossMode>>

(* The send starts, after the write.                                       *)
SendGo(r) ==
    LET l == r.lane  j == r.job IN
    /\ up /\ r \in fl /\ r.st = "picked"
    /\ (RecheckAtSend => Permit(l, cl))
    /\ LET T == TrialsOf(l) IN
       /\ fl' = (fl \ {r}) \cup {[r EXCEPT !.st = "wire", !.trialOf = T, !.gtrialOf = GTri(l)]}
       /\ cl' = MarkTrials(cl, T)
       /\ dcl' = WriteAheadFor(T)
    /\ GhostOnSend(l)
    /\ JobOnSend(j)
    /\ vNotRun' = (vNotRun \/ djob[j].st # "running")
    /\ UNCHANGED <<unclean, up, opened, run, grun, srv, mjob, djob, pendJ, pendC, crashes,
                   losses, bad, cancels, blocked, lossMode, c26, lastQ>>

(* A closure stood at the send start: the job goes back to waiting, an     *)
(* undo the design says is not needed.                                     *)
SendRevert(r) ==
    LET l == r.lane  j == r.job IN
    /\ RecheckAtSend
    /\ up /\ r \in fl /\ r.st = "picked"
    /\ ~Permit(l, cl)
    /\ fl' = fl \ {r}
    /\ mjob' = [mjob EXCEPT ![j].st = "waiting"]
    /\ djob' = [djob EXCEPT ![j] = mjob'[j]]
    /\ UNCHANGED <<unclean, up, cl, dcl, gcl, opened, run, grun, srv, pendJ, pendC, crashes,
                   losses, bad, cancels, vUnder, vSecond, vBlocked, vNotRun, wire,
                   extra, c26, unans, lastQ, blocked, lossMode, lossSends>>

\* MaxBad >= 99: no budget at all (the server need never answer 2xx), no counter kept
\* round 2 (A5): BudgetKinds are the answers the budget counts (all but a 2xx in round 1)
BadOK(k) == k \notin BudgetKinds \/ bad < MaxBad
BadNext(k) == IF k \notin BudgetKinds \/ MaxBad >= 99 THEN bad ELSE bad + 1

\* the job's fate in memory after its GET's answer (rule 4's "a job's fate")
Fate(jr, k) ==
    CASE k = "ok" -> [jr EXCEPT !.st = "done"]
      [] k = "q"  -> IF jr.retries < MaxRetry + (IF Mutant = "extraRetry" THEN 1 ELSE 0)
                     THEN [st |-> "waiting", retries |-> jr.retries + 1]
                     ELSE [jr EXCEPT !.st = "failed"]
      [] OTHER    -> [jr EXCEPT !.st = "failed"]

(* The daemon reads an answer (or its deadline passes: "none").            *)
Answer(r, k) ==
    LET l == r.lane  j == r.job
        ra  == RunAfter(run[l], k, r.head)
        gra == RunAfter(grun[l], k, r.head)
        ncl == [s \in Scopes |-> Apply(cl[s], s, s \in r.trialOf, k, l, ra, GOnlyTrial)]
        ngc == [s \in Scopes |-> Apply(gcl[s], s, s \in r.gtrialOf, k, l, gra, TRUE)]
        jobChanged == IF r.head THEN (k = "u" /\ Head401FailsJob /\ mjob[j].st = "waiting")
                      ELSE TRUE
    IN
    /\ up /\ r \in fl /\ r.st = "wire"
    /\ k \in Kinds /\ BadOK(k)
    /\ bad' = BadNext(k)
    /\ fl' = fl \ {r}
    /\ cl' = ncl
    /\ gcl' = ngc
    /\ pendC' = (pendC \/ ncl # cl)
    /\ run' = [run EXCEPT ![l] = IF ncl[l].on /\ ~cl[l].on /\ ncl[l].kind = "r" THEN 0 ELSE ra]
    /\ grun' = [grun EXCEPT ![l] = IF ngc[l].on /\ ~gcl[l].on /\ ngc[l].kind = "r" THEN 0 ELSE gra]
    /\ opened' = IF r.head
                 THEN [opened EXCEPT ![l] = k \notin {"blk", "u"}]
                 ELSE opened
    /\ mjob' = IF ~jobChanged THEN mjob
               ELSE IF r.head THEN [mjob EXCEPT ![j].st = "failed"]
               ELSE [mjob EXCEPT ![j] = Fate(@, k)]
    /\ pendJ' = IF jobChanged THEN pendJ \cup {j} ELSE pendJ
    /\ unans' = IF r.head THEN unans ELSE [unans EXCEPT ![j] = FALSE]
    /\ c26' = IF ~r.head /\ k = "q" /\ mjob[j].retries < MaxRetry /\ Mutant # "uncountedRetry"
              THEN [c26 EXCEPT ![j] = Sat(@)] ELSE c26
    /\ blocked' = IF ~r.head /\ k = "blk" THEN [blocked EXCEPT ![j] = TRUE] ELSE blocked
    /\ lossMode' = FALSE
    /\ UNCHANGED <<unclean, up, dcl, srv, djob, crashes, losses, cancels, vUnder, vSecond,
                   vBlocked, vNotRun, wire, extra, lastQ, lossSends>>

(* A request whose daemon died is answered at the server; nobody reads it, *)
(* but the ghost takes the answer: the closure it would make stands.       *)
ServerFinish(e, k) ==
    LET l == e.lane
        gra == RunAfter(grun[l], k, e.head)
        ngc == [s \in Scopes |-> Apply(gcl[s], s, s \in e.gtrialOf, k, l, gra, TRUE)]
    IN
    /\ e \in srv
    /\ k \in StaleKinds /\ BadOK(k)
    /\ bad' = BadNext(k)
    /\ srv' = srv \ {e}
    /\ gcl' = ngc
    /\ grun' = [grun EXCEPT ![l] = IF ngc[l].on /\ ~gcl[l].on /\ ngc[l].kind = "r" THEN 0 ELSE gra]
    /\ blocked' = IF ~e.head /\ k = "blk" /\ e.job # NoJob
                  THEN [blocked EXCEPT ![e.job] = TRUE] ELSE blocked
    /\ UNCHANGED <<unclean, up, cl, dcl, opened, run, fl, mjob, djob, pendJ, pendC, crashes,
                   losses, cancels, vUnder, vSecond, vBlocked, vNotRun, wire, extra,
                   c26, unans, lastQ, lossMode, lossSends>>

(* The writes an answer owes, one at a time, in the order the reading says *)
WriteJob(j) ==
    /\ up /\ j \in pendJ
    /\ (WriteOrder = "closureFirst" => ~pendC)
    /\ djob' = [djob EXCEPT ![j] = mjob[j]]
    /\ pendJ' = pendJ \ {j}
    /\ UNCHANGED <<unclean, up, cl, dcl, gcl, opened, run, grun, fl, srv, mjob, pendC, crashes,
                   losses, bad, cancels, vUnder, vSecond, vBlocked, vNotRun, wire,
                   extra, c26, unans, lastQ, blocked, lossMode, lossSends>>

WriteClosures ==
    /\ up /\ pendC
    /\ (WriteOrder = "jobFirst" => pendJ = {})
    /\ dcl' = IF GDisk THEN [s \in Scopes |-> Strip(cl[s])] ELSE dcl
    /\ pendC' = FALSE
    /\ UNCHANGED <<unclean, up, cl, gcl, opened, run, grun, fl, srv, mjob, djob, pendJ, crashes,
                   losses, bad, cancels, vUnder, vSecond, vBlocked, vNotRun, wire,
                   extra, c26, unans, lastQ, blocked, lossMode, lossSends>>

(* Time: one tick, only with no request on the wire (deadline <= a tick). *)
Dec(c) == IF c.on /\ c.rem > 0 THEN [c EXCEPT !.rem = @ - 1] ELSE c
SomeRem == \E s \in Scopes : cl[s].rem > 0 \/ dcl[s].rem > 0 \/ gcl[s].rem > 0
Tick ==
    /\ SomeRem
    /\ srv = {} /\ ~\E r \in fl : r.st = "wire"
    /\ cl' = [s \in Scopes |-> Dec(cl[s])]
    /\ dcl' = [s \in Scopes |-> Dec(dcl[s])]
    /\ gcl' = [s \in Scopes |-> Dec(gcl[s])]
    /\ UNCHANGED <<unclean, up, opened, run, grun, fl, srv, mjob, djob, pendJ, pendC, crashes,
                   losses, bad, cancels, vUnder, vSecond, vBlocked, vNotRun, wire,
                   extra, c26, unans, lastQ, blocked, lossMode, lossSends>>

(* A cancel before the running write ends the job cancelled.               *)
Cancel(j) ==
    /\ up /\ cancels < MaxCancel /\ mjob[j].st = "waiting"
    /\ ~\E r \in fl : r.job = j
    /\ mjob' = [mjob EXCEPT ![j].st = "cancelled"]
    /\ djob' = [djob EXCEPT ![j] = mjob'[j]]
    /\ pendJ' = pendJ \ {j}
    /\ cancels' = cancels + 1
    /\ UNCHANGED <<unclean, up, cl, dcl, gcl, opened, run, grun, fl, srv, pendC, crashes,
                   losses, bad, vUnder, vSecond, vBlocked, vNotRun, wire, extra, c26,
                   unans, lastQ, blocked, lossMode, lossSends>>

(* A crash at any instant: memory and owed writes are lost; requests on    *)
(* the wire stay at the server.                                            *)
Crash ==
    /\ up /\ crashes < MaxCrash
    /\ up' = FALSE
    /\ unclean' = TRUE
    /\ crashes' = crashes + 1
    /\ srv' = srv \cup {[lane |-> r.lane, job |-> r.job, head |-> r.head,
                         gtrialOf |-> r.gtrialOf] : r \in {x \in fl : x.st = "wire"}}
    /\ fl' = {}
    /\ pendJ' = {} /\ pendC' = FALSE
    /\ UNCHANGED <<cl, dcl, gcl, opened, run, grun, mjob, djob, losses, bad, cancels,
                   vUnder, vSecond, vBlocked, vNotRun, wire, extra, c26, unans, lastQ,
                   blocked, lossMode, lossSends>>

(* Rule 4: at the cap, the work a closure holds no longer keeps the daemon *)
(* up (C3's idle exit). A clean exit: nothing in flight, nothing owed.     *)
Held(j) == \E s \in ScopesOf(LaneOf[j]) :
               cl[s].on /\ cl[s].rem > 0 /\ cl[s].rung = MaxRung
IdleOrCapped == \A j \in Jobs : mjob[j].st \in OpenSt => (mjob[j].st = "waiting" /\ Held(j))
Exit ==
    /\ up /\ fl = {} /\ pendJ = {} /\ ~pendC
    /\ IdleOrCapped
    /\ up' = FALSE
    /\ UNCHANGED <<unclean, cl, dcl, gcl, opened, run, grun, fl, srv, mjob, djob, pendJ, pendC,
                   crashes, losses, bad, cancels, vUnder, vSecond, vBlocked, vNotRun,
                   wire, extra, c26, unans, lastQ, blocked, lossMode, lossSends>>

(* The restore, as now (queue.rs restore_jobs): a running row is re-queued *)
(* waiting, but on a route that takes no HEAD it fails as interrupted.     *)
Restored(jr, l) ==
    IF Mutant = "replayDone" /\ jr.st = "done" THEN [jr EXCEPT !.st = "waiting"]
    ELSE IF jr.st = "running"
    THEN (IF l \in Flagged THEN [jr EXCEPT !.st = "failed"] ELSE [jr EXCEPT !.st = "waiting"])
    ELSE jr

\* remedy: after a crash, a running row is no replay: it fails as interrupted
Restored2(jr, l) ==
    IF RestoreFailsAfterCrash /\ unclean /\ jr.st = "running"
    THEN [jr EXCEPT !.st = "failed"] ELSE Restored(jr, l)

StartCommon ==
    /\ ~up /\ up' = TRUE
    /\ opened' = [l \in Lanes |-> FALSE]
    /\ run' = [l \in Lanes |-> 0]
    /\ grun' = [l \in Lanes |-> 0]   \* the run is per lifetime by design (a model choice)
    /\ fl' = {}
    /\ mjob' = [j \in Jobs |-> Restored2(djob[j], LaneOf[j])]
    /\ djob' = mjob'
    /\ pendJ' = {} /\ pendC' = FALSE
    /\ unclean' = FALSE

\* a start after a crash holds every lane for the first rung (remedy)
CrashHold(c) ==
    IF ~(CrashStartCloses /\ unclean) THEN c
    ELSE [s \in Scopes |-> IF c[s].on
                           THEN [c[s] EXCEPT !.kind = "x",
                                             !.rem = IF @ < Len(0) THEN Len(0) ELSE @]
                           ELSE NewC("x")]

Restart ==
    /\ StartCommon
    /\ cl' = CrashHold(IF GDisk THEN [s \in Scopes |-> dcl[s]] ELSE [s \in Scopes |-> OffC])
    \* the hold is written to the file before the first send (remedy)
    /\ dcl' = IF CrashStartCloses /\ unclean /\ GDisk THEN cl' ELSE dcl
    /\ UNCHANGED <<gcl, srv, crashes, losses, bad, cancels, vUnder, vSecond,
                   vBlocked, vNotRun, wire, extra, c26, unans, lastQ, blocked,
                   lossMode, lossSends>>

(* Ruling 6: a closure file that cannot be read is logged and read as      *)
(* empty. Its own transition; the next write replaces it.                  *)
RestartUnreadable ==
    /\ losses < MaxLoss
    /\ StartCommon
    /\ cl' = CrashHold([s \in Scopes |-> OffC])
    /\ dcl' = [s \in Scopes |-> OffC]
    /\ losses' = losses + 1
    /\ lossMode' = TRUE /\ lossSends' = 0
    /\ UNCHANGED <<gcl, srv, crashes, bad, cancels, vUnder, vSecond, vBlocked, vNotRun,
                   wire, extra, c26, unans, lastQ, blocked>>

-----------------------------------------------------------------------------
HeadE(l, j)  == Head(l, j) /\ ev' = <<"Head", l, j>>
PickE(j)     == Pick(j) /\ ev' = <<IF AtomicPickSend THEN "PickSend" ELSE "Pick", j>>
CancelE(j)   == Cancel(j) /\ ev' = <<"Cancel", j>>
WriteJobE(j) == WriteJob(j) /\ ev' = <<"WriteJob", j, mjob[j].st>>
SendGoE(r)   == SendGo(r) /\ ev' = <<"SendGo", r.lane, r.job>>
SendRevertE(r) == SendRevert(r) /\ ev' = <<"SendRevert", r.lane, r.job>>
AnswerE(r, k) == Answer(r, k) /\ ev' = <<"Answer", r.lane, IF r.head THEN "HEAD" ELSE r.job, k,
                                         IF r.trialOf = {} THEN "not-trial" ELSE "trial">>
FinishE(e, k) == ServerFinish(e, k) /\ ev' = <<"ServerFinish(stale)", e.lane, IF e.head THEN "HEAD" ELSE e.job, k>>
WriteClosuresE == WriteClosures /\ ev' = <<"WriteClosures">>
TickE        == Tick /\ ev' = <<"Tick">>
CrashE       == Crash /\ ev' = <<"Crash">>
ExitE        == Exit /\ ev' = <<"Exit(idle at cap)">>
RestartE     == Restart /\ ev' = <<"Restart">>
RestartUnreadableE == RestartUnreadable /\ ev' = <<"Restart(file unreadable)">>

Next ==
    \/ \E l \in Lanes, j \in Jobs : HeadE(l, j)
    \/ \E j \in Jobs : PickE(j)
    \/ \E j \in Jobs : CancelE(j)
    \/ \E j \in Jobs : WriteJobE(j)
    \/ \E r \in fl : SendGoE(r)
    \/ \E r \in fl : SendRevertE(r)
    \/ \E r \in fl, k \in AllKinds : AnswerE(r, k)
    \/ \E e \in srv, k \in AllKinds : FinishE(e, k)
    \/ WriteClosuresE
    \/ TickE
    \/ CrashE
    \/ ExitE
    \/ RestartE
    \/ RestartUnreadableE

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Fairness: the assumptions of question 3, each a conjunct.               *)
AnswerLane(l)  == \E r \in fl : r.lane = l /\ \E k \in AllKinds : AnswerE(r, k)
SendLane(l)    == \E r \in fl : r.lane = l /\ (SendGoE(r) \/ SendRevertE(r))
PickLane(l)    == \E j \in Jobs : LaneOf[j] = l /\ (PickE(j) \/ HeadE(l, j))
WorkWaits      == \E j \in Jobs : djob[j].st \in OpenSt
RestartWhileWork == RestartE /\ WorkWaits
Finish         == \E e \in srv, k \in AllKinds : FinishE(e, k)

FairTime    == WF_vars(TickE)
FairAnswer  == \A l \in Lanes : WF_vars(AnswerLane(l)) /\ WF_vars(Finish)
FairRestart == WF_vars(RestartWhileWork)
FairDaemon  == /\ \A l \in Lanes : WF_vars(SendLane(l)) /\ WF_vars(PickLane(l))
               /\ \A j \in Jobs : WF_vars(WriteJobE(j))
               /\ WF_vars(WriteClosuresE)

LiveSpec            == Spec /\ FairTime /\ FairAnswer /\ FairRestart /\ FairDaemon
LiveSpecNoRestart   == Spec /\ FairTime /\ FairAnswer /\ FairDaemon
LiveSpecNoTime      == Spec /\ FairAnswer /\ FairRestart /\ FairDaemon
LiveSpecNoAnswer    == Spec /\ FairTime /\ FairRestart /\ FairDaemon
\* round 2 (A5): "the server in time answers 2xx" per lane, as strong fairness of a
\* 2xx on that lane: failures may come for ever, but not only failures (MaxBad >= 99)
FairOk      == \A l \in Lanes : SF_vars(\E r \in fl : r.lane = l /\ r.st = "wire" /\ AnswerE(r, "ok"))
LiveSpecSF  == Spec /\ FairTime /\ FairAnswer /\ FairRestart /\ FairDaemon /\ FairOk

-----------------------------------------------------------------------------
(* Properties.                                                             *)

\* Q2
NoSendUnderClosure == ~vUnder
NoSecondTrial      == ~vSecond
\* Q2, the unreadable file: sends under a lost closure before one is answered
LossBound(K) == lossSends <= K
LossBound1 == LossBound(1)
LossBound2 == LossBound(2)
LossBound3 == LossBound(3)

\* Q2: only the trial's answer changes a closure (memory), as an action property
OnlyTrialChanges ==
    [][\A r \in fl, k \in AllKinds :
          (ev' = <<"Answer", r.lane, IF r.head THEN "HEAD" ELSE r.job, k,
                   IF r.trialOf = {} THEN "not-trial" ELSE "trial">> /\ r \notin fl') =>
            \A s \in Scopes : (cl[s].on /\ s \notin r.trialOf) => cl'[s] = cl[s]]_vars

\* Q4
SentOnlyRunning  == ~vNotRun
BlockedNeverSentAgain == ~vBlocked
C26Bound    == \A j \in Jobs : c26[j] <= MaxRetry
\* every send but the first and C26's is owed to a restart
ExtraBound  == \A j \in Jobs : wire[j] <= 1 + c26[j] + crashes
WireBound   == \A j \in Jobs : wire[j] <= 1 + MaxRetry + crashes
WireNoCrash == \A j \in Jobs : wire[j] <= 1 + MaxRetry
\* violated by a trace that reaches the bound (shows WireBound is tight)
WireTight   == \A j \in Jobs : wire[j] < 1 + MaxRetry + MaxCrash
TerminalStays == [][\A j \in Jobs : djob[j].st \in Terminal => djob'[j] = djob[j]]_vars
\* a job's row never says less than it was: open rows exist until terminal
NoJobVanishes == \A j \in Jobs : djob[j].st \in OpenSt \cup Terminal

\* Q3
Served == \A j \in Jobs : <>(djob[j].st \in Terminal)

-----------------------------------------------------------------------------
(* Reachability witnesses: each is violated by a trace that reaches the   *)
(* guard it names (a removal is not an empty experiment).                  *)
\* the single trial holds back a second send of the scope
\* round 2: the attacker's point that a run's closure is never reached
ReachRun == \A s \in Scopes : ~(cl[s].on /\ cl[s].kind = "r")
ReachSingleTrial ==
    ~(\E s \in Scopes : cl[s].on /\ cl[s].rem = 0 /\ cl[s].trial /\
        \E j \in Jobs : mjob[j].st = "waiting" /\ s \in ScopesOf(LaneOf[j]) /\
            ~\E r \in fl : r.lane = LaneOf[j])
\* a non-trial answer lands in the scope of a standing closure
ReachOnlyTrial ==
    ~(\E r \in fl : r.st = "wire" /\ \E s \in ScopesOf(r.lane) : cl[s].on /\ s \notin r.trialOf)
\* the every-lane closure holds a lane with no closure of its own
ReachAllClosures ==
    ~(cl[ALL].on /\ cl[ALL].rem > 0 /\
        \E j \in Jobs : mjob[j].st = "waiting" /\ ~cl[LaneOf[j]].on /\ ~LaneBusy(LaneOf[j]))
\* a start reads a closure from the file
ReachDisk == ~(up /\ crashes + losses > 0 /\ \E s \in Scopes : cl[s].on /\ dcl[s].on /\ fl = {}
                  /\ \E j \in Jobs : mjob[j].st = "waiting")
\* a lifetime started after a clean exit at the cap, holding a closure read from the file
ReachExitRestart == ~(up /\ crashes = 0 /\ \E s \in Scopes : cl[s].on /\ cl[s].rung = MaxRung /\
                        ev = <<"Restart">>)
\* two sends on one lane, one answered into a closure while the other flies
ReachOneInFlight ==
    ~(\E r \in fl : r.st = "wire" /\ cl[r.lane].on /\ r.lane \notin r.trialOf)
\* a closure stands between the running write and the send start
ReachRecheck ==
    ~(\E r \in fl : r.st = "picked" /\ ~Permit(r.lane, cl))
=============================================================================
