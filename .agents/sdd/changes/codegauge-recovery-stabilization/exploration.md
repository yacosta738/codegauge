# Exploration: CodeGauge Recovery Stabilization

## Current State

- Local and live GitHub `main` both resolve to `f7af2bbd809d42efdb638c1ea5689f43b4176da2`. The working tree already contains legacy `openspec/` deletions and an untracked `.agents/` migration plus fixture coverage. These existing paths remain untouched.
- The workspace pins six OXC crates (`oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax`) to `0.147.0` in `Cargo.toml` and `Cargo.lock`. The TypeScript provider uses the parser, AST visitor, and span APIs directly. Issue #95 groups six separate failing Renovate upgrades (#86–#91) into one compatibility incident: CI errors include E0053 and E0308 in the TypeScript provider. The issue notes that `main` itself was not failing and does not select a replacement version set.
- The JaCoCo provider pins `quick-xml` `0.41.0`. PR #76 changes the pin and lockfile to `0.42.0` but does not adapt provider code. Its failed Rust/contract check reports nine compilation errors where the newer XML API returns string names/events while the provider expects byte slices. The existing parser and tests enforce hostile-input constraints, including inert allowlisted DOCTYPE handling, rejection of other DOCTYPEs and general references, malformed XML, unsupported encodings, and parser limits. PR #76 is still unstable and references base SHA `2d747f7`, older than current `main`; refresh its branch before using it as an implementation baseline.
- Toolchain declarations currently agree on `1.97.1`: workspace `rust-version`, `rust-toolchain.toml`, CI, release-build commands and metadata, and the README. Keep MSRV (the minimum supported compiler) distinct from the compiler selected for CI/release, even though they currently match. No toolchain change is indicated by the checked files alone.
- `renovate.json` already groups non-breaking Cargo updates, all OXC releases, compatible GitHub Actions, non-Rust Docker images, Rust toolchain plus Rust builder updates, and non-breaking npm development tooling. The quick-xml breaking-update rule adds labels and disables automerge but defines no group; major updates and hosted-runner updates also remain separate. PR #99 changes only `dependencyDashboard: true` to `{ "enabled": true }`; it is open with passing Rust/contract CI and does not change grouping policy. Because the six OXC updates were opened separately despite the existing OXC rule, verify effective Renovate matching and how existing PRs are handled rather than assuming the rule is ineffective.
- The migrated OXC/JaCoCo specification protects callable discovery, complexity, Istanbul correlation, evidence completeness, deterministic ordering, and CLI result/error contracts. The release-recovery specification requires dry-run-first, authenticated recovery, provenance checks, ordered publication, and fail-closed behavior. Release Please and the build/publish workflows already define six Cargo packages, seven npm packages, eight release archives, checksums, and OCI gates. The supplied remote audit reports no GitHub tags/releases, six absent crates.io package names, seven absent npm packages, and unresolved GHCR status; those channel counts were not re-audited here.
- The README says a future Agent Harness integration should consume the released executable and its result/error contract, not CodeGauge crates, scoring policy, or build runners. The CLI already exposes `analyze`, `profiles`, and `version`, with JSON output and defined exit behavior, but no versioned Agent Harness integration contract, installable-consumer example, or reproducible end-to-end harness smoke test was found in the repository.

## Affected Areas

- `Cargo.toml`, `Cargo.lock`, and `rust-toolchain.toml` — direct dependency pins, lockfile resolution, and compiler/MSRV declarations.
- `crates/codegauge-provider-typescript/src/` and `crates/codegauge-provider-typescript/tests/` — OXC API use and TypeScript behavior regressions.
- `crates/codegauge-provider-jacoco/src/lib.rs`, `crates/codegauge-provider-jacoco/tests/jacoco.rs`, and `fixtures/jacoco/` — `quick-xml` API adaptation and XML security/compatibility coverage.
- `renovate.json` and PR #99 — dashboard schema migration and dependency-grouping behavior.
- `.github/workflows/ci.yml`, `.github/workflows/release-build.yml`, and `.agents/sdd/config.yaml` — toolchain and verification contracts.
- `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` and `.agents/sdd/specs/release-recovery/spec.md` — existing behavior and release constraints.
- `release-please-config.json`, `.release-please-manifest.json`, `.github/workflows/release-please.yml`, `.github/workflows/release-on-tag.yml`, `.github/workflows/release-build.yml`, `.github/workflows/release-publish.yml`, and `README.md` — downstream distribution readiness and documented channel order.
- `crates/codegauge-cli/src/main.rs`, `npm/codegauge/`, and `README.md` — the current executable interface that a future Agent Harness integration should consume.

## Approaches

