# Humidifier · `0000A00E`

Candidate device control. Qualifying humidity and temperature readings can publish today.

[Xiaomi device index](device-capabilities.md) · [HumidifierDehumidifier](../homekit/BD-HumidifierDehumidifier.md) · [HumiditySensor](../homekit/82-HumiditySensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### zhimi.humidifier.ca4

Public instance `urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1) · [Raw JSON](#raw-json-for-zhimihumidifierca4-revision-1)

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

## Raw instance responses

### Raw JSON for zhimi.humidifier.ca4 revision 1

Instance `urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1","description":"Humidifier","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:zhimi-ca4:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:zhimi-ca4:1","description":"Device Manufacturer","format":"string","access":["read"],"comment":"企业标志"},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:zhimi-ca4:1","description":"Device Model","format":"string","access":["read"],"comment":"产品模型"},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:zhimi-ca4:1","description":"Device Serial Number","format":"string","access":["read"],"comment":"设备ID"},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:zhimi-ca4:1","description":"Current Firmware Version","format":"string","access":["read"],"comment":"固件版本号"}],"comment":"设备信息"},{"iid":2,"type":"urn:miot-spec-v2:service:humidifier:00007818:zhimi-ca4:1","description":"Humidifier","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:zhimi-ca4:1","description":"Switch Status","format":"bool","access":["read","write","notify"],"unit":"none","comment":"开关"},{"iid":2,"type":"urn:miot-spec-v2:property:fault:00000009:zhimi-ca4:1","description":"Device Fault","format":"uint8","access":["read","notify"],"value-range":[0,15,1],"comment":"故障"},{"iid":5,"type":"urn:miot-spec-v2:property:fan-level:00000016:zhimi-ca4:1","description":"风机档位","format":"uint8","access":["read","write","notify"],"unit":"none","value-list":[{"value":0,"description":"Auto","comment":"自动"},{"value":1,"description":"Level1","comment":"1挡"},{"value":2,"description":"Level2","comment":"2挡"},{"value":3,"description":"Level3","comment":"3挡"}],"comment":"风机档位"},{"iid":6,"type":"urn:miot-spec-v2:property:target-humidity:00000022:zhimi-ca4:1","description":"设定湿度","format":"uint8","access":["read","write","notify"],"unit":"percentage","value-range":[30,80,1],"comment":"设定湿度"},{"iid":7,"type":"urn:miot-spec-v2:property:water-level:0000003D:zhimi-ca4:1","description":"Water Level","format":"uint8","access":["read","notify"],"value-range":[0,128,1],"comment":"水量"},{"iid":11,"type":"urn:miot-spec-v2:property:speed-level:00000023:zhimi-ca4:1","description":"设定速度","format":"int32","access":["read","write","notify"],"unit":"none","value-range":[200,2000,10],"comment":"设定速度"},{"iid":8,"type":"urn:zhimi-spec:property:dry:00000001:zhimi-ca4:1","description":"","format":"bool","access":["read","write","notify"],"comment":"风干功能开关"},{"iid":9,"type":"urn:zhimi-spec:property:use-time:00000002:zhimi-ca4:1","description":"","format":"int32","access":["read","notify"],"value-range":[0,2147483600,1],"comment":"累计开机时间"},{"iid":10,"type":"urn:zhimi-spec:property:button-pressed:00000003:zhimi-ca4:1","description":"按键信息","format":"uint8","access":["read","notify"],"value-list":[{"value":0,"description":"none","comment":"none"},{"value":1,"description":"led","comment":"led"},{"value":2,"description":"power","comment":"power"}],"comment":"按键信息"}],"events":[{"iid":1,"type":"urn:miot-spec-v2:event:low-water-level:0000500A:zhimi-ca4:1","description":"Low Water Level","arguments":[],"comment":"缺水"}],"comment":"加湿器"},{"iid":3,"type":"urn:miot-spec-v2:service:environment:0000780A:zhimi-ca4:1","description":"Environment","properties":[{"iid":7,"type":"urn:miot-spec-v2:property:temperature:00000020:zhimi-ca4:1","description":"温度","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-40,125,0.1],"comment":"温度"},{"iid":9,"type":"urn:miot-spec-v2:property:relative-humidity:0000000C:zhimi-ca4:1","description":"Relative Humidity","format":"uint8","access":["read","notify"],"unit":"percentage","value-range":[0,100,1],"comment":"湿度"},{"iid":8,"type":"urn:zhimi-spec:property:fahrenheit:00000001:zhimi-ca4:1","description":"","format":"float","access":["read","notify"],"value-range":[-40,257,0.1],"comment":"华氏温度值"}],"comment":"环境参数"},{"iid":4,"type":"urn:miot-spec-v2:service:alarm:00007804:zhimi-ca4:1","description":"Alarm","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:alarm:00000012:zhimi-ca4:1","description":"Alarm","format":"bool","access":["read","write","notify"],"comment":"提示音"}],"comment":"提示音"},{"iid":5,"type":"urn:miot-spec-v2:service:screen:00007806:zhimi-ca4:1","description":"Screen","properties":[{"iid":2,"type":"urn:miot-spec-v2:property:brightness:0000000D:zhimi-ca4:1","description":"亮度","format":"uint8","access":["read","write","notify"],"unit":"percentage","value-list":[{"value":0,"description":"Dark","comment":"关闭"},{"value":1,"description":"Glimmer","comment":"微亮"},{"value":2,"description":"Brightest","comment":"最亮"}],"comment":"亮度"}],"comment":"显示屏"},{"iid":6,"type":"urn:miot-spec-v2:service:physical-controls-locked:00007807:zhimi-ca4:1","description":"Physical Control Locked","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:physical-controls-locked:0000001D:zhimi-ca4:1","description":"Physical Control Locked","format":"bool","access":["read","write","notify"],"comment":"物理控制锁"}],"comment":"物理控制锁"},{"iid":7,"type":"urn:zhimi-spec:service:other:00007801:zhimi-ca4:1","description":"","properties":[{"iid":1,"type":"urn:zhimi-spec:property:actual-speed:00000001:zhimi-ca4:1","description":"","format":"uint32","access":["read"],"value-range":[0,2000,1],"comment":"实际转速"},{"iid":3,"type":"urn:zhimi-spec:property:power-time:00000003:zhimi-ca4:1","description":"","format":"uint32","access":["read"],"unit":"seconds","value-range":[0,4294967295,1],"comment":"上电时间"}],"events":[{"iid":1,"type":"urn:zhimi-spec:event:status-report:00005001:zhimi-ca4:1","description":"聚合上报","arguments":[3],"comment":"聚合上报"},{"iid":2,"type":"urn:zhimi-spec:event:water-box-off:00005002:zhimi-ca4:1","description":"水箱分离","arguments":[],"comment":"水箱分离"},{"iid":3,"type":"urn:zhimi-spec:event:child-lock-trigger:00005003:zhimi-ca4:1","description":"童锁上报","arguments":[],"comment":"童锁上报"}],"comment":"其它"}]}
```

</details>
