# Delta for TypeScript Oxc and JVM JaCoCo

## ADDED Requirements

### Requirement: OXC dependency family and lockfile closure

The workspace MUST pin `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to exactly `0.160.0` in every active dependency declaration and in `Cargo.lock`. The lockfile MUST change only for this OXC family and the dependency closure required to resolve it; unrelated package resolutions MUST remain unchanged.

#### Scenario: OXC family resolves in lockstep

- GIVEN the workspace dependency declarations and committed lockfile
- WHEN dependency versions are checked
- THEN all six OXC crates resolve to exactly `0.160.0`
- AND no member of the OXC family resolves to a different version

#### Scenario: Unrelated locked dependencies remain stable

- GIVEN the lockfile before and after the OXC upgrade
- WHEN package resolution changes are compared
- THEN changes are limited to the six OXC crates and their required dependency closure
- AND unrelated package resolutions remain unchanged

### Requirement: Consumer MSRV and operational build toolchain remain distinct

The workspace and its crates MUST declare Rust `1.98.1` as the minimum supported consumer compiler. Rust `1.98.0` MUST NOT be declared as the MSRV because its official trait-object-vtable miscompilation is fixed in `1.98.1`, and CodeGauge uses trait objects. CI, release, and Docker builds MUST use Rust `1.100.0` as their operational toolchain; this build toolchain MUST NOT replace or be presented as the consumer MSRV.

All active toolchain declarations and their checks in `Cargo.toml`, crate manifests, `rust-toolchain.toml`, workflows, `Dockerfile`, release scripts, provenance validation, tests, `README.md`, and `.agents/sdd/config.yaml` MUST agree with the appropriate role. Active operational declarations and checks MUST NOT use Rust `1.97.1`. Current setup and release guidance MUST distinguish the MSRV from the build toolchain, and the MSRV increase MUST be announced before the first public release. Archived records and historical provenance MUST remain unchanged when they describe their original toolchain.

#### Scenario: Consumer compiler support is declared safely

- GIVEN a consumer reads the workspace and crate manifests or current setup documentation
- WHEN the minimum supported compiler is identified
- THEN the declared MSRV is Rust `1.98.1`
- AND Rust `1.98.0` is not claimed as supported

#### Scenario: MSRV increase is announced before the first release

- GIVEN the first public release is being prepared
- WHEN release guidance and its announcement are finalized
- THEN they identify Rust `1.98.1` as the consumer MSRV, distinct from the Rust `1.100.0` build toolchain
- AND the MSRV increase is announced before the first public release

#### Scenario: Operational toolchain declarations are synchronized

- GIVEN current CI, release, Docker, project configuration, documentation, and validation declarations
- WHEN their operational Rust versions are checked
- THEN each declares or validates Rust `1.100.0`
- AND none retains Rust `1.97.1` as an active operational version
- AND historical records retain their original values

### Requirement: Cross-platform release builds preserve toolchain provenance

Every target in the existing cross-platform release build matrix MUST use Rust `1.100.0`, including native and cross-target builds. Each release archive manifest MUST record `rust_toolchain` as `1.100.0`, matching the toolchain passed by the release workflow and used for the build. The Docker Rust builder MUST use a Rust `1.100.0` image pinned by an immutable digest, and provenance validation MUST continue to enforce immutable image references and toolchain agreement. The target matrix and its existing native/cross-target evidence semantics MUST NOT change.

#### Scenario: Release target manifests identify the build toolchain

- GIVEN release artifacts are built for the existing Linux, macOS, and Windows target matrix
- WHEN each archive manifest is generated and validated
- THEN its `rust_toolchain` value is exactly `1.100.0`
- AND the value matches the release workflow's actual build toolchain for both native and cross-target builds

#### Scenario: Docker and release provenance remain immutable

- GIVEN the Docker builder and release provenance validators are checked
- WHEN the Rust builder image is identified
- THEN the image uses the Rust `1.100.0` tag and an immutable digest
- AND provenance validation rejects a missing digest or a mismatched toolchain declaration

### Requirement: TypeScript callable identity matches the OXC 0.158.0 baseline

Before changing OXC dependency pins or provider behavior, characterization tests MUST run against the six-crate `0.158.0` baseline and record exact callable names, public IDs, source spans, and collection order. Tests after the upgrade MUST preserve those exact values for static identifier (`StaticIdentifier`), string (`StaticStringLiteral`), numeric (`StaticNumericLiteral`), and bigint (`StaticBigIntLiteral`) keys; computed keys; lone surrogates; mixed-form surrogate pairs; mixed lone-surrogate and U+FFFD values; and standalone U+FFFD values. Static string names MUST retain the existing WTF-8-aware decoding behavior, numeric and bigint keys MUST retain their baseline naming policy, and computed keys MUST retain their existing naming behavior.

#### Scenario: Baseline vectors are captured before dependency changes

- GIVEN all six OXC dependencies are still pinned to `0.158.0`
- WHEN characterization tests cover the required property-key and Unicode cases
- THEN the tests record exact callable names, IDs, source spans, and order
- AND the tests pass before any OXC pin or provider behavior changes

#### Scenario: Upgraded OXC preserves callable identity

- GIVEN the same source vectors are analyzed with OXC `0.160.0`
- WHEN callable results are compared with the recorded baseline
- THEN names, IDs, spans, and collection order match exactly for every required key form
- AND no AST variant changes a key's recorded baseline name, including cases whose baseline name is `<computed>`

### Requirement: TypeScript callable complexity and nested boundaries remain unchanged

The `typescript-oxc-istanbul-v2` profile MUST preserve callable discovery for functions, arrows, methods, constructors, getters, and setters. Callable spans MUST remain UTF-8 byte ranges; IDs MUST retain the `typescript:<normalized-path>#<name>@<start>-<end>` form; and callable collection MUST retain its established deterministic order. Computed keys MUST retain the name `<computed>`. Classic McCabe v1 complexity MUST start at `1` and add one for each `if`, conditional expression, `for`, `for-in`, `for-of`, `while`, `do-while`, non-default `case`, `catch`, and `&&` or `||`. `switch` itself, `else`, `default`, `??`, returns, and TypeScript-only syntax MUST NOT add complexity. A callable MUST exclude nested callable bodies from its own complexity.

