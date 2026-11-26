# OccupancySensor · `86`

Published for [Xiaomi 03](../xiaomi/0000A0BF-occupancy-sensor.md). [HomeKit service index](device-capabilities.md)

| Characteristic | Type | Format | Permissions | Values |
| --- | --- | --- | --- | --- |
| OccupancyDetected | `71` | `uint8` | `pr,ev` | `0` No One, `1` Has One |

HomeFerry polls presence state and sends events for observed changes. Quick Check, missing readings and stale readings are unavailable. Illuminance appears in a separate [LightSensor](84-LightSensor.md) service on the same accessory.

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json)
