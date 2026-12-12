# Where the seven revised chapters disagree with each other

Read at the revised chapters 01 to 07 in the part-two directory. Each entry gives file and line,
what the two places say, and a fix. I changed none of the seven. Entries marked **decide** need the
coordinator's word; the rest are mechanical.

Where I re-checked a figure it was against the repository at the freeze or the transcript index
(message times only), and the entry says so.

## 1. Clocks

### Which clock each chapter uses

| Chapter | Clock | Where it says so |
| --- | --- | --- |
| 01 forgetting | the owner's local time, "UTC-6" | l.314-315, evidence note only |
| 02 rebuilds | UTC | l.83, inside the definition of an owner clock hour; times of day at l.117 and after are UTC |
| 03 delegation | the owner's local time, "UTC-6" | l.82-83; its evidence note keeps two UTC times (l.335) |
| 04 review | not stated | commit dates are local; one message is on its UTC date (l.211) |
| 05 delivery | not stated; mixed | l.184 gives one time as UTC; l.169 is a UTC date; l.172-175 is local |
| 06 the trade | not stated | l.252 gives the run of 18 November in UTC; other dates are commit dates, so local |
| 07 self-studies | not stated | commit dates local; one message on its UTC date (l.110) |

One fact under all of this, re-checked: the commits in the range carry an offset of -0500 until 1
November (660 commits) and -0600 after (1,957). So "UTC-6" in chapters 1 and 3 is right for November
and December and one hour out for 26 to 31 October.

### Conflicts this makes

- **C1. The grant of full authority on the side branch.** `02-rebuilds.md` l.113: "On 3 December the
  owner sent a long prompt". `03-delegation.md` l.233: "Late on 2 December he gave a side branch's
  lead agent full authority". Same messages ([time] and [time] UTC on 3 December, which is [time] on 2
  December for him; re-checked). A reader of both sees two dates.
- **C2. The whole of chapter 2's week.** `02-rebuilds.md` l.7 and l.21 "Between 3 and 7 December";
  l.84-85 "From 3 December [time] to 7 December [time]" (UTC); l.96 and after: the release fixes
  "taken up on 7 December". On his clock the first look began on the evening of 2 December and the
  fixes were taken up just before midnight on 6 December. Chapters 1 and 3 put the governance
  handover "on 6 December" (`01-forgetting.md` l.6, l.61, l.131; `03-delegation.md` l.110 and the
  table at l.93), and chapter 2 would put the same evening on 7 December.
- **C3. Chapter 5 uses both clocks.** `05-delivery.md` l.169: "On 23 October, just before the
  period, an agent asked..." The owner's answer is at [time] UTC on 23 October, which is [time] on 22
  October for him (re-checked). The same chapter says the release was "published on 22 October"
  (l.79) and "from 22 October" (l.8). So the exchange was on the evening of release day, and the
  page reads as the day after. `05-delivery.md` l.172-175: "On 6 November ... That evening" is his
  clock ([time] UTC on 7 November; re-checked).
- **C4. Chapter 4, one message.** `04-review.md` l.211: "on 3 December he typed: 'With multiple
  rounds of review...'". The message is at [time] UTC on 3 December, [time] on 2 December for him
  (re-checked). The chapter's other dates (25 and 27 November, l.87 and l.93) are commit dates on
  his clock.
- **C5. Chapter 7, one message.** `07-self-studies.md` l.110: "He opened one on 10 November with: 'I
  suspect it has accumulated some cruft'". The message is at [time] UTC on 10 November, [time] on 9
  November for him (re-checked). Other chapters date the rebuilding of the rule book that followed
  to 9 November (`04-review.md` l.8, `06-the-trade.md` l.21).
- **C6. Chapter 3 against its own table.** `03-delegation.md` l.98: seven grants "typed in chat from
  late October to 7 December, the last row among them". The table's last row is "6 Dec" (l.93) and
  l.110 says "On 6 December". The message is at [time] UTC on 7 December.
