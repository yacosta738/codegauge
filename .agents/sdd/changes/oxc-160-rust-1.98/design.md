# Design: OXC 0.160.0 and Rust Toolchain Upgrade

## Technical Approach

Treat the OXC family and Rust toolchain update as one coordinated dependency and compatibility migration. First extend the existing TypeScript property-key tests and pass them with the current OXC `0.158.0` pins. Only then update the six exact OXC pins and their required `Cargo.lock` dependency closure, adapt `property_key_name` only where the new AST requires it, and verify that the recorded names, IDs, spans, and ordering still match the baseline.

Keep the workspace consumer MSRV at Rust `1.98.1` and the reproducible CI, release, and Docker build toolchain at Rust `1.100.0`. Synchronize active declarations, provenance validators, checks, and current documentation to their respective role. Preserve public TypeScript and JVM contracts, immutable release-provenance checks, and the no-publication boundary. Historical records remain unchanged.

## Architecture Decisions

### Decision: Upgrade the OXC family atomically

**Choice**: Pin `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to exactly `0.160.0` in the workspace dependency table and lockfile. Change only the lockfile package closure required by those upgrades.

**Alternatives considered**: Upgrade crates independently or leave the workspace on `0.158.0`.

**Rationale**: OXC is a coordinated parser/AST family. Lockstep pins avoid incompatible AST types, while a bounded lockfile diff keeps unrelated dependency resolutions stable and reviewable.

### Decision: Preserve key naming through baseline-first characterization

**Choice**: Before changing pins or provider behavior, characterize static identifiers, quoted static strings, numeric keys, bigint keys, and computed keys using the existing `0.158.0` graph. Record exact names, IDs, source spans, and deterministic bytewise ID order. Include mixed escape-form surrogate pairs, lone surrogates, mixed lone-surrogate/U+FFFD strings, and standalone U+FFFD. On `0.160.0`, send `PropertyKey::StaticStringLiteral` through the same WTF-8-aware conversion as the existing string-literal path. Keep numeric and bigint static variants on their captured `0.158.0` naming policy; do not introduce a naming contract change.

**Alternatives considered**: Change numeric/bigint names to their source spelling, map every new static variant to a new policy, or rewrite callable discovery while adapting OXC.

**Rationale**: Callable names are embedded in public symbol IDs and coverage correlation. OXC `0.160.0` adds a static-string variant that can otherwise fall through to `"<computed>"`; the current adapter already maps unhandled key variants to that name. Capturing the baseline first makes any difference observable and keeps the provider adaptation narrow. If the baseline tests show a different numeric/bigint name, preserve that observed result unless a separately approved contract change is made.

### Decision: Separate MSRV from build-toolchain policy

**Choice**: Declare Rust `1.98.1` as the consumer MSRV and use exactly Rust `1.100.0` for CI, release, and Docker builds. Do not declare or validate Rust `1.98.0` as supported.

**Alternatives considered**: Use Rust `1.98.0` as the minimum because OXC metadata permits it, or use `1.100.0` as both the MSRV and the build toolchain.

**Rationale**: Rust `1.98.0` has a documented trait-object-vtable miscompilation, and CodeGauge uses trait objects. Rust `1.98.1` is the safe minimum; `1.100.0` remains a separate, exact operational pin for reproducible builds.

### Decision: Retain immutable provenance and a non-publishing rollout

**Choice**: Update the Docker builder to a verified Rust `1.100.0` Alpine image pinned by immutable digest. Keep release archive manifests recording the actual build toolchain, and keep validators rejecting a missing digest or mismatched toolchain. Leave `scripts/package_release.py` generic; the release workflow already supplies `--rust-toolchain` and the helper records that value.

**Alternatives considered**: Use a mutable Docker tag, weaken provenance checks, hard-code a second toolchain value in the packaging helper, or publish as part of validation.

**Rationale**: The immutable digest and agreement between build, archive metadata, and validators are part of the existing supply-chain contract. This change only updates current expectations and must not perform a release, publication, tag, credential change, merge, or other remote write.

## Data Flow

### TypeScript callable identity

```text
TypeScript/TSX source
  -> parse_source (reject fatal errors or diagnostics)
  -> OXC AST PropertyKey
  -> existing WTF-8-aware string conversion for string keys
  -> callable name + source span
  -> deterministic callable ordering and public symbol ID
  -> coverage correlation, evidence accounting, result-v2 JSON
```

Only the key-to-name conversion should change if characterization identifies an OXC API behavior difference. Parser rejection, visitor traversal, callable boundaries, complexity, correlation, evidence counts, canonical serialization, and result schemas remain as they are.

### Toolchain and release provenance

```text
Cargo workspace rust-version = 1.98.1  -> consumer compiler support

