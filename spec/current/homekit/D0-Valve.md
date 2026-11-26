# Valve · `D0`

HAP service UUID `000000D0-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Active | `B0` | `uint8` | `pr,pw,ev` | `0` Inactive, `1` Active |
| InUse | `D2` | `uint8` | `pr,ev` | `0` Notinuse, `1` Inuse |
| ValveType | `D5` | `uint8` | `pr,ev` | `0` Genericvalve, `1` Irrigation, `2` Showerhead, `3` Waterfaucet |

## Mapping notes

Active is the requested valve state. InUse describes operation and ValveType describes its intended function. SetDuration and RemainingDuration are optional and represent independent values in seconds.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| IsConfigured | `D6` | `uint8` | `pr,ev` | `0` NotConfigured, `1` Configured |
| Name | `23` | `string` | `pr` | max length `64` |
| RemainingDuration | `D4` | `uint32` | `pr,ev` | min `0`, max `3600`, step `1`, unit `seconds` |
| ServiceLabelIndex | `CB` | `uint8` | `pr` | min `1`, max `255`, step `1` |
| SetDuration | `D3` | `uint32` | `pr,pw,ev` | min `0`, max `3600`, step `1`, unit `seconds` |
| StatusFault | `77` | `uint8` | `pr,ev` | `0` NoFault, `1` GeneralFault |

## Integration checks

1. Verify active and in-use state during opening, closing and timed shutoff. Check duration limits and elapsed time readback.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
