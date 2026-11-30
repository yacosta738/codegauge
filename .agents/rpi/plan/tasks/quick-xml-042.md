# CodeGauge quick-xml 0.42.0 Migration

## Route

Explicit SDD within the existing OpenSpec and RPI workflow. This task tracks the focused JaCoCo dependency migration; it does not include unrelated Renovate, release, or product integration work.

## Objective

Upgrade `quick-xml` from `0.41.0` to `0.42.0` and preserve JaCoCo parsing behavior, security boundaries, validation limits, error mapping, and public result contracts.

## Authorization Boundaries

- Provider code, regression tests, dependency manifests, lockfile, SDD artifacts, and a focused PR are authorized.
- Do not merge without separate explicit authorization.
- Do not publish, create tags, or change release workflows.
- Preserve pre-existing untracked files and do not stage unrelated changes.

## Tasks

- [ ] 1. Characterize the current contract. Keep the official JaCoCo DOCTYPE inert; reject all other DOCTYPEs and every `GeneralRef`; preserve UTF-8/encoding checks, whitespace-only text/CDATA, attribute filtering, duplicate rejection, resource limits, JaCoCo metrics, and deterministic errors.
- [ ] 2. Migrate the parser API. Pin the dependency to exact `0.42.0`, update only the required lockfile graph, and adapt string-backed event/name/attribute values at the current byte-oriented grammar boundaries.
- [ ] 3. Verify behavior and dependency metadata. Run JaCoCo provider and conformance tests, full workspace checks, and compare the lockfile to ensure no unrelated drift.
- [ ] 4. Deliver a focused PR. Refresh or supersede PR #76 only after the new branch has equivalent passing checks; leave merge to explicit authorization.

## Acceptance Criteria

- The workspace and lockfile resolve `quick-xml` `0.42.0` with Rust `1.97.1`.
- The provider accepts the exact official JaCoCo DOCTYPE without resolving it and rejects all other DTD declarations and general entity references.
- UTF-8 BOM/declaration handling, non-UTF-8 rejection, malformed XML behavior, whitespace-only content, attribute normalization/filtering, tag hierarchy, limits, descriptors, diagnostics, metrics, and schemas remain unchanged.
- Provider, conformance, full Cargo, formatting, and Clippy checks pass.
- Lockfile changes are limited to `quick-xml` and its required dependency closure.
- No release, merge, tag, or registry publication is performed.

## Evidence and Risks

- Baseline branch: `fix/quickxml-0.42`, based on `origin/main` at `99fa1d05d39e9899c89ae2f3c1dcad0e170eb60f`.
- Baseline `cargo +1.97.1 test --locked -p codegauge-provider-jacoco --quiet` passed all 11 provider integration tests.
- PR #76 only updates the dependency pin/lockfile and fails with nine compile errors because `quick-xml 0.42.0` returns string-backed values where the provider expects bytes. Its recorded head is `81d01221cb941a41df098d1940243f188714355e`; its base is stale.
- The byte-oriented grammar is an existing security boundary. Do not remove UTF-8 validation, resolve DTD/external entities, broaden the DOCTYPE allowlist, or silently normalize unsupported entities.
- The repository has an overall recovery tracker in `.agents/rpi/plan/tasks/codegauge-recovery.md`; `RPI-005` here is its detailed, non-competing work unit.

## Status

Working

## Next Action

Create the final Stack layer with independent verification/QA reports and post-test state; then inspect all layer diffs before publishing. Do not merge any layer without explicit authorization.