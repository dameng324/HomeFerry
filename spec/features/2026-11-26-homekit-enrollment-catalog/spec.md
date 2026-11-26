# HomeKit Enrollment with Published Accessories

**Status** Implemented

**Legacy record** 0016. Original status `Completed`.

## Evidence

The first successful iPhone pairing preceded the first device publication. The later enrollment committed Pair-Setup, verified the new connection and served an accessory list, then the iPhone reported Accessory out of compliance. Apple HomeKit ADK's `HAPIPAccessory.c` serializes a `value` field for readable characteristics and emits JSON null if an ordinary characteristic read fails. HomeFerry omitted values for unavailable live characteristics.

## Design

Complete the accessory database encoding for unavailable readable characteristics. Preserve the communication failure status on direct reads and take no device action during enrollment. Accommodate controller bootstrap reads and subscription batches with a bounded limit sized for the published bridge. Log sanitized database and characteristic request outcomes for subsequent iPhone diagnosis.

## Verification

The Windows regression suite paired an independent controller with a populated catalog, made a device unavailable, and checked the catalog's explicit null value and the direct read's communication failure. The controller also completed a full catalog read and event subscription batches larger than the previous 16-entry limit. Windows format, Clippy, 28 service tests, and the release build passed. The live bridge advertised revision 28 and served the new catalog to an iPhone after Pair Verify. The catalog contained ten accessories and four explicit null values. The session continued with characteristic reads and event subscriptions. The operator confirmed that the bridge was added successfully in the iPhone Home app.

[Apple HomeKit ADK accessory database serialization](https://github.com/apple/HomeKitADK/blob/master/HAP/HAPIPAccessory.c)
