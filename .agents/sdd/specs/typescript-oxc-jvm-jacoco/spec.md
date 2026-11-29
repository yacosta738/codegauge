# TypeScript Oxc and JVM JaCoCo

## Purpose

Define collection and two profiles without changing CRAP policy.

## Requirements

### Requirement: Typed collection

El modelo MUST exponer `InputRole`, `AnalysisInput { role, path }` y `CollectionRequest`. Los roles admitidos son solo `coverage` y `source`; las rutas son explícitas y de solo lectura. El contenedor de colección por rol y cardinalidad es extensible. `class-files`, `complexity`, `execution-data` y `metadata` son candidatos futuros; no son roles ni requisitos actuales.

#### Scenario: Provider receives declared inputs

- GIVEN `coverage=a.json`, `source=src`
- WHEN a collection request is built
- THEN provider receives typed roles and exact digests

### Requirement: Deterministic errors

Descriptors MUST declare required roles/cardinality. Missing, duplicate, unknown, malformed, unavailable, or uncorrelatable inputs MUST fail deterministically; providers MUST NOT guess or downgrade.

#### Scenario: Invalid collection is rejected

- GIVEN a required input is missing/duplicated/unreadable/uncorrelatable
- WHEN collection starts
- THEN stable input error returns; no score/downgrade

### Requirement: JVM profile

Only `jvm-jacoco-v1` is canonical; `java-jacoco-v1` and `kotlin-jacoco-v1` MUST be unsupported. It requires `coverage`. Complexity is `missed + covered`; instruction coverage is `covered/(missed+covered)`. Identities remain `java:<class_vm>#<name><descriptor>`, including generated methods. Output/provenance use `jacoco-cyclomatic`/`jacoco-instruction` under the renamed profile.

#### Scenario: JVM report

- GIVEN valid JaCoCo XML
- WHEN collected with `jvm-jacoco-v1`
- THEN measurements/provenance use the renamed profile

### Requirement: Kover boundary

Documentation MUST state native Kover is not a CRAP profile because it lacks `COMPLEXITY`; instructions MUST NOT proxy complexity. Kover `useJacoco()` output is consumed as JVM JaCoCo, not a Kotlin alias.

#### Scenario: Native Kover is not silently accepted

- GIVEN Kover XML without `COMPLEXITY`
- WHEN it is analyzed as `jvm-jacoco-v1`
- THEN evidence is incompatible; no CRAP symbol is produced

### Requirement: Oxc complexity

`typescript-oxc-istanbul-v2` MUST ser el único perfil TypeScript admitido; `typescript-oxc-istanbul-v1` MUST ser no soportado. El perfil v2 MUST requerir `source`/`coverage` y descubrir funciones, flechas, métodos, constructores, getters y setters con rutas y spans. McCabe classic v1 empieza en 1 y suma cada `if`, ternario, bucle (`for`, `for-in`, `for-of`, `while`, `do`), `case` no predeterminado, `catch` y `&&`/`||`. `switch`, `else`, `default`, `??`, retornos y anotaciones/tipos/interfaces/genéricos/aserciones de TypeScript no suman. Los cuerpos anidados MUST excluirse de sus padres.

#### Scenario: AST rules are observable

- GIVEN nested callables contain listed constructs
- WHEN Oxc analyzes source
- THEN each has deterministic complexity/spans; no name-only collision

### Requirement: Istanbul correlation

El provider MUST aceptar solo JSON compatible con Istanbul, incluido Vitest Istanbul; raw V8 MUST rechazarse. Requiere claves de ruta y mapas/recuentos de sentencias, ignora `f`, `b` y los aciertos de funciones/ramas, y asigna cada sentencia al callable más profundo. La cobertura es el número de sentencias propias con recuento `> 0` dividido por el total de sentencias propias. La correlación de ruta/span MUST ser inequívoca; artefactos malformados y archivos de cobertura sin fuente correspondiente MUST fallar.

