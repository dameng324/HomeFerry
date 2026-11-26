# LockMechanism · `45`

HAP service UUID `00000045-0000-1000-8000-0026BB765291`. Candidate lock state and control service.

[HomeKit service index](device-capabilities.md) · [Xiaomi locks](../xiaomi/0000A038-lock.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| LockCurrentState | `1D` | `uint8` | `pr,ev` | `0` Unsecured, `1` Secured, `2` Jammed, `3` Unknown |
| LockTargetState | `1E` | `uint8` | `pr,pw,ev` | `0` Unsecured, `1` Secured |

## Mapping notes

LockCurrentState reports observed physical state, including jammed and unknown. LockTargetState reports the desired locked or unlocked state. An acknowledged command can precede the actual change of the bolt.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Use an authorized hardware fixture to verify both targets, jammed and unknown. Read current state after the operation and compare it with the actual bolt position.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
