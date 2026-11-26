# 0027 Dashboard switch controls

**Status** Implemented

**Legacy record** 0027. Original status `Completed`.

## Scope

Add a quick power switch to supported switch cards on the Devices page. Open a device control dialog from the rest of the card. Resolve relay channels, channel names and writable mode choices from the exact public MIoT instance. For a card representing several relays, the quick control operates the lowest service IID and identifies the channel. The dialog exposes each relay separately.

## Design

Resolve switch capabilities independently of HAP selection. Reuse the regional account session, the loopback request checks, and the split relay parent verification. A write names an inventory device and a resolved channel, and the server validates its value against the current spec. Report partial or missing reads per channel. Preserve provider acknowledgements and report unreachable devices without assuming a power value. Limit status polling to visible switch cards and bound each request.

## Acceptance

- Clicking the quick power or bridge selection button operates its own control. Clicking the rest of the card opens the dialog with keyboard support.
- Single and split channels use the correct provider coordinates. A combined device exposes its separate channels and declared modes, and HAP selection does not gate dashboard control.
- Verify readback, invalid inputs, missing state and provider rejection in private fixtures. Run Windows workspace checks and the frontend build.

## Verification

The signed-session fixture exercised ordinary switch writes and readback, the combined relay view, split-channel routing, declared mode validation, cross-origin rejection and unavailable state. Windows formatting, strict Clippy, all 39 Rust tests, the frontend tests and the locked release build passed. An isolated Windows release served the dashboard assets and rejected a switch request from an unlinked instance.
