# Verification Report

**Change**: `agent-harness-cli-integration`
**Version**: N/A (delta specification has no version)
**Scope**: Layer 3 local CLI example, smoke test, and CI integration
**Date**: 2026-11-29

---

### Executive Summary

**Verdict: PASS WITH WARNINGS.** Evidence fully supports 17 of 18 specification scenarios. The internal-error scenario (exit `10`) is partial: the safe test suite verifies the error-to-exit-code mapping, but no analysis process was safely forced to emit an `INTERNAL_ERROR` document. All other profile, schema, exit-code, JaCoCo/Kover, provenance, stream, evidence-count, and timestamp-determinism checks passed.

This is a report-only fallback because the dedicated `sdd-verify` agent was unavailable. No source, canonical specification, task, or state file was changed. This report does not approve merge, release, or archive.

### Completeness

`tasks.md` contains 12 numbered implementation tasks: 4 are checked and 8 remain unchecked. Evidence from the README, smoke test, CI workflow, local validation, and hosted CI supports completion of the behaviors described by all 12 tasks; the 8 unchecked entries are a task-tracking discrepancy, not an observed missing implementation. The acceptance checklist has 1 of 4 items checked, although evidence supports the other three as well. These checkboxes were not changed under the report-only scope.

The RPI plan records issue #118 and a four-layer `github-stacked-prs` delivery strategy. PR #121 is Layer 3, based on the Layer 2 branch, and remains open as a draft. The main-relative diff contains earlier stack-layer artifacts as well as Layer 3; this verification is not a review or approval of every layer. `state.yaml` remains at `current_phase: tasks`, `next: apply`; it was not changed. The separately owned QA phase has not been performed here.

| Metric | Value |
|--------|-------|
| Implementation task rows | 12 total; 4 checked; 8 unchecked |
| Acceptance checklist | 4 total; 1 checked; 3 unchecked |
| Scenarios fully evidenced | 17 / 18 |
| Scenarios partial | 1 (internal-error document/process behavior) |

### Build, Tests & Artifact Checks

**Build**: ✅ Passed

```text
cargo +1.97.1 build --locked -p codegauge-cli --bin codegauge
```

**Tests**: ✅ 72 passed / 0 failed / 0 ignored

```text
cargo test --workspace --locked
```

The run included CLI tests for exact profile/version discovery, JaCoCo results, unsupported profiles, structured exits, TypeScript inputs and partial evidence; schema/conformance checks; native Kover incompatibility; and provider tests.

**Artifact checks**: ✅ 7 passed / 0 failed

| Check | Result |
|-------|--------|
| `cargo fmt --all -- --check` | ✅ Passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ✅ Passed |
| `python3 tests/bootstrap_checks.py` | ✅ `BOOTSTRAP CHECKS: PASS` |
| `python3 tests/readme_checks.py` | ✅ `README CHECKS: PASS` |
| `CODEGAUGE_BIN=target/debug/codegauge python3 tests/agent_harness_smoke.py` | ✅ `AGENT HARNESS SMOKE: PASS` |
| `actionlint` | ✅ Passed |
| `git diff --check` | ✅ Passed |

