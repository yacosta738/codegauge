# Delta for TypeScript Oxc and JVM JaCoCo

This delta records JaCoCo provider behavior that the compatibility change MUST preserve. It does not change public behavior. The exact `quick-xml` pin and any API adaptation are implementation details, not public requirements.

## ADDED Requirements

### Requirement: JaCoCo XML DTD and reference handling

The JaCoCo provider MUST accept only the exact JaCoCo public `report.dtd` DOCTYPE, with the identifier `report PUBLIC "-//JACOCO//DTD Report 1.1//EN" "report.dtd"`, and MUST treat it as inert. The provider MUST NOT parse or resolve a DTD or fetch external entities. Every other DOCTYPE MUST be rejected. Every `GeneralRef` event, including named and character references in element content, MUST make the input invalid.

#### Scenario: Exact JaCoCo DOCTYPE is inert

- GIVEN a valid JaCoCo report with the exact JaCoCo public `report.dtd` DOCTYPE
- WHEN the provider parses the report
- THEN the report is accepted without parsing or resolving the DTD
- AND no external resource is fetched

#### Scenario: Other DOCTYPEs and general references are rejected

- GIVEN a report with any other DOCTYPE or a named or character reference in element content
- WHEN the provider parses the report
- THEN the provider returns invalid input
- AND it does not resolve the reference or external resource

### Requirement: JaCoCo XML UTF-8 input validation

The provider MUST accept only valid UTF-8 input bytes. A UTF-8 BOM MAY appear at the start of the input and MUST be accepted without changing the report observations. If an XML declaration specifies an encoding, that encoding MUST be quoted UTF-8, case-insensitively; an unsupported or malformed encoding declaration MUST be rejected.

#### Scenario: UTF-8 input with an optional BOM

- GIVEN the same valid report as UTF-8 bytes, with or without a UTF-8 BOM at the start
- WHEN the provider parses each input
- THEN both inputs produce the same observations

#### Scenario: Invalid bytes or encoding declaration

- GIVEN input containing invalid UTF-8 bytes or an unsupported or malformed declared encoding
- WHEN the provider parses the input
- THEN the provider returns invalid input

### Requirement: JaCoCo text and CDATA content

Text and CDATA content MUST contain only ASCII whitespace. The provider MUST reject non-whitespace content in either event.

#### Scenario: Whitespace-only text and CDATA

- GIVEN a report whose text and CDATA content is empty or contains only ASCII whitespace
- WHEN the provider parses the report
- THEN the content is accepted without changing the observations

#### Scenario: Non-whitespace text or CDATA

- GIVEN a report with non-whitespace text or CDATA content
- WHEN the provider parses the report
- THEN the provider returns invalid input

### Requirement: JaCoCo attribute entity filtering and limits

The provider MUST retain its existing attribute entity filter and XML 1.0 normalization behavior. Before normalization, only the predefined XML entity spellings `&lt;`, `&gt;`, `&amp;`, `&apos;`, and `&quot;` are permitted; other named or numeric references MUST be rejected. After normalization, an attribute value containing `&` MUST remain invalid. The provider MUST reject duplicate attribute names, duplicate class names, duplicate method identities, and duplicate counter types. It MUST allow no more than 64 attributes per element, and each attribute name, raw value, and normalized value MUST be no more than 4,096 bytes.

#### Scenario: Predefined attribute entities preserve normalized identity

- GIVEN a valid report whose class name uses predefined `&lt;` and `&gt;` attribute entities
- WHEN the provider parses the report
- THEN the entities are normalized as before
- AND the resulting method identity uses the normalized class name

#### Scenario: Invalid or duplicate attributes

- GIVEN a report with an unapproved entity reference, a normalized value containing `&`, a duplicate attribute or identity, or an attribute limit exceeded
- WHEN the provider parses the report
- THEN the provider returns invalid input

### Requirement: JaCoCo parser bounds and hierarchy

The provider MUST preserve the existing bounds: input MUST NOT exceed 64 MiB; at most 128 elements MAY be open at once; each report MUST contain no more than 100,000 class elements and 100,000 method elements; and each method MUST contain no more than 16 counter elements. It MUST retain the existing hierarchy: `report` is the sole root; `report` may contain `sessioninfo`, `group`, `package`, `class`, or `counter`; `group` may contain `group`, `package`, or `counter`; `package` may contain `sourcefile`, `class`, or `counter`; `sourcefile` may contain `line` or `counter`; `class` may contain `method` or `counter`; and `method` may contain `counter`. Unknown elements, invalid parent-child pairs, non-empty `sessioninfo`, `line`, or `counter` elements, unmatched ends, and additional roots MUST be rejected. Diagnostics MUST remain capped at 1,024 entries, with diagnostic symbol identifiers bounded to 256 characters.

