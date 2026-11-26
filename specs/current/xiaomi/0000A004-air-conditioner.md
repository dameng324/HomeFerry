# Air conditioner · `0000A004`

Native Thermostat with model-specific modes, one setpoint and ambient readings.

[Xiaomi device index](device-capabilities.md) · [Thermostat](../homekit/4A-Thermostat.md) · [TemperatureSensor](../homekit/8A-TemperatureSensor.md) · [HumiditySensor](../homekit/82-HumiditySensor.md) · [HeaterCooler reference](../homekit/BC-HeaterCooler.md)

## HomeKit capability rules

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

## Dashboard controls

The Web panel displays native MIoT mode choices, including Dry and Fan as separate modes. It uses the model's setpoint range and rejects off-step writes. An unavailable setpoint or ambient observation is shown as unknown. Both revisions expose fan speed and vertical swing. MA5 also exposes horizontal swing while MT7 exposes ambient humidity.

| Public model at revision `1` | Fan speed | Vertical swing | Horizontal swing |
| --- | --- | --- | --- |
| `xiaomi.aircondition.mt7` | `(3,2)` | `(3,4)` | — |
| `xiaomi.aircondition.ma5` | `(3,1)` | `(3,2)` | `(3,3)` |

See the [dashboard control contract](../dashboard.md#device-controls).

## Public model profiles

### xiaomi.aircondition.ma5

Public instance `urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1) · [Raw JSON](#raw-json-for-xiaomiairconditionma5-revision-1)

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

Public instance `urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1) · [Raw JSON](#raw-json-for-xiaomiairconditionmt7-revision-1)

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

## Raw instance responses

### Raw JSON for xiaomi.aircondition.ma5 revision 1

Instance `urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-ma5:1","description":"Air Conditioner","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:xiaomi-ma5:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:xiaomi-ma5:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:xiaomi-ma5:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:xiaomi-ma5:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:xiaomi-ma5:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:air-conditioner:0000780F:xiaomi-ma5:1","description":"Air Conditioner","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:xiaomi-ma5:1","description":"Switch Status","format":"bool","access":["read","write","notify"]},{"iid":2,"type":"urn:miot-spec-v2:property:mode:00000008:xiaomi-ma5:1","description":"Mode","format":"uint8","access":["read","write","notify"],"value-list":[{"value":1,"description":"Cool"},{"value":2,"description":"Dry"},{"value":3,"description":"Heat"},{"value":4,"description":"Fan"}]},{"iid":3,"type":"urn:miot-spec-v2:property:target-temperature:00000021:xiaomi-ma5:1","description":"Target Temperature","format":"float","access":["read","write","notify"],"unit":"celsius","value-range":[16,31,0.5]},{"iid":4,"type":"urn:miot-spec-v2:property:eco:00000024:xiaomi-ma5:1","description":"ECO","format":"bool","access":["read","write","notify"]},{"iid":5,"type":"urn:miot-spec-v2:property:heater:00000026:xiaomi-ma5:1","description":"Heater","format":"bool","access":["read","write","notify"]},{"iid":6,"type":"urn:miot-spec-v2:property:sleep-mode:00000028:xiaomi-ma5:1","description":"Sleep Mode","format":"bool","access":["read","write","notify"]},{"iid":7,"type":"urn:miot-spec-v2:property:dryer:00000027:xiaomi-ma5:1","description":"Dryer","format":"bool","access":["read","write","notify"]}]},{"iid":3,"type":"urn:miot-spec-v2:service:fan-control:00007809:xiaomi-ma5:1","description":"Fan Control","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:fan-level:00000016:xiaomi-ma5:1","description":"Fan Level","format":"uint8","access":["read","write","notify"],"value-list":[{"value":0,"description":"Auto"},{"value":1,"description":"Level1"},{"value":2,"description":"Level2"},{"value":3,"description":"Level3"},{"value":4,"description":"Level4"},{"value":5,"description":"Level5"},{"value":6,"description":"Level6"},{"value":7,"description":"Level7"}]},{"iid":2,"type":"urn:miot-spec-v2:property:vertical-swing:00000018:xiaomi-ma5:1","description":"Vertical Swing","format":"bool","access":["read","write","notify"]},{"iid":3,"type":"urn:miot-spec-v2:property:horizontal-swing:00000017:xiaomi-ma5:1","description":"Horizontal Swing","format":"bool","access":["read","write","notify"]}]},{"iid":4,"type":"urn:miot-spec-v2:service:environment:0000780A:xiaomi-ma5:1","description":"Environment","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:temperature:00000020:xiaomi-ma5:1","description":"Temperature","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-20,80,0.1]}]},{"iid":5,"type":"urn:miot-spec-v2:service:alarm:00007804:xiaomi-ma5:1","description":"Alarm","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:alarm:00000012:xiaomi-ma5:1","description":"Alarm","format":"bool","access":["read","write","notify"]}]},{"iid":6,"type":"urn:miot-spec-v2:service:indicator-light:00007803:xiaomi-ma5:1","description":"Indicator Light","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:xiaomi-ma5:1","description":"Switch Status","format":"bool","access":["read","write","notify"]}]}]}
```

</details>

### Raw JSON for xiaomi.aircondition.mt7 revision 1

Instance `urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:air-conditioner:0000A004:xiaomi-mt7:1","description":"Air Conditioner","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:xiaomi-mt7:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:xiaomi-mt7:1","description":"Device Manufacturer","format":"string","access":["read"],"comment":"企业标志"},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:xiaomi-mt7:1","description":"Device Model","format":"string","access":["read"],"comment":"产品模型"},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:xiaomi-mt7:1","description":"Device Serial Number","format":"string","access":["read"],"comment":"设备ID"},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:xiaomi-mt7:1","description":"Current Firmware Version","format":"string","access":["read"],"comment":"固件版本号"},{"iid":5,"type":"urn:miot-spec-v2:property:serial-no:000000FF:xiaomi-mt7:1","description":"Serial Number","format":"string","access":["read","notify"],"comment":"SN码"}],"comment":"设备信息"},{"iid":2,"type":"urn:miot-spec-v2:service:air-conditioner:0000780F:xiaomi-mt7:1","description":"Air Conditioner","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:xiaomi-mt7:1","description":"Switch Status","format":"bool","access":["read","write","notify"],"comment":"开关"},{"iid":2,"type":"urn:miot-spec-v2:property:mode:00000008:xiaomi-mt7:1","description":"Mode","format":"uint8","access":["read","write","notify"],"unit":"none","value-list":[{"value":2,"description":"Cool","comment":"制冷"},{"value":3,"description":"Dry","comment":"除湿"},{"value":4,"description":"Fan","comment":"风扇"},{"value":5,"description":"Heat","comment":"制热"}],"comment":"模式"},{"iid":3,"type":"urn:miot-spec-v2:property:fault:00000009:xiaomi-mt7:1","description":"Device Fault","format":"string","access":["read","notify"],"unit":"none","comment":"故障"},{"iid":4,"type":"urn:miot-spec-v2:property:target-temperature:00000021:xiaomi-mt7:1","description":"Target Temperature","format":"float","access":["read","write","notify"],"unit":"celsius","value-range":[16,31,0.5],"comment":"设定温度"},{"iid":7,"type":"urn:miot-spec-v2:property:eco:00000024:xiaomi-mt7:1","description":"ECO","format":"bool","access":["read","write","notify"],"comment":"ECO节能模式"},{"iid":9,"type":"urn:miot-spec-v2:property:heater:00000026:xiaomi-mt7:1","description":"Heater","format":"bool","access":["read","write","notify"],"comment":"辅热功能"},{"iid":10,"type":"urn:miot-spec-v2:property:dryer:00000027:xiaomi-mt7:1","description":"Dryer","format":"bool","access":["read","write","notify"],"comment":"干燥功能"},{"iid":11,"type":"urn:miot-spec-v2:property:sleep-mode:00000028:xiaomi-mt7:1","description":"Sleep Mode","format":"bool","access":["read","write","notify"],"comment":"睡眠模式"},{"iid":14,"type":"urn:miot-spec-v2:property:target-humidity:00000022:xiaomi-mt7:1","description":"Target Humidity","format":"uint8","access":["read","write","notify"],"unit":"percentage","value-range":[0,100,1],"comment":"设定湿度"},{"iid":15,"type":"urn:miot-spec-v2:property:un-straight-blowing:00000100:xiaomi-mt7:1","description":"Unstraight Blowing","format":"bool","access":["read","write","notify"],"comment":"防直吹"}],"comment":"空调"},{"iid":3,"type":"urn:miot-spec-v2:service:fan-control:00007809:xiaomi-mt7:1","description":"Fan Control","properties":[{"iid":2,"type":"urn:miot-spec-v2:property:fan-level:00000016:xiaomi-mt7:1","description":"Fan Level","format":"uint8","access":["read","write","notify"],"unit":"none","value-list":[{"value":0,"description":"Auto","comment":"自动"},{"value":1,"description":"Level1","comment":"一档"},{"value":2,"description":"Level2","comment":"二档"},{"value":3,"description":"Level3","comment":"三档"},{"value":4,"description":"Level4","comment":"四档"},{"value":5,"description":"Level5","comment":"五档"},{"value":6,"description":"Level6","comment":"六档"},{"value":7,"description":"Level7","comment":"七档"}],"comment":"风机档位"},{"iid":4,"type":"urn:miot-spec-v2:property:vertical-swing:00000018:xiaomi-mt7:1","description":"Vertical Swing","format":"bool","access":["read","write","notify"],"comment":"上下摆风"}],"comment":"风机控制"},{"iid":4,"type":"urn:miot-spec-v2:service:environment:0000780A:xiaomi-mt7:1","description":"Environment","properties":[{"iid":7,"type":"urn:miot-spec-v2:property:temperature:00000020:xiaomi-mt7:1","description":"Temperature","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-30,100,0.1],"comment":"温度"},{"iid":9,"type":"urn:miot-spec-v2:property:relative-humidity:0000000C:xiaomi-mt7:1","description":"Relative Humidity","format":"uint8","access":["read","notify"],"unit":"percentage","value-range":[0,100,1],"comment":"相对湿度"}],"comment":"环境参数"},{"iid":5,"type":"urn:miot-spec-v2:service:alarm:00007804:xiaomi-mt7:1","description":"Alarm","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:alarm:00000012:xiaomi-mt7:1","description":"Alarm","format":"bool","access":["read","write","notify"],"comment":"提示音"}],"comment":"提示音"},{"iid":6,"type":"urn:miot-spec-v2:service:indicator-light:00007803:xiaomi-mt7:1","description":"Indicator Light","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:xiaomi-mt7:1","description":"Switch Status","format":"bool","access":["read","write","notify"],"comment":"开关"}],"comment":"指示灯"},{"iid":8,"type":"urn:xiaomi-spec:service:electricity:00007802:xiaomi-mt7:1","description":"电量管理","properties":[{"iid":1,"type":"urn:xiaomi-spec:property:electricity:00000001:xiaomi-mt7:1","description":"耗电量","format":"float","access":["read","notify"],"unit":"none","value-range":[0,999999.999999,0.000001],"comment":"耗电量"},{"iid":3,"type":"urn:xiaomi-spec:property:elec-count:00000003:xiaomi-mt7:1","description":"耗电量本次计数","format":"uint16","access":["read","notify"],"value-range":[0,65535,1],"comment":"耗电量本次计数"}],"comment":"电量管理"},{"iid":9,"type":"urn:xiaomi-spec:service:maintenance:00007803:xiaomi-mt7:1","description":"维护管理","properties":[{"iid":1,"type":"urn:xiaomi-spec:property:clean:00000001:xiaomi-mt7:1","description":"自清洁开关","format":"string","access":["read","notify","write"],"comment":"自清洁开关"},{"iid":2,"type":"urn:xiaomi-spec:property:examine:00000002:xiaomi-mt7:1","description":"机组体检开关","format":"string","access":["read","notify","write"],"comment":"机组体检开关"},{"iid":3,"type":"urn:xiaomi-spec:property:error:00000003:xiaomi-mt7:1","description":"故障","format":"string","access":["notify"],"comment":"故障"},{"iid":5,"type":"urn:xiaomi-spec:property:running-duration:00000005:xiaomi-mt7:1","description":"累计运行时长","format":"float","access":["read","notify"],"value-range":[0,876000,0.1],"comment":"累计运行时长"}],"events":[{"iid":1,"type":"urn:xiaomi-spec:event:filtertest:00005001:xiaomi-mt7:1","description":"通知滤网脏堵/解除","arguments":[],"comment":"通知滤网脏堵/解除"},{"iid":2,"type":"urn:xiaomi-spec:event:error:00005002:xiaomi-mt7:1","description":"故障事件上报","arguments":[3],"comment":"故障事件上报"},{"iid":3,"type":"urn:xiaomi-spec:event:examine-result:00005003:xiaomi-mt7:1","description":"通知体检进程＆结果","arguments":[2],"comment":"通知体检进程＆结果"},{"iid":4,"type":"urn:xiaomi-spec:event:clean-result:00005004:xiaomi-mt7:1","description":"通知自清洁进程\u0026结果","arguments":[1],"comment":"通知自清洁进程\u0026结果"},{"iid":5,"type":"urn:xiaomi-spec:event:button-pressed:00005005:xiaomi-mt7:1","description":"机内按键1按下(开关开, 自动模式开机)","arguments":[],"comment":"机内按键1按下(开关开, 自动模式开机)"},{"iid":6,"type":"urn:xiaomi-spec:event:button-released:00005006:xiaomi-mt7:1","description":"机内按键1释放(开关关, 关机)","arguments":[],"comment":"机内按键1释放(开关关, 关机)"},{"iid":8,"type":"urn:xiaomi-spec:event:running-duration:00005008:xiaomi-mt7:1","description":"累计运行时长","arguments":[5],"comment":"累计运行时长"}],"comment":"维护管理"},{"iid":10,"type":"urn:xiaomi-spec:service:enhance:00007804:xiaomi-mt7:1","description":"增强","properties":[{"iid":1,"type":"urn:xiaomi-spec:property:fan-percent:00000001:xiaomi-mt7:1","description":"风速百分比","format":"uint8","access":["read","notify","write"],"value-range":[1,101,1],"comment":"风速百分比"},{"iid":3,"type":"urn:xiaomi-spec:property:timer:00000003:xiaomi-mt7:1","description":"timer","format":"string","access":["read","notify","write"],"unit":"none","comment":"定时"},{"iid":6,"type":"urn:xiaomi-spec:property:humidity-range:00000005:xiaomi-mt7:1","description":"humidity-range","format":"string","access":["read","notify"],"unit":"none","comment":"根据温度等返回可调节的湿度范围。例如：40-50%"}],"comment":"增强"},{"iid":11,"type":"urn:xiaomi-spec:service:iot-linkage:00007801:xiaomi-mt7:1","description":"iot-linkage","properties":[{"iid":1,"type":"urn:xiaomi-spec:property:iot-temp:00000001:xiaomi-mt7:1","description":"iot-temp","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-50,100,0.1],"comment":"温湿度计温度"},{"iid":5,"type":"urn:xiaomi-spec:property:temp-ctrl:00000005:xiaomi-mt7:1","description":"temp-ctrl","format":"bool","access":["read","notify","write"],"unit":"none","comment":"AI控温开关"},{"iid":6,"type":"urn:xiaomi-spec:property:smart-sleep-ctrl:00000006:xiaomi-mt7:1","description":"smart-sleep-ctrl","format":"bool","access":["read","notify","write"],"unit":"none","comment":"AI睡眠开关"}],"comment":"iot--设备联动"},{"iid":12,"type":"urn:xiaomi-spec:service:machine-state:00007805:xiaomi-mt7:1","description":"machine-state","properties":[{"iid":1,"type":"urn:xiaomi-spec:property:indoor-pipe-temp:00000001:xiaomi-mt7:1","description":"indoor-pipe-temp","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-100,100,0.1],"comment":"室内管温"},{"iid":3,"type":"urn:xiaomi-spec:property:indoor-fan-speed:00000003:xiaomi-mt7:1","description":"indoor-fan-speed","format":"uint16","access":["read","notify"],"unit":"none","value-range":[0,2000,1],"comment":"室内风机转速"},{"iid":4,"type":"urn:xiaomi-spec:property:real-heater-switch:00000002:xiaomi-mt7:1","description":"real-heater-switch","format":"bool","access":["read","notify"],"unit":"none","comment":"电加热实际开关"},{"iid":5,"type":"urn:xiaomi-spec:property:realindoor-fan-lever:00000004:xiaomi-mt7:1","description":"realindoor-fan-lever","format":"uint8","access":["read","notify"],"unit":"none","value-list":[{"value":0,"description":"Level 0","comment":"Level 0"},{"value":1,"description":"Level 1","comment":"Level 1"},{"value":2,"description":"Level 2","comment":"Level 2"},{"value":3,"description":"Level 3","comment":"Level 3"},{"value":4,"description":"Level 4","comment":"Level 4"},{"value":5,"description":"Level 5","comment":"Level 5"},{"value":6,"description":"Level 6","comment":"Level 6"},{"value":7,"description":"Level 7","comment":"Level 7"},{"value":8,"description":"Level 8","comment":"Level 8"},{"value":9,"description":"Level 9","comment":"Level 9"}],"comment":"室内风机实际风挡"},{"iid":7,"type":"urn:xiaomi-spec:property:outdoor-temp:00000006:xiaomi-mt7:1","description":"outdoor-temp","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-100,100,0.1],"comment":"室外环境温度"},{"iid":8,"type":"urn:xiaomi-spec:property:outdoor-pipe-temp:00000005:xiaomi-mt7:1","description":"outdoor-pipe-temp","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-100,100,0.1],"comment":"室外管温"},{"iid":9,"type":"urn:xiaomi-spec:property:outdoor-exhaust-temp:00000007:xiaomi-mt7:1","description":"outdoor-exhaust-temp","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-100,200,0.1],"comment":"室外排气温度"},{"iid":10,"type":"urn:xiaomi-spec:property:outdoor-fan-lever:00000008:xiaomi-mt7:1","description":"outdoor-fan-lever","format":"uint8","access":["read","notify"],"unit":"none","value-list":[{"value":0,"description":"Level 0","comment":"Level 0"},{"value":1,"description":"Level 1","comment":"Level 1"},{"value":2,"description":"Level 2","comment":"Level 2"},{"value":3,"description":"Level 3","comment":"Level 3"},{"value":4,"description":"Level 4","comment":"Level 4"},{"value":5,"description":"Level 5","comment":"Level 5"},{"value":6,"description":"Level 6","comment":"Level 6"},{"value":7,"description":"Level 7","comment":"Level 7"},{"value":8,"description":"Level 8","comment":"Level 8"},{"value":9,"description":"Level 9","comment":"Level 9"}],"comment":"室外风机单位"},{"iid":11,"type":"urn:xiaomi-spec:property:compressor-frequency:00000009:xiaomi-mt7:1","description":"compressor-frequency","format":"float","access":["read","notify"],"unit":"none","value-range":[0,200,0.1],"comment":"压缩机运行频率"},{"iid":12,"type":"urn:xiaomi-spec:property:fourway-valve-switch:0000000a:xiaomi-mt7:1","description":"fourway-valve-switch","format":"bool","access":["read","notify"],"unit":"none","comment":"四通阀开关"},{"iid":13,"type":"urn:xiaomi-spec:property:outdoor--current:0000000b:xiaomi-mt7:1","description":"outdoor--current","format":"float","access":["read","notify"],"unit":"none","value-range":[0,100,0.1],"comment":"外机电流"},{"iid":14,"type":"urn:xiaomi-spec:property:outdoor-m-voltage:0000000c:xiaomi-mt7:1","description":"outdoor-m-voltage","format":"float","access":["read","notify"],"unit":"none","value-range":[0,500,0.1],"comment":"外机电压"},{"iid":15,"type":"urn:xiaomi-spec:property:expansion-valve:0000000d:xiaomi-mt7:1","description":"expansion-valve","format":"uint16","access":["read","notify"],"unit":"none","value-range":[0,1000,1],"comment":"膨胀阀开度"},{"iid":16,"type":"urn:xiaomi-spec:property:longitude-latitude:0000000e:xiaomi-mt7:1","description":"longitude-latitude","format":"string","access":["read","notify","write"],"unit":"none","comment":"经纬度"}],"comment":"机器状态"}]}
```

</details>
