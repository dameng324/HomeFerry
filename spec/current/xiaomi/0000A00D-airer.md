# Clothes airer · `0000A00D`

[Xiaomi device index](device-capabilities.md) · [WindowCovering](../homekit/8C-WindowCovering.md) · [Lightbulb](../homekit/43-Lightbulb.md)

## M1 Super revision 1

| Control | MIoT address | Values and access |
| --- | --- | --- |
| Motor | `(2,1)` | Write-only `uint8`. `0` Pause, `1` Up, `2` Down. |
| Light | `(3,1)` | Readable and writable Boolean. |

The dashboard supplies upward, downward and pause commands and a light toggle. HomeKit publishes separate WindowCovering and Lightbulb accessories. The lift keeps the original accessory identity. The light has its own identity and default name ending in `灯`. WindowCovering accepts `100` for up and `0` for down. Its Hold Position characteristic sends pause. Position values report the most recently acknowledged endpoint command from either controller. The bridge uses `50` at startup and after pause to represent an unknown position. `PositionState` uses stopped as an untracked-motion placeholder. Motion and position require physical verification.

## Raw instance response

Instance `urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1","description":"Airer","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:mrbond-m1super:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:mrbond-m1super:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:mrbond-m1super:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:mrbond-m1super:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:mrbond-m1super:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:airer:00007817:mrbond-m1super:1","description":"Airer","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:motor-control:00000038:mrbond-m1super:1","description":"Motor Control","format":"uint8","access":["write"],"value-list":[{"value":0,"description":"Pause"},{"value":1,"description":"Up"},{"value":2,"description":"Down"}]},{"iid":2,"type":"urn:miot-spec-v2:property:dryer:00000027:mrbond-m1super:1","description":"Dryer","format":"bool","access":["write"]},{"iid":3,"type":"urn:miot-spec-v2:property:uv:00000029:mrbond-m1super:1","description":"UV","format":"bool","access":["read","write","notify"]}]},{"iid":3,"type":"urn:miot-spec-v2:service:light:00007802:mrbond-m1super:1","description":"Light","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:mrbond-m1super:1","description":"Switch Status","format":"bool","access":["read","write","notify"]}]}]}
```

</details>
