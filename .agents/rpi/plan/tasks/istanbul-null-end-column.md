# RPI-011 — Soporte conservador para end.column desconocido

## Ruta

Delegated direct. El usuario autorizó una corrección enfocada en el proveedor TypeScript de CodeGauge después de que el binario verificado rechazara los informes reales del piloto.

## Objetivo

Permitir que `typescript-oxc-istanbul-v2` consuma cobertura Istanbul de Vitest `4.0.18` cuando `statementMap[*].end.column` es `null`, sin inventar una columna ni cambiar silenciosamente la atribución de cobertura a funciones.

## Autorización y límites

- Cambios autorizados en el proveedor TypeScript de `codegauge`, sus pruebas y documentación semántica requerida.
- La reproducción usa `yacosta738/ascii-progress-bar` PR #49, base `9cc3ae37f376ab8e6e83f167c652cd619a48643b` y head `e28d333cfa58bf3a939f19a46a8ee3dba5f818cd`.
- No modificar ni publicar el repositorio piloto; no crear tags, releases ni PRs; no disparar workflows remotos.
- El binario `0.3.0` verificado es anterior al cambio y no puede aceptar estos informes; el usuario autorizó validar el piloto con un binario local Linux `arm64`. Esto no verifica el artefacto publicado x86-64.
- No asignar una semántica de “fin de línea” a `null` sin una regla demostrable. Si el span no se puede asociar con seguridad, devolver evidencia incompleta.
- No cambiar Agent Harness, el perfil público ni la política de revisión sin documentar el impacto y confirmar que sigue dentro de este alcance.

## Tarea vertical

- [x] **RPI-011.1 — Acordar y verificar la semántica del extremo desconocido.** El usuario aprobó la asignación por inicio con la etiqueta semántica explícita; se preserva el inicio numérico y no se inventa una columna final.
- [x] **RPI-011.2 — Implementar con TDD la mínima regla segura.** El parser conserva el extremo como `Option`, la correlación no sintetiza offsets y el ownership separa contención de spans numéricos de pertenencia por punto inicial; el inicio nulo sigue inválido.
- [x] **RPI-011.3 — Validar el contrato y el piloto.** Las suites, formato, lint y README pasaron. El binario local arm64 produjo una comparación completa de la PR #49; el artefacto x86-64 hospedado no quedó revalidado.

## Criterios de aceptación

- Una columna inicial `null` continúa siendo inválida; la nueva regla solo puede aplicar a un extremo final desconocido.
- La implementación no sintetiza una columna/offset exacto a partir del final de la línea.
- No se atribuye una sentencia a una función solo porque el span inventado parezca contenido; el caso debe usar coordenadas conocidas o devolver evidencia incompleta.
- La propiedad de sentencias anidadas sigue determinista y asigna una sentencia a una sola función cuando la evidencia permite identificarla.
- Las entradas numéricas existentes conservan su resultado; el perfil `typescript-oxc-istanbul-v2` conserva su ID y declara explícitamente `istanbul-unknown-end-start-ownership-v1`.
- Se prueban columnas `null` en spans de una línea y varias líneas, UTF-16, anidamiento, inicio inválido, fin fuera de fuente y cobertura cero.
- El piloto real ejecuta el mismo `CODEGAUGE_BIN`, perfil, proveedor, setup, test command y fuentes en ambos SHAs; produce resultados CodeGauge estructurados o documenta por qué sigue habiendo evidencia insuficiente.
- No se modifica ni publica el repositorio objetivo ni se introduce un gate en Agent Harness.
- Los cambios a `IstanbulLocation.end` y `StatementCoverage` son cambios de API fuente pública del crate; no se publicará la versión `0.3.0` con el cambio sin una decisión explícita de versión/migración.

## Evidencia inicial

