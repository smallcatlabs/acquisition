-------------------------------- MODULE Rev --------------------------------
(***************************************************************************)
(* Round 2: the REVISED design (the designer's R1 to R5) with finer time.  *)
(*                                                                         *)
(* Time: one tick is about 30 s. A send's deadline is D ticks; a request  *)
(* may be on the wire across ticks. The server decides at any age up to D *)
(* (a live request) or SrvMax (one the daemon gave up on, or whose daemon *)
(* died). A closure's length is set by the answer at the server's decision *)
(* (the ghost) or at the daemon's reading (memory): first length RA (short *)
(* or long), then the longer of the answer's own first length and twice   *)
(* the last, capped at Cap. One send in flight per lane; the check, the    *)
(* running write and the send start are one step with a closure's          *)
(* installation (R3's ordering point).                                     *)
(*                                                                         *)
(* Copies of the closures: cl (memory), dcl (the file, ends in wall-clock  *)
(* time, which may jump while the daemon is down), gcl (the ghost: the    *)
(* ladder applied to every answer the server gave, in server time).       *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Lanes, Jobs, LaneOf, Flagged, Kinds,
    RAs,         \* the first lengths an answer may carry, e.g. {2, 5}
    Cap,         \* the cap's length
    D,           \* a send's deadline, in ticks
    SrvMax,      \* the server answers a request by this age
    MaxRetry,    \* C26
    MaxCrash, MaxLost, MaxJumpF, MaxJumpB,
    JF, JB,      \* a forward / backward jump of the wall clock, in ticks
    R1On,        \* a row found running at a start fails (FALSE: as now)
    R2On,        \* the file records an outstanding trial before it starts
    R2Pad,       \* round 2's mend: the restart's closure for an outstanding trial runs a
                 \*   deadline (D) longer: the server may answer it after the start
    R2Wide,      \* round 2's mend: a start that finds a lane's trial outstanding also
                 \*   closes the every-lane scope for a block's first length (its unread
                 \*   answer may have been a block)
    ROrder,      \* "closing": the file is written before later sends after a closing
                 \*   answer only (R3 as worded); "every": after every closure change
    Hold,        \* round 1's hold after an unclean start
    HeadHonest,  \* GGG answers a HEAD 429 while its policy is restricted
    WayLoss,     \* an answer may be lost on the way (else only the deadline loses one)
    CountCost,   \* FALSE: underLife and underTotal stay 0
    Counters,    \* FALSE: the cost and wire counters stay 0 (a smaller state space)
    HonestRA,    \* a 429 or block to a send under the server's own standing closure
                 \*   carries a Retry-After no shorter than what is left of it (to MaxRA)
    Stale,       \* a crash may leave the file as it was before its last write (no fsync)
    CapC

ALL == "ALL"
Scopes == Lanes \cup {ALL}
NoJob == "none"
Terminal == {"done", "failed", "cancelled"}
\* Kinds (a constant): "ok" 2xx; "q" GGG's 429; "blk" a block; "f" another 4xx of GGG's
GGGOwn == {"ok", "q", "f"}
Min(a, b) == IF a < b THEN a ELSE b
Max(a, b) == IF a > b THEN a ELSE b
SatC(x) == IF Counters THEN Min(x + 1, CapC) ELSE x
MinRA == CHOOSE m \in RAs : \A x \in RAs : m <= x
MaxRA == CHOOSE m \in RAs : \A x \in RAs : m >= x
MaxRem == Cap + JB + D

OffC == [on |-> FALSE, kind |-> "q", len |-> 0, rem |-> 0, trial |-> FALSE, armed |-> FALSE]
OffD == [on |-> FALSE, kind |-> "q", len |-> 0, rem |-> 0, out |-> FALSE]
NewC(kd, ra) == [on |-> TRUE, kind |-> kd, len |-> ra, rem |-> ra, trial |-> FALSE, armed |-> FALSE]

Ender(kd, k) == CASE kd = "b" -> k \in GGGOwn
                  [] kd = "q" -> k = "ok"
                  [] kd = "x" -> k = "ok"
Same(kd, k)  == CASE kd = "b" -> k = "blk"
                  [] kd = "q" -> k = "q"
                  [] kd = "x" -> k \in {"blk", "q"}
Next(len, ra) == Min(Max(ra, 2 * len), Cap)
\* k = "none": no answer by the deadline
Ladder(c, k, ra) ==
    IF k # "none" /\ Ender(c.kind, k) THEN OffC
    ELSE IF k # "none" /\ Same(c.kind, k)
         THEN [c EXCEPT !.len = Next(c.len, ra), !.rem = Next(c.len, ra), !.trial = FALSE, !.armed = FALSE]
         ELSE [c EXCEPT !.rem = c.len, !.trial = FALSE, !.armed = FALSE]
OpensKind(s, l, k) == IF s = ALL THEN (IF k = "blk" THEN "b" ELSE "")
                      ELSE IF s = l /\ k = "q" THEN "q" ELSE ""
\* only the trial's answer changes a standing closure; an answer may open one
Apply(c, s, isTrial, k, ra, l) ==
    IF isTrial /\ c.on THEN Ladder(c, k, ra)
    ELSE IF ~c.on /\ k # "none" /\ OpensKind(s, l, k) # "" THEN NewC(OpensKind(s, l, k), ra)
    ELSE c
Strip(c) == IF ~c.on THEN OffD
            ELSE [on |-> TRUE, kind |-> c.kind, len |-> c.len, rem |-> c.rem,
                  out |-> R2On /\ (c.trial \/ c.armed)]

VARIABLES
    up, unclean, cl, dcl, gcl, opened, req, srv, mjob, djob,
    pendC, pendBlock, pendJ,
    crashes, lost, jumpsF, jumpsB, epoch,
    vRec, vUnder, vSecond, vBlocked, vNotRun,
    underLife, underTotal, wire, c26, blocked, failedAtStart, pdcl, blind, vUnderK, vSecondK, ev

view == <<up, unclean, cl, dcl, gcl, opened, req, srv, mjob, djob, pendC, pendBlock,
          pendJ, crashes, lost, jumpsF, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked,
          vNotRun, underLife, underTotal, wire, c26, blocked, failedAtStart, pdcl, blind, vUnderK, vSecondK>>
vars == <<view, ev>>

NoReq == [none |-> TRUE]
Init ==
    /\ up = TRUE /\ unclean = FALSE
    /\ cl = [s \in Scopes |-> OffC] /\ dcl = [s \in Scopes |-> OffD]
    /\ gcl = [s \in Scopes |-> OffC]
    /\ opened = [l \in Lanes |-> FALSE]
    /\ req = [l \in Lanes |-> NoReq] /\ srv = {}
    /\ mjob = [j \in Jobs |-> [st |-> "waiting", retries |-> 0]] /\ djob = mjob
    /\ pendC = FALSE /\ pendBlock = FALSE /\ pendJ = {}
    /\ crashes = 0 /\ lost = 0 /\ jumpsF = 0 /\ jumpsB = 0 /\ epoch = 0
    /\ vRec = FALSE /\ vUnder = FALSE /\ vSecond = FALSE /\ vBlocked = FALSE /\ vNotRun = FALSE
    /\ underLife = 0 /\ underTotal = 0
    /\ wire = [j \in Jobs |-> 0] /\ c26 = wire /\ blocked = [j \in Jobs |-> FALSE]
    /\ failedAtStart = 0 /\ pdcl = dcl
    /\ blind = FALSE /\ vUnderK = FALSE /\ vSecondK = FALSE
    /\ ev = <<"Init">>

Busy(l) == ~("none" \in DOMAIN req[l])
Admit == IF ROrder = "every" THEN ~pendC ELSE ~pendBlock

\* the send function: every closure over the lane open, or ended and its trial armed
Permit(l) == \A s \in {l, ALL} :
    ~cl[s].on \/ (cl[s].rem = 0 /\ ~cl[s].trial /\ (R2On => cl[s].armed))
Trials(l) == {s \in {l, ALL} : cl[s].on /\ cl[s].rem = 0}

\* P-rec: a closure stands in memory or on disk (an armed trial is this send's own)
RecStands(l) == \E s \in {l, ALL} :
    \/ cl[s].on /\ (cl[s].rem > 0 \/ cl[s].trial)
    \/ dcl[s].on /\ dcl[s].rem > 0
    \/ dcl[s].out /\ ~cl[s].armed

GUnder(l) == \E s \in {l, ALL} : gcl[s].on /\ gcl[s].rem > 0
GSec(l)   == \E s \in {l, ALL} : gcl[s].on /\ gcl[s].rem = 0 /\ gcl[s].trial
GTri(l)   == {s \in {l, ALL} : gcl[s].on /\ gcl[s].rem = 0 /\ ~gcl[s].trial}
\* what an honest server answers a send started under its own standing closure
Unrec(l) == \E s \in {l, ALL} : gcl[s].on /\ gcl[s].rem > 0 /\ ~cl[s].on
GKind(l)  == IF gcl[ALL].on /\ gcl[ALL].rem > 0 THEN "b"
             ELSE IF gcl[l].on /\ gcl[l].rem > 0 THEN "q" ELSE ""

SendCommon(l, j, head) ==
    LET T == Trials(l) IN
    /\ req' = [req EXCEPT ![l] = [job |-> j, head |-> head, trial |-> T, gtrial |-> GTri(l),
                                  gk |-> GKind(l), age |-> 0, sa |-> FALSE]]
    /\ cl' = [s \in Scopes |-> IF s \in T THEN [cl[s] EXCEPT !.trial = TRUE, !.armed = FALSE]
                               ELSE cl[s]]
    /\ gcl' = [s \in Scopes |-> IF s \in GTri(l) THEN [gcl[s] EXCEPT !.trial = TRUE] ELSE gcl[s]]
    /\ vRec' = (vRec \/ RecStands(l))
    /\ vUnder' = (vUnder \/ GUnder(l))
    /\ vSecond' = (vSecond \/ GSec(l))
    /\ vUnderK' = (vUnderK \/ (~blind /\ GUnder(l)))
    /\ vSecondK' = (vSecondK \/ (~blind /\ GSec(l)))
    \* P-cost counts a send under a ghost closure the daemon holds no record of (scope
    \* off in memory, which in ROrder "every" is the file too); a send under a closure
    \* it holds at a lower rung (the ladder's lag after lost answers) is not counted
    /\ underLife' = IF CountCost /\ Unrec(l) THEN SatC(underLife) ELSE underLife
    /\ underTotal' = IF CountCost /\ Unrec(l) THEN SatC(underTotal) ELSE underTotal

Head(l, j) ==
    /\ up /\ Admit /\ l \notin Flagged /\ ~opened[l] /\ ~Busy(l)
    /\ mjob[j].st = "waiting" /\ LaneOf[j] = l
    /\ Permit(l)
    /\ SendCommon(l, j, TRUE)
    /\ UNCHANGED <<up, unclean, dcl, opened, srv, mjob, djob, pendC, pendBlock, pendJ,
                   crashes, lost, jumpsF, jumpsB, epoch, vBlocked, vNotRun, wire, c26,
                   blocked, failedAtStart, pdcl, blind>>

\* R3: check, running write and send start in one step
PickSend(j) ==
    LET l == LaneOf[j] IN
    /\ up /\ Admit /\ mjob[j].st = "waiting" /\ (opened[l] \/ l \in Flagged) /\ ~Busy(l)
    /\ Permit(l)
    /\ mjob' = [mjob EXCEPT ![j].st = "running"]
    /\ djob' = [djob EXCEPT ![j] = mjob'[j]]
    /\ pendJ' = pendJ \ {j}
    /\ SendCommon(l, j, FALSE)
    /\ wire' = [wire EXCEPT ![j] = SatC(@)]
    /\ vBlocked' = (vBlocked \/ blocked[j])
    /\ vNotRun' = (vNotRun \/ djob'[j].st # "running")
    /\ UNCHANGED <<up, unclean, dcl, opened, srv, pendC, pendBlock, crashes, lost,
                   jumpsF, jumpsB, epoch, c26, blocked, failedAtStart, pdcl, blind>>

\* R2: before a trial starts, the file records it outstanding (its own step)
WriteAhead(s) ==
    /\ up /\ R2On /\ cl[s].on /\ cl[s].rem = 0 /\ ~cl[s].trial /\ ~cl[s].armed
    /\ cl' = [cl EXCEPT ![s].armed = TRUE]
    /\ dcl' = [dcl EXCEPT ![s] = Strip(cl'[s])] /\ pdcl' = dcl
    /\ UNCHANGED <<up, unclean, gcl, opened, req, srv, mjob, djob, pendC, pendBlock, pendJ,
                   crashes, lost, jumpsF, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked,
                   vNotRun, underLife, underTotal, wire, c26, blocked, failedAtStart, blind, vUnderK, vSecondK>>

\* the ghost takes the server's answer, dated now
GApply(g, r, l, k, ra) == [s \in Scopes |-> Apply(g[s], s, s \in r.gtrial, k, ra, l)]
HonestOK(r, k) ==
    CASE r.gk = "b" -> k = "blk"
      [] r.gk = "q" -> (k = "q" \/ (r.head /\ ~HeadHonest))
      [] OTHER -> TRUE

RAOK(r, l, k, ra) ==
    ~HonestRA \/ r.gk = "" \/ k \notin {"q", "blk"}
    \/ ra >= Min(IF r.gk = "b" THEN gcl[ALL].rem ELSE gcl[l].rem, MaxRA)

Fate(jr, k) ==
    CASE k = "ok" -> [jr EXCEPT !.st = "done"]
      [] k = "q"  -> IF jr.retries < MaxRetry
                     THEN [st |-> "waiting", retries |-> jr.retries + 1]
                     ELSE [jr EXCEPT !.st = "failed"]
      [] OTHER    -> [jr EXCEPT !.st = "failed"]

\* the daemon reads an answer (k, ra) or gives up ("none")
Read(l, r, k, ra) ==
    LET j == r.job
        ncl == [s \in Scopes |-> Apply(cl[s], s, s \in r.trial, k, ra, l)]
        closing == \E s \in Scopes : ncl[s].on /\ (~cl[s].on \/ ncl[s].rem > cl[s].rem)
    IN
    /\ cl' = ncl
    /\ pendC' = (pendC \/ ncl # cl)
    /\ pendBlock' = (pendBlock \/ closing)
    /\ opened' = IF r.head THEN [opened EXCEPT ![l] = k # "blk"] ELSE opened
    /\ mjob' = IF r.head THEN mjob ELSE [mjob EXCEPT ![j] = Fate(@, k)]
    /\ pendJ' = IF r.head THEN pendJ ELSE pendJ \cup {j}
    /\ c26' = IF ~r.head /\ k = "q" /\ mjob[j].retries < MaxRetry
              THEN [c26 EXCEPT ![j] = SatC(@)] ELSE c26

\* the server decides a live request; the answer is read now, or lost on the way
ServerAnswer(l, k, ra, deliver) ==
    LET r == req[l] IN
    /\ Busy(l) /\ ~r.sa /\ HonestOK(r, k) /\ RAOK(r, l, k, ra)
    /\ (~deliver => lost < MaxLost /\ WayLoss)
    /\ gcl' = GApply(gcl, r, l, k, ra)
    /\ blind' = (blind \/ (~deliver /\ r.trial = {} /\ gcl' # gcl))
    /\ blocked' = IF ~r.head /\ k = "blk" THEN [blocked EXCEPT ![r.job] = TRUE] ELSE blocked
    /\ IF deliver /\ up
       THEN /\ Read(l, r, k, ra)
            /\ req' = [req EXCEPT ![l] = NoReq]
            /\ lost' = lost
       ELSE /\ req' = [req EXCEPT ![l].sa = TRUE]
            /\ lost' = lost + 1
            /\ UNCHANGED <<cl, pendC, pendBlock, opened, mjob, pendJ, c26, vUnderK, vSecondK>>
    /\ UNCHANGED <<up, unclean, dcl, srv, djob, crashes, jumpsF, jumpsB, epoch, vRec,
                   vUnder, vSecond, vBlocked, vNotRun, underLife, underTotal, wire, failedAtStart, pdcl, blind, vUnderK, vSecondK>>

\* the deadline passes: "none"; a request the server has not decided stays at the server
Timeout(l) ==
    LET r == req[l] IN
    /\ up /\ Busy(l) /\ r.age = D
    /\ (r.sa \/ lost < MaxLost)
    /\ lost' = IF r.sa THEN lost ELSE lost + 1
    /\ Read(l, r, "none", 0)
    /\ req' = [req EXCEPT ![l] = NoReq]
    /\ srv' = IF r.sa THEN srv ELSE srv \cup {r @@ [lane |-> l, ep |-> epoch]}
    /\ epoch' = epoch + 1
    /\ UNCHANGED <<up, unclean, dcl, gcl, djob, crashes, jumpsF, jumpsB, vRec, vUnder,
                   vSecond, vBlocked, vNotRun, underLife, underTotal, wire, blocked,
                   failedAtStart, pdcl, blind, vUnderK, vSecondK>>

\* the lane of a stale request is kept in its record
ServerFinishL(e, l, k, ra) ==
    /\ e \in srv /\ e.lane = l /\ HonestOK(e, k) /\ RAOK(e, l, k, ra)
    /\ srv' = srv \ {e}
    /\ gcl' = GApply(gcl, e, l, k, ra)
    /\ blind' = (blind \/ (e.trial = {} /\ gcl' # gcl))
    /\ blocked' = IF ~e.head /\ k = "blk" THEN [blocked EXCEPT ![e.job] = TRUE] ELSE blocked
    /\ UNCHANGED <<up, unclean, cl, dcl, opened, req, mjob, djob, pendC, pendBlock, pendJ,
                   crashes, lost, jumpsF, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked,
                   vNotRun, underLife, underTotal, wire, c26, failedAtStart, pdcl, vUnderK, vSecondK>>

\* R3: the closure file before the job's row
WriteClosures ==
    /\ up /\ pendC
    /\ dcl' = [s \in Scopes |-> Strip(cl[s])] /\ pdcl' = dcl
    /\ pendC' = FALSE /\ pendBlock' = FALSE
    /\ UNCHANGED <<up, unclean, cl, gcl, opened, req, srv, mjob, djob, pendJ, crashes, lost,
                   jumpsF, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked, vNotRun,
                   underLife, underTotal, wire, c26, blocked, failedAtStart, blind, vUnderK, vSecondK>>
WriteJob(j) ==
    /\ up /\ j \in pendJ /\ ~pendBlock /\ (ROrder = "every" => ~pendC)
    /\ djob' = [djob EXCEPT ![j] = mjob[j]]
    /\ pendJ' = pendJ \ {j}
    /\ UNCHANGED <<up, unclean, cl, dcl, gcl, opened, req, srv, mjob, pendC, pendBlock,
                   crashes, lost, jumpsF, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked,
                   vNotRun, underLife, underTotal, wire, c26, blocked, failedAtStart, pdcl, blind, vUnderK, vSecondK>>

\* time: a tick may fall while requests fly, but not past a deadline or SrvMax
Dec(c) == IF c.on /\ c.rem > 0 THEN [c EXCEPT !.rem = @ - 1] ELSE c
Older(r) == IF "none" \in DOMAIN r THEN r ELSE [r EXCEPT !.age = @ + 1]
Tick ==
    /\ \A l \in Lanes : Busy(l) => req[l].age < D
    /\ \A e \in srv : e.age < SrvMax
    /\ (\E s \in Scopes : cl[s].rem > 0 \/ dcl[s].rem > 0 \/ gcl[s].rem > 0)
       \/ (\E l \in Lanes : Busy(l)) \/ srv # {}
    /\ cl' = [s \in Scopes |-> Dec(cl[s])]
    /\ dcl' = [s \in Scopes |-> Dec(dcl[s])] /\ pdcl' = [s \in Scopes |-> Dec(pdcl[s])]
    /\ gcl' = [s \in Scopes |-> Dec(gcl[s])]
    /\ req' = [l \in Lanes |-> Older(req[l])]
    /\ srv' = {[e EXCEPT !.age = @ + 1] : e \in srv}
    /\ UNCHANGED <<up, unclean, opened, mjob, djob, pendC, pendBlock, pendJ, crashes, lost,
                   jumpsF, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked, vNotRun,
                   underLife, underTotal, wire, c26, blocked, failedAtStart, blind, vUnderK, vSecondK>>

Crash ==
    /\ up /\ crashes < MaxCrash
    /\ up' = FALSE /\ unclean' = TRUE /\ crashes' = crashes + 1
    /\ srv' = srv \cup {req[l] @@ [lane |-> l, ep |-> epoch] :
                          l \in {x \in Lanes : Busy(x) /\ ~req[x].sa}}
    /\ epoch' = epoch + 1
    /\ req' = [l \in Lanes |-> NoReq]
    /\ pendC' = FALSE /\ pendBlock' = FALSE /\ pendJ' = {}
    /\ dcl' \in IF Stale THEN {dcl, pdcl} ELSE {dcl}
    /\ blind' = (blind \/ pendC)
    /\ UNCHANGED <<cl, gcl, opened, mjob, djob, lost, jumpsF, jumpsB, vRec, vUnder,
                   vSecond, vBlocked, vNotRun, underLife, underTotal, wire, c26, blocked,
                   failedAtStart, pdcl, vUnderK, vSecondK>>

Held(j) == \E s \in {LaneOf[j], ALL} : cl[s].on /\ cl[s].rem > 0 /\ cl[s].len = Cap
Exit ==
    /\ up /\ \A l \in Lanes : ~Busy(l)
    /\ ~pendC /\ pendJ = {}
    /\ \A j \in Jobs : mjob[j].st \in {"waiting", "running"} => (mjob[j].st = "waiting" /\ Held(j))
    /\ up' = FALSE
    /\ UNCHANGED <<unclean, cl, dcl, gcl, opened, req, srv, mjob, djob, pendC, pendBlock,
                   pendJ, crashes, lost, jumpsF, jumpsB, epoch, vRec, vUnder, vSecond,
                   vBlocked, vNotRun, underLife, underTotal, wire, c26, blocked, failedAtStart, pdcl, blind, vUnderK, vSecondK>>

\* R5: the clock jumps while the daemon is down
JumpFwd ==
    /\ ~up /\ jumpsF < MaxJumpF /\ jumpsF' = jumpsF + 1
    /\ dcl' = [s \in Scopes |-> [dcl[s] EXCEPT !.rem = IF @ > JF THEN @ - JF ELSE 0]]
    /\ pdcl' = [s \in Scopes |-> [pdcl[s] EXCEPT !.rem = IF @ > JF THEN @ - JF ELSE 0]]
    /\ UNCHANGED <<up, unclean, cl, gcl, opened, req, srv, mjob, djob, pendC, pendBlock,
                   pendJ, crashes, lost, jumpsB, epoch, vRec, vUnder, vSecond, vBlocked,
                   vNotRun, underLife, underTotal, wire, c26, blocked, failedAtStart, blind, vUnderK, vSecondK>>
JumpBack ==
    /\ ~up /\ jumpsB < MaxJumpB /\ jumpsB' = jumpsB + 1
    /\ dcl' = [s \in Scopes |-> IF dcl[s].on THEN [dcl[s] EXCEPT !.rem = @ + JB] ELSE dcl[s]]
    /\ pdcl' = [s \in Scopes |-> IF pdcl[s].on THEN [pdcl[s] EXCEPT !.rem = @ + JB] ELSE pdcl[s]]
    /\ UNCHANGED <<up, unclean, cl, gcl, opened, req, srv, mjob, djob, pendC, pendBlock,
                   pendJ, crashes, lost, jumpsF, epoch, vRec, vUnder, vSecond, vBlocked,
                   vNotRun, underLife, underTotal, wire, c26, blocked, failedAtStart, blind, vUnderK, vSecondK>>

\* the start: R5 (an end past the cap reads as the cap), R2 (an outstanding trial is
\* answered by nothing: the next rung, from now), the hold, R1; all written at once
Load(d) ==
    LET rem == Min(d.rem, Cap + (IF R2Pad THEN D ELSE 0)) IN   \* R5, the clamp (see R2Pad)
    IF ~d.on THEN OffC
    ELSE IF R2On /\ d.out
         THEN [on |-> TRUE, kind |-> d.kind, len |-> Next(d.len, 0),
               rem |-> Next(d.len, 0) + (IF R2Pad THEN D ELSE 0),
               trial |-> FALSE, armed |-> FALSE]
         ELSE [on |-> TRUE, kind |-> d.kind, len |-> d.len, rem |-> rem, trial |-> FALSE,
               armed |-> FALSE]
\* the every-lane scope after a lane's trial was found outstanding: closed (or kept)
\* until a block's first length after the stale trial could still be answered
\* (and each lane after the every-lane trial was: its unread answer may have been a 429)
WideC(c, kd) == LET e == MaxRA + (IF R2Pad THEN D ELSE 0) IN
            IF c.on THEN [c EXCEPT !.rem = Max(@, e)]
            ELSE [NewC(kd, MaxRA) EXCEPT !.rem = e]
HoldC(c) == IF ~(Hold /\ unclean) THEN c
            ELSE IF c.on THEN [c EXCEPT !.kind = "x", !.rem = Max(@, MinRA)]
            ELSE NewC("x", MinRA)
RestoreJob(jr, l) ==
    IF jr.st # "running" THEN jr
    ELSE IF R1On \/ l \in Flagged THEN [jr EXCEPT !.st = "failed"]
    ELSE [jr EXCEPT !.st = "waiting"]
Restart ==
    /\ ~up /\ up' = TRUE /\ unclean' = FALSE
    /\ cl' = [s \in Scopes |-> HoldC(
              IF s = ALL /\ R2On /\ R2Wide /\ (\E x \in Lanes : dcl[x].out)
              THEN WideC(Load(dcl[ALL]), "b")
              ELSE IF s # ALL /\ R2On /\ R2Wide /\ dcl[ALL].out /\ ~dcl[s].out
              THEN WideC(Load(dcl[s]), "q")
              ELSE Load(dcl[s]))]
    /\ dcl' = [s \in Scopes |-> Strip(cl'[s])] /\ pdcl' = dcl
    /\ opened' = [l \in Lanes |-> FALSE]
    /\ mjob' = [j \in Jobs |-> RestoreJob(djob[j], LaneOf[j])]
    /\ djob' = mjob'
    /\ failedAtStart' = Cardinality({j \in Jobs : djob[j].st = "running" /\ mjob'[j].st = "failed"})
    /\ underLife' = 0
    /\ UNCHANGED <<gcl, req, srv, pendC, pendBlock, pendJ, crashes, lost, jumpsF, jumpsB,
                   epoch, vRec, vUnder, vSecond, vBlocked, vNotRun, underTotal, wire, c26,
                   blocked, blind, vUnderK, vSecondK>>

