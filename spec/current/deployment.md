# Deployment

Native Windows is the development and validation platform. Build with `npm ci --prefix web`, `npm run build --prefix web`, then `cargo build --locked --release`. Run `target\release\homeferry.exe` and open the local [dashboard](dashboard.md). The executable runs without Node.js, Python, WSL or an external database. The dashboard supports QR sign-in from a clean state directory. Enable the native HAP listener separately for a LAN bridge. [HomeKit settings](homekit-bridge.md) · [Acceptance checklist](../../docs/mvp-testing.md)

## Linux Docker Compose

On Linux AMD64, download [compose.yml](../../compose.yml) and follow the [prebuilt image quick start](../../README.md#linux-with-docker-compose). The image runs as UID/GID `10001:10001` and Docker initializes a private named volume at `/state`. Use the same Compose project and keep its volume when updating or moving the deployment. To pin a release, change `image` in `compose.yml` to a versioned tag such as `ghcr.io/dameng324/homeferry:v0.1.4`.

Host networking allows HomeKit discovery on the selected interface. Permit inbound mDNS on UDP `5353` and the configured HomeKit TCP port on that interface. Apple Home hardware discovery requires a Linux host on the same trusted LAN for acceptance testing.

### NAS dashboard access

Set the dashboard's bind address to the NAS IPv4 address assigned to its trusted LAN interface. Under `services.homeferry.environment` in `compose.yml` use the following settings with your own address and administrator credentials.

```yaml
HOMEFERRY_BIND_IP: "192.168.1.50"
HOMEFERRY_PORT: "8080"
HOMEFERRY_ADMIN_USER: "admin"
HOMEFERRY_ADMIN_PASSWORD: "${HOMEFERRY_ADMIN_PASSWORD:?set a private dashboard password}"
```

Supply the password in the deployment environment or replace the placeholder with a private value in your local Compose file. Restart the service with `docker compose up -d --wait`. From a computer on that LAN, open `http://192.168.1.50:8080/` and sign in on the welcome page. Use the configured IP and port in the URL. The dashboard remembers the session in that browser. HTTP sends credentials and requests without encryption, so keep this listener on a trusted LAN and off the Internet.

For the default loopback setup, use `http://127.0.0.1:8080/` on the host or create an SSH tunnel with `ssh -N -L 8080:127.0.0.1:8080 user@linux-host`. If you change `HOMEFERRY_PORT`, use the configured port in the URL and at both ends of the tunnel. The Docker health check uses the configured address and port. It expects an authentication challenge when login is enabled.

### Environment settings

Set variables under `services.homeferry.environment` in `compose.yml`. The file lists the defaults and explains each option in comments. The native executable reads the same settings from its environment.

| Variable | Setting |
| --- | --- |
| `HOMEFERRY_HAP_ADDRESS` | Enable HomeKit using an IPv4 address assigned to the host's LAN interface. Check the assigned addresses with `ip -4 addr` on the Linux host. |
| `HOMEFERRY_HAP_PORT` | HomeKit TCP port, default `51826`. Use `0` for an ephemeral port in tests. |
| `HOMEFERRY_BIND_IP` | Dashboard bind IPv4 address, default `127.0.0.1`. A non-loopback bind requires both administrator variables. |
| `HOMEFERRY_PORT` | Dashboard HTTP port, default `8080`. |
| `HOMEFERRY_ADMIN_USER` | Dashboard username, unset by default. Choose 1 to 64 printable ASCII characters without spaces or colons. |
| `HOMEFERRY_ADMIN_PASSWORD` | Dashboard password, unset by default. Choose 1 to 256 bytes of nonblank text without control characters. |
| `HOMEFERRY_STATE_DIR` | State directory, `/state` in the image and `data` in the native executable by default. Mount persistent storage at the configured container path. |
| `RUST_LOG` | Application log filter, default `info`. |

See [advanced HomeKit settings](homekit-bridge.md#advanced-settings) for advertisement, synthetic switches, the MIoT spec endpoint and explicit pairing codes.

If HomeFerry cannot bind a listener, the error includes the listener name and IP address with port. For `Cannot assign requested address`, check `network_mode: host` and use an assigned host address for the setting named in the error. For `Address already in use`, stop the conflicting service or change the port variable named in the error.

To build from a checkout, run `docker build -t homeferry:local .`, set `image: homeferry:local` in `compose.yml`, and use `docker compose up -d --wait`.

### Local preview images

BuildKit retains npm downloads, Cargo dependencies, and architecture-specific release build artifacts on the selected builder. The first build populates its caches. Use the same Docker context and builder for later previews to reuse them. To identify a preview, pass `--build-arg HOMEFERRY_BUILD_VERSION=0.1.5-preview.1` and tag the image with a unique preview tag. The startup log and dashboard show the preview version. The preview label does not change the bridge firmware version.

### Upgrade an existing bind mount

Stop the old deployment with `docker compose down` from its project directory and back up `data/state`. In the new `compose.yml`, replace `homeferry-state:/state` with `./data/state:/state`, remove the top-level `volumes` section, and add `user: "1000:1000"` under the `homeferry` service, using the numeric UID and GID that own `data/state`. Set `HOMEFERRY_HAP_ADDRESS` to the LAN address before starting the new file from the same directory. The Xiaomi session, HomeKit identity and existing pairings stay in that bind mount. The dashboard offers a generated setup code when the bridge is unpaired. Transfer any custom HomeKit settings to the corresponding environment variables or keep the existing JSON configuration when updating the image. [Advanced HAP settings](homekit-bridge.md#advanced-settings)

## Container releases

Push a Git tag of the form `vX.Y.Z` that matches the version in `Cargo.toml`. The [GHCR release workflow](../../.github/workflows/ghcr.yml) builds the Linux AMD64 image, checks its embedded dashboard and health endpoint, and publishes the versioned tag and `latest` to `ghcr.io/<owner>/<repository>` using a short-lived `GITHUB_TOKEN` with `packages: write`. The workflow pulls the versioned image and verifies that both tags resolve to the same digest.

## Backups

Shut the service down before backing up its private state directory or Compose volume. Keep only one active instance for a given bridge identity. Pairing keys, generated setup codes and Xiaomi account databases are sensitive. If needed, remove the bridge in Apple Home before deliberately replacing its state. Keep real account data out of fixtures.
