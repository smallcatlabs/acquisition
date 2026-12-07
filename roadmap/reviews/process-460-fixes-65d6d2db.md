`65d6d2db` partly meets the fix-round done-when. The breaker now tests the intended boundary and the unsupported comment is gone, but the pruning instructions still leave two findings open.

- **P2 · `tools/docs-check-breakers.sh:109` · shape 8.** The fixture pads from the working copy, so a 6,001-byte road makes the 6,000-byte case run `head -c -1 /dev/zero`. GNU `head` reads indefinitely from that device and can fill the filesystem before the harness restores the road. An over-cap intermediate commit is an explicit part of this workflow. Construct each fixture at its target size with a bounded write independent of the starting size.
- **P2 · `.claude/skills/session-close/SKILL.md:77` · shape 3.** The new protection for open “Next” items is in the writer’s instructions, but the handoff still gives the fresh pruner only the path, cap, and C214 text. C214 permits removing a whole item that has another home. If the road is still 6,100 bytes and an open 200-byte item has an issue, the handoff leaves the pruner to resolve that permission against the road’s ordering rule. Put the protection and owner-escalation rule in C214 or explicitly pass them to the pruner.
- **P3 · `.claude/skills/session-close/SKILL.md:19` · shape 3.** Section 3 gives the two-commit case a clear sequence, but section 1 still assigns skipped checks to the close commit. On a 6,001-byte close with a skipped check, that commit already exists when the result becomes available. Scope section 1’s gate and reporting instructions to the final commit of the step.

**Not verified:** Gate and breaker execution or their timing before push, because the review was read-only. The changed inputs are repository files and agent instructions. No client request, persisted store data, or upstream GGG response path changed.

**Nitpicks:** Only the P3 wording conflict. The numbered sequence gives a reader enough information to infer the intended order.

**Brief, plan, and prompt:** The named prior review made the fix-round criteria clear.