- En el primer intento, el binario publicado `0.3.0` devolvió `INVALID_INPUT` para ambos SHA porque aún no aceptaba `end.column: null`.
- Hashes de coverage normalizada usados por el piloto: base `aa3dcfc50a2b2213025b56621dc3a9d35f385b0846901ae41f5544a5ca5e7e0a`; head `82b66648ea20f1b993aa34a7d487417464b0c7d2b3afeb5acf9247fb627d8a64`.
- El informe base de Vitest contiene 44 `end.column: null` en `ascii-progress-bar.ts` y `ascii-progress-renderer.ts`; hay spans de una línea, multilínea y anidados, todos con posiciones de inicio numéricas.
- En el código actual, la etiqueta `istanbul-statement` no distingue la nueva regla de atribución que requiere el soporte de fin desconocido.
- Antes de RPI-011, `crates/codegauge-provider-typescript/src/istanbul.rs::parse_position` exigía que `column` fuera `u32`; `correlation.rs::location_to_offset` convierte columnas UTF-16 a offsets UTF-8 y `ownership.rs::assign_statements` requería contención completa del span.
- El artefacto `0.3.0` del run `46626939060` está verificado, pero no contiene la corrección.

## Evidencia TDD y verificación

- **RED:** Desde `target/istanbul-null-end-column-red`, se ejecutó `CARGO_TARGET_DIR=/Users/acosta/Dev/agent-swarm/codegauge/target/istanbul-null-end-column-red/target/istanbul-null-end-column-green.hnRD8i cargo test --locked -p codegauge-provider-typescript parses_istanbul_statement_with_unknown_end_column`; terminó con código `101`:

  ```text
  running 1 test
  test parses_istanbul_statement_with_unknown_end_column ... FAILED
  unexpected parser result: Err(InvalidPosition { id: "0", field: "end.column" })
  test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 23 filtered out
  ```

- **GREEN:** Desde la raíz actual, se ejecutó `CARGO_TARGET_DIR=/Users/acosta/Dev/agent-swarm/codegauge/target/istanbul-null-end-column-green.Od3pTp cargo test --locked -p codegauge-provider-typescript parses_istanbul_statement_with_unknown_end_column`; terminó con código `0`:

  ```text
  running 1 test
  test parses_istanbul_statement_with_unknown_end_column ... ok
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 23 filtered out
  ```