Cada callable de todas las fuentes `source` declaradas MUST formar parte del universo esperado. Un archivo Istanbul ausente MUST generar una omisión por callable con razón `coverage-file-missing`; un callable sin sentencias propias MUST generar una omisión con razón `no-owned-statements`. Los resultados TypeScript v2 MUST usar `codegauge-result/v2` e incluir `analysis.evidence` tipado con `expected`, `measured`, `omitted`, `excluded` y `omissions`; cada omisión MUST incluir `symbol_id` y una razón legible por máquina. MUST cumplirse `expected = measured + omitted + excluded`; `excluded` MUST ser cero porque no existe una política explícita.

#### Scenario: Nested statements use deepest ownership

- GIVEN parent/nested callable statement spans
- WHEN statements are assigned
- THEN nested statements belong only to nested; zero-owned callables are omitted with `no-owned-statements`, not zeroed

#### Scenario: Evidencia de callable ausente

- GIVEN una fuente declarada contiene callables ausentes del informe de cobertura o sin sentencias propias
- WHEN TypeScript v2 analiza las fuentes
- THEN cada callable aparece como medido u omitido con su razón, y las omisiones se ordenan por `symbol_id`

#### Scenario: Callables TypeScript sin mediciones

- GIVEN el universo esperado de callables no está vacío y todos los callables se omiten
- WHEN TypeScript v2 analiza las fuentes
- THEN devuelve JSON `PARTIAL`, exit `6`, recuentos/razones de evidencia y omite `summary.crap`
- AND un universo esperado vacío conserva `INCOMPATIBLE_MEASUREMENTS`

### Requirement: CRAP core

The application MUST feed measurements into unchanged `crap-original-v1`, `cc²(1-cov)³ + cc`; thresholds, policy, downloads, autodetection, and LLM behavior remain absent.

#### Scenario: Score is calculated centrally

- GIVEN compatible measurements
- WHEN analysis completes
- THEN CRAP/summaries match existing semantics and formatting

### Requirement: CLI contract

`analyze` MUST aceptar `--input role=path` repetidos; no se requieren flags del provider ni manifiesto. Asignaciones/formato malformados son `CLI_ERROR=2`; rutas ausentes `3`; perfiles no soportados `4`; artefactos inválidos `5`; resultados parciales o mediciones incompatibles `6`; resultados completos `0`. Un documento JSON MUST ir a stdout; los diagnósticos van a stderr. TypeScript v2 MUST devolver `PARTIAL` con exit `6` cuando existen omisiones aunque no haya callables medidos; el universo esperado vacío MUST conservar `INCOMPATIBLE_MEASUREMENTS`.

#### Scenario: Multi-input invocation

- GIVEN repeated `--input role=path` and `--format json`
- WHEN the command runs
- THEN one newline-terminated JSON is stdout-only; diagnostics are stderr-only

### Requirement: Determinism and compatibility

Inputs/diagnostics MUST tener un orden estable por rol/ruta; los símbolos y omisiones MUST ordenarse byte a byte por ID; las rutas usan `/` sin `realpath`; los digests cubren los bytes exactos. Las fixtures MUST cubrir artefactos válidos, anidados, malformados, hostiles, ausentes e incompletos. Las pruebas de conformidad, goldens, schemas, README y lista de perfiles MUST cubrir ambos perfiles, procedencia por rol, renombre, Kover/Vitest y códigos de salida. La procedencia de una sola entrada MUST seguir siendo consumible mientras una lista adicional por rol registra todas las entradas. El perfil TypeScript v1 deja de aceptarse; la contabilidad completa de evidencia se publica bajo el perfil v2. JaCoCo conserva `codegauge-result/v1`.

#### Scenario: Reordered inputs remain identical

- GIVEN the same files in different input order
- WHEN both analyses run
- THEN timestamp-masked JSON/results are identical
