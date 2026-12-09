-------------------------------- MODULE R3e --------------------------------
(***************************************************************************)
(* Round 3e, the form ruled in #507: R3d.tla (the start step split in    *)
(* three) with R3c.tla's "trial only" file: a record is written only for *)
(* a send that is a trial; the run is in memory only; a start counts     *)
(* nothing. The rest of this header is R3d's.                            *)
(*                                                                         *)
(* Round 3d: R3b.tla with the start step split in three, each a crash   *)
(* point: (1) the check and the file write of the send out, (2) the row  *)
(* written running (a HEAD has none), (3) the request on the wire.        *)
(* Admission is serialized: no other admission between (1) and (3), no   *)
(* tick; other lanes' answers may fall between only if Interleave.       *)
(*                                                                         *)
(* Round 3b: R3.tla with the coordinator's restated crash rule: one       *)
(* record a lane of its send out, written in the start step for EVERY     *)
(* send (a plain GET too), taken out by the answer's file write; at a     *)
(* start each record is one no-answer and re-closes its trials at their   *)
(* rung; a row found running fails and counts nothing (FailRunning FALSE: *)
(* it goes back to waiting instead, to see what needs it). Mark is gone.  *)
(*                                                                         *)
(* Round 3: the design brief at fb71c8a02, its crash rule.                 *)
(*                                                                         *)
(* Kept from Rev.tla (round 2): finer time (a tick is a deadline, about    *)
(* 60 s, and a request may be on the wire across a tick), the ghost (the   *)
(* ladder over every answer the server gave, dated at the server), one     *)
(* send in flight per lane, R1, R3 in the "every" order (every change to   *)
(* the file is synced before the job's row that follows and before any     *)
(* later send), the check, the running write and the send start as one    *)
(* step, and R5's clamp. Left out: clock jumps, a stale file, the hold,    *)
(* round 2's mend of R2 (not taken by the brief).                          *)
(*                                                                         *)
(* New, the brief's N1 to N5 as the coordinator numbered them:            *)
(*   N1 "no answer" joins its lane's run; five in a row of a 5xx, a 4xx    *)
(*      of GGG's but 401 and 429, or no answer, close the lane (kind r);  *)
(*      a 2xx or a 429 resets the run (401 is not modelled)               *)
(*   N2 the run is in the file with the closures                          *)
(*   N3 before a trial or an opening HEAD starts, the file holds a mark   *)
(*   N4 a crash is an answer of nothing: at a start each running row fails *)
(*      and is one no-answer on its lane's run, each mark is one too, and *)
(*      a marked trial's closure stands again at its rung (or the next:   *)
(*      SameRung), from then                                              *)
(*   N5 a trial answered by nothing while up closes again at its rung     *)
(*   and R-F9's mend: a lane's next send waits for its last outcome row.  *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Lanes, Jobs, LaneOf, Flagged, Kinds,
    RAs, Cap, D, SrvMax, MaxRetry, MaxCrash,
    RunLen,       \* "five in a row"
    MaxBad,       \* answers other than a 2xx the server may give (99: no budget)
    SameRung,     \* N4: a marked trial found at a start stands again at its rung (else the next)
    HeadMark,     \* N3 for the HEAD (FALSE: only a trial is marked)
    DoubleCount,  \* N4 as worded: a marked GET trial's mark and its running row are two
                  \*   no-answers (FALSE: one send, one no-answer)
    HeadJoinsRun, \* a HEAD's 5xx, 4xx or no answer joins the run
    WaitRow,      \* R-F9's mend
    HeadHonest, HonestRA, CountCost, Counters, CapC,
    CountAny,     \* underTotal counts every send under a ghost closure (the rung's lag too)
    Reclose,      \* N4's "a marked trial's closure stands again" (FALSE: removed)
    Interleave,   \* other lanes' answers may be read between (1) and (3)
    GGGOnly,      \* P-cost counts only GGG's closures (429, block), not a run's
    FailRunning,  \* a row found running at a start fails (FALSE: it waits again)
    Ghost         \* FALSE: the ghost is not kept (P-rec, the loop and Q4 do not read it)

ALL == "ALL"
Scopes == Lanes \cup {ALL}
Terminal == {"done", "failed", "cancelled"}
\* "ok" 2xx; "q" GGG's 429; "blk" a block; "f" a 5xx or a 4xx of GGG's but 401, 429;
\* "none" no answer (the network is silent: the daemon reads none at its deadline)
GGGOwn == {"ok", "q", "f"}
RunKinds == {"f", "none"}
ResetKinds == {"ok", "q"}
Min(a, b) == IF a < b THEN a ELSE b
Max(a, b) == IF a > b THEN a ELSE b
SatC(x) == IF Counters THEN Min(x + 1, CapC) ELSE x
MinRA == CHOOSE m \in RAs : \A x \in RAs : m <= x
MaxRA == CHOOSE m \in RAs : \A x \in RAs : m >= x
RunRA == MinRA    \* a run's first length: no Retry-After, 60 s

OffC == [on |-> FALSE, kind |-> "q", len |-> 0, rem |-> 0, trial |-> FALSE]
NewC(kd, ra) == [on |-> TRUE, kind |-> kd, len |-> ra, rem |-> ra, trial |-> FALSE]
NoMark == [on |-> FALSE, head |-> FALSE, scopes |-> {}, sent |-> FALSE]

Ender(kd, k) == CASE kd = "b" -> k \in GGGOwn
                  [] kd = "q" -> k = "ok"
                  [] kd = "r" -> k = "ok"
Same(kd, k)  == CASE kd = "b" -> k = "blk"
                  [] kd = "q" -> k = "q"
                  [] kd = "r" -> k = "f"
Next(len, ra) == Min(Max(ra, 2 * len), Cap)
Ladder(c, k, ra) ==
    IF k # "none" /\ Ender(c.kind, k) THEN OffC
    ELSE IF k # "none" /\ Same(c.kind, k)
         THEN [c EXCEPT !.len = Next(c.len, ra), !.rem = Next(c.len, ra), !.trial = FALSE]
         ELSE [c EXCEPT !.rem = c.len, !.trial = FALSE]        \* N5: none keeps the rung
OpensKind(s, l, k) == IF s = ALL THEN (IF k = "blk" THEN "b" ELSE "")
                      ELSE IF s = l /\ k = "q" THEN "q" ELSE ""
Apply(c, s, isTrial, k, ra, l) ==
    IF isTrial /\ c.on THEN Ladder(c, k, ra)
    ELSE IF ~c.on /\ OpensKind(s, l, k) # "" THEN NewC(OpensKind(s, l, k), ra)
    ELSE c
\* N1: the run after an answer of kind k on lane l, and the lane's closure it may open
JoinsRun(k, head) == k \in RunKinds /\ (~head \/ HeadJoinsRun)
RunAfter(r, k, head) == IF k \in ResetKinds THEN 0
                        ELSE IF JoinsRun(k, head) THEN Min(r + 1, RunLen) ELSE r
\* closures cs and run r of lane l after the run reaches RunLen: the lane closes (kind r)
RunClose(cs, r, l) ==
    IF r >= RunLen /\ ~cs[l].on THEN <<[cs EXCEPT ![l] = NewC("r", RunRA)], 0>> ELSE <<cs, r>>

VARIABLES
    up, unclean, cl, dcl, gcl, run, drun, grun, mk, dmk, opened, req, srv,
    mjob, djob, pendC, pendJ, crashes, epoch, bad,
    vRec, vLoop, vBlocked, vNotRun, underTotal, wire, c26, blocked,
    cons, fresh, failedL, ph, pnd, ev

view == <<up, unclean, cl, dcl, gcl, run, drun, grun, mk, dmk, opened, req, srv,
          mjob, djob, pendC, pendJ, crashes, epoch, bad,
          vRec, vLoop, vBlocked, vNotRun, underTotal, wire, c26, blocked,
          cons, fresh, failedL, ph, pnd>>
vars == <<view, ev>>

NoReq == [none |-> TRUE]
Init ==
    /\ up = TRUE /\ unclean = FALSE
    /\ cl = [s \in Scopes |-> OffC] /\ dcl = cl /\ gcl = cl
    /\ run = [l \in Lanes |-> 0] /\ drun = run /\ grun = run
    /\ mk = [l \in Lanes |-> NoMark] /\ dmk = mk
    /\ opened = [l \in Lanes |-> FALSE]
    /\ req = [l \in Lanes |-> NoReq] /\ srv = {}
    /\ mjob = [j \in Jobs |-> [st |-> "waiting", retries |-> 0]] /\ djob = mjob
    /\ pendC = FALSE /\ pendJ = {}
    /\ crashes = 0 /\ epoch = 0 /\ bad = 0
    /\ vRec = FALSE /\ vLoop = FALSE /\ vBlocked = FALSE /\ vNotRun = FALSE
    /\ underTotal = 0
    /\ wire = [j \in Jobs |-> 0] /\ c26 = wire /\ blocked = [j \in Jobs |-> FALSE]
    /\ cons = [l \in Lanes |-> 0] /\ fresh = [l \in Lanes |-> FALSE]
    /\ failedL = 0 /\ ph = [l \in Lanes |-> "idle"] /\ pnd = [l \in Lanes |-> NoReq]
    /\ ev = <<"Init">>

InFlight(l) == ~("none" \in DOMAIN req[l])
Busy(l) == InFlight(l) \/ ph[l] # "idle"
AllIdle == \A x \in Lanes : ph[x] = "idle"
\* R-F9's mend: no outcome row of the lane's is owed
RowFree(l) == ~WaitRow \/ \A j \in pendJ : LaneOf[j] # l
Waiting(l) == \E j \in Jobs : LaneOf[j] = l /\ mjob[j].st = "waiting"
Permit(l) == \A s \in {l, ALL} : ~cl[s].on \/ (cl[s].rem = 0 /\ ~cl[s].trial)
Trials(l) == {s \in {l, ALL} : cl[s].on /\ cl[s].rem = 0 /\ ~cl[s].trial}
HeadDue(l) == ~opened[l] /\ l \notin Flagged
\* N3: the mark the lane's next send needs
Want(l) == IF Trials(l) # {} \/ (HeadMark /\ HeadDue(l))
           THEN [on |-> TRUE, head |-> HeadDue(l), scopes |-> Trials(l), sent |-> FALSE]
           ELSE NoMark
OtherMarks(l) == UNION {mk[x].scopes : x \in Lanes \ {l}}

\* P-rec: a closure stands in memory or in the file, or another lane's mark records
\* this scope's trial outstanding
RecStands(l) == \E s \in {l, ALL} :
    \/ cl[s].on /\ (cl[s].rem > 0 \/ cl[s].trial)
    \/ dcl[s].on /\ dcl[s].rem > 0
    \/ \E x \in Lanes \ {l} : s \in dmk[x].scopes
GUnder(l) == \E s \in {l, ALL} : gcl[s].on /\ gcl[s].rem > 0
GTri(l)   == {s \in {l, ALL} : gcl[s].on /\ gcl[s].rem = 0 /\ ~gcl[s].trial}
Unrec(l)  == \E s \in {l, ALL} : gcl[s].on /\ gcl[s].rem > 0 /\ ~cl[s].on
                            /\ (~GGGOnly \/ gcl[s].kind # "r")
GKind(l)  == IF gcl[ALL].on /\ gcl[ALL].rem > 0 THEN "b"
             ELSE IF gcl[l].on /\ gcl[l].rem > 0 /\ gcl[l].kind = "q" THEN "q" ELSE ""

\* N3: write (or clear) the lane's mark; the file is synced (no change owed)
Mark(l) ==
    /\ FALSE
    /\ up /\ ~pendC /\ ~Busy(l) /\ ~mk[l].sent /\ mk[l] # Want(l)
    \* "about to start": the send's own conditions hold
    /\ Want(l).on => (Waiting(l) /\ Permit(l) /\ RowFree(l)
                      /\ Want(l).scopes \cap OtherMarks(l) = {})
    /\ mk' = [mk EXCEPT ![l] = Want(l)]
    /\ dmk' = mk'
    /\ UNCHANGED <<ph, pnd, up, unclean, cl, dcl, gcl, run, drun, grun, opened, req, srv, mjob, djob,
                   pendC, pendJ, crashes, epoch, bad, vRec, vLoop, vBlocked, vNotRun,
                   underTotal, wire, c26, blocked, cons, fresh, failedL>>

\* PRec at the wire: a closure over the send stands, other than its own trial
RecStandsW(l, T) == \E s \in {l, ALL} :
    \/ cl[s].on /\ (cl[s].rem > 0 \/ (cl[s].trial /\ s \notin T))
    \/ dcl[s].on /\ dcl[s].rem > 0
    \/ \E x \in Lanes \ {l} : s \in dmk[x].scopes
\* (1) the check and the file write of the send out
Admit(l, j, head) ==
    LET T == Trials(l) IN
    /\ up /\ ~pendC /\ AllIdle /\ ~Busy(l) /\ RowFree(l) /\ Permit(l)
    /\ mjob[j].st = "waiting" /\ LaneOf[j] = l
    /\ IF head THEN HeadDue(l) ELSE ~HeadDue(l)
    /\ cl' = [s \in Scopes |-> IF s \in T THEN [cl[s] EXCEPT !.trial = TRUE] ELSE cl[s]]
    /\ mk' = IF T = {} THEN mk
             ELSE [mk EXCEPT ![l] = [on |-> TRUE, head |-> head, scopes |-> T, sent |-> TRUE]]
    /\ dmk' = mk'
    /\ vRec' = (vRec \/ RecStands(l))
    /\ ph' = [ph EXCEPT ![l] = IF head THEN "rowed" ELSE "filed"]
    /\ pnd' = [pnd EXCEPT ![l] = [job |-> j, head |-> head, trial |-> T]]
    /\ UNCHANGED <<up, unclean, dcl, gcl, run, drun, grun, opened, req, srv, mjob, djob, pendC,
                   pendJ, crashes, epoch, bad, vLoop, vBlocked, vNotRun, underTotal, wire, c26,
                   blocked, cons, fresh, failedL>>
Head(l, j) == Admit(l, j, TRUE)
PickSend(j) == Admit(LaneOf[j], j, FALSE)
\* (2) the job's row written running
Row(l) ==
    LET j == pnd[l].job IN
    /\ up /\ ph[l] = "filed"
    /\ mjob' = [mjob EXCEPT ![j].st = "running"]
    /\ djob' = [djob EXCEPT ![j] = mjob'[j]]
    /\ ph' = [ph EXCEPT ![l] = "rowed"]
    /\ UNCHANGED <<pnd, up, unclean, cl, dcl, gcl, run, drun, grun, mk, dmk, opened, req, srv,
                   pendC, pendJ, crashes, epoch, bad, vRec, vLoop, vBlocked, vNotRun,
                   underTotal, wire, c26, blocked, cons, fresh, failedL>>
\* (3) the request on the wire
Wire(l) ==
    LET p == pnd[l]
        j == p.job
    IN
    /\ up /\ ph[l] = "rowed" /\ ~pendC
    /\ req' = [req EXCEPT ![l] = [job |-> j, head |-> p.head, trial |-> p.trial, gtrial |-> GTri(l),
                                  gk |-> GKind(l), age |-> 0]]
    /\ gcl' = IF Ghost THEN [s \in Scopes |-> IF s \in GTri(l) THEN [gcl[s] EXCEPT !.trial = TRUE]
                                                ELSE gcl[s]]
              ELSE gcl
    /\ vRec' = (vRec \/ RecStandsW(l, p.trial))
    /\ vLoop' = (vLoop \/ (cons[l] >= RunLen /\ fresh[l]))
    /\ cons' = [cons EXCEPT ![l] = Min(@ + 1, RunLen + 1)]
    /\ fresh' = [fresh EXCEPT ![l] = TRUE]
    /\ underTotal' = IF CountCost /\ (IF CountAny THEN GUnder(l) ELSE Unrec(l))
                     THEN SatC(underTotal) ELSE underTotal
    /\ wire' = IF p.head THEN wire ELSE [wire EXCEPT ![j] = SatC(@)]
    /\ vBlocked' = (vBlocked \/ (~p.head /\ blocked[j]))
    /\ vNotRun' = (vNotRun \/ (~p.head /\ djob[j].st # "running"))
    /\ ph' = [ph EXCEPT ![l] = "idle"]
    /\ pnd' = [pnd EXCEPT ![l] = NoReq]
    /\ UNCHANGED <<up, unclean, cl, dcl, run, drun, grun, mk, dmk, opened, srv, mjob, djob,
                   pendC, pendJ, crashes, epoch, bad, c26, blocked, failedL>>

GApply(g, r, l, k, ra) == [s \in Scopes |-> Apply(g[s], s, s \in r.gtrial, k, ra, l)]
\* the ghost's run and its lane closure, after the server's answer
GStep(r, l, k, ra) ==
    LET g1 == GApply(gcl, r, l, k, ra)
        gr == RunAfter(grun[l], k, r.head)
        rc == RunClose(g1, gr, l)
    IN IF Ghost THEN gcl' = rc[1] /\ grun' = [grun EXCEPT ![l] = rc[2]]
       ELSE UNCHANGED <<ph, pnd, gcl, grun>>
HonestOK(r, k) ==
    CASE r.gk = "b" -> k = "blk"
      [] r.gk = "q" -> (k = "q" \/ (r.head /\ ~HeadHonest))
      [] OTHER -> TRUE
RAOK(r, l, k, ra) ==
    \/ k \notin {"q", "blk"} /\ ra = MinRA
    \/ k \in {"q", "blk"} /\ (~HonestRA \/ r.gk = ""
          \/ ra >= Min(IF r.gk = "b" THEN gcl[ALL].rem ELSE gcl[l].rem, MaxRA))
BadOK(k) == k = "ok" \/ MaxBad >= 99 \/ bad < MaxBad
BadNext(k) == IF k = "ok" \/ MaxBad >= 99 THEN bad ELSE bad + 1

Fate(jr, k) ==
    CASE k = "ok" -> [jr EXCEPT !.st = "done"]
      [] k = "q"  -> IF jr.retries < MaxRetry
                     THEN [st |-> "waiting", retries |-> jr.retries + 1]
                     ELSE [jr EXCEPT !.st = "failed"]
      [] OTHER    -> [jr EXCEPT !.st = "failed"]

\* the server answers a live request and the daemon reads it at once ("none": at its
\* deadline, within the tick)
Answer(l, k, ra) ==
    LET r == req[l]
        j == r.job
        c1 == [s \in Scopes |-> Apply(cl[s], s, s \in r.trial, k, ra, l)]
        rc == RunClose(c1, RunAfter(run[l], k, r.head), l)
    IN
    /\ up /\ InFlight(l) /\ (Interleave \/ AllIdle) /\ HonestOK(r, k) /\ RAOK(r, l, k, ra) /\ BadOK(k)
    /\ GStep(r, l, k, ra)
    /\ bad' = BadNext(k)
    /\ blocked' = IF ~r.head /\ k = "blk" THEN [blocked EXCEPT ![j] = TRUE] ELSE blocked
    /\ cl' = rc[1]
    /\ run' = [run EXCEPT ![l] = rc[2]]
    /\ mk' = [mk EXCEPT ![l] = NoMark]
    /\ pendC' = TRUE
    /\ opened' = IF r.head THEN [opened EXCEPT ![l] = k # "blk"] ELSE opened
    /\ mjob' = IF r.head THEN mjob ELSE [mjob EXCEPT ![j] = Fate(@, k)]
    /\ pendJ' = IF r.head THEN pendJ ELSE pendJ \cup {j}
    /\ c26' = IF ~r.head /\ k = "q" /\ mjob[j].retries < MaxRetry
              THEN [c26 EXCEPT ![j] = SatC(@)] ELSE c26
    \* B: a reset counts once the file holds it (100 + n: a reset owed to the file)
    /\ cons' = IF k \in RunKinds THEN cons ELSE [cons EXCEPT ![l] = IF @ >= 100 THEN @ ELSE @ + 100]
    /\ req' = [req EXCEPT ![l] = NoReq]
    /\ UNCHANGED <<ph, pnd, up, unclean, dcl, drun, dmk, srv, djob, crashes, epoch, vRec, vLoop,
                   vBlocked, vNotRun, underTotal, wire, fresh, failedL>>

\* a request whose daemon died: the server still answers it; nobody reads it
Finish(e, l, k, ra) ==
    /\ e \in srv /\ e.lane = l /\ HonestOK(e, k) /\ RAOK(e, l, k, ra) /\ BadOK(k)
    /\ srv' = srv \ {e}
    /\ GStep(e, l, k, ra)
    /\ bad' = BadNext(k)
    /\ blocked' = IF ~e.head /\ k = "blk" THEN [blocked EXCEPT ![e.job] = TRUE] ELSE blocked
    /\ UNCHANGED <<ph, pnd, up, unclean, cl, dcl, run, drun, mk, dmk, opened, req, mjob, djob, pendC,
                   pendJ, crashes, epoch, vRec, vLoop, vBlocked, vNotRun, underTotal, wire,
                   c26, cons, fresh, failedL>>

\* N2, R3: the file (closures, runs, marks) synced before rows and later sends
WriteFile ==
    /\ up /\ pendC
    /\ dcl' = cl /\ drun' = run /\ dmk' = mk
    /\ pendC' = FALSE
    /\ cons' = [x \in Lanes |-> IF cons[x] >= 100 THEN 0 ELSE cons[x]]
    /\ UNCHANGED <<ph, pnd, up, unclean, cl, gcl, run, grun, mk, opened, req, srv, mjob, djob, pendJ,
                   crashes, epoch, bad, vRec, vLoop, vBlocked, vNotRun, underTotal, wire,
                   c26, blocked, fresh, failedL>>
WriteJob(j) ==
    /\ up /\ j \in pendJ /\ ~pendC
    /\ djob' = [djob EXCEPT ![j] = mjob[j]]
    /\ pendJ' = pendJ \ {j}
    /\ UNCHANGED <<ph, pnd, up, unclean, cl, dcl, gcl, run, drun, grun, mk, dmk, opened, req, srv,
                   mjob, pendC, crashes, epoch, bad, vRec, vLoop, vBlocked, vNotRun,
                   underTotal, wire, c26, blocked, cons, fresh, failedL>>

Dec(c) == IF c.on /\ c.rem > 0 THEN [c EXCEPT !.rem = @ - 1] ELSE c
Older(r) == IF "none" \in DOMAIN r THEN r ELSE [r EXCEPT !.age = @ + 1]
Tick ==
    /\ up => AllIdle
    /\ \A l \in Lanes : InFlight(l) => req[l].age < D
    /\ \A e \in srv : e.age < SrvMax
    /\ (\E s \in Scopes : cl[s].rem > 0 \/ dcl[s].rem > 0 \/ gcl[s].rem > 0)
       \/ (\E l \in Lanes : InFlight(l) \/ fresh[l]) \/ srv # {}
    /\ cl' = [s \in Scopes |-> Dec(cl[s])]
    /\ dcl' = [s \in Scopes |-> Dec(dcl[s])]
    /\ gcl' = [s \in Scopes |-> Dec(gcl[s])]
    /\ req' = [l \in Lanes |-> Older(req[l])]
    /\ srv' = {[e EXCEPT !.age = @ + 1] : e \in srv}
    /\ fresh' = [l \in Lanes |-> FALSE]
    /\ UNCHANGED <<ph, pnd, up, unclean, run, drun, grun, mk, dmk, opened, mjob, djob, pendC, pendJ,
                   crashes, epoch, bad, vRec, vLoop, vBlocked, vNotRun, underTotal, wire,
                   c26, blocked, cons, failedL>>

Crash ==
    /\ up /\ crashes < MaxCrash
    /\ up' = FALSE /\ unclean' = TRUE /\ crashes' = crashes + 1
    /\ srv' = srv \cup {req[l] @@ [lane |-> l, ep |-> epoch] : l \in {x \in Lanes : InFlight(x)}}
    /\ epoch' = epoch + 1
    /\ req' = [l \in Lanes |-> NoReq]
    /\ pendC' = FALSE /\ pendJ' = {}
    /\ cons' = [x \in Lanes |-> IF cons[x] >= 100 THEN cons[x] - 100 ELSE cons[x]]
    /\ UNCHANGED <<ph, pnd, cl, dcl, gcl, run, drun, grun, mk, dmk, opened, mjob, djob, bad, vRec,
                   vLoop, vBlocked, vNotRun, underTotal, wire, c26, blocked, fresh,
                   failedL>>

Held(j) == \E s \in {LaneOf[j], ALL} : cl[s].on /\ cl[s].rem > 0 /\ cl[s].len = Cap
Exit ==
    /\ up /\ \A l \in Lanes : ~Busy(l)
    /\ ~pendC /\ pendJ = {}
    /\ \A j \in Jobs : mjob[j].st \in {"waiting", "running"} => (mjob[j].st = "waiting" /\ Held(j))
    /\ up' = FALSE
    /\ UNCHANGED <<ph, pnd, unclean, cl, dcl, gcl, run, drun, grun, mk, dmk, opened, req, srv, mjob,
                   djob, pendC, pendJ, crashes, epoch, bad, vRec, vLoop, vBlocked, vNotRun,
                   underTotal, wire, c26, blocked, cons, fresh, failedL>>

\* N4 at a start
RowsOn(l) == Cardinality({j \in Jobs : LaneOf[j] = l /\ djob[j].st = "running"})
NoAns(l) == 0
MarkedScopes == UNION {dmk[x].scopes : x \in Lanes}
Reload(s) ==
    LET d == dcl[s] IN
    IF ~d.on THEN OffC
    ELSE IF Reclose /\ s \in MarkedScopes /\ d.rem = 0
         THEN LET n == IF SameRung THEN d.len ELSE Next(d.len, 0) IN
              [on |-> TRUE, kind |-> d.kind, len |-> n, rem |-> n, trial |-> FALSE]
         ELSE [d EXCEPT !.rem = Min(@, Cap), !.trial = FALSE]
\* fold the lanes' runs into the closures, one lane at a time (a lane's run touches
\* only its own scope)
StartCl == [s \in Scopes |->
              IF FALSE
              THEN NewC("r", RunRA) ELSE Reload(s)]
StartRun == [l \in Lanes |-> 0]
Restart ==
    /\ ~up /\ up' = TRUE /\ unclean' = FALSE
    /\ cl' = StartCl /\ dcl' = StartCl
    /\ run' = StartRun /\ drun' = StartRun
    /\ mk' = [l \in Lanes |-> NoMark] /\ dmk' = mk'
    /\ opened' = [l \in Lanes |-> FALSE]
    /\ mjob' = [j \in Jobs |-> IF djob[j].st = "running"
                                THEN [djob[j] EXCEPT !.st = IF FailRunning THEN "failed" ELSE "waiting"]
                                ELSE djob[j]]
    /\ djob' = mjob'
    /\ failedL' = IF \E l \in Lanes : RowsOn(l) > 1 THEN 2 ELSE failedL
    /\ ph' = [l \in Lanes |-> "idle"] /\ pnd' = [l \in Lanes |-> NoReq]
    /\ UNCHANGED <<gcl, grun, req, srv, pendC, pendJ, crashes, epoch, bad, vRec, vLoop,
                   vBlocked, vNotRun, underTotal, wire, c26, blocked, cons, fresh>>

-----------------------------------------------------------------------------
MarkE(l) == Mark(l) /\ ev' = <<"Mark", l, IF Want(l).on THEN
              (IF Want(l).head THEN "HEAD" ELSE "trial") ELSE "cleared", Want(l).scopes>>
HeadE(l, j)  == Head(l, j) /\ ev' = <<"Head(file)", l, j, IF Trials(l) = {} THEN "" ELSE "trial">>
RowE(l) == Row(l) /\ ev' = <<"Row(running)", l, pnd[l].job>>
WireE(l) == Wire(l) /\ ev' = <<"Wire", l, IF pnd[l].head THEN "HEAD" ELSE pnd[l].job>>
PickSendE(j) == PickSend(j) /\ ev' = <<"PickSend(file)", j,
                   IF Trials(LaneOf[j]) = {} THEN "" ELSE "trial">>
AnswerE(l, k, ra) == Answer(l, k, ra) /\
    ev' = <<"Answer(read)", l, IF req[l].head THEN "HEAD" ELSE req[l].job, k,
            IF k \in {"q", "blk"} THEN ra ELSE "-",
            IF req[l].trial = {} THEN "not-trial" ELSE "trial">>
FinishE(e, l, k, ra) == Finish(e, l, k, ra) /\
    ev' = <<"ServerFinish(unread)", l, IF e.head THEN "HEAD" ELSE e.job, k, ra>>
WriteFileE == WriteFile /\ ev' = <<"WriteFile">>
WriteJobE(j) == WriteJob(j) /\ ev' = <<"WriteJob", j, mjob[j].st>>
TickE   == Tick /\ ev' = <<"Tick">>
CrashE  == Crash /\ ev' = <<"Crash">>
ExitE   == Exit /\ ev' = <<"Exit(idle at cap)">>
RestartE == Restart /\ ev' = <<IF unclean THEN "Restart(after crash)" ELSE "Restart">>

Nxt ==
    \/ \E l \in Lanes : MarkE(l)
    \/ \E l \in Lanes, j \in Jobs : HeadE(l, j)
    \/ \E j \in Jobs : PickSendE(j) \/ WriteJobE(j)
    \/ \E l \in Lanes, k \in Kinds, ra \in RAs : AnswerE(l, k, ra)
    \/ \E e \in srv, l \in Lanes, k \in Kinds, ra \in RAs : FinishE(e, l, k, ra)
    \/ \E l \in Lanes : RowE(l) \/ WireE(l)
    \/ WriteFileE \/ TickE \/ CrashE \/ ExitE \/ RestartE

Spec == Init /\ [][Nxt]_vars

OpenRow == \E j \in Jobs : djob[j].st \in {"waiting", "running"}
FairTime   == WF_vars(TickE)
FairAnswer == /\ \A l \in Lanes : WF_vars(\E k \in Kinds, ra \in RAs : AnswerE(l, k, ra))
              /\ WF_vars(\E e \in srv, l \in Lanes, k \in Kinds, ra \in RAs : FinishE(e, l, k, ra))
FairRestart == WF_vars(RestartE /\ OpenRow)
FairDaemon == /\ \A l \in Lanes : WF_vars(MarkE(l))
              /\ \A l \in Lanes, j \in Jobs : WF_vars(HeadE(l, j))
              /\ \A j \in Jobs : WF_vars(PickSendE(j)) /\ WF_vars(WriteJobE(j))
              /\ \A l \in Lanes : WF_vars(RowE(l)) /\ WF_vars(WireE(l))
              /\ WF_vars(WriteFileE)
LiveSpec == Spec /\ FairTime /\ FairAnswer /\ FairRestart /\ FairDaemon

-----------------------------------------------------------------------------
PRec          == ~vRec
LoopBound     == ~vLoop
BlockedNeverSentAgain == ~vBlocked
SentOnlyRunning == ~vNotRun
WireR1        == \A j \in Jobs : wire[j] <= 1 + c26[j]
C26Bound      == \A j \in Jobs : c26[j] <= MaxRetry
FailedPerLane == failedL <= 1
CostTotal(K)  == underTotal <= K
CostTotal0 == CostTotal(0) CostTotal1 == CostTotal(1) CostTotal2 == CostTotal(2)
CostTotal3 == CostTotal(3) CostTotal4 == CostTotal(4) CostTotal5 == CostTotal(5)
CostTotal6 == CostTotal(6)
Served == \A j \in Jobs : <>(djob[j].st \in Terminal)
TerminalStays == [][\A j \in Jobs : djob[j].st \in Terminal => djob'[j] = djob[j]]_vars
\* witnesses (violated when reached)
ReachRunClose == ~(\E l \in Lanes : cl[l].on /\ cl[l].kind = "r")
\* 5: a 2xx read and on file (its record taken out), the daemon down before its done row
ReachLostRow == ~(~up /\ \E j \in Jobs : djob[j].st = "running" /\ mjob[j].st = "done"
                                       /\ ~dmk[LaneOf[j]].on)
\* 3d witnesses at a crash (the phase survives until the start)
ReachRecNoWire == ~(~up /\ \E l \in Lanes : ph[l] # "idle" /\ dmk[l].on)
ReachTrialNoWire == ~(~up /\ \E l \in Lanes : ph[l] # "idle" /\ dmk[l].scopes # {})
ReachRowNoWire == ~(~up /\ \E l \in Lanes : ph[l] = "rowed" /\ ~pnd[l].head)
ReachCleanMark == ~(~up /\ ~unclean /\ \E l \in Lanes : dmk[l].on)
\* 3e: the file never holds a record for a send that is no trial
NoPlainRec == \A l \in Lanes : dmk[l].on => dmk[l].scopes # {}
ReachLoopEdge == ~(\E l \in Lanes : cons[l] >= RunLen /\ cons[l] < 100 /\ up)
=============================================================================
