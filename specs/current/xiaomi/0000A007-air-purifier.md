# Air purifier · `0000A007`

Candidate device control. Qualifying temperature and humidity readings can publish today.

[Xiaomi device index](device-capabilities.md) · [AirPurifier](../homekit/BB-AirPurifier.md) · [AirQualitySensor](../homekit/8D-AirQualitySensor.md) · [FilterMaintenance](../homekit/BA-FilterMaintenance.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### zhimi.airpurifier.ma4

Public instance `urn:miot-spec-v2:device:air-purifier:0000A007:zhimi-ma4:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-purifier:0000A007:zhimi-ma4:1)

#### air-purifier · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `fault` | `uint8` | `r+n` | — | `0` No faults, `1` m1_run, `2` m1_stuck, `3` no_sensor, `4` error_hum, `5` error_temp |
| `2` | `on` | `bool` | `r+w+n` | — | — |
| `4` | `fan-level` | `uint8` | `r+w+n` | — | `1` Level1, `2` Level2, `3` Level3 |
| `5` | `mode` | `uint8` | `r+w+n` | — | `0` Auto, `1` Sleep, `2` Favorite, `3` None |

#### environment · SIID `3`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `6` | `pm2.5-density` | `float` | `r+n` | — | `[0, 600, 1]` |
| `7` | `relative-humidity` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |
| `8` | `temperature` | `float` | `r+n` | `celsius` | `[-40, 125, 0.1]` |

#### filter · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `3` | `filter-life-level` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |
| `5` | `filter-used-time` | `uint16` | `r+n` | `hours` | `[0, 10000, 1]` |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| action | `1` | `reset-filter-life` | — | — |

#### physical-controls-locked · SIID `7`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `physical-controls-locked` | `bool` | `r+w+n` | — | — |

#### motor-speed · SIID `10`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `8` | `motor1-speed` | `int32` | `r` | — | `[0, 3000, 1]` |
| `9` | `motor1-set-speed` | `int32` | `r+w` | — | `[0, 3000, 1]` |
| `10` | `favorite-fan-level` | `int32` | `r+w` | — | `[0, 14, 1]` |

## Xiaomi Miot Auto reference

Miot Auto uses its fan converter for air-purifier power, presets, fan levels and swing. The model customization groups polling by property and exposes maintenance and environment values separately. Use the actual service definition to distinguish automatic mode, sleep mode, favorite speeds and purifier activity. [Air purifier converter registration](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/core/device_customizes.py#L3774-L3787) · [Fan percentage and preset conversion](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/fan.py#L62-L224)

## Integration checks

1. Check all manual level codes and automatic mode under different air conditions.
2. Verify which property provides PM2.5 and its physical unit before exposing HAP PM2.5 Density. Confirm the filter percentage and separate reset action.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
