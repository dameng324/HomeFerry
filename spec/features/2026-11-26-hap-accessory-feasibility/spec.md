# Native HomeKit Accessory Server

**Status** Superseded

**Legacy record** 0003. Original status `Blocked`.

The software feasibility slice was completed. Later [bridge regression work](../2026-11-26-homekit-lifecycle-regressions/spec.md) and the [current HomeKit contract](../../current/homekit-bridge.md) carry forward the validation. The hardware checks below describe the status when this record was blocked.

The native software slice is implemented. An iPhone on the bridge's test LAN is required for the outstanding hardware acceptance.

## Background

The bootstrap demonstrated embedded AID/IID storage and found release and interoperability issues in `hap-rs` and `homecore-hap`. HomeFerry will own its HAP IP accessory server. Both libraries inform the design and remain useful for comparison during testing.

## Goals

Implement a Rust HAP IP bridge and validate one synthetic switch with an independent controller and a current Apple Home controller. Prove identity stability during discovery, pairing, updates and restart.

## Non-goals

Live Xiaomi devices, the management UI and commercial accessory distribution are outside this feature. Container network deployment has a separate acceptance stage.

## Requirements

Prefer maintained, permissively licensed components for cryptographic primitives and mDNS. Bound pairing attempts, connection count, input sizes, output queues and idle time. Send accessory reads, writes, and event delivery through authenticated encrypted sessions. Reserve AID 1 for the bridge. Store the bridge identifier, long-term key, controllers, semantic AID/IIDs and discovery configuration version. Fail closed on corrupt identity state.

## Technical Design

1. Build the Accessory, Service and Characteristic graph for a synthetic switch. Store explicit stable IDs in a transaction-backed identity mapping, commit topology changes before publishing them and separate the configuration version from characteristic values.
2. Implement the HAP IP server, Pair-Setup and Pair-Verify state machines, TLV8 boundaries and encrypted record framing. Reuse maintained SRP, X25519, Ed25519, HKDF and ChaCha20-Poly1305 implementations. Use `hap-rs` as a reference for accessory modeling and callbacks and `homecore-hap` for session bounds and durable pairing storage. Cross-check protocol behavior with the specification and test vectors.
3. Deliver authenticated characteristic reads and writes and per-session events. Integrate mDNS once loopback interoperability and persistence checks pass. Maintain event ordering and suppress unchanged values.

Enable the synthetic bridge explicitly. Bind to loopback by default when enabled; LAN advertisement requires an explicit interface address. Use a separate TCP listener and local store for the HAP transport. The first graph assigns fixed semantic IDs to a synthetic switch and optional second switch; durable topology revision covers name and optional switch changes. Pairing data and long-term identity are committed before exposing a successful pairing response. Device writes update the synthetic state only.

## Acceptance Criteria

- The HomeFerry server passes authenticated read, write, notifications and re-verification with an independent controller after restart. Review dependency maintenance, licensing and security. Validate rejection of unauthorized characteristic requests and invalid pairing or transport messages.
- An iPhone with Apple Home discovers the synthetic switch through mDNS, pairs, writes its value, receives state changes and reconnects after a restart and an advertised address change.
- Adding or removing a different accessory and renaming a device preserve existing identifiers. Repeat with backup/restore and a schema upgrade fixture. Compare the effective discovery configuration version before and after topology changes.

## Test Plan

Use temporary state and an independent software controller on loopback. On a lab LAN, record iOS version, server version, interface, advertised address, pairing result, observed accessory identity and event delivery. Keep setup secrets out of captures and logs. Record any remaining Docker, VLAN and Home Hub cases separately.

## Acceptance Results

- A separate Rust controller exercised Pair-Setup, Pair-Verify, authenticated reads and writes, event delivery, administrator-only pairing management, and session invalidation after the last administrator was removed. An incorrect setup code and an unauthenticated accessory read were rejected. Framing tests reject ambiguous HTTP input and modified or replayed records.
- The software tests cover cold backup and restore, restart, rename, addition and removal of a fixture accessory, and topology schema revision. Existing AID/IIDs and the bridge identifier and signing key are preserved. Corrupt state and a topology schema downgrade fail closed.
- `aiohomekit` 4.0.1 discovered the Windows release over mDNS on the WSL virtual network and paired with the HomeFerry server. It read and wrote the synthetic switch, observed the paired `sf` flag and then observed updated `c#` after an abrupt restart on a different TCP port. It reverified using the original pairing identity.
- iPhone discovery, pairing, and behavior after an IPv4 address change remain unverified. The [current HomeKit spec](../../current/homekit-bridge.md) describes how to run the bridge for the remaining tests.

## Open Questions

- Does the Apple Home controller agree with the software controllers on discovery, manual pairing, event delivery and reconnect behavior?
- What storage and event limits will the bridge need when the synthetic graph is replaced with discovered devices?
- What terms and certification requirements apply to the intended distribution model?
