# AccessoryInformation · `3E`

HAP service UUID `0000003E-0000-1000-8000-0026BB765291`. Published on every accessory.

[HomeKit service index](device-capabilities.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Identify | `14` | `bool` | `pw` | `true` or `false` |
| Manufacturer | `20` | `string` | `pr` | max length `64` |
| Model | `21` | `string` | `pr` | max length `64` |
| Name | `23` | `string` | `pr` | max length `64` |
| SerialNumber | `30` | `string` | `pr` | max length `64` |
| FirmwareRevision | `52` | `string` | `pr` | — |

## Mapping notes

The service uses IID `1`. Identify is Boolean and write-only at IID `2`. Manufacturer, Model, Name, SerialNumber and FirmwareRevision use IIDs `3,4,5,6,9`. HomeFerry supplies its own manufacturer, model and version values. The bridged serial derives from bridge identity and AID. [Catalog source](../../../src/hap/model.rs)

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| AccessoryFlags | `A6` | `uint32` | `pr,ev` | — |
| ApplicationMatchingIdentifier | `A4` | `tlv8` | `pr` | — |
| ConfiguredName | `E3` | `string` | `pr,ev` | — |
| MatterFirmwareRevisionNumber | `26D` | `uint32` | `pr,ev` | — |
| HardwareFinish | `26C` | `tlv8` | `pr` | — |
| HardwareRevision | `53` | `string` | `pr` | — |
| ProductData | `220` | `data` | `pr` | — |
| SoftwareRevision | `54` | `string` | `pr` | — |

## Integration checks

1. Verify readable metadata and Identify permissions. Rename an accessory and confirm stable AID and serial.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
