# Bridge backup, restore and reauthorization

**Status** Implemented

**Drafted** 2026-11-26

**Approval** On 2026-11-26, the operator approved this scope. The initial workflow uses stopped-service CLI commands and restores into a fresh directory. The backup includes both state databases and requires private storage.

## Problem and scope

A HomeFerry state volume holds the bridge identity and accessory allocations that Apple Home uses for pairings, room assignments and automations. Operators upgrading, changing NAS or reauthorizing Xiaomi Home need to understand what they can recover and verify that their existing Apple Home setup still works. [Current backup instructions](../../current/deployment.md#backups) · [Bridge identity](../../current/homekit-bridge.md#protocol-and-storage)

## Requirements

- Provide a supported way to create, inspect and restore a consistent backup. Describe which parts of the bridge identity, pairings, accessory allocations and device selection are included. Identify any account data that requires separate handling or a new QR approval. Provide version and timestamp information to help the operator select a backup.
- Check backup compatibility before replacing state. Show the effects on the existing bridge and give the operator an explicit confirmation step. Keep recovery possible if validation or restore fails. Use a consistent storage boundary and ensure one active instance owns a bridge identity during migration. [State contract](../../current/homekit-bridge.md#protocol-and-storage)
- On same-account and same-region Xiaomi reauthorization, preserve bridge selection and accessory identity once account ownership is verified. Keep each account and region isolated. Explain the effect of an account change before applying that change to a live bridge. [Account authorization](../../current/authentication.md) · [Device identity](../../current/xiaomi-homekit.md#commands-and-state)
- Provide guided recovery procedures for an upgrade with the same volume and a move to a replacement NAS. Describe how to verify that Apple Home reconnects and the previously configured devices are still present. Treat exported backups as private because they can contain pairing material. [Deployment](../../current/deployment.md)

## Open decisions

The first version provides stopped-service CLI commands. Format 1 holds the available state databases and a checksummed manifest. Restore accepts the format when its databases can be opened and writes only to a new state directory. Exported pairing and Xiaomi session material uses the same private filesystem boundary as the service state.

## Acceptance criteria

- Automated fixtures cover upgrade with an unchanged volume, restore on a fresh instance, permission or corruption failures, and incompatible backup versions. Verify preservation of bridge identity, pairing and accessory IDs, including when a rejected restore leaves current state intact.
- Same-account reauthorization retains the intended selections and accessory IDs. A different Xiaomi account or region cannot use the former account's selections.
- With authorized NAS and Apple Home access, exercise same-volume upgrade, reauthorization and transfer to a replacement NAS. Verify whether the original pairing, accessory room assignments and a test automation continue to function. [Manual acceptance](../../../docs/mvp-testing.md)

## Verification

All 56 Rust tests, 14 frontend tests, strict Clippy and the frontend production build passed. The restore test exercised the backup and restore CLI paths with an independent controller reconnecting to the original bridge identity. The renewal fixture checked persisted expired authorization, region mismatch rejection and same-account selection recovery. The Linux AMD64 image passed a separate smoke run of all three commands with a private named volume. Physical NAS migration and Apple Home automation acceptance remain pending. [Backup commands](../../current/deployment.md#backups) · [Reauthorization](../../current/authentication.md#reauthorization)
