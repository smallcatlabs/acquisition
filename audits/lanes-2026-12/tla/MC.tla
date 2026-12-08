--------------------------------- MODULE MC ---------------------------------
EXTENDS Lanes
\* two lanes, one job each
J2      == {"j1", "j2"}
LaneOf2 == [j \in J2 |-> IF j = "j1" THEN "A" ELSE "B"]
\* two lanes, two jobs on A and one on B
J3      == {"j1", "j2", "j3"}
LaneOf3 == [j \in J3 |-> IF j = "j2" THEN "B" ELSE "A"]
\* three lanes, one job each
L3       == {"A", "B", "C"}
LaneOf3L == [j \in J3 |-> CASE j = "j1" -> "A" [] j = "j2" -> "B" [] OTHER -> "C"]
\* one lane, one job
J1      == {"j1"}
LaneOf1 == [j \in J1 |-> "A"]
=============================================================================
