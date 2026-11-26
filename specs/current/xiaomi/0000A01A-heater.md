# Heater · `0000A01A`

Candidate dedicated heater control. Ambient temperature can publish today.

[Xiaomi device index](device-capabilities.md) · [Thermostat reference](../homekit/4A-Thermostat.md) · [HeaterCooler reference](../homekit/BC-HeaterCooler.md) · [TemperatureSensor](../homekit/8A-TemperatureSensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### zhimi.heater.mc2

Public instance `urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1)

#### heater · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |
| `2` | `fault` | `uint8` | `r+n` | — | `[0, 255, 1]` |
| `5` | `target-temperature` | `float` | `r+w+n` | `celsius` | `[18, 28, 1]` |

#### countdown · SIID `3`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `countdown-time` | `uint32` | `r+w+n` | `hours` | `[0, 12, 1]` |

#### environment · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `7` | `temperature` | `float` | `r+n` | `celsius` | `[-30, 100, 0.1]` |

#### physical-controls-locked · SIID `5`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `physical-controls-locked` | `bool` | `r+w+n` | — | — |

## Xiaomi Miot Auto reference

Miot Auto includes `heater` in its climate service converters and can assign a fixed operating mode for units with a power control but without a mode property. Its state logic uses the configured mode and power separately. Verify how the model reports active heating versus standby. [Climate service converter registration](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/core/device_customizes.py#L3788-L3805) · [Fixed mode and state handling](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/climate.py#L257-L301)

## Integration checks

1. Confirm that power and setpoint remain independent and record native setpoint step.
2. Exercise cold start, setpoint reached, idle and Off before choosing a current operating-state mapping.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
