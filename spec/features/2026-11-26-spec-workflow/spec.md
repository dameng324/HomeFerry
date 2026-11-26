# Specification workflow migration

**Status** Implemented

**Drafted** 2026-11-26

**Approval** On 2026-11-26, the user requested a new specification workflow for HomeFerry. The approved scope covers the documentation layout, workflow, indexes and historical migration.

## Scope

- Adopt `spec/` with `current/`, `features/` and `research/`. Name feature folders `YYYY-MM-DD-short-name` and use `spec.md` as their entry point.
- Define the Draft, Approved, Implemented and Superseded lifecycle. Record approval scope and date, and distinguish recorded verification from open checks.
- Migrate the numbered feature history using the first available Git date for each file. Preserve legacy identifiers and original verification boundaries. Update local references throughout the repository.
- Document HomeFerry's verification workflow and link to current contracts, historical features and research evidence.

## Acceptance

- Every existing feature and current contract remains reachable from the corresponding index.
- Repository links resolve to the migrated documents and sections.
- Git shows the preserved histories and documentation-only changes. The new guidance identifies when a feature is ready to implement and how to report verification.

## Verification

Migrated 48 numbered feature records, 56 current documents and the upstream research record. Verified 478 relative links and section anchors in 118 Markdown files. `git diff --check` passed. The [specification guide](../../README.md) is the entry point for the adopted workflow.
