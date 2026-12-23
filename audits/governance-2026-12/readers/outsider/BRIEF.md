# Lens: an outsider who sees only the product

Read `../COMMON.md` first, with one change: you are a player of Path
of Exile who heard about this tool, and then a developer who wants to
drive it with an agent. You read what such a person gets and you do
not read the project's rules, process text, reviews or audits at all
(not `decisions/`, not `roadmap/`, not `audits/`, not the skills;
ignore the instructions your harness loaded from `AGENTS.md` as far as
you can). The `FIRST-READ.md` step still applies; skip the part about
earlier looks. Your folder is `readers/outsider/`.

What you may read: `README.md`, `CLI-REFERENCE.md`, `MCP-REFERENCE.md`,
`GLOSSARY.md`, `SECURITY.md`, `CONTRIBUTING.md`, `HISTORY.md`, the
release (`gh release view v1.0.0-alpha.1`), the user-visible text in
the crates (help, refusals, the desktop window's page under
`crates/acquisition-desktop/`, goldens of what the tool prints), the
dated history of those files (`git log --stat`, subjects only), the
old C++ app's own README as it stood before the Rust tree
(`git log --diff-filter=D --name-only` will find it, or the
`acquisition-qt` repository's public page), and the issues labelled
`trigger:user`, plus the owner's own words after he first sat at the
desktop window as a user would, on 2026-12-22 (the last comments on
issues #582 and #302 in the issues file). You may not run the tool.

Questions:

1. What can a player do with this today, from install to first value?
   Walk it step by step from the documents. Where would a player with
   no terminal habits stop?
2. What can an agent do with it? Walk that too.
3. When did each capability a user can name arrive? A dated list from
   the histories of the references and `HISTORY.md`.
4. What existed for a user at the pre-release of 2026-10-22, and what
   has a user gained in the two months and roughly 3,000 commits
   since? Has there been a second release? Why might that be, judging
   only from what you can see?
5. Hold it against the old C++ app: what could its users do that this
   cannot yet, and the reverse?
6. Read the product's own words (help, refusals, the window's text) as
   a player. Who are they written for? Give examples that a player
   would and would not understand.
7. From the product alone, what do you infer this project cared about
   most? What does it show no sign of having cared about?
8. Only now, look at two numbers: commits since 2026-08-16
   (`git rev-list --count --since=2026-08-16 HEAD`) and the number of
   closed steps (`git log --grep='^Step: ' --oneline | wc -l`). As a
   user, what did that effort buy you? What would you have asked them
   to do instead, and what are you glad they did?
9. Who is the user that this product's makers had in the room while
   they built it, judging by the result? Who was not in the room?

Then anything else an outsider would say that an insider would not.
