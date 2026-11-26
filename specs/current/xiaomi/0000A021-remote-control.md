# Remote control and wireless button · `0000A021`

Candidate event-driven button mapping.

[Xiaomi device index](device-capabilities.md) · [StatelessProgrammableSwitch](../homekit/89-StatelessProgrammableSwitch.md)

## HomeFerry capability rules

The public instance tables identify the controls and observations to verify for this device type. The [bridge mapping contract](../xiaomi-homekit.md) defines the currently published capabilities.

## Public model profiles

### lumi.sensor_switch.aq2

Public instance `urn:miot-spec-v2:device:remote-control:0000A021:lumi-aq2:1`. [MIoT instance spec](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:remote-control:0000A021:lumi-aq2:1)

#### switch-sensor · SIID `2`

| Kind | IID | Name | Input or argument PIIDs | Output PIIDs |
| --- | --- | --- | --- | --- |
| event | `1` | `click` | — | — |
| event | `2` | `double-click` | — | — |
| event | `3` | `long-press` | — | — |

## Xiaomi Miot Auto reference

The public Aqara model declares events from the `switch-sensor` service. Miot Auto exposes generic action buttons through `ButtonEntity`; those buttons initiate provider operations. A physical button produces events through the device or gateway. Record the specific delivery path and ordering for the integration. [Generic action button dispatch](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/button.py#L34-L60)

## Integration checks

1. Validate single, double and long presses against the model event IIDs, including identical presses in succession.
2. Check that a HAP subscription receives each occurrence and that a restart does not replay historical presses.

[New model verification](device-capabilities.md#new-model-verification) · [HomeKit integration checks](../homekit/device-capabilities.md#integration-validation)
