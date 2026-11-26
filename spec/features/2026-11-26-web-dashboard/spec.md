# Local Web Dashboard and Demo

**Status** Implemented

**Legacy record** 0007. Original status `Completed`.

The interactive demo and Windows-only CI setting described in this historical feature were replaced by [feature 0008](../2026-11-26-windows-diagnostics/spec.md).

## Background

The HTTP service exposes working inventory, OAuth and HAP functions but only has diagnostic forms. The first interactive trial needs a real browser dashboard and an account-free demo. Xiaomi's Home Assistant registration cannot be bundled in the standalone service under the reviewed terms.

## Goals

- Serve a React/TypeScript dashboard with Vite and Tailwind, embedded in the Rust executable after the frontend build.
- Show actual service, Xiaomi authorization, inventory and HAP readiness. Allow account authorization, token refresh, unlink, inventory refresh, device filtering and selection.
- Make the existing local synthetic provider demo available in the dashboard without client configuration.

## Non-goals

Borrowed OAuth registrations, live credentials in fixtures, an embedded Home Assistant runtime, remote dashboard exposure, and unattended external account creation. The live provider still needs legitimate registration settings and a registered redirect. Initial listener and provider configuration remain operator-supplied.

## Requirements

- Keep all APIs on loopback and apply existing origin and authority checks. Status responses cannot expose secrets or provider URLs. Provider data must be treated as text in the browser.
- Return dashboard-initiated OAuth attempts to a fixed local dashboard route. Never accept an arbitrary return URL.
- Keep the production runtime independent of Node.js. Docker and CI build the frontend from its lockfile. A Rust-only development build can still use the original diagnostic routes.

## Technical Design

Build static HTML, CSS and JavaScript in `web/`. Embed a fixed set of generated assets in Axum. Use a small management status endpoint and JSON bridge selection APIs alongside the existing authorization and inventory API. Reuse the local test provider and temporary state for browser demo mode.

## Acceptance Criteria

- The built service serves the dashboard and static assets from its management port. A Chromium test demonstrates local mock login, return to the dashboard, inventory refresh, selection and unlink.
- The unconfigured runtime explains the authorization prerequisite rather than offering a broken sign-in button. The dashboard shows HAP mode, pairing status and published accessory count when HAP runs.
- Frontend typecheck/build, Rust formatting, lint, tests and release build succeed. Docker packages the generated assets.

## Test Plan

Run Chromium and loopback HTTP checks against native Windows builds. The build pipeline carries frontend assets into the optional Docker deployment; Windows is the sole development validation and CI target. No third-party live credentials are necessary for demo acceptance.

## Acceptance Results

- Native Windows MSVC passed `npm ci`, TypeScript checks, the Vite/Tailwind build, Rust formatting, Clippy, 22 service tests and the locked release build. The two interactive demo tests are excluded from the default suite.
- Chromium on Windows opened the embedded dashboard, completed a synthetic OAuth round trip, refreshed inventory, filtered and selected a device, inspected HAP status and unlinked the account. It also checked the mobile-width layout and the disabled sign-in control of an unconfigured release.
- The dashboard and [offline walkthrough](../../current/dashboard.md) are available independently of real provider access. The live Xiaomi login remains unverified and requires an authorized application configuration.

## Open Questions

Whether Xiaomi can provide a registered client for HomeFerry, or whether to offer an explicitly optional Home Assistant adapter that keeps the official plugin inside Home Assistant.
