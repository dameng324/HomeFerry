# Xiaomi MIoT Device Type Index

This reference describes the Xiaomi side of device integration. Each model and spec revision defines its own services, properties, enum codes and ranges. Use the full `spec_type` URN from inventory to look up a device. The model name alone can match several revisions. [Released instances](https://miot-spec.org/miot-spec-v2/instances?status=released) · [Public instance endpoint](https://miot-spec.org/miot-spec-v2/instance) · [Inventory contract](../device-discovery.md) · [HomeKit capability reference](../homekit/device-capabilities.md)

```sh
curl --fail --get --data-urlencode 'type=urn:miot-spec-v2:device:light:0000A001:yeelink-ceiling1:1' https://miot-spec.org/miot-spec-v2/instance
```

## Reading a spec

| Field | Meaning | Integration check |
| --- | --- | --- |
| Device `type` | Model-specific device URN with a spec revision | Match the entire URN returned in inventory. Record the revision and use it as the fixture's source. |
| Service `iid` and `type` | Service instance ID (`siid`) and semantic type, such as `light` or `environment` | Several services may share a type, as with multiple relays. Preserve each `siid`. |
| Property `iid` and `type` | Property instance ID (`piid`) within a service and semantic type, such as `on` or `temperature` | Route an operation using the device ID, `siid` and `piid` together. Resolve the IDs from the instance. |
| `format`, `unit` | Wire type and physical unit | Check the declared type against actual returned values and the types accepted on writes. |
| `access` | `r` = `read`, `w` = `write`, `n` = `notify` in the tables below | A stateful control in the current mapping needs `r+w`. HomeFerry polls properties and derives HomeKit events from observed changes. |
| `value-range` | Inclusive `[min, max, step]` | Check limits and rounding in both directions. Treat a percentage and a discrete level as different inputs. |
| `value-list` | Model-specific numeric `value` and `description` | Map the meaning of each member to its declared code. Check the codes actually returned by the device. |
| `actions` | Service-level operations identified by an action IID (`aiid`) and model-specific input/output PIIDs | Validate arguments, acknowledgement and the resulting observable state. Generic MIoT Actions are outside the current bridge. |
| `events` | Service-level notifications identified by an event IID (`eiid`) with argument PIIDs | Record delivery path, argument types and event meaning. Generic MIoT event forwarding is outside the current bridge. |

HomeFerry requires unique, nonzero `u16` service IDs within a spec and property IDs within each service. The resolver uses the category and name from service and property URNs and rejects duplicate mapped roles within the same service. The limit is 12 basic capabilities per model, counting each light adjustment and sensor reading, with a separate control group for a curtain or air conditioner. [Resolver source](../../../src/miot.rs) · [Control group source](../../../src/miot/controls.rs)

## Device types

Pages use `<device-type-id>-<name>.md`, such as `0000A004-air-conditioner.md`. Both fields come from the MIoT device URN `urn:miot-spec-v2:device:<name>:<type-id>:<model>:<revision>`. Each page records model revisions, service properties and the related HomeKit service IDs. The outlet page covers power strips cataloged as `outlet`. The combined temperature and humidity page also covers the `temperature-sensor`, `humidity-sensor` and `environment` service matches used by HomeFerry. [Xiaomi Miot Auto device categories and customization](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/README.md#supported-devices)

| Device type ID | Device type | HomeFerry mapping |
| --- | --- | --- |
| `0000A001` | [Light](0000A001-light.md) | Power and independently validated brightness and color temperature are published. |
| `0000A002` | [Outlet and power strip](0000A002-outlet.md) | A qualifying `outlet` service publishes one Outlet per socket. The Aqara `lumi.plug.v1` is protected from bridge selection and command routing. |
| `0000A003` | [Switch and split relay](0000A003-switch.md) | A `switch` device publishes qualifying `switch.on` channels. The Aqara aliases keep their existing identities. |
| `0000A00D` | [Clothes airer](0000A00D-airer.md) | M1 Super light and lift commands with a HomeKit endpoint estimate. |
| `0000A028` | [Bath heater](0000A028-bath-heater.md) | Viomi V1 light power. |
| `0000A004` | [Air conditioner](0000A004-air-conditioner.md) | Native Thermostat with model-specific modes, one setpoint and ambient readings. |
| `0000A005` | [Fan](0000A005-fan.md) | Dmaker P8 power, three speeds and horizontal swing. |
| `0000A006` | [Robot vacuum](0000A006-vacuum.md) | Candidate integration using model-specific actions and state. |
| `0000A007` | [Air purifier](0000A007-air-purifier.md) | Zhimi M2 power, modes, filter life, air quality, temperature and humidity. |
| `0000A00A` | [Temperature and humidity sensor](0000A00A-temperature-humidity-sensor.md) | Qualifying separate and environment readings, and combined readings from MiaoMiaoCe T1 and T9. |
| `0000A00C` | [Curtain](0000A00C-curtain.md) | One WindowCovering from a compatible position and movement service. |
| `0000A00E` | [Humidifier](0000A00E-humidifier.md) | Candidate device control. Qualifying humidity and temperature readings can publish today. |
| `0000A014` | [Motion sensor](0000A014-motion-sensor.md) | Candidate state and event mapping. |
| `0000A016` | [Contact sensor](0000A016-magnet-sensor.md) | Aqara AQ2 contact state. |
| `0000A0BF` | [Occupancy sensor](0000A0BF-occupancy-sensor.md) | Xiaomi 03 presence and illuminance. |
| `0000A01A` | [Heater](0000A01A-heater.md) | Candidate dedicated heater control. Ambient temperature can publish today. |
| `0000A01C` | [Camera](0000A01C-camera.md) | Candidate camera control and streaming integration. |
| `0000A021` | [Remote control and wireless button](0000A021-remote-control.md) | Candidate event-driven button mapping. |
| `0000A038` | [Lock](0000A038-lock.md) | Candidate state and authorized command mapping. |

## Source evidence for model profiles

Each documented model revision must include the complete JSON response body from the public `/instance` endpoint in its device-type Markdown page. Include the model name, full instance URN, direct endpoint URL, and UTC retrieval date. Place the response in a fenced `json` block under **Raw instance responses** and link to it from the model profile. Use the exact URN from the profile as the `type` query parameter.

Check that the response's top-level `type` equals the full URN. Use the captured `services`, `properties`, `actions`, and `events` to verify the identifiers and metadata in the profile. For enum values, check the exact `value` and `description` pairs in the property's `value-list`. Save each documented revision's response separately.

## New model verification

1. Record the public model and full URN, and add its response under **Raw instance responses**. For each function, record service type, `siid`, property name and `piid` or the relevant action/event identifier, access, format, unit, legal values and exact ranges.
2. With the owner's selected device, verify a cold read and a second read after changing the state through Xiaomi Home. Exercise enum members and the range endpoints. Capture sanitized outcomes separately from inventory presence.
3. Write one allowed value with a matching acknowledgement and read it back. Check read-only or unsupported controls, malformed inputs, missing rows and rejected writes. For split devices, confirm sibling channels remain independent.
4. Compare grouping, metadata and encoding against the HomeKit reference, then add a synthetic fixture with distinct provider IDs and enum values. Record fixture, independent HomeKit controller and physical-device results separately. [HomeKit validation checklist](../homekit/device-capabilities.md#integration-validation) · [Signed-session fixture](../../../src/xiaomi/inventory_routes/tests/mvp.rs)
