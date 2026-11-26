# 0039 Dashboard room device state

**Status** Implemented

**Legacy record** 0039. Original status `Completed`.

Show the AQ2, T1/T9, Xiaomi 03, P8 and M2 state in the dashboard device cards and details. Use live Xiaomi properties from the existing account and inventory. Dashboard state is available independently of bridge selection.

- Resolve the same model profiles as HomeKit and batch state requests for the visible eligible cards. Show native temperature, humidity, illuminance, PM2.5 and filter life. Show open or closed, occupied or unoccupied, and native fan and purifier settings. Display unavailable readings explicitly. Keep state read-only and keep the protected outlet outside the route.
- Refresh while browsing and while a device's dialog is open. Test provider property routing, partial results and value rendering with synthetic data. Verify the live dashboard route and deployed assets on Windows.

## Verification

The signed fixture checked mixed power and room requests, unselected devices, missing values, zero lux, negative temperatures, native presets and exclusion of the protected outlet. All 49 Rust tests, nine web tests, formatting, strict Clippy and the locked Windows release build passed.

The Windows acceptance instance returned all expected fields for all eight devices. The deployed executable served the updated dashboard assets. The existing pairing and HomeKit configuration revision `45` were verified after restart. A rollback executable and bridge database were retained.
