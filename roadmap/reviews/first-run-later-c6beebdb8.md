758027346, 279774fe9, 206814998, c6beebdb8, reviewed as one round: the requested done-when does not fully hold.

Findings, most severe first:

- **P1 — `crates/acquisition-verbs/src/refresh.rs:1502`, shape 7:** The terminal result changes the plain status without correcting its tally, so completion totals can contradict the recorded outcome. **Persisted input:** a refresh finishes successfully, then the daemon stops before the window reads its end; `result_on_disk` supplies success, but `download_said` prints “Done: 0 downloaded” if no progress was observed, or an earlier partial count otherwise. The existing test at `tests/daemon.rs:1123` stages this lifecycle without checking the new sentence. Final counts must come from the terminal outcome, preserving preceding rounds’ counts; unavailable counts must remain unknown. Real accounts meet this infrequently when a daemon stops between readings.

- **P2 — `crates/acquisition-verbs/src/words.rs:517`, shape 4:** “Click the same button for the rest” gives an unavailable remedy after an offered download is stopped. **Client input:** accept the league’s bulk pages offer, then press Stop; accepting it consumed the offer, and the stopped pages request produces no replacement, so its Download button is gone. The first-run league button likewise disappears after selection. Retain a resumable offer or name the actual available steps for that request. A real account meets this whenever the player stops one of these downloads.

- **P2 — `crates/acquisition-verbs/src/words.rs:570`, shape 1:** The first account closure is presented as this refresh’s wait without checking which routes it closes. **Upstream-derived input:** a stash lane remains closed after a restriction, while a character-only refresh for that account runs or waits on its own allowance; `jobs::of_account` retains the stash closure, and this function attributes its pause and countdown to the character download. State a wait only where the closure applies to the outstanding work, or explicitly describe it as a separate restriction. Real accounts can meet this during an uncommon GGG restriction; no hand-made state is required.

Cases the brief accepts:

- C232 permits one window-owned refresh at a time; explaining disabled controls satisfies #711 without adding queuing.
- Update retains its one-day cutoff, and the bulk pages offer also skips pages downloaded within a day; it does not promise an unconditional refetch.
- Offers require another click and recompile before submission; displaying an offer starts no GGG traffic.
- Values selecting lines by other means retain their existing textual headings, as #715 requests.

What I did not check and why:

- Execution-dependent done-when, including the gate, tests and browser behavior: **not verified**, as execution was prohibited.
- GitHub issue bodies were unreachable and escalation failed; acceptance was assessed against the commit messages and cited audit report.
- Live GGG behavior and the real store were outside this read-only review.

None of these findings is a nitpick confined to a hand-made case; the first and third concern infrequent supported states.

Including the issue bodies inline would make the exact acceptance criteria available without GitHub access.
