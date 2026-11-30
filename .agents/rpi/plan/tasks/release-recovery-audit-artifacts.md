# Release Recovery Audit Artifact Retention

## Route

Direct RPI infrastructure correction tracked under release readiness issue #117. This change only preserves audit files from the no-write and live recovery jobs; it does not change release ownership or execution authority.

## Objective

Ensure every completed release-recovery plan or live reconciliation uploads its machine-readable JSON and human-readable text audit records.

## Authorization Boundaries

- Workflow configuration and static validation are authorized.
- Do not create tags, releases, packages, images, or change credentials.
- Do not alter the live-job gate or widen permissions.
- Merges require separate explicit authorization.

## Tasks

- [x] Reproduce the missing-artifact evidence from the plan-only workflow run and preserve the no-write result.
- [x] Add a static regression check for both audit artifact paths and fail-closed missing-file handling.
- [x] Change the planning and live upload steps to explicit JSON/TXT paths with `if-no-files-found: error`.
- [x] Run release workflow static tests, provenance tests, `actionlint`, and `git diff --check`; wire the static contract check into CI; open a focused draft PR linked to #117.

## Acceptance Criteria

- The plan job uploads `recovery-audit.json` and `recovery-audit.txt`.
- The live job uploads `recovery-live-audit.json` and `recovery-live-audit.txt`.
- Both upload steps fail if the expected audit files are absent.
- Standard PR CI runs the release-recovery static contract test.
- The workflow retains read-only plan permissions, exact canonical tag/commit checks, explicit live authorization, and release ownership rules.
- Tests fail if the workflow returns to an unsupported brace-glob pattern or ignores missing audits.
- No tag, release, publication, credential, or merge change occurs.

## Evidence and Risks

- Issue #117 records that `scripts/recover_release.py --plan-only` returned `planned` and `no_writes: true` for the canonical `v0.3.0` identity.
- The workflow log showed the audit step produced `recovery-audit.json` and `.txt`, but `actions/upload-artifact` matched neither path when configured as `recovery-audit.{json,txt}`.
- `tests/release_carrier_static_tests.py` currently provides the reusable static guard for recovery workflow boundaries.
- Plan-only workflow run `46369435339` returned `planned`, `no_writes: true`; its artifact log reported no files matched the brace glob.
- Candidate `tests/release_carrier_static_tests.py`, `tests/release_provenance_tests.py`, `tests/distribution_checks.py`, and `actionlint` checks passed after the explicit-path fix. Both JSON/text artifact paths are listed and fail closed if missing.
- Draft PR [#128](https://github.com/yacosta738/codegauge/pull/128) is open on `fix/release-recovery-audit-artifacts`; hosted run `46372064301` passed Rust/contract quality and npm wrappers on Ubuntu and macOS, including the release-recovery static contract check. It is linked to issue #117 and does not authorize or perform the historical release.
- A hosted plan-only workflow run remains unavailable before merge because the plan job is restricted to `main`. The local `--plan-only` run verified both audit files and `no_writes: true`; no merge is authorized.
- Issue #117 received status comment [7271537468](https://github.com/yacosta738/codegauge/issues/117#issuecomment-7271537468) with the plan-only result, artifact fix, expected graph mismatch, and explicit statement that release-route authorization remains pending.
- The updated issue #117 notes that live recovery uses `RELEASE_PLEASE_TOKEN` to create the canonical tag; the tag push triggers `release-on-tag.yml` with `dry_run: false` and can publish Cargo/npm/OCI. No live execution is authorized until that complete downstream scope is explicitly approved.

## Status

Ready

## Next Action

PR #128 is ready for maintainer review. Await the release-route decision in issue #117; keep it draft/open and do not merge or publish without authorization.