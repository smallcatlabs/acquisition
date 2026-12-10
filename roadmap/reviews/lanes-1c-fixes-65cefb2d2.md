`65cefb2d2` — The fix round’s done-when does not hold. The watcher can still cut a drain short, and its stop request can reach a successor daemon.

- **P1 — `tools/preflight.sh:352` (shapes 1, 2).** The watcher treats a failed stop command as permission to send SIGTERM, even when the daemon acknowledged the request and is draining. With `ACQ_STOP_WITHIN=0`, an upstream 429 can trigger the request, Ctrl-C can deliver the first signal during the drain, and the fallback SIGTERM then forces exit before checkpoint. A failed status read at line 305 has the same consequence. An inconclusive IPC result must never authorize a second signal. Pin an acknowledged stop whose wait expires during a terminal-initiated drain.
- **P2 — `tools/preflight.sh:302`.** The PID check and the stop request use separate connections. If the watched daemon exits after answering status and another frontend starts a daemon on the same world socket, `acq daemon stop` stops the successor, potentially ending its memory-only login. Bind the stop to the peer whose identity was checked, and stage replacement between identification and stop.
- **P2 — `tools/preflight-breakers.sh:230` (shape 2).** The stand-in returns exit status 1 for `{"stopped":false,"running":false}`, but the real CLI returns 0 for that answer. If the watched PID remains alive after its socket becomes unreachable between status and stop, the watcher clears `stopper` without taking any action and waits for the daemon to exit on its own. Match the CLI’s actual exit status and distinguish an absent peer from a confirmed exit when deciding whether cleanup succeeded.
- **P2 — `tools/preflight-breakers.sh:344` (shape 2).** The pending-scan breaker can deadlock if the runner pauses long enough for the stand-in to exit during its 0.3-second startup window. `launch_daemon` then joins the watcher on its failure path, while the watcher waits for `HOLD` to be removed by a line the caller can no longer reach. Release the stand-in to write its block and exit only after launch has returned, and bound the wait so setup failures report a verdict.
- **P2 — `tools/first-contact.sh:112` (shape 2).** Closing stdin fixes the reviewed client input `refresh --apply=-`, but every first-contact breaker exits before invoking `contact`, so removing the redirection leaves them green. Pin the command boundary with readable input supplied to the driver and a stand-in client that must observe EOF.

**Execution — not verified.** The gate, breakers, and mock rehearsals require execution, which the read-only review excluded.

**Nitpicks.** None of the findings above. The previously reported inaccessible queue directory was explicitly declined with a scope rationale.

**Brief.** State that only the launched daemon may be stopped and that its drain must survive one terminal interrupt.  
**Plan.** Exercise peer replacement and the real CLI’s absent and acknowledged-but-unconfirmed outcomes.  
**Prompt.** No change needed.
