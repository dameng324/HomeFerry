# Xiaomi-to-HomeKit MVP

**Status** Implemented

**Legacy record** 0006. Original status `Completed`.

This status covers the software MVP. Live Xiaomi account and Apple Home hardware acceptance is pending.

## Background

HomeFerry has read-only Xiaomi inventory, an OAuth owner and a native HAP IP bridge. The current HAP graph contains only synthetic devices.

## Goals

Bridge user-selected supported MIoT devices to Apple Home. Cover switches, outlets, lights, temperature and humidity. Verify a full local simulated cloud-to-controller round trip before requesting hardware acceptance.

## Non-goals

MQTT push, generic actions, gateway and LAN transport, complex devices, remote management, graphical onboarding beyond a local browser, Matter, and a native room sync client. State updates use bounded polling for this slice. Light power is in scope; brightness and color are deferred.

## Requirements

- Discover capability by MIoT URN, service, format, permissions and units. Fetch Specs without account credentials. Bound the cache and reject unsupported mappings instead of guessing.
- Select devices on loopback. Persist the selection and HAP allocations scoped to the Xiaomi account and region. Keep IDs stable across rename, moves, restart and selection changes. Preserve pairings.
- Learn state by polling and validate provider acknowledgements before accepting writes. Do not replay ambiguous writes. Surface offline or expired observations as unavailable.
- Offer a reproducible single-binary or Linux Docker host-network deployment. Retain the offline synthetic bridge as a separate mode.

## Technical Design

Keep semantic role mapping and cloud property exchange separate from HAP. Reuse the OAuth operation owner when refreshing tokens. Publish topology only after durable AID allocation and revision tracking. Use an optional live-bridge mode on the existing HAP listener. Use selection, cloud read/write and local change notifications as the first closed loop.

## Acceptance Criteria

- Offline fixtures cover all supported services, unsupported units and permissions, and mixed property results.
- A local provider and a verified controller exercise selection, characteristic writes, external changes and events, and re-verification after restart. No live account or Apple hardware is claimed by these tests.
- Management and deployment instructions allow a single user to test both sides together on a trusted LAN.

## Test Plan

Run format, lint, tests and release builds on Windows and Linux. Exercise the packaged deployment if the container runtime is available. Test actual regional Xiaomi responses and Apple Home on hardware after the software slice passes.

## Acceptance Results

- The local cloud-to-controller test selected all five types through the management API, fetched synthetic Specs without credentials, verified a cloud write and a provider-originated change event, and checked that a rejected command was not replayed. Offline and recovered rows were observable independently. Removing and reselecting a device preserved its identifiers. A newly started instance restored its topology before the mock cloud responded; the controller reverified without new pairing. A later refresh applied the renamed device while preserving identifiers.
- Windows and WSL Debian each passed 21 service tests, with one interactive demo excluded. Rustfmt, Clippy with warnings denied, and locked release builds passed. A public MIoT light Spec was fetched separately without account credentials and confirmed the recognized shape.
- Built the Linux container image and validated the Compose configuration. On the local Docker engine's host network, the nonroot image passed its HTTP health check. `aiohomekit` discovered its synthetic bridge via mDNS, paired, and read and wrote the switch. This verifies the container-side path, not physical LAN multicast or iPhone behavior.
- The [MVP test guide](../../../docs/mvp-testing.md) consolidates the remaining live account and iPhone acceptance. The [current bridge spec](../../current/xiaomi-homekit.md) describes the device mappings and limits. Polling is used instead of MQTT; brightness, Actions, gateway/LAN transport and remote management are outside this slice.

## Open Questions

- Which regional combinations need different provider authorization scopes or schema adaptations?
- Are configured poll periods acceptable for the account and Apple Home experience?
