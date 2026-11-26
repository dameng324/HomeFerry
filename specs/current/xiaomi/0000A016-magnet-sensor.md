# Contact sensor · `0000A016`

Candidate binary state mapping.

[Xiaomi device index](device-capabilities.md) · [ContactSensor](../homekit/80-ContactSensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### lumi.sensor_magnet.aq2

Public instance `urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1)

#### magnet-sensor · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `contact-state` | `bool` | `r+n` | — | — |

## Xiaomi Miot Auto reference

Miot Auto selects `contact_state` for magnet sensors and enables its state reversal for the door entity. It also accepts a configured state property or polarity override. HomeKit encodes detected contact as `0` and no contact as `1`. [Contact state and reverse-state setting](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/binary_sensor.py#L136-L193)

## Integration checks

1. Record provider values with the magnet present and absent. Confirm the final Apple Home label for both positions.
2. Check whether gateway state or delayed events can temporarily report an older position. Use observed polarity in the test fixture.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