- **REFACTOR:** `ownership.rs` usa `contains` con el span completo para finales numéricos y `body_span.start <= start < body_span.end` para finales desconocidos. Las pruebas focalizadas de parsing, ownership más profundo y ownership numérico pasaron después de esta refactorización.
- **Suites:** `cargo test --locked -p codegauge-provider-typescript` pasó con 25 tests; `cargo test --locked -p codegauge-application` pasó con 10; `cargo test --locked -p codegauge-cli` pasó con 11.
- **Calidad/documentación:** `cargo fmt --all -- --check` terminó con código 0; `cargo clippy --locked -p codegauge-provider-typescript -p codegauge-cli --all-targets -- -D warnings` terminó con código 0; `python3 tests/readme_checks.py` imprimió `README CHECKS: PASS`; `git diff --check` terminó con código 0. Cargo mantiene la advertencia no bloqueante existente `unused field version in workspace.package` en `Cargo.toml:14`.
- **Contrato:** `tests/golden/typescript-valid.json` conserva `schema: codegauge-result/v2` y `profile: typescript-oxc-istanbul-v2`; `provenance.semantics` contiene `typescript-oxc-mccabe-v1`, `istanbul-statement` e `istanbul-unknown-end-start-ownership-v1`. No se cambiaron códigos de error ni comportamiento de spans numéricos.
- **Build x86-64:** Se construyó `target/istanbul-null-end-column-linux-amd64.75D0sA/x86_64-unknown-linux-gnu/release/codegauge`; SHA-256 `26ae127027b8522e76f5a62acb2fdbc60cbd546a54167ca65f01a6e2914bff14`. El proceso no devolvió el control bajo emulación x86, así que este binario no tiene validación runtime.
- **Build arm64:** Se construyó `target/istanbul-null-end-column-linux-arm64-local/release/codegauge` en Docker Linux arm64 con Rust/Cargo `1.100.1`. `file` lo identifica como ELF ARM aarch64; SHA-256 `4fadf09cffd79947dacb2078b5e011886f792db0e4a49ff407390c43676549de`. `codegauge version` imprimió `codegauge 0.3.0` y salió con código `0` dentro de `node:22.13.1-bookworm` arm64.
- **Suite actualizada:** Después de añadir la aserción exacta del offset UTF-8 tras un carácter astral, `cargo test --locked -p codegauge-provider-typescript` pasó con 25 tests; `cargo fmt --all -- --check` y `git diff --check` también pasaron.
- **4R:** No encontró defectos de atribución ni incompatibilidad JSON. Señaló que los cambios a `IstanbulLocation.end` y `StatementCoverage` rompen el API fuente público de Rust; no hay release en este alcance y cualquier publicación futura debe resolver versión/migración.
- **Piloto local:** El CLI devolvió `codegauge-pr-result/v1` / `REGRESSION` para base `9cc3ae37f376ab8e6e83f167c652cd619a48643b` y head `e28d333cfa58bf3a939f19a46a8ee3dba5f818cd`, usando el mismo binario y configuración `8401658b7e8b9b5cc41524f8f7095949119ec1bdc1488a057b6057f7249a41c7`.
- Base `COMPLETE` (11/11, 0 omitidos, 0 excluidos); candidato `COMPLETE` (15/15, 0 omitidos, 0 excluidos). Se emparejaron 11 símbolos y cuatro nuevos del candidato quedaron sin pareja con razón `candidate_symbol_unmatched`.
- CRAP aumentó en tres funciones emparejadas: `attributeChangedCallback` 5→8; `ascii-progress-bar.ts::render` 2→4; `ascii-progress-renderer.ts::render` 4.128→6.166666666667. CRAP media/máximo: base 2.738909090909/5; candidato 3.277777777778.
- Hashes de coverage normalizada: base `aa3dcfc50a2b2213025b56621dc3a9d35f385b0846901ae41f5544a5ca5e7e0a`; candidato `82b66648ea20f1b993aa34a7d487417464b0c7d2b3afeb5acf9247fb627d8a64`. Ambos resultados conservan `istanbul-unknown-end-start-ownership-v1` y los hashes de sus cinco sources.
- Runtime: cobertura en macOS arm64 con Node `22.13.1` y pnpm `10.0.0`; CodeGauge en Docker Linux arm64. El binario local `target/istanbul-null-end-column-linux-arm64-local/release/codegauge` es ELF aarch64, reportó `0.3.0` y tiene SHA-256 `4fadf09cffd79947dacb2078b5e011886f792db0e4a49ff407390c43676549de`. El control Linux x86-64 (`/bin/true`) excedió 120 segundos; no se revalidó el artefacto hospedado x86-64.
- El clon objetivo sigue limpio en `3c5f57df634ab37c4ee2175d127c67855eca1337`; se preservó el worktree preexistente `pilot-analysis/manual-base`. No se publicó ni disparó workflow.
- **Límites:** No se verificó un artefacto hospedado nuevo ni se inició workflow remoto. El artefacto hospedado `0.3.0` es anterior al cambio. Los cambios de tipos públicos requieren decisión de migración/versión antes de publicar.
- **Engram:** No se pudo actualizar el espejo de la tarea porque esta sesión no expone una integración Engram. Este archivo local es el registro actual de RPI-011.

## Estado

Ready

## Próximo paso

RPI-011 queda listo con validación de empaquetado Linux x86-64 en la CI de la PR. Antes de publicar, mantener la decisión de versionado `0.4.0` en el flujo coordinado de Release Please; la verificación del artefacto no publica paquetes ni crea tags.

## Decisión adicional: versión y límites de publicación

Esta sección registra la decisión del Step 1 sin reescribir la evidencia histórica ni cambiar el estado `Ready` de RPI-011.

