# Deployment

Native Windows is the development and validation platform. Build with `npm ci --prefix web`, `npm run build --prefix web`, then `cargo build --locked --release`. Run `target\release\homeferry.exe` and open the local [dashboard](dashboard.md). The executable runs without Node.js, Python, WSL or an external database. The dashboard supports QR sign-in from a clean state directory. Enable the native HAP listener separately for a LAN bridge. [HomeKit settings](homekit-bridge.md) · [Acceptance checklist](../../docs/mvp-testing.md)

## Linux Docker Compose

The supplied Compose file uses host networking to advertise the Linux host's interface and serve HAP. It does not publish a management port. The management listener is available only at `127.0.0.1` on the host. Run the browser on that host, or arrange a trusted SSH loopback port forward using the same loopback port. Do not publish or reverse-proxy management to the LAN or Internet.

```sh
install -d -m 700 data/config data/state
export HOMEFERRY_UID=$(id -u) HOMEFERRY_GID=$(id -g)
# Populate data/config/hap.json using the HAP settings guide.
# Create data/config/hap-code with a private setup code.
chmod 600 data/config/hap.json data/config/hap-code
docker compose up --build -d
curl http://127.0.0.1:8080/healthz
```

Use an unprivileged host account. Compose mounts configuration read-only and the state directory writable. The PIN is read from a mounted file, not built into the image. The HAP address in `hap.json` must be the trusted private IPv4 address assigned to the Linux host. Permit inbound mDNS (UDP 5353) and HAP TCP on that interface only. The health check verifies the process's local HTTP response. It does not verify cloud or HAP readiness. The container passed health and synthetic HAP discovery/pairing with a software controller sharing the local engine's host network. Docker Desktop, VLAN routing and cross-host multicast have not been validated with Apple Home hardware. On Windows, use the native executable for the first LAN test.

To use a published `linux/amd64` image, sign in to GHCR with a GitHub account that has package access. For a private package, use a classic personal access token with `read:packages` as the Docker login password. Set `HOMEFERRY_IMAGE` to the versioned tag and run these commands.

```sh
export HOMEFERRY_IMAGE=ghcr.io/dameng324/homeferry:v0.1.1
docker compose pull homeferry
docker compose up --no-build -d
```

## Container releases

Push a Git tag of the form `vX.Y.Z` that matches the version in `Cargo.toml`. The [GHCR release workflow](../../.github/workflows/ghcr.yml) builds the Linux AMD64 image, checks its embedded dashboard and health endpoint, and publishes the versioned tag and `latest` to `ghcr.io/<owner>/<repository>` using a short-lived `GITHUB_TOKEN` with `packages: write`. The workflow pulls the versioned image and verifies that both tags resolve to the same digest.

## Backups

Shut the service down before backing up the private state directory. Keep only one active instance for a given bridge identity. Pairing keys, Xiaomi account databases, configuration and test PIN are sensitive. If needed, remove the bridge in Apple Home before deliberately replacing its state. Avoid copying real account data into fixtures.
