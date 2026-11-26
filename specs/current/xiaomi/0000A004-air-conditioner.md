# Air conditioner · `0000A004`

Native Thermostat with model-specific modes, one setpoint and ambient readings.

[Xiaomi device index](device-capabilities.md) · [Thermostat](../homekit/4A-Thermostat.md) · [TemperatureSensor](../homekit/8A-TemperatureSensor.md) · [HumiditySensor](../homekit/82-HumiditySensor.md) · [HeaterCooler reference](../homekit/BC-HeaterCooler.md)

## HomeFerry capability rules

Device type `air-conditioner` must expose exactly one `air-conditioner` service and a recognized ambient temperature property. The thermostat uses the first qualifying temperature property ordered by `siid` and `piid`.

| Function | Service and property | Access and format | Accepted values |
| --- | --- | --- | --- |
| Power | `air-conditioner.on` | `r+w`, `bool` | `false` powers off. A mode selection can request `true` before changing mode. |
| HVAC mode | `air-conditioner.mode` | `r+w`, integer enum | Values fit `uint8` and use unique codes. Accepted labels ignore case and surrounding whitespace. `Auto`/`Automatic`, `Heat`/`Heating`, `Cool`/`Cooling`, `Dry`/`Dehumidify`, and `Fan`/`Fan Only` map to separate roles. Duplicate recognized roles invalidate the control group. |
| Target temperature | `air-conditioner.target-temperature` | `r+w`, the six 8/16/32-bit integer formats or `float`/`double` | `celsius`, `[min,max,step]` with `0 ≤ min < max ≤ 50` and `0.1 ≤ step ≤ max − min`. Integer bounds and steps are integral for integer formats. Validate writes against this range and quantize to its step. |
| Ambient temperature | `environment.temperature` or `temperature-sensor.temperature` | `r`, numeric | `celsius`. HomeFerry accepts observations in `−100..100 °C`. |
| Ambient humidity | `environment.relative-humidity` or `humidity-sensor.relative-humidity` | `r`, numeric, optional | `percentage`, accepted observations `0..100`. Published as a separate HumiditySensor service. |

| Public model at revision `1` | `on` | `mode` and codes | `target-temperature` | Ambient readings |
| --- | --- | --- | --- | --- |
| `xiaomi.aircondition.mt7` | `(2,1)` | `(2,2)`, `2` Cool, `3` Dry, `4` Fan, `5` Heat | `(2,4)`, `float`, `[16,31,0.5]` °C | `temperature (4,7)`, `relative-humidity (4,9)` |
| `xiaomi.aircondition.ma5` | `(2,1)` | `(2,2)`, `1` Cool, `2` Dry, `3` Heat, `4` Fan | `(2,3)`, `float`, `[16,31,0.5]` °C | `temperature (4,1)` |

The models above both expose `fan-control.fan-level` and `vertical-swing` with different PIIDs. They also declare vendor controls such as eco and sleep mode. Dedicated fan speed, swing, target humidity, vendor presets and compressor telemetry are reference capabilities. Dry and Fan can appear as Cool in HomeKit. See the HomeKit section for the reverse mapping and the same-mode behavior. [MT7 spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1) · [MA5 spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1) · [Thermostat mapping](../homekit/4A-Thermostat.md)

## Public model profiles

### xiaomi.aircondition.ma5

Public instance `urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1)

#### air-conditioner · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |
| `2` | `mode` | `uint8` | `r+w+n` | — | `1` Cool, `2` Dry, `3` Heat, `4` Fan |
| `3` | `target-temperature` | `float` | `r+w+n` | `celsius` | `[16, 31, 0.5]` |
| `4` | `eco` | `bool` | `r+w+n` | — | — |
| `5` | `heater` | `bool` | `r+w+n` | — | — |
| `6` | `sleep-mode` | `bool` | `r+w+n` | — | — |
| `7` | `dryer` | `bool` | `r+w+n` | — | — |

#### fan-control · SIID `3`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `fan-level` | `uint8` | `r+w+n` | — | `0` Auto, `1` Level1, `2` Level2, `3` Level3, `4` Level4, `5` Level5, `6` Level6, `7` Level7 |
| `2` | `vertical-swing` | `bool` | `r+w+n` | — | — |
| `3` | `horizontal-swing` | `bool` | `r+w+n` | — | — |

#### environment · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `temperature` | `float` | `r+n` | `celsius` | `[-20, 80, 0.1]` |

#### alarm · SIID `5`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `alarm` | `bool` | `r+w+n` | — | — |

#### indicator-light · SIID `6`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |

### xiaomi.aircondition.mt7

Public instance `urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1)

#### air-conditioner · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |
| `2` | `mode` | `uint8` | `r+w+n` | — | `2` Cool, `3` Dry, `4` Fan, `5` Heat |
| `3` | `fault` | `string` | `r+n` | — | — |
| `4` | `target-temperature` | `float` | `r+w+n` | `celsius` | `[16, 31, 0.5]` |
| `7` | `eco` | `bool` | `r+w+n` | — | — |
| `9` | `heater` | `bool` | `r+w+n` | — | — |
| `10` | `dryer` | `bool` | `r+w+n` | — | — |
| `11` | `sleep-mode` | `bool` | `r+w+n` | — | — |
| `14` | `target-humidity` | `uint8` | `r+w+n` | `percentage` | `[0, 100, 1]` |
| `15` | `un-straight-blowing` | `bool` | `r+w+n` | — | — |

#### fan-control · SIID `3`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `2` | `fan-level` | `uint8` | `r+w+n` | — | `0` Auto, `1` Level1, `2` Level2, `3` Level3, `4` Level4, `5` Level5, `6` Level6, `7` Level7 |
| `4` | `vertical-swing` | `bool` | `r+w+n` | — | — |

#### environment · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `7` | `temperature` | `float` | `r+n` | `celsius` | `[-30, 100, 0.1]` |
| `9` | `relative-humidity` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |

#### alarm · SIID `5`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `alarm` | `bool` | `r+w+n` | — | — |

#### indicator-light · SIID `6`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |

#### electricity · SIID `8`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `electricity` | `float` | `r+n` | — | `[0, 999999.999999, 1e-06]` |
| `3` | `elec-count` | `uint16` | `r+n` | — | `[0, 65535, 1]` |

## Xiaomi Miot Auto reference

Miot Auto matches HVAC mode roles from descriptions and builds a combined provider command for power, mode and the target temperature. Its climate entity recognizes ambient readings from the climate service or related environment service. It resolves fan level, horizontal swing, vertical swing and vendor presets as distinct controls. Use each model revision to confirm state and capability before adding a control. [Mode, state and grouped writes](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/climate.py#L168-L429) · [Climate service converters](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/core/device_customizes.py#L3788-L3805)

## Integration checks

1. From power Off, select Heat and Cool separately. Confirm the provider receives power-on before the correct model-specific mode code and that the target temperature remains consistent.
2. Set an off-step value such as `23.7 °C` on a `0.5 °C` spec and check readback at `23.5 °C`.
3. Confirm Dry and Fan observations follow the Cool display rule and a repeated displayed mode preserves the current vendor mode. Check that the mode list matches the spec.
4. When adding an extension, verify fan-level values, the separate swing axes and controls such as eco or target humidity for the exact revision.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
