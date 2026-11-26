# Device bridge eligibility and preview

**Status** Implemented

**Drafted** 2026-11-26

**Approval** On 2026-11-26, the operator approved this scope. The preview uses an expandable section on the device card and identifies temporary specification failures separately.

## Problem and scope

Operators mainly discover bridge support from a selection button and its tooltip. Surface which devices can be bridged, what Apple Home will expose, and why the selection action is unavailable when the system can identify the reason. [Current device browsing](../../current/dashboard.md#device-browsing) · [Supported capabilities](../../current/xiaomi-homekit.md#supported-devices-and-capabilities)

## Requirements

- Show eligibility directly on the device card. Distinguish a verified mapping, a device controllable in the dashboard only, a profile pending verification, a temporary failure to resolve its specification, and a model or function with an established support limitation. Present only reasons supported by the current inventory and specification data.
- Keep device connectivity, selection and publication visible as separate facts. A previously selected device must remain removable even if its profile becomes unavailable. [Bridge selection](../../current/xiaomi-homekit.md#supported-devices-and-capabilities)
- Show a preview of the Apple Home services and controls before selection. Include accessory counts for models with split publication, such as the airer's lift and light. Use the same verified mapping inputs as the bridge, including exact model revisions and split relay channels. [Current mappings](../../current/xiaomi-homekit.md)
- Make eligibility and preview discoverable on touch screens and with the keyboard. Use readable badges or inline text and provide an explanation when the selection action is unavailable.

## Open decisions

The preview expands inline using the device card's native disclosure control. A profile lookup failure, missing relay parent and unsupported profile show distinct explanations.

## Acceptance criteria

- With fixture devices for a supported light, split relay and separate airer accessories, each preview matches the published accessory count and capabilities.
- A dashboard-only device, an unsupported device and a temporarily unresolved model show distinguishable states. The dashboard presents an accurate reason when evidence is available.
- An already-selected device with an unavailable profile can still be removed. The operator can find the eligibility and preview with both keyboard and touch interaction.

## Verification

All 55 Rust tests, 14 frontend tests and the production frontend build passed. Regression cases cover split-relay capability and counts, missing specifications, unsupported devices, removal of a saved orphaned relay, and the two-accessory airer split. The [current contract](../../current/xiaomi-homekit.md#apple-home-preview) describes the preview. Physical touch and Apple Home checks remain pending.
