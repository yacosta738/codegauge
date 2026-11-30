# Design: Agent Harness CLI Integration Readiness

## Technical Approach

Implement the proposal as a CodeGauge-side consumer example and an offline CLI smoke test. Keep the existing CLI and result contracts unchanged. The example uses an explicitly built or supplied `CODEGAUGE_BIN`, discovers its version and profiles at runtime, and passes explicit profile and input-role arguments. The smoke test invokes that same kind of local executable against checked-in JaCoCo and normalized Vitest fixtures, then validates the result and error contracts with Python's standard library.

The design follows the `agent-harness-cli` delta specification and the existing canonical CLI/profile specifications. CodeGauge continues to analyze each artifact independently. Agent Harness owns comparison and policy decisions. The checked-in fixtures are separate contract cases, not a base/candidate pair.

This document defines the planned implementation files below. The current design phase writes only this `design.md`; it does not change source, tests, workflows, product documentation, task files, or state files.

## Architecture Decisions

### Decision: Use direct invocation of an explicit local binary

**Choice**: Build the CLI with `cargo build --locked -p codegauge-cli` or accept a caller-provided `CODEGAUGE_BIN`. The example and smoke test invoke that binary directly and never assume a public package is available.

**Alternatives considered**: Download a release or install the npm wrapper; add an MCP server around analysis.

**Rationale**: Release and registry availability are not established. A local binary ensures the example and CI exercise the current CodeGauge checkout without adding an install, publish, network, credential, or version-resolution dependency. The existing Agent Harness shell path supports this contract. An MCP server would duplicate the CLI's discovery, input, and error contracts without a demonstrated host limitation or measurable benefit; no CodeGauge MCP server is added.

### Decision: Keep measurement separate from comparison and policy

**Choice**: Show independent base and candidate analyses using the same `CODEGAUGE_BIN`, profile, and instrumentation version/settings. Agent Harness compares the resulting documents and applies its own policy. CodeGauge only measures each declared artifact; this integration adds no comparison command, thresholds, pass/fail behavior, or LLM behavior.

**Alternatives considered**: Add before/after comparison or acceptance behavior to CodeGauge, or treat a partial result as a pass.

**Rationale**: The CLI already emits measurements and structured evidence. A separate consumer-owned comparison preserves CodeGauge's product boundary and prevents a partial result from becoming an implicit acceptance decision. Distinct base and candidate provenance must remain intact because their paths and digests are expected to differ.

### Decision: Use standard-library smoke checks and retain Rust as the full schema validator

**Choice**: Implement `tests/agent_harness_smoke.py` with Python standard-library `subprocess`, `tempfile`, `json`, `hashlib`, and path/environment utilities. Assert schema identifiers and the required fields used by each smoke scenario. Keep the existing Rust conformance tests as the full generated-schema validation.

**Alternatives considered**: Add a Python JSON Schema dependency, duplicate the full schema validator in Python, or rely only on existing Rust tests without exercising the consumer invocation.

**Rationale**: A small consumer-level check exercises the actual executable, process status, stdout/stderr separation, and exact fixture paths without another dependency. The Python checks are intentionally limited to schema IDs and relevant fields; the Rust conformance suite remains authoritative for full schema compatibility.

### Decision: Run the smoke test in the existing CI quality job

**Choice**: In `.github/workflows/ci.yml`, build `codegauge-cli` after Rust 1.97.1 is installed, set `CODEGAUGE_BIN` to the resulting `target/debug/codegauge`, and invoke the smoke test from the repository root.

**Alternatives considered**: Add a new job or matrix, use a published binary, or add the smoke command to a release workflow.

**Rationale**: The existing quality job already installs the pinned Rust toolchain and builds/tests the workspace. An explicit local build guarantees the expected executable path. The smoke test adds no package installation, registry access, credentials, publishing, or new runner. The existing `cargo test --workspace --locked` likely leaves most build work cached, so the extra build should be incremental; it remains within the existing 20-minute job limit and does not create a new CI job or matrix.

## Data Flow

```text
Developer / Agent Harness
  ├─ build or supply local binary ──→ CODEGAUGE_BIN
  ├─ version / profiles ────────────→ stdout discovery text
  └─ explicit profile + input paths → CodeGauge CLI
                                        ├─ result/error JSON → stdout
                                        ├─ diagnostics ──────→ stderr
                                        └─ process status ───→ caller
  Agent Harness retains both results and owns comparison/policy

CI quality job
  └─ Rust 1.97.1 → cargo build → CODEGAUGE_BIN
                                  └─ Python smoke + checked-in fixtures
                                       ├─ JSON/status/stream assertions
                                       ├─ exact-byte SHA-256 assertions
                                       └─ repeat-run comparison (timestamp masked)
```