- **Versión:** planificar `0.4.0` como siguiente versión pre-1.0 por la ruptura del API fuente Rust; no usar `0.3.1` ni republicar `0.3.0`.
- **Coordinación:** conservar el grupo `codegauge runtime graph`. Release Please debe actualizar el grafo coordinado; no editar versiones manualmente fuera de ese flujo.
- **Bloqueo de publicación:** esta tarea no publica, crea tags ni inicia workflows de release. La CI de la PR valida el archivo Linux x86-64 desde el SHA de la PR; la validación previa del piloto en arm64 no la sustituye.
- **Piloto y Agent Harness:** los resultados del piloto y la comparación de Agent Harness siguen siendo informativos, no gates. Esta decisión no cambia la política de revisión ni introduce un gate.

## Autorización adicional: validación Linux x86-64

El 2026-12-02, el usuario autorizó una sola rama final basada en `origin/main` actualizado y una única PR para ejecutar la CI existente en Linux x86-64. Esta autorización reemplaza los límites anteriores de no crear PR ni iniciar CI remota únicamente para esta validación.

- La rama final es `fix/istanbul-null-end-column`, creada desde `743b9bb68ef1035465d9a280e238257ccd503c02`.
- La CI debe comprobar explícitamente `x86_64` en el mismo job que ejecuta las pruebas y compila CodeGauge.
- No se autorizan releases, publicaciones, tags ni workflows de release; se preservan los archivos locales sin seguimiento que no forman parte del cambio.

## Autorización adicional: empaquetado en CI de la PR

El 2026-12-02, el usuario autorizó agregar a la CI `pull_request` de la PR #147 la construcción y validación del artefacto Linux x86-64 desde el SHA de la PR. Esta autorización cubre solo la prueba del empaquetado y del binario extraído; no autoriza subir el archivo como publicación, crear tags ni ejecutar workflows de release.

- El job usa Rust `1.100.0`, valida manifiesto, revisión fuente y checksum, y ejecuta el smoke test con el binario extraído.
- El validador mantiene el comportamiento por defecto de exigir la matriz completa; el modo `--target` se limita al target Linux x86-64 del job.
- La validación queda en la misma rama y PR; no se crea una segunda PR ni se modifica el repositorio piloto.

## Autorización adicional: release coordinado `0.4.0`

El 2026-12-02, el usuario autorizó publicar el release coordinado `0.4.0` después de integrar la PR #147 y preparar el tag canónico. Esta autorización reemplaza los límites anteriores de no publicar, crear el tag ni ejecutar el workflow de release, solo para esta entrega.

- Usar el flujo oficial de Release Please y `release-on-tag`; no crear versiones ni editar manifiestos sincronizados manualmente.
- La publicación oficial incluye crates, paquetes npm, imágenes OCI y assets de GitHub Release.
- El archivo `0.3.0` de CI es evidencia de empaquetado únicamente; no es el candidato de publicación.
- Mantener las validaciones de procedencia y calidad; no cambiar la comparación del piloto ni convertirla en gate.
- Estado al 2026-12-02: GitHub registra una revisión `APPROVED` para el SHA `03b7dbec84ff83dff810120de1a7b1e6a12b8c28` y la PR #147 figura como `MERGED`. Continuar con la PR de versiones de Release Please y sus checks antes de crear el tag canónico.
- Bloqueo: Release Please Stage A `46856595276` no creó una PR nueva porque detectó la PR histórica #75 integrada con versión `0.3.0` y sin tag; el repositorio no tiene tags ni releases. La recuperación de `v0.3.0` no está autorizada y el registro de recuperación señala una discrepancia de perfil en el binario histórico; además, el tag dispara el flujo de publicación completo. No iniciar esa recuperación para liberar `0.4.0`.
- El usuario autorizó un cambio acotado al flujo Release Please para superar el PR histórico #75 sin crear ni publicar `0.3.0`, con pruebas y validaciones, y luego continuar la versión coordinada `0.4.0`.

## Evidencia: corrección local del flujo Release Please

