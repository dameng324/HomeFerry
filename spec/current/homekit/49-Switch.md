# Switch · `49`

HAP service UUID `00000049-0000-1000-8000-0026BB765291`. Published for qualifying relay channels.

[HomeKit service index](device-capabilities.md) · [Xiaomi switches and split relays](../xiaomi/0000A003-switch.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| On | `25` | `bool` | `pr,pw,ev` | `true` or `false` |

## Mapping notes

The published Boolean On characteristic reads state and accepts direct set-state writes. Each qualifying MIoT relay maps to one service. For a selected split relay, the accessory has its own AID and routes to its physical channel. The optional HAP Name is available in the upstream service catalog. The HomeFerry accessory name comes from AccessoryInformation.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Read both channels, write each independently, and compare subsequent events. Repeating the same relay value should leave the event stream quiet.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
