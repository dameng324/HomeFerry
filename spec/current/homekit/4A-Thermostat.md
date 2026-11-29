# Thermostat · `4A`

HAP 服务 UUID 为 `0000004A-0000-1000-8000-0026BB765291`，用于符合条件的空调和取暖器。

[HomeKit service index](device-capabilities.md) · [Xiaomi air conditioners](../xiaomi/0000A004-air-conditioner.md) · [米家取暖器](../xiaomi/0000A01A-heater.md)

符合条件的米家取暖器也使用 Thermostat。设备提供电源、环境温度与目标温度，控制器可选择关闭或加热。开启时当前状态按电源显示为加热。硬件实际发热与待机行为须在真机上核对。

## Published characteristics

| Characteristic | Code | Wire format | Permissions | Metadata and mapping |
| --- | --- | --- | --- | --- |
| CurrentHeatingCoolingState | `0F` | `uint8` | `pr,ev` | `0` Off, `1` Heat, `2` Cool. Numeric bounds `0..2`, step `1`. Follows reported power and mode. Auto appears as `0` for this characteristic. |
| TargetHeatingCoolingState | `33` | `uint8` | `pr,pw,ev` | `0` Off, `1` Heat, `2` Cool, `3` Auto. Numeric bounds `0..3`, step `1`. `valid-values` contains Off and the model's available choices. |
| CurrentTemperature | `11` | `float` | `pr,ev` | Celsius `0..100`, step `0.1`. Maps the resolved ambient reading to the nearest endpoint when it lies outside that interval. |
| TargetTemperature | `35` | `float` | `pr,pw,ev` | Celsius. The first and last native steps within `10..38 °C` define the published bounds. HomeFerry clamps reads to the bounds and quantizes writes to the available steps. The HAP step is `0.1`. |
| TemperatureDisplayUnits | `36` | `uint8` | `pr,pw,ev` | `0` Celsius, `1` Fahrenheit. Numeric bounds `0..1`, step `1`. Session-independent in-memory display preference per accessory, default Celsius on restart. Temperature values on HAP always use Celsius. |

Off writes Xiaomi power `false` when the observed state is on or unavailable. Selecting a supported operating mode powers the device on first if needed, then applies the mode. A combined mode and temperature write processes mode before the requested setpoint. An active device in Dry or Fan reads as Cool. If HomeKit repeats the current displayed mode, HomeFerry preserves the Xiaomi mode. An explicit Cool selection that changes the displayed mode prefers the model's native Cool code, then Fan, then Dry when the preceding options are absent. If the model lacks Auto, a request for Auto uses the requested setpoint and observed ambient temperature to prefer Cool when the target is lower. Otherwise it prefers Heat, then falls back to the other available mode. The HomeKit mode list continues to reflect the actual model mappings.

The three documented Xiaomi profiles declare a setpoint of `16..31 °C` with `0.5 °C` increments. Apple's public R1 and Open Source ADK reference for TargetTemperature is `10..38 °C` with a `0.1 °C` step. The model-specific bounds prevent HomeKit from requesting unsupported setpoints. [Range comparison](../../features/2026-11-26-xiaomi-property-event-feasibility/spec.md#temperature-and-light-ranges)

Thermostat uses a shared target temperature. Its optional HAP threshold characteristics are `CoolingThresholdTemperature` (`0D`) and `HeatingThresholdTemperature` (`12`). Those represent separate thresholds and require distinct model semantics. HeaterCooler `BC` is a separate HAP service with Active and different state enums. [Xiaomi thermostat inputs](../xiaomi/0000A004-air-conditioner.md) · [Thermostat command source](../../../src/hap/live/controls.rs)

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |
| CurrentRelativeHumidity | `10` | `float` | `pr,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| TargetRelativeHumidity | `34` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| CoolingThresholdTemperature | `0D` | `float` | `pr,pw,ev` | min `10`, max `35`, step `0.1`, unit `celsius` |
| HeatingThresholdTemperature | `12` | `float` | `pr,pw,ev` | min `0`, max `25`, step `0.1`, unit `celsius` |

## Integration checks

1. Verify Off, Heat, Cool and Auto against the model-specific list, including a Xiaomi mode that appears as Cool on the thermostat.
2. From Off, request mode and target temperature together and compare command order and actual readback.
3. Write display units and verify that current and target temperature values on the wire remain Celsius.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
