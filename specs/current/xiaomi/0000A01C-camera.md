# Camera · `0000A01C`

Candidate camera control and streaming integration.

[Xiaomi device index](device-capabilities.md) · [CameraRTPStreamManagement](../homekit/110-CameraRTPStreamManagement.md) · [Doorbell reference](../homekit/121-Doorbell.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### chuangmi.camera.ipc019

Public instance `urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1) · [Raw JSON](#raw-json-for-chuangmicameraipc019-revision-1)

#### camera-control · SIID `2`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `on` | `bool` | `r+w+n` | — | — |
| `2` | `image-rollover` | `uint16` | `r+w+n` | `arcdegrees` | `[0, 360, 180]` |
| `3` | `night-shot` | `uint8` | `r+w+n` | — | `0` Auto, `1` Off, `2` On |
| `4` | `time-watermark` | `bool` | `r+w+n` | — | — |
| `5` | `wdr-mode` | `bool` | `r+w+n` | — | — |
| `6` | `glimmer-full-color` | `bool` | `r+w+n` | — | — |
| `7` | `recording-mode` | `uint8` | `r+w+n` | — | `1` Not Recording, `2` All Record, `3` Motion Record |
| `8` | `motion-tracking` | `bool` | `r+n` | — | — |

#### camera-stream-for-amazon-alexa · SIID `3`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `stream-status` | `uint8` | `r` | — | `1` Available, `2` In use, `3` Unavailable |
| `2` | `video-codec-type` | `uint8` | — | — | `1` H264 |
| `3` | `video-attribute` | `uint8` | — | — | `0` Auto, `1` 1920_1080_20, `2` 640_360_20 |
| `4` | `audio-codec-type` | `uint8` | — | — | `1` G711 |
| `5` | `audio-attribute` | `uint8` | — | — | `0` 8000_1_8_CONSTANT |
| `6` | `authorization-type` | `uint8` | — | — | `0` DIGEST |
| `9` | `expiration-time` | `string` | — | — | — |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| action | `1` | `start-rtsp-stream` | `[3]` | `[7, 8, 9]` |
| action | `2` | `stop-stream` | — | — |
| action | `3` | `get-stream-configuration` | — | `[1, 3]` |

#### camera-stream-for-google-home · SIID `4`

| PIID | Property | Format | Access | Unit | Range or enum values |
| --- | --- | --- | --- | --- | --- |
| `1` | `video-codec-type` | `uint8` | — | — | `1` HLS |
| `2` | `video-attribute` | `uint8` | — | — | `0` Auto, `1` 1920_1080_20, `2` 640_360_20 |
| `3` | `audio-codec-type` | `uint8` | — | — | `1` G711 |
| `4` | `audio-attribute` | `uint8` | — | — | `0` 8000_1_8_CONSTANT |

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| action | `1` | `start-hls-stream` | `[2]` | `[5]` |
| action | `2` | `stop-stream` | — | — |

#### p2p-stream · SIID `5`

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| action | `1` | `start-p2p-stream` | — | — |
| action | `2` | `stop-stream` | — | — |

## Xiaomi Miot Auto reference

Miot Auto discovers camera control and vendor-specific Google Home and Alexa stream services. It uses model-specific stream actions to obtain a temporary stream reference. HAP streaming uses a separate negotiation contract for capabilities and sessions. [Camera service and stream selection](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/camera.py#L345-L481)

## Integration checks

1. Check power, night-shot and recording modes independently of live stream availability.
2. Observe start, end and expiry of a stream using synthetic endpoints in tests. Keep recording behavior and motion alerts separate from session negotiation.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)

## Raw instance responses

### Raw JSON for chuangmi.camera.ipc019 revision 1

Instance `urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1","description":"Camera","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:chuangmi-ipc019:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:chuangmi-ipc019:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:chuangmi-ipc019:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-no:000000FF:chuangmi-ipc019:1","description":"Serial Number","format":"string","access":["read","notify"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:chuangmi-ipc019:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:camera-control:0000782F:chuangmi-ipc019:1","description":"Camera Control","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:chuangmi-ipc019:1","description":"Switch Status","format":"bool","access":["read","write","notify"]},{"iid":2,"type":"urn:miot-spec-v2:property:image-rollover:00000058:chuangmi-ipc019:1","description":"Image Rollover","format":"uint16","access":["read","write","notify"],"unit":"arcdegrees","value-range":[0,360,180]},{"iid":3,"type":"urn:miot-spec-v2:property:night-shot:00000057:chuangmi-ipc019:1","description":"Night Shot","format":"uint8","access":["read","write","notify"],"value-list":[{"value":0,"description":"Auto"},{"value":1,"description":"Off"},{"value":2,"description":"On"}]},{"iid":4,"type":"urn:miot-spec-v2:property:time-watermark:00000087:chuangmi-ipc019:1","description":"Time Watermark","format":"bool","access":["read","write","notify"]},{"iid":5,"type":"urn:miot-spec-v2:property:wdr-mode:00000088:chuangmi-ipc019:1","description":"Wide Dynamic Range Mode","format":"bool","access":["read","write","notify"]},{"iid":6,"type":"urn:miot-spec-v2:property:glimmer-full-color:00000089:chuangmi-ipc019:1","description":"Glimmer Full Color","format":"bool","access":["read","write","notify"]},{"iid":7,"type":"urn:miot-spec-v2:property:recording-mode:0000008B:chuangmi-ipc019:1","description":"Recording Mode","format":"uint8","access":["read","write","notify"],"value-list":[{"value":1,"description":"Not Recording"},{"value":2,"description":"All Record"},{"value":3,"description":"Motion Record"}]},{"iid":8,"type":"urn:miot-spec-v2:property:motion-tracking:0000008A:chuangmi-ipc019:1","description":"Motion Tracking","format":"bool","access":["read","notify"]}]},{"iid":3,"type":"urn:miot-spec-v2:service:camera-stream-for-amazon-alexa:00007830:chuangmi-ipc019:1","description":"Camera Stream Management for Amazon Alexa","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:stream-status:00000059:chuangmi-ipc019:1","description":"Stream Status","format":"uint8","access":["read"],"value-list":[{"value":1,"description":"Available"},{"value":2,"description":"In use"},{"value":3,"description":"Unavailable"}]},{"iid":2,"type":"urn:miot-spec-v2:property:video-codec-type:0000005A:chuangmi-ipc019:1","description":"Video Codec Type","format":"uint8","access":[],"value-list":[{"value":1,"description":"H264"}]},{"iid":3,"type":"urn:miot-spec-v2:property:video-attribute:0000005B:chuangmi-ipc019:1","description":"Video Attribute","format":"uint8","access":[],"value-list":[{"value":0,"description":"Auto"},{"value":1,"description":"1920_1080_20"},{"value":2,"description":"640_360_20"}]},{"iid":4,"type":"urn:miot-spec-v2:property:audio-codec-type:0000005C:chuangmi-ipc019:1","description":"Audio Codec Type","format":"uint8","access":[],"value-list":[{"value":1,"description":"G711"}]},{"iid":5,"type":"urn:miot-spec-v2:property:audio-attribute:0000005D:chuangmi-ipc019:1","description":"Audio Attribute","format":"uint8","access":[],"value-list":[{"value":0,"description":"8000_1_8_CONSTANT"}]},{"iid":6,"type":"urn:miot-spec-v2:property:authorization-type:00000062:chuangmi-ipc019:1","description":"Authorization Type","format":"uint8","access":[],"value-list":[{"value":0,"description":"DIGEST"}]},{"iid":7,"type":"urn:miot-spec-v2:property:stream-address:0000005E:chuangmi-ipc019:1","description":"Stream URL","format":"string","access":[]},{"iid":8,"type":"urn:miot-spec-v2:property:image-snapshot:00000064:chuangmi-ipc019:1","description":"Image Snapshot URL","format":"string","access":[]},{"iid":9,"type":"urn:miot-spec-v2:property:expiration-time:00000063:chuangmi-ipc019:1","description":"Expiration Time","format":"string","access":[]}],"actions":[{"iid":1,"type":"urn:miot-spec-v2:action:start-rtsp-stream:00002820:chuangmi-ipc019:1","description":"Start Camera Stream for Alexa","in":[3],"out":[7,8,9]},{"iid":2,"type":"urn:miot-spec-v2:action:stop-stream:00002822:chuangmi-ipc019:1","description":"Stop Camera Stream","in":[],"out":[]},{"iid":3,"type":"urn:miot-spec-v2:action:get-stream-configuration:00002823:chuangmi-ipc019:1","description":"Get Stream Configuration of Camera","in":[],"out":[1,3]}]},{"iid":4,"type":"urn:miot-spec-v2:service:camera-stream-for-google-home:00007831:chuangmi-ipc019:1","description":"Camera Stream Management for Google Home","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:video-codec-type:0000005A:chuangmi-ipc019:1","description":"Video Codec Type","format":"uint8","access":[],"value-list":[{"value":1,"description":"HLS"}]},{"iid":2,"type":"urn:miot-spec-v2:property:video-attribute:0000005B:chuangmi-ipc019:1","description":"Video Attribute","format":"uint8","access":[],"value-list":[{"value":0,"description":"Auto"},{"value":1,"description":"1920_1080_20"},{"value":2,"description":"640_360_20"}]},{"iid":3,"type":"urn:miot-spec-v2:property:audio-codec-type:0000005C:chuangmi-ipc019:1","description":"Audio Codec Type","format":"uint8","access":[],"value-list":[{"value":1,"description":"G711"}]},{"iid":4,"type":"urn:miot-spec-v2:property:audio-attribute:0000005D:chuangmi-ipc019:1","description":"Audio Attribute","format":"uint8","access":[],"value-list":[{"value":0,"description":"8000_1_8_CONSTANT"}]},{"iid":5,"type":"urn:miot-spec-v2:property:stream-address:0000005E:chuangmi-ipc019:1","description":"Stream URL","format":"string","access":[]}],"actions":[{"iid":1,"type":"urn:miot-spec-v2:action:start-hls-stream:00002821:chuangmi-ipc019:1","description":"Start Camera Stream for Google","in":[2],"out":[5]},{"iid":2,"type":"urn:miot-spec-v2:action:stop-stream:00002822:chuangmi-ipc019:1","description":"Stop Camera Stream","in":[],"out":[]}]},{"iid":5,"type":"urn:miot-spec-v2:service:p2p-stream:00007881:chuangmi-ipc019:1","description":"P2P Stream","actions":[{"iid":1,"type":"urn:miot-spec-v2:action:start-p2p-stream:00002839:chuangmi-ipc019:1","description":"Start P2P Stream","in":[],"out":[]},{"iid":2,"type":"urn:miot-spec-v2:action:stop-stream:00002822:chuangmi-ipc019:1","description":"Stop Camera Stream","in":[],"out":[]}]},{"iid":7,"type":"urn:miot-spec-v2:service:memory-card-management:0000784E:chuangmi-ipc019:1","description":"Memory Card Management","actions":[{"iid":1,"type":"urn:miot-spec-v2:action:format:00002831:chuangmi-ipc019:1","description":"Format","in":[],"out":[]},{"iid":2,"type":"urn:miot-spec-v2:action:pop-up:00002832:chuangmi-ipc019:1","description":"Pop Up","in":[],"out":[]}]}]}
```

</details>
