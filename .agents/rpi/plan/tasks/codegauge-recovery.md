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
- [ ] **RPI-005 — Resolve quick-xml PR #76.** PR #76 was superseded by Stack #109 (PRs #105–#108). All four are ready for review and checks pass, but GitHub blocks merge until human approvals are submitted.
- [ ] **RPI-006 — Complete remaining dependency governance.** Review the live dashboard and Renovate grouping; Maven grouping is in draft PR #110, and OXC 0.160/MSRV work is tracked separately in RPI-009.
- [ ] **RPI-007 — Verify release readiness without publication.** Reconcile tags/releases/registries and rehearse recovery without mutations. The historical `v0.3.0` binary and its own provenance verifier pass locally for `aarch64-apple-darwin`. A canonical tag push triggers Cargo/npm/OCI publication; issue #117 requires explicit authorization for all downstream effects before live action.
- PR #128 fixes release audit artifact retention and adds a CI regression guard; hosted checks passed. Issue #117 records the no-write rehearsal, the tag-triggered publication workflow, and the maintainer decision required.
- [ ] **RPI-008 — Prepare Agent Harness integration.** Stack PRs #119–#122 contain the contract, local example/smoke/CI, and verification/QA. Hosted checks passed; the stack remains unmerged and issue #118 stays open.
- [ ] **RPI-009 — Upgrade OXC 0.160 with a safe Rust MSRV.** Coordinate all six crates with MSRV `1.98.1` and build toolchain `1.100.0`; Stack #114 draft PRs #112/#113/#115/#116 pass hosted checks but remain unmerged. Issue #111 tracks the migration.
- [ ] **RPI-010 — Preserve release recovery audit evidence.** Ensure plan/live audit JSON and text are uploaded by the gated workflow. Draft PR #128 passed hosted checks; it remains unmerged and performs no release action.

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
- PR #103 restored baseline property-key identity for OXC `0.158.0` and merged; issue #95 is closed.
- Issue #102, created for the SDD migration after PR #101 had already merged it, was closed to avoid duplicate work.
- PR #76 was closed after the quick-xml `0.42.0` implementation was delivered as Stack #109 (PRs #105–#108). All hosted checks passed; all four PRs are ready for review, but review is required before merge.
- PR #99 merged Renovate dashboard configuration. Draft PR #110 groups Maven plugins and preserves the existing JUnit fixture group; strict validation, effective dry-run, and hosted checks passed.
- Dependency PRs #123–#127 remain open with required checks passing. They cover JaCoCo Maven plugin `0.8.16`, grouped Cargo patches, Node 24 lockfile repair, and individual Maven plugin updates; no merge was performed. PR #110 has not merged, so current open Renovate PRs still reflect the prior grouping policy.
- OXC/MSRV Stack #114 has four draft PRs (#112, #113, #115, #116), all hosted checks pass and no layer was merged.
- No public GitHub tags/releases or six Cargo/seven npm packages were found; GHCR remains unverified due anonymous access denial.
- Current `main` uses OXC `0.158.0` and Rust `1.97.1`; OXC `0.160.0` requires Rust `1.98.0`, and the safe MSRV proposal is `1.98.1` with build toolchain `1.100.0`.
- Preserve the pre-existing untracked `.agents/rpi/plan/tasks/codegauge-p0-revival.md` and `fixtures/typescript/vitest/coverage/coverage-final.json`; do not stage or modify them.
- Engram is unavailable in this session; do not claim a memory mirror.
- Issue #117 records that the historical v0.3.0 binary reports `jvm-jacoco-v1` while its immutable verifier expects `java-jacoco-v1`; its tag would also trigger Cargo/npm/OCI publication. The corrected plan-only rehearsal wrote no remote resources.

## Status

Needs your decision

## Next Action

Provide the required human reviews for Stack #109 PRs #105–#108 so the already-authorized bottom-up merge can proceed. Other stacks remain draft and unmerged; historical v0.3.0 recovery is deferred.