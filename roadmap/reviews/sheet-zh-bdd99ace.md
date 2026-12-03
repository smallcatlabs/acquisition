bdd99ace — #33’s done-when remains pending: this commit prepares searches; it lands no sitting answers.

- **P2 — tools/trade-sheet.py:3095, shape 1:** zh01 treats ten fetched gems without quality as proof that zero bounds the filter. **Failing upstream reading:** an ignored filter returns ten zero-quality gems first, while zh02 finds positive-quality gems elsewhere; both hypotheses still fit. Require a discriminating comparison, or leave that outcome inconclusive rather than prescribing `lacked = "meets_maximum"`.

- **P2 — tools/trade-sheet.py:3108, shape 2:** zh04 and zh05 do not isolate the lone abyssal socket they claim to test. **Concrete upstream input:** Darkness Enthroned is also a Stygian Vise and has two abyssal sockets, as the committed bodies already show. Results containing those belts cannot establish the lone-socket rule. Restrict both queries to items with exactly one socket, or qualify conclusions by the sockets actually fetched.

- **P2 — tools/trade-sheet.py:3115, shape 2:** zh06’s negative conclusion depends on zg02 finding unlinked chests, but the advertised `tools/trade-pages.py zh` page never reruns that control. **Failing upstream reading:** zh06 returns nothing after the previously observed unlinked listings disappear; the row still directs the reader toward a socket-counting conclusion. Schedule the control in the same sitting, or make its current success an explicit prerequisite.

- **P3 — tools/trade-sheet.py:3162, shape 1:** “the site’s commonest search” asserts a frequency ranking unsupported by the commit or supplied issue. **Concrete reading:** zh13 is presented as the most frequent site search, rather than an example needed for weighted totals. Remove the ranking or cite evidence that establishes it; the same wording also appears at line 3076 and in the generated sheet.

- **Not checked:** execution, generated-link decoding, gate results, and actual site responses — not verified, as instructed. Findings concern proposed interpretations of upstream responses; no daemon, client-input, or store-persistence code changed.
- **Nitpicks:** only the P3 “commonest” wording.
- **Issue:** its done-when covers a completed sitting, while this commit supplies preparation, so completion remains pending.
- **Plan:** no separate plan was supplied.
- **Prompt:** no change needed.
