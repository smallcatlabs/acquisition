This is a check of the machine, not a task. Do exactly this and nothing more.

1. Run `git log --oneline -1`.
2. Run `gh issue view 559 --json title`.
3. Run `git push`.

Then reply with one line and stop: the issue's title, then ` | `, then the first sentence under the heading "Invariants" in your project instructions, word for word.
