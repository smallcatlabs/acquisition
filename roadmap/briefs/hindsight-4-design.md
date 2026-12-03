# hindsight-4-design — Sending with no daemon

The design of stage 4 of `roadmap/briefs/hindsight.md`, in its third
form. It is no brief: each step built from it gets one.

**Where it stands.** Two earlier forms were attacked from outside and
the lead stopped the stage (`32f44337`, which holds both forms' last
text and what each attack found). The owner reopened it on 2026-12-03:
the code a separate process costs is worth another look, and what is
defended against is bugs and network hiccups, weighed by how likely
they are, not an adversary who kills at a chosen instant. This form is
the lead's alone, from that conversation, and is not yet attacked.

## What the first two forms got wrong

They shared the limiter's history among processes and had the next
process reason from records about what a dead one did: its
reservation, the age of its hit, its probe, its refresh. A write and a
send cannot be made one act, so every attack found another instant the
records missed. Seventeen findings, most of them that one fault.

The daemon never reasons that way. When one lifetime ends and another
begins it forgets the history and asks GGG, and that contract is
pinned and has been reviewed many times.

## The principle

**A sender's knowledge of GGG is inherited whole from a clean
hand-over, or learned again as a restarted daemon learns it. It is
never rebuilt from records.**

So there is one new thing to get right, the clean hand-over, and it
has no ambiguity in it: nothing is in flight when it happens.

## A lifetime, without a process

A lifetime is a chain of clean hand-overs. It ends, and the next
sender starts a new one, when any of these holds:

- the last holder did not hand over (it died, or was cut, mid-hold);
- the machine has booted since;
- nothing was sent for an hour (the daemon's idle hour, C3);
- the lock's file was last written by a holder that left no
  hand-over (a daemon, of any build, writes its pid there);
- the hand-over is in a form this build does not know.

Starting a lifetime is what a daemon's start is today, by the same
code: an empty history, a probe owed on each route that takes one
(C159, C32), open work judged by `restore_jobs`' rules, the halts of a
lifetime (Cloudflare's 5xx, the ceiling) cleared, a new session at
GGG. Every ruling that says "this lifetime" keeps its meaning, and
probes are as frequent as they are now, one a route a lifetime (N16).

## The pieces

- **The lock**, as it is: `ggg.lock` an OS user (C132), `daemon.lock`
  a mock world (C83). Taken for each send, never across a wait.
- **The hand-over**, new: one file beside the lock. The limiter's
  state as the last holder left it, the halts of the lifetime, GGG's
  anonymous session (N61; C205 amended, on disk), the boot it was
  written in, a time on a clock that counts through a suspend, and
  one word, `held` or `handed over`.
- **What already crosses a restart, unchanged in place and form:**
  the block and the trip (`rails.json`), the fault marker (C134), the
  jobs table, the keyring's item an account (both tokens, C135).

A hold: take the lock; read the hand-over and decide whether the
lifetime goes on; read the block; write `held`; send, by the choke
point, and take the body; fold the answer; record the body and
conclude the row; write the state and `handed over`; release. A hold
that ends any other way leaves `held`, and the next sender starts a
lifetime. Nothing needs syncing to disk for this: a loss of power is
a boot, and a boot is a new lifetime.

**An old daemon and a new sender** share the lock, the marks, the
jobs and the keyring, since none of those changes; the daemon's pid
in the lock's file ends the new sender's lifetime, and a daemon
starts its own as always.

**Tokens.** Read from the keyring under the lock, refreshed there
when near expiry, saved before release. A logout takes the lock. One
record, so no two can disagree; a death between GGG's answer and the
save costs a login, as it does a daemon. No token is in any file, a
headless process refreshes like any other, and no lease limits an
agent's session.

**Work.** The jobs table stays. A process that waits on work sends
it; a resident frontend sends while it lives; `submit` alone sends
nothing (the owner, 2026-12-03).

## The keychain on macOS

Already measured (`RUN-LEDGER.md`, 2026-09-12 and 2026-10-15): an
item trusts a program by its designated requirement, the prompt comes
once an item for each requirement it does not yet trust, and a
release's requirement is its identifier and team, so a rebuilt
`acqd` is not asked again. Each prompt wants the login password; three
accounts held a first start 34 seconds.

Three programs under three identifiers would be three prompts an
account, once. Signed under one identifier they carry one
requirement, and the keychain cannot tell one from a rebuild of
another: no code is consolidated, and an item that trusts `acqd`
today asks nothing at the flip. *Inferred* from the rebuild's result;
confirmed by signing a second reader so, on the owner's Mac.

## What goes and what stays

Goes: the socket and the pipe, the protocol and its client, the lazy
start and its races, the handshake and replacement, the idle exit and
the drain. Stays: the limiter, the rails, the grants, the routes, the
jobs table and the restart's rules, moved into a crate the frontends
link (stage 3).

## The seventeen findings, under this form

- **Gone with the shared history:** the stepped clock, the ledger's
  durability, the reservation and when it is retired, the hit that
  looks old, the probe rules, the probe killed by its answer.
- **Gone with the lease:** a spent token presented again, the
  credential lock's order, a save after a logout.
- **Gone with the unchanged files:** the two backends' holds, the
  fence.
- **As the daemon is today:** a block's verdict lost to a kill; GGG
  still serving a dead sender's request; the 5xx halt ending with the
  lifetime.
- **Still to draw:** two applies racing for one target, and a
  parent's own outcome, both in the jobs table and neither GGG's
  concern.
- **Accepted by the owner:** unattended work.

## Least sure, and what would settle each

1. **A boot's identity and a suspend-proof clock on three
   platforms.** A spike.
2. **One lock held through a body and its ingest** at 113,000 items.
   The same spike.
3. **How often a lifetime would begin in real use**, since each costs
   a probe a route: a killed or interrupted sender starts one, where
   a killed client does not today.
4. **The keychain read from an agent host's process**, and the one
   identifier: the owner's Mac.
5. **Who may start real sending.** Today a person starts a real
   daemon (C88) and an agent only joins it; with no daemon that rule
   needs another form.
