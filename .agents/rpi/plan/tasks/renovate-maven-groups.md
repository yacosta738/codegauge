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
- Full GitHub-platform dry-run with only the exact candidate Maven plugin rule supplied via `RENOVATE_CONFIG_FILE` proposed `renovate/maven-plugins-non-breaking`; it retained `renovate/junit-framework-monorepo` for fixture dependencies. The dry-run performed no writes. The earlier unconfigured run against current `main` showed old per-plugin branches because the candidate configuration was not yet on the default branch.
- Draft PR [#110](https://github.com/yacosta738/codegauge/pull/110), branch `chore/renovate-maven-groups`, latest commit `02df70e`, is assigned to `yacosta738` with label `dependencies`. Hosted run `46269861026` passed Rust/contract quality and npm wrapper jobs on Ubuntu and macOS. No merge occurred; issue #5 remains open for its other dashboard items.
- Only existing label `dependencies` is available for this grouping; avoid adding labels without maintainer approval.
- Engram is unavailable in this session; do not claim a memory mirror.

## Status

Working

## Next Action

Continue with RPI-006: reconcile remaining grouped dependency updates in the live dashboard while PR #110 awaits review. Do not merge without explicit authorization.