# Agent Harness CLI Integration Specification

## Purpose

Define the local CodeGauge CLI contract used by Agent Harness consumers and the offline smoke coverage that protects it. The integration documents existing CodeGauge behavior; it does not change profile semantics, analysis policy, release behavior, or Agent Harness.

## Requirements

### Requirement: Explicit consumer discovery and supported profiles

The consumer documentation MUST use the explicit `codegauge version` and `codegauge profiles` commands to discover the local CLI version and supported profiles. The supported profiles MUST be limited to `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`; documentation and smoke checks MUST NOT advertise unsupported profile aliases or versions.

#### Scenario: Discover the local CLI and supported profiles

- GIVEN a locally built CodeGauge executable is available
- WHEN a consumer runs `codegauge version` and `codegauge profiles`
- THEN the version command reports the CodeGauge name and version
- AND the profiles command lists `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2` as the supported profiles

#### Scenario: Reject an unsupported profile

- GIVEN a consumer requests a profile not listed by `codegauge profiles`
- WHEN the consumer invokes analysis with that profile
- THEN CodeGauge emits a `codegauge-error/v1` document with code `UNSUPPORTED_PROFILE`
- AND the process exits with code `4`

### Requirement: Explicit profile and input declarations

Every documented analysis invocation MUST specify `--profile`, `--format json`, and each artifact with an explicit `--input ROLE=PATH` argument. Consumers MUST NOT rely on path or file-content autodetection. `jvm-jacoco-v1` requires exactly one `coverage` input. `typescript-oxc-istanbul-v2` requires exactly one `coverage` input and one or more `source` inputs. The integration MUST preserve these existing profile semantics and MUST NOT introduce other input roles.

#### Scenario: Analyze JaCoCo with an explicit coverage input

- GIVEN a valid JaCoCo report
- WHEN a consumer invokes analysis with `--profile jvm-jacoco-v1` and `--input coverage=PATH`
- THEN CodeGauge analyzes that declared report using `jvm-jacoco-v1`
- AND the result uses `codegauge-result/v1`

#### Scenario: Analyze TypeScript with explicit coverage and source inputs

- GIVEN a normalized Istanbul coverage report and one or more declared TypeScript source files
- WHEN a consumer invokes analysis with `--profile typescript-oxc-istanbul-v2`, one `coverage` input, and explicit `source` inputs
- THEN CodeGauge analyzes only the declared artifacts using `typescript-oxc-istanbul-v2`
- AND the result uses `codegauge-result/v2`

#### Scenario: Do not infer omitted inputs

- GIVEN a consumer omits a required role or provides an unknown role
- WHEN the consumer invokes analysis
- THEN CodeGauge returns a structured error instead of discovering or substituting an input

### Requirement: Structured results, errors, streams, and exit codes

Analysis MUST emit one JSON result or error document on stdout, and diagnostics MUST go to stderr. Complete results MUST use `codegauge-result/v1` for `jvm-jacoco-v1` and `codegauge-result/v2` for `typescript-oxc-istanbul-v2`. Errors MUST use `codegauge-error/v1`. Consumers MUST interpret the JSON document together with the process exit code. Exit codes MUST retain these meanings: `0` complete result; `2` CLI error; `3` missing input path; `4` unsupported profile or provider; `5` invalid input; `6` partial result or incompatible measurements; and `10` internal error.

#### Scenario: Emit a complete result

- GIVEN valid inputs produce a complete analysis
- WHEN the consumer runs the analysis command
- THEN stdout contains one result document with the profile's result schema identifier
- AND the process exits with code `0`
- AND any diagnostics are written only to stderr

#### Scenario: Distinguish partial results from incompatible-measurements errors

- GIVEN an analysis returns exit code `6`
- WHEN the consumer reads stdout
- THEN a partial analysis is identified by a `codegauge-result/v1` or `codegauge-result/v2` document whose `analysis.status` is `PARTIAL`
- AND an incompatible analysis is identified by a `codegauge-error/v1` document whose `code` is `INCOMPATIBLE_MEASUREMENTS`
- AND the consumer does not infer either outcome from exit code `6` alone

#### Scenario: Report input and CLI errors with stable codes

- GIVEN an invocation has invalid CLI arguments, a missing path, an unsupported profile, malformed input, or an internal failure
- WHEN CodeGauge rejects or fails the analysis
- THEN stdout contains a `codegauge-error/v1` document
- AND the process exits with the corresponding code `2`, `3`, `4`, `5`, or `10`

### Requirement: Partial evidence is not an acceptance decision

Consumers MUST NOT treat `PARTIAL` as a pass or as complete evidence. Consumers MUST inspect the result schema and `analysis.status`; for TypeScript v2, consumers MUST inspect `analysis.evidence`, including the `expected`, `measured`, `omitted`, `excluded`, and `omissions` fields and each omission reason. CodeGauge MUST remain a measurement tool and MUST NOT add a pass/fail decision or acceptance threshold.

#### Scenario: Interpret the normalized Vitest fixture as partial evidence

- GIVEN the normalized Vitest fixture is analyzed with its declared TypeScript source files
- WHEN the result is `PARTIAL` with exit code `6`
- THEN the result reports `expected=3`, `measured=1`, `omitted=2`, and `excluded=0`
- AND the omissions include the reasons `coverage-file-missing` and `no-owned-statements`
- AND the consumer treats the result as incomplete evidence, not as a pass

