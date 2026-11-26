# 0025 Type names in device reference filenames

**Status** Implemented

**Legacy record** 0025. Original status `Completed`.

## Scope

Name HAP service pages `<short-service-id>-<catalog-name>.md` and MIoT device pages `<device-type-id>-<urn-type-name>.md`. Use the names from the pinned HAP catalog and public MIoT instance URNs. Update the indexes and all affected Markdown links.

## Acceptance

- All 26 HAP and 16 MIoT pages use the new filenames.
- Each index and cross-reference resolves to its renamed destination. Type names and IDs match their sources.

## Verification

Verified all 42 filenames against the pinned HAP catalog or public MIoT model URNs. Checked 258 local Markdown links and confirmed that links use the renamed paths. Windows formatting, strict Clippy, all 38 Rust tests and the locked release build passed.
