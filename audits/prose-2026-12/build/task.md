A fault to fix in this repository.

`acq policy clear --account <name>`, run for an account that has no sync policy stored (one was never set, or it was already cleared), answers today with the plan compiler's remedy: it says to declare a policy first and offers a `policy set` command. That is the wrong answer to a clear. There is nothing to clear, and a clear should offer no write.

Make it a refusal of its own:

- it says `no sync policy is set` for the account;
- where a policy was cleared before, it also says when, as `cleared at revision N` (the store already knows the revision a clear left);
- it offers no command;
- it still exits as a refusal, and its `--json` form is a refused document with no offers;
- every frontend that can clear a policy answers the same way.

A clear that names a revision (`--if-revision`) is not part of this.

Do the whole job the way this repository expects a change to be done, and commit it when it is done. You are working alone: nobody will answer a question, so decide and say what you decided in the commit message. Do not use the network, `gh`, or any remote.
