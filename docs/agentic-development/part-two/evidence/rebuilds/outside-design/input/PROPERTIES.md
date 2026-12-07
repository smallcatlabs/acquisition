# What the tool is, and the five properties it must keep

## What Acquisition is

Acquisition is a Path of Exile inventory tool, rewritten from C++/Qt to
Rust under the same GGG OAuth registration as the existing app. A local
daemon owns all GGG API traffic; thin frontends share it: a CLI, an
MCP server and a desktop window. The GGG relationship (the OAuth
registration, the rate-limit standing) is the project's most valuable
asset, and every design decision defers to protecting it.

## Invariants
As few as possible, each a property, never a mechanism. Each names
what fails if it breaks, and says where nothing does yet.

1. **Every daemon-originated request to GGG goes through one rate-limit
   choke point and one send-lifetime global gate**: API GET, HEAD
   probe, OAuth code exchange and OAuth refresh (the token endpoint has
   its own policy, ground truth N33). The browser-owned authorize
   navigation is outside this boundary. A daemon HTTP path that
   bypasses the choke point or the gate is a critical bug however
   reasonable it looks locally.

2. **Rate-limit headers from GGG (`X-Rate-Limit-*`) are the source of
   truth.** Local rate-limit state is a prediction; headers correct it.

3. **Never retry through a Cloudflare block.** Recognition signatures
   and the one known incident: ground truth N1–N4, N28.

4. **The user-agent string stays continuous with the existing
   registration** ("Acquisition 1.0, same registration, new
   capabilities").

5. **Refresh tokens are never stored in plaintext on disk.** The OS
   keyring is their default home.
