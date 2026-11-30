# Acceptance QA Report: agent-harness-cli-integration

## Identity

- Change: `agent-harness-cli-integration`
- Mode: openspec
- QA phase: Independent acceptance QA; inline fallback because the dedicated `sdd-qa` agent was unavailable
- Date: 2026-11-30

## Sources of Truth

- Proposal: `.agents/sdd/changes/agent-harness-cli-integration/proposal.md`
- Specifications: `.agents/sdd/changes/agent-harness-cli-integration/specs/agent-harness-cli/spec.md`
- Design: `.agents/sdd/changes/agent-harness-cli-integration/design.md`
- Tasks: `.agents/sdd/changes/agent-harness-cli-integration/tasks.md`
- Technical verification: `.agents/sdd/changes/agent-harness-cli-integration/verify-report.md`
- State: `.agents/sdd/changes/agent-harness-cli-integration/state.yaml`
- Project configuration: `.agents/sdd/config.yaml`
- Consumer and CI targets: `examples/agent-harness/README.md`, `tests/agent_harness_smoke.py`, `.github/workflows/ci.yml`

## Target and Environment

- Target: Local `target/debug/codegauge` CLI, checked-in JaCoCo and Vitest fixtures, consumer README, and CI quality-job workflow.
- Environment: macOS worktree; Python 3; local CodeGauge executable; `actionlint` available.
- Credentials/permissions: No credentials or network access required. Local repository read/execute access was sufficient.
- Limitations: No Agent Harness runtime was available or needed for this CodeGauge-side contract. The smoke test does not safely force an internal error (exit `10`). The recorded hosted CI run was not re-run or queried; its result and PR head are taken from `verify-report.md`.

## Capability Inventory

| Capability | Availability | Selected? | Rationale / rejection reason |
|---|---|---|---|
| Local CodeGauge CLI | available | selected | Observable result/error JSON, exit status, provenance, and stream behavior. |
| Python standard-library smoke and README checks | available | selected | Required offline acceptance checks; both commands ran locally. |
| `actionlint` | available | selected | Validates the target CI workflow; requested command ran locally. |
| Hosted GitHub Actions run | available as recorded evidence | not selected for re-execution | `verify-report.md` records run `46381977435` passing all three jobs for PR #122 at head `1f1e110`; no remote state was queried or changed. |
| Deterministic QA runner | unavailable | no; optional fallback used | No `.agents/sdd/quality-runner.json` or runner envelope is present; direct local checks are recorded, without deterministic runner enforcement. |
| Browser/UI automation | rejected | no | The target is a CLI and documentation, not a browser interface. |
| Registry/network or credentials | rejected | no | The integration is designed to use a local binary and checked-in fixtures offline. |

## Scenario Matrix

