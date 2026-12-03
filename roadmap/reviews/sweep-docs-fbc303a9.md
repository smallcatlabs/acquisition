07eb17bf^..fbc303a9 — the claimed documentation alignment is not fully met; no production behavior change found.

- **P3 — `decisions/daemon.md:36`, shapes 1 and 3:** C135 still incorrectly says a lifetime refreshes “only within the refresh margin of expiry.” Concrete client input: `AuthCheck` with an access token valid for another hour forces a refresh through `daemon/server.rs:391`; upstream 401 rejection also permits an earlier refresh. Qualify the rule as ordinary token reuse and preserve those exceptions, as `TESTING-NOTES.md` already does.

- **P3 — `tools/trade-split.py:39`, shape 1:** “A sanitized export holds no body” incorrectly equates HAR sanitization with omitted response content. Concrete input: a Chrome sanitized HAR containing `response.content.text` is accepted by this script’s `body()` reader; Chrome sanitization excludes sensitive headers, while its [HAR writer collects response content](https://github.com/ChromeDevTools/devtools-frontend/blob/main/front_end/models/har/Writer.ts). Remove the parenthetical and require retained response bodies independently of sanitization.

- **Not checked:** builds, tests, gate, breakers and runtime behavior — not verified, as instructed; review used the committed trees rather than the later checkout.
- **Nitpicks for unlikely cases:** none; both findings concern ordinary supported operations, though their defects are in words alone.
- **Brief/plan:** none was supplied; a concise acceptance checklist would make this broad documentation round easier to judge.
- **Prompt:** no change needed.