#### Scenario: Report remains within bounds and hierarchy

- GIVEN a well-formed report within the existing input, depth, item, and attribute limits and using only permitted parent-child pairs
- WHEN the provider parses the report
- THEN it applies the existing JaCoCo parsing behavior

#### Scenario: A bound or hierarchy rule is exceeded

- GIVEN a report that exceeds any stated bound or violates the stated hierarchy
- WHEN the provider parses the report
- THEN the provider returns invalid input

## MODIFIED Requirements

### Requirement: JVM profile

Only `jvm-jacoco-v1` MUST be supported for this provider; `java-jacoco-v1` and `kotlin-jacoco-v1` MUST remain unsupported. The provider MUST require exactly one `coverage` input. It MUST preserve JaCoCo method identities in the form `java:<class_vm>#<name><descriptor>`, including overloads and generated methods. For valid required counters, cyclomatic complexity MUST remain `COMPLEXITY.missed + COMPLEXITY.covered`, and instruction coverage MUST remain `INSTRUCTION.covered / (INSTRUCTION.missed + INSTRUCTION.covered)`. Output and provenance MUST continue to use `jacoco-cyclomatic` and `jacoco-instruction` under `jvm-jacoco-v1`. Methods with missing or invalid required counters, zero complexity, or zero instruction total MUST retain their existing omission and diagnostic behavior, including `ZeroDenominator` for either zero case. Valid JaCoCo methods MUST produce the same symbols, measurements, diagnostics, and serialized `codegauge-result/v1` output as before this compatibility change.

Previously: `jvm-jacoco-v1` was the only canonical JVM profile; `java-jacoco-v1` and `kotlin-jacoco-v1` were unsupported. The profile required `coverage`, used the stated JaCoCo complexity, coverage, and identity rules, and emitted `jacoco-cyclomatic` and `jacoco-instruction` under `codegauge-result/v1`.

#### Scenario: Valid JaCoCo results remain compatible

- GIVEN the existing valid JaCoCo fixture with overloaded and generated methods
- WHEN the provider and analyzer process it under `jvm-jacoco-v1`
- THEN method identities, complexity, coverage, and diagnostics match the existing behavior
- AND the serialized result remains `codegauge-result/v1` and matches the existing golden after masking `provenance.analysis_timestamp`

#### Scenario: Indeterminate JaCoCo methods retain diagnostics

- GIVEN methods with missing or invalid required counters, zero complexity, or zero instruction total
- WHEN the provider processes the report
- THEN the same methods remain omitted
- AND the existing `MissingRequiredCounter`, `InvalidRequiredCounter`, and `ZeroDenominator` diagnostics remain unchanged

### Requirement: Kover boundary

Native Kover output without `COMPLEXITY` MUST remain incompatible with `jvm-jacoco-v1`; the provider MUST NOT infer complexity from other counters. Kover `useJacoco()` output MUST continue to be consumed as JVM JaCoCo, not as a Kotlin profile alias.

Previously: Native Kover was not a CRAP profile because it lacks `COMPLEXITY`, instructions MUST NOT proxy complexity, and Kover `useJacoco()` output was consumed as JVM JaCoCo rather than a Kotlin alias.

#### Scenario: Native Kover without complexity remains incompatible

- GIVEN native Kover XML with instruction, line, method, and class counters but no `COMPLEXITY`
- WHEN it is analyzed as `jvm-jacoco-v1`
- THEN analysis returns `INCOMPATIBLE_MEASUREMENTS`
- AND no complexity is inferred from another counter

#### Scenario: Kover JaCoCo output uses the JVM profile

- GIVEN a real report generated by Kover `0.9.11` with `useJacoco("0.8.14")`, containing `COMPLEXITY` and `INSTRUCTION` counters
- WHEN CodeGauge analyzes it with `jvm-jacoco-v1`
- THEN it returns `COMPLETE` with the expected JVM symbol identities and JaCoCo semantics
- AND no Kotlin-specific profile or symbol alias is introduced
