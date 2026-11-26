# 0038 Room sensors, P8 fan and M2 purifier

**Status** Implemented

**Legacy record** 0038. Original status `Completed`.

Support the Aqara AQ2 contact sensor, MiaoMiaoCe T1 and T9 temperature/humidity sensors, Xiaomi 03 presence sensor, Dmaker P8 fan and Zhimi M2 air purifier in Apple Home. Resolve the exact public MIoT revisions. Keep the critical Aqara `lumi.plug.v1` outlet excluded from selection and publication. Scope this change to HomeKit and use the existing dashboard for bridge selection.

## Mapping

- AQ2 publishes ContactSensor. T1/T9 publish TemperatureSensor and HumiditySensor. Xiaomi 03 publishes OccupancySensor and LightSensor. Map No One and Has One explicitly. Treat Quick Check as unavailable.
- P8 publishes Fanv2 with power, three discrete speed levels and horizontal swing. Report speed levels on a 0–100 scale and quantize to native steps. A zero speed turns the fan off. Apply acknowledged state through the existing HAP transaction path.
- M2 publishes AirPurifier, FilterMaintenance, temperature and humidity. Target mode maps Auto directly and Manual to Favorite. Sleep remains a vendor preset. Use enabled power as the running-state approximation because the model has no separate operation status. Publish AirQualitySensor and PM2.5 after verifying the MIoT unit. Leave filter reset out of scope.
- Poll sensors through the existing signed QR HTTP session and expire stale observations. Preserve accessory identities and pairing. No property pushes are available from the current session.

## Acceptance

- Check exact model properties, HAP values and permissions, unavailable values, sensor transitions, model-scoped writes and the critical outlet exclusion in private synthetic fixtures.
- Run native Windows checks and deploy with rollback. Add the eight requested inventory entries to the existing selection. Verify read-only publication and controller refresh. Record fixture results separately from physical hardware checks.

## Verification

The signed fixture covered contact polarity, presence transitions through Quick Check, illuminance, both combined sensor revisions, purifier measurements, filter life, grouped fan and purifier writes, invalid fan orders and protected outlet rejection. The public model responses were verified byte for byte. Windows formatting, strict Clippy, all 49 Rust tests, all seven web tests, and both production builds passed.

The Windows acceptance bridge published all eight requested devices and retained its existing pairing. The Apple Home controller read configuration revision `45`, which was also advertised over mDNS. HomeFerry reported 22 selected and published inventory entries and 23 HomeKit accessories. The protected outlet was absent from all three selection and publication lists. A rollback executable and bridge database were retained. Live validation covered publication and controller refresh. Physical operation of the fan and purifier and sensor response time still need observation.
