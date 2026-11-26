# Temperature and humidity sensor · `0000A00A`

Qualifying temperature and humidity observations publish from separate or environment services. The combined service type is a mapping candidate.

[Xiaomi device index](device-capabilities.md) · [TemperatureSensor](../homekit/8A-TemperatureSensor.md) · [HumiditySensor](../homekit/82-HumiditySensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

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