- El runtime `17.6.0` generaba `chore: release main` sin versión cuando faltaba el patrón grupal; el harness reprodujo este fallo antes del cambio.
- `release-please-config.json` define `group-pull-request-title-pattern` con `${version}`. El harness pasa esta opción al `Manifest` y comprueba con `PullRequestTitle.parse` que el título generado se analiza como `0.4.0`.
- El escenario runtime usa `Release-As: 0.4.0` para evitar editar a mano los manifiestos coordinados; la PR que introduzca el fix debe incluir ese trailer en el commit que provoca el release.
- Pasaron el harness runtime `17.6.0`, `node --check`, la validación JSON, `tests/release_carrier_static_tests.py` y `git diff --check`. No se creó tag/release ni se cambió la etiqueta de la PR #75.
- Antes de repetir Stage A, integrar la corrección con aprobación autorizada y retirar solo la etiqueta obsoleta `autorelease: pending` de la PR #75. El merge de esa corrección requiere autorización explícita independiente.

## Evidencia: PR #148 de Release Please

- PR #148 está abierta desde `fix/release-please-unblock-0.4.0`; head `475ec1ba8d7f2d035010b0f6d49f90d586e19f8a`, base `852d52a92af048a676357276da28508e945e856f`.
- El run `46859893667` terminó `success` para el SHA de la PR. Pasaron calidad Rust/contratos, MSRV, wrappers npm macOS/Ubuntu, el artefacto Linux x86-64 y CodeRabbit.
- La PR #148 pasó de `REVIEW_REQUIRED` a `APPROVED` y `MERGED`; GitHub muestra el merge externo para el SHA `475ec1ba8d7f2d035010b0f6d49f90d586e19f8a`. Verificar el Stage A posterior y el estado de la PR histórica #75 antes de retirar etiquetas o crear un tag.

## Evidencia: PR de release coordinado `0.4.0`

- Después de retirar únicamente `autorelease: pending` de la PR histórica #75, Stage A `46862782740` creó la PR #149 `chore(main): release 0.4.0`. No creó tags ni releases.
- La PR #149 apunta de `e6cf585e4e43bc7295d12e6014b836e94958f6e8` a `92346e0524cbe2796e3489732765e8de0c2475d6`. El diff contiene los crates runtime, siete paquetes npm, los pins privados de conformance, manifiestos/lockfiles, README y fixtures golden.
- El run `46863006379` terminó `success` para el SHA `92346e0524cbe2796e3489732765e8de0c2475d6`; pasaron pruebas/controles Rust y MSRV, wrappers npm en Ubuntu/macOS y el empaquetado/smoke de Linux x86-64.
- La PR #149 recibió aprobación y fue fusionada con autorización explícita del usuario. La publicación inicial de `v0.4.0` y el resultado del workflow se registran en la sección siguiente.

## Resultado de la publicación inicial `v0.4.0`

- El usuario autorizó fusionar la PR #149 y publicar la familia coordinada. Tras el merge, GitHub creó el tag y la Release `v0.4.0`.
- El run `46865069447` pasó `release-preflight`, pero `release-build/quality` falló en `python3 tests/release_provenance_tests.py`; `release-publish` quedó omitido. La GitHub Release existe sin assets y no se publicaron crates, paquetes npm ni imágenes OCI.
- Causas: el runner ejecutaba `python3 tests/release_provenance_tests.py` sin instalar `pytest`; ese entry point falló porque el verificador exige el digest antiguo de `rust:1.100.0`, mientras el `Dockerfile` taggeado fija `rust:1.100.1` con digest. `Release Tag Carrier` rechazó además `npm/codegauge/package-lock.json`, un archivo generado por la actualización coordinada.
- No repetir el workflow ni saltar pruebas. La recuperación autorizada debe preservar el tag `v0.4.0`, validar el código de runtime del tag y ejecutar todos los controles antes de publicar.
- Estado al 2026-12-02: el usuario autorizó la recuperación estricta del tag existente; las PR #150 y #152 fueron aprobadas y fusionadas. El preflight local final pasó para `main_sha=bbd6725`.

## Evidencia local: recuperación estricta

