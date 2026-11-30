# Verification Report

**Change**: `oxc-160-rust-1.98`
**Version**: N/A
**Artifact mode**: OpenSpec
**Verdict**: PASS WITH WARNINGS

The source, dependency, toolchain, provenance, documentation, and test changes were inspected directly. The recorded Rust, Python, npm, schema, and workflow checks passed immediately before the README-only release-checklist update. After that update, `python3 tests/readme_checks.py` and `git diff --check -- README.md` passed. The release checklist now explicitly requires announcing Rust `1.98.1` before publication; no release or publication was performed.

## Completeness

| Metric | Value |
|---|---:|
| Tasks total | 12 |
| Tasks complete | 12 |
| Tasks incomplete | 0 |

All `[x]` tasks in `tasks.md` are complete. No incomplete tasks were found.

## Build, Tests & Artifact Checks

**Build and Rust checks: Passed**

- Rust `1.100.0`: `cargo +1.100.0 test --workspace --locked`, `cargo +1.100.0 check --workspace --locked`, `cargo +1.100.0 metadata --locked --format-version 1`, `cargo +1.100.0 fmt --all -- --check`, and `cargo +1.100.0 clippy --workspace --all-targets --locked -- -D warnings` all exited successfully.
- Rust `1.98.1`: `cargo +1.98.1 check --workspace --locked` and `cargo +1.98.1 test --workspace --locked` both exited successfully.
- Focused Rust rerun: `codegauge-provider-typescript` passed 20 tests (API probe 1, provider 3, TypeScript 16); `codegauge-conformance` passed 12 tests; `codegauge-model` schema test passed 1 test.
- The provider tests include `static_property_keys_and_surrogate_pairs_keep_baseline_identities` and `class_method_keys_encode_replacement_characters_only_with_lone_surrogates`. Conformance tests include TypeScript golden/evidence, reordered-input determinism, TSX, bytewise result ordering, and native Kover incompatibility.
- Cargo emitted existing warnings for the unused workspace `version` field and unused dependencies in `codegauge-conformance`; warnings were not suppressed. They did not fail checks or Clippy.

**Python tests and artifact checks: Passed**

- `python3 tests/bootstrap_checks.py`: PASS.
- `python3 tests/readme_checks.py`: PASS.
- `python3 tests/distribution_checks.py`: PASS.
- `python3 -m pytest -q tests/*_tests.py`: 98 passed, 0 failed.
- Pytest emitted the existing `pytest-asyncio` warning that `asyncio_default_fixture_loop_scope` is unset.

**npm checks: Passed**

- From `npm/codegauge`, `npm ci --ignore-scripts --no-audit --no-fund`, `npm test`, and `npm run pack:dry-run` passed; the wrapper suite reported 6/6 tests passing and `tsc` completed.
- The first `npm ci` invocation was made from the repository root and failed because that directory has no npm lockfile. The command was rerun from `npm/codegauge` and passed; this was a working-directory error, not a package failure.
- Package validation used `npm pack --dry-run`; it did not publish a package.

**Workflow checks: Passed**

- `actionlint` passed for all eight files under `.github/workflows/`.
- The Rust `1.100.0` release image remains digest-pinned. No cross-target release artifacts or Docker image were built; release workflow and provenance behavior were checked structurally and by the Python test suite, without initiating a release.

**Coverage**: Not configured; `.agents/sdd/config.yaml` declares coverage unavailable and no `testing.coverage_threshold` is set.

**Deterministic runner**: `.agents/sdd/quality-runner.json` is absent. Checks used the project-configured fallback commands above. This is fallback evidence, not deterministic runner enforcement.

## Spec Compliance Matrix

