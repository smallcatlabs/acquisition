d495b1f09^..cd9af8b31: the issue’s done-when and the earlier reviews’ findings are addressed in the committed code and tests.

- **Findings:** None. The dispatcher check covers client submissions, apply children, deep-fetch children and restored rows; listing landings and recoverable upstream 429s invalidate the previous judgment. The revised apply test exercises a previously judged fetch waiting when its listing drops the tab. The changed golden follows from the new local refusal.
- **Case accepted:** A request already started finishes to its answer; a recoverable 429 requires judgment before retry.
- **Case accepted:** No stored listing admits the fetch.
- **Case accepted:** Substash membership remains unchecked where the parent’s stored rows name no substashes.
- **Case accepted:** An unreadable store causes no local “not found” ending.
- **Case accepted:** A tab newer than the stored listing may require another listing fetch, as C164 permits.
- **What I did not check:** Execution, gate status, test results and breaker outcomes are **not verified**; this was a read-only review without builds, tests or daemon runs.
- **Nitpicks:** None.
- **Brief/plan/prompt:** No impediment or suggested change; the supplied issue, C227 and saved reviews establish the scope.
