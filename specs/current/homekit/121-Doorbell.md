# Doorbell · `121`

HAP service UUID `00000121-0000-1000-8000-0026BB765291`. Candidate event service.

[HomeKit service index](device-capabilities.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| ProgrammableSwitchEvent | `73` | `uint8` | `pr,ev` | `0` SinglePress, `1` DoublePress, `2` LongPress |

## Mapping notes

ProgrammableSwitchEvent belongs to the doorbell press service. Camera streaming uses a separate service and session contract. When integrating a combined device, verify the press event and stream negotiation independently. [Camera streaming](110-CameraRTPStreamManagement.md)

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Brightness | `08` | `int` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| Mute | `11A` | `bool` | `pr,pw,ev` | `true` or `false` |
| Name | `23` | `string` | `pr` | max length `64` |
| OperatingStateResponse | `232` | `tlv8` | `pr,ev` | — |
| Volume | `119` | `uint8` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |

## Integration checks

1. Check that a physical press produces one correctly typed notification. Exercise repeated presses while a stream is active and while it is unavailable.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
