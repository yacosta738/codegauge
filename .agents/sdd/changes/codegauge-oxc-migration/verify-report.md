# Verification Report

**Change**: `codegauge-oxc-migration`
**Version**: OXC `0.158.0` follow-up, based on `99fa1d0`
**Status**: PASS WITH WARNINGS

## Summary

The OXC `0.147.0` migration was merged in PR #101 at base `99fa1d0`. The regression was reproduced on that base: a mixed key containing a lone surrogate and a genuine U+FFFD lost the baseline literal `fffd` suffix. The follow-up adapter preserves the baseline encoding by emitting `\u{fffd}fffd` for U+FFFD only when the same key contains a lone surrogate; standalone U+FFFD remains unchanged. `property_key_callables_keep_baseline_names_and_spans` asserts the complete mixed and standalone IDs, including spans.

Compared with `99fa1d0`, the product-code diff is limited to the callable property-key adapter and its regression test. The other follow-up changes are OXC-migration SDD artifacts; no `Cargo.toml`, `Cargo.lock`, unrelated product code, or CLI code changed. Fresh verification on Rust `1.97.1` passed the 40 focused tests, the full workspace tests, formatting, Clippy, compiler check, locked metadata, Python bootstrap/README checks, and `git diff --check`. The exact OXC dependency tree remains at `0.158.0`; all 12 delta-spec scenarios are compliant. No product-code requirement failure was found.

## Completeness

| Metric | Value |
|---|---:|
| Tasks total | 14 |
| Tasks complete | 14 |
| Tasks incomplete | 0 |

All 14 tasks are marked complete, including task `3.5`. `state.yaml` still records `current_phase: apply` and `next: verify`; it was not changed because this follow-up permits edits only to `verify-report.md`.

## Build, Tests, and Artifact Checks

| Check | Result | Evidence |
|---|---|---|
| Focused suites | PASS | `cargo +1.97.1 test --locked -p codegauge-provider-typescript -p codegauge-cli -p codegauge-conformance --quiet` — 40 passed, 0 failed (CLI 10; conformance 12; provider 18: API probe 1, provider 3, TypeScript 14). |
| Workspace tests | PASS | `cargo +1.97.1 test --workspace --locked` — exit 0, no failed tests. |
| Formatting | PASS | `cargo +1.97.1 fmt --all -- --check` — exit 0. |
| Clippy | PASS | `cargo +1.97.1 clippy --workspace --all-targets --locked -- -D warnings` — exit 0. |
| Compiler check | PASS | `cargo +1.97.1 check --workspace --locked` — exit 0. |
| Cargo metadata | PASS | `cargo +1.97.1 metadata --locked --format-version 1` — exit 0. |
| Python contract checks | PASS | `python3 tests/bootstrap_checks.py` and `python3 tests/readme_checks.py` — both passed. |
| OXC dependency tree | PASS | `cargo +1.97.1 tree --locked -p codegauge-provider-typescript --depth 1` lists all six direct crates at `0.158.0`. |
| Lockfile scope | PASS | Baseline `f7af2bb` to migration commit `d3bcd2a`: `Cargo.lock` changed by 37 insertions and 41 deletions. Package-record comparison found only OXC `0.147.0` to `0.158.0` updates and OXC-closure additions/removals: removed `dragonbox_ecma 0.1.12` and `owo-colors 4.3.0`; added `zmij_ecma 1.0.23`. No unrelated package records changed. Current worktree `Cargo.lock` diff is empty. |
| Diff checks | PASS | Fresh post-fix whitespace and diff checks passed. |
| Registry metadata | PASS (recorded evidence) | `tasks.md` records all six `0.158.0` releases as non-yanked with `rust_version=1.97.0`; this verifier did not make a separate registry request. |
| Coverage | Not configured | `.agents/sdd/config.yaml` says coverage is unavailable and has no threshold. |

No `.agents/sdd/quality-runner.json` exists. Verification used direct commands as a manual fallback; deterministic-runner enforcement is unavailable.

## Spec Compliance Matrix

| Requirement / Scenario | Evidence / validation | Result |
|---|---|---|
| Dependency resolution — six direct OXC pins and corresponding lock entries are exactly `0.158.0` | `Cargo.toml`, `Cargo.lock`, `cargo tree`, and locked metadata; all six names/versions checked | COMPLIANT |
| Dependency resolution — unrelated lockfile records remain stable | Compared complete package records from `f7af2bb:Cargo.lock` to `d3bcd2a:Cargo.lock`; only OXC-family versions and dependency-closure packages/edges changed | COMPLIANT |
| Rust toolchain/MSRV — migration uses and retains Rust `1.97.1` | `rust-toolchain.toml`, workspace `rust-version`, and all Cargo checks run with `+1.97.1` | COMPLIANT |
| Fatal parser result — parser rejects invalid source and retains diagnostics/display contract | `parse_source_rejects_syntax_errors_with_diagnostics`; `parser.rs` rejects `fatal_error \|\| !diagnostics.is_empty()` | COMPLIANT |
| Fatal parse through CLI — invalid input remains `INVALID_INPUT`, exit `5`, with existing error schema | `typescript_malformed_source_remains_invalid_input`; focused CLI suite | COMPLIANT |
| Callable inventory and identities — kinds, normalized paths, spans, and deterministic order remain stable | `discovers_callable_kinds_with_normalized_paths_and_unique_span_ids`, `callable_spans_are_utf8_byte_ranges`, and `property_key_callables_keep_baseline_names_and_spans` | COMPLIANT |
| Property keys — mixed lone-surrogate/U+FFFD and standalone U+FFFD preserve exact baseline identities | `property_key_callables_keep_baseline_names_and_spans` asserts `typescript:src/keys.ts#mixed\u{fffd}d800\u{fffd}fffd@84-108` and `typescript:src/keys.ts#replacement\u{fffd}@110-134`; focused suite passed | COMPLIANT |
| Complexity and nested-callable boundaries — classic McCabe rules remain unchanged | `calculates_classic_mccabe_and_excludes_nested_callable_bodies` asserts counted/excluded constructs and nested values | COMPLIANT |
| Istanbul correlation/evidence — counts, ownership, normalized paths, and UTF-16-to-UTF-8 spans remain stable | Provider correlation/ownership tests and TypeScript conformance vector | COMPLIANT |
| Omission evidence — reasons/IDs, bytewise order, and evidence arithmetic remain stable | `typescript_missing_evidence_is_partial_with_machine_readable_reasons` asserts complete IDs, reasons, order, counts `3/1/2/0`, and arithmetic | COMPLIANT |
| Result schema/determinism — schema and canonical output remain stable under reordered inputs | TypeScript golden and `typescript_reordered_inputs_are_timestamp_masked_identical` | COMPLIANT |
| CLI outcomes — complete, partial, incompatible, invalid, unsupported, missing-input, and CLI-error behavior remains stable | Existing CLI outcome/output tests plus malformed-source test; focused suite passed | COMPLIANT |

