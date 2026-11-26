# 0026 Public MIoT instance responses in device specifications

**Status** Implemented

**Legacy record** 0026. Original status `Completed`.

## Scope

Embed the public MIoT `/instance` JSON response for every documented model revision in its Xiaomi device-type specification. Keep the model, complete instance URN, source URL and retrieval date adjacent to the captured response. The Xiaomi index defines the evidence required for new or updated model profiles.

## Acceptance

- All 18 currently documented model revisions have their complete public response in the corresponding device-type page.
- Each embedded JSON body parses, matches the model profile's full URN and matches the response retrieved from the linked public endpoint.
- The index documents how to reproduce the lookup and validate property metadata against the captured response.

## Verification

Fetched 18 public instance responses and verified that the embedded payloads match the retrieved bodies byte for byte. The documentation check confirmed the model URNs, profile links and local anchors for all 16 device-type pages. Windows formatting, strict Clippy, all 38 Rust tests and the locked release build passed.
