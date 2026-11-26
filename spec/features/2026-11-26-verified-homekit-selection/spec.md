# 0042 Verified HomeKit selection

**Status** Implemented

**Legacy record** 0042. Original status `Completed`.

Offer bridge selection only for an inventory entry with a resolved, publishable HomeKit profile. Use the active bridge specification endpoint and the same projection rules for the dashboard and HAP. Identify the resulting HomeKit capabilities at the selection control. Unsupported or unresolved entries have no add control. A stored selection can still be removed. Preserve the protected outlet restriction and existing bridge identities.

The rule requires a mapped primary service for controllable device families. Supported sensor families can publish read-only services. Explicitly scoped compound profiles can publish a subset of the device features. Resolve split relays through their verified parent. Eligibility describes model support. Live readings may be temporarily unavailable.

## Acceptance

Verify known supported, partial and unsupported models, a missing specification, an invalid split alias, and a stored selection that can still be removed. Run native Windows checks and validate deployed selection against the live inventory without sending equipment writes.

## Verification

The signed fixture exercised a supported relay, dashboard-only vacuum, a curtain with an incomplete HomeKit profile, a lock, the protected outlet, a failed public specification lookup and removal of a saved split relay after its parent disappeared. Windows formatting, strict Clippy, 50 Rust tests, nine web tests and the production builds passed.

The deployed selection API resolved 31 of 60 inventory entries and listed their projected characteristics and services. It rejected the live door lock selection. The paired bridge reported revision `45` and preserved the 22 published inventory entries. Both the release and rollback artifacts were verified.
