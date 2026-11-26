# Bath heater · `0000A028`

[Xiaomi device index](device-capabilities.md) · [Lightbulb](../homekit/43-Lightbulb.md)

## Viomi V1 revision 1

The dashboard and HomeKit expose the Boolean light on `light.on` at `(2,1)`. The separate `ptc-bath-heater` service at SIID `3` documents heating, blow, ventilation and off-delay. Those remain available in the Xiaomi app. The same accessory identity can host additional controls if their mapping is requested later.

## Raw instance response

Instance `urn:miot-spec-v2:device:bath-heater:0000A028:viomi-v1:1`. Retrieved 2026-11-26 UTC. [Source](https://miot-spec.org/miot-spec-v2/instance?type=urn:miot-spec-v2:device:bath-heater:0000A028:viomi-v1:1)

<details>
<summary>Complete JSON response</summary>

```json
{"type":"urn:miot-spec-v2:device:bath-heater:0000A028:viomi-v1:1","description":"Bath Heater","services":[{"iid":1,"type":"urn:miot-spec-v2:service:device-information:00007801:viomi-v1:1","description":"Device Information","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:manufacturer:00000001:viomi-v1:1","description":"Device Manufacturer","format":"string","access":["read"]},{"iid":2,"type":"urn:miot-spec-v2:property:model:00000002:viomi-v1:1","description":"Device Model","format":"string","access":["read"]},{"iid":3,"type":"urn:miot-spec-v2:property:serial-number:00000003:viomi-v1:1","description":"Device Serial Number","format":"string","access":["read"]},{"iid":4,"type":"urn:miot-spec-v2:property:firmware-revision:00000005:viomi-v1:1","description":"Current Firmware Version","format":"string","access":["read"]}]},{"iid":2,"type":"urn:miot-spec-v2:service:light:00007802:viomi-v1:1","description":"Light","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:viomi-v1:1","description":"Switch Status","format":"bool","access":["read","write","notify"]}]},{"iid":3,"type":"urn:miot-spec-v2:service:ptc-bath-heater:0000783B:viomi-v1:1","description":"PTC Bath Heater","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:off-delay:00000053:viomi-v1:1","description":"Power Off Delay","format":"bool","access":["read","write","notify"]},{"iid":2,"type":"urn:miot-spec-v2:property:target-temperature:00000021:viomi-v1:1","description":"Target Temperature","format":"float","access":["read","write","notify"],"unit":"celsius","value-range":[25,35,1]},{"iid":3,"type":"urn:miot-spec-v2:property:temperature:00000020:viomi-v1:1","description":"Temperature","format":"float","access":["read","notify"],"unit":"celsius","value-range":[-9,80,1]},{"iid":4,"type":"urn:miot-spec-v2:property:heating:000000C7:viomi-v1:1","description":"Heating","format":"bool","access":["read","write","notify"]},{"iid":5,"type":"urn:miot-spec-v2:property:blow:000000CD:viomi-v1:1","description":"Blow","format":"bool","access":["read","write","notify"]},{"iid":6,"type":"urn:miot-spec-v2:property:ventilation:000000CE:viomi-v1:1","description":"Ventilation","format":"bool","access":["read","write","notify"]}]}]}
```

</details>
