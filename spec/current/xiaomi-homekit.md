# Xiaomi Devices in Apple Home

The live bridge is opt-in. Connect a Xiaomi account and set `live: true` in the HAP settings. The dashboard's device list lets the local operator add or remove eligible devices. Bridge selection is scoped to an identified account and region. Select up to 24 devices. Unsupported capabilities are omitted. [Xiaomi inventory](device-discovery.md) · [HAP settings](homekit-bridge.md)

For device integration, use the [Xiaomi MIoT device reference](xiaomi/device-capabilities.md) and the [HomeKit HAP service reference](homekit/device-capabilities.md). They include model-specific examples and validation steps.

## Supported devices and capabilities

The dashboard requires a publishable profile from the full MIoT model revision before it offers bridge selection. The selection route and HAP publisher apply the same projection. Controllable devices require a supported primary service. Supported sensor families can publish read-only services. A valid split relay requires its matching inventory parent and the selected relay property. The selection response lists the HomeKit capabilities for each eligible entry. A saved selection can be removed even when its profile is unavailable.

| Device or capability | Recognized MIoT shape | Apple Home controls and readings |
| --- | --- | --- |
| Switch | `switch` device with a `switch` service and a readable and writable Boolean `on` | On and off. A split `lumi.ctrl_neutral2.v1` alias exposes its assigned relay using the matching parent device. |
| Outlet and power strip | `outlet` or `power-strip` device with an `outlet` service and a readable and writable Boolean `on` | On and off. Outlet In Use follows the switch state. |
| Light | `light` device and service with a readable and writable Boolean `on`, and optional readable and writable brightness percentages and Kelvin color temperature | On and off, brightness and color temperature where the device declares them |
| Clothes airer | M1 Super revision 1 with a writable `motor-control` enum and a Boolean `light.on` | Separate WindowCovering and Lightbulb accessories. Lift position follows acknowledged endpoint commands. |
| Bath heater | Viomi V1 revision 1 with a Boolean `light.on` | Lightbulb |
| Curtain | `curtain` service with readable current and writable target position from 0 to 100 percent, plus a recognized movement status | Open, close, position slider, and opening, closing or stopped state |
| Air conditioner | `air-conditioner` service with power, a readable and writable mode enum, a writable Celsius setpoint range and a readable ambient temperature property | One primary Thermostat with Off, the supported Heat, Cool and Auto modes, current temperature and one shared target temperature. The current operating state follows the power and mode reported by Xiaomi. |
| Temperature sensor or reading | Readable numeric `temperature` in Celsius from an `environment` or `temperature-sensor` service | Current temperature |
| Humidity sensor or reading | Readable numeric `relative-humidity` in percent from an `environment` or `humidity-sensor` service | Current relative humidity |
| T1 and T9 temperature and humidity sensors | Exact MiaoMiaoCe revisions with a combined `temperature-humidity-sensor` service | Separate temperature and humidity services on each accessory |
| Aqara AQ2 door and window sensor | Boolean `magnet-sensor.contact-state` | ContactSensor. Closed is `0`, open is `1`. |
| Xiaomi 03 presence sensor | Occupancy enum and illuminance in lux | OccupancySensor and LightSensor. Quick Check is unavailable. |
| Dmaker P8 fan | Power, three native levels and Boolean horizontal swing | Fanv2 with power, speed at `33`, `67` and `100` percent, and swing. Setting zero speed powers off. |
| Zhimi M2 purifier | Power, preset enum, PM2.5, environment readings and filter life | AirPurifier with Auto and Manual, AirQualitySensor, temperature, humidity and FilterMaintenance. |

## Apple Home preview

Device cards show bridge eligibility, selection and publication independently of connectivity. The expandable Apple Home preview lists projected capabilities and accessory count. A missing model, temporarily unavailable specification, missing split-relay parent or unsupported profile has its own explanation. Offline selected devices can still be removed.

The selection API includes `previews` keyed by inventory device ID. A verified preview contains `state: "verified"`, `capabilities` and `accessories`. Accessory counts share the publisher's airer split rule. [Eligibility feature](../features/2026-11-26-device-bridge-eligibility/spec.md)

