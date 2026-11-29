# Verification Report

**Change**: `codegauge-oxc-migration`
**Version**: OXC `0.158.0`
**Status**: PASS WITH WARNINGS

## Summary

The implementation satisfies all delta-spec scenarios based on source, test, dependency, and lockfile inspection. The Rust workspace, focused provider/CLI/conformance suites, formatting, Clippy, compiler check, Cargo metadata, and diff checks passed on Rust `1.97.1`. No critical findings or implementation blockers were found.

Warnings are limited to the missing deterministic quality-runner configuration, an unrelated untracked Vitest coverage report in the worktree, and the SDD state file still showing the pre-verification phase. The tracked `openspec/` deletions and untracked `.agents/sdd/` copies are the intended migration; init recorded byte-equality for the historical copies, and the canonical TypeScript spec also compares byte-for-byte with its historical `HEAD:openspec/` source. This migration is not a code defect. Independent acceptance QA was not run; `sdd-qa` remains next.

## Completeness

| Metric | Value |
|---|---:|
| Tasks total | 13 |
| Tasks complete | 13 |
| Tasks incomplete | 0 |

All checked tasks in `tasks.md` have evidence recorded in the task artifact, including baseline characterization, candidate validation, dependency metadata, lockfile comparison, and the TDD regression sequence.

## Build, Tests, and Artifact Checks

| Check | Result | Evidence |
|---|---|---|
| Workspace tests | PASS | `cargo +1.97.1 test --workspace --locked` — exit 0 |
| Focused suites | PASS | `cargo +1.97.1 test -p codegauge-provider-typescript -p codegauge-cli -p codegauge-conformance --locked --quiet` — 40 passed, 0 failed, 0 ignored (CLI 10; conformance 12; provider unit 1, provider integration 3, TypeScript 14) |
| Formatting | PASS | `cargo +1.97.1 fmt --all -- --check` — exit 0 |
| Clippy | PASS | `cargo +1.97.1 clippy --workspace --all-targets --locked -- -D warnings` — exit 0 |
| Compiler check | PASS | `cargo +1.97.1 check --workspace --locked` — exit 0 |
| Cargo metadata | PASS | `cargo +1.97.1 metadata --locked --format-version 1` — exit 0 |
| OXC dependency tree | PASS | `cargo +1.97.1 tree --locked -p codegauge-provider-typescript --depth 1` — all six direct OXC crates resolve to `0.158.0` |
| Patch whitespace | PASS | `git diff --check` — exit 0 |
| Registry metadata | PASS (task evidence) | `tasks.md` records all six `0.158.0` releases as non-yanked with `rust_version=1.97.0`; this verifier did not make a separate registry request. |
| Coverage | Not configured | `.agents/sdd/config.yaml` reports coverage unavailable and defines no threshold. |

The project has no `quality-runner.json`; verification therefore used the documented manual fallback. The commands above were executed directly, but this is not deterministic-runner enforcement.

## Spec Compliance Matrix

| Requirement / Scenario | Evidence / validation | Result |
|---|---|---|
| Coordinated dependencies — all six direct OXC dependencies resolve to exactly `0.158.0` | `Cargo.toml`, `Cargo.lock`; `cargo tree --locked -p codegauge-provider-typescript --depth 1`; `cargo metadata --locked --format-version 1` | COMPLIANT |
| Coordinated dependencies — unrelated lockfile resolutions remain unchanged | Reviewed the complete zero-context `Cargo.lock` diff and recorded baseline/candidate package comparison in `tasks.md`; differences are confined to the OXC family and its required edges. `dragonbox_ecma` and `owo-colors` were removed; `zmij_ecma` was added. | COMPLIANT |
| Rust toolchain/MSRV — migration uses and retains Rust `1.97.1` | `rust-toolchain.toml`, workspace `rust-version`, and all executed Cargo checks using `+1.97.1` | COMPLIANT |
| Fatal parser result — parser rejects invalid source and retains diagnostics and display prefix | `crates/codegauge-provider-typescript/tests/typescript.rs::parse_source_rejects_syntax_errors_with_diagnostics`; `parser.rs` checks `fatal_error || !diagnostics.is_empty()` and retains `ParseError` | COMPLIANT |
| Fatal parse through CLI — invalid input remains `INVALID_INPUT`, exit `5`, with the existing error schema | `crates/codegauge-cli/tests/cli.rs::typescript_malformed_source_remains_invalid_input`; focused CLI suite | COMPLIANT |
| Callable inventory and identities — callable kinds, normalized paths, spans, and deterministic order remain stable | `discovers_callable_kinds_with_normalized_paths_and_unique_span_ids`, `callable_spans_are_utf8_byte_ranges`, and `property_key_callables_keep_baseline_names_and_spans`; `collect_callables` retains source-span sorting | COMPLIANT |
| Property-key identities — static/string/computed/lone-surrogate keys and genuine U+FFFD in a mixed key | `property_key_callables_keep_baseline_names_and_spans` asserts complete names and IDs, including `mixed\u{fffd}d800\u{fffd}`; focused provider suite | COMPLIANT |
| Complexity and nested-callable boundaries — classic McCabe rules remain unchanged | `calculates_classic_mccabe_and_excludes_nested_callable_bodies` exercises counted and excluded constructs and asserts outer/inner/type-only values | COMPLIANT |
| Istanbul correlation/evidence — statement counts, deepest ownership, normalized paths, and UTF-16-to-UTF-8 spans | `parses_istanbul_statement_counts_without_using_function_or_branch_hits`, `assigns_nested_statements_to_the_deepest_callable_only`, `correlates_istanbul_utf16_columns_to_oxc_utf8_byte_spans`, and conformance TypeScript vector | COMPLIANT |
| Omission evidence — exact reasons/IDs, bytewise ordering, and `expected = measured + omitted + excluded` | `typescript_missing_evidence_is_partial_with_machine_readable_reasons` asserts both complete IDs, reasons, order, counts `3/1/2/0`, and arithmetic | COMPLIANT |
| Result schema/determinism — profile/schema and timestamp-masked canonical output are stable under reordered inputs | `typescript_vector_emits_role_provenance_and_stable_golden` and `typescript_reordered_inputs_are_timestamp_masked_identical` | COMPLIANT |
| CLI outcomes — complete, partial, incompatible, invalid, unsupported, missing-input, and CLI-error codes/output behavior remain stable | Existing `cli.rs` outcome and output tests plus the new malformed-source test; focused CLI suite | COMPLIANT |

