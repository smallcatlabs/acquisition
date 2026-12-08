# Predictions (written before opening any table, transcript or audit)

Written 2026-12-07 after reading the preamble, the evidence index,
common.md and q5.md only. Not edited afterwards.

## 5a. A great deal is in the tree, held back on purpose (ruling C181)
Expect: as an inventory, true. Perhaps 15-30% of the 150 closed steps
change something a person at the window/pages would notice; 10-20% the
command line; a few percent an agent alone; 10-15% account safety;
the largest single class (40-55%) benefits nobody outside the project
(rules, tests, tools, records). Weighted by commits, the "nobody
outside"[words withheld]"What a player can now do" paragraphs: I expect
most to be true but many to be thin or to describe a test or a rule
rather than a change a player meets; maybe 1 in 4 of a sample
overstates. Confidence: moderate (60%).
"[words withheld]": I expect C181 exists and was cited, but that
the transcripts show no explicit decision not to release; rather the
release simply never came up as the next step. Confidence 55%.
Surprise: if "nobody outside" is under 30% of steps, or if a close
paragraph is routinely false.

## 5b. Nothing delivered, the dated plan slipped
Expect: true as stated (one release, 22 Oct; milestone open and late).
The Release workflow will show few or no runs after 22 Oct. The open
milestone issues will be mostly window/search items that kept being
added, and the release steps were opened late (December). Confidence
85% for the fact; 50% that I can say week by week what stood between
the tree and a release.
Surprise: a release workflow run that failed and was abandoned, or the
owner explicitly saying "[words withheld]" in a transcript.

## 5c. The time went to other users than the one he names
Expect: holds in part. The window took a small share of steps; weighted
by owner hours it will be small too; but the window reused the
pages' rules heavily, so "[words withheld]" will
be partly true. Confidence 55%.
Surprise: if window+pages steps exceed a third of the owner's hours.

## 5d. A person found what no seat reported; sometimes answered with words
Expect: holds. Of the owner's ~14 stops at the 24 Nov sitting, I expect
at most 3-4 had appeared in any blind seat report. Of his stops, I
expect roughly a third to a half were answered with an explanation
(hover text, help sentence) rather than changed behaviour. Confidence
70% on the first, 50% on the second.
Surprise: if most of his stops had been reported by seats; or if
nearly all were answered with a behaviour change.

## 5e. By the yardstick next door, the lighter process delivers more
Expect: holds on count of player-visible changes per owner hour, by a
large factor (3-10x), but with heavy caveats (maturity, PR granularity,
the C++ app's releases being mostly small fixes and league data). I
expect that once restricted to player-visible changes the factor
shrinks but stays above 2. Confidence 60%.
Surprise: if per-hour player-visible changes are comparable.

## 5f. There is no player
Expect: holds. No trace of outside use of the Rust tool; download
counts tiny and ambiguous; all user-labelled issues under the owner's
login; the C++ tracker announcement got no reply from anyone who ran
the Rust tool. I expect the owner himself used the Rust tool for his
own stash at least a few times (sittings, live runs), so "[words withheld]"
means "[words withheld]". Confidence 80%.
Surprise: any comment, issue, or message that shows another person ran
it.

## 5g. The main delivery is unseen safety
Expect: fails as "main". Safety steps will be a minority (10-15%) of
steps, smaller than "nobody outside" and smaller than window/pages.
Confidence 60%.
Surprise: if safety is the largest outward-facing class.

## Overall
Expect the honest summary: a substantial inventory of player-facing
change sits unreleased; the largest share of steps serves the project
itself; no one outside has used it; the release slipped not by a
decision but because every week something else came first.
