# Deployment and device compatibility

## Platforms and network

| Platform | Dashboard | HomeKit evidence |
| --- | --- | --- |
| Native Windows x64 | Open the loopback URL by default. A trusted LAN can use authenticated management on an assigned address. | Physical iPhone pairing and light control on the Windows acceptance LAN. [Acceptance checklist](../../docs/mvp-testing.md) |
| Linux AMD64 Docker Compose | Open the configured dashboard address. The published image uses the `linux/amd64` platform. | A local Linux container image was tested with an independent software controller using host networking. [Container acceptance](../features/2026-11-26-device-bridge-mvp/spec.md#acceptance-results) |
| flyNAS on Linux AMD64 | Use the NAS LAN address and administrator login. | The operator verified Xiaomi QR sign-in on the NAS. Physical iPhone discovery and pairing require a separate result for the NAS and its LAN. [NAS QR verification](../features/2026-11-26-xiaomi-qr-long-polling/spec.md#verification) |
| Docker Desktop and routed or VLAN networks | Verify the configured address from the intended client. | Discovery and controller reachability depend on the actual networking. Physical Apple Home pairing is unverified for these configurations. [Bridge networking](homekit-bridge.md#enable) |

For first pairing on Linux, use host networking and put the iPhone and bridge on the same trusted LAN. Check UDP `5353` for discovery and the configured HAP TCP port for pairing and control. Dashboard reachability establishes access to the management listener. Check the bind address, dashboard port and administrator settings separately. [NAS setup](deployment.md#nas-dashboard-access)

## Model examples

Match the exact Xiaomi model and MIoT instance revision. Verify current eligibility in the device card. A public specification documents a model's properties. A fixture checks HomeFerry's behavior for those properties. A physical test checks a particular model, network and controller. [Device preview](xiaomi-homekit.md#apple-home-preview) · [Validation guide](validation.md)

| Model | Dashboard | Apple Home | Evidence |
| --- | --- | --- | --- |
| `yeelink.light.ceiling1`, revision 1 | Power, brightness, color temperature and declared modes | Power, brightness and color temperature | Public instance and light range tests. [Light profile](xiaomi/0000A001-light.md) |
| `yeelink.light.color2`，revision 1 | 电源、亮度、色温及支持的模式 | 电源、亮度、色温、Hue 和 Saturation | 公开规格与独立控制器模拟读写及通知。 [灯型规格](xiaomi/0000A001-light.md) |
| `zhimi.humidifier.ca4`，revision 1 | 网页专用控制按型号 | 加湿器电源、当前和目标湿度 | 公开规格与独立控制器模拟读写及通知。 [加湿器规格](xiaomi/0000A00E-humidifier.md) |
| `zhimi.heater.mc2`，revision 1 | 网页专用控制按型号 | 取暖器开关、温度和设定温度 | 公开规格与独立控制器模拟读写及通知。 [取暖器规格](xiaomi/0000A01A-heater.md) |
| `mrbond.airer.m1super`, revision 1 | Lift and light controls | Separate lift and light accessories | Public instance and software test for split accessory identity. [Airer profile](xiaomi/0000A00D-airer.md) · [Split accessory tests](../features/2026-11-26-airer-separate-homekit-accessories/spec.md) |
| `dreame.vacuum.p2041`, revision 1 | Mode, Start, Stop and other declared vacuum controls | Dashboard only | Model registry and signed provider fixture. [Registry](../../web/src/appliance-models.json) · [Fixture verification](../features/2026-11-26-dashboard-curtain-appliance-controls/spec.md#verification) |
| `lumi.lock.acn02`, revision 1 | Model-specific controls require confirmation | Unavailable in the current bridge | Public instance documents lock events and battery data. [Lock profile](xiaomi/0000A038-lock.md) |

For compatibility requests, collect the exact model and revision, which function is missing, whether Xiaomi Home or the HomeFerry dashboard exposes it, and a sanitized diagnostic ID if one is available. Use recurring operator reports and obtainable test evidence to prioritize additional mappings. [Reporting diagnostics](diagnostics.md)
