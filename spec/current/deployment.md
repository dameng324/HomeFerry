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

If the dashboard URL is unreachable, inspect `docker compose logs homeferry`, confirm the configured bind address belongs to the host, and check the configured management TCP port at the firewall. If the dashboard opens but the iPhone cannot discover the bridge, check that the iPhone is on the same LAN as `HOMEFERRY_HAP_ADDRESS`, the Compose file uses host networking, and multicast and the HAP port are allowed. [Platform and network compatibility](compatibility.md#platforms-and-network)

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

Stop the original service before creating a backup. `homeferry backup <directory>` copies the private Xiaomi database and the HomeKit database if present. The backup includes saved selections and Xiaomi session, bridge identity, accessory IDs, and controller pairings. It contains sensitive account and pairing data. Put the backup in a private location and transfer it privately. Keep the deployment settings and any separately configured secrets available on the replacement host.

Use `homeferry inspect-backup <directory>` to verify the backup format, database readability, and file checksums. To restore, set `HOMEFERRY_STATE_DIR` to a new directory under a writable parent and run `homeferry restore <directory> --confirm`. HomeFerry creates the target and verifies the copied databases before reporting success. The original state directory stays available for rollback. Existing target directories are refused.

For Docker Compose, stop the original service with `docker compose stop homeferry`. Use the service image's CLI in a one-off container with the old state volume and a private writable backup mount. The host folder must be writable by the container UID/GID. For example, from the existing project run:

```sh
docker compose run --rm --no-deps -v "$PWD/private-backups:/backups" homeferry backup /backups/bridge
```

On the replacement NAS, mount the private backup and a fresh writable state volume. Set `HOMEFERRY_STATE_DIR=/state/restored` for the restore and for later service starts. Run the command against the transferred backup:

```sh
docker compose run --rm --no-deps -v "$PWD/private-backups:/backups:ro" homeferry restore /backups/bridge --confirm
```

For an ordinary upgrade, keep the existing volume mounted and use the desired image tag. After upgrading or moving, start one instance with the restored identity, open Apple Home, and check an existing accessory and automation before retiring the old state. If Xiaomi asks for renewal, scan with the same account and region to reuse the saved bridge selection. [Account reauthorization](authentication.md#reauthorization)
