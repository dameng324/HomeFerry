# StatelessProgrammableSwitch · `89`

HAP service UUID `00000089-0000-1000-8000-0026BB765291`. Candidate event service.

[HomeKit service index](device-capabilities.md) · [Xiaomi wireless buttons](../xiaomi/0000A021-remote-control.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| ProgrammableSwitchEvent | `73` | `uint8` | `pr,ev` | `0` SinglePress, `1` DoublePress, `2` LongPress |

## Mapping notes

ProgrammableSwitchEvent reports an occurrence with single, double or long press semantics. If the model has multiple buttons, ServiceLabelIndex identifies each button within its grouping. Test repeated identical values as separate occurrences.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |
| ServiceLabelIndex | `CB` | `uint8` | `pr` | min `1`, max `255`, step `1` |

## Integration checks

1. Subscribe once and perform two identical presses, then a double press and a long press. Preserve order and prevent earlier presses from appearing after reconnect.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
