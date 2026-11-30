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
- [ ] Run release workflow static tests, provenance tests, `actionlint`, and `git diff --check`; wire the static contract check into CI; open a focused draft PR linked to #117.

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
- A hosted plan-only run on the updated workflow remains pending because `release-recovery.yml` currently permits plan-job execution only on `main`; merging is not authorized.

## Status

Working

## Next Action

Add the RED static assertion, update the two upload path lists, and run the release/provenance checks before opening the draft PR.