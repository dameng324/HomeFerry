# Lightbulb · `43`

HAP service UUID `00000043-0000-1000-8000-0026BB765291`. Published with optional Brightness and ColorTemperature.

[HomeKit service index](device-capabilities.md) · [Xiaomi lights](../xiaomi/0000A001-light.md)

## Published characteristics

| Characteristic | Code | Wire format | Permissions | Metadata and mapping |
| --- | --- | --- | --- | --- |
| On | `25` | `bool` | `pr,pw,ev` | Power on/off. |
| Brightness | `08` | `int` | `pr,pw,ev` | `percentage`, `minValue=0`, `maxValue` from the MIoT brightness spec, `minStep=1`. HomeFerry quantizes the write to the provider's step. |
| ColorTemperature | `CE` | `uint32` | `pr,pw,ev` | Integer mireds, step `1`. The first and last usable native Kelvin steps within `2500..20000 K` determine the published bounds in mireds. Observations outside those bounds map to the nearest endpoint. Metadata omits the `unit` field. |

The public `yeelink.light.ceiling1` example uses MIoT service `2`. Read `(2,1)`, `(2,2)` and `(2,4)` on Xiaomi. Check HAP Lightbulb service IID `132`, with On at `133`, Brightness at `145` and ColorTemperature at `147`. The spec's `2700..6500 K` yields `154..370` mireds. A write of `250` maps to `4000 K`. A grouped write can include On, Brightness and ColorTemperature for the same light service. HomeFerry applies an explicit power-on before the adjustments and an explicit power-off after them. A partial provider failure leaves acknowledged changes visible and returns an error for the failed and unattempted items. Brightness `0` is an adjustment that may quantize to the provider's minimum. Send On `false` to request power-off.

Apple's public R1 and Open Source ADK reference lists `50..400` mirek (`2500..20000 K`). The verified `2700..6500 K` Yeelight ranges fit entirely within it. A warmer endpoint below `2500 K` would exceed `400` mirek. [Range comparison](../../features/2026-11-26-xiaomi-property-event-feasibility/spec.md#temperature-and-light-ranges)

For color-capable lights, the HAP catalog also defines `Hue` (`13`, float, `0..360°`, step `1`, `pr,pw,ev`) and `Saturation` (`2F`, float, `0..100%`, step `1`, `pr,pw,ev`). Check whether a new device offers hue and saturation, packed RGB, color temperature or a switchable color mode before mapping them. [Xiaomi light properties](../xiaomi/0000A001-light.md)

## Optional HAP characteristics

The table lists HAP-python catalog defaults. The published table above gives HomeFerry's wire format and the bounds derived from the model for Brightness and ColorTemperature.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Brightness | `08` | `int` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| ActiveTransitionCount | `24B` | `uint8` | `pr,ev` | — |
| TransitionControl | `143` | `tlv8` | `pr,pw,wr` | — |
| ColorTemperature | `CE` | `int` | `pr,pw,ev` | min `140`, max `500`, step `1` |
| Hue | `13` | `float` | `pr,pw,ev` | min `0`, max `360`, step `1`, unit `arcdegrees` |
| Name | `23` | `string` | `pr` | max length `64` |
| Saturation | `2F` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| SupportedTransitionConfiguration | `144` | `tlv8` | `pr` | — |

## Integration checks

1. Check that power, brightness and color temperature share one Lightbulb service. Compare independent writes with a grouped write and inspect ordering and partial failure.
2. Verify brightness endpoints, `250` mireds round-tripping at `4000 K`, and readback at a rounded provider step.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
