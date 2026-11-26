# Release Diagnostics and Development Platforms

**Status** Implemented

**Legacy record** 0008. Original status `Completed`.

## Background

Real account and iPhone acceptance need actionable diagnostics without exposing account or household secrets. Interactive mock onboarding is not a release feature.

## Goals

- Keep native Windows as the local validation platform and run both Windows and Linux in CI.
- Remove interactive demo accounts and launchers. Retain isolated automated tests for correctness.
- Persist rolling application logs by default and connect dashboard errors to sanitized request traces.

## Non-goals

A mock sign-in route, unrestricted vendor credentials, central logging, and Apple or Xiaomi live acceptance. Real account access has its own release gate.

## Requirements

Bound log retention. Include stage, response code, approximate time and correlation ID. Do not log credentials, request bodies, cookie headers, raw URLs, device names or IDs. Keep third-party request tracing out of the diagnostics even when the operator enables debug logging. Authenticated protocol handlers may retain synthetic inputs only in private automated tests.

## Technical Design

Write console logs and rotating files under the protected state directory. Add an allowlisted HTTP middleware for management operations and static OAuth, inventory and HAP outcome events. A response header carries a local request ID; the dashboard renders it next to failures.

## Acceptance Criteria

- CI defines both platforms and local validation uses Windows.
- The release has no interactive mock account mode and current instructions describe the real-only path.
- A Windows smoke test observes a persistent log entry matching the response request ID. Synthetic callback query text is absent from output, even with debug tracing enabled.
- Format, frontend build, lint, service tests, and native release build pass.

## Test Plan

Use a temporary Windows state directory and test traceable non-sensitive failure responses. Check the absence of mock UI and launchers, mock credential leakage and third-party wire diagnostics.

## Acceptance Results

- CI declares Windows and Linux; this feature was validated locally on native Windows only. The interactive simulated account and launchers are absent; isolated automated fixtures remain.
- The Windows browser bundle, formatter, Clippy, 23 service tests and native release build passed. A release HTTP smoke test induced a local transport failure: the callback's diagnostic ID matched the rotating file entry, and the authorization code, state, cookie text, provider URL path and third-party tracing did not appear even at trace level.
- See [local diagnostics](../../current/diagnostics.md). The real-account release gate is tracked separately in [feature 0009](../2026-11-26-xiaomi-zero-config/spec.md); this is not a live test handoff.

## Open Questions

Live login remains blocked pending authorized standalone client registration or an explicit supported Home Assistant connection path.
