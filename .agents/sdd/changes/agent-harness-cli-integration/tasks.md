# Tasks: Agent Harness CLI Integration Readiness

## Review Workload Forecast

| Field | Value |
|-------|-------|
| Review budget | 400 changed lines |
| Estimated workload | High overall; four reviewable layers, each below 400 lines |
| Chained PRs recommended | Yes |
| Chain strategy | github-stacked-prs |
| Work-unit balance | Four dependent layers: discovery/proposal; spec/design/tasks; README+smoke+CI; verification/QA. |

Decision needed before apply: No; the user selected `github-stacked-prs`.

Chained PRs recommended: Yes; canonical strategy `github-stacked-prs`.

400-line budget risk: Low per layer; verify exact shortstat before publishing each layer.

## Stack Layout

| Position | Trunk | Parent / Base | Branch | Scope |
|---|---|---|---|---|
| 1 | `main` | `main` | `docs/agent-harness-discovery-proposal` | RPI task, exploration, proposal, state (~285 lines) |
| 2 | `main` | Layer 1 | `docs/agent-harness-contract-design` | Delta spec, design, tasks, state (~365 changed lines) |
| 3 | `main` | Layer 2 | `feat/agent-harness-cli-smoke` | README example, smoke script, CI step (383 changed lines) |
| 4 | `main` | Layer 3 | `docs/agent-harness-verification` | Verify/QA reports, final task/state evidence (279 changed lines) |

No Stack layer may be merged without separate explicit authorization.

## Slice 1: Establish the CLI smoke inventory and baseline

- [x] 1.1 Compare the smoke contract with `crates/codegauge-cli/tests/cli.rs`, all three schemas, and official JaCoCo/normalized Vitest fixtures.
- [x] 1.2 Fix the inventory: `version`/`profiles`; JaCoCo `COMPLETE` v1/exit 0; Vitest `PARTIAL` v2/exit 6 with `3/1/2/0` and both omission reasons; malformed TypeScript `INVALID_INPUT` v1/exit 5; missing path `INPUT_NOT_FOUND`/exit 3; stdout/stderr separation; exact-byte digests; repeat-run equality masking only the timestamp.
- [x] 1.3 Existing CLI/conformance tests and the local smoke run pass. No product business logic changed; Rust conformance tests remain full-schema authority and Python checks only relevant fields.

## Slice 2: Deliver the local consumer example and offline smoke test

- [x] 2.1 Add `examples/agent-harness/README.md` with local build/setup, `version` and `profiles`, explicit roles, JSON/error/exit interpretation, provenance, and partial-evidence caveats.
- [x] 2.2 Show separate before/after commands using the same `CODEGAUGE_BIN` and profile, artifacts from the same instrumenter version/settings, and distinct provenance; Harness owns comparison/policy, CodeGauge measures.
- [x] 2.3 Add stdlib-only `tests/agent_harness_smoke.py`; use `CODEGAUGE_BIN` or default `target/debug/codegauge`, fail clearly if unavailable, and require no network/credentials.
- [x] 2.4 Assert discovery, JaCoCo v1 complete, Vitest v2 partial counts/reasons, malformed-input error v1/exit5, missing-path error v1/exit3, stdout/stderr, exit codes, and exact-byte primary/role SHA-256 values.
- [x] 2.5 Repeat the TypeScript fixture with the same binary/profile/inputs and compare JSON masking only `provenance.analysis_timestamp`; focused CLI tests and smoke pass.
- [x] 2.6 Document direct shell as sufficient and no MCP server unless a concrete measurable benefit is identified; no Agent Harness repo changes.

## Slice 3: Gate the smoke contract in CI

- [x] 3.1 In `.github/workflows/ci.yml`, build the local CLI with the locked toolchain before running the smoke test in the quality job.
- [x] 3.2 `cargo +1.97.1 build --locked -p codegauge-cli --bin codegauge`, full workspace tests/fmt/Clippy, Python bootstrap/README, smoke, `actionlint`, and `git diff --check` pass.
- [x] 3.3 Runtime implementation scope is limited to the README, smoke script, and CI step; remaining diff is SDD/RPI documentation. No credentials, network dependency, releases, schema/profile/source, or Agent Harness repository changes.

## Acceptance Checklist

- [x] Smoke inventory matches existing CLI behavior and schema requirements; all listed success/error cases, digests, stream boundaries, and timestamp-only determinism checks pass.
- [x] README uses a local binary and keeps before/after analysis separate from Harness-owned policy.
- [x] CI builds the locked local CLI before the offline smoke test; required checks pass.
- [x] No MCP adapter is added; no network credentials or Agent Harness repository changes are used.