For `jvm-jacoco-v1`, the caller supplies exactly one `coverage` input and expects `codegauge-result/v1`. For `typescript-oxc-istanbul-v2`, the caller supplies one `coverage` input and one or more `source` inputs and expects `codegauge-result/v2`. Every analysis uses `--format json`; neither profile nor input roles are inferred.

## Interfaces / Contracts

### Local executable

- `CODEGAUGE_BIN` is an explicit path to an executable. The smoke test fails clearly if the variable is missing or the path is not executable; it does not fall back to downloading or searching a registry.
- The example shows `cargo build --locked -p codegauge-cli`, then sets `CODEGAUGE_BIN` to the local `codegauge` binary. It also permits a consumer to supply a separately built local binary.
- `version` and `profiles` are invoked explicitly. The supported list is exactly `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`; the version reported by the binary is matched to result `tool.name` and `tool.version`.

### Smoke scenarios and assertions

1. **Discovery**: `version` and `profiles` exit `0`; stdout reports the tool version and exactly the supported profiles; discovery diagnostics do not appear on stderr.
2. **JaCoCo complete result**: Analyze `fixtures/jacoco/official-report.xml` with `jvm-jacoco-v1`, explicit `coverage=...`, and `--format json`. Require exit `0`, schema `codegauge-result/v1`, status `COMPLETE`, and the required result fields (`schema`, `tool`, `profile`, `analysis`, `summary`, `symbols`, and `provenance`).
3. **Vitest partial result**: Analyze `fixtures/typescript/vitest/coverage-final.json` and the declared `covered.ts` and `omitted.ts` sources using `typescript-oxc-istanbul-v2`. Require exit `6`, schema `codegauge-result/v2`, status `PARTIAL`, and evidence counts `expected=3`, `measured=1`, `omitted=2`, `excluded=0`, with the reasons `coverage-file-missing` and `no-owned-statements`. Check the required result/evidence fields, including each omission's `symbol_id` and `reason`.
4. **Malformed TypeScript**: Within a `tempfile.TemporaryDirectory`, create syntactically malformed TypeScript and the minimal matching Istanbul JSON input. Require stdout to parse as a `codegauge-error/v1` document with required `schema`, `tool`, `code`, `message`, and `details` fields, error code `INVALID_INPUT`, and exit `5`.
5. **Missing input path**: Invoke JaCoCo analysis with a temporary path that does not exist. Require `codegauge-error/v1`, error code `INPUT_NOT_FOUND`, and exit `3`, as specified by the delta contract.
6. **Provenance and repeatability**: For each successful result scenario, calculate SHA-256 from the exact bytes of the coverage and source files. Match `provenance.input` and every role-tagged entry in `provenance.inputs` by role, normalized path, and lowercase digest. Repeat analyses with the same binary/profile/inputs, parse both outputs as JSON, mask only `provenance.analysis_timestamp`, and require the remaining documents to be equal.
7. **Stream boundaries**: Capture stdout, stderr, and status separately for every invocation. Parse result/error JSON from stdout so diagnostics cannot contaminate the document; keep CLI diagnostics on stderr. Do not require analysis stderr to be empty because valid analyses may report diagnostics. Discovery output is checked independently from stderr.

The Python checks read JSON output and assert relevant structural fields; they do not implement general JSON Schema validation. Existing `codegauge-conformance` Rust tests continue to validate the full result/error schemas and remain unchanged.

### Consumer example

`examples/agent-harness/README.md` documents the local build and `CODEGAUGE_BIN` setup, version/profile discovery, one JaCoCo example, and one TypeScript example with explicit roles. Because exit `6` represents either a partial result or an incompatible-measurements error, the shell examples capture status without discarding stdout, then inspect the JSON schema and status/error code. They explain that `PARTIAL` is incomplete evidence, not a pass.

The base/candidate example runs two separate commands with the same binary and profile and requires matching instrumenter version/settings for the generated artifacts. It retains each output's own provenance and assigns all comparison and acceptance policy to Agent Harness. It does not present the JaCoCo and Vitest smoke fixtures as a comparison pair. The README states that no public install path is assumed and that no Agent Harness repository changes are part of this design.