Rust 1.100.0 toolchain
  -> CI / release target builds / digest-pinned Docker builder
  -> release workflow --rust-toolchain argument
  -> package_release.py archive manifest
  -> archive and Docker provenance validators
```

The release target matrix and native/cross-target evidence behavior do not change. All current validators must agree with the toolchain that built the artifact.

## File Changes

| File | Action | Description |
|---|---|---|
| `Cargo.toml` | Modify | Set workspace `rust-version` to `1.98.1`; pin all six OXC workspace dependencies exactly to `0.160.0`. |
| `Cargo.lock` | Modify | Resolve the six OXC crates and only their required dependency closure; preserve unrelated locked package versions. |
| `crates/codegauge-application/Cargo.toml`, `crates/codegauge-cli/Cargo.toml`, `crates/codegauge-conformance/Cargo.toml`, `crates/codegauge-core/Cargo.toml`, `crates/codegauge-model/Cargo.toml`, `crates/codegauge-provider-jacoco/Cargo.toml`, `crates/codegauge-provider-typescript/Cargo.toml` | Verify | Confirm all seven crates continue to inherit `rust-version.workspace = true`; the TypeScript crate consumes OXC through workspace dependencies, so no per-crate version pin is expected. |
| `crates/codegauge-provider-typescript/src/callable.rs` | Modify if required | Handle `PropertyKey::StaticStringLiteral` through the existing string conversion. Keep all other key names at the characterized baseline; avoid visitor or callable-discovery refactors. |
| `crates/codegauge-provider-typescript/src/parser.rs` | Verify | Preserve `fatal_error` and diagnostic rejection. The OXC API comparison found no `ParserReturn` adaptation requirement. |
| `crates/codegauge-provider-typescript/src/complexity.rs`, `crates/codegauge-provider-typescript/src/correlation.rs`, `crates/codegauge-provider-typescript/src/ownership.rs`, `crates/codegauge-provider-typescript/src/provider.rs` | Verify | Preserve complexity rules, nested callable boundaries, span correlation, statement ownership, and evidence accounting. |
| `crates/codegauge-provider-typescript/tests/typescript.rs` | Modify | Add baseline-first exact identity tests for all requested property-key and Unicode cases, including IDs, spans, and deterministic bytewise ordering. Run them on OXC `0.158.0` before dependency edits, then unchanged against `0.160.0`. |
| `crates/codegauge-provider-typescript/tests/api_probe.rs` | Verify | Keep the pinned OXC parser API smoke test compiling and passing. |
| `crates/codegauge-conformance/tests/conformance.rs`, `fixtures/typescript/`, `tests/golden/typescript-valid.json` | Verify | Run existing TypeScript/TSX, deterministic-order, result-v2 evidence, and golden checks. Do not update the golden to mask an identity or contract regression. |
| `rust-toolchain.toml` | Modify | Pin the local operational toolchain to `1.100.0`, retaining the minimal profile and `rustfmt`/`clippy` components. |
| `.github/workflows/ci.yml` | Modify | Run the Rust CI job on exact toolchain `1.100.0`; retain locked metadata, test, format, Clippy, and Python checks. |
| `.github/workflows/release-build.yml` | Modify | Synchronize preflight, quality, and every release target build to `1.100.0`; update the archive-manifest assertion to require `1.100.0`. Do not change the target matrix or publication behavior. |
| `.github/workflows/release-publish.yml` | Modify | Synchronize the declared `RUST_TOOLCHAIN` value to `1.100.0`; do not add build or publication actions. |
| Other `.github/workflows/*.yml` files | Verify | Audit all eight workflows. Leave workflows with no Rust toolchain declaration unchanged. |
| `Dockerfile` | Modify | Use the Rust `1.100.0` Alpine builder image with a verified immutable digest; retain all other base-image digest and image metadata checks. |
| `scripts/verify_release_provenance.py` | Modify | Require the Rust `1.100.0` digest-pinned Docker builder and archive-manifest toolchain value while preserving checksum, target, source-revision, and evidence validation. |
| `scripts/recover_release_github.py` | Modify | Require the Rust `1.100.0` immutable Docker builder marker; retain read-only recovery validation. |
| `scripts/package_release.py` | Verify | Keep its generic required `--rust-toolchain` input and manifest recording behavior; verify the workflow passes `1.100.0`. No helper code change is expected. |
| `tests/bootstrap_checks.py`, `tests/distribution_checks_e3a.py`, `tests/readme_checks.py` | Modify | Update active toolchain and MSRV expectations, including workspace inheritance and CI pin assertions. |
| `tests/recover_release_github_tests.py`, `tests/release_provenance_tests.py` | Modify | Update Docker and archive-manifest fixtures and assert the new exact build-toolchain provenance. |
| `tests/distribution_checks.py` | Verify | Run the existing distribution-check entry point after its underlying assertions are updated. |
| `README.md` | Modify | Distinguish consumer MSRV `1.98.1` from build toolchain `1.100.0` in prerequisites and release guidance; state that the MSRV increase must be announced before the first public release. |
| `.agents/sdd/config.yaml` | Modify | Update current project context to distinguish MSRV `1.98.1` from operational toolchain `1.100.0`. |
| `.agents/sdd/changes/archive/**` and historical release provenance | Preserve | Do not rewrite archived SDD changes, old manifests, or historical toolchain evidence. |
| `.agents/sdd/changes/oxc-160-rust-1.98/state.yaml` and all other task/state artifacts | Preserve | This design task writes only `design.md`; state, tasks, manifests, tests, and workflows are not changed in this phase. |

## Interfaces / Contracts

- Workspace crates continue to inherit the consumer minimum through `workspace.package.rust-version`; only the workspace declaration sets the MSRV.
- All six OXC workspace dependencies use exact `=0.160.0` pins. The committed lockfile resolves that same family and only its required closure.
- Release archive `rust_toolchain` remains the toolchain actually used to build the archive and must equal `1.100.0` for this change.
- `typescript-oxc-istanbul-v2`, `codegauge-result/v2`, callable ID format, symbol ordering, metrics, evidence fields, diagnostics, and CLI exit behavior do not change. JVM JaCoCo/Kover behavior remains unchanged.

## Testing Strategy

| Layer | What to Test | Approach |
|---|---|---|
| Baseline characterization | Static identifier/string/numeric/bigint/computed keys; exact names, IDs, spans, and order; mixed escape-form surrogate pairs; lone surrogates and mixed/standalone U+FFFD | Extend `crates/codegauge-provider-typescript/tests/typescript.rs` and pass the focused provider test suite while all six pins are still `0.158.0`. Do not edit provider source or dependency pins until this baseline passes. |
| Provider/API | OXC `0.160.0` key conversion, parser API, diagnostic/fatal rejection, visitor behavior, TypeScript and TSX parsing | Run the provider tests and `api_probe`; compare the exact key vectors with the captured baseline. Treat any API or behavior failure as a blocker to resolve before broader validation. |
| Conformance/contracts | Deterministic output, timestamp-masked TypeScript golden, result-v2 evidence invariant, correlation, JVM JaCoCo and native Kover incompatibility | Run the full workspace tests; preserve existing expected outputs and public contracts. |
| MSRV | The declared minimum is safe and actually compiles the workspace | Run `cargo +1.98.1 check --workspace --locked`; never use `1.98.0` as the minimum-toolchain check. |
| Build-toolchain/CI | Full workspace and active CI checks on exact Rust `1.100.0` | Run locked Cargo metadata, workspace tests, `cargo check`, format, and Clippy with `+1.100.0`; run `tests/bootstrap_checks.py`, `tests/readme_checks.py`, `tests/distribution_checks.py`, `tests/release_provenance_tests.py`, and the existing release-recovery test suite. Run the normal npm CI checks as part of the complete CI gate. |
| Dependency/provenance audit | Exact OXC family, lockfile scope, Rust version roles, immutable image reference, manifest agreement | Compare pre/post lockfiles to ensure only the required closure changed; audit all active declarations and check that all eight workflows were inspected. Verify the new Docker digest before updating validators. |

## Migration / Rollout

No data or schema migration is required. Apply in this order: (1) add and pass baseline characterization on OXC `0.158.0`; (2) update the OXC family and lock closure; (3) adapt only the confirmed provider API/behavior delta; (4) update MSRV/build-toolchain declarations, provenance checks, assertions, and current documentation; (5) run the verification matrix above. A verified immutable Rust `1.100.0` Alpine digest and an available Rust `1.98.1` toolchain are prerequisites. If either is unavailable, stop rather than weakening the checks.

The MSRV increase is a public source-compatibility risk for consumers on Rust `1.97.1` or earlier. Announce Rust `1.98.1` before the first public release. This change does not create a release or tag, publish to Cargo/npm/GHCR, change credentials, merge, or perform another remote write.

## Rollback

Before a public release, revert the migration as one coordinated unit: restore all six OXC pins and the lockfile to the verified `0.158.0` baseline; restore the Rust `1.97.1` MSRV and operational declarations; revert the minimal provider adaptation; and remove only the migration-specific checks and documentation. Do not leave a mixed OXC family or mismatched provenance validators. Preserve historical records. If immutable artifacts have already been published, do not delete or retag them; stop later publication and use the established recovery/deprecation process for a corrected patch release.

## Open Questions

None. The immutable Rust `1.100.0` image digest and toolchain availability are implementation prerequisites, not unresolved design choices.