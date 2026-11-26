# HomeKit Refresh and Pairing Compatibility

**Status** Implemented

**Legacy record** 0015. Original status `Completed`.

## Background

The iPhone reported Accessory out of compliance after scanning the setup QR. The service logged a successful initial Pair-Setup. Compare the advertised accessory graph and refresh behavior with Home Assistant HomeKit, HAP-python and Xiaomi Miot Auto.

## Design

Add the HAP Protocol Information service and Version characteristic to the bridge accessory as in HAP-python. Publish air conditioner mode shortcuts as individually named bridged switches, following the separate accessory model used for switches in Home Assistant. Keep the primary air conditioner and curtain accessory IDs stable.

Provide a loopback dashboard action that persists an incremented configuration number, republishes mDNS and lets established sessions reconnect. A separate confirmed dashboard action clears controller pairing records and restores the setup QR entry after a failed enrollment. Preserve bridge identity and device selection. Record successful Pair Verify and the configuration version served to a paired controller. The dashboard reports the revision read by a controller in the current process.

## Verification

The independent controller completed QR Pair-Setup, read the bridge protocol version, reconnected after a manual refresh and completed another QR pairing after a confirmed reset. It also found and operated the separately bridged mode switch. On the Windows acceptance instance, the LAN advertised configuration 24. The service logged Pair-Setup, Pair Verify and delivery of the configuration 24 accessory list after the dashboard reset. Tile rendering and physical control remain checks for the iPhone operator.
