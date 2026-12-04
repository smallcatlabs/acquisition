# keychain — are two programs under one identifier one to the keychain?

The third doubt of `roadmap/briefs/hindsight-4-design.md`. With no
daemon, each frontend reads an account's keychain item itself. macOS
asks for the login password once an item for each program it does not
yet trust, and it knows a signed program by its designated
requirement: for a release, its identifier and the team
(`RUN-LEDGER.md`, 2026-09-12 and 2026-10-15, where a rebuilt `acqd`
was not asked again).

## The prediction, written before the run

Two different programs signed by one team under one identifier carry
one requirement, so an item made by the first is read by the second
with no prompt. The same code under another identifier is asked.

## The test

`reader_a` and `reader_b` are different programs (other code, another
name, another hash) that make, read and delete one item through the
`keyring` crate, as `acqd` does, and print how long the call took: a
prompt is seconds of a person's time, an answer with none is
milliseconds. `run.sh` signs both under one identifier and a copy of
`reader_b`, `reader_c`, under another, all with the Developer ID, and
then:

1. `reader_a` makes the item.
2. `reader_a` reads it: the baseline, no prompt.
3. `reader_b` reads it: **the question**.
4. `reader_b` reads it as the child of another program, as an agent
   host would start it.
5. `reader_c` reads it: **the control**, where a prompt must appear,
   or the test could not have seen one.
6. `reader_a` deletes the item.

It runs in Terminal on the Mac, by a person at the screen: over ssh
the keychain answers "User interaction is not allowed" to everything,
which is itself a finding for a frontend started from an ssh session.
The item is `acquisition-spike-keychain`, of no value, and no item of
Acquisition's own is touched.

```sh
cargo build --release --offline && ./run.sh    # writes result.log
```

## The result

Not run yet.
