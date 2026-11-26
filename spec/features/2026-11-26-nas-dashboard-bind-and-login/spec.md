# 0046 NAS dashboard bind address and login

**Status** Implemented

**Legacy record** 0046. Original status `Completed`.

Allow a browser on the LAN to open the dashboard running on a headless NAS. Configure the bind IP and one administrator account with environment variables in Compose.

## Design

`HOMEFERRY_BIND_IP` defaults to IPv4 loopback. A private or link-local LAN bind requires both `HOMEFERRY_ADMIN_USER` and `HOMEFERRY_ADMIN_PASSWORD`. The two variables also enable login on loopback when provided. The bundled welcome page sends credentials once and remembers the username and a random session token in `localStorage`. Tokens live in memory for up to 30 days and logout revokes the current token. The management API requires a token, including Xiaomi routes, HomeKit management routes and liveness. The exact configured Host and Origin checks still guard mutations. HomeKit's TCP listener and mDNS run separately.

The management listener uses HTTP as requested for direct NAS access. Use it on a trusted network because HTTP does not encrypt credentials or requests. The Docker health check probes the configured IP and verifies the login challenge in authenticated mode without sending a password.

## Acceptance

- Verify that default loopback access is unchanged and a LAN bind without complete credentials fails clearly before listening.
- Verify the welcome page, login, remembered token, logout and API guards with automated checks. Verify wrong Host and Origin remain forbidden even with valid credentials.
- Exercise a Compose deployment on a Linux container engine with a custom bind IP and port. Verify the image becomes healthy with login enabled.
- Update the current specs and Compose defaults. Tag and push the next patch version after local validation.

## Verification

Windows formatting, strict Clippy, 54 Rust tests, 10 web tests, and production builds passed. The JavaScript test verified remembered login across page loads and invalidation after expiry. The Linux image passed HTTP smoke tests for loopback health, requiring login on a LAN bind, serving the welcome page, authenticated Xiaomi and HomeKit routes, Host and Origin enforcement, and token revocation after logout. The authenticated Compose deployment became healthy on its configured LAN address and port.
