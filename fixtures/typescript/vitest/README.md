# Vitest Istanbul fixture

`coverage-final.json` was generated with Vitest `3.2.4` and
`@vitest/coverage-istanbul` `3.2.4` on Node `24.12.0`. The test in `test/coverage.test.ts`
executes `covered()`; `empty()` has no Istanbul statement, and `omitted.ts` is outside
`coverage.include`.

To reproduce from this directory without creating a lockfile:

```sh
npm install --no-save --package-lock=false --no-audit --no-fund vitest@3.2.4 @vitest/coverage-istanbul@3.2.4
./node_modules/.bin/vitest run --coverage.enabled --coverage.provider=istanbul --coverage.reporter=json --coverage.reportsDirectory=coverage --coverage.include=src/covered.ts
```

Vitest emits absolute file paths. The checked-in sample normalizes both `path` occurrences to
`fixtures/typescript/vitest/src/covered.ts` so the CodeGauge CLI can consume the fixture together
with the declared sources.