**2e4239184^..7040b5c22 — The four previous findings are addressed, but the fix round’s done-when is only partly met.**

### Findings

- **P2 — `crates/acquisition-desktop/src/page/update.js:90`, `src/page/ask.js:48` (shapes 1, 4).** A lost click response now leaves “The window's program is not answering” on screen even after successful readings demonstrate otherwise. Lose the response to `POST /update` after the program starts the refresh, then let subsequent readings show its progress and completion. The warning remains alongside the completed report. Preserve the click failure as decision 7 requires, but describe the missing acknowledgement in the past tense and explain how to check the outcome before clicking again. Pin that sequence in the browser. This affects real users after an uncommon loopback failure, independently of persisted or GGG input.

- **P3 — `crates/acquisition-desktop/src/page/update.js:44`, `src/main.rs:108`, `src/page.rs:32–33` (shapes 3, 7).** The idle interval now has two production definitions, while the module documentation still says the timer runs only when the program says. Changing Rust’s `IDLE_AGAIN` to ten seconds would leave a failed first reading retrying after five. Supply the initial interval from the same definition and describe the fallback in both script and module documentation. This affects maintainers when the interval changes and users encountering an initial connection failure afterward.

### Cases the brief accepts

- Changes above the viewport can move visible items despite preserving the scroll offset.
- A pick can disappear when its item leaves the league.
- A refresh started elsewhere updates the list without appearing in the refresh bar.
- A busy window or unreadable store can defer the basis until a later reading.
- A failed reading remains silent when no round is open or a click’s refusal already stands.

### What I did not check

Gate, browser execution, test results and timing were **not verified** under the read-only review instructions.

### Nitpicks

The duplicated idle interval and stale timer documentation are minor. The misleading connection warning warrants correction.

### Brief and review prompt

Decision 7 resolves the refusal’s lifetime but should distinguish an unanswered click from a program that is currently unreachable.