**Compliance summary**: 12/12 delta-spec scenarios compliant. Business behavior scenarios have passing runtime test evidence. Dependency, lockfile, and toolchain scenarios use the applicable manifest, metadata, dependency-tree, and lockfile checks.

## Correctness — Structural Evidence

| Requirement | Status | Notes |
|---|---|---|
| Coordinated OXC pins and compatible lock graph | Implemented | Six direct pins are exact `0.158.0`; lock changes are limited to the OXC resolution closure. |
| Toolchain and MSRV | Implemented | Both declarations remain `1.97.1`; verification commands used that toolchain. |
| Fatal TypeScript parse rejection | Implemented | The provider reads `ParserReturn.fatal_error` and still rejects non-empty diagnostics. |
| Callable identity compatibility | Implemented | Lone surrogate units map to replacement plus their four-digit code unit. A genuine U+FFFD maps to `\u{fffd}fffd` only when its key contains a lone surrogate; standalone U+FFFD stays unchanged. Exact mixed and standalone IDs are asserted by the passing provider test. |
| Public TypeScript/result/CLI contracts | Implemented | No schema, profile, application, or result-contract edits are present in the implementation diff; focused and conformance tests pass. |

## Coherence — Design Decisions

| Decision | Followed? | Notes |
|---|---|---|
| Upgrade the OXC family atomically | Yes | All six workspace pins and OXC lock records resolve to `0.158.0`. |
| Keep OXC adaptation inside the TypeScript provider | Yes | Changes are confined to `parser.rs` and `callable.rs`; downstream error handling is unchanged. |
| Characterize preserved behavior before production edits | Yes | `tasks.md` records passing baseline characterization and the mixed-surrogate RED/GREEN evidence; candidate-focused and workspace suites pass. |
| Preserve unrelated lockfile resolutions | Yes | The inspected diff contains OXC-family version/edge changes only. |
| Keep migration scope bounded | Yes | Relative to `99fa1d0`, the product diff is limited to `callable.rs` and its TypeScript regression test. Remaining changed files are OXC-migration SDD artifacts; there are no dependency-manifest, lockfile, CLI, schema, golden, or unrelated product-code changes. |

## TDD Compliance Audit

| Metric | Status |
|---|---|
| TDD applicability | Behavior-preserving compatibility migration; baseline and candidate validation apply. |
| Baseline and candidate test evidence | Confirmed in `tasks.md`; isolated OXC `0.147.0` values are recorded, and focused/current workspace suites passed on `0.158.0`. |
| RED → GREEN → REFACTOR evidence | `tasks.md` records RED for the first adapter and GREEN for the conditional U+FFFD correction. No separate refactor-only edit is recorded; fresh focused and workspace tests passed after the correction. |
| Baseline and post-refactor evidence | Baseline identities are recorded from OXC `0.147.0`; final post-fix focused/workspace tests and checks passed on `0.158.0`. |
| API compile incompatibility | Not treated as behavioral RED, as required by the design and tasks. |
| Required evidence recorded | Yes, in `tasks.md`; there is no separate `apply-progress.md`. |

## Deviations, Warnings, and Risks

**Critical**: None.

**Warnings**:

- No `.agents/sdd/quality-runner.json` exists. Manual commands passed, but deterministic quality-runner enforcement is unavailable.
- The existing QA report records that generated `fixtures/typescript/vitest/coverage/coverage-final.json` was not independently replayed. That path is absent from the current worktree, so this remains an acceptance-evidence limitation rather than a code or focused-test failure.
- `state.yaml` remains at `current_phase: apply`, `next: verify`. It was left unchanged under the explicit report-only edit constraint.

**Blockers**: None.

## Verdict

**PASS WITH WARNINGS** — All 12 delta-spec scenarios are supported by passing tests or applicable artifact checks. The fixed mixed-key and unchanged standalone U+FFFD identities pass against the regression test; warnings are limited to unavailable quality-runner enforcement, the prior generated-coverage replay limitation, and unchanged SDD phase state. PR #101 is already merged at the verified base, so no separate migration-PR packaging warning applies.

**Next recommended**: `sdd-qa` per the verification phase handoff. This update changes only `verify-report.md`; the existing QA report already records a passing acceptance run with warnings.