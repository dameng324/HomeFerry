# CameraRTPStreamManagement · `110`

HAP service UUID `00000110-0000-1000-8000-0026BB765291`. Candidate stream service.

[HomeKit service index](device-capabilities.md) · [Xiaomi cameras](../xiaomi/0000A01C-camera.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| SelectedRTPStreamConfiguration | `117` | `tlv8` | `pr,pw` | — |
| SetupEndpoints | `118` | `tlv8` | `pr,pw` | — |
| StreamingStatus | `120` | `tlv8` | `pr,ev` | — |
| SupportedAudioStreamConfiguration | `115` | `tlv8` | `pr` | — |
| SupportedRTPConfiguration | `116` | `tlv8` | `pr` | — |
| SupportedVideoStreamConfiguration | `114` | `tlv8` | `pr` | — |

## Mapping notes

The TLV8 capability characteristics describe video, audio and RTP support. SetupEndpoints and SelectedRTPStreamConfiguration handle stream negotiation and settings. StreamingStatus reports session availability. Compare these fields with actual stream support and resource limits.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Active | `B0` | `uint8` | `pr,pw,ev` | `0` Inactive, `1` Active |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Use an independent controller to negotiate, start and end a stream with a synthetic media endpoint. Check supported codec profiles, state changes and a second connection.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
