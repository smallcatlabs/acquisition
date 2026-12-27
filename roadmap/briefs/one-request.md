# One request at a time, and what that lets go

The owner approved this series: fewer parts in the path a request takes, for
a cost he accepted. The aim is less code that can be wrong and less that must
be tested, with GGG's limits kept as well as before. Three builds, in order,
each with its rulings reworded before its code and the gate green.

## 1. One request out at a time

- A send starts only when no other is unanswered, across every lane and every
  account, the token endpoint and a login included, and never within 200 ms of
  another's start (invariant 1, C222).
- The accepted cost: a request nothing answers holds every other until its
  deadline, 60 s.
- Counts stay apart for each account, and a policy that mixes `Account` rules
  with others counts each kind as GGG does (C18). The owner asked for this.
- A lane's count is its last report and the number of counted sends since
  (C219). A window is timed from the end of the exchange that last changed it.
- What served several sends out at once goes: an order among reports, the
  overlap when two routes meet on one counter, the transport's first poll made
  inside the dispatcher's pass, and the refresh owned by a caller.

Kept: a job's row is written running before its request leaves, and a row
found running after a crash is never sent again (C225); a cancel or a halt
before a send leaves nothing sent (C25); a 401 is told to the session before
another send starts (C87); a job that sends nothing runs while a send is out,
and `daemon status` answers then.

Done when: the seeded simulation holds with no 429 the limiter could foresee,
the gate is green, and each retired test names what holds its property.

## 2. The header reader

A header set is usable or it is not, with one short reason in the daemon's own
words. A window is one value holding its limit and its state. The set of
headers accepted does not change, and no text of GGG's reaches a log line.

## 3. Closures

The same table of what each answer does to a closure (C216, C217), held by
less code. A closure is written to disk closed again before its trial leaves,
so a daemon that dies during a trial finds it closed.

## Not in scope

The wire protocol, which does not change. Any request to the real GGG.
