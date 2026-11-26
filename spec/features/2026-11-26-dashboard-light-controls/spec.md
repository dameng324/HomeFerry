# 0028 Dashboard light controls

**Status** Implemented

**Legacy record** 0028. Original status `Completed`.

## Scope

Add quick power and a control dialog to light cards. Show each light service and offer power, brightness, color temperature and declared operating modes where the model supports them. Read visible switch and light power in one bounded request.

## Design

Share the dashboard control catalog, inventory validation, Xiaomi account session and dialog with the switch feature. Resolve lighting capabilities from the public `light` service, using percentage for brightness and Kelvin for color temperature. A numeric command requires a declared property and value in its range and step. Each slider applies a single explicit write. Existing switch endpoints retain their device scope.

## Acceptance

- The light card power button acts on the first supported service and the rest of the card opens the dialog.
- The dialog reads available values and sends validated writes to their exact MIoT service and property. A basic light shows power. A model with numeric levels shows those controls with the spec bounds and steps.
- Test readback, missing controls and invalid values with the signed-session fixture. Complete the Windows and frontend checks, commit and restart the running acceptance instance.

## Verification

The signed-session fixture verified a basic light with power only, joint switch and light power reads, and power, brightness, Kelvin color temperature and mode writes and readback. It also checked invalid ranges and steps, unsupported controls, cross-origin rejection and the switch route's device scope. Native Windows formatting, strict Clippy, all 40 Rust tests, the frontend tests and the locked release build passed.
