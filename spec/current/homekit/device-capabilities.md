# HomeKit HAP Service Type Index

Pages use `<short-service-id>-<catalog-name>.md`, such as `3E-AccessoryInformation.md`. A single physical accessory can publish multiple service types. The pages record published characteristics, required and optional metadata, and integration checks. [Xiaomi MIoT reference](../xiaomi/device-capabilities.md) · [Bridge configuration and protocol](../homekit-bridge.md)

Type codes are hexadecimal HAP short UUIDs. For example, service `43` expands to `00000043-0000-1000-8000-0026BB765291`. A type UUID identifies the meaning of a service or characteristic. `aid` identifies a bridged accessory. Service and characteristic `iid` values share a namespace within each accessory. The permission codes are `pr` for paired read, `pw` for paired write, `ev` for event subscription, `tw` for timed write and `wr` for write response. The HAP service ID is the lookup key for characteristic definitions. The accessory category advertised through `ci` describes the accessory as a whole. HomeFerry advertises category `2` for its bridge. [HAP-python service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP-python characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json)

## Service types

| HAP type ID | Service | HomeFerry mapping |
| --- | --- | --- |
| `3E` | [AccessoryInformation](3E-AccessoryInformation.md) | Published on every accessory. |
| `41` | [GarageDoorOpener](41-GarageDoorOpener.md) | Candidate service. |
| `43` | [Lightbulb](43-Lightbulb.md) | Published with optional Brightness and ColorTemperature. |
| `44` | [LockManagement](44-LockManagement.md) | Candidate control service. |
| `45` | [LockMechanism](45-LockMechanism.md) | Candidate lock state and control service. |
| `47` | [Outlet](47-Outlet.md) | Published for qualifying outlet services. |
| `49` | [Switch](49-Switch.md) | Published for qualifying relay channels. |
| `4A` | [Thermostat](4A-Thermostat.md) | Published for qualifying air conditioners. |
| `80` | [ContactSensor](80-ContactSensor.md) | Published for Aqara AQ2. |
| `82` | [HumiditySensor](82-HumiditySensor.md) | Published for qualifying relative-humidity observations. |
| `84` | [LightSensor](84-LightSensor.md) | Published for Xiaomi 03. |
| `85` | [MotionSensor](85-MotionSensor.md) | Candidate service. |
| `86` | [OccupancySensor](86-OccupancySensor.md) | Published for Xiaomi 03. |
| `89` | [StatelessProgrammableSwitch](89-StatelessProgrammableSwitch.md) | Candidate event service. |
| `8A` | [TemperatureSensor](8A-TemperatureSensor.md) | Published for qualifying Celsius observations. |
| `8C` | [WindowCovering](8C-WindowCovering.md) | Published for a compatible positionable curtain. |
| `8D` | [AirQualitySensor](8D-AirQualitySensor.md) | Published for Zhimi M2. |
| `96` | [BatteryService](96-BatteryService.md) | Candidate battery observation service. |
| `A2` | [ProtocolInformation](A2-ProtocolInformation.md) | Published on the bridge. |
| `B7` | [Fanv2](B7-Fanv2.md) | Published for Dmaker P8. |
| `BA` | [FilterMaintenance](BA-FilterMaintenance.md) | Published for Zhimi M2. |
| `BB` | [AirPurifier](BB-AirPurifier.md) | Published for Zhimi M2. |
| `BC` | [HeaterCooler](BC-HeaterCooler.md) | Candidate service for independently active heater or cooler controls. |
| `BD` | [HumidifierDehumidifier](BD-HumidifierDehumidifier.md) | Candidate service. |
| `D0` | [Valve](D0-Valve.md) | Candidate service. |
| `110` | [CameraRTPStreamManagement](110-CameraRTPStreamManagement.md) | Candidate stream service. |
| `121` | [Doorbell](121-Doorbell.md) | Candidate event service. |

The referenced HAP catalog has no service type for robot vacuums. The Xiaomi vacuum page lists the provider controls and state involved when evaluating an Apple Home integration protocol. [Xiaomi vacuum capabilities](../xiaomi/0000A006-vacuum.md)

## Accessory metadata and instance IDs

All accessories publish AccessoryInformation `3E` at IID `1`. Identify `14` is Boolean and write-only at IID `2`. Manufacturer `20`, Model `21`, Name `23`, SerialNumber `30`, and FirmwareRevision `52` are read-only strings at IIDs `3,4,5,6,9`. The bridge at AID `1` also publishes ProtocolInformation `A2` at IID `10` and read-only Version `37` at IID `11`.

| Part of the live graph | HomeFerry allocation rule |
| --- | --- |
| Accessory AID | Starts at `4`. The persisted allocation key includes the Xiaomi account and region scope and the logical device ID. |
| Basic service IID | `100 + 16 × siid + role_offset`. Power offset `0`, temperature `4`, humidity `8`. |
| Basic characteristic IID | Service IID plus `1`, with OutletInUse at plus `2`. In a Lightbulb service from MIoT `siid`, Brightness uses offset `12 + 1` from the `siid` base and ColorTemperature uses `14 + 1`. |
| Additional sensor service IID | `1100000 + 12 × siid + role_offset`. Contact offset `0`, occupancy `2`, illuminance `4`, air quality `6`, filter `9`. Characteristics start at service IID plus `1`. |
| Fanv2 and AirPurifier IID | Service `2000000`. Active is `2000012`. Fan speed and swing are `2000013`–`2000014`. Purifier current and target states are `2000015`–`2000016`. |
| WindowCovering IID | Service `2000000`. CurrentPosition, TargetPosition and PositionState are at `2000001`, `2000002`, `2000003`. |
| Thermostat IID | Service `2000000`. CurrentTemperature `2000004`, CurrentHeatingCoolingState `2000008`, TargetHeatingCoolingState `2000009`, TargetTemperature `2000010`, TemperatureDisplayUnits `2000011`. |

Check both type UUID and instance ID when validating the graph. Configuration changes that affect the accessory graph advance the advertised `c#`. Ordinary state changes use event delivery. Missing or stale readable values appear as JSON `null` in `/accessories` and yield HAP status `-70402` on direct reads. [Bridge protocol and storage](../homekit-bridge.md#protocol-and-storage) · [Graph source](../../../src/hap/model.rs)

## Integration validation

| Check | Evidence to record |
| --- | --- |
| Provider source | Full public Xiaomi spec URN, exact instance IDs, access, format, unit, bounds and enum labels. [Xiaomi verification steps](../xiaomi/device-capabilities.md#new-model-verification) |
| HAP catalog | Accessory grouping and primary service, required and optional characteristic UUIDs, permissions, formats, units, `minValue`, `maxValue`, `minStep`, and `valid-values` where applicable. |
| Conversion and writes | Lower and upper values, steps, round trips, each supported enum, rejected out-of-range writes, grouped operations in device order, and acknowledgement of each operation. |
| Observation and events | First read, external state change, subscriber event, idempotent state write and per-characteristic error in a mixed read. Validate event occurrences independently for a stateless control. |
| Refresh and identity | Compare `aid`, service `iid`, and characteristic `iid` before and after a restart, rename or removal/re-selection. Compare `c#` after a real graph change and after a value-only change. |
| Controller acceptance | Confirm catalog and characteristics with an independent HAP controller. Record the Apple Home tile, state display and physical device behavior as separate acceptance results. |

Use the [signed Xiaomi fixture](../../../src/xiaomi/inventory_routes/tests/mvp.rs), [HAP protocol cases](../../../src/hap/tests/conformance.rs), and [community lifecycle cases](../../../src/hap/tests/community.rs) as test entry points.
