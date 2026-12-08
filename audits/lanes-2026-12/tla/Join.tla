------------------------------- MODULE Join --------------------------------
(***************************************************************************)
(* Rule 1's late join against rule 4's closures. Two routes share one     *)
(* policy P on the server; the daemon does not know it until a report      *)
(* names P. "A route sends on a lane of its own until a report names its   *)
(* policy, then on that policy's lane." The lane a route is on is not kept *)
(* on disk ("any lane state kept on disk" is not in scope); a closure is.  *)
(* The ghost gcl is the server's view: a 429 of P restricts P, whichever   *)
(* route met it. A send of a route of P while the ghost closure of P       *)
(* stands is a send of the closure's scope while it stands.                *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Routes,       \* e.g. {"R1","R2"}, all of policy P on the server
    Flagged,      \* routes that take no HEAD
    MaxCrash,
    MaxBad,
    AnswerRule,   \* "trial": only the trial's answer changes a closure (the design);
                  \* "any": any answer over it does (the guard removed);
                  \* "dated": an answer changes it when its send started after the
                  \*   closure's last change (a restatement, dated as rule 1's reports)
                  \* "mono": a closing answer (a 429) always holds a standing closure
                  \*   again at its rung (no climb unless it is the trial's); an
                  \*   ending answer (a 2xx) ends it only if dated as above
    ServerHonest, \* TRUE: a send started while P is restricted (ghost closed, its
                  \*   end not reached) is answered 429, HEAD or GET (unknown: N24
                  \*   says HEADs are uncounted, not what they answer in a restriction)
    HeadFree,     \* TRUE: a HEAD is uncounted (N24), so it never takes the server's
                  \*   trial; a GET beside it at the end is no second trial
    R4,           \* round 2: each closure carries the routes that were on its lane, kept
                  \*   on disk; a send of a route needs every closure naming it open
    Headerless,   \* round 2: an answer may carry no report (a headerless 5xx, N35): it
                  \*   teaches nothing and, by rule 2, opens the route anyway
    RouteKeyed    \* TRUE: step 1's reading: a closure is keyed by the route
                  \*       that met it (C190's key); FALSE: by the lane (step 2)

P    == "P"
Keys == Routes \cup {P}
OffC == [on |-> FALSE, rem |-> 0, trial |-> FALSE]
NewC == [on |-> TRUE, rem |-> 1, trial |-> FALSE]

VARIABLES up, lane, opened, cl, dcl, gcl, fl, srv, crashes, bad, vUnder, vGet, ev, ctr, mem, dmem
view == <<up, lane, opened, cl, dcl, gcl, fl, srv, crashes, bad, vUnder, vGet, ctr, mem, dmem>>
vars == <<view, ev>>

Init ==
    /\ up = TRUE
    /\ lane = [r \in Routes |-> r]
    /\ opened = [r \in Routes |-> FALSE]
    /\ cl = [k \in Keys |-> OffC] /\ dcl = cl
    /\ gcl = OffC
    /\ fl = {} /\ srv = {}
    /\ crashes = 0 /\ bad = 0 /\ vUnder = FALSE /\ vGet = FALSE /\ ctr = [k \in Keys |-> 0] /\ mem = [k \in Keys |-> {}] /\ dmem = mem /\ ev = <<"Init">>

\* the closures over a send of route r, as the daemon knows them
Over(r) == (IF RouteKeyed THEN {r} ELSE {lane[r]}) \cup (IF R4 THEN {k \in Keys : r \in mem[k]} ELSE {})
Permit(r) == \A k \in Over(r) : ~cl[k].on \/ (cl[k].rem = 0 /\ ~cl[k].trial)
Busy(r) == \E q \in fl : lane[q.route] = lane[r]

Send(r) ==
    LET head == r \notin Flagged /\ ~opened[r]
        T == {k \in Over(r) : cl[k].on /\ cl[k].rem = 0}
        gT == gcl.on /\ gcl.rem = 0 /\ ~gcl.trial /\ ~(HeadFree /\ head)
    IN
    /\ up /\ ~Busy(r) /\ Permit(r)
    /\ fl' = fl \cup {[route |-> r, head |-> head, trialOf |-> T, gtrial |-> gT, seen |-> ctr,
                       restricted |-> gcl.on /\ gcl.rem > 0]}
    /\ cl' = [k \in Keys |-> IF k \in T THEN [cl[k] EXCEPT !.trial = TRUE] ELSE cl[k]]
    /\ gcl' = IF gT THEN [gcl EXCEPT !.trial = TRUE] ELSE gcl
    /\ vUnder' = (vUnder \/ (gcl.on /\ (gcl.rem > 0 \/ gcl.trial)))
    /\ vGet' = (vGet \/ (~head /\ gcl.on /\ (gcl.rem > 0 \/ gcl.trial)))
    /\ ev' = <<IF head THEN "HEAD" ELSE "GET", r, "on lane", lane[r]>>
    /\ UNCHANGED <<up, lane, opened, dcl, srv, crashes, bad, ctr, mem, dmem>>

\* k: "ok" (a 2xx with P's report) or "q" (a 429 with P's report)
Ladder(c, k) == IF k = "ok" THEN OffC ELSE [on |-> TRUE, rem |-> 1, trial |-> FALSE]
\* "h" teaches nothing: for a trial it is "any other": closed again at its rung

Answer(x, k) ==
    LET r == x.route
        key == IF k = "h" THEN lane[r]          \* no report: the lane is unchanged
               ELSE IF RouteKeyed THEN r ELSE P   \* the report names P: the lane is P's
        ncl == [c \in Keys |->
                  IF c \in x.trialOf /\ cl[c].on THEN Ladder(cl[c], k)
                  ELSE IF c = key /\ ~cl[c].on /\ k = "q" THEN NewC
                  ELSE IF c = key /\ cl[c].on /\ AnswerRule = "any" THEN Ladder(cl[c], k)
                  ELSE IF c = key /\ cl[c].on /\ AnswerRule = "dated" /\ x.seen[c] = ctr[c]
                       THEN Ladder(cl[c], k)
                  ELSE IF c = key /\ cl[c].on /\ AnswerRule = "mono" /\ k = "q"
                       THEN [cl[c] EXCEPT !.rem = 1]   \* held again at its rung; a trial stays out
                  ELSE IF c = key /\ cl[c].on /\ AnswerRule = "mono" /\ k = "ok" /\ x.seen[c] = ctr[c]
                       THEN OffC
                  ELSE cl[c]]
    IN
    /\ up /\ x \in fl /\ k \in {"ok", "q"} \cup (IF Headerless THEN {"h"} ELSE {})
    /\ (k = "q" => bad < MaxBad)
    /\ bad' = IF k = "q" THEN bad + 1 ELSE bad
    /\ fl' = fl \ {x}
    /\ lane' = IF k = "h" THEN lane ELSE [lane EXCEPT ![r] = P]
    /\ mem' = IF k = "h" THEN mem ELSE [mem EXCEPT ![key] = @ \cup {r}]
    /\ dmem' = IF k = "h" THEN dmem ELSE [dmem EXCEPT ![key] = @ \cup {r}]
    /\ opened' = [opened EXCEPT ![r] = TRUE]
    /\ cl' = ncl
    \* every ladder step or opening is a change, even one that leaves the same record
    /\ ctr' = [c \in Keys |-> IF ncl[c] # cl[c] \/ (c \in x.trialOf /\ cl[c].on)
                                \/ (c = key /\ cl[c].on /\ AnswerRule # "trial" /\
                                    (AnswerRule = "any" \/ x.seen[c] = ctr[c]
                                     \/ (AnswerRule = "mono" /\ k = "q")))
                             THEN (ctr[c] + 1) % 4 ELSE ctr[c]]
    /\ dcl' = ncl            \* written at once: the write window is Lanes.tla's
    /\ gcl' = IF x.gtrial THEN Ladder(gcl, k)
              ELSE IF ~gcl.on /\ k = "q" THEN NewC ELSE gcl
    /\ (ServerHonest /\ x.restricted => k \in {"q", "h"})
    /\ ev' = <<"Answer", r, IF x.head THEN "HEAD" ELSE "GET", k,
               IF x.trialOf = {} THEN "not-trial" ELSE "trial">>
    /\ UNCHANGED <<up, srv, crashes, vUnder, vGet>>

Tick ==
    /\ fl = {} /\ srv = {}
    /\ \E k \in Keys : cl[k].rem > 0 \/ dcl[k].rem > 0
    /\ cl' = [k \in Keys |-> IF cl[k].rem > 0 THEN [cl[k] EXCEPT !.rem = 0] ELSE cl[k]]
    /\ dcl' = [k \in Keys |-> IF dcl[k].rem > 0 THEN [dcl[k] EXCEPT !.rem = 0] ELSE dcl[k]]
    /\ gcl' = IF gcl.rem > 0 THEN [gcl EXCEPT !.rem = 0] ELSE gcl
    /\ ev' = <<"Tick">>
    /\ UNCHANGED <<up, lane, opened, fl, srv, crashes, bad, vUnder, vGet, ctr, mem, dmem>>

Crash ==
    /\ up /\ crashes < MaxCrash /\ fl = {}
    /\ up' = FALSE /\ crashes' = crashes + 1
    /\ ev' = <<"Crash (or a clean exit)">>
    /\ UNCHANGED <<lane, opened, cl, dcl, gcl, fl, srv, bad, vUnder, vGet, ctr, mem, dmem>>

Restart ==
    /\ ~up /\ up' = TRUE
    /\ lane' = [r \in Routes |-> r]          \* lanes are not kept on disk
    /\ opened' = [r \in Routes |-> FALSE]
    /\ cl' = dcl
    /\ mem' = dmem
    /\ ev' = <<"Restart">>
    /\ UNCHANGED <<dcl, gcl, fl, srv, crashes, bad, vUnder, vGet, ctr, dmem>>

Next ==
    \/ \E r \in Routes : Send(r)
    \/ \E x \in fl, k \in {"ok", "q", "h"} : Answer(x, k)
    \/ Tick \/ Crash \/ Restart

Spec == Init /\ [][Next]_vars

NoSendUnderClosure == ~vUnder
\* the same, for GETs alone (a HEAD may not count, N24)
NoGetUnderClosure == ~vGet
=============================================================================
