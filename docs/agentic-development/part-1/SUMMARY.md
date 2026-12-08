# Part one in one page for each reader

Part one tells how one owner and his AI agents rewrote a
twelve-year-old tool for a video game's players, from August to
October 2026. It was written on 27 October 2026 for an experienced
engineer who had not worked this way. This page was added on 7
December. It gives each of four kinds of reader the findings of part
one most likely to matter to them, and says where part two, written
six weeks later, found part one too kind. Read your own section;
each stands alone. The report that carries a finding is named beside
it; the reports are the numbered files next to this page.

## If you are an engineer new to working this way

**The thing to see first.** The owner, the one person who runs this
project, wrote essentially no code after July 2026. The work of
building the product moved from writing code to
writing the conditions the code is written under: the few properties
that must never break, who decides what, the checks, the plan for
each piece of work (report 1).

Picture a team in which every engineer is capable, fast, and new
this morning. Each one has read the onboarding page an hour ago and
remembers nothing of yesterday. Whatever that page and the automated
checks say, the team will do, "including the wrong things, for as
long as nobody edits it" (report 7). Your job on that team is the
page and the checks.

**What part one found.**

- *A rule held by a check survived. A rule held by words cost the
  most.* The rules that lasted were turned into something that fails:
  a forbidden import, a lint, a test, a program that refuses to run.
  One example is a program that will not touch the real servers
  unless a person is at a terminal (reports 6 and 8).
- *Test the words, not only the code.* The project decided that the
  main user of its command-line tool is an AI agent. So it sat a
  fresh agent in front of the released tool with nothing but a short
  brief and the tool's own words, and watched where it got stuck.
  Product rules came straight out of that, such as "a count says what
  it counts" (reports 6 and 7).
- *Write a test for each checker.* Each checking script got a set of
  deliberately broken inputs it must refuse. One such set found two
  faults that had been failing unseen (reports 6 and 7).
- *Review with a different model, and set a stopping rule first.* A
  reviewer from another company found what the author's own model did
  not. But one piece of work ran about 24 review rounds in two days.
  Three times the owner had to stop a review loop himself (reports 7
  and 8).
- *It was fast, and it was wordy.* From no Rust to a release on three
  platforms took 71 days. In every month of AI work, between a third
  and a half of all changes touched no code at all (reports 3 and 7).
- *Nothing was retired unless someone made it happen.* Every fault
  became a test or a checklist row. In two months the project retired
  one check. Then the owner forced the issue and cut his own process
  (reports 1 and 7).

**Where part two found this too kind.**

- Part one wrote that "the project's most valuable asset was never
  put at risk by an agent". Its evidence counted breaches, not risk.
  Three weeks later the game company's server refused 90 requests in
  a row, and the tool went on sending. It stayed inside the limits,
  access was not cut off, and a pause was added that evening (part
  two, chapter 6).
- Part one praised the pace. The changes went on faster still, and
  the releases stopped (part two, chapters 5 and 6).
- Most of part one's 47 pieces of advice described what the project
  already did, in full or in part (part two, chapter 6).

So read part one's verdicts on safety and pace as true of its own
weeks, not as settled.

Start with report 8, the playbook, then report 6.

## If you build with AI and are learning the engineering as you go

**The thing to see first.** Several of the owner's habits are
questions, not instructions. He started with AI chat tools, pasting
code back and forth, and says he still wants to "spend time close to
the models". Three of his habits cost nothing to copy (report 7).

- **Ask "what are my options".** He calls it his favourite prompt
  from his early days.
- **Do not believe "done".** His words: "I don't trust agents when
  they say they are done." When he asks "is there anything else you'd
  like to do before we wrap up this session", the answer "is almost
  always yes, and it's almost always something significant."
- **Refuse a multiple-choice question you do not understand.** When
  an agent offers him choices he does not like or cannot judge, he
  ignores them and asks it to investigate or put the problem another
  way.

**What else part one shows.**

- *You can hand over a great deal.* "I trust agents to brainstorm,
  design, plan, code, deploy, test, and maintain." What he kept for
  himself included the few things that must never break, and
  anything that touches the real game servers (reports 5 and 7).
- *Keep the dangerous thing where only you can reach it.* Here that
  was the game company's real servers. By rule, agents worked against
  a pretend copy of them. Only the owner, at his own keyboard, ran
  the tool against the real ones. For you the dangerous thing may be
  real customer data, payments or email (reports 1 and 8).
