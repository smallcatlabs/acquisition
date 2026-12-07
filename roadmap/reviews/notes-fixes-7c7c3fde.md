`b5c942c7..7c7c3fde` — The fix round’s done-when holds in part. The filter naming, CLI JSON assertions, and window key comparison address their findings. The corpus test still misclassifies clause places.

- **P2 · Shape 2** — `crates/acquisition-search/tests/trade_translate.rs:928` — The test exempts every occurrence of a word found anywhere in the clause’s `site`, regardless of how the note uses it. In the new client fixture, the filter at `stats.0.0` has ID `stats.0`. Appending “its group `stats.0` is unsupported” to that filter’s notes passes the scan because it blanks `stats.0` in both the legitimate ID diagnostic and the erroneous group reference. The converse also fails. For client ID `pseudo.stats.0`, the translator legitimately echoes the unknown total name `stats.0`, but the scanner sees only `pseudo.stats.0` in `site` and flags the note. Limit the exemption to the value occurrence in the diagnostic that emits it. Pin both the appended group reference and the pseudo-name echo.
- **P3 · Shape 7** — `crates/acquisition-search/src/trade/translate.rs:2225` — An ordinary client filter now resolves its catalogue entry twice. A supported pseudo filter scans the totals table here for its display name and again at line 1876 for translation. An ordinary hash stat likewise repeats `stats.texts(id)` at line 1936. Resolve the entry once before the early returns and use that result for both naming and translation.

**Not verified** — Gate status, test execution, mutation results, and before/after counts. The review was read-only.

**Nitpicks** — Only the duplicate catalogue lookup. It adds work on ordinary inputs, but I found no wrong translation from it.

**Brief** — Amend the corpus-test criterion to permit a clause’s own value in its diagnostic even when that value spells a place. The current wording forbids an echo the correction explicitly requires.
