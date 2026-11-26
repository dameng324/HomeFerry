# 0023 Xiaomi and HomeKit device capability references

**Status** Implemented

**Legacy record** 0023. Original status `Completed`.

## Scope

Add device capability references under `spec/current/xiaomi/` and `spec/current/homekit/`. Record the Xiaomi device and service types, MIoT properties, access, formats, units, ranges, enums and channel routing. Record the corresponding HomeKit service and characteristic types, permissions, metadata and write semantics. Use public specifications to record candidate capabilities for additional device families where the source identifies the device and property.

## Acceptance

- Cover each device type and mapping currently recognized by HomeFerry, including split relays, light adjustments, curtains, thermostats and sensor readings.
- Supply a model and service validation workflow with linked source references. Label upstream reference data and HomeFerry publication behavior explicitly.
- Verify the tables against the resolver and serializer, check sample model data against public MIoT specs, and validate local cross-references.

## Verification

Reviewed the Xiaomi tables against the MIoT resolver and model-specific public instance data. Reviewed the current HAP tables against the catalog serializer and matched 26 service type references against the pinned HAP-python catalog. Local checks validated 46 links and section anchors, 20 Markdown tables and 17 referenced public MIoT models. Native Windows formatting, strict Clippy, all 38 Rust tests and the locked release build passed.