- **C7. When the period starts.** `05-delivery.md` l.5: "From 27 October to 7 December".
  `05-delivery.md` l.136: "from 27 October". `01-forgetting.md` l.146: "part one, 27 Oct".
  `07-self-studies.md` l.167-168: "from 26 October to 7 December". `06-the-trade.md` l.171: first
  week "26 Oct". The first commit after part one is dated 26 October on the owner's clock and 27
  October in UTC (re-checked at `10c40dc2`).

### Recommendation (**decide**)

Use the owner's local time in all seven, and say so once in each chapter's first evidence paragraph
in the same words: "Dates and times are the owner's local time, the clock his commits carry (five
hours behind UTC until 1 November, six after)." Reasons: commit dates, rule dates, the road and his
own memory are all on that clock; five chapters already use it for nearly every date; and a reader
checking a date against `git log` will see local dates.

What that costs:

- `02-rebuilds.md`: the most work. Change the bare dates (l.7, l.21, l.84-85, l.96, l.113) and
  either convert its nine times of day (l.117 "[time] UTC", and [time], [time], [time], [time], [time],
  [time], [time], [time], at l.97 to l.149) or keep them with "UTC" written beside each and one
  sentence saying his clock is six hours behind. The count of 27 clock hours does not change with
  the clock; its window does not need to move.
- `05-delivery.md` l.169: "On 22 October, the evening of the release". l.184 "[time] UTC" may stay as
  labelled.
- `04-review.md` l.211: "on 2 December". `07-self-studies.md` l.110: "on 9 November".
  `03-delegation.md` l.98: "to 6 December". `06-the-trade.md` l.252: keep the UTC label; add "(late
  afternoon for the owner)".
- `01-forgetting.md` l.315 and `03-delegation.md` l.83: "UTC-6" becomes the sentence above.
- C7: say "26 October" for the start on his clock, or keep "27 October" and say it is the first full
  day. One choice for all.

The other choice, UTC everywhere, would change more lines in five chapters and would move "6
December", the date of his "we cannot keep everything forever", to 7 December.

## 2. Shared numbers

- **N1. The owner's clock hours in the period.** `07-self-studies.md` l.16 and l.167: 371, from 26
  October to 7 December. `05-delivery.md` l.136: "about 355 from 27 October". `06-the-trade.md`
  l.171-176: weekly figures that sum to 360, for 26 October to 6 December. Re-counted from the
  restored message index: 371 from 26 October; 357 from 27 October; 360 from 26 October to 6
  December; 14 on 26 October and 11 on 7 December. So chapters 6 and 7 agree and chapter 5 is 2
  short: its 355 is the earlier index (369, which `07-self-studies.md` l.317 names) less 26 October.
  Fix: `05-delivery.md` l.136 "about 357 from 27 October". Its shares (8% and 0.7%) do not change.
  Better still, give all three chapters one sentence: "371 clock hours from 26 October to 7
  December".
- **N2. The name of the unit.** "Owner clock hour" in `02-rebuilds.md` l.83 and `07-self-studies.md`
  l.166. "Owner hour" in `05-delivery.md` l.135 and `06-the-trade.md` l.165. Same definition. Fix:
  one name; "clock hour" is the more honest. `07-self-studies.md` l.166 defines it as an hour
  "holding a message of his in a look's sessions", which fits the 83 and not the 371 it is divided
  by; add "or in any session, for the total".
- **N3. The hours of the looks.** `02-rebuilds.md` l.20-23 and l.85: 27 clock hours in the week, 23
  with a message to one of four looks. `07-self-studies.md` l.17 and l.167: 83 clock hours in 17
  looks over six weeks. No conflict, but neither chapter says that chapter 2's four looks are among
  chapter 7's seventeen (they are three rows of its list: one row there holds two of chapter 2's). A
  reader may add 23 to 83. Fix: one clause in each.