**Compliance summary**: 12/12 delta-spec scenarios compliant. Business behavior scenarios have passing runtime test evidence. Dependency, lockfile, and toolchain scenarios use the applicable manifest, metadata, dependency-tree, and lockfile checks.

## Correctness — Structural Evidence

| Requirement | Status | Notes |
|---|---|---|
| Coordinated OXC pins and compatible lock graph | Implemented | Six direct pins are exact `0.158.0`; lock changes are limited to the OXC resolution closure. |
| Toolchain and MSRV | Implemented | Both declarations remain `1.97.1`; verification commands used that toolchain. |
| Fatal TypeScript parse rejection | Implemented | The provider reads `ParserReturn.fatal_error` and still rejects non-empty diagnostics. |
| Callable identity compatibility | Implemented | WTF-8 surrogate units map to the previous replacement-plus-code-unit form; real U+FFFD scalars are preserved. |
| Public TypeScript/result/CLI contracts | Implemented | No schema, profile, application, or result-contract edits are present in the implementation diff; focused and conformance tests pass. |

## Coherence — Design Decisions

| Decision | Followed? | Notes |
|---|---|---|
| Upgrade the OXC family atomically | Yes | All six workspace pins and OXC lock records resolve to `0.158.0`. |
| Keep OXC adaptation inside the TypeScript provider | Yes | Changes are confined to `parser.rs` and `callable.rs`; downstream error handling is unchanged. |
| Characterize preserved behavior before production edits | Yes | `tasks.md` records passing baseline characterization and the mixed-surrogate RED/GREEN evidence; candidate-focused and workspace suites pass. |
| Preserve unrelated lockfile resolutions | Yes | The inspected diff contains OXC-family version/edge changes only. |
| Keep migration scope bounded | Yes, with worktree caveat | No public schema, golden, workflow, or canonical-spec edits are in the implementation diff. An unrelated untracked coverage JSON is present and was not modified. |

## TDD Compliance Audit

| Metric | Status |
|---|---|
| TDD applicability | Behavior-preserving compatibility migration; baseline and candidate validation apply. |
| Baseline and candidate test evidence | Confirmed in `tasks.md`; baseline characterization passed on OXC `0.147.0`, and focused/current workspace suites passed on `0.158.0`. |
| Mixed-surrogate regression RED → GREEN | Confirmed in `tasks.md`: the first adapter produced an extra replacement character; removing the global surrogate guard made the exact mixed-key identity pass. |
| Behavior-changing TDD cycle | Not applicable; the intended public behavior is unchanged. The OXC API compile mismatch was not treated as behavioral RED. |
| Required TDD evidence recorded | Yes; recorded in `tasks.md`. No separate `apply-progress.md` is present. |

## Deviations, Warnings, and Risks

**Critical**: None.

**Warnings**:

- No `.agents/sdd/quality-runner.json` exists. Manual commands passed, but deterministic runner enforcement is unavailable.
- `fixtures/typescript/vitest/coverage/coverage-final.json` is untracked and outside this migration's planned file scope. It contains Vitest coverage data; it was not changed by this verifier and is left untouched for its owner to assess.
- The tracked `openspec/` deletions and untracked `.agents/sdd/` copies reflect the requested OpenSpec migration. Init recorded historical byte-equality, and the canonical TypeScript spec was independently compared to its historical `HEAD:openspec/` file. This is not a code defect.
- `state.yaml` still records `current_phase: apply` and `next: verify`. It was not changed because this verification was authorized to write only `verify-report.md`; the orchestrator must update phase state before relying on it for continuation.
- Acceptance QA was not run in this verification phase; `qa-report.md` is not present yet.

**Blockers**: None for technical verification. Archiving remains gated on the separate `sdd-qa` phase and the required orchestrator state update.

## Verdict

**PASS WITH WARNINGS** — Every delta-spec scenario is supported by passing tests or applicable artifact checks. The warnings concern runner configuration and worktree/orchestration state, not an observed implementation defect.

**Next recommended**: Run `sdd-qa`, then have the orchestrator advance `state.yaml` without changing the implementation or canonical spec.