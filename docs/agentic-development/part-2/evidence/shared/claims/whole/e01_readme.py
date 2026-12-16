import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
R="whole-review-2026-11"
F="audits/whole-review-2026-11/README.md"
E=[
(F,"Twelve Opus scouts each read one perspective under one preamble","measurement","The planning read used twelve Opus scouts, each reading one perspective under one preamble.","unstated",["method"]),
(F,"Two Sonnet","measurement","Two Sonnet runs took censuses and one Fable advisor, shown none of the scouts' reports, proposed design theses.","unstated",["method"]),
(F,"**Every number here is a scout's, unverified unless marked ✔.","diagnosis","The record says every number in it is a scout's and unverified unless marked with a check mark.","session",["method"]),
(F,"About 120k lines of source (24% comments) and 133k of","measurement","About 120k lines of source (24% comments) and 133k lines of tests in ten crates.","session",["product-design"]),
(F,"workspace took the root in October, about 59% touch no file under","measurement","Of 2,550 commits since the workspace took the root in October, about 59% touch no file under crates/.","session",["method","product-design"]),
(F,"two sans-IO state machines","diagnosis","A pure step(state, event) pinned by a table is called the project's best technique and only two machines use it.","session",["product-design"]),
(F,"**1. One question, answered in many places.**","diagnosis","Independent scouts found the same question answered in many places (send admission, stored-row readability, account/realm/league, what a document says, job kind).","session",["product-design"]),
(F,"Defaults applied at dozens of","measurement","Account, realm and league defaults are applied at dozens of sites with three realm types; about a quarter of P1 and P2 findings in every period name one of the three.","session",["product-design"]),
(F,"Seven per-kind state types","measurement","The seven per-kind state types across four crates account for the assessment's largest finding class, 24 findings and 7 of 20 P1s.","session",["product-design"]),
(F,"**2. A convenience becomes a family of states.**","diagnosis","Everything built and then removed (main account, closed-for-good route, query's own order, acq pull) saved a user one decision and cost every reader a case.","session",["forgetting","product-design"]),
(F,"**3. Words outgrow the code.**","diagnosis","Module docs restate behaviour and paste rulings verbatim, about 3,200 lines of 'As built', one growing from 10 KB to 33 KB in two weeks.","session",["forgetting"]),
(F,"An agent following the instructions","measurement","An agent following the instructions literally reads 70 to 160 KB before a first edit, perhaps a fifth of it relevant.","session",["delegation","forgetting"]),
(F,"**4. Guards grow guards, and nothing retires.**","diagnosis","No ruling has been retired among 200; 407 retirement lines in commit messages and one test file ever deleted; the breakers grew 85% and are CI's critical path.","session",["forgetting"]),
(F,"16 of 29 recent briefs sit within 104 bytes of the limit","measurement","16 of 29 recent briefs sit within 104 bytes of the byte limit; every byte cap is written to.","session",["forgetting"]),
(F,"**5. A finding with no route does not land.**","diagnosis","Findings with no issue or trigger label did not land: none of nine sampled 'provably equivalent' refactors was taken, six daemon findings stand unfiled, two performance findings stand with no issue.","session",["forgetting","delegation"]),
(F,"**6. What is capped is measured; what matters is not.**","diagnosis","Briefs, the road and the MCP first turn have byte bounds; nothing measures latency, store size, agent calls for a refresh (flat at 18 to 21) or which frontend tests are load-bearing.","session",["method","delivery"]),
(F,"The last CLI or MCP seat was","measurement","The last CLI or MCP seat was 2026-11-04, 116 commits before this read.","session",["delivery","review"]),
(F,"**7. The size goes where the direction is unsettled.**","diagnosis","acq web is 12k lines and grew by more in four days than the #293 cuts removed, while C191 rules it is never reshaped into a high-performance desktop app.","session",["human-face","product-design"],"C191"),
(F,"`rekey_policy` onto a policy that is already","measurement","rekey_policy onto an already-active policy loses an entry in the send gate, guarded by debug_assert! alone; whether GGG can present the input is not known.","session",["product-design"],"#206, #66"),
(F,"The advisor would not review the limiter, gate and choke point","dissent","The advisor would not review the limiter, gate and choke point while two scouts name admission as the best target; the record calls each a thesis to try, not a settled answer.","session",["review","unbuilt"]),
(F,"A cold review reads a diff against a brief and can only add","diagnosis","A cold review reads a diff against a brief and can only add a fault, a rule or a pin; both removals that worked came from tables, not reviews.","session",["review","forgetting"]),
(F,"1. What goes, counted by a named command","recommendation","A finding must carry six things before reaching the owner: what goes counted by a command, the smallest changed input, invariants touched, costs, a dissent, and a route.","session",["review","method"]),
(F,"**0. Ground truth.** Measure what the scouts could not","recommendation","Phase 0 of the review: measure the read path's split, the MCP's real first-turn bytes, per-test times and mutant kills, and re-run the headline counts.","session",["method"]),
(F,"If the review can only do five: D1, D2, D7, D3, D4.","recommendation","If the review can only do five tracks it should do D1, D2, D7, D3, D4.","session",["method"]),
(F,"Transport, `Secret` and the keyring; the protocol's wire fixtures","recommendation","Where not to look: transport, Secret and keyring, wire fixtures, search core, ingest, gate speed, the road file, release and licensing, the language choice, history in comments.","session",["method"]),
(F,"These cannot be settled by a session and should reach him","decision","Questions only the owner can settle: what acq web is for, whether the queue persists, the dependency edge for shared vocabulary, facts named by uuid, what in the registry is law, whether a copy of his store may be measured.","session",["delegation"],"C6, C45, C1"),
(F,"Defects, not review subjects, each standing with no issue","open","Found in passing with no issue: a Windows-gate browser test failing after #312 closed, limiter PolicyMismatch skipping assume_counted, cargo-deny only in CI, rust-toolchain.toml naming no target.","session",["delivery"],"#312"),
]
