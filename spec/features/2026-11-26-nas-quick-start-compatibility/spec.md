# NAS quick start and compatibility matrix

**Status** Implemented

**Drafted** 2026-11-26

**Approval** On 2026-11-26, the operator approved this scope. The first matrix covers native Windows and Linux AMD64 Compose, with separate evidence for flyNAS, Docker Desktop and physical Apple Home.

## Problem and scope

A first-time NAS operator needs to know which Compose settings apply, how to reach the dashboard, and whether the network and device models are suitable before investing time in setup. Provide a short deployment path and a compatibility reference based on available evidence. [Current quick start](../../../README.md#linux-with-docker-compose) · [NAS deployment](../../current/deployment.md#nas-dashboard-access)

## Requirements

- Provide one headless NAS path from acquiring the Compose file and image to opening the dashboard from another computer on the LAN. Use the single-file Compose example. Explain the host LAN address, dashboard bind address and administrator credentials, image access prerequisites and persistent volume. Include the correct way to verify the running version.
- Gather supported platform and network conditions in one place. For each relevant platform, identify the tested image architecture or native runtime, the network mode, and whether HomeKit discovery and pairing were verified on that platform. Identify settings or network conditions the operator should check when dashboard reachability and Apple Home discovery differ. [Deployment](../../current/deployment.md) · [HomeKit discovery](../../current/homekit-bridge.md#enable)
- Document model-specific compatibility with the model and tested revision, what the dashboard can control, what Apple Home can expose, and the kind of evidence supporting each claim. Use the existing Xiaomi and HomeKit device indexes as the technical sources. [MIoT device reference](../../current/xiaomi/device-capabilities.md) · [HomeKit device reference](../../current/homekit/device-capabilities.md)
- Prioritize additions using recurring compatibility gaps reported by operators and preserve the evidence boundary between an available specification, software verification and tests with a physical device. [Validation](../../current/validation.md)

## Open decisions

The matrix is linked from the project quick start and the current contract index. Its initial model examples use model-specific evidence already recorded in the repository.

## Acceptance criteria

- An operator can follow the documented flyNAS path to a reachable dashboard with one Compose file. The instructions identify how to diagnose an incorrect bind address or an unreachable dashboard and how to confirm the image version.
- The matrix gives a clear result for a supported device, a dashboard-only device and a model without confirmed support. Each result shows the available functions and evidence level.
- Review the published instructions for image permissions, the management access prerequisites and the hardware or network cases that still require verification.

## Verification

A fresh local Linux AMD64 Compose project reached the dashboard on the configured host address from a second container. The smoke test signed in with a fixture administrator and verified the running version through both the status API and startup log. The project used host networking and a new state volume. Physical flyNAS and Apple Home walkthroughs remain pending. [Compatibility matrix](../../current/compatibility.md)
