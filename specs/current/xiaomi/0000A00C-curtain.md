# Curtain · `0000A00C`

One WindowCovering from a compatible position and movement service.

[Xiaomi device index](device-capabilities.md) · [WindowCovering](../homekit/8C-WindowCovering.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### lumi.curtain.hmcn01

Public instance `urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1)

#### curtain · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `fault` | `uint8` | `r+n` | — | `0` No Faults |
| `2` | `motor-control` | `uint8` | `w` | — | `0` Pause, `1` Open, `2` Close, `3` Toggle |
| `3` | `current-position` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |
| `6` | `status` | `uint8` | `r+n` | — | `0` Stopped, `1` Opening, `2` Closing |
| `7` | `target-position` | `uint8` | `r+w+n` | `percentage` | `[0, 100, 1]` |

#### curtain-cfg · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `manual-enabled` | `int32` | `r+w+n` | — | `0` Disable, `1` Enable |
| `2` | `polarity` | `int32` | `r+w+n` | — | `0` Positive, `1` Reverse |
| `3` | `pos-limit` | `int32` | `r+w+n` | — | `0` Unlimit, `1` Limit |
| `4` | `en-night-tip-light` | `int32` | `r+w+n` | — | `0` Disable, `1` Enable |
| `5` | `run-time` | `int32` | `r+n` | — | `[0, 255, 1]` |

#### motor-controller · SIID `5`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `adjust-value` | `int32` | `w` | — | `[-100, 100, 1]` |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| event | `1` | `cutain-manual-open` | — | — |
| event | `2` | `cutain-manual-close` | — | — |

## Xiaomi Miot Auto reference

Miot Auto can use `motor_control` for Open, Close and Stop or Pause. It falls back to target position for Open and Close and exposes model options for reversed direction, position remapping and approximate closed thresholds. HomeFerry currently requires a readable current position, a readable and writable target position, and distinct Opening, Closing and Stopped codes. Position properties use integer percentages with `[0,100,1]`. [Cover property resolution and commands](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/cover.py#L64-L235)

## Integration checks

1. Set `0`, `50` and `100` while observing actual direction, reported current position, target position and movement state.
2. Check the result after a physical remote command and when the curtain reaches an end stop.
3. If evaluating Stop or Hold, resolve the declared motor-control enum and test whether the operation interrupts movement without moving the target.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
