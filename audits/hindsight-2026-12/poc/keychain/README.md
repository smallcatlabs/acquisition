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

## The result (2026-12-03, macOS 27.2.1, run by the owner)

The prediction held.

| Step | Program | Identifier | Answer |
| --- | --- | --- | --- |
| 1 | `reader_a` makes the item | `…spike-keychain` | written, 16 ms |
| 2 | `reader_a` reads it | `…spike-keychain` | read, 9 ms |
| 3 | `reader_b` reads it | `…spike-keychain` | **read, 8 ms, no prompt** |
| 4 | `reader_b`, a child of another program | `…spike-keychain` | read, 10 ms, no prompt |
| 5 | `reader_c` reads it | `…spike-other` | a prompt, approved; read after 3,842 ms |
| 6 | `reader_a` deletes it | `…spike-keychain` | deleted, 17 ms |

`reader_a` and `reader_b` had different hashes (`5d2f16d1…`,
`3da75385…`) and one designated requirement: the identifier, Apple's
anchor, the Developer ID's two certificate fields and the team. The
control's requirement differed in the identifier alone, and it was
asked.

The owner saw two prompts and approved both. Steps 1 to 4 each
answered in 16 ms or less, so neither prompt was theirs: both belong
to the signing or to step 5. Which is not known, and it does not
bear on the question.

Not shown: an item `acqd` itself made, read by another program signed
as `acqd` (the same mechanism, and no item of Acquisition's was
touched); a build signed ad hoc, which a development build is and
which the keychain knows by its hash.

**Over ssh** the same programs, signed, could not make the item at
all: "User interaction is not allowed", in 39 ms. So a frontend
started from an ssh session keeps no token on a Mac. Today that is
true of a daemon started from one too; what changes is that such a
frontend can no longer join a daemon a person started at the screen.
