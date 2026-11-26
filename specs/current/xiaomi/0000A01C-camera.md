# Camera · `0000A01C`

Candidate camera control and streaming integration.

[Xiaomi device index](device-capabilities.md) · [CameraRTPStreamManagement](../homekit/110-CameraRTPStreamManagement.md) · [Doorbell reference](../homekit/121-Doorbell.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### chuangmi.camera.ipc019

Public instance `urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:camera:0000A01C:chuangmi-ipc019:1)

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