#### Scenario: Complexity rules remain stable

- GIVEN TypeScript source contains the listed decision constructs and excluded constructs
- WHEN the OXC provider calculates callable complexity
- THEN each callable starts at complexity `1` and increments only for the listed constructs
- AND TypeScript-only syntax does not affect complexity

#### Scenario: Nested callable bodies remain independent

- GIVEN a callable contains one or more nested callables with decision constructs
- WHEN complexity is calculated for the parent and nested callables
- THEN the parent excludes every nested callable body
- AND each nested callable is measured within its own body boundary

### Requirement: Istanbul correlation and evidence accounting remain complete

The TypeScript provider MUST preserve its Istanbul-compatible input contract, including Vitest Istanbul data, and MUST reject raw V8 coverage. It MUST correlate source paths and statement spans unambiguously, assign each statement to the deepest containing callable, ignore function and branch hit counts, and calculate coverage from each callable's own statements with counts greater than zero. Every callable in declared source files MUST be represented as measured or omitted. Missing coverage files MUST produce `coverage-file-missing` omissions; callables with no owned statements MUST produce `no-owned-statements` omissions. Results MUST retain typed `expected`, `measured`, `omitted`, `excluded`, and `omissions` evidence, the invariant `expected = measured + omitted + excluded`, `excluded = 0`, and bytewise omission ordering by symbol ID.

#### Scenario: Statement spans map to the deepest callable

- GIVEN Istanbul statements fall within nested callable spans
- WHEN statement ownership and coverage are calculated
- THEN each statement belongs only to the deepest containing callable
- AND callable coverage uses only its owned statement counts

#### Scenario: Missing and unmeasurable callables remain visible