- **N4. The size of the rule book.** `01-forgetting.md` l.241-242: 146,356 bytes before the
  retirements, 126,289 after, 146,599 at the freeze. `06-the-trade.md` l.129-130: "from 91,643 to
  146,052". `06-the-trade.md` l.227-228: the retirement "took the rule book from 142 to 133 KB, 146
  KB by the freeze". Re-counted: chapter 1 counts every file in the rules folder, chapter 6 l.130
  the nine rule files alone (the difference at the freeze is one 547-byte table), and chapter 6
  l.228 compares one week's end with the next (141 to 142 KB on 22 November, 133 KB on 30 November).
  All three are true. Fix: `06-the-trade.md` l.228 "from 146 KB to 126 KB in two days, 146 KB again
  by the freeze", and both chapters say "the rule files" and use chapter 6's 146,052 or chapter 1's
  146,599, not both.
- **N5. The entry file.** `01-forgetting.md` l.237 and `06-the-trade.md` l.129: 15,231 to 22,691
  bytes. `06-the-trade.md` l.282: "grew from 16.3 to 22.7 KB". Not a conflict: 16.3 KB is the file
  on 30 October, after the cap was raised (re-checked: 16,268 bytes). Fix: add "from 29 October" at
  l.282, or use 15.2.
- **N6. Retired rules: 52, 53 and 7.** `01-forgetting.md` l.111-112 and l.193: 52 retired by the
  afternoon of 27 November. `01-forgetting.md` l.52, l.189 and l.246: "the 53 retired".
  `07-self-studies.md` l.214-215: "52 rules stood retired ... by the end of 27 November, from 7".
  `07-self-studies.md` l.330: "53 retired at the freeze". Re-counted: none retired before his
  question of 26 November; 7 at [time] that night, 37 minutes after it; 52 by [time] the next day; 53
  at the freeze. Fix: `07-self-studies.md` l.215 drop "from 7" or write "from none the evening
  before"; `01-forgetting.md` say once that one more was retired later.
- **N7. Live rules.** `01-forgetting.md` l.146-147 (table): 147 on 27 October, 162 at the freeze.
  l.151: "fell from 195 to 157 in the week". l.242: "200, 148 and 162". These are week-ends against
  the two days themselves. Not a conflict between chapters, but two "before" figures (195 and 200)
  four lines apart need "at the week's end" on one of them.
- **N8. Decisions taken for the owner: 17 and 13.** `03-delegation.md` l.101-102 quotes an agent's
  November count "of 17 delegated decisions 'he reversed none'". l.119: "Thirteen decisions were
  'Taken under delegation'". Two different lists inside one chapter. Fix: "an agent's own count in
  November, of a longer list".
- **N9. The 39 passages.** Only `05-delivery.md` (l.37, l.193). No other chapter cites it. No
  conflict.
- **N10. Test counts.** Only `01-forgetting.md` (l.27, l.146-147). No conflict.
- **N11. The saving from dropping the background program.** `02-rebuilds.md` l.29-38, l.149-155 and
  `07-self-studies.md` l.27, l.122-126: 22,000 lines with tests, 10,000 program lines, 7,207, 5,600.
  They agree. Chapter 2 alone gives the net 2,500 to 3,900.
- **N12. The search timings.** `02-rebuilds.md` l.169-171, `05-delivery.md` l.120-122,
  `07-self-studies.md` l.135-136: the same figures. The slower step is "storing" in chapter 2 and
  "loading" in chapter 5. Fix: one word.
- **N13. Review rounds on plans.** `06-the-trade.md` l.204: rounds per plan went from 1.75 to 1.81.
  `07-self-studies.md` l.233-235: 82% of 57 plan series reached two rounds against 52% of 197
  builds. Different measures of the same thing; neither names the other. No fix needed.
- **N14. The rule that closes a failing route.** `06-the-trade.md` l.262-265 presents it as the gap
  closed after the run of 18 November. `03-delegation.md` l.184-185 names it as the guard, "built
  that week", whose tests the weekly run found thin, and l.262-264 as the one protection loosened
  (it now retries once an hour). Three faces of one rule in two chapters, none pointing at the
  others. Fix: a clause in each.

## 3. Terms used in two senses, or two terms for one thing

- **T1. "Look".** `02-rebuilds.md` l.11-12: one of four investigations of the background program.
  `07-self-studies.md` l.10 and l.76: any of seventeen self-studies. Fix: chapter 2 says "rebuild
  look", or says its four are among chapter 7's.
