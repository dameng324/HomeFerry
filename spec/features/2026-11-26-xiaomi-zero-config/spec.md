# Real Xiaomi Account Onboarding Without Manual Client Settings

**Status** Implemented

**Legacy record** 0009. Original status `Completed`.

## Background

The official Home Assistant OAuth identity is not used. The independently licensed `al-one/hass-xiaomi-miot` uses Xiaomi account service sessions for the regional cloud transport. The pinned MIT `mihome-pc-unofficial` v0.7.37 demonstrates a Xiaomi-served QR challenge to obtain a comparable service session without collecting a password.

## Goals

Offer a real login button without asking an operator to enter a client ID, service host or redirect settings.

## Non-goals

Reusing a third-party registration outside its authorized context, accepting Xiaomi account credentials directly, and interactive simulated onboarding.

## Requirements

Use a provider-generated QR code and phone confirmation. Validate TLS and provider origins for all challenge, poll and ticket URLs. Never collect a password, solve around provider challenges, spoof an OAuth client registration, or log credentials. Keep legacy cloud signing isolated and do not weaken TLS.

## Technical Design

Add a standalone account-session mode by default, with browser-bound QR challenge start, image and bounded poll routes, and a region picker. Store credentials separately from the custom OAuth mode. Add an independent regional wire adapter sharing the inventory and bridge model. Use explicit service session validation and renewal; on invalid grants require another scan. Preserve the existing custom OAuth mode as an optional configured path.

## Acceptance Criteria

A clean Windows installation can open the browser sign-in and complete authorization, discovery and property access with a real Xiaomi account without manual OAuth client settings. The resulting devices pass the iPhone bridge round trip before handoff.

## Test Plan

Validate the public QR challenge origin and image without approving a login. Verify bounded poll, server-only credentials, signed cloud transport and persistence using automated Windows tests. Full real account authorization still requires approving the QR challenge from a consented account, followed by discovery, property access and iPhone pairing checks.

## Verification

- The native Windows release requested a live QR challenge, served the PNG only to the initiating browser cookie, received a pending poll result and cleared the challenge on unlink. The smoke test used HTTP directly and checked request correlation in local logs.
- Private provider fixtures cover QR approval, a browser-cookie mismatch, credential persistence, one renewal, authorization rejection, inventory, device selection and signed property operations. A deterministic wire vector checks the request signature against the pinned reference.
- The Windows acceptance instance completed QR sign-in, retrieved 60 devices, paired with an iPhone, and acknowledged property writes during the user's successful light test. The service restored the authorized account and registered pairing after restart.

## Open Questions

The QR service session and regional endpoints worked for the tested China mainland account. The provider contract and behavior in other regions can vary.
