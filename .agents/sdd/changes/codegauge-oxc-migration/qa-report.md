# Acceptance QA Report: codegauge-oxc-migration

## Identity

- Change: `codegauge-oxc-migration`
- Mode: openspec
- QA phase: Independent acceptance QA; senior-dev fallback because the dedicated `sdd-qa` agent was unavailable
- Date: 2026-11-28

## Sources of Truth

- Proposal: `.agents/sdd/changes/codegauge-oxc-migration/proposal.md`
- Specifications: `.agents/sdd/changes/codegauge-oxc-migration/specs/typescript-oxc-jvm-jacoco/spec.md`; canonical behavior references the existing TypeScript OXC/JVM/Jacoco spec
- Design: `.agents/sdd/changes/codegauge-oxc-migration/design.md`
- Tasks: `.agents/sdd/changes/codegauge-oxc-migration/tasks.md`
- Technical verification: `.agents/sdd/changes/codegauge-oxc-migration/verify-report.md` (PASS WITH WARNINGS)
- State and config: `.agents/sdd/changes/codegauge-oxc-migration/state.yaml`; `.agents/sdd/config.yaml`
- Implementation diff: `Cargo.toml`, `Cargo.lock`, TypeScript provider parser/callable source and tests, and CLI tests

## Target and Environment

- Target: Local CodeGauge CLI and TypeScript OXC provider; Vitest Istanbul coverage fixture and TypeScript sources
- Environment: macOS; `rustc 1.97.1 (8bab26f4f 2026-07-14)` and `cargo 1.97.1 (c980f4866 2026-06-30)`; locked workspace dependencies
- Credentials/permissions: No external credentials required; local test and CLI execution available
- Limitations: Manual `fallback` execution was used. No `.agents/sdd/quality-runner.json` or deterministic quality-runner enforcement is available. Full-workspace tests, formatting, Clippy, and compiler checks were not repeated because `verify-report.md` records those completed checks; this QA run used the requested focused suites.

## Capability Inventory

| Capability | Availability | Selected? | Rationale / rejection reason |
|---|---|---|---|
| Locked Cargo acceptance tests | available | selected | Executable provider, CLI, and conformance suites directly exercise the changed Rust behavior. |
| CodeGauge CLI | available | selected | Direct `profiles` and `version` commands validate user-visible output. |
| Cargo dependency tree and manifest inspection | available | selected | Confirms exact OXC pins, resolved versions, and Rust declarations. |
| Deterministic SDD quality runner | unavailable | not selected | No `.agents/sdd/quality-runner.json`; manual fallback does not provide deterministic runner enforcement. |
| Browser, responsive, or accessibility checks | rejected | not applicable | The target is a local Rust CLI/provider with no browser interface. |
| Remote API or credentialed checks | rejected | not applicable | The acceptance target and fixtures are local; no remote service is required. |

## Scenario Matrix

