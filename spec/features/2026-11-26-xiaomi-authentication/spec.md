# Authorized Xiaomi Authentication

**Status** Superseded

**Legacy record** 0002. Original status `Completed`.

The original OAuth adapter was replaced by the [standalone Xiaomi account session](../2026-11-26-xiaomi-account-session-only/spec.md). This record preserves the original acceptance evidence.

## Background

The first deployment targets one user's Xiaomi Home account and region. Xiaomi's Home Assistant integration is the main reference for browser-based OAuth, refresh orchestration and regional cloud transport. Use independently authored code with client settings available to the operator. Defer commercial distribution and registration work until the deployment scope expands.

## Goals

- Implement a browser flow for initial authorization, refresh, reauthorization and logout for a single account.
- Use synthetic provider fixtures to develop and verify the lifecycle. Validate the chosen configuration on the user's account when the necessary client settings are available.

## Non-goals

Password capture, distributing Xiaomi's Home Assistant client registration, private signing flows and control of real devices are out of scope. Inventory, MQTT subscriptions and gateway authorization have their own feature gates.

## Requirements

- Support operator-supplied client settings for the selected region, including the client ID, redirect URI and least-privilege scopes. Use a client identity the operator can legitimately use and keep all secrets outside the repository.
- Treat the account as disconnected, authorizing, authorized or requiring reauthorization. Clear pending transactions on timeout or cancellation. Report sanitized errors to the management API and exclude secrets from logs, URLs returned to other clients and fixtures.
- Use PKCE where supported, single-use state bound to the initiating browser, and an exact loopback redirect. Validate TLS and bound request timeouts and refresh retries. Record provider-side revocation behavior separately from local unlink.
- Serialize refresh per account. Commit a rotated credential set before serving new calls. Clarify crash and retry behavior if the provider invalidates the old refresh token immediately.

## Technical Design

Separate pending browser transactions from long-lived credentials. Keep the pending state bounded and short-lived. Use a `Reqwest` client with explicit timeouts. Implement and test an independent authorization code and refresh lifecycle with synthetic provider fixtures. Use the official integration to understand regional routing, refresh scheduling and how updated credentials reach the transport. Inject provider settings and a credential store behind a narrow test seam. Validate the operator's endpoint and redirect settings before enabling the live adapter. Document credential storage permissions and keep management status limited to coarse authorization state.

Serve the optional adapter on the loopback management listener. Use an explicit configured profile: standard OAuth with PKCE S256, or the request encoding and response envelope observed in the official Xiaomi integration. Both profiles require short-lived random state paired with an HttpOnly browser cookie, validated endpoint settings, and a private state directory. Keep explicit refresh and local unlink in scope. Defer token renewal on demand until a cloud consumer exists, and provider-side revocation until a supported contract is verified.

## Acceptance Criteria

- The setup can run with synthetic fixtures and accept the user's client settings for a single region. It follows the provider's redirect, rate-limit and account verification behavior.
- Local integration tests cover successful authorization, expiry, callback replay or mismatched state, cancellation, rotation, convergence of concurrent refreshes, provider timeout, rate limiting and reauthorization after revocation.
- Record live sign-in, refresh and revocation separately when the operator has usable client settings for the test account. The synthetic lifecycle and current specs can be delivered before this live validation.

## Test Plan

Use a local server with synthetic codes and secrets. Capture status and sanitized logs, simulate timeouts and restart, and verify that logs contain only sanitized status. Exercise the supported browser redirect on the user's account once usable client settings are available.

## Acceptance Results

- Windows and WSL Debian tests verify both request profiles using local providers. The tests cover PKCE, browser binding, rejected and replayed callback state, expiry, cancellation, timeout, rate limiting, profile-specific responses, and reload of rotated credentials. An overlapping refresh is rejected; rotation is committed even after the initiating request is dropped.
- A Chromium smoke test against the Windows release confirmed the loopback form submits with the expected origin, redirects to the configured authorization URL, and handles an access-denied callback without leaving a pending transaction. The simulated provider domain was not contacted.
- The local setup and status contract is recorded in the [current authentication spec](../../current/authentication.md). No live Xiaomi account, provider registration, redirect approval or real refresh/revocation flow has been verified. The completed scope is the software adapter, not live device access.

## Open Questions

- Which operator-provided client settings and regional endpoints work for the target account?
- Which redirect and scopes cover the first read-only slice?
- Are refresh tokens rotated, and does the provider allow unattended refresh and local logout to revoke authorization?
- Which credential protection options are appropriate for native and container deployments?