-----------------------------------------------------------------------------
HeadE(l, j)  == Head(l, j) /\ ev' = <<"Head", l, j>>
PickSendE(j) == PickSend(j) /\ ev' = <<"PickSend", j>>
WriteAheadE(s) == WriteAhead(s) /\ ev' = <<"WriteAhead(trial outstanding)", s>>
AnswerE(l, k, ra, d) == ServerAnswer(l, k, ra, d) /\
    ev' = <<"ServerAnswer", l, IF req[l].head THEN "HEAD" ELSE req[l].job, k,
            IF k \in {"q", "blk"} THEN ra ELSE "-", IF d THEN "read" ELSE "LOST",
            IF req[l].trial = {} THEN "not-trial" ELSE "trial">>
TimeoutE(l)  == Timeout(l) /\ ev' = <<"Timeout(none)", l>>
FinishE(e, l, k, ra) == ServerFinishL(e, l, k, ra) /\
    ev' = <<"ServerFinish(unread)", l, IF e.head THEN "HEAD" ELSE e.job, k, ra>>
WriteClosuresE == WriteClosures /\ ev' = <<"WriteClosures">>
WriteJobE(j) == WriteJob(j) /\ ev' = <<"WriteJob", j, mjob[j].st>>
TickE   == Tick /\ ev' = <<"Tick">>
CrashE  == Crash /\ ev' = <<"Crash">>
ExitE   == Exit /\ ev' = <<"Exit(idle at cap)">>
JumpFE  == JumpFwd /\ ev' = <<"ClockJumpForward">>
JumpBE  == JumpBack /\ ev' = <<"ClockJumpBack">>
RestartE == Restart /\ ev' = <<IF unclean THEN "Restart(after crash)" ELSE "Restart">>