| ID | Capability | Acceptance scenario | Result | Evidence or reason |
|---|---|---|---|---|
| A01 | Manifest and Cargo dependency tree | All six direct OXC crates resolve together at exact `0.158.0`. | PASS | `Cargo.toml` pins `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to `=0.158.0`. `cargo +1.97.1 tree --locked -p codegauge-provider-typescript --depth 1` lists each at `0.158.0`. `tasks.md` records candidate registry metadata as non-yanked with `rust_version=1.97.0`. |
| A02 | Lockfile review and technical verification evidence | Candidate lock resolution includes OXC-required changes without unrelated resolution drift. | PASS | Reviewed the `Cargo.lock` implementation diff. `verify-report.md` records the baseline/candidate comparison and reports changes limited to the OXC family and required edges, including the `dragonbox_ecma`/`owo-colors` removals and `zmij_ecma` addition. |
| A03 | Toolchain inspection and Cargo execution | Rust toolchain and workspace MSRV remain `1.97.1`. | PASS | `rust-toolchain.toml` sets `channel = "1.97.1"`; `Cargo.toml` sets workspace `rust-version = "1.97.1"`; the focused test and CLI commands ran with `+1.97.1`. |
| A04 | Provider tests | Fatal/malformed TypeScript is rejected as a parse error with diagnostics and the existing display prefix. | PASS | `parse_source_rejects_syntax_errors_with_diagnostics` passed in `cargo +1.97.1 test --locked -p codegauge-provider-typescript -p codegauge-cli -p codegauge-conformance`. |
| A05 | CLI integration test | Fatal source input remains `INVALID_INPUT`, uses `codegauge-error/v1`, and exits `5`, not a partial result. | PASS | `typescript_malformed_source_remains_invalid_input` passed; assertions cover exit code `5`, error schema, and error code. |
| A06 | Direct CLI execution | `profiles` and `version` retain their exact user-visible output. | PASS | `cargo +1.97.1 run --locked -p codegauge-cli -- profiles` printed `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`; `version` printed `codegauge 0.3.0`. Both commands exited `0`. |
| A07 | Provider tests and implementation diff | Callable kinds, names, UTF-8 byte spans, deterministic order, and property-key identities remain stable, including a mixed lone-surrogate/U+FFFD key. | PASS | `property_key_name` adapts OXC WTF-8 characters by preserving Unicode scalars and encoding lone surrogates as U+FFFD plus the four-digit code unit. `discovers_callable_kinds_with_normalized_paths_and_unique_span_ids`, `callable_spans_are_utf8_byte_ranges`, and `property_key_callables_keep_baseline_names_and_spans` passed. The mixed key identity is `typescript:src/keys.ts#mixed\u{fffd}d800\u{fffd}@84-108`; the real U+FFFD scalars remain unchanged. |
| A08 | Provider tests | Classic McCabe complexity rules and nested-callable boundaries remain stable. | PASS | `calculates_classic_mccabe_and_excludes_nested_callable_bodies` passed. |
| A09 | Provider and conformance tests | Istanbul statement correlation, normalized paths, UTF-16-column to UTF-8-span mapping, deepest ownership, and statement-only measurement remain stable. | PASS | `parses_istanbul_statement_counts_without_using_function_or_branch_hits`, `assigns_nested_statements_to_the_deepest_callable_only`, `correlates_normalized_paths_and_requires_one_to_one_matches`, `correlates_istanbul_utf16_columns_to_oxc_utf8_byte_spans`, and the TypeScript conformance vectors passed. |
| A10 | CLI integration test | Both omission reasons use their exact IDs and bytewise order; evidence remains `expected=3`, `measured=1`, `omitted=2`, `excluded=0`. | PASS | `typescript_missing_evidence_is_partial_with_machine_readable_reasons` passed against the checked-in normalized Vitest fixture. It asserts `typescript:fixtures/typescript/vitest/src/covered.ts#empty@55-80` (`no-owned-statements`) followed by `typescript:fixtures/typescript/vitest/src/omitted.ts#omitted@7-49` (`coverage-file-missing`) and the evidence arithmetic. |
| A11 | Conformance tests | Result schema, TypeScript golden output, and reordered-input determinism remain stable. | PASS | `typescript_vector_emits_role_provenance_and_stable_golden`, `golden_order_summary_digest_and_numbers_are_stable_except_timestamp`, and `typescript_reordered_inputs_are_timestamp_masked_identical` passed. |
| A12 | CLI and conformance tests | Existing CLI outcome and schema behavior remains stable. | PASS | The focused CLI suite passed its supported-profile, invalid-input, missing-input, unsupported-profile, partial-result, and output tests; conformance schema and golden tests passed. |

## Untested Scope

- Scope: The separate pre-existing untracked `fixtures/typescript/vitest/coverage/coverage-final.json` generated output with absolute paths was not independently replayed through the CLI.
- Reason: Acceptance exercised the checked-in normalized Vitest `coverage-final.json` through the CLI omission scenario, and the user requested a direct CLI check for `profiles`/`version` or the Vitest result; direct `profiles` and `version` checks were run. The separate generated file was preserved and not modified.
- Re-run prerequisite: None for the specified acceptance scenarios. If raw generated-output ingestion is separately required, run a read-only CLI analysis using that file and matching declared source paths.

## Findings

| ID | Severity | Scenario / location | Evidence | Status |
|---|---|---|---|---|
| Q1 | P3 | Deterministic quality-runner enforcement | No `.agents/sdd/quality-runner.json` exists; manual `fallback` execution was used. Focused commands passed, but runner enforcement is unavailable. | Non-blocking warning |
| Q2 | P3 | Separate generated Vitest coverage output | `fixtures/typescript/vitest/coverage/coverage-final.json` is pre-existing and untracked; it was not independently replayed and was left untouched. The normalized checked-in coverage fixture passed through the CLI test. | Non-blocking limitation |

## Verdict

`PASS WITH WARNINGS`

### Rationale

All specified acceptance scenarios have auditable evidence. The focused provider, CLI, and conformance suites provide executable evidence for the behavior scenarios and passed 40 tests with no failures; dependency, lockfile, and toolchain scenarios also have direct manifest, tree, and environment evidence. Direct CLI profile/version output and all six locked OXC resolutions were confirmed. The warnings are limited to absent deterministic runner enforcement and the separate generated coverage artifact not being independently replayed; neither is an observed implementation failure.

## Limitations and Handoff

- QA does not fix code.
- Product acceptance is supported by the local CLI/provider target and observable test/CLI evidence; no remote or browser behavior is claimed.
- Manual `fallback` execution was used; deterministic runner enforcement is not claimed.
- The pre-existing `.agents/rpi/plan/tasks/codegauge-p0-revival.md` and `fixtures/typescript/vitest/coverage/coverage-final.json` remain untouched. Existing implementation and migration changes remain intact.
- Follow-up for implementation: None. The orchestrator may proceed with its state/phase handoff; do not infer a state-file update from this report.