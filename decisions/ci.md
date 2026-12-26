# Decisions — CI, release and the runners

Part of the decision registry (`AGENTS.md`, "Cross-cutting rulings", whose rules apply unchanged): the rulings that bind where and how the repository's workflows run — `.github/workflows/gate-linux.yml`, `gate-windows.yml`, `breakers.yml`, `weekly.yml`, `release.yml`, `keyring-macos.yml`, `committer.yml` — and the runners they run on. Read this before touching a workflow.

## Runners

- **C155 — A self-hosted runner takes only a push to `main`; a pull request, a fork's above all, never reaches the owner's hardware.** A gate job runs in the project's dedicated runner pool, on an image of its hosted runner's OS, as a user with no admin right, no host mount and no secret, and only while a per-platform repository variable says so; unset, every job is hosted. A scheduled run stays hosted, and every outside contributor's run waits for the owner's approval. *Why:* the repository is public, and a workflow a stranger can edit must never run on the machine that holds the registration. *Pinned:* nothing yet.

## Not doing

What someone would propose and the project declines, each until the trigger it names or for good; the backlog is the repository's GitHub issues.

- The dependency check (cargo-deny) as a stage of the local gate: not until an advisory or a yanked crate that CI reports reaches a release, or holds `main` red for more than a day. CI runs it on every push to `main`, every pull request and each Monday, and the longest such red on record lasted about 17 hours, on 2026-12-08 and 2026-12-09 (#383).