Nxt ==
    \/ \E l \in Lanes, j \in Jobs : HeadE(l, j)
    \/ \E j \in Jobs : PickSendE(j) \/ WriteJobE(j)
    \/ \E s \in Scopes : WriteAheadE(s)
    \/ \E l \in Lanes, k \in Kinds, ra \in RAs, d \in BOOLEAN : AnswerE(l, k, ra, d)
    \/ \E l \in Lanes : TimeoutE(l)
    \/ \E e \in srv, l \in Lanes, k \in Kinds, ra \in RAs : FinishE(e, l, k, ra)
    \/ WriteClosuresE \/ TickE \/ CrashE \/ ExitE \/ JumpFE \/ JumpBE \/ RestartE

Spec == Init /\ [][Nxt]_vars

-----------------------------------------------------------------------------
PRec              == ~vRec
GNoSendUnder      == ~vUnder
GNoSecondTrial    == ~vSecond
\* the same, counted only before anything the daemon could not know (an answer to a
\* request not a trial that it never read, or a closure read and lost to a crash
\* before its write): what R1 to R5 can be asked to hold against the server
GNoSendUnderK     == ~vUnderK
GNoSecondTrialK   == ~vSecondK
CostLife(K)       == underLife <= K
CostTotal(K)      == underTotal <= K
CostLife0 == CostLife(0)   CostLife1 == CostLife(1)   CostLife2 == CostLife(2)
CostLife3 == CostLife(3) CostLife4 == CostLife(4)
CostTotal0 == CostTotal(0) CostTotal1 == CostTotal(1) CostTotal2 == CostTotal(2)
CostTotal3 == CostTotal(3) CostTotal4 == CostTotal(4)
CostTotal5 == CostTotal(5) CostTotal6 == CostTotal(6)
\* Q4 under R1
WireR1           == \A j \in Jobs : wire[j] <= 1 + c26[j]
C26Bound         == \A j \in Jobs : c26[j] <= MaxRetry
BlockedNeverSentAgain == ~vBlocked
SentOnlyRunning  == ~vNotRun
FailedPerCrash   == failedAtStart <= Cardinality(Lanes)
FailedPerCrash1  == failedAtStart <= 1
TerminalStays == [][\A j \in Jobs : djob[j].st \in Terminal => djob'[j] = djob[j]]_vars
=============================================================================
