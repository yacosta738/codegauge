# Renovate Maven Grouping

## Route

Direct configuration change tracked through RPI. This is a bounded automation policy update; it does not change application behavior or enable automerge.

## Objective

Reduce Renovate PR volume by grouping compatible Maven plugin updates while retaining the existing monorepo grouping for JaCoCo fixture dependencies and keeping breaking updates independently reviewable.

## Scope and Decisions

- Group Maven build plugins (`depType: build`) for minor/patch updates only when `matchIsBreaking` is false.
- Preserve the existing `junit-framework-monorepo` grouping for dependencies in the JaCoCo fixture POM; do not override it with a broader Maven dependency group.
- Use the existing `dependencies` label; do not create a new Maven label.
- Preserve existing rules for OXC lockstep, general Cargo dependencies, quick-xml breaking updates, Actions, Docker/Rust builder, npm tooling, Node, internal CodeGauge packages, schedule, concurrency limits, reviewer/assignee, and security alerts.
- Keep automerge disabled.

## Tasks

- [x] Inspect current Dependency Dashboard, Renovate config, fixture POM paths, and current open dependency PRs.
- [x] Add a narrow Maven build-plugin rule to `renovate.json`; retain the existing fixture dependency group.
- [x] Validate with the official `renovate-config-validator --strict` and run a non-mutating Renovate dry-run to inspect effective groups.
- [x] Confirm no runtime/source files, manifests, or lockfiles changed; no new labels or automerge rules were added.
- [x] Create one focused draft PR with validator and dry-run evidence.

## Acceptance Criteria

- The validator accepts `renovate.json` with no migration or schema warnings.
- Maven plugin updates of compatible minor/patch versions form one named group.
- Compatible fixture dependencies remain grouped under `junit-framework-monorepo`.
- Major or Renovate-classified breaking updates remain independently reviewable.
- Existing OXC, Actions, Docker, Rust toolchain, npm, security, release-managed package, and schedule rules remain unchanged.
- No automerge rule is enabled, and no new labels are introduced.
- The dry-run creates no branches, PRs, or repository changes.

## Evidence and Risks

- Existing `renovate.json` has no Maven grouping rules. The sole Maven POM is `fixtures/jacoco/producer/pom.xml`.
- The Dependency Dashboard issue #5 lists individual Maven plugin updates. Existing dry-run evidence shows the JUnit fixture dependencies are already grouped as `junit-framework-monorepo`.
- Official Renovate docs define Maven `depType: build` for plugins/extensions and scopes including `test`, and document `matchIsBreaking: false` for excluding breaking updates, including pre-1.0 Cargo minor bumps.
- `renovate-config-validator --strict` passed with official Renovate `45.4.0`.
- Full GitHub-platform dry-run with the exact candidate Maven plugin rule supplied via `RENOVATE_CONFIG_FILE` produced 13 effective groups: Maven plugins, Cargo non-breaking, Node 24, JUnit monorepo, Docker, GitHub Actions, Rust, OXC, quick-xml, Node 26, JUnit major, Ubuntu 26, and lock-file maintenance. The fixture dependencies remained under `junit-framework-monorepo`; no repository writes occurred. The earlier unconfigured run on current `main` reflected its old config, before the candidate rule existed there.
- Draft PR [#110](https://github.com/yacosta738/codegauge/pull/110), branch `chore/renovate-maven-groups`, is assigned to `yacosta738` with label `dependencies`. Hosted run `46270074352` passed Rust/contract quality and npm wrapper jobs on Ubuntu and macOS; inspect the PR for current-head status. No merge occurred; issue #5 remains open for its other dashboard items.
- Only existing label `dependencies` is available for this grouping; avoid adding labels without maintainer approval.
- Engram is unavailable in this session; do not claim a memory mirror.

## Status

Working

## Next Action

Continue with RPI-006: review the 19 live dashboard items, prioritizing the OXC `0.160.0`/Rust `1.98.0` compatibility and current toolchain declarations. Keep PR #110 draft and do not merge without explicit authorization.