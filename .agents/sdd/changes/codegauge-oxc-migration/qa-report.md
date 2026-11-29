# Acceptance QA Report: codegauge-oxc-migration

## Identity

- Change: `codegauge-oxc-migration`
- Scope: Narrow OXC callable-identity follow-up on base `99fa1d0`
- Mode: openspec
- QA phase: Independent acceptance QA; senior-dev fallback because the dedicated `sdd-qa` agent was unavailable
- Date: 2026-11-29

## Sources of Truth

- Proposal: `.agents/sdd/changes/codegauge-oxc-migration/proposal.md`
- Delta specification: `.agents/sdd/changes/codegauge-oxc-migration/specs/typescript-oxc-jvm-jacoco/spec.md`
- Canonical specification: `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md`
- Design: `.agents/sdd/changes/codegauge-oxc-migration/design.md`
- Tasks and recorded baseline identity: `.agents/sdd/changes/codegauge-oxc-migration/tasks.md`
- Technical verification: `.agents/sdd/changes/codegauge-oxc-migration/verify-report.md` (`PASS WITH WARNINGS`)
- State: `.agents/sdd/changes/codegauge-oxc-migration/state.yaml` (`current_phase: verify`, `next: qa`)
- QA configuration: `.agents/sdd/config.yaml`
- Inspected product diff from base `99fa1d0`: `crates/codegauge-provider-typescript/src/callable.rs` and `crates/codegauge-provider-typescript/tests/typescript.rs`

## Target and Environment

- Target: Local TypeScript OXC provider and CodeGauge CLI.
- Environment: macOS; Cargo `+1.97.1`, locked dependencies, and `CARGO_TARGET_DIR=/Users/acosta/Dev/agent-swarm/codegauge/target` for executed commands.
- Credentials/permissions: No external credentials required; local tests and CLI execution were available.
- Limitations: Manual `fallback` execution was used. `.agents/sdd/quality-runner.json` is absent, so deterministic runner enforcement is unavailable. This QA reran the requested focused suites and CLI commands; workspace tests, format, Clippy, compiler check, metadata, and Python checks were not repeated because the updated `verify-report.md` records fresh passing results after the fix.
- State handling: `state.yaml` remains at `current_phase: verify`, `next: qa`; this QA changed only this report and does not advance phase state.

## Focused Runtime Evidence

Focused test command (one invocation):

```text
CARGO_TARGET_DIR=/Users/acosta/Dev/agent-swarm/codegauge/target cargo +1.97.1 test --locked -p codegauge-provider-typescript -p codegauge-cli -p codegauge-conformance --quiet
```

Exit code: `0`. Results: 40 passed, 0 failed — CLI 10; conformance 12; provider 18 (API probe 1, provider 3, TypeScript 14). Cargo also reported zero-test harnesses, all successful.

Direct CLI commands (two invocations):

```text
CARGO_TARGET_DIR=/Users/acosta/Dev/agent-swarm/codegauge/target cargo +1.97.1 run --quiet --locked -p codegauge-cli -- profiles
CARGO_TARGET_DIR=/Users/acosta/Dev/agent-swarm/codegauge/target cargo +1.97.1 run --quiet --locked -p codegauge-cli -- version
```

Both exited `0`. Exact output, in command order:

```text
jvm-jacoco-v1
typescript-oxc-istanbul-v2
codegauge 0.3.0
```

Identity evidence: `property_key_callables_keep_baseline_names_and_spans` asserts complete candidate IDs and spans. The mixed key is `typescript:src/keys.ts#mixed\u{fffd}d800\u{fffd}fffd@84-108`; each `\u{fffd}` denotes a U+FFFD scalar, and the trailing literal `fffd` is retained. The standalone key is `typescript:src/keys.ts#replacement\u{fffd}@110-134`. `tasks.md` records the same mixed identity from the OXC `0.147.0` baseline; the baseline executable was not rerun in this QA pass.

The inspected `callable.rs` condition calls `has_lone_surrogate()` once for the property key. When a decoded scalar is U+FFFD and that flag is true, the adapter appends U+FFFD followed by literal `fffd`; otherwise it preserves the scalar. Non-scalar WTF-8 units are encoded as U+FFFD plus their four-digit code unit. The diff from `99fa1d0` is limited in product code to this adapter and its provider regression assertions; no CLI, parser, dependency, or conformance code changed in this follow-up.

## Capability Inventory

