# 0044 Single-file Docker Compose setup

**Status** Implemented

**Legacy record** 0044. Original status `Completed`.

Ship a standalone `compose.yml` for the prebuilt GHCR image. For a fresh Linux deployment, the operator sets the host LAN IPv4 address in Compose and signs in through the existing dashboard. Docker provisions private persistent state. HomeFerry generates a valid private HomeKit setup code on first use and reuses it across restarts. No auxiliary configuration files or host UID/GID setup are required.

## Design

- `HOMEFERRY_HAP_ADDRESS` enables the live HomeKit bridge, advertisement on the selected LAN interface, and the default HAP port. Requiring the operator to select the address keeps the interface choice explicit on multihomed hosts.
- Generate the code using OS randomness when the address-based configuration omits explicit PIN settings. Persist it as a separate record in the existing HAP database and surface it through the local dashboard's existing pairing QR flow. The legacy settings and explicit code sources remain compatible.
- Use an image-owned, private `/state` directory and a Docker-managed volume. Retain non-root execution and loopback-only management. Document how existing bind-mount users keep their state and pairings when removing the config files.

## Acceptance

- Validate the standalone Compose file and run a clean container without a config mount, setup code or UID override. Verify health, live HAP status, loopback management and the pairing QR after recreating the container with the same volume.
- Verify invalid and conflicting settings fail clearly. Verify legacy settings still work, and generated-code storage preserves existing HAP identity and controller state.
- Run Windows workspace checks and verify the `v0.1.2` Linux AMD64 release on GHCR. Apple Home hardware discovery remains a separate acceptance check.

## Verification

Windows formatting, strict Clippy, 52 Rust tests, nine web tests and both production builds passed. Actionlint and Docker Compose configuration validation passed. The Linux AMD64 image passed the Compose smoke test with a fresh private volume, live HAP, loopback management, and an identical pairing QR after container recreation. The software-controller regression test preserved an established pairing when switching from an explicit code to an automatically generated code.

The [v0.1.2 release workflow](https://github.com/dameng324/HomeFerry/actions/runs/45810464688) repeated the Compose smoke test on Linux and pulled the published image. The `v0.1.2` and `latest` tags resolved to `sha256:f8ca2a225faba262f4ba57223ed0fb39e4d4ffc0ec52aef4307ff0ccd3db04da`. The [GitHub release](https://github.com/dameng324/HomeFerry/releases/tag/v0.1.2) includes `compose.yml`.
