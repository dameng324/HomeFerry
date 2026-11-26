# GarageDoorOpener · `41`

HAP service UUID `00000041-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| CurrentDoorState | `0E` | `uint8` | `pr,ev` | `0` Open, `1` Closed, `2` Opening, `3` Closing, `4` Stopped |
| TargetDoorState | `32` | `uint8` | `pr,pw,ev` | `0` Open, `1` Closed |
| ObstructionDetected | `24` | `bool` | `pr,ev` | `true` or `false` |

## Mapping notes

TargetDoorState requests Open or Closed. CurrentDoorState distinguishes settled, moving and stopped. ObstructionDetected is required and needs a real observation or tested device status mapping.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| LockCurrentState | `1D` | `uint8` | `pr,ev` | `0` Unsecured, `1` Secured, `2` Jammed, `3` Unknown |
| LockTargetState | `1E` | `uint8` | `pr,pw,ev` | `0` Unsecured, `1` Secured |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Verify direction, endpoint state, a stopped movement and obstruction in a safe fixture. Confirm an obstruction changes the HAP state independently of the requested target.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
