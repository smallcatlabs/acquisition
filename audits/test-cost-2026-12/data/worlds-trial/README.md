# The worlds trial's planted faults

Written before anything was converted. `faults.py` holds the list: 34
small changes to product code (19 aimed at the sixteen tests of search's
`acceptance.rs`, 15 at ten tests of the CLI's `seat_faults.rs`), each
with the test it was aimed at. `faults/` holds each as a patch, made by
`faults.py write`; `faults.py run LOG.csv` plants one at a time, runs
both suites and takes it out.

| file | what it is |
| --- | --- |
| `before.csv` | each fault against the Rust tests, before the conversion |
| `after.csv` | the same patches against the converted files |

The ten seat-fault tests were chosen before the faults, by this rule:
over the two-league world, no daemon, each with something a case file
might not be able to say (a loop of forty tabs, a time three days old, a
command run as printed, a world that changes between commands, a field of
the JSON, a word that must not be said).