- **T2. "Breaker" and "attacker".** "Breaker" in chapters 1, 2, 3, 6 and 7. `04-review.md` l.105 to
  l.269 says "the attacker" for the same role, and its evidence note (l.332) has files named
  "breaker". Fix: "breaker" in chapter 4.
- **T3. "Outside reader", "outside model".** `01-forgetting.md` l.54, `04-review.md` l.273 and
  `07-self-studies.md` l.82: the model of another family that attacked the chapter. `02-rebuilds.md`
  l.132 and l.210: the outside model that attacked a design, and the one that drew a design.
  `07-self-studies.md` l.216-217: "an outside model" that reviewed a look in November. They are one
  vendor's model in every case, and only `04-review.md` l.105 names it ("OpenAI's, run through
  Codex"). **Decide**: name it once in every chapter, or in none.
- **T4. The list of what is next.** "The road" in `05-delivery.md` (l.84, l.90, l.177) and
  `06-the-trade.md` l.282. "The to-do list" in `02-rebuilds.md` l.44 and l.95. "The work list" in
  `01-forgetting.md` l.84 and `07-self-studies.md` l.110. Fix: one name, with "the project calls it
  the road" where first used.
- **T5. "Plan" and "brief".** `04-review.md` and `06-the-trade.md` say "plan" (l.91 of chapter 6:
  "the project calls them briefs"). `07-self-studies.md` l.225-235 says "brief". `02-rebuilds.md`
  l.308 and `03-delegation.md` l.145 use "brief" with no explanation. Fix: "plan" everywhere.
- **T6. "Reading" and "review".** `04-review.md` calls one outside review "a reading" (l.11).
  Chapters 6 and 7 say "review" and "review round". Fix: chapter 4 says once that a reading is one
  review.
- **T7. "Seat", "blind AI test", "blind test".** `06-the-trade.md` l.234: "seats (a fresh agent
  using the tool blind)". `05-delivery.md` l.232 "blind AI tests", l.310 "a blind test", and l.239
  quotes the owner's "my first seat" with no gloss. Fix: chapter 5 glosses "seat" at l.239.
- **T8. "Unit", "step", "piece of work".** `05-delivery.md` l.99-100 defines a unit and says 150 of
  232 are steps. `07-self-studies.md` l.225 defines a step. `06-the-trade.md` l.141 "closed pieces
  of work". Consistent in meaning; no fix needed beyond T5.
- **T9. "Daemon".** Explained in `02-rebuilds.md` l.17. Used bare in `01-forgetting.md` l.157,
  `05-delivery.md` l.93 and `06-the-trade.md` l.246 and l.257. Fix: "background program" in those
  four lines.
- **T10. "Season" and "league".** `05-delivery.md` l.21 "the game's new season"; l.119, l.177,
  l.183, l.185 "the league". One thing. Fix: "season (the game calls it a league)" once.

## 4. Cross-references

No chapter cites another by number or title. The trade reviser cut the one pointer there was (to the
self-studies chapter's "seven times"). Three places would be clearer with one:

- `06-the-trade.md`, the paragraph on plans written up to the size line, and `07-self-studies.md`
  l.210-212, "written right up to the limit ... found seven times": the same finding.
- `02-rebuilds.md` and `07-self-studies.md` on the 22,000 lines (N11) and on the search target
  (N12).
- `03-delegation.md` and `06-the-trade.md` on the route rule (N14).

Chapters 08 and 09 cite the seven by number and title, so the titles must not change after this.

## 5. What needs a decision

1. The clock (section 1). I recommend the owner's local time.
2. The start of the period: 26 or 27 October (C7).
3. One total of owner clock hours for chapters 5, 6 and 7 (N1): I recommend 371 from 26 October, and
   one name for the unit (N2).
4. Whether the outside model's maker is named (T3).
5. One name for the list of next work (T4) and "plan" against "brief" (T5).

Everything else here is a one-line fix a reviser can make without a ruling.
