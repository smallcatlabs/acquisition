# Notes on the cold rebuild of decisions/store.md

Kinds: (a) doc comment, (b) test name/body, (c) check script, (d) commit message, (e) issue.

## How membership was decided

1. Counted ids cited under `crates/acquisition-store` (60 distinct).
2. Removed every id defined as a bullet (`^- **C<n>`) in the other area files (`decisions/{ci,daemon,frontends,network,plans,pricing,process,search,trade}.md`, store.md excluded from the loop) or in AGENTS.md's cross-cutting list, retired sections included. I read only the id lists of those files, not their text.
3. Took every id 1..214 defined nowhere else (repo-wide `git grep`, store.md and the three forbidden audit trees excluded): C28 C29 C30 C54–C63 C108 C124 C145 C151 C167 C188 C193 C194 C201 C212.
4. Live or retired: `lib.rs:125` names C29 C54 C56 C57 C60 C145 retired; corpus.rs:62 C188; plan lib.rs:150 C62; commit 29a01313 lists all eight "retired ... held by". That leaves 15 live, which matches "about fifteen".
5. Support that these are store's: `realm.rs:19` (C58/C59 "Rulings: decisions/store.md"), `user.rs:22` (C167 C194 C151), issue #251 (C63 "decisions/store.md"), commits d40a5708 (C28 C108 C124 C193 C58 C59 store entries), 031cad04, 09277352, d8852684, 22337d17.

## Per ruling

- C28: lib.rs:1-10 (a); ccb5c360 (d) for "one read, C164's"; 1a75bde7 (d) for its gloss "persistence is a library" and the pin. Why is a guess.
- C30: lib.rs:74-79, 142-145 (a); 1a75bde7 (d) for the pin; unit/tests/lib.rs:491 (b).
- C55: lib.rs:146-172, 1687 (a); unit/tests/lib.rs:1868 (b) `the_character_key_is_the_id_and_the_name_is_the_address`. Why from lib.rs:151-153.
- C58: protocol/src/realm.rs:1-60 (a); plan lib.rs:140 (a) for the policy shape; unit/tests/lib.rs:1774 (b); d40a5708 (d) for "everywhere", plan envelope, realm column.
- C59: realm.rs:10-35 (a); 1a75bde7 (d) for pins; live-run skill line 66 for "unobserved URL shape is never sent".
- C61: plan lib.rs:137-139, 1096 (a); plan unit/tests/lib.rs:2722-2727 (b); corpus.rs:245 (a). Headline gloss "deleted or expired characters skipped" is from plan lib.rs; the opaque-league clause looks oddly attached and I may have merged two things.
- C63: issue #251 (e) only; store_cmd.rs:425 (a) "never cut". Weakest source base.
- C108: corpus.rs:1-125 (a), unit/tests/corpus.rs C108 test docs (b), c0a8f918 and 957f64b2 (d) for "whole or a location's rows at a time", 9ff6ee1b (d) for the prune rules. Why guessed from C98's role.
- C124: lib.rs:334-345, 1399-1411 (a); unit/tests/lib.rs:2742 (b); 031cad04 (d) original; d8852684 (d) amendment naming the verbs' door; 579bccaa (d) released-format floor; 957f64b2 (d) derived clause; issue #52 (e) for the why.
- C193: issue #212 (e), the owner's five points and "as drafted"; d8852684 (d) quotes the entry nearly whole; verbs/src/backup.rs:35 (a).
- C201: index.rs:12-25 (a); tools/arch-check.sh:90, 1302-1317 (c); 8e3a0b49 (d); issue #351 (e); lib.rs:258-270 (a) for the refusal's words.
- C212: derived.rs:1-42 (a); unit/tests/derived.rs (b); 957f64b2 (d).
- C151: annotations.rs:40-51, 221-247 (a); 09277352 (d) gives the entry's shape nearly whole.
- C167: user.rs:1-24 (a); 5b0e58e3 (d) gives the ruling and its Why nearly whole.
- C194: user.rs:219-223 (a); issue #193 (e); 22337d17 (d).
- Not doing: e4e6b305 (d) store clock; 957f64b2 (d) derived sweep; 579bccaa and 25e1ed31 (d) mention a user.db "Not doing" line without its words, so mine is reconstructed.
- Retired: lib.rs:125 (a), 29a01313 (d), plus each retired comment in unit/tests (b).

## Easy / hard

Easy (a ruling-shaped doc comment or a commit quoting the entry): C151, C167, C193, C201, C212, C124, C58, C30, C55.
Hard: C28's Why; C108's headline and Why (the code says a lot about mechanism, little about which sentence is the rule); C61's exact scope; C63 (no code cites it); the user.db Not-doing wording. There may be more Not-doing lines (retention, #43, was "parked" in 2026-09, possibly once a Not-doing line, now an open issue).

## Contradictions

- ccb5c360 vs the review at seat-issues-d: C28 once said the daemon "never reads the store"; C164's submit read contradicted it, and the entry was amended.
- C35 in AGENTS.md vs annotations.rs: C35 once said annotations were the only irreplaceable state; C201 (8e3a0b49) changed that, and the module doc now cites both.
- index.rs:8-10 and annotations.rs:178 say annotation files sit "beside the username-named fact files", but since next-b6 a renamed account's facts file is named by its entry, not always its username (a stale phrase, not a ruling conflict).
- Issue #212 says the frontends' facts door is still `Store::open` (writing); C193 is Unbuilt, so the tree does not yet hold C193/C124 for frontends.

## Hard-rule compliance

No read of decisions/store.md, no bothy.py, no patch of store.md, and none of the forbidden audit trees. My first repo-wide `git grep` for the uncited ids printed one-line hits from `audits/reading-2026-11/seat/REPORT.md` and `audits/semantic-model-2026-11/...` and `audits/rehome-2026-10/parks/README.md`, which quote store ruling fragments (e.g. a seat's line starting "C201 — An observing frontend ..." and "C63's in-ruling park ... decisions/store.md:23"). I used none of that text and opened none of those files. I read two short windows of `roadmap/briefs/90-unknown-kind.md` (its C28/C30 paraphrase, about 4 lines) and `roadmap/briefs/hindsight-1.md` §5; briefs paraphrase rulings, so those count as a minor exposure.
