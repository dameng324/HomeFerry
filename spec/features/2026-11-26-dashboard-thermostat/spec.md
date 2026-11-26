# 0029 Dashboard thermostat and power controls

**Status** Implemented

**Legacy record** 0029. Original status `Completed`.

## Scope

Use a switch for relay power and a checked button for light power in the device list and dialogs. Add an air conditioner dialog with temperature and mode controls. Use the temperature-first layout of the Home Assistant thermostat card and the mode semantics of the HomeKit thermostat as interaction references. Display the native Xiaomi modes and the fan and swing options declared by the model. [Home Assistant thermostat card](https://www.home-assistant.io/dashboards/thermostat/) · [HomeKit Thermostat](../../current/homekit/4A-Thermostat.md)

## Design

Read power, mode, setpoint and any available ambient observations through the existing dashboard management session. Use the public MIoT specification to resolve each property, mode, range and step. Selecting an operating mode can power the unit on before the mode write. Off writes power only. Temperature uses Celsius and an explicit Apply action. Optional fan and swing writes use their declared service and property addresses.

## Acceptance

- Relay and light controls communicate their on and off states and work with keyboard activation.
- Air conditioner cards open a thermostat dialog with actual temperature, setpoint, supported operating modes and optional fan or swing controls.
- The signed-session fixture verifies model-specific addressing, power-before-mode sequencing, partial failure, invalid values and readback.

## Live acceptance follow-up

The C17 revision 2 exposes an `Off` mode as well as Boolean power. The dashboard's single Off action uses Boolean power. Exclude the native `Off` code from mode choices and reject it before a mode command can attempt to power on the unit.

## Verification

All 41 Rust tests and both frontend tests passed on native Windows. Formatting, strict Clippy, the frontend production build and the locked Windows release build passed. Hardware actuation remains a household acceptance check.
