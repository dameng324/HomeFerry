# Heater · `0000A01A`

Candidate dedicated heater control. Ambient temperature can publish today.

[Xiaomi device index](device-capabilities.md) · [Thermostat reference](../homekit/4A-Thermostat.md) · [HeaterCooler reference](../homekit/BC-HeaterCooler.md) · [TemperatureSensor](../homekit/8A-TemperatureSensor.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### zhimi.heater.mc2

Public instance `urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1) · [Raw JSON](#raw-json-for-zhimiheatermc2-revision-1)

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

## Raw instance responses

### Raw JSON for zhimi.heater.mc2 revision 1

Instance `urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1","description":"Heater","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:zhimi-mc2:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:zhimi-mc2:1","description":"Device Manufacturer","format":"string","access":["read"],"comment":"企业标志"},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:zhimi-mc2:1","description":"Device Model","format":"string","access":["read"],"comment":"产品模型"},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:zhimi-mc2:1","description":"Device Serial Number","format":"string","access":["read"],"comment":"设备ID"},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:zhimi-mc2:1","description":"Current Firmware Version","format":"string","access":["read"],"comment":"固件版本号"}],"comment":"设备信息"},{"iid":2,"type":"urn:miot-spec-v2:service:heater:0000782E:zhimi-mc2:1","description":"Heater","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:zhimi-mc2:1","description":"Switch Status","format":"bool","access":["read","write","notify"],"comment":"开关"},{"iid":2,"type":"urn:miot-spec-v2:property:fault:00000009:zhimi-mc2:1","description":"Device Fault","format":"uint8","access":["read","notify"],"unit":"none","value-range":[0,255,1],"comment":"故障"},{"iid":5,"type":"urn:miot-spec-v2:property:target-temperature:00000021:zhimi-mc2:1","description":"Target Temperature","format":"float","access":["read","write","notify"],"unit":"celsius","value-range":[18,28,1],"comment":"设定温度"}],"comment":"电暖器"},{"iid":3,"type":"urn:miot-spec-v2:service:countdown:0000782D:zhimi-mc2:1","description":"Countdown","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:countdown-time:00000055:zhimi-mc2:1","description":"Countdown Time","format":"uint32","access":["read","write","notify"],"unit":"hours","value-range":[0,12,1],"comment":"倒计时"}],"comment":"倒计时"},{"iid":4,"type":"urn:miot-spec-v2:service:environment:0000780A:zhimi-mc2:1","description":"Environment","properties":[{"iid":7,"type":"urn:miot-spec-v2:property:temperature:00000020:zhimi-mc2:1","description":"Temperature","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-30,100,0.1],"comment":"温度"}],"comment":"环境参数"},{"iid":5,"type":"urn:miot-spec-v2:service:physical-controls-locked:00007807:zhimi-mc2:1","description":"Physical Control Locked","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:physical-controls-locked:0000001D:zhimi-mc2:1","description":"Physical Control Locked","format":"bool","access":["read","write","notify"],"comment":"物理控制锁"}],"comment":"物理控制锁"},{"iid":6,"type":"urn:miot-spec-v2:service:alarm:00007804:zhimi-mc2:1","description":"Alarm","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:alarm:00000012:zhimi-mc2:1","description":"Alarm","format":"bool","access":["read","write","notify"],"comment":"提示音"}],"comment":"提示音"},{"iid":7,"type":"urn:miot-spec-v2:service:indicator-light:00007803:zhimi-mc2:1","description":"Indicator Light","properties":[{"iid":3,"type":"urn:miot-spec-v2:property:brightness:0000000D:zhimi-mc2:1","description":"Brightness","format":"uint8","access":["read","write","notify"],"unit":"percentage","value-range":[0,1,1],"comment":"亮度"}],"comment":"指示灯"},{"iid":8,"type":"urn:zhimi-spec:service:private-service:00007801:zhimi-mc2:1","description":"私有服务","properties":[{"iid":1,"type":"urn:zhimi-spec:property:button-pressed:00000001:zhimi-mc2:1","description":"按键点击","format":"uint8","access":["notify"],"unit":"none","value-range":[0,4,1],"comment":"按键点击"},{"iid":8,"type":"urn:zhimi-spec:property:hw-enable:00000008:zhimi-mc2:1","description":"恒温功能使能","format":"bool","access":["read","notify","write"],"unit":"none","comment":"恒温功能使能"},{"iid":9,"type":"urn:zhimi-spec:property:use-time:00000002:zhimi-mc2:1","description":"用户使用时长","format":"uint32","access":["read","notify"],"value-range":[0,2147483647,1],"comment":"用户使用时长"},{"iid":10,"type":"urn:zhimi-spec:property:country-code:00000003:zhimi-mc2:1","description":"country-code","format":"int32","access":["read","notify"],"unit":"none","value-list":[{"value":0,"description":"未知","comment":"未知"},{"value":1,"description":"US, 美国","comment":"US, 美国"},{"value":82,"description":"KR,韩国","comment":"KR,韩国"},{"value":44,"description":"EU,欧洲","comment":"EU,欧洲"},{"value":81,"description":"JP,日本","comment":"JP,日本"},{"value":7,"description":"RU，俄罗斯","comment":"RU，俄罗斯"},{"value":86,"description":"CN,中国","comment":"CN,中国"},{"value":852,"description":"中国香港","comment":"中国香港"},{"value":886,"description":"中国台湾","comment":"中国台湾"},{"value":33,"description":"FR,法国","comment":"FR,法国"}],"comment":"国家地区代码。"}],"events":[{"iid":1,"type":"urn:zhimi-spec:event:temp-exce:00005001:zhimi-mc2:1","description":"高温异常","arguments":[],"comment":"高温异常"},{"iid":2,"type":"urn:zhimi-spec:event:tsensor-exce:00005002:zhimi-mc2:1","description":"NTC 异常","arguments":[],"comment":"NTC 异常"},{"iid":3,"type":"urn:zhimi-spec:event:status-report:00005003:zhimi-mc2:1","description":"状态异常上报。 目前没必要实现","arguments":[],"comment":"状态异常上报。 目前没必要实现"},{"iid":4,"type":"urn:zhimi-spec:event:eeprom-exce:00005004:zhimi-mc2:1","description":"eeprom 异常","arguments":[],"comment":"eeprom 异常"},{"iid":5,"type":"urn:zhimi-spec:event:display-exce:00005005:zhimi-mc2:1","description":"显示通信异常","arguments":[],"comment":"显示通信异常"},{"iid":6,"type":"urn:zhimi-spec:event:childlock-trig:00005006:zhimi-mc2:1","description":"童锁状态下1s内多次连续触发次数，实现方式暂时存疑惑","arguments":[],"comment":"童锁状态下1s内多次连续触发次数，实现方式暂时存疑惑"}],"comment":"私有服务"}]}
```

</details>
