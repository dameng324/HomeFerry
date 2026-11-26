# Deployment

Native Windows is the development and validation platform. Build with `npm ci --prefix web`, `npm run build --prefix web`, then `cargo build --locked --release`. Run `target\release\homeferry.exe` and open the local [dashboard](dashboard.md). The executable runs without Node.js, Python, WSL or an external database. The dashboard supports QR sign-in from a clean state directory. Enable the native HAP listener separately for a LAN bridge. [HomeKit settings](homekit-bridge.md) · [Acceptance checklist](../../docs/mvp-testing.md)

## Linux Docker Compose

On Linux AMD64, download [compose.yml](../../compose.yml) and follow the [prebuilt image quick start](../../README.md#linux-with-docker-compose). The image runs as UID/GID `10001:10001` and Docker initializes a private named volume at `/state`. Use the same Compose project and keep its volume when updating or moving the deployment. To pin a release, change `image` in `compose.yml` to a versioned tag such as `ghcr.io/dameng324/homeferry:v0.1.3`.

Host networking allows HomeKit discovery on the selected interface. Permit inbound mDNS on UDP `5353` and the configured HomeKit TCP port on that interface. Management listens on `127.0.0.1` on the host. For the default management port, open `http://127.0.0.1:8080/` on the host or run `ssh -N -L 8080:127.0.0.1:8080 user@linux-host` and open that URL on your computer. If you change `HOMEFERRY_PORT`, use the configured port in the URL and at both ends of the tunnel. Keep management off the LAN and Internet. The health check uses the configured management port. Apple Home hardware discovery requires a Linux host on the same trusted LAN for acceptance testing.

### Environment settings

Set variables under `services.homeferry.environment` in `compose.yml`. The file lists the defaults and explains each option in comments. The native executable reads the same settings from its environment.

| Variable | Setting |
| --- | --- |
| `HOMEFERRY_HAP_ADDRESS` | Enable HomeKit using an IPv4 address assigned to the host's LAN interface. Check the assigned addresses with `ip -4 addr` on the Linux host. |
| `HOMEFERRY_HAP_PORT` | HomeKit TCP port, default `51826`. Use `0` for an ephemeral port in tests. |
| `HOMEFERRY_PORT` | Loopback HTTP port, default `8080`. |
| `HOMEFERRY_STATE_DIR` | State directory, `/state` in the image and `data` in the native executable by default. Mount persistent storage at the configured container path. |
| `RUST_LOG` | Application log filter, default `info`. |

See [advanced HomeKit settings](homekit-bridge.md#advanced-settings) for advertisement, synthetic switches, the MIoT spec endpoint and explicit pairing codes.

If HomeFerry cannot bind a listener, the error includes the listener name and IP address with port. For `Cannot assign requested address`, check `network_mode: host` and set `HOMEFERRY_HAP_ADDRESS` to an assigned address on the Docker host. For `Address already in use`, stop the conflicting service or change the port variable named in the error.

To build from a checkout, run `docker build -t homeferry:local .`, set `image: homeferry:local` in `compose.yml`, and use `docker compose up -d --wait`.

### Upgrade an existing bind mount

Stop the old deployment with `docker compose down` from its project directory and back up `data/state`. In the new `compose.yml`, replace `homeferry-state:/state` with `./data/state:/state`, remove the top-level `volumes` section, and add `user: "1000:1000"` under the `homeferry` service, using the numeric UID and GID that own `data/state`. Set `HOMEFERRY_HAP_ADDRESS` to the LAN address before starting the new file from the same directory. The Xiaomi session, HomeKit identity and existing pairings stay in that bind mount. The dashboard offers a generated setup code when the bridge is unpaired. Transfer any custom HomeKit settings to the corresponding environment variables or keep the existing JSON configuration when updating the image. [Advanced HAP settings](homekit-bridge.md#advanced-settings)

## Container releases

Push a Git tag of the form `vX.Y.Z` that matches the version in `Cargo.toml`. The [GHCR release workflow](../../.github/workflows/ghcr.yml) builds the Linux AMD64 image, checks its embedded dashboard and health endpoint, and publishes the versioned tag and `latest` to `ghcr.io/<owner>/<repository>` using a short-lived `GITHUB_TOKEN` with `packages: write`. The workflow pulls the versioned image and verifies that both tags resolve to the same digest.

## Backups

Shut the service down before backing up its private state directory or Compose volume. Keep only one active instance for a given bridge identity. Pairing keys, generated setup codes and Xiaomi account databases are sensitive. If needed, remove the bridge in Apple Home before deliberately replacing its state. Keep real account data out of fixtures.