**Hosted CI**: ✅ Run [46313458169](https://github.com/yacosta738/codegauge/actions/runs/46313458169) passed all three jobs: Rust and contract quality, npm wrapper on Ubuntu, and npm wrapper on macOS. Its head SHA `ab589ea00ca4272de31867e90064291f3b04032a` matches PR #121's current head. PR #121 remains open and draft; it is not merged.

**Coverage**: ➖ Not configured (`.agents/sdd/config.yaml` says no coverage tool or threshold is configured).

**Runner evidence**: Fallback. No `.agents/sdd/quality-runner.json` is present, so there is no standalone runner envelope. The repository-configured Cargo test command and applicable artifact checks were run directly.

### Spec Compliance Matrix

| Requirement | Scenario | Evidence / validation | Result |
|-------------|----------|-----------------------|--------|
| REQ-01 discovery | Report local version and exactly the supported profiles | `tests/agent_harness_smoke.py` discovery assertions; `cli.rs::profiles_and_version_are_exact` | ✅ COMPLIANT |
| REQ-01 discovery | Reject an unsupported profile with structured error and exit `4` | `cli.rs::analyze_emits_one_json_document_and_maps_outcomes`; `cli.rs::typescript_v1_is_unsupported` | ✅ COMPLIANT |
| REQ-02 explicit inputs | Analyze JaCoCo with explicit `coverage`, profile, and JSON format | `tests/agent_harness_smoke.py::check_jacoco`; `cli.rs::analyze_accepts_official_jacoco_report` | ✅ COMPLIANT |
| REQ-02 explicit inputs | Analyze TypeScript with explicit `coverage` and `source` inputs | `tests/agent_harness_smoke.py::check_typescript`; `cli.rs::typescript_profile_accepts_coverage_and_source_inputs` | ✅ COMPLIANT |
| REQ-02 explicit inputs | Reject omitted or unknown input roles instead of inferring them | `cli.rs::typed_input_syntax_errors_and_duplicates_are_stable`; `tests/application.rs::input_set_reports_missing_cardinality_and_undeclared_roles_deterministically` | ✅ COMPLIANT |
| REQ-03 results, streams, exits | Emit a complete versioned result with exit `0` and diagnostics separated | Smoke JaCoCo case; `cli.rs::analyze_accepts_official_jacoco_report`; smoke captures stdout/stderr separately | ✅ COMPLIANT |
| REQ-03 results, streams, exits | Distinguish partial result from incompatible-measurements error at exit `6` | `cli.rs::typescript_missing_evidence_is_partial_with_machine_readable_reasons`; `cli.rs::typescript_zero_measured_callables_remain_partial_without_crap_summary`; README exit-`6` guidance | ✅ COMPLIANT |
| REQ-03 results, streams, exits | Emit stable structured errors for CLI, missing path, unsupported profile, invalid input, and internal failure | CLI tests exercise exits `2`, `3`, `4`, and `5`; `exit_code_for_error(InternalError)` is asserted as `10`. No safe runtime trigger verified the exit-`10` error document. | ⚠️ PARTIAL |
| REQ-04 partial evidence | Treat `PARTIAL` as incomplete evidence, not acceptance | `examples/agent-harness/README.md` explicitly says `PARTIAL` is not a pass and leaves policy with Agent Harness; no policy behavior was added | ✅ COMPLIANT |
| REQ-05 provenance | Retain primary and role-tagged exact-byte SHA-256 digests | Smoke `check_provenance` hashes `read_bytes()` and compares paths, roles, and lowercase digests for JaCoCo and TypeScript | ✅ COMPLIANT |
| REQ-05 provenance | Compare repeated same-input results while masking only `analysis_timestamp` | Smoke `check_typescript` repeats identical inputs; `mask_timestamp` requires exactly one timestamp field before comparing all remaining output | ✅ COMPLIANT |
| REQ-06 comparison boundary | Analyze before/after artifacts separately with same binary/profile/instrumenter; Harness owns policy | README “Compare base and candidate in Agent Harness” shows separate commands and preserves distinct provenance | ✅ COMPLIANT |
| REQ-07 offline smoke | Smoke the official JaCoCo fixture as complete result v1 / exit `0` | `tests/agent_harness_smoke.py::check_jacoco`; `cli.rs::analyze_accepts_official_jacoco_report` | ✅ COMPLIANT |
| REQ-07 offline smoke | Smoke normalized Vitest as partial result v2 / exit `6`, counts `3/1/2/0`, both omission reasons | `tests/agent_harness_smoke.py::check_typescript`; matching CLI test asserts counts and omission IDs/reasons | ✅ COMPLIANT |
| REQ-07 offline smoke | Smoke malformed and missing-path structured errors, schemas, fields, and exits `5` / `3` | Smoke `check_malformed_jacoco` and `check_missing_input`; CLI tests also cover malformed TypeScript | ✅ COMPLIANT |
| REQ-07 offline smoke | Keep stdout/stderr separate and verify repeatability | Smoke uses `subprocess.run(..., capture_output=True)` and parses stdout independently; timestamp-only comparison passes | ✅ COMPLIANT |
| REQ-08 CI | Build local CLI before running smoke with `CODEGAUGE_BIN`, without registry credentials | `.github/workflows/ci.yml` quality job steps “Build CodeGauge CLI” then “Agent Harness CLI smoke test”; hosted run passed | ✅ COMPLIANT |
| REQ-09 shell boundary | Retain direct shell invocation; add no MCP adapter or Agent Harness repository change | README documents direct shell; PR diff is CodeGauge-side and adds no MCP adapter | ✅ COMPLIANT |

**Compliance summary**: 17/18 scenarios compliant; 1/18 partial. No scenario failed. Native Kover behavior is additionally covered by `conformance.rs::native_kover_without_complexity_is_incompatible`; the README documents the JaCoCo-compatible `useJacoco()` boundary and no Kotlin profile alias.

### Correctness (Static — Structural Evidence)

| Requirement | Status | Notes |
|------------|--------|-------|
| Discovery and supported profiles | ✅ Implemented | README and smoke identify only `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`; CLI test checks exact output. |
| Explicit profiles, formats, and role-tagged inputs | ✅ Implemented | Example and smoke pass explicit profile, `--format json`, and input roles; CLI tests reject unsupported roles and invalid cardinality. |
| Results, errors, streams, and exit mapping | ⚠️ Partial | Contract and docs cover exit `10`; safe runtime evidence stops at mapping to `10`, not an emitted internal-error document. Other mapped outcomes are tested. |
| Partial evidence and policy separation | ✅ Implemented | README distinguishes exit-`6` partial results from incompatible-measurements errors and assigns decisions to Harness. |
| Provenance and deterministic output | ✅ Implemented | Smoke verifies exact-byte hashes for all declared inputs and repeats TypeScript analysis, masking only the timestamp. |
| JaCoCo/Kover boundary | ✅ Implemented | Official JaCoCo fixture passes; conformance rejects native Kover without `COMPLEXITY`; README documents `useJacoco()` and no alias. |
| Offline consumer smoke and CI | ✅ Implemented | Standard-library script uses the supplied local binary and checked-in fixtures; CI builds before smoke in the quality job. |
| Direct shell / no MCP | ✅ Implemented | Documentation keeps shell invocation and adds no Harness-side or MCP implementation. |

### Coherence (Design)

| Decision | Followed? | Notes |
|----------|-----------|-------|
| Invoke an explicit local binary | ✅ Yes | README and CI use `CODEGAUGE_BIN`; no release/registry download path is assumed. |
| Keep measurement separate from comparison and policy | ✅ Yes | Before/after analyses are separate; result provenance is retained; no threshold or pass/fail behavior is added. |
| Use standard-library smoke checks and retain Rust as full schema authority | ✅ Yes | Python checks relevant fields; workspace schema/conformance tests pass. |
| Integrate smoke in the existing CI quality job | ✅ Yes | Workflow builds with locked Rust 1.97.1 before setting `CODEGAUGE_BIN` and running smoke. |

### TDD Compliance Audit

| Metric | Status |
|--------|--------|
| TDD applicability per task | Not applicable: this layer adds documentation, smoke coverage, and CI wiring; it changes no product/business logic. |
| RED→GREEN→REFACTOR evidence for behavior changes | N/A — no behavior implementation change. |
| Baseline and post-refactor evidence | N/A — no behavior-preserving refactor. |
| Required TDD evidence recorded before completion | N/A for this layer's non-business changes. |

### Issues Found

**CRITICAL**: None.

**WARNING**:

1. The runtime `INTERNAL_ERROR` document/process path was not safely forced. The mapping to exit `10` is covered, so the associated scenario remains partial rather than untested in all respects.
2. `tasks.md` leaves 8 implementation tasks and 3 acceptance items unchecked despite verification evidence for their requirements. `state.yaml` still identifies `tasks` as the current phase and `apply` as next. These tracking artifacts were left untouched under the explicit scope; reconcile them in the authorized follow-up.
3. There is no standalone `quality-runner.json`; verification used the repository-configured runner and direct artifact checks as a fallback.

**SUGGESTION**: Run the independent `sdd-qa` phase and reconcile task/state tracking before archive. Do not infer merge or release authorization from this verification or the passing CI run.

### Verdict

**PASS WITH WARNINGS**

The local build, all 72 workspace tests, all seven artifact checks, and all three hosted CI jobs passed. Seventeen specification scenarios have full evidence; the internal-error exit-`10` scenario remains partial. Task/state tracking and the lack of a standalone runner are recorded limitations. No release, merge, or archive approval is given.