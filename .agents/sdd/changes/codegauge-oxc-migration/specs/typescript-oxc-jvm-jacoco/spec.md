# CodeGauge OXC 0.158.0 Migration — Delta Specification

## Scope

This specification defines the change from OXC `0.147.0` to `0.158.0` for the six direct OXC dependencies. No other direct dependency changes are in scope. It preserves the existing TypeScript provider, result, and CLI contracts defined in `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md`. That canonical specification MUST NOT be changed by this migration.

## ADDED Requirements

### Requirement: Coordinated OXC dependency and lockfile resolution

The workspace MUST pin `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to the exact version `0.158.0`. `Cargo.lock` MUST record the corresponding resolution and MUST include any transitive dependency changes required to resolve this OXC family. The lockfile MUST preserve unrelated dependency resolutions; changes outside the dependency resolution required by OXC `0.158.0` MUST NOT introduce unrelated package-version, source, checksum, or dependency-edge drift. The resulting `Cargo.lock` does not need to be byte-identical to the prior lockfile.

#### Scenario: All direct OXC dependencies resolve to the candidate version

- GIVEN the workspace currently pins the six direct OXC dependencies to `0.147.0`
- WHEN the migration updates the dependency resolution
- THEN all six direct dependencies and their lockfile package entries resolve to exactly `0.158.0`
- AND no one of the six direct dependencies remains at `0.147.0` or moves to `0.159.0` or `0.160.0`
- AND `Cargo.lock` contains all transitive resolutions required by the updated OXC dependency graph

#### Scenario: Unrelated lockfile resolutions remain unchanged

- GIVEN the pre-migration lockfile contains resolutions unrelated to the updated OXC dependency graph
- WHEN `Cargo.lock` is refreshed for OXC `0.158.0`
- THEN each unrelated resolution retains its package version, source, checksum, and dependency edges
- AND lockfile changes required by OXC `0.158.0` are permitted without requiring byte-identical lockfile contents

### Requirement: Rust toolchain and MSRV remain unchanged

The project MUST retain Rust toolchain and workspace MSRV `1.97.1`. The migration MUST NOT change `rust-toolchain.toml`, the workspace `rust-version`, or the declared MSRV. Migration verification MUST use the pinned Rust `1.97.1` toolchain.

#### Scenario: Candidate dependencies are verified on the existing Rust version

- GIVEN the workspace pins its Rust toolchain and MSRV to `1.97.1`
- WHEN the OXC `0.158.0` migration is checked and tested
- THEN the migration uses Rust `1.97.1`
- AND the toolchain and MSRV declarations remain `1.97.1`

### Requirement: Fatal TypeScript parse results remain rejected

The TypeScript provider MUST reject fatal parser results and non-empty parser diagnostics instead of accepting a partial program. Rejection MUST preserve the existing `ParseError` contract, including its diagnostics accessor and `TypeScript source parsing failed` display prefix. Provider-level parse failures MUST remain invalid-input failures and MUST NOT become partial analysis results.

#### Scenario: Fatal source parsing preserves the parser error contract

- GIVEN a TypeScript source produces a fatal parser result
- WHEN the source is parsed
- THEN parsing returns the existing `ParseError` result rather than a parsed source
- AND any parser diagnostics remain available through the existing diagnostics accessor

#### Scenario: Fatal parse failure preserves the CLI error outcome

- GIVEN a declared TypeScript source contains a fatal parse error or parser diagnostics
- WHEN the CLI analyzes that source with `typescript-oxc-istanbul-v2`
- THEN analysis returns the existing invalid-input error document with code `INVALID_INPUT`
- AND the process exits with code `5` rather than returning a partial result

### Requirement: Callable discovery and identity remain stable

The TypeScript provider MUST continue to discover functions, arrow functions, class and object methods, constructors, getters, and setters. Callable identities MUST preserve the existing normalized slash-separated path, name, and UTF-8 byte-span format `typescript:<path>#<name>@<start>-<end>`. Static, string, and computed property-key behavior, including valid lone-surrogate cases, MUST preserve the existing callable names and identities. Callable discovery and output ordering MUST remain deterministic.

#### Scenario: Callable inventory and identities are unchanged

- GIVEN valid TypeScript or TSX source containing the supported callable kinds and nested callables
- WHEN the source is analyzed after the OXC upgrade
- THEN the provider discovers the same callable kinds with the same names, normalized paths, and byte spans as before the upgrade
- AND each callable retains its existing complete identity
- AND repeated analysis produces the same callable order

#### Scenario: Property-key identities remain stable

