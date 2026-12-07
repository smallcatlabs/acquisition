`41831a68` partly meets the fix-round done-when. The pruner now receives the open “Next” rule, and skipped checks belong to the commit the gate judges. The cap breaker still depends on the road’s contents.

- **P2 · `tools/docs-check-breakers.sh:110` · shapes 2 and 8.** The fixture writes the requested byte count, but cutting the existing road at that offset can produce invalid UTF-8. If 5,999 ASCII bytes precede an em dash, the 6,000-byte fixture ends with the first byte of the dash. The cap check passes, but the citation scan then fails decoding the file, so the at-cap case reports a false failure. Write exactly the requested number of ASCII bytes from fixed input. The harness already saves and restores the original road.
- **P3 · `.claude/skills/session-close/SKILL.md:19` · shape 1.** The commit message says the skill became eight lines shorter. Across this hunk and the pruning instructions, the diff adds five lines and removes ten, a net reduction of five. Correct the count in the close record or omit it.

**Not verified:** Gate and breaker execution or their timing before push, because this was a read-only review. The affected input is repository text. No client request, persisted store data or upstream GGG response path changed.

**Nitpicks:** Only the P3 line count. It has no effect on the close procedure.

**Brief, plan and prompt:** The named prior review made the fix-round criteria clear.