- GIVEN declared source contains a callable whose coverage file is absent or that owns no statements
- WHEN TypeScript analysis completes
- THEN the callable is represented by an omission with the corresponding machine-readable reason
- AND evidence counts satisfy `expected = measured + omitted + excluded` with `excluded = 0`

#### Scenario: Unsupported or uncorrelatable coverage fails closed

- GIVEN coverage is raw V8, malformed, missing required source correlation, or has ambiguous spans
- WHEN the TypeScript provider processes it
- THEN analysis rejects the input without fallback or guessed correlation

### Requirement: Public result, CLI, JVM, and Kover contracts remain unchanged

This dependency and toolchain migration MUST NOT change public profile IDs, schemas, metrics, evidence fields, diagnostics, or CLI exit behavior. TypeScript MUST remain on `typescript-oxc-istanbul-v2` with `codegauge-result/v2`; JVM JaCoCo MUST remain on `jvm-jacoco-v1` with `codegauge-result/v1`. The JVM profile MUST continue to require `coverage`, calculate complexity as `missed + covered`, calculate instruction coverage as `covered / (missed + covered)`, retain `java:<class_vm>#<name><descriptor>` identities including generated methods, and emit the existing `jacoco-cyclomatic` and `jacoco-instruction` metrics. `crap-original-v1` and its score semantics MUST remain unchanged. `java-jacoco-v1` and `kotlin-jacoco-v1` MUST remain unsupported. Native Kover data without `COMPLEXITY` MUST remain incompatible and MUST NOT have instruction counts substituted for complexity; Kover `useJacoco()` output remains consumable as JVM JaCoCo, not as a Kotlin profile. Existing CLI exit codes MUST remain `0` for complete results, `2` for CLI errors, `3` for missing paths, `4` for unsupported profiles, `5` for invalid artifacts, and `6` for partial or incompatible measurements. JSON output MUST remain on stdout and diagnostics MUST remain on stderr.

#### Scenario: Existing profiles and schemas remain stable

- GIVEN valid TypeScript Istanbul and JVM JaCoCo inputs
- WHEN they are analyzed after the migration
- THEN TypeScript returns the existing v2 profile and result schema
- AND JVM JaCoCo returns the existing v1 profile and result schema
- AND no public profile, schema, metric, or evidence contract changes

#### Scenario: Native Kover remains incompatible

- GIVEN native Kover XML without `COMPLEXITY`
- WHEN it is analyzed as `jvm-jacoco-v1`
- THEN the input remains incompatible
- AND no CRAP symbol is produced from instruction counts alone

#### Scenario: Partial and incompatible TypeScript outcomes retain their exit behavior

- GIVEN TypeScript analysis has omissions or an empty expected callable universe
- WHEN the CLI produces its result
- THEN omissions with a non-empty expected universe produce `PARTIAL` and exit code `6`
- AND an empty expected universe remains `INCOMPATIBLE_MEASUREMENTS` with exit code `6`
- AND the all-omitted partial result continues to omit `summary.crap`

### Requirement: Reordered TypeScript inputs remain deterministic

The migration MUST preserve stable input and diagnostic ordering, slash-normalized paths, bytewise symbol-ID ordering, and deterministic JSON serialization. Given identical input files in different orders, timestamp-masked results MUST remain identical to each other and to the established public golden output.

#### Scenario: Input order does not change results

- GIVEN the same TypeScript source and Istanbul files in different input orders
- WHEN both analyses run
- THEN their timestamp-masked canonical JSON results are identical
- AND the established public golden output remains unchanged

### Requirement: The change does not publish a release

This change MUST NOT create a release or tag, publish to Cargo, npm, or GHCR, alter credentials, merge changes, or perform another remote write. Release and provenance requirements in this delta describe declarations and validation only; they do not authorize release execution or publication.

#### Scenario: Migration validation remains non-publishing

- GIVEN the OXC and Rust toolchain migration is validated
- WHEN its checks and tests run
- THEN no release, tag, registry publication, image publication, credential change, merge, or remote write occurs