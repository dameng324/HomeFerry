# Xiaomi Account Session Only

**Status** Implemented

**Legacy record** 0018. Original status `Completed`.

## Design

Use Xiaomi QR approval and regional account sessions for all Xiaomi requests. Remove application OAuth settings, callbacks, bearer transport and the dashboard controls for those paths. Reuse the existing QR session database and its account link so the current session and device selection can be read after upgrading.

## Verification

The Windows suite exercised QR approval, renewal, signed inventory and the HomeKit round trip. The deployed release loaded the existing QR session and retained the paired HomeKit bridge. The removed launch and callback routes both returned `404`.