| Requirement | Scenario | Evidence / validation | Result |
|---|---|---|---|
| OXC dependency family and lockfile closure | OXC family resolves in lockstep | `Cargo.toml` pins all six named crates to `=0.160.0`; `Cargo.lock` resolves each to `0.160.0`; locked Cargo metadata and workspace checks pass. | ✅ COMPLIANT |
| OXC dependency family and lockfile closure | Unrelated locked dependencies remain stable | `git diff -- Cargo.lock` changes only OXC package records and their required closure. The changed dependency edges are within OXC (`oxc_regular_expression`, `oxc_span`, and `oxc_str`). | ✅ COMPLIANT |
| Consumer MSRV and operational build toolchain remain distinct | Consumer compiler support is declared safely | Workspace `rust-version = 1.98.1`; all seven crates inherit `rust-version.workspace = true`; Rust `1.98.1` workspace check and tests pass. README prerequisites state the MSRV and distinct build toolchain. | ✅ COMPLIANT |
| Consumer MSRV and operational build toolchain remain distinct | MSRV increase is announced before the first release | README lines 237–239 distinguish MSRV `1.98.1` from build toolchain `1.100.0` and require announcing the new MSRV in the first public release notes before publication. `python3 tests/readme_checks.py` and `git diff --check -- README.md` pass. No release was made; this verifies the required release guidance, not a completed publication announcement. | ✅ COMPLIANT |
| Consumer MSRV and operational build toolchain remain distinct | Operational toolchain declarations are synchronized | `rust-toolchain.toml`, CI/release workflows, Dockerfile, release validators, test expectations, README, and `.agents/sdd/config.yaml` were inspected. Active builds use `1.100.0`; CI separately checks `1.98.1`. Bootstrap, README, distribution, pytest, and eight-workflow `actionlint` checks pass. Historical SDD/release records were not modified. | ✅ COMPLIANT |
| Cross-platform release builds preserve toolchain provenance | Release target manifests identify the build toolchain | `release-build.yml` sets `RUST_TOOLCHAIN: 1.100.0`, passes it to `scripts/package_release.py`, and asserts the manifest value. Provenance tests pass. Actual release artifacts were not generated because release execution is out of scope. | ✅ COMPLIANT |
| Cross-platform release builds preserve toolchain provenance | Docker and release provenance remain immutable | `Dockerfile` and both provenance validators require the Rust `1.100.0` image with the same immutable digest. Release-provenance and recovery tests pass; `actionlint` passes. | ✅ COMPLIANT |
| TypeScript callable identity matches the OXC 0.158.0 baseline | Baseline vectors are captured before dependency changes | `tasks.md` and the supplied baseline evidence record passing OXC `0.158.0` provider/conformance tests and exact names, IDs, spans, and ordering. The baseline was not rerun from this already-upgraded checkout. | ✅ COMPLIANT |
| TypeScript callable identity matches the OXC 0.158.0 baseline | Upgraded OXC preserves callable identity | The focused provider run passes the exact identity, ID/span, string/numeric/bigint, computed-key, surrogate-pair, lone-surrogate, mixed U+FFFD, and standalone U+FFFD tests. `StaticStringLiteral` uses the existing WTF-8-aware conversion; numeric/bigint keys retain `<computed>`. | ✅ COMPLIANT |
| TypeScript callable complexity and nested boundaries remain unchanged | Complexity rules remain stable | `calculates_classic_mccabe_and_excludes_nested_callable_bodies` passes in the provider suite; full Rust workspace tests pass. | ✅ COMPLIANT |
| TypeScript callable complexity and nested boundaries remain unchanged | Nested callable bodies remain independent | `calculates_classic_mccabe_and_excludes_nested_callable_bodies` and `assigns_nested_statements_to_the_deepest_callable_only` pass; full Rust workspace tests pass. | ✅ COMPLIANT |
| Istanbul correlation and evidence accounting remain complete | Statement spans map to the deepest callable | `assigns_nested_statements_to_the_deepest_callable_only` passes; provider/conformance and full workspace tests pass. | ✅ COMPLIANT |
| Istanbul correlation and evidence accounting remain complete | Missing and unmeasurable callables remain visible | CLI test `typescript_missing_evidence_is_partial_with_machine_readable_reasons` passes and asserts `coverage-file-missing`, `no-owned-statements`, bytewise omission ordering, and the evidence-count invariant. | ✅ COMPLIANT |
| Istanbul correlation and evidence accounting remain complete | Unsupported or uncorrelatable coverage fails closed | Provider tests reject undeclared and colliding paths; conformance test `typescript_hostile_coverage_vectors_reject_without_fallback` passes; full Rust workspace tests pass. | ✅ COMPLIANT |
| Public result, CLI, JVM, and Kover contracts remain unchanged | Existing profiles and schemas remain stable | TypeScript conformance checks result v2, metrics, provenance, evidence, and the checked-in golden; CLI and JaCoCo tests pass. Schema test passes and native Kover incompatibility test passes. | ✅ COMPLIANT |
| Public result, CLI, JVM, and Kover contracts remain unchanged | Native Kover remains incompatible | `native_kover_without_complexity_is_incompatible` passes in conformance. | ✅ COMPLIANT |
| Public result, CLI, JVM, and Kover contracts remain unchanged | Partial and incompatible TypeScript outcomes retain their exit behavior | CLI tests assert partial status/exit `6`, omitted `summary.crap`, and incompatible empty callable universe/exit `6`; they pass in the workspace suite. | ✅ COMPLIANT |
| Reordered TypeScript inputs remain deterministic | Input order does not change results | `typescript_reordered_inputs_are_timestamp_masked_identical` and golden/order checks pass; `typescript-valid.json` remains unchanged. | ✅ COMPLIANT |
| The change does not publish a release | Migration validation remains non-publishing | Commands executed were local build/test/lint/metadata checks and npm package dry-run. No release, tag, registry/image publication, credential change, merge, or remote write was performed. | ✅ COMPLIANT |

