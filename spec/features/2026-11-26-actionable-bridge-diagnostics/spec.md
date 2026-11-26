# Actionable bridge status and diagnostics

**Status** Implemented

**Drafted** 2026-11-26

**Approval** On 2026-11-26, the operator approved this scope. The initial dashboard uses the current process's observations and shows a pending catalog read as soon as a newer revision is published.

## Problem and scope

A dashboard error can require a log lookup before the operator knows whether to try a new QR code, refresh the inventory or check Apple Home discovery. Expose a summary of where the bridge is working, which operation needs attention and what to try next. Users should be able to share a relevant, sanitized diagnostic excerpt from the dashboard. [Current diagnostics](../../current/diagnostics.md)

## Requirements

- Show separate status for Xiaomi authorization, inventory and Apple Home. For each, expose the last successful operation or freshness where available and show an action for problems that need operator input. Keep process liveness as an independent signal. [Service liveness](../../current/overview.md#http-contract)
- Distinguish a QR challenge awaiting phone approval, an expired challenge, a service refusal and required Xiaomi verification. For inventory, distinguish loading, an empty result, a stale snapshot and a failed refresh. Reuse the underlying reason and offer the appropriate retry, QR renewal or account verification action. [Xiaomi authorization](../../current/authentication.md) · [Inventory behavior](../../current/device-discovery.md#api-and-snapshot-behavior)
- Distinguish a bridge that is disabled, a bridge awaiting pairing, published accessories and the most recent catalog revision read by a verified controller. Make the specific observation clear when the controller has yet to read a new revision or the process has no recent observation. [Dashboard status contract](../../current/dashboard.md#http-contract)
- Attach the existing diagnostic ID to a failed operation. Provide a copyable, bounded summary with the operation, timestamp, observed failure stage, sanitized status and service version. Expose it through the normal authenticated dashboard path, including the configured NAS URL. Keep credentials, setup codes, provider response bodies and household data private. [Log handling](../../current/diagnostics.md)

## Open decisions

The first version uses in-process observations and identifies a pending catalog read whenever its revision differs from the observed read.

## Acceptance criteria

- Automated cases exercise expiry, Xiaomi rejection, stale inventory and publication awaiting a controller read. Each state displays its own explanation and next action.
- A diagnostic excerpt matches the failed request ID. A redaction test verifies that account credentials, Apple Home codes and household identifiers are absent from the copied summary.
- An operator can locate the next action for a reproduced scan failure and an unread catalog revision from the dashboard alone.

## Verification

The 14 frontend tests, production frontend build and targeted diagnostics middleware test passed. Fixtures cover authorization, stale and failed inventories, unread bridge revisions and allowlisted clipboard content. The [current diagnostics contract](../../current/diagnostics.md#dashboard-summary) describes the shipped behavior. A physical NAS and iPhone walkthrough remains pending.