- GIVEN valid source containing static, string, computed, or valid lone-surrogate property keys used by callable declarations, including `mixed\uD800\uFFFD` and standalone `replacement\uFFFD`
- WHEN the provider discovers those callables
- THEN the property-key names and complete callable identities remain consistent with the existing provider contract
- AND a U+FFFD scalar in a key containing a lone surrogate is encoded as replacement character plus literal `fffd`, matching OXC `0.147.0`
- AND a standalone U+FFFD scalar remains unchanged when its key contains no lone surrogate

### Requirement: Complexity and nested-callable boundaries remain stable

The TypeScript provider MUST preserve classic McCabe v1 complexity semantics. Complexity MUST start at `1` and add one for each `if`, conditional expression, `for`, `for-in`, `for-of`, `while`, `do-while`, non-default `switch` case, `catch`, and `&&` or `||` expression. `switch`, `else`, `default`, `??`, returns, and TypeScript-only type syntax MUST NOT add complexity. A callable's complexity MUST exclude all nested callable bodies.

#### Scenario: Complexity rules and nested boundaries do not change

- GIVEN nested callables contain both counted and non-counted constructs
- WHEN the provider calculates complexity for each callable
- THEN each callable receives the same classic McCabe v1 value as before the upgrade
- AND constructs inside a nested callable contribute only to that nested callable's value

### Requirement: Istanbul correlation and evidence accounting remain stable

The TypeScript provider MUST preserve Istanbul JSON correlation, including Vitest Istanbul input, normalized path matching, UTF-16 column to UTF-8 byte-span mapping, and assignment of each statement to its deepest owning callable. It MUST continue to reject raw V8 coverage, malformed or ambiguous correlation, and coverage files without matching source. Coverage MUST use owned statement counts only; a statement is covered when its count is greater than zero, and coverage remains the number of covered owned statements divided by the total owned statements. Function and branch hit counts MUST NOT affect statement coverage. Every callable in declared source files MUST be measured or reported as omitted: missing coverage files use `coverage-file-missing`, and callables with no owned statements use `no-owned-statements`. Evidence MUST satisfy `expected = measured + omitted + excluded`, with `excluded = 0`.

#### Scenario: Correlation and statement measurements are unchanged

- GIVEN valid Istanbul coverage and matching TypeScript source with nested callables
- WHEN the provider correlates statements and calculates coverage
- THEN statements map to the same callable and UTF-8 span as before the upgrade
- AND nested statements belong only to the deepest callable
- AND coverage uses the same statement counts without using function or branch hits

#### Scenario: Both omission reasons preserve exact IDs and stable order

- GIVEN the tests use the `covered.ts` and `omitted.ts` sources with a valid Istanbul report that uses the matching relative path for `covered.ts` and covers only its `covered` callable
- WHEN the provider analyzes the fixture
- THEN the `empty` callable is omitted with reason `no-owned-statements` and ID `typescript:fixtures/typescript/vitest/src/covered.ts#empty@55-80`
- AND the `omitted` callable is omitted with reason `coverage-file-missing` and ID `typescript:fixtures/typescript/vitest/src/omitted.ts#omitted@7-49`
- AND the complete omission ID values are asserted, not only substrings
- AND omissions are ordered bytewise by the complete symbol ID
- AND the evidence counts are `expected = 3`, `measured = 1`, `omitted = 2`, and `excluded = 0`

### Requirement: Result schema, deterministic output, and CLI outcomes remain stable

The TypeScript profile MUST remain `typescript-oxc-istanbul-v2` and MUST produce `codegauge-result/v2`; error documents MUST retain `codegauge-error/v1`. Complete, partial, incompatible, invalid-input, unsupported-profile, missing-input, and CLI-error outcomes MUST retain their existing result or error schema, status, exit code, and output-channel behavior. Symbols and omissions MUST remain ordered bytewise by ID. Reordering equivalent inputs MUST NOT change canonical output except for the existing timestamp field.

#### Scenario: Reordered inputs produce equivalent deterministic output

- GIVEN the same TypeScript source and Istanbul files are supplied in different input orders
- WHEN both analyses complete
- THEN symbols and omissions have the same bytewise ID order
- AND canonical JSON is identical after masking the timestamp
- AND the result uses `codegauge-result/v2`
- AND error documents, when emitted, use `codegauge-error/v1`

#### Scenario: Existing CLI outcome codes remain unchanged

- GIVEN an analysis produces a complete result, partial result, CLI error, missing input, unsupported profile, or invalid input
- WHEN the CLI emits the outcome
- THEN complete results exit with `0`, CLI errors with `2`, missing inputs with `3`, unsupported profiles with `4`, invalid inputs with `5`, and partial or incompatible outcomes with `6`
- AND JSON documents remain on stdout while diagnostics remain on stderr