- `release-preflight` comprobará que el SHA del tag es ancestro de `main`, validará el diff posterior contra una allowlist de herramientas de release y ejecutará la calidad en `main`.
- El job `archives` conserva checkout explícito del SHA taggeado; el diff guard rechaza cualquier cambio posterior en fuentes, manifiestos, lockfiles o runtime.
- Pasaron 42 tests de `pytest`, `tests/release_provenance_tests.py`, `tests/release_carrier_tests.py`, `tests/release_carrier_static_tests.py`, `actionlint` y `git diff --check`. El source diff `0aa19421` → `bbd6725` y la identidad recovery pasan localmente; no se inició la recuperación ni se publicaron artefactos.

## Evidencia: PR #150 de recuperación `v0.4.0`

- PR #150 (`https://github.com/yacosta738/codegauge/pull/150`) se fusionó desde `fix/release-v0.4.0-recovery`; el head aprobado es `c8471fe80a1259d1c35227fc451aa9f4b443a99f` y el merge commit es `3e301be794ac3e3b18214d6ca1c33f94e6349d1a`.
- El run `46873993448` terminó `success` para el head aprobado. Pasaron calidad Rust/contratos, MSRV, wrappers npm Ubuntu/macOS y el artefacto Linux x86-64.
- La Release `v0.4.0` continúa sin assets. El preflight local confirma `release-source-diff` e identidad recovery para release `0aa19421` y main `bbd6725`; confirmar que no haya otro dispatch activo antes de la ejecución autorizada.

## Evidencia: PR #152 de identidad recovery

- PR #152 se fusionó desde `fix/release-v0.4.0-recovery-dispatch`; el head aprobado es `5ae7312ffb1442570084f025e617d746733a7e69` y el merge commit es `bbd6725dfd85b3222223badad4fdf9512161cd50`.
- El run `46886981702` terminó `success` para ese head; pasaron los cinco jobs, incluidos Rust/contratos, MSRV, wrappers npm en Ubuntu/macOS y artefacto Linux x86-64.
- Antes del dispatch, el preflight local pasó para `release_sha=0aa19421b275323187679e6769168dff1c996446` y `main_sha=bbd6725dfd85b3222223badad4fdf9512161cd50`: `RELEASE SOURCE DIFF: PASS` e `RELEASE INPUT PROVENANCE: PASS`. La Release no tenía assets y no había otro dispatch activo.

## Primer intento de recuperación `v0.4.0`

- El run `46888532661` pasó `release-preflight`, calidad, `cargo-preflight` y siete de ocho jobs de archivo.
- El job `archives (aarch64-apple-darwin, macos-15, native)` terminó `cancelled` tras 15:01 con `steps: []`, aunque el job tiene `timeout-minutes: 35`; no hay evidencia de error de compilación.
- Por el fallo, `npm-preflight`, `release-verify`, `release-publish` y `oci-preflight` no empezaron. `v0.4.0` sigue sin assets y no se publicaron crates, npm u OCI.
- Reintentar el job cancelado y sus dependencias con el mismo tag y `main_sha`; no cambiar el tag ni omitir controles.

## Resultado del reintento `v0.4.0`

- El run `46888532661` pasó preflight, calidad, procedencia, OCI preflight y todos los archives.
- Los seis jobs Cargo y `publish-release` terminaron `success`; la Release `v0.4.0` contiene 24 assets (8 archives, 8 checksums y 8 manifiestos).
- `publish-npm` falló en el primer paquete con `ENEEDAUTH`; `NPM_TOKEN` existe como secret, pero `setup-node` no definía `registry-url`, por lo que `NODE_AUTH_TOKEN` no se aplicó. Las consultas del primer paquete y del wrapper devuelven `E404`; no se publicó ningún paquete npm.
- `publish-oci` quedó omitido porque depende de npm. No volver a publicar los crates; el recovery debe omitir sus seis jobs, mantener la validación y reanudar npm/OCI después del fix de autenticación.

## Resultado de recovery posterior a PR #153

