# Device bridge eligibility and preview

**Status** Draft

**Drafted** 2026-11-26

**Approval** Pending review.

## Problem and scope

Operators mainly discover bridge support from a selection button and its tooltip. Surface which devices can be bridged, what Apple Home will expose, and why the selection action is unavailable when the system can identify the reason. [Current device browsing](../../current/dashboard.md#device-browsing) · [Supported capabilities](../../current/xiaomi-homekit.md#supported-devices-and-capabilities)

## Requirements

- Show eligibility directly on the device card. Distinguish a verified mapping, a device controllable in the dashboard only, a profile pending verification, a temporary failure to resolve its specification, and a model or function with an established support limitation. Present only reasons supported by the current inventory and specification data.
- Keep device connectivity, selection and publication visible as separate facts. A previously selected device must remain removable even if its profile becomes unavailable. [Bridge selection](../../current/xiaomi-homekit.md#supported-devices-and-capabilities)
- Show a preview of the Apple Home services and controls before selection. Include accessory counts for models with split publication, such as the airer's lift and light. Use the same verified mapping inputs as the bridge, including exact model revisions and split relay channels. [Current mappings](../../current/xiaomi-homekit.md)
- Make eligibility and preview discoverable on touch screens and with the keyboard. Use readable badges or inline text and provide an explanation when the selection action is unavailable.

## Open decisions

- Decide where the preview expands on desktop and on smaller screens.
- Define which explanations can suggest a concrete next step, such as retrying a failed specification lookup.

## Acceptance criteria

- With fixture devices for a supported light, split relay and separate airer accessories, each preview matches the published accessory count and capabilities.
- A dashboard-only device, an unsupported device and a temporarily unresolved model show distinguishable states. The dashboard presents an accurate reason when evidence is available.
- An already-selected device with an unavailable profile can still be removed. The operator can find the eligibility and preview with both keyboard and touch interaction.

## Verification

Pending implementation. Compare frontend states with the selection and publication results from the same fixtures.