**Compliance summary**: 19/19 scenarios compliant. Runtime evidence passed for all tested behavior scenarios; the release-announcement scenario is supported by the passing README artifact checks. No release occurred.

## Correctness (Static — Structural Evidence)

| Requirement | Status | Notes |
|---|---|---|
| OXC versions and lock scope | ✅ Implemented | Six workspace pins and locked versions are exactly `0.160.0`; lockfile diff is limited to the OXC closure. `oxc_index` is `5.0.0` as required by the upgraded family. |
| MSRV and build toolchain | ✅ Implemented | Workspace MSRV is `1.98.1`; seven crate manifests inherit it. Active reproducible build declarations use `1.100.0`, with the separate CI MSRV check retained. |
| Release provenance | ✅ Implemented | Docker builder tag/digest, workflow toolchain, package manifest input, and validators agree. `scripts/package_release.py` remains generic and the release workflow passes the pinned value. |
| TypeScript key adaptation | ✅ Implemented | The only production change is routing `StaticStringLiteral` through existing string/WTF-8 conversion. Visitor traversal, parsing, complexity, correlation, evidence, schemas, and CLI code are unchanged. |
| Public contracts and determinism | ✅ Preserved | Existing TypeScript/JVM contracts, Kover rejection, result schemas, bytewise ordering, and timestamp-masked goldens pass their tests. |
| First-release MSRV announcement guidance | ✅ Implemented | README release checklist explicitly requires announcing Rust `1.98.1` in the first public release notes before publication; README checks pass. |

## Coherence (Design)

| Decision | Followed? | Notes |
|---|---|---|
| Upgrade the OXC family atomically | ✅ Yes | Six exact pins and the required lockfile closure move together; no unrelated lock resolutions changed. |
| Preserve key naming through baseline-first characterization | ✅ Yes | Baseline and candidate evidence are recorded in `tasks.md`; current tests verify exact names, IDs, spans, Unicode handling, and order. The adapter change is limited to `StaticStringLiteral`. |
| Separate MSRV from build-toolchain policy | ✅ Yes | Rust `1.98.1` is the consumer minimum; Rust `1.100.0` is used for reproducible operations. |
| Retain immutable provenance and non-publishing rollout | ✅ Yes | Digest pins and validators remain active. Existing Cargo publish jobs now explicitly install/use `$RUST_TOOLCHAIN`; no publication job or release trigger was added or run. |
| Preserve release matrix and historical records | ✅ Yes | The release target matrix was not changed. No archive or historical release record appears in the change diff. |

## TDD Compliance Audit

| Metric | Status |
|---|---|
| TDD applicability per task | Product behavior applies to the `StaticStringLiteral` adapter; toolchain/configuration/documentation tasks are not business-logic TDD tasks. |
| RED→GREEN evidence for behavior change | ✅ Recorded: the task evidence records baseline success, candidate failure on `StaticStringLiteral`, and success after the adapter; current provider tests reproduce GREEN. |
| REFACTOR evidence | ⚠ No separate REFACTOR run is recorded in the change artifacts. The production adaptation remains one match-arm addition. |
| Baseline and post-change validation | ✅ Baseline provider/conformance results are recorded in `tasks.md`; current OXC `0.160.0` provider/conformance and workspace suites pass. |
| Required TDD evidence recorded before completion | ⚠ Partial: `tasks.md` contains RED/GREEN run notes, but no separate `apply-progress.md` or raw baseline/RED log is present for independent replay from this checkout. |

## Issues Found

**CRITICAL**: None.

**WARNING**:

1. No standalone deterministic quality runner is configured. Results are from the explicit fallback commands listed above.
2. TDD task notes record RED/GREEN, but a separate REFACTOR run and persisted raw baseline/RED output are unavailable in this change folder.
3. Existing Cargo manifest warnings and the pytest-asyncio fixture-scope deprecation warning remain visible; all checks passed.

**SUGGESTION**: None.

## Verdict

**PASS WITH WARNINGS** — implementation and required local validation pass, and the README release checklist now makes the first-public-release MSRV announcement requirement explicit. Optional deterministic-runner and recorded TDD evidence warnings remain; no release or publication was performed during verification.

## Scope and State

This final Stack layer contains the verification/QA reports, completed task evidence, state transition, and updated RPI task status. Provider/toolchain implementation changes are confined to layer 3. `state.yaml` now records `current_phase: qa` and `next: archive`; archive remains pending the authorized Stack merge path. No release, publication, credential, or merge action was performed.