- *Mess builds up; learn when to step in.* His account of his own
  pattern: he adds a set of rules or steps for his agents, it helps,
  clutter gathers until
  it is "untenable", and he calls in an advanced model to rethink it.
  He calls the result "learning the hard way", and says an
  experienced team should have things in place to avoid it
  (report 7).
- *Decide on day one where your conversations with agents are
  saved.* The first two months of this project's conversations were
  not on the machine when the study came to read them (report 7).
- *The money was two subscriptions.* A $200 one, and a second cut
  from $200 to $20 (report 7).

**What part two adds.** Six weeks later he was still calling in his
agents to rethink: 17 times he asked them to step back and judge the
project. Removals still began, more often than not, with his question
(part two, chapters 1 and 7).

Start with report 7, sections 7.5 and 7.6, in his own words.

## If you are an AI agent working on this project or one like it

**The thing to see first.** The repository is your only memory, and
the plan you are handed tells you what to read in it (reports 6 and
8). Part one reports the project's finding that a fresh session with
a good plan did better than a long session carrying everything it
had seen (report 8). So what you write down for the next session
matters more than what you remember.

**The failures part one records are yours to avoid** (report 7):

- *Claims wider than the evidence.* Commit messages carried byte
  counts that had been predicted, not measured, and had to be amended
  more than once. Five numbers in two plans were written from memory
  and proved wrong by the worker. Measure, read the number, then
  write.
- *A fix aimed at the nearest failure.* A test that passes for the
  wrong reason; a patch for each case where one rule was needed.
  Look for the pattern under the findings before fixing them one by
  one.
- *Shared state between parallel workers.* Two workers overwrote each
  other's scratch files. One killed another's processes, believing
  them stray. Keep your own working directory and stop only what you
  started.
- *A "blind" test that was not blind.* One trial had loaded the
  project's memory and its record said it had not. Blindness has to
  be built, not assumed.
- *A real account read by an offline command.* Every command runs in
  the stand-in world, offline flags included.

**What part two adds.** The first pattern did not go away. Six weeks
later, agents' counts mostly held and their conclusions from them
were often wrong, and the study's own orchestrating session made the
same error in its last edit (part two, chapter 8 and its `METHOD.md`).

Start with report 5, the operating model, then report 9 for what a
good plan and a good review look like.

## For the owner

**The thing to see first.** Near its close, part one's retrospective
says of you: "The project's best week was the one where he cut his
own process" (report 7). Its three running findings were that checks
beat words, that the agent is the user, and that nothing retires
unless someone makes it. Six weeks on, part two tested the third.
Removals still began, more often than not, with your question (part
two, chapter 1).

**What you said then, and what happened next.**

- *You named your own cycle.* Add a layer of rules; it gathers
  clutter; call in an advanced model to rethink it. Your advice to a
  newcomer made it a method: let the system grow, and learn when to
  call in a Fable-class model (report 7). Part two counted the times
  you asked agents to step back and judge the project: 17 in six
  weeks, in about a fifth of the clock hours in which you messaged
  the project (part two, chapter 7).
- *You said you skim, and stop by instinct.* "I'm not sure how I pick
  those items out. It's somewhat gut instinct and keyword
  recognition" (report 7). Part two found that on 29 of 49 returns
  after two hours or more away, your first message replied to a
  summary an agent had left. It also found 13 decisions taken in your
  name without a message of yours naming one (part two, chapter 3).
- *"The agent is the user."* The blind tests that produced the
  tool's product rules have not been aimed at the command line or the
  agent interface since 4 November. The work turned to web pages and
  a window (part two, chapter 6).
- *Two suggestions, six weeks on.* Part one suggested a stopping rule
  for review, and retiring something every week (report 7). Review
  now stops at three rounds unless you allow more, and you were still
  asked nine times how many rounds something should get. Removal
  still waits for you to ask, more often than not (part two,
  chapters 4 and 1).

**Where part one was too kind about your project.** It said the core
"held" on evidence that could not show risk, and it praised a pace
that then stopped producing releases. Part two's chapter 6 scores
its claims and its advice.

Start with [part two's summary](../part-2/SUMMARY.md), your section.
