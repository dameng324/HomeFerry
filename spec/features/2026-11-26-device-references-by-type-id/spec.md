# 0024 Device references by type ID

**Status** Implemented

**Legacy record** 0024. Original status `Completed`.

## Scope

Split the Xiaomi and HomeKit capability references into one Markdown document per device type represented in the reference. Use the Xiaomi MIoT device type ID and the HomeKit HAP service type ID in filenames. Preserve navigable indexes, the bridge contract, and model and revision provenance.

## Acceptance

- Give each documented type its own page with controls, parameters, wire metadata, HomeFerry mapping status, integration checks and sources.
- Compare model mappings with public MIoT instances, Xiaomi Miot Auto source and documentation, and the pinned HAP catalog. Link relevant HomeFerry implementation and tests.
- Validate type IDs, table structure, local links and section anchors. Keep common conventions and cross-device workflow in the indexes.

## Verification

The indexes link to 16 MIoT device type pages and 26 HAP service type pages. The document audit verified 18 public model revisions, 153 MIoT property rows, 36 actions and events, 185 HAP characteristic rows, 134 tables, 258 local references and 25 links to the pinned Xiaomi Miot Auto source. Windows formatting, strict Clippy, all 38 Rust tests and the locked release build passed.
