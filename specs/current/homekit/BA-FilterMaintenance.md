# FilterMaintenance · `BA`

HAP service UUID `000000BA-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi air purifiers](../xiaomi/0000A007-air-purifier.md) · [Xiaomi vacuums](../xiaomi/0000A006-vacuum.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| FilterChangeIndication | `AC` | `uint8` | `pr,ev` | `0` FilterOK, `1` ChangeFilter |

## Mapping notes

FilterChangeIndication signals whether a change is required. FilterLifeLevel is an optional percentage and ResetFilterIndication is a separate command when supported. Capture the thresholds and provider action semantics for the exact model.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| FilterLifeLevel | `AB` | `float` | `pr,ev` | min `0`, max `100`, step `1` |
| ResetFilterIndication | `AD` | `uint8` | `pw` | min `1`, max `1`, step `1` |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Test a low-life reading independently of change indication. If reset is supported, observe the result and the later filter-life value without conflating command completion with readback.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
