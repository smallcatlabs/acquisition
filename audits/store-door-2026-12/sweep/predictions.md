# Predictions, written before any measurement (2026-12-06)

P1. At least a third of acquisition-protocol's request variants need a live answer from the
    running daemon (category iii): at least hello, daemon_stop, the status/dashboard's in-memory
    limiter and rails state, login's interactive steps, and the rails reset.
P2. The socket door (the daemon's per-connection server, the frame readers, the Unix and pipe
    endpoints, hello, and the client's connect/discovery code) is under 15% of the daemon, client
    and protocol crates' 22,617 production lines (< 3,400), and the lines that would be deleted
    outright, not rewritten, are under 8% of the production lines of the seven crates.
P3. Fewer than 5 issues or ledger rows record a fault a user hit in the socket door (socket,
    pipe, framing, discovery, hello); faults caught by tests or CI outnumber them at least two to one.
P4. Under 30% of the daemon's tokio uses serve clients only; the majority serve sending
    (limiter waits, gate, refresh single-flight, deadlines) or lifecycle, so a daemon without the
    socket stays async and B does not delete tokio.
P5. daemon.db is written by the daemon alone today (frontends at most read it, read-only), so
    frontends writing the queue contradicts at least one standing ruling's sentence beyond C2/C12.
