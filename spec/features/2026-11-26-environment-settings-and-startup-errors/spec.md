# 0045 Environment settings and startup errors

**Status** Implemented

**Legacy record** 0045. Original status `Completed`.

Expose every HAP setting as an environment variable so Compose and native deployments can select the listener address and port without JSON. Preserve the existing JSON and PIN-file inputs for upgrades. Fail on mixed HAP settings sources to avoid ambiguous overrides.

## Design

`HOMEFERRY_HAP_ADDRESS` enables environment-based HAP with the same live and advertised defaults. The HAP TCP port defaults to 51826 and can be changed independently of loopback management. Advertisement, live mode, synthetic switch names and count, and the MIoT spec endpoint have optional environment settings. Generated PINs and bridge identity remain in the existing state directory.

Print the actual startup error as readable text. Name the service, target address and port, and corrective setting for socket errors. Add context to configuration, state, setup code and mDNS errors without exposing secret values.

## Acceptance

- Document every runtime environment variable and its default in `compose.yml`. Leave optional settings commented out.
- Validate accepted settings, defaults, missing addresses, invalid values, and legacy compatibility in the Rust suite.
- Validate custom HAP and management ports with the compiled service. Reproduce an unassigned IP and a busy TCP port and check the reported endpoint and corrective setting.
- Run workspace checks, update current specs, and push the release commit and matching `v0.1.3` tag. Tracking the release workflow is outside this task.

## Verification

Windows formatting, strict Clippy, 52 Rust tests, nine web tests, and both production builds passed. The native release executable reported an occupied management port, an occupied HAP port, an unassigned HAP address, invalid state storage, and an invalid setup code. The Linux Compose smoke test reproduced OS error 99, confirmed the address and port in the error, and started live HAP on TCP 51903 with a healthy loopback dashboard on TCP 18083.
