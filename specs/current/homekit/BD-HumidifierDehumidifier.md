# HumidifierDehumidifier · `BD`

HAP service UUID `000000BD-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi humidifiers](../xiaomi/0000A00E-humidifier.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Active | `B0` | `uint8` | `pr,pw,ev` | `0` Inactive, `1` Active |
| CurrentHumidifierDehumidifierState | `B3` | `uint8` | `pr,ev` | `0` Inactive, `1` Idle, `2` Humidifying, `3` Dehumidifying |
| TargetHumidifierDehumidifierState | `B4` | `uint8` | `pr,pw,ev` | `0` HumidifierorDehumidifier, `1` Humidifier, `2` Dehumidifier |
| CurrentRelativeHumidity | `10` | `float` | `pr,ev` | min `0`, max `100`, step `1`, unit `percentage` |

## Mapping notes

CurrentRelativeHumidity and one or both target thresholds describe distinct readings and settings. Limit TargetHumidifierDehumidifierState to supported operating modes. WaterLevel represents a percentage only after model-specific scaling is established.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| LockPhysicalControls | `A7` | `uint8` | `pr,pw,ev` | `0` ControlLockDisabled, `1` ControlLockEnabled |
| Name | `23` | `string` | `pr` | max length `64` |
| RelativeHumidityDehumidifierThreshold | `C9` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| RelativeHumidityHumidifierThreshold | `CA` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| RotationSpeed | `29` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| SwingMode | `B6` | `uint8` | `pr,pw,ev` | `0` SwingDisabled, `1` SwingEnabled |
| WaterLevel | `B5` | `float` | `pr,ev` | min `0`, max `100`, step `1`, unit `percentage` |

## Integration checks

1. Exercise inactive, idle and humidifying or dehumidifying states. Verify setpoint bounds, tank level and independent relative humidity updates.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
