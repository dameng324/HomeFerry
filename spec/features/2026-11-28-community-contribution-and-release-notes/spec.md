# Community contribution templates, device guide and changelog

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## Problem and scope

The repository currently has CI workflows under `.github/workflows/`, a `LICENSE` file, and internal `AGENTS.md` instructions, but lacks standard open-source community files:
1. Users requesting support for an unsupported Xiaomi device have no structured GitHub Issue form, even though [the compatibility matrix](../../current/compatibility.md) already defines the exact diagnostic details needed (`model`, MIoT revision, missing function, dashboard vs. Xiaomi Home parity, and sanitized diagnostic ID).
2. External contributors have no `CONTRIBUTING.md` explaining the spec-first workflow, local Windows/Linux check commands, or how to contribute a new MIoT device profile, fixture, or entry in [the appliance registry](../../../web/src/appliance-models.json).
3. There is no `SECURITY.md` for responsible vulnerability disclosure and no `CHANGELOG.md` summarizing changes across releases.

This feature establishes GitHub templates, contributor documentation, security reporting instructions, and release changelog tracking. Automated PR bots or CLA tooling are out of scope. [Validation guide](../../current/validation.md) · [Compatibility](../../current/compatibility.md)

## Requirements

1. **Issue and PR templates**: Add `.github/ISSUE_TEMPLATE/` forms for:
   - **Device compatibility request**: Captures Xiaomi `model`, MIoT `revision`, whether the public instance exists, observed behavior in Xiaomi Home vs. HomeFerry dashboard vs. Apple Home, and optional sanitized diagnostic ID, with a clear warning never to paste tokens, cookies, setup codes, or unredacted state files.
   - **Bug report**: Captures HomeFerry version, deployment platform (Windows native / Docker Compose / NAS model), `HOMEFERRY_BIND_IP` / `HOMEFERRY_HAP_ADDRESS` topology (redacted if needed), steps to reproduce, and sanitized diagnostic excerpt.
   - **Pull request template**: Checks formatting/lint/test commands, spec updates under `spec/features/` and `spec/current/`, and confirmation that no credentials or restricted third-party code are included.
2. **Contributor guide (`CONTRIBUTING.md`)**: Document clone setup (`lefthook install`), required checks (`web` tests/build, `cargo fmt`, `clippy`, `cargo test`), the feature spec lifecycle, license compliance rules (MIT, no restricted upstream code), and a focused walkthrough for adding a new Xiaomi device capability or appliance model with synthetic fixtures.
3. **Security policy (`SECURITY.md`)**: Document supported versions, private vulnerability reporting channels, and what constitutes a security issue (e.g., credential leaks, management auth bypass, HAP pairing/session issues) alongside deployment hardening reminders.
4. **Release tracking (`CHANGELOG.md`)**: Add `CHANGELOG.md` following Keep a Changelog conventions covering released `v0.1.x` versions and an `Unreleased` section, and update `LICENSE` copyright notice formatting if desired by the maintainer.

## Open decisions

- Confirm the maintainer's preferred private contact method (GitHub Private Vulnerability Reporting vs. email) for `SECURITY.md`.
- Decide whether release notes in GitHub Releases should be sourced from `CHANGELOG.md` during tag workflows.

## Acceptance criteria

- GitHub Issue creation displays structured Bug Report and Device Support Request forms containing privacy warnings against posting sensitive state or credentials.
- A contributor following `CONTRIBUTING.md` can run all local checks and locate the exact files needed to add a new MIoT device profile and fixture test.
- All relative links in `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, and `.github/` templates resolve cleanly and pass `git diff --check`.

## Verification

Pending review and implementation.
