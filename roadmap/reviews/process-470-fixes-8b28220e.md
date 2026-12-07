`8b28220e` — The fix-round done-when is unmet. Removing the writer fixes the data-loss paths, but the printed road can still identify the wrong work.

- **P1 — `tools/road.py:92`, shape 8.** With `GH_REPO` set to a fork that also has an open `#410`, the command prints the fork’s title and labels beside Acquisition’s persisted `#410` and exits successfully. Bind the lookup to `smallcatlabs/acquisition` and pin the overlapping-number case.
- **P1 — `tools/road.py:107`, shape 1.** If an open road issue falls beyond the 1,000 results returned by GitHub, its row says it “is not open” and suggests deletion even though the upstream response never established its state. Look up the missing number directly or mark its state unknown.
- **P2 — `tools/road.py:92`.** On a checkout without `gh` on `PATH`, `subprocess.run` raises `FileNotFoundError` before the command can print its numbers-only fallback. Handle failure to launch `gh` through the same fallback as a failed GitHub request.

**Not verified** — Gate and breaker results, command output, and live GitHub issue state. The requested review was read-only.

**Nitpicks** — None. The 1,000-result case requires a larger backlog, but it gives an incorrect status for open work.

**Brief and prompt** — The commit explicitly records why it retained the shape check, so that prior finding has the requested disposition. The reason given still conflicts with the issue’s express freeze on new governance checks.
