# AirQualitySensor · `8D`

HAP service UUID `0000008D-0000-1000-8000-0026BB765291`. Published for Zhimi M2.

[HomeKit service index](device-capabilities.md) · [Xiaomi air purifiers](../xiaomi/0000A007-air-purifier.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| AirQuality | `95` | `uint8` | `pr,ev` | `0` Unknown, `1` Excellent, `2` Good, `3` Fair, `4` Inferior, `5` Poor |

## Mapping notes

The M2 publishes PM2.5 density in µg/m³. HomeFerry derives the five descriptive quality levels with inclusive upper bounds of `12`, `35`, `55` and `150` µg/m³ for levels `1` through `4`. Higher readings use level `5`. Missing and invalid readings are unavailable.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| NitrogenDioxideDensity | `C4` | `float` | `pr,ev` | min `0`, max `1000`, step `1`, unit `micrograms/m^3` |
| OzoneDensity | `C3` | `float` | `pr,ev` | min `0`, max `1000`, step `1`, unit `micrograms/m^3` |
| PM10Density | `C7` | `float` | `pr,ev` | min `0`, max `1000`, step `1`, unit `micrograms/m^3` |
| PM2.5Density | `C6` | `float` | `pr,ev` | min `0`, max `1000`, step `1`, unit `micrograms/m^3` |
| SulphurDioxideDensity | `C5` | `float` | `pr,ev` | min `0`, max `1000`, step `1`, unit `micrograms/m^3` |
| VOCDensity | `C8` | `float` | `pr,ev` | min `0`, max `1000`, step `1`, unit `micrograms/m^3` |
| Name | `23` | `string` | `pr` | max length `64` |
| StatusActive | `75` | `bool` | `pr,ev` | `true` or `false` |
| StatusFault | `77` | `uint8` | `pr,ev` | `0` NoFault, `1` GeneralFault |
| StatusLowBattery | `79` | `uint8` | `pr,ev` | `0` BatteryLevelNormal, `1` BatteryLevelLow |
| StatusTampered | `7A` | `uint8` | `pr,ev` | `0` NotTampered, `1` Tampered |
| CarbonMonoxideLevel | `90` | `float` | `pr,ev` | min `0`, max `100`, step `1`, unit `ppm` |
| CarbonDioxideLevel | `93` | `float` | `pr,ev` | min `0`, max `100000`, step `1`, unit `ppm` |

## Integration checks

1. Check raw measurement unit and conversion. Test unknown quality independently from a missing PM2.5 row.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
