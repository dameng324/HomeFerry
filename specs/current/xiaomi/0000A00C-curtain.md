# Curtain · `0000A00C`

One WindowCovering from a compatible position and movement service. The dashboard shows current position, motion and target opening, with endpoint buttons, a position slider and a model-validated Pause command.

[Xiaomi device index](device-capabilities.md) · [WindowCovering](../homekit/8C-WindowCovering.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### lumi.curtain.hmcn01

Public instance `urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1) · [Raw JSON](#raw-json-for-lumicurtainhmcn01-revision-1)

#### curtain · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `fault` | `uint8` | `r+n` | — | `0` No Faults |
| `2` | `motor-control` | `uint8` | `w` | — | `0` Pause, `1` Open, `2` Close, `3` Toggle |
| `3` | `current-position` | `uint8` | `r+n` | `percentage` | `[0, 100, 1]` |
| `6` | `status` | `uint8` | `r+n` | — | `0` Stopped, `1` Opening, `2` Closing |
| `7` | `target-position` | `uint8` | `r+w+n` | `percentage` | `[0, 100, 1]` |

#### curtain-cfg · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `manual-enabled` | `int32` | `r+w+n` | — | `0` Disable, `1` Enable |
| `2` | `polarity` | `int32` | `r+w+n` | — | `0` Positive, `1` Reverse |
| `3` | `pos-limit` | `int32` | `r+w+n` | — | `0` Unlimit, `1` Limit |
| `4` | `en-night-tip-light` | `int32` | `r+w+n` | — | `0` Disable, `1` Enable |
| `5` | `run-time` | `int32` | `r+n` | — | `[0, 255, 1]` |

#### motor-controller · SIID `5`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `adjust-value` | `int32` | `w` | — | `[-100, 100, 1]` |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| event | `1` | `cutain-manual-open` | — | — |
| event | `2` | `cutain-manual-close` | — | — |

## Xiaomi Miot Auto reference

Miot Auto can use `motor_control` for Open, Close and Stop or Pause. It falls back to target position for Open and Close and exposes model options for reversed direction, position remapping and approximate closed thresholds. HomeFerry currently requires a readable current position, a readable and writable target position, and distinct Opening, Closing and Stopped codes. Position properties use integer percentages with `[0,100,1]`. [Cover property resolution and commands](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/cover.py#L64-L235)

## Integration checks

1. Set `0`, `50` and `100` while observing actual direction, reported current position, target position and movement state.
2. Check the result after a physical remote command and when the curtain reaches an end stop.
3. If evaluating Stop or Hold, resolve the declared motor-control enum and test whether the operation interrupts movement without moving the target.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)

## Raw instance responses

### Raw JSON for lumi.curtain.hmcn01 revision 1

Instance `urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1","description":"Curtain","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:lumi-hmcn01:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:lumi-hmcn01:1","description":"Device Manufacturer","format":"string","access":["read"],"comment":"企业标志"},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:lumi-hmcn01:1","description":"Device Model","format":"string","access":["read"],"comment":"产品模型"},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:lumi-hmcn01:1","description":"Device Serial Number","format":"string","access":["read"],"comment":"设备ID"},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:lumi-hmcn01:1","description":"Current Firmware Version","format":"string","access":["read"],"comment":"固件版本号"}],"comment":"设备信息"},{"iid":2,"type":"urn:miot-spec-v2:service:curtain:00007816:lumi-hmcn01:1","description":"Curtain","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:fault:00000009:lumi-hmcn01:1","description":"Device Fault","format":"uint8","access":["read","notify"],"unit":"none","value-list":[{"value":0,"description":"No Faults","comment":"无故障"}],"comment":"故障"},{"iid":2,"type":"urn:miot-spec-v2:property:motor-control:00000038:lumi-hmcn01:1","description":"Motor Control","format":"uint8","access":["write"],"unit":"none","value-list":[{"value":0,"description":"Pause","comment":"暂停"},{"value":1,"description":"Open","comment":"打开"},{"value":2,"description":"Close","comment":"关闭"},{"value":3,"description":"Toggle","comment":"自动"}],"comment":"电机控制"},{"iid":3,"type":"urn:miot-spec-v2:property:current-position:00000039:lumi-hmcn01:1","description":"Current Position","format":"uint8","access":["read","notify"],"unit":"percentage","value-range":[0,100,1],"comment":"当前位置（窗帘备注：0全遮住，100全拉开）"},{"iid":6,"type":"urn:miot-spec-v2:property:status:00000007:lumi-hmcn01:1","description":"Status","format":"uint8","access":["read","notify"],"unit":"none","value-list":[{"value":0,"description":"Stopped","comment":"停止"},{"value":1,"description":"Opening","comment":"打开中"},{"value":2,"description":"Closing","comment":"关闭中"}],"comment":"工作状态"},{"iid":7,"type":"urn:miot-spec-v2:property:target-position:0000003A:lumi-hmcn01:1","description":"Target Position","format":"uint8","access":["read","write","notify"],"unit":"percentage","value-range":[0,100,1],"comment":"设定位置（窗帘备注：0全遮住，100全拉开）"}],"comment":"窗帘"},{"iid":6,"type":"urn:miot-spec-v2:service:identify:0000782C:lumi-hmcn01:1","description":"Identify","actions":[{"iid":1,"type":"urn:miot-spec-v2:action:identify:00002801:lumi-hmcn01:1","description":"Identify","in":[],"out":[],"comment":"设备响应"}],"comment":"设备确认"},{"iid":4,"type":"urn:lumi-spec:service:curtain-cfg:00007802:lumi-hmcn01:1","description":"curtain-cfg","properties":[{"iid":1,"type":"urn:lumi-spec:property:manual-enabled:00000001:lumi-hmcn01:1","description":"manual-enabled","format":"int32","access":["read","notify","write"],"unit":"none","value-list":[{"value":0,"description":"Disable","comment":"Disable"},{"value":1,"description":"Enable","comment":"Enable"}],"comment":"手拉使能设置"},{"iid":2,"type":"urn:lumi-spec:property:polarity:00000002:lumi-hmcn01:1","description":"polarity","format":"int32","access":["read","notify","write"],"unit":"none","value-list":[{"value":0,"description":"Positive","comment":"Positive"},{"value":1,"description":"Reverse","comment":"Reverse"}],"comment":"窗帘运动极性"},{"iid":3,"type":"urn:lumi-spec:property:pos-limit:00000003:lumi-hmcn01:1","description":"pos-limit","format":"int32","access":["read","notify","write"],"unit":"none","value-list":[{"value":0,"description":"Unlimit","comment":"Unlimit"},{"value":1,"description":"Limit","comment":"Limit"}],"comment":"行程"},{"iid":4,"type":"urn:lumi-spec:property:en-night-tip-light:00000004:lumi-hmcn01:1","description":"en-night-tip-light","format":"int32","access":["read","notify","write"],"unit":"none","value-list":[{"value":0,"description":"Disable","comment":"Disable"},{"value":1,"description":"Enable","comment":"Enable"}],"comment":"指示灯使能"},{"iid":5,"type":"urn:lumi-spec:property:run-time:00000005:lumi-hmcn01:1","description":"run-time","format":"int32","access":["read","notify"],"unit":"none","value-range":[0,255,1],"comment":"行程时间"}],"comment":"窗帘配置"},{"iid":5,"type":"urn:lumi-spec:service:motor-controller:00007803:lumi-hmcn01:1","description":"motor-controller","properties":[{"iid":1,"type":"urn:lumi-spec:property:adjust-value:00000001:lumi-hmcn01:1","description":"adjust-value","format":"int32","access":["write"],"unit":"none","value-range":[-100,100,1],"comment":"渐变调节"}],"events":[{"iid":1,"type":"urn:lumi-spec:event:cutain-manual-open:00005001:lumi-hmcn01:1","description":"cutain-manual-open","arguments":[],"comment":"窗帘手拉开"},{"iid":2,"type":"urn:lumi-spec:event:cutain-manual-close:00005002:lumi-hmcn01:1","description":"cutain-manual-close","arguments":[],"comment":"窗帘手拉关"}],"comment":"电机控制"},{"iid":7,"type":"urn:lumi-spec:service:remote-cfg:00007804:lumi-hmcn01:1","description":"remote-cfg","properties":[{"iid":1,"type":"urn:lumi-spec:property:remote-identify:00000001:lumi-hmcn01:1","description":"remote-identify","format":"string","access":["read","notify"],"unit":"none","comment":"遥控器识别"},{"iid":2,"type":"urn:lumi-spec:property:remote-list:00000002:lumi-hmcn01:1","description":"remote-list","format":"string","access":["read","notify"],"unit":"none","comment":"遥控器列表"},{"iid":3,"type":"urn:lumi-spec:property:remote-pair:00000003:lumi-hmcn01:1","description":"remote-pair","format":"int32","access":["write"],"unit":"none","value-list":[{"value":0,"description":"exit","comment":"exit"},{"value":1,"description":"enter","comment":"enter"}],"comment":"遥控器配对"},{"iid":4,"type":"urn:lumi-spec:property:remote-pair-status:00000004:lumi-hmcn01:1","description":"remote-pair-status","format":"int32","access":["read","notify"],"unit":"none","value-list":[{"value":0,"description":"配对成功","comment":"配对成功"},{"value":1,"description":"配对失败","comment":"配对失败"},{"value":2,"description":"配对中","comment":"配对中"},{"value":3,"description":"退出配对","comment":"退出配对"}],"comment":"遥控器配对状态"},{"iid":5,"type":"urn:lumi-spec:property:remote-delete:00000005:lumi-hmcn01:1","description":"remote-delete","format":"string","access":["write"],"unit":"none","comment":"删除遥控器"}],"comment":"遥控器配置"},{"iid":8,"type":"urn:lumi-spec:service:sunrise-mode:00007801:lumi-hmcn01:1","description":"sunrise-mode","actions":[{"iid":1,"type":"urn:lumi-spec:action:sunrise-mode:00002801:lumi-hmcn01:1","description":"sunrise-mode","in":[],"out":[],"comment":"日出模式"}],"comment":"日出模式"}]}
```

</details>
