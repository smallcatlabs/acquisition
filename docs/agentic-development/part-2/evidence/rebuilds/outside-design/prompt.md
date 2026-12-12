You are asked for a fresh design and an honest size estimate. Work only from the three things in this directory, and read nothing outside it:

- `PROPERTIES.md`: what the tool is, and five properties it must keep.
- `API-FACTS.md`: numbered facts about the game company's (GGG's) HTTP API, its rate limits, its OAuth flow and its Cloudflare front, as observed.
- `protocol/`: the Rust types of the contract that three frontends (a command line, an MCP server for AI agents, a desktop window) use today to ask for work and read its state.

Background. The tool lets a player of an online game fetch and search their own inventory through the game company's API. The API allows about thirty fetches in six minutes on its tightest policy, a full refresh of a large account is thousands of requests over hours, and a wait for the rate limit can reach five minutes. The project's standing with the game company (its API registration and its record of never exceeding the limits) is the thing it protects above all. Several frontends may run at once on one machine, and a frontend may exit while work is in flight. The threat model is bugs, crashes, restarts and network faults; not an adversary on the user's machine.

The existing implementation has a separate background process that alone talks to the API. The texts you are given use the word "daemon" because of that. You are NOT bound to it. Treat the properties as: every request this tool makes to the game company from this machine passes one rate limit and one gate; the response headers correct the local prediction; a Cloudflare block is never retried through; the user agent stays as registered; refresh tokens are never plaintext on disk. You are not told how large the existing implementation is, on purpose. Do not try to find out.

What I want, in this order:

1. **The smallest design you would stand behind**, in Rust, that keeps the five properties and serves the three frontends what the protocol shows they need. Say what the pieces are and how a request travels through them. If you would not have a separate background process, say what replaces it and how the properties survive several frontends, a crash mid-send, and a rotating refresh token.

2. **A size estimate**: production lines of Rust (not tests, not generated code), per piece, as a low-high range, with one sentence of reasoning each, and a total. Then the same for tests you would consider the minimum to trust it. Be concrete about what you are counting. If you think your own estimate is likely to be low, say by how much and why; first estimates of this kind usually are.

3. **What forces the size.** Which of the five properties, which API facts and which parts of the protocol account for most of the code? Name the three most expensive requirements. If you could strike or weaken one thing in the protocol or the properties to save the most code, what would it be, what would it save, and what would a user or the game company lose?

4. **A second design if the first has a background process (or the reverse)**: the best version of the other choice, sized the same way, and which you would pick and why. Say what evidence would change your pick.

5. **What you left out on purpose**, and the risk of each omission. **What you are unsure of** in the API facts, and what you would want measured before building.

Be plain and specific. No preamble. I will compare your answer with the existing code and with designs proposed by the people who built it, so do not hedge toward what you guess exists; give me what you would build.
