# OXC 0.160.0 and Rust MSRV 1.98 Migration

## Route

Explicit SDD within the existing OpenSpec/RPI workflow. This work unit resolves the remaining OXC family update and synchronizes its required MSRV with the reproducible build toolchain.

## Objective

Upgrade all six OXC crates atomically to `0.160.0`, preserve TypeScript and public-result behavior, declare MSRV `1.98.1`, and pin CI/release builds to Rust `1.100.0`.

## Authorization Boundaries

- Code, tests, manifests, lockfile, CI, Docker, release scripts, documentation, issues, and reviewable PRs are authorized.
- Merges require separate explicit authorization.
- Live publication, tag creation, credential changes, and registry writes remain unauthorized.
- Do not stage unrelated worktree files or weaken quality/security checks.

## Work Items

- [x] **RPI-009.1 — Audit version declarations.** Located every MSRV/build-toolchain declaration, classified active pins vs historical archives, and confirmed baseline OXC `0.158.0` / Rust `1.97.1`.
- [x] **RPI-009.2 — Characterize the provider contract.** Added and passed exact baseline identities for string/numeric/bigint/computed keys and mixed surrogate-pair forms on OXC `0.158.0` before dependency edits.
- [ ] **RPI-009.3 — Migrate OXC in lockstep.** Upgrade all six exact crates to `0.160.0`; adapt `StaticStringLiteral` and preserve baseline IDs, metrics, and conformance behavior.
- [ ] **RPI-009.4 — Synchronize toolchain metadata.** Set MSRV `1.98.1`; set reproducible CI/release/Docker builds to `1.100.0`; update scripts/tests/docs and add an explicit MSRV verification job.
- [ ] **RPI-009.5 — Verify and deliver.** Run MSRV checks on `1.98.1`, full workspace tests/format/Clippy on `1.100.0`, schema/conformance/Python/npm/distribution checks, and compare the lockfile. Deliver a focused issue-linked PR; do not merge or publish.

## Acceptance Criteria

- All six OXC crates resolve to exact `0.160.0`; no mixed OXC family remains.
- Cargo manifests declare the true MSRV `1.98.1` (to avoid Rust 1.98.0's trait-object vtable miscompilation); build and release workflows use exact Rust `1.100.0`.
- Every repository toolchain declaration is classified and either updated or explicitly documented as historical/non-operational.
- `cargo +1.98.1 check --workspace --locked` passes.
- The full test, format, Clippy, metadata, conformance, Python, npm, distribution, security, and release-provenance checks pass under the appropriate toolchain.
- TypeScript public results match pre-migration characterization and goldens, including the lone-surrogate/U+FFFD identity regression.
- No release, tag, or merge occurs without separate authorization.

## Evidence and Risks

- Issue #111 tracks the work; no duplicate issue matching `OXC 0.160 Rust 1.98` was found.
- Current `main`: `337366753c98729b9cb499d47ea4b32309ce151b`, with the OXC 0.158 fix merged.
- Crates.io metadata indicates OXC `0.160.0` requires Rust `1.98.0`; all six crates must move together.
- Rust `1.98.0` has a documented trait-object-vtable miscompilation fixed in `1.98.1`. CodeGauge uses trait objects, so do not claim `1.98.0` as supported MSRV. Local Rust `1.100.0` was installed by rustup when queried.
- RPI-009.4 completed: CI, release build/publish, Docker builder, provenance validators, tests,
  README, and active SDD context now use MSRV `1.98.1` and build toolchain `1.100.0`. The Docker
  builder keeps Alpine `3.21` and its verified immutable digest. The OXC source, lockfile pins, and
  historical SDD archives were left unchanged.
- Verification passed: `cargo +1.98.1 check --workspace --locked`,
  `cargo +1.100.0 metadata --locked --format-version 1`,
  `cargo +1.100.0 test --workspace --locked`,
  `cargo +1.100.0 fmt --all -- --check`,
  `cargo +1.100.0 clippy --workspace --all-targets --locked -- -D warnings`, the affected Python
  checks, and `actionlint` across all eight workflows.
- Cargo reported non-fatal warnings for unused `workspace.package.version` and the unused
  `codegauge-provider-jacoco` and `codegauge-provider-typescript` dependencies in conformance.
- No public GitHub release or tags and no public npm package were found; GHCR remains unverified. This reduces known downstream risk but does not remove the need to document the MSRV change for the first public release.
- Preserve pre-existing untracked paths; do not merge or publish.
- Bottom Stack draft PR [#112](https://github.com/yacosta738/codegauge/pull/112) contains only the RPI task, OXC exploration, and proposal. Hosted CI run `46294743180` passed Rust/contract quality and npm wrapper jobs on Ubuntu and macOS.

## Status

Working

## Next Action

Layer 1 is draft PR #112 with passing hosted checks. Continue with the delta spec, design, and vertical-slice tasks in layer 2; no source or toolchain edits are part of this layer.