1. **One recovery umbrella change** — combine OXC and quick-xml upgrades, toolchain declarations, Renovate grouping, release recovery, and Agent Harness integration.
   - Pros: one named recovery thread and one top-level status view.
   - Cons: mixes two independent parser migrations with configuration, registry, release, and consumer-contract work; creates a large review surface and risks pulling unauthorized external writes into technical stabilization.
   - Effort: High.

2. **One broad dependency change** — combine OXC, quick-xml, toolchain, and Renovate changes, then keep release and Agent Harness separate.
   - Pros: coordinates shared lockfile and dependency maintenance.
   - Cons: OXC and quick-xml affect different providers and require different behavior/security tests; the quick-xml failure is not caused by the OXC family. The toolchain currently has no detected drift, and PR #99 is a schema migration rather than a dependency fix.
   - Effort: Medium to High.

3. **Separate vertical SDD changes** — start with the OXC compatibility incident, then handle quick-xml, Renovate policy, release readiness, and Agent Harness integration as distinct work units.
   - Pros: each change has one compatibility boundary, focused tests, independent review, and explicit release authorization gates.
   - Cons: requires several proposals and coordinated follow-up evidence.
   - Effort: Medium for each dependency migration; Low for the isolated Renovate migration; High for release readiness; Medium for the harness contract and smoke test.

## Recommendation

The named recovery mission is a useful roadmap, but **one implementation umbrella is too broad**. Make the first SDD change an OXC-family compatibility slice for issue #95 only: select one compatible version set, update all six pins and the lockfile together, adapt the TypeScript provider only as required, and prove the existing OXC/TypeScript behavior and public result contracts with focused provider and conformance tests. The exact OXC target is unresolved, so proposal work should establish and justify it before implementation. Treat the current `1.97.1` agreement as a verification condition, not an extra version change.

Keep the follow-up boundaries separate:

1. **`quick-xml` compatibility:** handle PR #76 in a JaCoCo-only change, port the XML API usage, preserve hostile-input boundaries, and add or retain focused regression coverage. Refresh the PR against current `main` first.
2. **Renovate migration and grouping:** treat #99 as a small configuration-schema migration, then validate the effective group map separately. Confirm OXC-family matching, breaking Cargo behavior (including quick-xml), runner isolation, and the intended handling of major updates. Do not claim #99 resolves grouping gaps.
3. **Release readiness/recovery:** keep no-write rehearsal and provenance work separate from any live tag, GitHub Release, Cargo/npm publication, GHCR push, credential change, or merge. Those live actions remain outside this authorization and require later exact approval.
4. **Agent Harness integration:** define a versioned executable/result/error contract and a reproducible external-consumer example/test. A local binary smoke test can be prepared independently; testing an installed registry release depends on authorized publication and verified channel availability.

The release and Agent Harness work should not be folded into dependency stabilization. The umbrella name should not dictate one large proposal; use this exploration to seed narrowly named SDD changes for the independent slices.

## Risks

- No compatible OXC target version is selected in issue #95; a version-family update alone may not resolve API breaks or protect TypeScript semantics.
- The quick-xml 0.42 migration changes typed XML event/name interfaces. A superficial pin-and-lock update is already known to fail; source changes must retain input limits and entity/DOCTYPE protections.
- The current OXC grouping rule coexists with six individually failing Renovate PRs. Effective hosted configuration, rule matching, and existing-PR regrouping behavior need validation.
- The supplied release-channel audit was not repeated for tags, registries, or GHCR. No publication or other external mutation was attempted or authorized.
- Existing untracked `.agents/` content, the named recovery plan, fixture coverage, and legacy `openspec/` deletions are user state and must remain unchanged.

## Ready for Proposal

Yes, for a narrowly scoped OXC-family proposal only. The proposal should make target-version selection an explicit decision and preserve the existing TypeScript provider contracts. Do not advance this umbrella as a single implementation scope; keep quick-xml, Renovate policy, release operations, and Agent Harness integration separate.

## Phase Envelope

- **status**: `success`
- **executive_summary**: The repository supports an OXC-only first stabilization slice. Quick-xml, Renovate policy, release recovery, and Agent Harness readiness have independent boundaries and should not be bundled into one implementation change.
- **detailed_report**: The exploration findings above document current code, migrated specs/configuration, remote PR evidence, downstream dependencies, and recommended SDD boundaries.
- **artifacts**: `.agents/sdd/changes/codegauge-recovery-stabilization/exploration.md`
- **next_recommended**: `sdd-propose` for a narrowly named OXC-family compatibility change; keep the other work as separate follow-up changes.
- **risks**: OXC target version and effective Renovate behavior remain to be resolved; release-channel status is based on the supplied audit and live publishing remains unauthorized.
- **skill_resolution**: `none` (no project skill registry or injected project skill paths; the SDD phase skill and Markdown accessibility guidance were loaded directly).