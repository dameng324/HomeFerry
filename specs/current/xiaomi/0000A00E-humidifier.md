# Humidifier · `0000A00E`

Candidate device control. Qualifying humidity and temperature readings can publish today.

[Xiaomi device index](device-capabilities.md) · [HumidifierDehumidifier](../homekit/BD-HumidifierDehumidifier.md) · [HumiditySensor](../homekit/82-HumiditySensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### zhimi.humidifier.ca4

Public instance `urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1)

#### humidifier · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |
| `2` | `fault` | `uint8` | `r+n` | — | `[0, 15, 1]` |
| `5` | `fan-level` | `uint8` | `r+w+n` | — | `0` Auto, `1` Level1, `2` Level2, `3` Level3 |
| `6` | `target-humidity` | `uint8` | `r+w+n` | `percentage` | `[30, 80, 1]` |
| `7` | `water-level` | `uint8` | `r+n` | — | `[0, 128, 1]` |
| `8` | `dry` | `bool` | `r+w+n` | — | — |
| `9` | `use-time` | `int32` | `r+n` | — | `[0, 2147483600, 1]` |
| `10` | `button-pressed` | `uint8` | `r+n` | — | `0` none, `1` led, `2` power |
| `11` | `speed-level` | `int32` | `r+w+n` | — | `[200, 2000, 10]` |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| event | `1` | `low-water-level` | — | — |

#### environment · SIID `3`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `7` | `temperature` | `float` | `r+n` | `celsius` | `[-40, 125, 0.1]` |
| `8` | `fahrenheit` | `float` | `r+n` | — | `[-40, 257, 0.1]` |
| `9` | `relative-humidity` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |

#### physical-controls-locked · SIID `6`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `physical-controls-locked` | `bool` | `r+w+n` | — | — |

## Xiaomi Miot Auto reference

Miot Auto resolves actual humidity from the humidifier or environment converter. Its entity derives target bounds from either a range or an enum, supports a model factor for target humidity conversion and can power on before setting humidity or a named mode. [Humidifier setpoint and mode handling](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/humidifier.py#L36-L147)

## Integration checks

1. Verify setpoint minimum and maximum and update actual humidity independently.
2. Record water-level raw minimum and maximum and check any calibration before representing tank level as a percent.
3. Capture low-water and idle state alongside power. Check which states disable humidification while retaining the On value.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