| Capability | Availability | Selected? | Rationale / rejection reason |
|---|---|---|---|
| Locked Cargo provider, CLI, and conformance tests | available | selected | Executable tests directly cover the candidate behavior and adjacent contract regressions. |
| CodeGauge CLI | available | selected | `profiles` and `version` provide direct operator-visible output. |
| Provider diff and exact identity assertions | available | selected | Used to trace the acceptance vector and confirm the adapter condition; runtime assertions provide the pass evidence. |
| Technical verification report | available | selected | Provides the recorded post-fix workspace, format, Clippy, check, metadata, and Python validation evidence. |
| Deterministic SDD quality runner | unavailable | not selected | `.agents/sdd/quality-runner.json` does not exist; manual `fallback` cannot claim deterministic enforcement. |
| Browser, responsive, and accessibility checks | rejected | not applicable | The target is a Rust provider and CLI with no browser interface. |
| Remote API or credentialed checks | rejected | not applicable | The tested target and commands are local and require no remote service. |

## Scenario Matrix

| ID | Capability | Acceptance scenario | Result | Evidence or reason |
|---|---|---|---|---|
| A01 | Provider regression test | A mixed key containing a lone surrogate and genuine U+FFFD retains the baseline identity and byte span. | PASS | `property_key_callables_keep_baseline_names_and_spans` passed; exact ID is `typescript:src/keys.ts#mixed\u{fffd}d800\u{fffd}fffd@84-108`, span `84-108`. The recorded OXC `0.147.0` baseline matches. |
| A02 | Provider regression test | A standalone U+FFFD key remains unchanged when no lone surrogate is present. | PASS | The same test passed with exact ID `typescript:src/keys.ts#replacement\u{fffd}@110-134`, span `110-134`. |
| A03 | Focused Cargo suites | Provider, CLI, and conformance behavior remains passing on the candidate. | PASS | The requested command exited `0`: 40 passed, 0 failed (CLI 10; conformance 12; provider 18). |
| A04 | Direct CLI execution | The CLI reports the existing profile list. | PASS | `profiles` exited `0` and printed `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`. |
| A05 | Direct CLI execution | The CLI reports its version. | PASS | `version` exited `0` and printed `codegauge 0.3.0`. |
| A06 | Focused CLI integration tests | Fatal/malformed TypeScript remains invalid input, not a partial result. | PASS | The focused CLI suite passed; the technical verification identifies `typescript_malformed_source_remains_invalid_input` and records error code `INVALID_INPUT`, schema `codegauge-error/v1`, and exit code `5`. |

## Untested Scope

- Scope: Re-execution of the isolated OXC `0.147.0` baseline identity and the full workspace/format/Clippy/compiler/metadata/Python verification set.
- Reason: This QA reran the requested candidate acceptance suites and CLI commands only. Baseline identity evidence is recorded in `tasks.md`; the updated `verify-report.md` records fresh passing results for the broader checks after the fix.
- Re-run prerequisite: None for this narrow acceptance rerun. Re-run those checks if the recorded baseline or verification evidence changes.

## Findings

| ID | Severity | Scenario / location | Evidence | Status |
|---|---|---|---|---|
| Q1 | P3 | Deterministic quality-runner enforcement | `.agents/sdd/quality-runner.json` is absent; direct manual commands were used. | Non-blocking warning |
| Q2 | P3 | Broader verification not repeated in this QA pass | The updated `verify-report.md` records passing post-fix workspace tests, formatting, Clippy, compiler check, metadata, and Python checks; this pass ran only the requested focused suites and CLI commands. | Non-blocking limitation |

## Verdict

`PASS WITH WARNINGS`

### Rationale

All in-scope acceptance scenarios passed with observable evidence. The exact candidate mixed and standalone identities match the specified baseline behavior, the focused command passed all 40 tests, and both direct CLI commands exited `0` with the expected output. The recorded baseline and broad verification evidence remain in `tasks.md` and `verify-report.md`; the non-blocking warnings are the unavailable deterministic runner and the deliberate decision not to repeat the broader verification set during this QA rerun. No acceptance behavior failure was observed.

## Limitations and Handoff

- QA does not fix code.
- Product acceptance is supported by local provider tests and direct CLI execution; no remote or browser behavior is claimed.
- Manual `fallback` execution was used; deterministic runner enforcement is not claimed.
- No source, test, specification, task, verification, or state file was edited. Only this QA report was updated.
- `state.yaml` remains `current_phase: verify`, `next: qa`; the orchestrator may advance state after consuming this report.
- Follow-up for implementation: None. Recommend `sdd-archive` after the orchestrator records QA completion and confirms its archive gates.