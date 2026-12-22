# Acquisition — agent entry point

## What Acquisition is

Acquisition is a Path of Exile inventory tool, rewritten from C++/Qt to
Rust under the same GGG OAuth registration as the existing app. A local
daemon owns all GGG API traffic; thin frontends share it: a CLI, an MCP
server and a desktop window. The GGG relationship (the OAuth
registration, the rate-limit standing) is the project's most valuable
asset, and every design decision defers to protecting it.
