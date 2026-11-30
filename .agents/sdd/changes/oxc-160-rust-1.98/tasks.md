# Tasks: OXC 0.160.0 and Rust Toolchain Upgrade

## Review Workload Forecast

| Field | Value |
|-------|-------|
| Review budget | 400 changed lines |
| Estimated workload | High |
| Chained PRs recommended | Yes |
| Chain strategy | github-stacked-prs |
| Work-unit balance | Four dependent review layers: discovery/proposal; spec/design/tasks; implementation/toolchain; verification/QA. |

Decision needed before apply: No — this request specifies the slices and selects stacking above budget.
Chained PRs recommended: Yes
400-line budget risk: High

Stack plan (authorized by the user; no merge is authorized):

| Position | Trunk | Parent branch | Base | Branch | Scope | Issue / Linear |
|---|---|---|---|---|---|
| 1 | `main` | `main` | `main` | `docs/oxc-160-discovery-proposal` | RPI task, exploration, proposal (~200 lines) | Related #111; no Linear URL |
| 2 | `main` | `docs/oxc-160-discovery-proposal` | `docs/oxc-160-discovery-proposal` | `docs/oxc-160-spec-design` | Delta spec, design, tasks (~376 lines) | Related #111; no Linear URL |
| 3 | `main` | `docs/oxc-160-spec-design` | `docs/oxc-160-spec-design` | `fix/oxc-160-provider-toolchain` | OXC API/provider and synchronized version declarations (~300 lines) | Related #111; no Linear URL |
| 4 | `main` | `fix/oxc-160-provider-toolchain` | `fix/oxc-160-provider-toolchain` | `docs/oxc-160-verification` | Verify/QA reports, evidence/task/state updates (~207 lines) | Related #111; no Linear URL |

## Slice 1: OXC 0.158.0 baseline characterization

- [x] 1.1 Inventory OXC/Rust declarations in `Cargo.toml`, `crates/*/Cargo.toml`, `rust-toolchain.toml`, `.github/workflows/*.yml`, `Dockerfile`, `scripts/`, `tests/`, `README.md`, and `.agents/sdd/config.yaml`; confirm baseline OXC `0.158.0` and Rust `1.97.1`; preserve archives.
- [x] 1.2 CHARACTERIZE: Extend `crates/codegauge-provider-typescript/tests/typescript.rs` with source-key vectors mapping to candidate `StaticStringLiteral`, `StaticNumericLiteral`, and `StaticBigIntLiteral`; assert exact names/IDs/spans, bytewise property order, mixed-form surrogate pairs, and existing lone-surrogate, mixed U+FFFD, and standalone U+FFFD identities. These are passing baseline observations, not fabricated RED tests.
- [x] 1.3 VERIFY on baseline only: run `cargo +1.97.1 test -p codegauge-provider-typescript --locked` and `cargo +1.97.1 test -p codegauge-conformance --locked`; record complexity, correlation, ordering, and golden results before production or pin changes. If baseline tools/tests are unavailable, stop.

### Slice 1 Evidence

- Baseline: all six OXC crates resolve to `0.158.0`; Cargo MSRV, `rust-toolchain.toml`, CI/release workflows, Docker, scripts, tests, README, and SDD context declare Rust `1.97.1` for active operations. Historical archive references are not migration targets.
- `cargo +1.97.1 test --locked -p codegauge-provider-typescript` passed: API probe 1, provider 3, TypeScript 16; `cargo +1.97.1 test --locked -p codegauge-conformance` passed 12 tests.
- Exact baseline vector: string key; numeric/bigint/computed keys named `<computed>`; fixed, mixed fixed/braced, mixed braced/fixed, and braced surrogate-pair escapes all produce the same emoji names and asserted UTF-8 byte spans.
- Existing lone-surrogate, mixed-surrogate/U+FFFD, standalone U+FFFD, complexity, correlation, evidence, and golden tests pass on the same baseline.

## Slice 2: Atomic OXC and Rust toolchain migration

