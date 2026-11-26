# Contact sensor · `0000A016`

Aqara AQ2 publishes a HomeKit ContactSensor. The native Boolean `true` represents closed contacts and maps to HomeKit `0`.

[Xiaomi device index](device-capabilities.md) · [ContactSensor](../homekit/80-ContactSensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### lumi.sensor_magnet.aq2

Public instance `urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1) · [Raw JSON](#raw-json-for-lumisensor_magnetaq2-revision-1)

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

## Raw instance responses

### Raw JSON for lumi.sensor_magnet.aq2 revision 1

Instance `urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1","description":"Magnet Sensor","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:lumi-aq2:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:lumi-aq2:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:lumi-aq2:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:lumi-aq2:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:lumi-aq2:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:magnet-sensor:00007827:lumi-aq2:1","description":"Magnet Sensor","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:contact-state:0000007C:lumi-aq2:1","description":"Contact State","format":"bool","access":["read","notify"]}]}]}
```

</details>
