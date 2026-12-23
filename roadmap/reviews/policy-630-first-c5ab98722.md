`7b2dae710^..c5ab98722` — The brief’s done-when is not fully met.

## Findings

- **P2 — `crates/acquisition-plan/src/pricing.rs:427–433` — Shape 2.** Pricing forces `Found::Nothing` for a character without a league before considering a matching policy place. Given an upstream character listing with `id: "s"` and no league in sony, no stored sony leagues, and a persisted policy naming sony Settlers, `acq price show character/s` refuses with sony Settlers listed and no offer. Naming Settlers succeeds. One fitting candidate should settle the read, and several should produce an offer each. The golden exercises this guard only without a policy. The final commit acknowledges the exception, but neither the brief nor C61 grants it. Rare upstream state combined with an unfetched policy league.
- **P2 — `README.md:315–317` — Shape 1.** The advice that naming a league reads a league outside the policy omits the realm needed when the policy points elsewhere. With persisted xbox Standard facts and a pc Settlers policy, `acq tabs --league Standard` reads pc Standard, potentially returning an empty answer. Tell readers to name both realm and league to select a place outside the policy unambiguously. An ordinary multi-realm account can meet this.
- **P3 — `crates/acquisition-cli/src/cli.rs:327–330`, `crates/acquisition-mcp/src/params.rs:346–347` — Shapes 1, 3.** Both descriptions extend the facts fallback to a stored-policy plan. With one stored league and no policy, bare `acq refresh --plan` and `refresh_plan {}` return the missing-policy refusal. Restrict the fallback wording to explicit selections and retain the stored-policy prerequisite in both references. Ordinary first-time setup.
- **P3 — `crates/acquisition-desktop/tests/launch.rs:194–197` — Shapes 2, 10.** The replacement test drops the independent assertion that the no-policy launch URL actually contains `poe2`. A regression that ignores both the inferred and explicit realm and opens pc in both launches satisfies the new equality. Retain an assertion of the expected realm alongside the comparison. Test-only weakness in a retirement named by `7b2dae710`.

## Cases the brief accepts

- A realm named alone outside the policy is refused even when the facts hold a league there.
- A newly selected policy league can yield an empty read before its first fetch.
- A PoE2-only policy leaves stash requests to eligible stored facts.
- A league absent from a multi-realm policy can produce plan offers that subsequently meet the compile’s coverage refusal.
- Targets held apart do not narrow a refresh selection. The resulting plan identifies what it cannot fetch.
- Search, raw submissions, the desktop chooser and saved plans retain their separate rules.

## What I did not check

Execution, mock-world observations, replay results and the gate are **not verified**, as required by the read-only review.

## Nitpicks

The desktop assertion is a test-only nitpick. The leagueless-character case is rare, but it breaks the stated resolution and offer rules.

## Brief and review process

The brief should say explicitly whether a policy-only league counts as a readable place for a character whose upstream listing omitted its league. The final commit accepts an exception that the brief’s table does not express.
