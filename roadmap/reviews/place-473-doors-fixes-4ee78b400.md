`4ee78b400` — The fix round’s done-when does not fully hold. One target-resolution refusal remains incorrect.

### Findings

- **P2 — `crates/acquisition-plan/src/place.rs:340–349` — Shapes 1, 4.** The resolver treats multiple known targets excluded by the endpoint family as evidence that no place holds them together. Given persisted facts with two pc leagues and characters `m` and `n` both in PoE2 Standard, client input `acq refresh --all --characters m,n` produces a refusal claiming no place holds both, then lists both in PoE2 Standard. Distinguish targets held together in an unsupported realm from genuinely separated targets, explain how to split the request, and pin that distinction. A real account playing both games can encounter this occasionally.
- **P3 — `README.md:316–318` — Shape 1.** The revised command promise still covers refusals that offer no commands. With a pc tab and a PoE2 character in different places and several eligible pc leagues, `acq refresh --tabs Keepers-1 --characters m` reaches `apart`, which deliberately offers nothing. Limit the promise to refusals with eligible choices. This affects readers combining targets across places.

### Cases the brief accepts

- A single excluded character target leaves the sole eligible stash place unchanged, with the character reported as unknown.
- Reviewed plan files retain their own place, with supplied flags serving as assertions.
- The commit explicitly declines the concurrent policy-edit finding and explains the remaining ambiguity window and compilation safeguard.
- Raw submissions, all-place listings and the desktop chooser retain their existing scope.

### What I did not check

Gate results, test execution and runtime behaviour — **not verified**, as required by the read-only review.

### Nitpicks

The README qualification is a nitpick. The contradictory refusal affects actual client requests.

### Brief and prompt

The brief could distinguish ambiguity among eligible places from requests whose targets are held together only in a realm excluded by the requested endpoints.
