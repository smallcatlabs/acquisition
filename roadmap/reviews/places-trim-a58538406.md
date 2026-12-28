a58538406 — issue #638’s done-when holds by static inspection: unused fields and single-caller layers are removed, with no regression identified for ordinary stored data.

- Findings: none.
- Cases accepted under the chosen removal:
  - Page-only fields and their dedicated assertions disappear; surviving callers do not consume them.
  - An item whose id equals another place’s id counts only where it lies, consistent with the window’s row scope.
  - A tab outside the map/unique types counts its own query matches; its purported pages are not supported by the store’s page classification.
  - A folder-type row beneath a map/unique tab becomes a page, following `TabRows::standing`.
- The replacement pins named in the retirement lines exist and are included by the gate’s test selection; retained behavior remains covered in the reviewed assertions. No goldens or reference documents changed.
- Execution evidence—builds, tests, gate status and test count: **not verified**, as requested.
- Not checked: whether GGG can produce the three reported exceptional states; this review establishes their code paths, not an upstream guarantee.
- Nitpicks for unlikely cases: none raised.
- Brief improvement: explicitly state whether those exceptional persisted states are accepted behavior changes; “believed unreachable” leaves that boundary uncertain.
