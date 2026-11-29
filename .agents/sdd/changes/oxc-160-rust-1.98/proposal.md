# Proposal: OXC 0.160.0 and Rust Toolchain Upgrade

## Intent

Upgrade the six pinned OXC crates atomically from `0.158.0` to `0.160.0`. Declare Rust `1.98.1` as the workspace MSRV and use Rust `1.100.0` for reproducible CI, release, and Docker builds. Rust `1.98.0` is not an acceptable MSRV: its official release notes document a trait-object-vtable miscompilation fixed in `1.98.1`, and CodeGauge uses trait objects.

The migration must preserve TypeScript symbol identity and all existing public behavior. This is a dependency and toolchain change, not a change to CodeGauge metrics or result contracts.

## Scope

### In Scope

- Pin `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to exactly `0.160.0` and update the locked dependency graph as one family.
- Set the declared MSRV to Rust `1.98.1`; pin CI build/test, release build/provenance, and Docker build execution to exactly Rust `1.100.0`. Keep the MSRV and build toolchain as distinct values.
- Audit and synchronize every operational Rust version declaration in Cargo manifests and the required `Cargo.lock` dependency closure, `rust-toolchain.toml`, all workflows, Docker, release scripts and provenance validation, tests, README, and current project configuration. Update the digest-pinned Rust Docker builder without weakening immutable-image checks. Preserve archived records as historical evidence.
- Keep TypeScript changes minimal. Before changing dependency pins or provider behavior, add and run characterization tests on OXC `0.158.0` for source-level property-key cases represented by `StaticStringLiteral`, `StaticNumericLiteral`, and `StaticBigIntLiteral` in the candidate API. Assert exact public property-key IDs and deterministic bytewise ID ordering. Preserve decoded static-string naming and the established numeric/bigint key naming policy; no contract change is proposed, and any intentional change must be explicitly specified and authorized.
- Characterize mixed-escape surrogate-pair normalization on OXC `0.158.0`. Preserve existing exact identity vectors for lone surrogates, mixed lone-surrogate/U+FFFD values, and standalone U+FFFD. Exercise the full TypeScript/TSX fixture and conformance paths, including deterministic output.
- Preserve public symbol IDs, metrics, source/callable correlation, evidence accounting, result schemas, deterministic JSON serialization, diagnostics, and exit codes. Document the Rust `1.98.1` MSRV and announce the MSRV increase before the first public release.

### Out of Scope

- Broad TypeScript/provider refactors or changes to CodeGauge metrics, profiles, schemas, evidence semantics, public identifiers, or CLI exit behavior.
- Release creation, publication to Cargo/npm/GHCR, tag creation, credential changes, merging, or other remote writes.
- Rewriting archived SDD or release history. This proposal phase does not authorize edits to implementation, tests, manifests, state, or RPI artifacts.

## Approach

Upgrade all six OXC crates together and update only the `Cargo.lock` dependency closure required by that family; preserve unrelated package resolutions. Verify the exact locked graph and the declared MSRV. Keep the reproducible build/test/release/Docker toolchain at exactly `1.100.0`, independently of the minimum supported compiler at `1.98.1`; synchronize the pins and validators rather than weakening checks. The release manifest must continue to record the actual build toolchain, and provenance validation must agree with the digest-pinned Docker builder.

For TypeScript compatibility, first add and run characterization tests on the current OXC `0.158.0` baseline for the requested property-key forms, exact IDs, ID ordering, and surrogate escape cases. Upgrade the dependency family only after recording the baseline; then run those tests against OXC `0.160.0` and make only the provider adaptation required by observed differences. Route static string keys through the existing WTF-8-aware name conversion. Verify numeric and bigint key identity against the established naming policy. If behavior changes, use strict RED-GREEN-REFACTOR; do not treat an API compile error alone as behavioral RED. Keep parser diagnostic and fatal-error handling unchanged unless compilation evidence requires an API-only adaptation. Run provider, API-probe, conformance, TSX, deterministic-golden, MSRV, and full locked workspace checks.

Update user-facing prerequisites and release guidance to distinguish MSRV `1.98.1` from build toolchain `1.100.0`. Record that the MSRV change must be announced before the first public release; no release or publication is part of this change.

## Affected Areas

| Area | Impact | Description |
|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml` | Modified | Upgrade the six OXC dependencies together, update only their required lockfile dependency closure, and declare the Rust `1.98.1` workspace MSRV inherited by the crates. |
| `rust-toolchain.toml`, `.agents/sdd/config.yaml`, `.github/workflows/*.yml`, `Dockerfile` | Modified or verified | Audit all workflows and synchronize operational build/test pins to exactly Rust `1.100.0`; keep the Docker builder digest-pinned and make the MSRV distinct from the build toolchain. |
| `scripts/verify_release_provenance.py`, `scripts/recover_release_github.py`, `scripts/package_release.py` | Modified or verified | Align Docker and archive-manifest toolchain validation with `1.100.0`; retain `package_release.py`'s explicit toolchain input and ensure the release workflow passes the pinned value. |
| `tests/bootstrap_checks.py`, `tests/distribution_checks_e3a.py`, `tests/readme_checks.py`, `tests/recover_release_github_tests.py`, `tests/release_provenance_tests.py` | Modified | Update operational toolchain expectations and verify MSRV/build-toolchain separation and provenance consistency. |
| `crates/codegauge-provider-typescript/src/callable.rs`, `crates/codegauge-provider-typescript/tests/typescript.rs`, `crates/codegauge-provider-typescript/tests/api_probe.rs` | Modified | Adapt only required OXC static-key handling; characterize on OXC `0.158.0` exact key IDs, deterministic bytewise ID ordering, and mixed surrogate escape behavior before provider changes. |
| `crates/codegauge-conformance/tests/conformance.rs`, `fixtures/typescript/`, `tests/golden/typescript-valid.json` | Modified or verified | Exercise TypeScript and TSX fixtures, deterministic conformance output, and existing public-result behavior. |
| `README.md` | Modified | Document MSRV `1.98.1`, build toolchain `1.100.0`, and the required MSRV announcement before the first public release. |
| `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md`, `.agents/sdd/specs/release-recovery/spec.md` | Reference only | Preserve the current TypeScript behavior and release-provenance contracts; no contract change is proposed. |

