`38584312` — The fix-round done-when does not hold. The Windows smoke still accepts a desktop that ignores Ctrl-C, and the inherited-process cleanup fix has no committed regression check.

- **P2 · `tools/release-smoke.sh:235` · shape 2.** A Windows desktop can serve the expected page, ignore Ctrl-C, and still earn `release-smoke: ok`. The new message accurately reports the skipped check, but the prior review required a native console interrupt and a successful exit. Send that interrupt, require exit status zero within the deadline, and reserve forced termination for cleanup.
- **P2 · `tools/release-smoke.sh:231` · shape 2.** The shutdown probe treats every curl error as evidence that the address closed. If the desktop exits zero but leaves a child listening on the port, a child that accepts the connection and sends no response makes curl time out, and the smoke passes. Require a refused connection to the same loopback port and fail on a timeout.
- **P2 · `tools/release-smoke.sh:55`.** Initializing `desktop` and `dir` fixes the inherited-environment fault, but the commit describes the regression check only in its message. Removing either initializer leaves the normal release smoke green. Pin the early archive-failure case with a live sentinel PID and a marker-producing `acq` in the inherited directory, and require both to stay untouched.
- **P3 · `README.md:70` · shapes 1 and 3.** Immediately after commands that extract three `alpha.1` binaries, the reader is told to “Keep the four binaries together.” Line 35 also still attributes four programs to every release. Scope the four-program inventory to `alpha.2` and say “Keep the extracted binaries together” after the commands.

**Execution not verified** — The review was read-only, so I did not run the gate, smoke an archive, or dispatch the workflow.

**Nitpicks** — The README count is minor because the new sentence identifies the correct release. The inherited-PID case is uncommon, but signaling an unrelated process makes its regression check substantive.

**Brief, plan, or prompt** — The fix-round plan should record the Windows shutdown check as deferred if the project accepts a page-only smoke there.
