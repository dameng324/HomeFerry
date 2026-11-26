# Outlet · `47`

HAP service UUID `00000047-0000-1000-8000-0026BB765291`. Published for qualifying outlet services.

[HomeKit service index](device-capabilities.md) · [Xiaomi outlets and power strips](../xiaomi/0000A002-outlet.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| On | `25` | `bool` | `pr,pw,ev` | `true` or `false` |
| OutletInUse | `26` | `bool` | `pr,ev` | `true` or `false` |

## Mapping notes

On writes to the provider relay. OutletInUse mirrors On in the current mapping. HAP defines OutletInUse as a connected-load indicator, so a real load-detection property needs its own mapping. HomeFerry allocates On at the power service IID plus `1` and OutletInUse at plus `2`.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Write On and read both On and OutletInUse. Try a write to OutletInUse and expect the read-only status. For a strip, change one socket while another remains active.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
