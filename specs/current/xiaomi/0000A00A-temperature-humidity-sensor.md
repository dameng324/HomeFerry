# Temperature and humidity sensor · `0000A00A`

Qualifying temperature and humidity observations publish from separate or environment services and from the combined services on MiaoMiaoCe T1 and T9.

[Xiaomi device index](device-capabilities.md) · [TemperatureSensor](../homekit/8A-TemperatureSensor.md) · [HumiditySensor](../homekit/82-HumiditySensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### miaomiaoce.sensor_ht.t1 and miaomiaoce.sensor_ht.t9

Public instances `urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1` and `urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1`. [T1 raw JSON](#raw-json-for-miaomiaocesensor_htt1-revision-1) · [T9 raw JSON](#raw-json-for-miaomiaocesensor_htt9-revision-1)

| Model | SIID | PIID | Property | Format | Access | Unit |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | `2` | `1` | `temperature` | `float` | `r+n` | Celsius |
| T1 | `2` | `2` | `relative-humidity` | `float` | `r+n` | Percent |
| T9 | `3` | `1001` | `temperature` | `float` | `r+n` | Celsius |
| T9 | `3` | `1002` | `relative-humidity` | `uint8` | `r+n` | Percent |

### lumi.weather.v1

Public instance `urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:lumi-weather-v1:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:lumi-weather-v1:1) · [Raw JSON](#raw-json-for-lumiweatherv1-revision-1)

#### temperature-humidity-sensor · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `temperature` | `float` | `r+n` | `celsius` | `[-40, 100, 0.1]` |
| `2` | `relative-humidity` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |
| `3` | `atmospheric-pressure` | `float` | `r+n` | `pascal` | `[30000, 110000, 1]` |

## Xiaomi Miot Auto reference

Miot Auto registers sensor converters for `environment` and `temperature_humidity_sensor` and recognizes pressure, humidity and temperature as separate sensor properties. HomeFerry currently accepts numeric Celsius `temperature` from `environment` or `temperature-sensor`, and numeric `relative-humidity` in `percentage` from `environment` or `humidity-sensor`. HomeKit clamps temperature observations to `0..100 °C` and accepts humidity in `0..100%`. The readings can belong to any supported or unsupported device type. [Environment and combined sensor converters](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/core/device_customizes.py#L3900-L3915) · [Sensor entity](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/sensor.py#L175-L255)

## Integration checks

1. Keep the full URN and service type in the fixture. Verify both values in one combined service before adding that service to the resolver.
2. Exercise negative temperatures, a fractional observation, humidity endpoints and an unavailable property. Confirm the other observation remains readable.
3. Treat pressure in pascals as a separate sensor capability.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)

## Raw instance responses

### Raw JSON for lumi.weather.v1 revision 1

Instance `urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:lumi-weather-v1:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:lumi-weather-v1:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:lumi-weather-v1:1","description":"Temperature Humidity Sensor","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:lumi-weather-v1:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:lumi-weather-v1:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:lumi-weather-v1:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:lumi-weather-v1:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:name:00000004:lumi-weather-v1:1","description":"Device Name","format":"string","access":["read"]},{"iid":5,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:lumi-weather-v1:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:temperature-humidity-sensor:00007814:lumi-weather-v1:1","description":"Temperature Humidity Sensor","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:temperature:00000020:lumi-weather-v1:1","description":"Temperature","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-40,100,0.1]},{"iid":2,"type":"urn:miot-spec-v2:property:relative-humidity:0000000C:lumi-weather-v1:1","description":"Relative Humidity","format":"uint8","access":["read","notify"],"unit":"percentage","value-range":[0,100,1]},{"iid":3,"type":"urn:miot-spec-v2:property:atmospheric-pressure:00000036:lumi-weather-v1:1","description":"Atmospheric Pressure","format":"float","access":["read","notify"],"unit":"pascal","value-range":[30000,110000,1]}]}]}
```

</details>

### Raw JSON for miaomiaoce.sensor_ht.t1 revision 1

- Instance URN `urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1`
- Source [https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1)
- Retrieved 2026-11-26 UTC

```json
{"type":"urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1","description":"Temperature Humidity Sensor","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:miaomiaoce-t1:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:miaomiaoce-t1:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:miaomiaoce-t1:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:miaomiaoce-t1:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:miaomiaoce-t1:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:temperature-humidity-sensor:00007814:miaomiaoce-t1:1","description":"Temperature Humidity Sensor","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:temperature:00000020:miaomiaoce-t1:1","description":"Temperature","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-30,100,0.1]},{"iid":2,"type":"urn:miot-spec-v2:property:relative-humidity:0000000C:miaomiaoce-t1:1","description":"Relative Humidity","format":"float","access":["read","notify"],"unit":"percentage","value-range":[0,100,0.1]}]},{"iid":3,"type":"urn:miot-spec-v2:service:battery:00007805:miaomiaoce-t1:1","description":"Battery","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:battery-level:00000014:miaomiaoce-t1:1","description":"Battery Level","format":"uint8","access":["read","notify"],"unit":"percentage","value-range":[0,100,1]}]}]}
```

### Raw JSON for miaomiaoce.sensor_ht.t9 revision 1

- Instance URN `urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1`
- Source [https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1)
- Retrieved 2026-11-26 UTC

```json
{"type":"urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1","description":"Temperature Humidity Sensor","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:miaomiaoce-t9:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:miaomiaoce-t9:1","description":"Device Manufacturer","format":"string","access":["read"],"comment":"企业标志"},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:miaomiaoce-t9:1","description":"Device Model","format":"string","access":["read"],"comment":"产品模型"},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:miaomiaoce-t9:1","description":"Device ID","format":"string","access":["read"],"comment":"设备ID"},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:miaomiaoce-t9:1","description":"Current Firmware Version","format":"string","access":["read"],"comment":"固件版本号"},{"iid":5,"type":"urn:miot-spec-v2:property:serial-no:000000FF:miaomiaoce-t9:1","description":"Serial Number","format":"string","access":["read","notify"],"comment":"SN码"}],"comment":"设备信息"},{"iid":2,"type":"urn:miot-spec-v2:service:battery:00007805:miaomiaoce-t9:1","description":"Battery","properties":[{"iid":1003,"type":"urn:miot-spec-v2:property:battery-level:00000014:miaomiaoce-t9:1","description":"Battery Level","format":"uint8","access":["notify","read"],"unit":"percentage","value-range":[0,100,1],"source":4,"comment":"电池电量"}],"events":[{"iid":1001,"type":"urn:miot-spec-v2:event:low-battery:00005003:miaomiaoce-t9:1","description":"Low Battery","arguments":[],"comment":"电量低"}],"comment":"电池"},{"iid":3,"type":"urn:miot-spec-v2:service:temperature-humidity-sensor:00007814:miaomiaoce-t9:1","description":"Temperature Humidity Sensor","properties":[{"iid":1001,"type":"urn:miot-spec-v2:property:temperature:00000020:miaomiaoce-t9:1","description":"Temperature","format":"float","access":["notify","read"],"unit":"celsius","value-range":[-30,100,0.1],"source":4,"comment":"温度"},{"iid":1002,"type":"urn:miot-spec-v2:property:relative-humidity:0000000C:miaomiaoce-t9:1","description":"Relative Humidity","format":"uint8","access":["notify","read"],"unit":"percentage","value-range":[0,100,1],"source":4,"comment":"湿度"}],"comment":"温湿度传感器"}]}
```