## File Changes

The rows below describe the implementation scope proposed for the next phase; this design phase itself creates or modifies only `.agents/sdd/changes/agent-harness-cli-integration/design.md`.

| File | Action | Description |
|------|--------|-------------|
| `examples/agent-harness/README.md` | Create | Explain explicit local binary setup, discovery, supported profiles, JaCoCo and TypeScript calls, structured output/error interpretation, provenance, and separate base/candidate analysis with Agent Harness-owned comparison and policy. |
| `tests/agent_harness_smoke.py` | Create | Run the explicit local binary offline with standard-library subprocess/tempfile/JSON handling; check discovery, fixture results, malformed and missing-input errors, required fields/statuses/exits, digests, deterministic reruns, and stream separation. |
| `.github/workflows/ci.yml` | Modify | Add an explicit local `codegauge-cli` build and invoke the smoke test with `CODEGAUGE_BIN` in the existing quality job. |

No CodeGauge source, schema, fixture, package, release workflow, or Agent Harness repository file changes are planned. Existing Rust CLI and conformance tests remain in place.

## Testing Strategy

| Layer | What to Test | Approach |
|-------|-------------|----------|
| CLI contract | Version, profiles, complete JaCoCo result, partial TypeScript result, malformed TypeScript, missing path, statuses, schemas, and stream boundaries | Run the locally built `codegauge` executable from Python with explicit argv, captured streams, and asserted exit codes. Parse JSON only from stdout. |
| Provenance/determinism | Primary and role-tagged exact-byte SHA-256 values; repeat-run stability | Compute digests with `hashlib.sha256(path.read_bytes())`; compare parsed results after masking only `provenance.analysis_timestamp`. |
| Schema | Relevant schema IDs and fields in Python; full schema contract | Assert case-required keys and values in the smoke script; retain `cargo test --workspace --locked` and the existing Rust conformance tests for full schema validation. |
| CI integration | Local executable path and offline fixture execution | Run `cargo build --locked -p codegauge-cli`, then `CODEGAUGE_BIN=target/debug/codegauge python3 tests/agent_harness_smoke.py` in the existing quality job. |

The smoke test itself uses only the local binary, checked-in fixtures, Python standard-library modules, and temporary files. It makes no network requests and requires no credentials or package installation. CI's existing Rust toolchain/dependency setup remains as-is; this change adds no external endpoint or registry operation.

## Failure Handling

- Missing or invalid `CODEGAUGE_BIN`, absent checked-in fixtures, a subprocess launch failure, unexpected status, malformed JSON, wrong schema/status/error code, incorrect evidence, digest mismatch, or nondeterministic output fails the smoke test with a nonzero process status. The CI quality job then fails at that step.
- Use explicit argument lists rather than shell interpolation in Python. Use a temporary directory for the malformed TypeScript and missing-path cases, and clean it up with the standard library context manager.
- Do not use `check=True` for analysis calls because expected exit codes include `6`, `5`, and `3`; capture and assert each process status together with its JSON document.
- Keep stdout and stderr separately captured. A valid JSON result with exit `6` is partial only when its schema/status say so; an error document with `INCOMPATIBLE_MEASUREMENTS` is not a partial result. The README must not treat either exit `6` outcome as an automatic pass.
- Preserve input paths and hashes in before/candidate outputs. Timestamp masking applies only to repeated runs over identical inputs, never to distinct comparison inputs.

## Migration / Rollout

No migration or product rollout is required. The change adds one consumer-facing example and one local CI smoke check; it does not change CLI behavior, schemas, profiles, packages, or release processes. No change is made to the Agent Harness repository.

Rollback is limited to removing the added smoke invocation/build step from `.github/workflows/ci.yml` and deleting `examples/agent-harness/README.md` and `tests/agent_harness_smoke.py`. No registry, release, data, or schema rollback is needed.

The CI cost is one local binary build and a small set of fixture-backed subprocess calls in the existing Ubuntu quality job. The explicit `cargo build` should reuse artifacts from the workspace test build where available. There is no new runner, matrix, package installation, publishing step, credential, or release workflow; the current 20-minute job timeout remains the bound.

## Open Questions

None. The smoke contract includes both malformed TypeScript and missing-path errors because the delta specification requires both.