- [x] 2.1 Pin all six OXC crates to `=0.160.0` in `Cargo.toml`; update only their required `Cargo.lock` closure and verify seven crate manifests retain `rust-version.workspace = true`.
- [x] 2.2 Run unchanged characterization tests on `0.160.0` before production edits. Any baseline ID/name/order difference is a regression: stop; never rewrite expectations or `tests/golden/typescript-valid.json`.
- [x] 2.3 GREEN: In `crates/codegauge-provider-typescript/src/callable.rs`, route `StaticStringLiteral` through existing WTF-8 conversion; preserve numeric/bigint naming and verify `api_probe.rs`, provider, and conformance tests.

### Slice 2 Evidence

- `Cargo.toml` pins all six direct OXC crates exactly to `0.160.0`; Cargo.lock resolves the complete OXC family at `0.160.0` with OXC `oxc_index` `5.0.0`.
- All six `0.160.0` crate records are non-yanked and declare Rust `1.98.0`; Rust `1.98.1` is the project MSRV floor because of the documented `1.98.0` vtable miscompilation.
- RED: after the six-pin candidate update, the exact identity vector failed on `StaticStringLiteral`; static string keys were reported as `<computed>` while numeric/bigint keys retained the baseline `<computed>` name.
- GREEN: adding `StaticStringLiteral` to the existing WTF-8 string-key conversion made both exact provider identity tests pass; mixed escape pairs, lone surrogates, U+FFFD, numeric/bigint policy, spans, and order all match baseline.
- Candidate on Rust/Cargo `1.100.0`: provider 20/20 and conformance 12/12 passed; all exact identity assertions passed. Workspace MSRV and build declarations are synchronized as recorded in completed tasks 2.4–2.5.
- [x] 2.4 Set workspace MSRV to `1.98.1` in `Cargo.toml`; synchronize operational pins to `1.100.0` in `rust-toolchain.toml`, CI/release workflows, Docker, release scripts, tests, README, and `.agents/sdd/config.yaml`. Audit all eight workflows; verify the Docker builder's immutable digest, keep `scripts/package_release.py` generic, and confirm release provenance records `1.100.0`.
- [x] 2.5 Document the MSRV/build-toolchain split and first-release announcement requirement. Run `cargo +1.98.1 check --workspace --locked` and `cargo +1.98.1 test --workspace --locked`; run the full locked suite, format, Clippy, and metadata on `1.100.0`.

## Slice 3: Full contract, schema, and distribution verification

- [x] 3.1 Run `cargo +1.100.0 test --workspace --locked`, `cargo +1.100.0 check --workspace --locked`, `cargo +1.100.0 fmt --all -- --check`, and `cargo +1.100.0 clippy --workspace --all-targets --locked -- -D warnings`; run `cargo +1.98.1 check --workspace --locked` separately for the consumer MSRV gate.
- [x] 3.2 Verify schemas/generated contracts with `cargo +1.100.0 test -p codegauge-model --test schemas --locked` and `cargo +1.100.0 test -p codegauge-conformance --locked`; run `python3 tests/bootstrap_checks.py`, `python3 tests/readme_checks.py`, `python3 tests/distribution_checks.py`, and `python3 -m pytest -q tests/*_tests.py` (including release-provenance and recovery tests).
- [x] 3.3 From `npm/codegauge`, run `npm ci --ignore-scripts --no-audit --no-fund`, `npm test`, and `npm run pack:dry-run`; verify release-provenance tests preserve digest enforcement, manifest/toolchain agreement, and distribution checks without publication.
- [x] 3.4 Review `Cargo.lock` and active declarations: only the six OXC crates/required closure change; no active OXC `0.158.0`, Rust `1.97.1`, or MSRV `1.98.0`. Confirm delta scenarios and schema/golden outputs, IDs, metrics, correlation, evidence, and exit behavior. Preserve canonical specs/archives; update the change state only through SDD phase transitions. Do not release, tag, publish, or merge.

### Slice 3 Evidence

- `cargo +1.98.1 check --workspace --locked` and `cargo +1.98.1 test --workspace --locked` passed.
- On `1.100.0`, the workspace tests, `check`, metadata, fmt, and Clippy all passed. Python bootstrap/README/distribution/E3A/OCI checks and 98 pytest cases passed; `actionlint` passed all workflows.
- `npm ci`, `npm test` (6/6), and `npm run pack:dry-run` passed.
- Cargo warnings remain visible for unused workspace `version`/conformance dependencies; pytest reports its existing asyncio fixture-scope warning. No diagnostics were suppressed.
- No release, tag, publication, credential change, or merge occurred.