`faa5b013` — The done-when does not hold. The five-target build, packaging, and macOS signing changes are present, but the install instructions point to the wrong release and the Windows smoke can pass a broken shutdown.

- **P2 · README.md:35 · shapes 3 and 6.** The install section promises four programs, but every archive name and download command below it selects `alpha.1`, which has no `acq-desktop`. A reader following those commands cannot launch the window. Identify `alpha.2` as the first four-program release and distinguish it from the published `alpha.1` downloads.
- **P2 · tools/release-smoke.sh:209 · shape 2.** A Windows desktop that ignores its documented Ctrl-C passes because the smoke forcibly kills it, discards its exit status, and counts the closed address as success. Deliver a native console interrupt and require a successful exit within the deadline. Reserve forced termination for cleanup after a failed check.
- **P2 · tools/release-smoke.sh:52.** Cleanup can kill an unrelated process. If the caller exports `desktop` with a live PID and the archive fails its contents check, the exit trap signals that PID before the smoke has launched a desktop. Initialize `desktop` to empty before installing the trap and assign it only from the child the smoke starts.
- **P2 · tools/release-smoke.sh:105 · shape 1.** A packaged desktop that hangs on `--version` stalls the smoke before any bounded startup poll begins. Apply a deadline to the version probe and reap the child on timeout.
- **P3 · tools/release-smoke.sh:107 · shape 8.** The version check accepts a stale CLI and desktop that agree with each other even when the packager names the archive for a newer build. Compare the reported versions with the expected version used to name the archive.
- **P3 · README.md:114 · shape 1.** “Writes nothing” is wider than the implementation. A normal app-window launch creates a temporary browser profile, and cleanup can report that its files remain. Scope the read-only guarantee to the account’s store.

**Execution not verified** — The gate result and the hand-dispatched unsigned run covering all five archives, including its close-record run ID, require evidence outside this read-only commit review.

**Nitpicks:** The unqualified README wording is minor. The inherited-PID case is unlikely, but its effect on an unrelated process makes it substantive.

**Brief, plan, or prompt:** The brief could make Windows acceptance explicit by naming the user-visible stop action and expected exit status.
