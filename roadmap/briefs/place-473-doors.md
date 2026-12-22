# place-473-doors — Every verb by the one rule

Issue #473, second of two steps, after `place-473`: its close closes
the issue. Builder: Opus.

## Goal

No request that needs one place, or one realm, reads a fixed pc or
Standard, on the CLI, the MCP or the desktop's flag. A player of one
challenge league gets it from a bare `acq tabs`, and the answer says
which place it read.

## Inputs

- `place-473`: the resolver, its refusal and its ways; that brief's
  decisions hold here.
- C235 (the unnamed place), C236 (where a place is held), C38 (a plan
  is binding), C46 (shared semantics in Rust), C51 (the account before
  the daemon), C53 (JSON changes are additive), C58 (pc only at the
  decode boundary), C122 (pinned once, lowest), C143 (shared words name
  no flag).
- Read: `frontend.rs`, `refresh.rs` and `leagues.rs` in the verbs;
  `run.rs` and `plan_cmd.rs` in the CLI; `server.rs` in the MCP.
- CI: `TEMPLATE.md`'s commands and its rule for a red run.

## Decisions

1. **One call on the verbs' `Account`** gives a frontend the place, or
   the realm for a verb that takes no league. What a verb answers from
   is C236's: a read the facts, a refresh compiled from the policy the
   policy, a job sent by hand and a refresh by selection both.
2. **A request on tabs has no candidate in a realm `Family::Stashes`
   refuses**: PoE2 characters never make a bare `tabs`, `stashes` or
   `stash` ambiguous.
3. **A target narrows** by `place-473`'s rule: `stash <id>`,
   `character <name>`, and all that `refresh --tabs --characters`
   names, together.
4. **A reviewed plan file keeps its own place (C38).** `--plan=FILE`
   and `--apply=FILE` and the MCP's `apply_plan` resolve nothing, and
   `--realm` and `--league` beside a file assert as they do today.
5. **The place is resolved before a daemon is reached**, so a refusal
   starts none.
6. **An account with no policy, or one this build cannot read, is
   refused by a refresh compiled from it as today.** Only a policy
   that reads gives a refresh its places; an unreadable one gives a job
   none, and the facts' stand.
7. **The document says the place, as `realm` and, where the verb takes
   one, `league`.** Where an answer does not say it now (a job's by
   hand, an apply's), one flattening wrapper, like `Held`, adds the
   keys (C53), and the terminal's stderr line reads them. `acq result`
   and the MCP's `job_result` stand as they are.
8. **Bare `acq price` repeats as `acq price status`**, which takes the
   two options.
9. **What needs no single place keeps its scope**: a listing over
   every place (the MCP's `characters`), the raw submissions
   (`acq submit`, `submit_job`; C58) and the desktop with no
   `--league`, which opens on its chooser. The desktop's `--league`
   alone resolves as a read.

## Parts, one sitting, a commit each

1. The verbs' call and the CLI, with help, `CLI-REFERENCE.md`, the
   README and its tour.
2. The MCP and `MCP-REFERENCE.md`.
3. The desktop.

## Find first

- The sites: `git grep -n 'Realm::DEFAULT\|DEFAULT_LEAGUE' -- crates | grep /src/ | grep -v /tests/`
- The flags: `git grep -n 'default_value = "pc"\|default_value = acquisition_plan' -- crates`
- The words: `git grep -niE 'standard|pc.*default|default.*pc' -- crates/acquisition-cli/src/cli.rs crates/acquisition-mcp/src/params.rs crates/acquisition-mcp/src/server.rs crates/acquisition-desktop/src/main.rs README.md '*REFERENCE.md'`,
  sorting out examples and the raw submissions' help.
- The adapters: `git grep -nE 'realm_param|realm_of|plan_selection|connect_as' -- crates`
- The tests, those that pass included:
  `git grep -nE '"(tabs|stashes|stash|characters|character|refresh|status|render)"' -- 'crates/*/tests'`

## Done when

- The sites command prints only `acq web`'s; the plan crate's
  re-export, which they need; the constant; and `Realm::from_params`
  (C58). The
  close states the count and each reason.
- The flags command prints nothing.
- `seeded.rs` has a variation whose facts hold one place and whose
  policy names another. Over it, on the CLI and the MCP, a bare `tabs`,
  `price status` and `shop render` answer the facts' place and a bare
  refresh plan the policy's; a bare `stashes` is refused with both.
- Each offer of a refusal that names a place, sent as printed, answers
  there, as the account and with the filters and the budget it carried,
  and one that names none is settled by the rule when it is sent
  (C235); the CLI's cases include bare `acq price`. No verb lists
  places itself: every list in a refusal is written by `Places::told`,
  `Fault::NotCovered`'s included.
- Two leagues of one realm held, a bare `acq characters` runs, its
  document says `realm` and no `league`.
- A plan file applies, unasked, where facts and policy hold several
  places.
- The desktop's `--league` alone opens on a league held only outside
  pc.
- `acq characters` on an account with no facts and no policy is
  refused, offers four realms and starts no daemon.
- No diff under `crates/acquisition-cli/src/web*`, in the protocol
  crate or in the daemon's `src`. The gate is green.

## Not in scope

`acq web`'s pages (#582). The daemon's `Standard` literals.
`POLICY_EXAMPLE`, which names its place. A remembered league ("Not
doing"). Every other way on (#366).

## Rules

`TEMPLATE.md`; `acq` by hand, the mock-session skill.

## Report

`TEMPLATE.md`.
