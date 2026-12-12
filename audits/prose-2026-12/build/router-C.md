# Acquisition

Acquisition is a Path of Exile inventory tool written in Rust. A local
daemon (`acqd`) owns all traffic to GGG's API; a CLI (`acq`), an MCP
server (`acq-mcp`) and a desktop window are thin frontends over it. The
crates are under `crates/`.

A change is done when `tools/gate.sh` exits 0.
