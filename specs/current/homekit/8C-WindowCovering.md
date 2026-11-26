# WindowCovering · `8C`

HAP service UUID `0000008C-0000-1000-8000-0026BB765291`. Published for a compatible positionable curtain.

[HomeKit service index](device-capabilities.md) · [Xiaomi curtains](../xiaomi/0000A00C-curtain.md)

## Published characteristics

| Characteristic | Code | Wire format | Permissions | Metadata and mapping |
| --- | --- | --- | --- | --- |
| CurrentPosition | `6D` | `uint8` | `pr,ev` | Percent open. `0` closed, `100` open, step `1`. |
| TargetPosition | `7C` | `uint8` | `pr,pw,ev` | Percent requested open, `0..100`, step `1`. Set `0` to close or `100` to open. |
| PositionState | `72` | `uint8` | `pr,ev` | `0` decreasing or closing, `1` increasing or opening, `2` stopped. HomeFerry maps the Xiaomi status label to this enum. |

Optional HAP characteristics for a future covering include `HoldPosition` (`6F`, Boolean, `pw`), `ObstructionDetected` (`24`, Boolean, `pr,ev`), current and target horizontal tilt (`6C` and `7B`), and current and target vertical tilt (`6E` and `7D`). Tilt values are integer degrees `−90..90`, step `1`. Current tilt is `pr,ev` and target tilt is `pr,pw,ev`. Validate movement status and watch the actual curtain direction when testing position. [Xiaomi curtain properties](../xiaomi/0000A00C-curtain.md)

## Clothes airer mapping

The [M1 Super](../xiaomi/0000A00D-airer.md) uses two endpoints, `100` for Up and `0` for Down. Write `true` to Hold Position to send Pause. Current and target position reflect the last acknowledged endpoint. The value `50` represents unknown position at startup or after Pause. The service has no travel feedback and publishes stopped as its motion placeholder.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| CurrentHorizontalTiltAngle | `6C` | `int` | `pr,ev` | min `-90`, max `90`, step `1`, unit `arcdegrees` |
| TargetHorizontalTiltAngle | `7B` | `int` | `pr,pw,ev` | min `-90`, max `90`, step `1`, unit `arcdegrees` |
| Name | `23` | `string` | `pr` | max length `64` |
| ObstructionDetected | `24` | `bool` | `pr,ev` | `true` or `false` |
| HoldPosition | `6F` | `bool` | `pw` | `true` or `false` |
| CurrentVerticalTiltAngle | `6E` | `int` | `pr,ev` | min `-90`, max `90`, step `1`, unit `arcdegrees` |
| TargetVerticalTiltAngle | `7D` | `int` | `pr,pw,ev` | min `-90`, max `90`, step `1`, unit `arcdegrees` |

## Integration checks

1. Check physical direction at `0`, `50` and `100`. Confirm CurrentPosition, TargetPosition and PositionState update independently.
2. For an extension, exercise Hold Position while the covering is moving and verify obstruction and tilt separately.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
