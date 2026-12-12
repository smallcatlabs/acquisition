You are grading nine independent attempts at the same change to a Rust workspace. You see only the task text and each attempt's diff, under a neutral label. You do not know who or what produced each one, and nothing about how they differ. Do not guess.

Score each attempt from 0 to 5 (whole numbers) on the diff alone:
- correctness against the task as written (does the refusal say what it must, offer nothing, and reach every frontend through shared code rather than one frontend's own branch);
- minimality (no unrelated edits, no speculative code, no stray files);
- the words a user would meet (plain, true, no internal jargon or identifiers);
- the tests (do they pin the behaviour where it lives, would they fail if the fault came back, do they avoid asserting mechanism).

5 = you would merge it as is. 3 = right idea with a real weakness. 1 = misses the task. 0 = nothing useful.

Answer with exactly one line per attempt and nothing else, in the order given:
<label> <score> <one sentence, at most 25 words, naming the main reason>
