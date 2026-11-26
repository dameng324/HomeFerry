# ProtocolInformation · `A2`

HAP service UUID `000000A2-0000-1000-8000-0026BB765291`. Published on the bridge.

[HomeKit service index](device-capabilities.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Version | `37` | `string` | `pr` | max length `64` |

## Mapping notes

The bridge uses AID `1`. ProtocolInformation has IID `10` and read-only Version at IID `11`. The current version string in the catalog is `01.01.00`. [Catalog source](../../../src/hap/model.rs)

## Integration checks

1. Compare the service and version across a topology refresh and a bridge restart.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
