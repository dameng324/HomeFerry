# AirPurifier · `BB`

HAP service UUID `000000BB-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi air purifiers](../xiaomi/0000A007-air-purifier.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Active | `B0` | `uint8` | `pr,pw,ev` | `0` Inactive, `1` Active |
| CurrentAirPurifierState | `A9` | `uint8` | `pr,ev` | `0` Inactive, `1` Idle, `2` PurifyingAir |
| TargetAirPurifierState | `A8` | `uint8` | `pr,pw,ev` | `0` Manual, `1` Auto |

## Mapping notes

Active represents enabled power. CurrentAirPurifierState distinguishes inactive, idle and purifying. TargetAirPurifierState selects manual or automatic operation. RotationSpeed and LockPhysicalControls are separate features. A purifier can also publish AirQualitySensor and FilterMaintenance services.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| LockPhysicalControls | `A7` | `uint8` | `pr,pw,ev` | `0` ControlLockDisabled, `1` ControlLockEnabled |
| Name | `23` | `string` | `pr` | max length `64` |
| RotationSpeed | `29` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| SwingMode | `B6` | `uint8` | `pr,pw,ev` | `0` SwingDisabled, `1` SwingEnabled |

## Integration checks

1. Read powered idle and active purifying states in both manual and automatic modes. Verify model preset handling and validate filter and particle observations on their related services.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
