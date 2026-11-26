# Fanv2 · `B7`

HAP service UUID `000000B7-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi fans](../xiaomi/0000A005-fan.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Active | `B0` | `uint8` | `pr,pw,ev` | `0` Inactive, `1` Active |

## Mapping notes

Active controls power. Optional RotationSpeed needs a defensible percentage mapping for every native discrete level or ranged step. CurrentFanState describes actual activity. TargetFanState selects Manual or Auto where supported. RotationDirection refers to rotation direction and SwingMode refers to oscillation.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| CurrentFanState | `AF` | `uint8` | `pr,ev` | `0` Inactive, `1` Idle, `2` BlowingAir |
| TargetFanState | `BF` | `uint8` | `pr,pw,ev` | `0` Manual, `1` Auto |
| LockPhysicalControls | `A7` | `uint8` | `pr,pw,ev` | `0` ControlLockDisabled, `1` ControlLockEnabled |
| Name | `23` | `string` | `pr` | max length `64` |
| RotationDirection | `28` | `int` | `pr,pw,ev` | `0` Clockwise, `1` Counter-clockwise |
| RotationSpeed | `29` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| SwingMode | `B6` | `uint8` | `pr,pw,ev` | `0` SwingDisabled, `1` SwingEnabled |

## Integration checks

1. Map every hardware fan level in both directions. Confirm the effect of zero speed on Active and verify swing on the correct hardware axis.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
