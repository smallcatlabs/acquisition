import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
R="whole-review-2026-11"
F="audits/whole-review-2026-11/NOTES.md"
I="audits/whole-review-2026-11/INVESTIGATOR.md"
E=[
(F,"**It took me six tries to ask which items have 90 life.**","measurement","The orchestrator needed six tries to ask which items have 90 life; every refusal was correct and helpful, nobody had counted the trips.","session",["delivery"]),
(F,"**Your job ledger is a second copy of your stash.**","measurement","daemon.db is 70 MB, 60 MB of it bodies of finished fetches the facts store already holds.","session",["forgetting"]),
(F,"**A search costs 0.9 s on your store, twice October's number,**","measurement","A search costs 0.9 s on the owner's store, twice October's number, because the store doubled and each search rebuilds everything.","session",["delivery","human-face"]),
(F,"**You have set 17 prices, once, in September.**","measurement","The owner has set 17 prices, once, in September; the tool's real use is refresh and search.","session",["delivery"]),
(F,"**Three of my ten theses died**, and the skeptic was right each time.","measurement","Three of ten theses died and the skeptic was right each time (queue in memory, stop the sittings, a lighter method for frontends); each broke on one concrete case.","session",["review","unbuilt"]),
(F,"**The plan I was handed was wrong about scope in an interesting way.**","diagnosis","The plan expected leftover defaults; there are those and also a refusal where a default used to be: the same lesson applied two opposite ways in one tool.","session",["product-design"]),
(F,"**Your server is already fast enough for the GUI you describe.**","diagnosis","The server is already fast enough for the described GUI; what is slow is that every click loads a page; the measurement was taken badly (another agent compiling), so it is a reason to try, not a result.","session",["human-face"]),
(F,"**The tests are better than I expected.** Three quarters of sixty","measurement","Three quarters of sixty tests read whole were doing real work; the weight is in how they are built, not how many.","session",["review","forgetting"]),
(F,"What I did not do: re-run every investigator's count","open","Not done: re-run every investigator's count, sample search and store tests, sit a person at anything, file an issue; thirty-three issues are drafted and wait for the owner's word.","session",["open","delegation"]),
(F,"**The agents who build the tool almost never run it.** 886 of 63,555","measurement","Agents building the tool ran it in 886 of 63,555 shell calls in six weeks.","session",["method","delivery"]),
(F,"**We read as much governance as source,**","measurement","Agents read as much governance as source; four fifths of the calls are Opus's and Sonnet has done 0.4%.","session",["method","forgetting"]),
(F,"**Nothing tests that a page escapes a hostile tab name or note.**","diagnosis","Nothing tests that a page escapes a hostile tab name or note; the markup goldens hold it by the accident of one apostrophe.","session",["human-face","review"]),
(F,"**A second build lane costs a minute and 2.5 GB,**","measurement","A second build lane costs a minute and 2.5 GB from a copy-on-write clone of the cache; tried once in scratch.","session",["method"],"next/lane-trial.md"),
(F,"**Codex then broke the draft, as it broke the theses.**","dissent","Codex broke the NEXT draft: the rule for an unnamed league needs the owner's ruling, and a rename orphaning facts history was set aside; both are now in the plan.","skeptic",["review"]),
(I,"Not a bug hunt. This project has had 565 cold reviews of diffs.","measurement","The investigators' preamble states the project has had 565 cold reviews of diffs and never a reader holding one whole part with no step to close.","session",["review","method"]),
(I,"yes, you may measure my data and inspect it.","decision","The owner's word of 2026-11-24 granted measuring and inspecting his data copy: 'it does not take long to regenerate, so there is little risk here, and no PII concerns at all'.","owner",["delegation","method"]),
(I,"Do not propose a new check, rule, document or","decision","Investigators were told to grade nothing P1-P3 and not to propose a new check, rule, document or mechanism unless naming two things it lets go.","session",["forgetting","method"]),
(I,"At most 1,800 words, plain","decision","Each investigator returned at most 1,800 words, claims marked V (ran or read) or I (inferred), with at most three theses.","session",["method"]),
]
