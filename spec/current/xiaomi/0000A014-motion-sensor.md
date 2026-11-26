# Motion sensor · `0000A014`

Candidate state and event mapping.

[Xiaomi device index](device-capabilities.md) · [MotionSensor](../homekit/85-MotionSensor.md) · [LightSensor](../homekit/84-LightSensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### lumi.sensor_motion.aq2

Public instance `urn:miot-spec-v2:device:motion-sensor:0000A014:lumi-aq2:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:motion-sensor:0000A014:lumi-aq2:1) · [Raw JSON](#raw-json-for-lumisensor_motionaq2-revision-1)

#### motion-sensor · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `motion-state` | `bool` | `r+n` | — | — |
| `2` | `illumination` | `uint16` | `r+n` | `lux` | `[0, 65535, 1]` |
| `3` | `no-motion-duration` | `uint16` | `r+n` | `minutes` | `2` 2 Minutes, `5` 5 Minutes, `10` 10 Minutes, `20` 20 Minutes, `30` 30 Minutes |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| event | `1` | `motion-detected` | — | — |

## Xiaomi Miot Auto reference

Miot Auto prefers `motion_state` or `no_motion_duration` and accepts certain models with a separate `nobody_time` service. For a duration-based reading it converts minutes where necessary and applies a derived or configured motion timeout. Test the underlying state path before choosing a HomeKit reset policy. [Motion state and timeout fallback](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/binary_sensor.py#L115-L193)

## Integration checks

1. Observe a detection and its clearing transition, then another detection while the previous state is active.
2. Test the lux property separately and map no-motion duration or an event trigger only when supported by the model.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)

## Raw instance responses

### Raw JSON for lumi.sensor_motion.aq2 revision 1

Instance `urn:miot-spec-v2:device:motion-sensor:0000A014:lumi-aq2:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:motion-sensor:0000A014:lumi-aq2:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:motion-sensor:0000A014:lumi-aq2:1","description":"Motion Sensor","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:lumi-aq2:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:lumi-aq2:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:lumi-aq2:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:lumi-aq2:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:lumi-aq2:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:motion-sensor:00007825:lumi-aq2:1","description":"Motion Sensor","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:motion-state:0000007D:lumi-aq2:1","description":"Motion State","format":"bool","access":["read","notify"]},{"iid":2,"type":"urn:miot-spec-v2:property:illumination:0000004E:lumi-aq2:1","description":"Illumination","format":"uint16","access":["read","notify"],"unit":"lux","value-range":[0,65535,1]},{"iid":3,"type":"urn:miot-spec-v2:property:no-motion-duration:000000CB:lumi-aq2:1","description":"No Motion Duration","format":"uint16","access":["read","notify"],"unit":"minutes","value-list":[{"value":2,"description":"2 Minutes"},{"value":5,"description":"5 Minutes"},{"value":10,"description":"10 Minutes"},{"value":20,"description":"20 Minutes"},{"value":30,"description":"30 Minutes"}]}],"events":[{"iid":1,"type":"urn:miot-spec-v2:event:motion-detected:00005001:lumi-aq2:1","description":"Motion Detected","arguments":[]}]}]}
```

</details>
