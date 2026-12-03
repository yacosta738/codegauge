# CodeGauge Recovery and Stabilization

## Route

Explicit SDD using the existing OpenSpec workflow. This file is the durable recovery tracker; OpenSpec remains the source of truth for change specifications and phase artifacts.

## Objective

Stabilize CodeGauge, verify its correctness and distribution, and prepare a deterministic CLI integration with Agent Harness. Do not claim completion until the evidence-based Definition of Done is met.

## Authorization Boundaries

- Code, tests, documentation, CI, issues, and pull requests are authorized when scoped and reviewable.
- Merges require separate explicit authorization and must satisfy repository policy.
- Live publication, release recovery, tag creation, credential changes, and irreversible registry operations require exact authorization.
- Preserve pre-existing untracked files and never overwrite or delete conflicting published artifacts.

## Work Items

- [x] **RPI-001 — Reconcile repository and remote state.** Verify current `main`, active issues/PRs, CI, dependency configuration, and public distribution channels.
- [x] **RPI-002 — Migrate SDD artifact storage.** Move legacy `openspec/` artifacts to `.agents/sdd/`, preserve historical files, and correct the SDD context. Completed in PR #101; issue #102 was closed because the migration had already merged.
- [x] **RPI-003 — Upgrade OXC in lockstep.** Upgrade all six crates to `0.158.0` on Rust `1.97.1`, preserve TypeScript contracts, and verify behavior. PR #101 merged this migration.
- [x] **RPI-004 — Restore OXC property-key identity.** Preserve the `0.147.0` baseline for lone-surrogate and U+FFFD keys. PR #103 merged as `3373667`; issue #95 is closed.
- [ ] **RPI-005 — Resolve quick-xml PR #76.** PR #76 was closed after the replacement implementation and QA Stack #109 (draft PRs #105–#108) passed hosted checks. The stack remains unmerged and must be completed bottom-up after authorization.
- [ ] **RPI-006 — Complete remaining dependency governance.** Review the live dashboard and Renovate grouping; Maven grouping is in draft PR #110, and OXC 0.160/MSRV work is tracked separately in RPI-009.
- [ ] **RPI-007 — Verify release readiness without publication.** Reconcile tags/releases/registries, rehearse recovery without mutations, and record exact blockers. Historical `v0.3.0` recovery is blocked by the immutable-container contract; issue #117 requests a maintainer decision. Live release work remains unauthorized.
- [ ] **RPI-008 — Prepare Agent Harness integration.** Document a versioned CLI contract and add a consumer example with a reproducible end-to-end smoke test; evaluate MCP only if it adds measurable value.
- [ ] **RPI-009 — Upgrade OXC 0.160 with a safe Rust MSRV.** Coordinate all six OXC crates with MSRV `1.98.1` and build toolchain `1.100.0`; Stack #114 draft PRs #112/#113/#115/#116 pass hosted checks but remain unmerged. Issue #111 tracks the migration.

## Acceptance Criteria

- OXC and JaCoCo providers preserve their public contracts, security limits, evidence semantics, deterministic output, schemas, and exit codes.
- All required Cargo, Python, npm, schema, distribution, security, and conformance checks are executed and recorded accurately.
- Dependency updates are grouped and validated using the official Renovate validator and effective hosted evidence where available.
- Release state is independently verified for GitHub Releases, Cargo, npm, and GHCR; no live publication occurs without exact authorization.
- Agent Harness has a documented contract, working example, and reproducible smoke test.
- Issues, pull requests, documentation, and verification evidence reflect current remote state.

## Evidence and Risks

- Current remote `main`: `337366753c98729b9cb499d47ea4b32309ce151b` (PR #103 merge).
- PR #101 merged the OpenSpec migration and the OXC `0.158.0` dependency upgrade. The migration preserved 23 historical files byte-for-byte; the SDD config now reflects the seven-crate workspace and current tests.
- PR #103 restored the baseline property-key identity for OXC `0.158.0` and merged; issue #95 is closed.
- Issue #102, created for the SDD migration after PR #101 had already merged it, was closed to avoid duplicate work.
- PR #76 was closed after its stale dependency-only change was replaced by the four-layer quick-xml Stack #109 (draft PRs #105–#108); all hosted checks passed, but no layer was merged.
- PR #99 merged Renovate dashboard configuration. Draft PR #110 groups compatible Maven plugins and preserves the existing JUnit fixture group; validation and effective dry-run passed.
- OXC/MSRV Stack #114 has four draft PRs (#112, #113, #115, #116), all hosted checks pass, and no layer was merged.
- Historical `v0.3.0` recovery was refused in `--plan-only` mode because the PR #75 Dockerfile does not meet the current immutable-container contract. The safe no-write result is recorded in issue #117; no release action occurred.
- No public GitHub tags/releases or six Cargo/seven npm packages were found in the 2026-11-28 audit; GHCR remains unverified due anonymous access denial.
- Current `main` uses OXC `0.158.0` and Rust `1.97.1`. OXC `0.160.0` requires Rust `1.98.0`; Rust `1.98.0` has a vtable miscompilation fixed by `1.98.1`, so the pending stack proposes MSRV `1.98.1` and build toolchain `1.100.0`.
- Preserve the pre-existing untracked `.agents/rpi/plan/tasks/codegauge-p0-revival.md` and `fixtures/typescript/vitest/coverage/coverage-final.json`; do not stage or modify them.
- Engram is unavailable in this session; do not claim a memory mirror.

## Status

Working

## Next Action

Continue release-readiness review with non-mutating checks and issue #117; prepare the next Agent Harness integration contract while all dependency stacks remain draft. Do not merge or publish without exact authorization.