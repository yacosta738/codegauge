# Acceptance QA Report: codegauge-quick-xml-042

## Identity

- Change: `codegauge-quick-xml-042`
- Mode: `openspec`
- QA phase: `qa` (inline fallback; dedicated `sdd-qa` executor unavailable)
- Date: 2026-11-29
- Execution mode: `fallback` (direct Cargo and CLI execution; no standalone QA runner)

## Sources of Truth

- Proposal: `.agents/sdd/changes/codegauge-quick-xml-042/proposal.md`
- Specifications: `.agents/sdd/changes/codegauge-quick-xml-042/specs/typescript-oxc-jvm-jacoco/spec.md`
- Design: `.agents/sdd/changes/codegauge-quick-xml-042/design.md`
- Tasks: `.agents/sdd/changes/codegauge-quick-xml-042/tasks.md`
- Technical verification: `.agents/sdd/changes/codegauge-quick-xml-042/verify-report.md`
- State: `.agents/sdd/changes/codegauge-quick-xml-042/state.yaml`
- Configuration: `.agents/sdd/config.yaml`

## Target and Environment

- Target: CodeGauge CLI (`codegauge-cli`), analyzing the official JaCoCo fixture and Kover `useJacoco()` fixture with `jvm-jacoco-v1`.
- Environment: macOS workspace; Rust/Cargo `1.97.1`; local fixture and local Cargo execution.
- Credentials/permissions: No credentials required. No remote writes were made.
- State observation: `state.yaml` says `current_phase: verify`, `next: qa`; this QA report does not modify the state.
- Limitations: The standalone QA runner is unavailable. The broader workspace, formatting, Clippy, check, metadata, Python, dependency-tree, and diff checks were not repeated; their results remain recorded in `verify-report.md`.

## Capability Inventory

| Capability | Availability | Selected? | Rationale / rejection reason |
|---|---|---|---|
| Focused Rust provider and conformance tests | available | Yes | Runs the requested provider and output-contract suites. |
| CodeGauge CLI with official JaCoCo fixture | available | Yes | Confirms observable output for the exact JaCoCo DTD and expected methods. |
| CodeGauge CLI with Kover `useJacoco()` fixture | available | Yes | Exercises the real checked-in producer-generated report through the requested JVM profile. |
| Fixture provenance and checksum inspection | available | Yes | Confirms README provenance, documented `<sessioninfo>` omission, and fixture SHA-256. |
| Standalone QA runner | unavailable | No | No standalone acceptance runner is configured; direct execution uses `fallback` mode and is not deterministic runner enforcement. |
| Browser, responsive, accessibility, and locale checks | rejected | No | The target is a local Rust CLI with no browser interface or locale-dependent surface. |

## Scenario Matrix

| ID | Capability | Acceptance scenario | Result | Evidence or reason |
|---|---|---|---|---|
| QA-01 | CodeGauge CLI with official JaCoCo fixture | Analyze the official report with its exact JaCoCo DOCTYPE and confirm schema, profile, status, identities, and metrics. | PASS | Ran the CLI directly with `cargo +1.97.1 run --locked -p codegauge-cli --quiet -- analyze --profile jvm-jacoco-v1 --input coverage=fixtures/jacoco/official-report.xml --format json`; `jq -e` returned `true` (exit 0) for `codegauge-result/v1`, `jvm-jacoco-v1`, `COMPLETE`, two symbols, `java:com/acme/Fixture#<init>()V` (complexity 1, instructions 3/3), and `java:com/acme/Fixture#covered()I` (complexity 1, instructions 2/2). The input contains the allowlisted `report PUBLIC "-//JACOCO//DTD Report 1.1//EN" "report.dtd"`. |
| QA-02 | CodeGauge CLI with Kover fixture and provenance | Analyze real Kover `useJacoco()` output as JVM JaCoCo and confirm schema, profile, status, exact identities, and metrics. | PASS | Ran the same CLI command against `fixtures/kover/usejacoco-report.xml`; `jq -e` returned `true` (exit 0) for `codegauge-result/v1`, `jvm-jacoco-v1`, `COMPLETE`, three symbols, and `java:fixture/Sample#<init>()V` (complexity 1, instructions 3/3), `java:fixture/Sample#branch(Z)I` (complexity 2, instructions 6/6), and `java:fixture/Sample#simple()I` (complexity 1, instructions 2/2). All use `jacoco-cyclomatic` and `jacoco-instruction` semantics. `fixtures/kover/README.md` records Gradle `9.1.0`, Kotlin JVM `2.2.0`, Kover `0.9.11`, and `useJacoco("0.8.14")`, and states only volatile `<sessioninfo>` was removed; `shasum -a 256` returned `70645d90e96935031ee6265b489f9fdc06f63bcb4bf19f0eff0290bd372796ac`. |
| QA-03 | Focused provider and conformance test suites | Preserve parser-event rejection/acceptance behavior and the existing result contract under the dependency migration. | PASS | Fresh run of `cargo +1.97.1 test --locked -p codegauge-provider-jacoco -p codegauge-conformance --quiet` exited 0: provider 15/15 and conformance 12/12 passed, with 0 failures. |
| QA-04 | Focused provider test suite | Keep native Kover XML without `COMPLEXITY` incompatible with `jvm-jacoco-v1`; do not infer complexity from other counters. | PASS | The provider suite passed; `verify-report.md` records the focused `native_kover_without_complexity_is_incompatible` scenario asserting `INCOMPATIBLE_MEASUREMENTS`. |

## Untested Scope

- Scope: No requested acceptance scenario remains untested. The Kover `useJacoco()` scenario was exercised directly using the producer-generated checked-in fixture.
- Reason: Not applicable to the acceptance scenarios. Broader workspace and quality gates were not rerun because they are recorded in `verify-report.md` and were explicitly out of the requested repeat scope.
- Re-run prerequisite: None for the direct acceptance scenarios. Rerun the broader verification gates if repository changes make the recorded evidence stale.

## Findings

| ID | Severity | Scenario / location | Evidence | Status |
|---|---|---|---|---|
| QA-F01 | P2 | Standalone acceptance runner | No standalone QA runner is configured. The focused Cargo tests and both CLI scenarios ran directly in `fallback` mode. | Open, non-blocking optional-runner warning. |

## Verdict

`PASS WITH WARNINGS`

### Rationale

The requested focused tests passed. Direct CLI assertions confirmed the expected schema, JVM profile, complete status, identities, and metrics for both the official JaCoCo fixture and actual Kover `useJacoco()` fixture. All requested acceptance scenarios have observable evidence; the only warning is that direct execution used `fallback` mode because no standalone acceptance runner is configured.

## Limitations and Handoff

- QA does not fix code.
- Product acceptance is not claimed without a target and observable evidence.
- Follow-up for implementation: None. The Kover scenario passed with producer-backed fixture evidence. Keep the optional standalone-runner warning visible; direct execution does not provide deterministic runner enforcement.
- Phase handoff: `state.yaml` remains `verify` → `qa`; this QA action changes only this report and does not update phase state.
- Skill resolution: `sdd-qa` and `verification-before-completion` were read; the dedicated `sdd-qa` executor was unavailable, so this is a documented inline fallback rather than a dedicated-agent run.