| ID | Capability | Acceptance scenario | Result | Evidence or reason |
|---|---|---|---|---|
| QA-01 | Local CLI + smoke | Discover the CLI version and exactly the supported profiles, with exit `0` and no discovery diagnostics. | PASS | `python3 tests/agent_harness_smoke.py` printed `AGENT HARNESS SMOKE: PASS`. The smoke checks exact version/profile stdout and empty discovery stderr. |
| QA-02 | Local CLI + smoke | Analyze explicit JaCoCo `coverage` input as a complete `codegauge-result/v1` result with exit `0`. | PASS | Smoke passed. It checks the result schema, profile, `COMPLETE` status, required fields, tool version, and expected symbol. |
| QA-03 | Local CLI + smoke | Analyze explicit TypeScript coverage/source inputs as `codegauge-result/v2`, `PARTIAL`, exit `6`, and the expected evidence counts/reasons. | PASS | Smoke passed with expected/measured/omitted/excluded counts `3/1/2/0` and both fixture omission reasons. |
| QA-04 | Local CLI | Reject an unsupported profile with structured `codegauge-error/v1`, code `UNSUPPORTED_PROFILE`, and exit `4`. | PASS | Direct invocation returned exit `4` and the expected JSON error document. The smoke script itself does not invoke this case. |
| QA-05 | Local CLI + smoke | Return a structured missing-path error with `INPUT_NOT_FOUND` and exit `3`. | PASS | Smoke passed; it parses the error JSON from stdout and confirms diagnostics on stderr. |
| QA-06 | Local CLI + smoke | Return a structured malformed-input error with `INVALID_INPUT` and exit `5`. | PASS | Smoke passed using the checked-in malformed JaCoCo fixture; it checks `codegauge-error/v1`, required fields, and stderr diagnostics. |
| QA-07 | Local CLI + smoke | Keep result/error JSON on stdout and diagnostics on stderr. | PASS | Smoke captures streams separately, parses JSON from stdout, requires stderr for malformed/missing-input errors, and checks discovery stderr is empty. |
| QA-08 | Local CLI + smoke | Preserve exact-byte SHA-256 values for primary and role-tagged inputs. | PASS | Smoke hashes input bytes and matches primary path/digest plus each role/path/digest; it checks role-tagged digests are lowercase SHA-256. |
| QA-09 | Local CLI + smoke | Keep identical-input repeated results stable while masking only `provenance.analysis_timestamp`. | PASS | Smoke repeats TypeScript analysis, requires exactly one timestamp match, and compares stdout after replacing only that value. All other output remains compared. |
| QA-10 | README checks | Document explicit local binary setup, input roles, result/error schemas, exit meanings, exit-`6` ambiguity, stream separation, and provenance. | PASS | `python3 tests/readme_checks.py` printed `README CHECKS: PASS`; direct README inspection confirms these distinctions and that `PARTIAL` is not a pass. |
| QA-11 | README checks | Show separate before/after analyses with the same binary/profile and leave comparison/policy to Agent Harness. | PASS | README provides separate commands, requires matching instrumenter version/settings, and retains distinct result provenance. README checks passed. |
| QA-12 | CI workflow + recorded hosted run | Build the local CLI before the smoke test and pass the binary through `CODEGAUGE_BIN`. | PASS | `.github/workflows/ci.yml` orders the locked CLI build before smoke and sets `CODEGAUGE_BIN=target/debug/codegauge`. `actionlint .github/workflows/ci.yml` passed; `verify-report.md` records hosted run `46381977435` passing all three jobs for PR #122 at head `1f1e110`. |
| QA-13 | Local CLI / smoke limitation | Produce an internal-error document and exit `10` through a safe, deterministic smoke scenario. | NOT TESTED | No safe trigger is available in the smoke target. `verify-report.md` covers the error-to-exit-`10` mapping but no runtime `INTERNAL_ERROR` document was emitted. This remains a non-blocking warning, not an observed product failure. |

## Untested Scope

- Scope: Runtime emission of an internal-error document with exit `10`.
- Reason: The smoke test has no safe, deterministic way to force an internal failure. Static mapping evidence does not establish runtime document behavior.
- Re-run prerequisite: Add or provide a safe fault-injection seam or controlled fixture that can exercise the internal-error path without destabilizing the environment.

## Findings

| ID | Severity | Scenario / location | Evidence | Status |
|---|---|---|---|---|
| QA-W1 | P2 | QA-13, internal-error path | Exit mapping is recorded, but no safe runtime trigger validates the exit-`10` error document. | Open; non-blocking test limitation |

## Verdict

`PASS WITH WARNINGS`

### Rationale

The recorded local checks passed: the Agent Harness smoke test, README checks, and workflow lint. The smoke exercises exit codes `0`, `3`, `5`, and `6`; a direct CLI check confirmed exit `4`. Observable schema, evidence, stream, digest, and timestamp-mask assertions passed. The workflow builds the local binary before smoke, and `verify-report.md` records hosted run `46381977435` passing all three jobs for PR #122 at head `1f1e110`. Tasks are complete (`12/12`) and all acceptance items are checked (`4/4`); `state.yaml` is current at `qa`, with `archive` next. Exit `10` remains the only untested runtime scenario and is recorded as a warning. The optional deterministic runner was unavailable, so the recorded checks used the fallback mode without deterministic runner enforcement.

## Limitations and Handoff

- QA does not fix code.
- Product acceptance is based on the local CLI and documentation evidence above; no Agent Harness-side runtime behavior is claimed.
- The exit-`10` runtime path needs a safe test trigger before that scenario can be marked tested.
- `tasks.md` records `12/12` tasks and `4/4` acceptance items checked; `state.yaml` is at `current_phase: qa`, `next: archive`. Neither file was changed. Full build/test and other verification results remain in `verify-report.md` and were not rerun for this report update. No remote state was queried or changed.
- No merge, release, or publication approval is implied.
- Follow-up for implementation: None indicated by the observed acceptance scenarios; retain the exit-`10` testing limitation for a future safe test seam.