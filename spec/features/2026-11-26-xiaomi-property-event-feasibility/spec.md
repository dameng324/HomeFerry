# 0031 Xiaomi property event feasibility and HAP range clarification

**Status** Implemented

**Legacy record** 0031. Original status `Completed`.

## Scope

Determine whether HomeFerry can receive Xiaomi property changes with the existing QR session or through a local device interface. Retain polling coverage. Record the operator's decision to defer HAP event coalescing and distinguish the public Apple reference ranges from MIoT model ranges.

## Acceptance

- Verify the credential type and local hardware prerequisites for each event path against published sources.
- Check which local discovery protocols are visible to the Windows acceptance host without changing devices or the Xiaomi session.
- Compare ambient temperature, setpoint and light color temperature in matching units. Verify the public specifications for the light models in the acceptance inventory.

## Xiaomi property event paths

| Path | Evidence and availability |
| --- | --- |
| Xiaomi cloud MQTT | Xiaomi documents property, device event and state push in the official integration. Its broker client receives the OAuth access token and client ID. HomeFerry's QR flow obtains the Xiaomi account service token and signing material for regional HTTP. The inspected sources provide no verified exchange from that session to a cloud MQTT subscription for a standalone client. The integration and affiliated cloud API have a Home Assistant-specific license. A HomeFerry cloud subscription needs separate authorized Xiaomi access. [Messaging architecture](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/README.md#principle-of-messaging) · [Broker credentials at initialization](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/custom_components/xiaomi_home/miot/miot_client.py#L284-L312) · [License](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/LICENSE.md) |
| Xiaomi Central Hub Gateway | Xiaomi documents a local MQTT broker on compatible units. The official integration uses a Xiaomi-issued client certificate and a gateway associated with the selected home. A six-second `_miot-central._tcp.local.` browse on the Windows acceptance LAN found no advertisements. Visibility depends on the gateway firmware and multicast reachability. [Gateway messaging](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/README.md#control-locally) · [Local client credentials](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/custom_components/xiaomi_home/miot/miot_client.py#L326-L349) |
| Direct Xiaomi LAN | The optional mechanism in Xiaomi's integration requires a per-device token and compatible IP device firmware. Xiaomi lists device and network limits for this path, including exclusion of Zigbee and BLE Mesh endpoints. HomeFerry has no validated LAN subscription for the household device mix. [Xiaomi LAN mode](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/README.md#frequently-asked-questions) · [LAN subscription capability check](https://github.com/XiaoMi/ha_xiaomi_home/blob/75b3acb6325a3a8d295688b13904737d6738a6a5/custom_components/xiaomi_home/miot/miot_lan.py#L1230-L1263) |
| Yeelight LAN | Yeelight publishes a local protocol with TCP `props` notifications after state changes. A discovery request sent on the acceptance LAN to its documented multicast endpoint produced no replies within five seconds. This path requires a reachable device with LAN Control available and enabled. Coverage would apply to compatible lights. [Yeelight interoperability specification, §§3.1 and 4.3](https://www.yeelight.com/download/Yeelight_Inter-Operation_Spec.pdf) |

The active dashboard uses HTTP polling. Event integration is blocked on a verified, authorized event source with usable device coverage. A future implementation should reconcile an initial snapshot, resubscribe after reconnect and keep polling for unsupported or stale devices. The operator deferred the separate HAP event-coalescing change from feature 0030.

## Temperature and light ranges

| Characteristic | Apple public R1 and Open Source ADK reference | MIoT example and HomeFerry behavior |
| --- | --- | --- |
| Current Temperature `11` | `0–100 °C` | MT7 declares `−30–100 °C`. HomeFerry keeps negative observations within its published `−100–100 °C` bounds. The HAP-python community catalog separately documents `−270–100 °C`. |
| Target Temperature `35` | `10–38 °C` | MA5, MT7 and C17 declare `16–31 °C` in `0.5 °C` increments. HomeFerry advertises model-specific bounds and quantizes writes to the model step. |
| Color Temperature `CE` | `50–400` mirek, equivalent to `2500–20,000 K` | All four acceptance lights across three Yeelight models declare `2700–6500 K`, approximately `154–370` mirek. The full interval fits the Apple reference. A model extending below `2500 K` would exceed `400` mirek at its warm end if bridged across its full native range. |

Mirek is reciprocal color temperature, calculated as `1,000,000 / kelvin`. Apple protocol reference values, community catalog defaults and the characteristic metadata a bridge advertises describe different layers. The references establish the numerical comparison. Apple Home's behavior at the edges requires runtime verification.

[Apple R1 §§8.9, 8.35 and 8.107](https://raw.githubusercontent.com/niobos/velbushomekit/d030df923a4e37f1a3164ce85bed26557ef7169a/doc/HAP-Specification-Non-Commercial-Version.pdf) · [Apple ADK characteristic definitions](https://github.com/apple/HomeKitADK/blob/fb201f98f5fdc7fef6a455054f08b59cca5d1ec8/HAP/HAPCharacteristicTypes.h) · [Air conditioner profiles](../../current/xiaomi/0000A004-air-conditioner.md) · [Ceiling1 public instance](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:light:0000A001:yeelink-ceiling1:1) · [Ceiling3 public instance](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:light:0000A001:yeelink-ceiling3:1) · [Ceiling6 public instance](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:light:0000A001:yeelink-ceiling6:1)

## Verification

The read-only Windows checks queried the acceptance inventory and the three exact public light instances on 2026-11-26 UTC. Both local discovery probes completed with no responses observed. No device mutations or credential exchanges were used.
