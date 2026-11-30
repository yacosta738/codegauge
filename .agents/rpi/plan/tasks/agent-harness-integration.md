# Agent Harness CLI Integration Readiness

## Route

Explicit SDD within CodeGauge. The integration keeps CodeGauge as an independent deterministic measurement CLI; Agent Harness owns orchestration and policy.

## Objective

Define the versioned CLI contract, provide a working direct-consumer example, and add a reproducible local end-to-end smoke test for Agent Harness.

## Authorization Boundaries

- CodeGauge documentation, examples, tests, and CI smoke-test wiring are authorized.
- Do not modify the Agent Harness repository, introduce an LLM dependency, add CodeGauge thresholds/policy, or create an MCP server without evidence of measurable value.
- Do not claim a public install path until a release is independently published and verified.
- Merges and live publication require separate explicit authorization.
- Preserve pre-existing untracked files and do not stage unrelated changes.

## Work Items

- [x] **RPI-008.1 — Specify the consumer contract.** Document capability discovery, profiles, explicit inputs, result/error schemas, exit codes, partial evidence, provenance, and before/after runs.
- [x] **RPI-008.2 — Provide a direct CLI example.** Show an Agent Harness shell call with an explicit binary path, fixture inputs, JSON result handling, and no embedded policy decision.
- [x] **RPI-008.3 — Add a reproducible smoke test.** Exercise JaCoCo `COMPLETE` / result v1, TypeScript Istanbul `PARTIAL` / result v2, error schema/exit code, input digests, and deterministic outputs.
- [x] **RPI-008.4 — Evaluate MCP.** Compare direct CLI invocation with an MCP adapter and document why a new server is or is not justified.
- [x] **RPI-008.5 — Integrate into CI and deliver.** Run the smoke test in CI using the locked Rust toolchain; publish a focused draft PR with validation and decision evidence.

## Acceptance Criteria

- Documentation matches current `codegauge version`, `codegauge profiles`, supported input roles, and the `codegauge-result/v1`, `codegauge-result/v2`, and `codegauge-error/v1` schemas.
- The example explicitly supplies one profile and its required `coverage`/`source` artifacts; no path or producer autodetection is implied.
- The smoke test runs both checked-in fixtures, validates `COMPLETE` and `PARTIAL`, exact evidence omissions, structured errors, exit codes, SHA-256 provenance, and deterministic output (masking only `analysis_timestamp`).
- The before/after example invokes CodeGauge independently on base and candidate artifacts with the same binary/profile/instrumenter; it returns measurements only and leaves comparison policy to Agent Harness.
- Partial evidence or an error never becomes an automatic pass in the example.
- MCP is evaluated; no adapter is added unless the evaluation demonstrates measurable value over the existing shell path.
- CI runs the smoke test reproducibly without network access or registry credentials.
- No changes are made to Agent Harness or release/distribution behavior.

## Evidence and Risks

- Issue #118 is open and assigned to `yacosta738`; no duplicate Agent Harness integration issue was found.
- Agent Harness `main` at `e65c8491e32071ec25dc69451710109c7cfeef4a` sets `kerrigan` as the default agent, allows Bash commands by default, and asks before `git push`; it has no CodeGauge-specific MCP server.
- The CodeGauge CLI exposes `analyze`, `profiles`, and `version`; `analyze --format json` writes the versioned result/error document to stdout and returns contract exit codes.
- The CLI requires explicit `--profile` and `--input role=path` arguments. `PARTIAL` and `INCOMPATIBLE_MEASUREMENTS` both use exit `6`; consumers must inspect the result schema and `analysis.status`.
- Existing fixtures and tests provide JaCoCo `COMPLETE` / result v1 and Istanbul `PARTIAL` / result v2 with structured omissions and per-input SHA-256 provenance; timestamp is the only nondeterministic result field.
- GitHub release/tag queries returned empty lists and npm returned 404 for the wrapper and six platform packages; crates.io availability is unverified due API `403`.
- Stack layer 3 draft PR [#121](https://github.com/yacosta738/codegauge/pull/121) implements the README, offline smoke test, and CI step; hosted run `46313458169` passed Rust/contract quality and npm wrappers on Ubuntu/macOS. No merge occurred.
- Stack layer 4 draft PR [#122](https://github.com/yacosta738/codegauge/pull/122) at head `2c45f72` records verification/QA and the `qa` state; it is based on PR #121. Hosted run `46387269929` passed all three jobs. No merge occurred.
- Stack layers 1 and 2 (PRs #119 and #120) are draft and passed hosted checks on their initial heads. No merge occurred; recheck current heads after the RPI update.
- GitHub Stack #129 links PRs #119–#122 bottom-up with the intended bases; all four PRs are draft and unmerged.
- Engram is unavailable in this session; do not claim a memory mirror.

## Status

Working

## Next Action

PR #122 hosted CI is green; keep all four drafts unmerged until authorized. Continue with the remaining release and dependency work using non-mutating checks and do not modify Agent Harness or add MCP.