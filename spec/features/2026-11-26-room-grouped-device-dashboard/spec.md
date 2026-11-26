# Room-Grouped Device Dashboard

**Status** Implemented

**Legacy record** 0012. Original status `Completed`.

## Scope

Group the dashboard device list by Xiaomi home and room. Preserve global device search, home filtering, the selected-only filter and device selection controls.

## Design

Use the existing inventory snapshot to group placements by home and room identifiers. Show devices in every matching placement and at most once per room. Place devices linked to a home without a room under an unassigned-room group. Show directly shared and unplaced devices separately when viewing all homes. Display unique device totals even when a device has multiple placements. Grouping applies only to the dashboard.

## Acceptance

Verify multiple homes with duplicate room names, devices in multiple rooms, roomless and shared devices, and filter combinations. The automated tests cover these cases. The Windows release served the updated frontend and produced eight room groups from the live inventory of 60 devices.
