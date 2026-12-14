## evaluation: where an ask's time goes, by function, before and after the readings

`roadmap/briefs/layout-5.md`, decision 2: the record this step's
readings are chosen from and read against. "Before" is `7d70305b6`
(row 4k's code: nothing an ask runs has changed since `bf410de79`). One
machine: the owner's MacBook Air (`STEPS.md`'s first paragraph).

### How it was read

As `reports/profile.md` read it: a driver outside the tree loads a world
as `ask-split.rs` loads it and answers one ask again and again, and
`sample` takes the process every millisecond for 12 s, every thread. The
driver is `examples/corpus-bytes.rs`'s nine asks with a loop round
`answer::answer_on` (one worker) or `acquisition_search::answer` (the
crate's choice); it is scratch, kept with the samples, their reports and
the reader that folds a call graph into shares
(`analyze.py`: a function's inclusive share counts a sample once however
deep it recurs) at `~/.cache/acq-investigation/layout-5/profile/`. The
build is the release profile with line tables
(`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`), into a target of its
own. Shares are of the samples on busy threads; inlined functions are
counted in their callers. The world is a copy of `owner-1000000`
(1,000,002 items, its lines 26 thousand distinct values among 3.2
million occurrences, `reports/census.md` times 23), at
`~/.cache/acq-investigation/layout-5/worlds`. The medians below are the
driver's own over each sampled loop (sampling slows a loop little; the
yardstick's figures are row 4k's).

### Before, at `owner-1000000`

| Ask | one worker, median ms | the crate's choice, median ms | row 4k, the crate's |
| --- | ---: | ---: | ---: |
| `total` | 1,798 | 406 | 392 |
| `pattern` | 366 | 234 | 202 |
| `line` | 285 | 73.4 | 67.9 |
| `sorted` | 290 | 77.8 | 69.7 |
| `facts` | 83.9 | 26.0 | 23.0 |

On the crate's choice every ask spends 98 to 99% of its samples in
`answer::evaluated`, on the workers and the caller's share of the runs:
what is below is the evaluation, on one worker and on ten alike, except
where said.

**`total`** (`pseudo.total_ele_res>=80`: one total of 19 rows, each a
quoted template and `arg1`). On one worker `pseudo::total_of` is 98%:
for each item, for each row, `eval::sum` (93%) reads every line of the
item through the row's group (`Read::item` 86%, `Read::of` 78%). Under
it `group::Asked::parts` is 73%: `group::truth` 39%, the template's
regex (`TextTest::holds`) 18.5%, finding the template's text in its
table (`Tables::str`) 15%, `Mod::reached` 20% (a mod over rows),
allocation about 8%. **A value's**: `Asked::parts` and `Read::of` are a
function of the row's group, its slot and the line, and the line is a
value: 26 thousand distinct lines asked 61 million times (19 rows over
3.2 million occurrences). **The item's**: the loop over rows and lines,
the row's category (`Row::counts_on`) and what the item left unread
(`ItemRef::unread`, 4%).

**`pattern`** (`text~"explo(de|sion)s?"`: one phrase over every
displayed string). On one worker `eval::outcome` is 98%: the walk of
`BodyRef::displayed` and the regex on each row of each string
(`TextTest::holds` 41%, of it `memchr` 31% and the DFA 30%), the splits
of a string into rows and their iterators about 35%, the strings' texts
from their tables 6%. **A value's**: whether the pattern holds on some
row of a string is a function of the string, and every string a phrase
reads is a value of the corpus (a name, a type line, a base, a
property's text, an item level's or a requirement's row, a line's
text). **The item's**: which strings it shows, and its unread
(`eval::unread_for`, 2%). On ten workers the regex's cache pool is a
fifth of the samples (`pthread_mutex_unlock` 10%, `trylock` 3%, the
pool 7%): every call takes a cache from a pool shared by the threads.
That is why the ask gains only 1.6 times from ten workers.

**`line`** (`"# to maximum Life">=90`: one group, a quoted template and
`arg1`). On one worker `group::Asked::of` is 69%: `group::truth` 45%,
the template's text from its table 23%, its regex 16%, the slot read
(`Numbers::slot`, which makes the template's slot table, a `Vec`, at
each call) 10%, `Mod::reached` 14%. It is asked three times a line: for
a witness (`satisfying`), for what is open (`open_on_a_line`, 25%), and
by the selector for what the item has; the together count reads the
selector's sum again (`eval::together`, 6%). **A value's**: all of
`Asked::of`, `Asked::parts` and `Read::of`. **The item's**: the walk of
its lines and its unread.

**`sorted`** (`line`'s query, then by the line's `arg1`). The same as
`line`: `Asked::of` 67%, `open_on_a_line` 24%, `together` 6%. The order
over its 10,332 matches is under 2%.

**`facts`** (`rarity=rare ilvl>=84`). No value is read again: what
takes the time is the item's. `eval::unread_for` is 28% (a `Vec` of
the item's unread reasons, made for each term of each item: allocation
15%), `ItemRef::unread` 18%, `eval::texts` 11% (a `Vec` of the item's
values of the field), `Table::lying_in` 6% (the item's place). It is
under 100 ms on one worker and on ten already, and this step leaves it.

### The readings chosen, largest first

Each is a function of one value and of the ask's own query, found once
in an ask by the worker that asks for it, and read by the value's
number after (the brief's decisions 1, 3 and 5):

1. **What a line adds to a total**: for one total of the query and one
   line, what each of its rows reads of the line (the numbers its slot
   adds, whether one is open, whether the row's selector picks it).
   `total`, 78% and more of its time.
2. **Whether a pattern holds on a displayed string**: for one text
   test and one string. `pattern`, three quarters of its time.
3. **What a line's group makes of a line**: its truth, its selector's,
   and the numbers its slot reads. `line` and `sorted`, about 70% of
   theirs.