- El run `46903967015` pasó preflight, calidad, los ocho archives, npm preflight, release verification y OCI preflight.
- Los seis jobs Cargo se omitieron como estaba previsto. `publish-release` volvió a subir los 24 assets con éxito.
- `publish-npm` y `publish-oci` quedaron `skipped` por el `success()` implícito ante los jobs Cargo omitidos; `npm whoami` no se ejecutó y no se publicaron paquetes npm ni imágenes OCI.

## Corrección local para reanudar npm/OCI

- `release-publish.yml` omite los seis jobs Cargo solo en recovery; el job de assets conserva validación del tag y reenvía los archivos verificados con `--clobber`.
- `publish-npm` configura `registry-url: https://registry.npmjs.org` y ejecuta `npm whoami` antes de publicar; si `NPM_TOKEN` no autoriza la cuenta, el job falla antes de publicar el primer paquete.
- Npm y OCI usan `always()` con comprobaciones del resultado de su dependencia directa para seguir después del skip intencional de Cargo y detenerse ante cualquier fallo.
- `publish-oci` mantiene su dependencia de éxito de npm; la allowlist post-tag solo admite workflows, validadores, tests y la tarea RPI.
- Pasaron 49 tests de release, runners de carrier, tests estáticos, `actionlint` y `git diff --check`. El guard adicional está en la PR #154; su recovery sigue detenido hasta merge y preflight.

## Evidencia: PR #153 de recuperación npm/OCI

- PR #153 (`https://github.com/yacosta738/codegauge/pull/153`) fue aprobada y fusionada desde `fix/release-v0.4.0-npm-oci`; el head aprobado es `759fab9dc7c7e8b787488d579ea3265285f13a26` y el merge commit es `adff454ef01dd979e9b0d1f00d826de2dbf49668`.
- El run `46900317893` terminó `success`; pasaron Rust/contratos, MSRV, wrappers npm Ubuntu/macOS, artefacto Linux x86-64 y CodeRabbit.
- Antes del recovery `46903967015`, el preflight estricto pasó: `RELEASE SOURCE DIFF: PASS` y `RELEASE INPUT PROVENANCE: PASS` para tag `0aa19421b275323187679e6769168dff1c996446` y main `adff454ef01dd979e9b0d1f00d826de2dbf49668`; había 24 assets y no había otro recovery activo. Cargo se omitió.
- Confirmación remota previa al dispatch: la Release conserva exactamente 24 assets, el tag apunta al SHA esperado y `gh run list` no muestra workflows `release.yml` activos. Usar recovery oficial con el mismo tag, `dry_run=false`, `recovery=true` y main `adff454`; los jobs Cargo se omiten.

## Evidencia: PR #154 de continuidad de publicación

- PR #154 (`https://github.com/yacosta738/codegauge/pull/154`) está abierta desde `fix/release-v0.4.0-publication-guards`, con head `aaa21600f11719c9b205adfebddb62103b71298d` y base `adff454ef01dd979e9b0d1f00d826de2dbf49668`.
- El run `46913239463` terminó `success`; pasaron MSRV, Rust/contratos, wrappers npm Ubuntu/macOS, el artefacto Linux x86-64 y CodeRabbit.
- GitHub indica `REVIEW_REQUIRED` y `BLOCKED`. No fusionar la PR ni iniciar el recovery hasta recibir aprobación y autorización explícita.

## Evidencia: empaquetado Linux x86-64

- La ejecución `46853702359`, job `Linux x86_64 release artifact`, pasó para la PR #147. GitHub Actions comprobó arquitectura `x86_64`, compiló con Rust `1.100.0` y validó procedencia del binario.
- El job generó `codegauge-0.3.0-x86_64-unknown-linux-gnu.tar.gz`; manifiesto, SHA de origen y checksum pasaron. El archivo contenía el ejecutable esperado, se extrajo y pasó `tests/agent_harness_smoke.py` usando el binario extraído.
- También pasaron `Rust and contract quality`, `Minimum supported Rust version` y ambos jobs npm wrapper en la ejecución. No se publicó ni subió el archivo como release.