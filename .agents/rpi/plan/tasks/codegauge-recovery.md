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
- [ ] **RPI-004 — Restore OXC property-key identity.** Preserve the `0.147.0` baseline for lone-surrogate and U+FFFD keys. PR #103 is a draft with all hosted checks passing; do not merge without authorization.
- [ ] **RPI-005 — Resolve quick-xml PR #76.** Recheck its head/base, adapt `quick-xml 0.42.0` APIs, and preserve JaCoCo XML security and behavior with regression tests.
- [ ] **RPI-006 — Complete dependency/toolchain governance.** Verify Renovate groups and remaining dashboard items; keep Rust MSRV and build toolchain declarations intentional and consistent.
- [ ] **RPI-007 — Verify release readiness without publication.** Reconcile tags/releases/registries, rehearse recovery without mutations, and record exact blockers. Live release work remains unauthorized.
- [ ] **RPI-008 — Prepare Agent Harness integration.** Document a versioned CLI contract and add a consumer example with a reproducible end-to-end smoke test; evaluate MCP only if it adds measurable value.

## Acceptance Criteria

- OXC and JaCoCo providers preserve their public contracts, security limits, evidence semantics, deterministic output, schemas, and exit codes.
- All required Cargo, Python, npm, schema, distribution, security, and conformance checks are executed and recorded accurately.
- Dependency updates are grouped and validated using the official Renovate validator and effective hosted evidence where available.
- Release state is independently verified for GitHub Releases, Cargo, npm, and GHCR; no live publication occurs without exact authorization.
- Agent Harness has a documented contract, working example, and reproducible smoke test.
- Issues, pull requests, documentation, and verification evidence reflect current remote state.

## Evidence and Risks

- Current remote `main`: `99fa1d05d39e9899c89ae2f3c1dcad0e170eb60f` (PR #101 merge).
- PR #101 merged the OpenSpec migration and the OXC `0.158.0` dependency upgrade. The migration preserved 23 historical files byte-for-byte; the SDD config now reflects the seven-crate workspace and current tests.
- OXC verification and QA passed with warnings. A later baseline comparison found a property-key identity regression on merged `main`; PR #103 restores the baseline and has passed all hosted checks, but remains a draft.
- Issue #95 remains open until the OXC follow-up is reviewed and merged.
- Issue #102, created for the SDD migration after PR #101 had already merged it, was closed to avoid duplicate work.
- PR #76 remains open for `quick-xml 0.42.0`; its previously observed head `81d01221cb941a41df098d1940243f188714355e` had a failing Rust/contract check and an older base. Recheck before acting.
- PR #99 merged Renovate dashboard configuration. The broader dependency dashboard still requires current-state review.
- No public GitHub tags/releases or six Cargo/seven npm packages were found in the 2026-11-28 audit; GHCR remains unverified due anonymous access denial.
- Rust/MSRV and build toolchain are `1.97.1`; OXC `0.158.0` requires Rust `1.97.0`; `0.159.0` and `0.160.0` require `1.98.0`.
- Preserve the pre-existing untracked `.agents/rpi/plan/tasks/codegauge-p0-revival.md` and `fixtures/typescript/vitest/coverage/coverage-final.json`; do not stage or modify them.
- Engram is unavailable in this session; do not claim a memory mirror.

## Status

Working

## Next Action

Reconcile PR #76 against current `main`, reproduce the `quick-xml 0.42.0` API break on an independent branch, and add focused JaCoCo regression tests before source changes.