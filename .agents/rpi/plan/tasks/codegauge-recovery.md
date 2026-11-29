# CodeGauge Recovery and Stabilization

## Route

Explicit SDD, using the existing OpenSpec workflow. The RPI document tracks execution state; OpenSpec remains the source of truth for change specifications and phase artifacts.

## Objective

Recover CodeGauge through technical stabilization, correctness verification, release readiness, external-consumer validation, and an integration contract for Agent Harness. Do not claim completion until the issue's evidence-based Definition of Done is met.

## Authorization Boundaries

- Code, tests, documentation, CI, and reversible repository changes are authorized by the issue.
- Creating or updating cohesive issues and pull requests is authorized when needed to deliver the work.
- Merges require separate explicit authorization and must satisfy repository policy.
- Live publication, historical release recovery, tag creation, credential changes, and other irreversible release operations require explicit authorization for the exact operation.
- Preserve pre-existing untracked files and never overwrite or delete conflicting published artifacts.

## Tasks

1. [x] Reconcile the current checkout, OpenSpec history, open GitHub work, CI, Renovate, and distribution-channel state that is publicly verifiable.
2. [ ] Resolve Phase A dependency and toolchain work, starting with the coordinated OXC migration and the failing `quick-xml` pull request; validate behavior, not compilation alone.
3. [ ] Audit existing implementation contracts and regressions, including PR #100 and the published JSON, evidence, and exit-code contracts.
4. [ ] Rehearse release recovery without mutations; establish actual channel state and prepare only safe release-candidate evidence.
5. [ ] Validate external-consumer workflows and document a truthful installation and command experience.
6. [ ] Define and test the Agent Harness CLI integration contract and a reproducible smoke-test example; evaluate MCP only if it adds measurable value.
7. [ ] Reconcile issues, pull requests, documentation, verification evidence, and remaining blockers; do not merge or publish without the required authorization.

## Acceptance Criteria

- All active issues and pull requests are checked against current remote state before work is repeated.
- OXC upgrades are coordinated and preserve TypeScript callable discovery, complexity, coverage correlation, evidence completeness, deterministic ordering, and public JSON contracts.
- `quick-xml` migration preserves XML security and JaCoCo behavior and passes regression and conformance tests.
- Rust version declarations have an explicit, verified relationship between MSRV and build toolchain.
- Renovate grouping is validated with the official validator and effective hosted/dry-run evidence where available; automerge remains disabled unless repository policy is verified.
- Required Cargo, Python, npm, schema, distribution, security, and conformance checks are executed and recorded accurately.
- Release state is independently verified per channel; no live release action occurs without exact authorization.
- Agent Harness has a documented versioned CLI contract, a working example, and a passing reproducible end-to-end smoke test.
- The recovery state remains synchronized with the repository and remote issues/PRs.

## Evidence and Risks

- Initial `main` and `origin/main`: `f7af2bbd809d42efdb638c1ea5689f43b4176da2`.
- Remote audit (2026-11-28): issue #95 open; PR #76 open with failed Rust/contract check; PR #99 open with successful check; no GitHub tags/releases; six crates.io names and seven npm packages absent; GHCR status unresolved because anonymous access was denied.
- Current manifest versions: OXC family `0.147.0`, `quick-xml 0.41.0`, Rust toolchain/MSRV declarations `1.97.1`.
- Pre-existing untracked paths `.agents/rpi/plan/tasks/codegauge-p0-revival.md` and `fixtures/typescript/vitest/coverage/coverage-final.json` must remain intact.
- Engram is unavailable in this session; do not claim a memory mirror was created.
- SDD initialization migrated legacy `openspec/` into `.agents/sdd/`; all 23 tracked files were verified byte-for-byte, and the stale task rule was updated after explicit user approval.
- SDD recovery exploration found that OXC, JaCoCo/quick-xml, Renovate, release recovery, and Agent Harness integration require separate change boundaries. OXC is the first implementation candidate; Rust version declarations currently agree at `1.97.1`.
- OXC exploration verified `0.158.0` as the newest compatible family by registry metadata; `0.159.0` and `0.160.0` require Rust `1.98.0`. A baseline CLI run against the Vitest fixture with matching absolute paths returned `PARTIAL`, exit `6`, counts `expected=3`, `measured=1`, `omitted=2`, `excluded=0`, and IDs ending `empty@55-80` and `omitted@7-49`. Relative-vs-absolute path mismatch caused the initial `INVALID_INPUT`; no pre-existing untracked file was modified.
- OXC proposal, delta spec, design, and vertical-slice tasks are ready. The task draft's unsupported chained-PR requirement was removed: this is one cohesive migration from synchronized `main`, with no merge authorization.
- On branch `fix/oxc-0.158-migration`, the test-only characterization slice passed against OXC `0.147.0`: provider 18 tests (API probe 1, provider 3, TypeScript 14) and CLI 10 tests. Exact baseline property identities include `lone\u{fffd}d800@65-82`; TypeScript evidence IDs and counts are asserted in `cli.rs`. Rust/Cargo `1.97.1`, locked metadata, and all six crates.io version records were verified. The initial mistaken surrogate expectation was corrected; it was not a product regression.
- OXC `0.158.0` migration completed locally: exact six pins and required lock closure, parser `fatal_error` adaptation, and a `callable.rs` WTF-8 compatibility conversion preserving prior symbol IDs. A mixed lone-surrogate/U+FFFD case produced RED against the first adapter and passed after the minimal fix; all focused tests, conformance, workspace tests, fmt, Clippy, check, and metadata passed before the commit. No merge or publication was performed.
- Independent OXC verification returned `PASS WITH WARNINGS` with 12/12 delta scenarios compliant; acceptance QA returned `PASS WITH WARNINGS` with 12/12 scenarios and 40 focused tests passed. Warnings are limited to absent optional deterministic runner enforcement and the untouched pre-existing generated absolute-path coverage report. OpenSpec `state.yaml` is at `qa`, with archive deferred until delivery/merge authorization.
- After PR #99 merged, `origin/main` advanced to `9afbd80`; OXC commit `d3bcd2aedf095d6c61e4715196ef863cab98ada9` rebased cleanly onto it. Fresh post-rebase `cargo test --workspace --locked`, `cargo fmt --all -- --check`, Clippy, `cargo check`, Cargo metadata, `tests/bootstrap_checks.py`, and `tests/readme_checks.py` all passed. Only the two protected pre-existing untracked paths remain outside the commit.
- OXC PR [#101](https://github.com/yacosta738/codegauge/pull/101) is ready for review, assigned to `yacosta738`, labeled `dependencies` and `rust`, and references issue #95. Hosted run `46245925437` passed Rust/contract quality and npm wrapper jobs on `ubuntu-24.04` and `macos-15`. No merge was performed; the SDD change remains at QA pending the archive gate.

## Status

Working

## Next Action

Recheck PR #101 hosted CI after the tracker update, then address quick-xml PR #76 in a separate worktree/branch so the changes remain reviewable.