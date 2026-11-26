# 0035 HomeKit IP timed writes

**Status** Implemented

**Legacy record** 0035. Original status `Completed`.

## Scope

The 12:41 iPhone Home Cool operation reached HomeFerry as an encrypted `PUT /prepare`. HomeFerry returned `404` and the controller sent no Execute Write. Implement the paired HAP IP Prepare Write and Execute Write procedure so controllers can use it for thermostat mode and other published writable characteristics.

## Design

A successful `PUT /prepare` accepts a numeric `pid` and a positive TTL in milliseconds and replies `200` with HAP status `0`. Store one preparation for each verified connection, using a monotonic deadline. A new valid preparation replaces the pending one. A request with `pid` can execute only on the same connection with the matching unexpired preparation. Consume the preparation on a parsed Execute Write attempt. Missing, mismatched, expired and reused preparations return `207` with `-70410` for each item before any provider or subscription changes. Ordinary writes use the existing behavior. [Apple ADK prepare and execute](https://github.com/apple/HomeKitADK/blob/fb201f98f5fdc7fef6a455054f08b59cca5d1ec8/HAP/HAPIPAccessoryServer.c)

## Acceptance

- Port the applicable HAP-NodeJS `prepare write request`, invalid TTL, and connection-close cases. Verify one-shot execution, replacement, expiration and an unverified request.
- Exercise a timed thermostat startup against the signed synthetic Xiaomi provider. Verify power, mode and readback.
- Deploy on Windows with the existing HomeKit pairing and capture a successful iPhone mode change.

## iPhone acceptance

At 12:47 local time, the paired iPhone sent a successful Prepare request followed by a timed Thermostat TargetHeatingCoolingState write. Xiaomi acknowledged all three planned commands and HomeFerry returned HAP success. The same session then executed timed setpoint and mode writes successfully. Acceptance retained its pairing and controller configuration revision 36.

## Automated verification

The paired conformance tests cover the HAP-NodeJS `prepare write request`, `rejects a prepare write request with the ttl %s`, and `clears a pending timed write when the connection closes` cases. The signed-session fixture executes timed thermostat mode and setpoint writes from Off. All 46 Rust tests, formatting, strict Clippy and the locked Windows release build passed.