## Unsupported devices and capabilities

| Device or capability | Unsupported behavior |
| --- | --- |
| Curtains and blinds | Motor-only curtains, blinds without the specified curtain service, tilt, stop commands, obstruction events and motor calibration |
| Air conditioning | Dedicated Dry and Fan modes, fan speed, swing, humidity setpoint, vendor presets and direct compressor state |
| Switches, lights and outlets | Stateless buttons, scene switches, RGB color, and energy and power metering |
| Other devices | Door locks, cameras, robot vacuums, doorbells, humidifiers and unsupported appliance families are ineligible. For a supported device with a mapped primary service, qualifying temperature and humidity readings can appear alongside it. |
| Protected outlet | The Aqara `lumi.plug.v1` is excluded from bridge selection, saved catalog restoration and command routing. |
| Integrations | Generic MIoT Actions, MQTT updates, third-party overrides, local gateway and LAN control |

The clothes airer uses one bridge selection and two HomeKit accessories. The lift retains the original accessory identity from the combined publication. The light obtains an independently persisted accessory identity. [Airer identity migration](../features/2026-11-26-airer-separate-homekit-accessories/spec.md)

Specs are requested by public URN, without account credentials or device IDs, from `https://miot-spec.org/miot-spec-v2/instance` by default. A trusted HTTPS endpoint can be configured with `spec_url`. The resolver bounds response size, concurrency, timeouts and cache size. The dashboard and live bridge share the resolver. If a specification is temporarily unavailable, the bridge can retain the existing matching published layout.

## Commands and state

The HomeKit projection confines CurrentTemperature to `0..100 °C`. Writable target temperature and light color temperature use model steps inside `10..38 °C` and `50..400` mirek (`2500..20000 K`), respectively. Observations outside the published range appear at the nearest endpoint. Values that project to the same state produce no repeated notification. A thermostat or color-temperature control needs at least two distinct usable values for publication. [Range tests](../features/2026-11-26-native-dashboard-homekit-ranges/spec.md)

- The bridge refreshes inventory on start and approximately every three minutes. Use the browser's **Refresh inventory** to check changes earlier. It polls device properties every five seconds when available and backs off for 30 seconds after a failed poll. Auth and inventory operations serialize with property transactions; a busy write returns a HAP error. Observation and controller command paths are separate, so a state change never triggers a provider write.
- Successful property rows update HomeKit values and changed values notify subscribed controllers. A failed or missing property row does not overwrite other results and is reported as unavailable. Observations expire after 30 seconds. A write succeeds after the provider acknowledges the same device and property. Failed writes require a new controller request. A HAP request supports a command group for one device and multiple subscription changes. A thermostat command can include mode and target temperature. A light, P8 fan or M2 purifier can accept several writes to the same service. The bridge applies power-on before adjustments and explicit power-off after adjustments. It stops after the first unacknowledged provider write. Temperature writes use the model's range and step. The thermostat may display Dry and Fan as Cool. A repeated mode from the controller leaves the selected Xiaomi mode alone. A Siri Auto request for a model without Auto can fall back to Heat or Cool. Brightness and color temperature writes use the light's declared range and step.
- Settings and bridge choices stay local. Selection is scoped to the account and region. HomeKit accessory IDs are allocated durably and are never reassigned to another device. The bridged switch, outlet, light and sensors derive distinct service and characteristic IDs from their MIoT service IDs and stable role slots. Curtains and air conditioners use a dedicated service slot within the existing accessory. Rename, room move, re-selection and restart preserve IDs provided the underlying provider identity is retained. Configuration changes bump the discovery configuration number. A previously announced topology is restored on boot for the same credential linkage while the cloud reconnects; live values are re-read rather than stored. Pairing keys and identity persist independently of accessory metadata.
- Home and room names remain visible in HomeFerry. Manage Apple Home rooms separately. The Windows acceptance instance published two curtains and two air conditioners with its existing iPhone pairing. An independent HomeKit controller exercised the new controls and events against a synthetic Xiaomi backend. Physical control of the two types remains a separate acceptance check. [Verification](../features/2026-11-26-curtain-air-conditioner/spec.md)
