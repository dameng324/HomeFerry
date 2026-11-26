# First bridge setup wizard

**Status** Draft

**Drafted** 2026-11-26

**Approval** Pending review.

## Problem and scope

A new operator moves between the overview, connection settings and device list to connect Xiaomi Home, select a device and pair the bridge. Provide a guided path from opening the dashboard to controlling the first device in Apple Home. The intended first acceptance environment is a headless NAS running the published Compose deployment. [Dashboard](../../current/dashboard.md) · [NAS dashboard access](../../current/deployment.md#nas-dashboard-access)

## Requirements

1. Show the current step and its primary action on the overview. The steps are connect Xiaomi Home, choose a device, and pair Apple Home. Derive progress from the active account, device selection and bridge state so that reload resumes from the latest confirmed step.
2. After Xiaomi QR approval, start loading the inventory and show progress, an empty result or a retry action for a failed refresh. Keep region selection and the existing Xiaomi approval flow. [Authorization](../../current/authentication.md) · [Discovery](../../current/device-discovery.md)
3. Offer a verified bridgeable device as a starting point and require the operator to confirm the selection. Show the selected device and wait for publication before guiding the operator to pairing. When the bridge is disabled or cannot advertise, show the configuration or restart step that applies. [Device bridge](../../current/xiaomi-homekit.md) · [HomeKit setup](../../current/homekit-bridge.md#enable)
4. Show the pairing QR when the selected device is published and the bridge is ready for initial pairing. If an existing bridge is paired, guide the operator to the existing bridge in Apple Home. Show when a controller has read the current catalog and offer a first-device control check. Use the operator's observation of Apple Home and the device as the result of that check. [HomeKit protocol and storage](../../current/homekit-bridge.md#protocol-and-storage)

## Open decisions

- Choose whether the guided device picker shows one recommendation or a short list filtered by room.
- Decide how to offer troubleshooting for pairing from a phone on the same screen that displays the QR.

## Acceptance criteria

- Automated fixtures cover QR approval, automatic inventory load, selection, publication, pairing readiness and progress across reloads. Cover empty inventory, no eligible device and a bridge that is already paired.
- A fresh NAS operator follows the flow to control a supported light in Apple Home. Exercise a failed sign-in or a catalog update that has yet to be read. The dashboard offers a next action and progress resumes after recovery. [Manual acceptance](../../../docs/mvp-testing.md)

## Verification

Pending implementation. The criteria distinguish dashboard state, a controller reading the catalog and a physical device responding to a command.
