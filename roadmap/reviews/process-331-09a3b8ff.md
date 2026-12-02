7fe3efd4^..09a3b8ff — the issues’ done-when lines do not fully hold: the check replacing #223’s review row leaves ordinary spellings unguarded.

- **P2 — tools/arch-check.sh:1208 — shapes 1, 10.** The export check loses declaration context across lines except for functions, traits and enums, so retiring the review row removes coverage it still needs. Concrete source input: `pub use {\n    reqwest::Client,\n};` passes this reader because `pub use` and `reqwest` occur on different lines; multiline aliases and field types have the same cause. A fix must inspect complete declarations regardless of wrapping, with breakers for those forms, or retain review coverage for them.

- **P2 — tools/arch-check.sh:1192 — shapes 1, 10.** The timer check misses ordinary deadline APIs while claiming that the transport sets no timer. Concrete source input: `tokio::time::timeout_at(deadline, builder.send()).await` matches neither this regex nor the daemon-only timer check, so adding Tokio as a transport dependency permits an independent send deadline without this refusal. A fix must cover the timer family, including `timeout_at`, `sleep_until` and `interval_at`, and pin those spellings, or retain the retired row’s timer review requirement.

- Execution, gate results, breaker outcomes, fresh-clone `winclippy`, and second-lane clone availability/close: **not verified**, as requested; this review read committed changes and affected callers only. Neither finding concerns client, persisted or upstream input; both concern Rust source consumed by the architecture check.

- Nitpicks: neither finding; both weaken the replacement for an explicitly retired safeguard.

- Issues: the supplied text was sufficient. Plan: none was supplied or needed. Prompt: no change suggested.
