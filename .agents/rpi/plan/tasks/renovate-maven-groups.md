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

- [ ] Inspect current Dependency Dashboard, Renovate config, fixture POM paths, and current open dependency PRs.
- [ ] Add a narrow non-breaking Maven plugin package rule to `renovate.json` and confirm the existing fixture dependency group remains effective.
- [ ] Validate with the official `renovate-config-validator --strict` and run a non-mutating Renovate dry-run to inspect effective groups.
- [ ] Confirm no runtime/source files, manifests, or lockfiles change; create one focused draft PR with the validator/dry-run evidence.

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
- Only existing label `dependencies` is available for this grouping; avoid adding labels without maintainer approval.
- Engram is unavailable in this session; do not claim a memory mirror.

## Status

Working

## Next Action

Add the Maven plugin group and validate configuration plus effective grouping without repository writes.