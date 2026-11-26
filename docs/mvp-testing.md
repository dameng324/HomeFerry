# MVP Acceptance Test

Use this checklist for an end-to-end acceptance run with a Xiaomi account, physical devices, and an iPhone on the Windows host's LAN. The Windows acceptance instance has completed QR sign-in, inventory discovery, iPhone pairing and light control. [Standalone onboarding](../specs/features/0009-xiaomi-zero-config.md)

## Before starting

- Use the [native Windows build](../README.md#run-on-windows). Node.js is required to build the frontend; it is not required to run the resulting executable. Linux Docker Compose is optional deployment documentation.
- Select a nonessential device from each available supported type. Check its capabilities against the current support table. [Xiaomi devices in Apple Home](../specs/current/xiaomi-homekit.md)
- Use default QR sign-in. Match the region in the Xiaomi Home app. [Xiaomi account authorization](../specs/current/authentication.md)
- Configure HAP on the Windows computer's LAN address using [HAP settings](../specs/current/homekit-bridge.md). Set `"live": true`, `"advertise": true` and the trusted LAN IPv4 address. Use a dedicated state directory and private setup code. Use a test Apple Home if possible.

## Single end-to-end pass

1. Start HomeFerry. Open `http://127.0.0.1:8080/` from the Windows host. In **连接设置** (Connections), choose the Xiaomi Home region and press **扫码连接米家** (QR sign-in). Confirm on the phone, then choose **设备** (Devices) and click **刷新设备** (Refresh inventory). Check household and room membership against Xiaomi Home.
2. Press **加入桥接** (Select for bridge) on the devices you want to test. Allow about 30 seconds for a handful of models to load. In iPhone Home, select **Add Accessory** and scan the QR code displayed by **连接设置 → Apple 家庭桥接 → 显示配对二维码**. Verify that the supported devices appear. Manage Apple Home rooms separately.
3. Toggle the switch, outlet and light in Apple Home and verify the physical device or Xiaomi Home follows. For a curtain, request a middle position and verify the final position and movement state. For an air conditioner, verify power, Heat or Cool, and the setpoint. Change a value in Xiaomi Home and verify Apple Home follows within a few polling cycles. Compare temperature and humidity readings with Xiaomi Home, allowing for source refresh intervals and display rounding.
4. Restart HomeFerry with the same state directory. Verify HomeKit does not require re-pairing and existing devices retain their room assignments. Rename or move an accessory in Xiaomi Home and refresh inventory; its `id` should stay the same. Remove a nonessential device from the local selection page and check that its tile disappears from Apple Home. Re-select it and verify that the other devices remain available. Apple Home may retain a local display name.
5. Optionally power off a nonessential device temporarily and confirm the bridge does not keep showing stale readings indefinitely. Bring it online and verify polling recovers. Remove the test bridge in Apple Home when finished.

For a failure, record the step, device model (if applicable), iOS version and the displayed diagnostic ID. See [Windows troubleshooting](manual-testing.md) for safe log collection.
