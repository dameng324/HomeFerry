# LockManagement · `44`

HAP service UUID `00000044-0000-1000-8000-0026BB765291`. Candidate control service.

[HomeKit service index](device-capabilities.md) · [Xiaomi locks](../xiaomi/0000A038-lock.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| LockControlPoint | `19` | `tlv8` | `pw` | — |
| Version | `37` | `string` | `pr` | max length `64` |

## Mapping notes

LockManagement has a write-only TLV8 control point and a version string. This service requires a defined control-point protocol. Lock state and target belong to LockMechanism. [LockMechanism](45-LockMechanism.md)

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| AdministratorOnlyAccess | `01` | `bool` | `pr,pw,ev` | `true` or `false` |
| AudioFeedback | `05` | `bool` | `pr,pw,ev` | `true` or `false` |
| CurrentDoorState | `0E` | `uint8` | `pr,ev` | `0` Open, `1` Closed, `2` Opening, `3` Closing, `4` Stopped |
| LockManagementAutoSecurityTimeout | `1A` | `uint32` | `pr,pw,ev` | unit `seconds` |
| LockLastKnownAction | `1C` | `uint8` | `pr,ev` | `0` SecuredPhysically,Interior, `1` UnsecuredPhysically,Interior, `2` SecuredPhysically,Exterior, `3` UnsecuredPhysically,Exterior, `4` SecuredbyKeypad, `5` UnsecuredbyKeypad, `6` SecuredRemotely, `7` UnsecuredRemotely, `8` SecuredbyAutoSecureTimeout, `9` SecuredPhysically, `10` UnsecuredPhysically |
| Logs | `1F` | `tlv8` | `pr,ev` | — |
| MotionDetected | `22` | `bool` | `pr,ev` | `true` or `false` |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Verify supported commands, correct response behavior and that an independent HomeKit controller respects the declared permissions.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
