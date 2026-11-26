# MotionSensor · `85`

HAP service UUID `00000085-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi motion sensors](../xiaomi/0000A014-motion-sensor.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| MotionDetected | `22` | `bool` | `pr,ev` | `true` or `false` |

## Mapping notes

MotionDetected describes a Boolean state. Define how the state clears when a provider reports a detection event or an elapsed duration. Ambient light belongs on a separate LightSensor when available. [LightSensor](84-LightSensor.md)

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| StatusActive | `75` | `bool` | `pr,ev` | `true` or `false` |
| StatusFault | `77` | `uint8` | `pr,ev` | `0` NoFault, `1` GeneralFault |
| StatusTampered | `7A` | `uint8` | `pr,ev` | `0` NotTampered, `1` Tampered |
| StatusLowBattery | `79` | `uint8` | `pr,ev` | `0` BatteryLevelNormal, `1` BatteryLevelLow |
| Name | `23` | `string` | `pr` | max length `64` |
| ContributingSensors | `8086` | `tlv8` | `pr,ev` | — |
| MotionEnabled | `8087` | `bool` | `pr,pw,ev,tw` | `true` or `false` |

## Integration checks

1. Verify detection, clear, and consecutive detections. Compare any device or gateway timeout with the bridge’s observed clear state.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
