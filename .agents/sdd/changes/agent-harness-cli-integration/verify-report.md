# Verification Report

**Change**: `agent-harness-cli-integration`
**Version**: N/A (delta specification has no version)
**Scope**: Final Stack layer: local CLI example, smoke test, and CI integration
**Date**: 2026-11-30

---

### Executive Summary

**Verdict: PASS WITH WARNINGS.** Evidence fully supports 17 of 18 specification scenarios. The internal-error scenario (exit `10`) is partial: the test suite asserts the error-to-exit-code mapping, but no analysis process was safely forced to emit the internal-error JSON document. All other profile, schema, exit-code, JaCoCo/Kover, provenance, stream, evidence-count, and timestamp-determinism checks passed.

This is a report-only verification update. The task and state tracking now reflect completion of this layer. This report does not approve merge or release.

### Completeness

`tasks.md` has all 12 of 12 implementation tasks checked, and all 4 of 4 acceptance items are checked. The RPI files for this layer record PR #122 and issue #117 as a release risk. `state.yaml` is current at `current_phase: qa`, `next: archive`.

The separately owned QA phase is represented by the current state; archive remains the next phase. This verification does not approve archive.

| Metric | Value |
|--------|-------|
| Implementation task rows | 12 total; 12 checked |
| Acceptance checklist | 4 total; 4 checked |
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

**Hosted CI**: ✅ Run [46381977435](https://github.com/yacosta738/codegauge/actions/runs/46381977435) passed all three jobs. Its head SHA `1f1e110` matches PR #122's current head. No merge or release is recorded or authorized by this report.

**Coverage**: ➖ Not configured (`.agents/sdd/config.yaml` says no coverage tool or threshold is configured).

**Runner evidence**: Warning. No `.agents/sdd/quality-runner.json` is present, so there is no deterministic runner envelope. The repository-configured Cargo test command and applicable artifact checks were run directly.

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
| Results, errors, streams, and exit mapping | ⚠️ Partial | Tests assert the mapping to exit `10`; no safe runtime trigger produced the internal-error JSON document. Other mapped outcomes are tested. |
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
| Raw TDD evidence | Not recorded; no business/product logic change required a TDD cycle in this layer. |

### Issues Found

**CRITICAL**: None.

**WARNING**:

1. The runtime internal-error JSON/exit-`10` path was not safely triggered. The mapping assertion exists, so the associated scenario remains partial rather than wholly untested.
2. There is no deterministic `.agents/sdd/quality-runner.json`; verification used the repository-configured runner and direct artifact checks.
3. Raw TDD execution evidence is not recorded. No product/business logic behavior changed in this layer, so a TDD cycle was not applicable.

**SUGGESTION**: Continue to archive only through its required quality gates. Do not infer merge or release authorization from this verification or the passing CI run.

### Verdict

**PASS WITH WARNINGS**

The local build, all 72 workspace tests, formatting, Clippy, Python bootstrap/README checks, smoke test, `actionlint`, diff check, and all three hosted CI jobs passed. Seventeen specification scenarios have full evidence; the internal-error JSON/exit-`10` runtime trigger remains partial despite the mapping assertion. Task and acceptance tracking are complete, and `state.yaml` is at `qa` with `archive` next. Missing deterministic-runner and raw TDD evidence are recorded warnings. No merge or release approval is given.