### Requirement: Input provenance and deterministic repeated analysis

Each result MUST retain the primary input path and lowercase SHA-256 digest in `provenance.input`. It MUST also retain each declared input role, path, and lowercase SHA-256 digest in `provenance.inputs`. Digests MUST be calculated from the exact input bytes. For identical binary, profile, and inputs, `provenance.analysis_timestamp` MUST be the only nondeterministic result field.

#### Scenario: Verify primary and role-tagged input digests

- GIVEN a result was produced from explicitly declared input files
- WHEN a consumer compares result provenance with the files
- THEN `provenance.input.sha256` matches the exact bytes of the primary input
- AND each role-tagged entry in `provenance.inputs` matches the exact bytes and role of its input

#### Scenario: Compare repeated runs without masking provenance

- GIVEN the same local binary, profile, and input bytes are analyzed more than once
- WHEN the consumer compares the parsed result documents
- THEN all fields match after masking only `provenance.analysis_timestamp`
- AND the consumer retains and compares all input paths and digests

### Requirement: Before-and-after analysis remains separate from comparison policy

Before and after artifacts MUST be analyzed by separate CLI invocations using the same local binary and profile. Their artifacts MUST be generated with the same instrumenter version and settings. Agent Harness MUST compare the separate outputs and apply any acceptance policy; CodeGauge MUST measure each artifact independently and MUST NOT provide comparison or policy behavior as part of this integration.

#### Scenario: Analyze a before-and-after pair

- GIVEN before and after artifacts were generated with the same instrumenter version and settings
- WHEN Agent Harness requests analysis for both artifacts
- THEN it invokes CodeGauge separately for each artifact with the same binary and profile
- AND it retains each result's distinct provenance while performing comparison and policy decisions outside CodeGauge

### Requirement: Offline local-binary smoke coverage

The integration smoke test MUST use an explicitly supplied `CODEGAUGE_BIN` and checked-in fixtures, and MUST run with Python standard-library modules only. It MUST NOT download tools, access a registry, or require credentials or network access. The smoke test MUST verify version and profile discovery; result and error schema identifiers and required fields; result statuses and TypeScript evidence counts and omission reasons; process exit codes; exact-byte primary and role-tagged digests; and repeated-run determinism after masking only `provenance.analysis_timestamp`. It MUST cover the official JaCoCo complete fixture, the normalized Vitest partial fixture, a malformed-input error, and a missing-path error.

#### Scenario: Smoke-test the complete JaCoCo fixture

- GIVEN `CODEGAUGE_BIN` identifies the local executable and the official JaCoCo fixture is present
- WHEN the smoke test analyzes the fixture with `jvm-jacoco-v1`
- THEN it verifies exit code `0`, status `COMPLETE`, schema `codegauge-result/v1`, required result fields, and the input digests
- AND the version discovered from the executable matches the result's `tool.name` and `tool.version`

#### Scenario: Smoke-test the partial TypeScript fixture

- GIVEN `CODEGAUGE_BIN` identifies the local executable and the normalized Vitest fixture and declared sources are present
- WHEN the smoke test analyzes them with `typescript-oxc-istanbul-v2`
- THEN it verifies exit code `6`, status `PARTIAL`, schema `codegauge-result/v2`, required result and evidence fields, the expected evidence counts and omission reasons, and the input digests

#### Scenario: Smoke-test structured errors

- GIVEN `CODEGAUGE_BIN` identifies the local executable
- WHEN the smoke test analyzes malformed input and a missing input path
- THEN each stdout document uses `codegauge-error/v1` and contains the required error fields
- AND malformed input reports `INVALID_INPUT` and exits with code `5`
- AND the missing path reports `INPUT_NOT_FOUND` and exits with code `3`

#### Scenario: Smoke-test stream separation and repeatability

- GIVEN the smoke test invokes discovery and repeats an analysis with identical inputs
- WHEN it captures stdout, stderr, and exit status separately
- THEN discovery output and analysis JSON are validated on stdout without diagnostic contamination
- AND the repeated parsed result documents match after masking only `provenance.analysis_timestamp`

### Requirement: CI runs the smoke test using a locally built executable

The CodeGauge CI quality job MUST build `codegauge-cli` locally and run the smoke test with `CODEGAUGE_BIN` set to that executable. The smoke test MUST not depend on a public npm release, registry access, network credentials, or changes to release workflows.

#### Scenario: Run the local smoke test in CI

- GIVEN the CI quality job has built the CodeGauge CLI
- WHEN the job runs the integration smoke test with `CODEGAUGE_BIN` set
- THEN the smoke test uses that local executable and checked-in fixtures
- AND it completes without registry credentials or network access

### Requirement: Direct shell invocation is the integration boundary

The integration documentation MUST evaluate MCP use and identify direct local shell invocation as sufficient for the current consumer contract. An MCP adapter MUST NOT be added unless a concrete shell limitation and a measurable benefit are established. The integration MUST NOT change the Agent Harness repository, introduce new thresholds or LLM behavior, change profile semantics, or change release behavior.

#### Scenario: Retain direct shell invocation when it meets the need

- GIVEN the current Agent Harness consumer can invoke the local CLI through its existing shell path
- WHEN the integration approach is evaluated
- THEN direct shell invocation remains the documented approach
- AND no MCP adapter or Agent Harness repository change is introduced without a demonstrated limitation and measurable benefit