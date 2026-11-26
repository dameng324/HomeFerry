# Project Bootstrap

**Status** Implemented

**Legacy record** 0001. Original status `Completed`.

## Background

HomeFerry needs a reproducible Rust baseline and evidence on the two primary risks, authorized Xiaomi access and persistent HomeKit identity.

## Goals

- Build a standalone Tokio/Axum service with a local liveness endpoint.
- Establish the repository documentation, spec lifecycle and build/test workflow.
- Review the six reference projects and record licensing, API authorization, library viability and hardware gates.
- Exercise a Rust HAP candidate with synthetic data in an isolated, reproducible probe.

## Non-goals

Live Xiaomi sign-in, device discovery and control, production HAP pairing, device bridging, persistent service data, React UI and Docker deployment belong to subsequent features.

## Requirements

The bootstrap must bind management to loopback, report bind/configuration failures, and support graceful shutdown via Ctrl+C and Unix SIGTERM. Liveness must report only service availability. Tests must run without an account, device or cloud request. Release builds must omit HAP experiment dependencies.

## Technical Design

Use one Rust binary package. The entry point configures Tracing, binds a Tokio listener on `127.0.0.1`, and starts an Axum router with shutdown handling. `HOMEFERRY_PORT` overrides the port. Document current HTTP behavior in `spec/current/`. Keep the HAP spike in a separate Cargo package with its own lockfile. Capture evidence and development order under `docs/`.

## Acceptance Criteria

- The repository has MIT licensing, onboarding, agent rules, current specs and a proposed next feature.
- The binary serves the documented liveness response, rejects invalid ports and exits on shutdown with no in-flight requests.
- CI defines locked checks on Windows and Linux. The format, lint, test and optimized build commands pass locally.
- An offline Rust probe records HAP model and identity storage behavior. Its results identify open Apple controller, mDNS and production persistence gates.
- Reference findings link to source revisions and distinguish code licensing from rights to use remote services.

## Test Plan

- Check port parsing and the HTTP route with automated tests. Smoke-test the release binary on loopback and stop it with Ctrl+C.
- Format, lint and test the isolated HAP package using synthetic identities and temporary storage.
- Validate pairing and discovery with Apple hardware in a dedicated follow-up.

## Acceptance Results

- The standard checks and release build passed on Windows with Rust 1.100.0 and on WSL Debian with Rust 1.99.1. The five service tests passed in both environments.
- The release binaries returned the expected response over loopback and rejected invalid and occupied ports. Windows Ctrl+C and Unix SIGINT and SIGTERM each produced a graceful exit with code 0.
- The isolated probe passed format and lint checks and two default tests on both platforms. It verified a bridge identifier and public key across storage reopen and preserved a sample switch's wire AID/IIDs with an embedded `redb` record. The `homecore-hap` upstream Windows suite passed its 46 tests, including synthetic pairing record persistence.
- The independent loopback pairing attempt returned `Accessory(2)` on both platforms. Its explicit reproducer is tracked in the probe and excluded from the default green suite. The production HAP decision and Apple controller testing remain open in [feature 0003](../2026-11-26-hap-accessory-feasibility/spec.md).
- The implemented service is described in the [current spec](../../current/overview.md). The [research record](../../research/upstream-research.md) documents upstream revisions, license boundaries and the provider authorization blocker.

## Open Questions

- Can Xiaomi issue an authorized client registration and relevant scopes for independent and commercial deployments?
- Which HAP implementation can pass the Apple Home compatibility and maintenance gates?
- Which storage backend meets atomicity, permissions, migration and recovery requirements for both identity and pairing data?
