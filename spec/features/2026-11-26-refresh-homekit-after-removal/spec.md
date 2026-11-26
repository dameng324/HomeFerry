# Refresh HomeKit Controllers After Device Removal

**Status** Implemented

**Legacy record** 0013. Original status `Completed`.

## Background

On the Windows acceptance instance, removing selected devices reduced the published accessory count and updated the mDNS configuration number. The iPhone still showed an offline tile.

## Design

After publishing a layout that removes an accessory, issue a bounded grace period for already verified connections to finish active requests before reconnecting. The mDNS advertisement gets time to publish the updated configuration number. Retain stored pairings and stable accessory identifiers. New sessions can read the current layout immediately.

## Acceptance

The independent controller test observed existing sessions close after removal. Pair Verify succeeded with the stored credentials, the refreshed accessory list omitted the removed device, and re-selection retained its accessory identifier. The updated Windows release advertised its new configuration number with the existing pairing and five published accessories. Tile removal on the iPhone still needs confirmation.
