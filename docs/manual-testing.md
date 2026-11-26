# Windows Troubleshooting

Real account and iPhone acceptance is pending an approved Xiaomi connection. Do not enter credentials into untrusted pages or send local configuration files when reporting an issue.

## Collect the relevant diagnostics

- Note the operation, time and the dashboard's diagnostic ID if one is shown. For iPhone-only failures, include the iOS version and whether discovery, PIN entry, pairing, control or reconnection failed.
- Open `data\logs\` from the process's working directory, or use the `logs` subdirectory of `HOMEFERRY_STATE_DIR`. Select the UTC-date log for the event. To find one request, search for its displayed ID. Without an ID, use the timestamp and nearby HAP or Xiaomi events.
- Review and share only the relevant lines. Keep sign-in QR images, setup codes, account credentials, databases and config files private. For log settings and retention limits, see [Diagnostics](../specs/current/diagnostics.md).

## Windows network checks

Management listens on `127.0.0.1`; open it from the same Windows computer. HomeKit uses a separate listener. The Windows computer and iPhone must share a trusted private LAN. Use `ipconfig` to identify the physical interface's IPv4 address. On that private profile only, allow HAP TCP on the selected port and mDNS UDP 5353. Do not forward them to the Internet. Network reachability, Xiaomi authorization, and Apple Home pairing are separate checks.