## Risks

| Risk | Likelihood | Mitigation |
|---|---|---|
| Rust `1.98.1` excludes source consumers limited to Rust `1.97.1` or earlier. | Medium | State the MSRV increase clearly in documentation and announce it before the first public release. No public GitHub releases/tags or npm packages were found, but that does not establish that no source consumers exist. |
| OXC's new static-key variants or surrogate normalization change symbol IDs or coverage correlation. | Medium | Add RED tests for static string/numeric/bigint keys and mixed escape forms; retain existing lone-surrogate and U+FFFD vectors; compare deterministic conformance output. |
| The build toolchain, Docker image, archive manifests, and validators drift apart. | Medium | Update the operational declarations and test fixtures together; retain immutable Docker digest and release-provenance gates. |
| Public distribution status is incomplete. | Unknown | No public GitHub releases or tags and no npm packages were found in the prior read-only exploration; Cargo and GHCR publication status remain unverified. Do not infer publication status or perform any registry, tag, or release action in this change. |

## Rollback Plan

Before any public release, revert the migration as one coordinated change: restore all six OXC pins and the lockfile to the verified `0.158.0` state, restore the previous Rust `1.97.1` MSRV and operational build-toolchain declarations, revert the minimal provider adaptation, and remove only the newly added migration checks and documentation. Do not partially downgrade the OXC family or leave provenance validators inconsistent. Preserve all archived records. If a future release has already published immutable artifacts, do not delete or retag them; stop downstream publication and use the existing release-recovery and registry deprecation procedures while preparing a corrected patch release.

## Dependencies

- Published OXC `0.160.0` crate metadata and API remain the basis for the six-crate lockstep upgrade.
- Rust `1.98.1` must be available to verify the declared MSRV, and Rust `1.100.0` must be available for reproducible CI and release builds.
- A verified immutable digest for the Rust `1.100.0` Docker builder image is required to preserve the current provenance contract.

## Success Criteria

- [ ] All six OXC crates resolve to exactly `0.160.0`; no mixed OXC family remains in manifests or `Cargo.lock`, and lockfile changes are limited to the required OXC dependency closure.
- [ ] Workspace crates declare MSRV `1.98.1`, not `1.98.0`; `cargo +1.98.1 check --workspace --locked` passes.
- [ ] CI build/test, release builds and provenance, and the digest-pinned Docker builder consistently use exactly Rust `1.100.0`; operational checks and tests agree, while archived history remains unchanged.
- [ ] Characterization tests are added and pass first on OXC `0.158.0`, with exact property-key IDs and deterministic bytewise ID ordering for static string, numeric, and bigint cases; they also cover mixed surrogate escape forms and existing lone-surrogate, mixed U+FFFD, and standalone U+FFFD vectors. Any provider behavior change follows strict RED-GREEN-REFACTOR.
- [ ] The provider/API-probe, complete TypeScript and TSX fixture/conformance paths, deterministic golden output, and full locked workspace checks pass without changing public IDs, metrics, correlation, evidence, schemas, or exit codes.
- [ ] README and release guidance distinguish the MSRV from the build toolchain and make the MSRV announcement a prerequisite to the first public release.
- [ ] No release, publication, tag, credential, merge, or remote write occurs as part of this change.