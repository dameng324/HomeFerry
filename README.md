<h1 align="center">HomeFerry</h1>
<p align="center">Bridge Xiaomi Home devices into Apple Home with a standalone Rust service.</p>

<p align="center">
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml"><img alt="Windows and Linux CI" src="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml/badge.svg"></a>
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml"><img alt="GHCR release workflow" src="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-137a6e"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> · <a href="#device-support">Devices</a> · <a href="specs/current/homekit-bridge.md">HomeKit setup</a> · <a href="specs/current/deployment.md">Deployment</a>
</p>

## What HomeFerry does

- Scan a Xiaomi-hosted QR code to load your homes, rooms and devices into a local web dashboard.
- Use supported device controls in the browser and choose which accessories to bridge. The selection toggle lists the features a model can expose to Apple Home.
- Pair the native HomeKit IP bridge on your LAN. HomeFerry stores accessory identities and pairings in its private state directory.

```mermaid
flowchart LR
    Xiaomi["Xiaomi Home"] <-->|"Signed regional requests"| Ferry["HomeFerry"]
    Ferry <-->|"Native HomeKit IP"| Apple["Apple Home"]
    Browser["Local web dashboard"] <-->|"Loopback HTTP"| Ferry
```

## Quick start

### Windows

Install stable Rust with the MSVC toolchain and Visual Studio C++ Build Tools. The frontend build uses Node.js 22.12 or newer.

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

Open `http://127.0.0.1:8080/`, choose **Connections**, and scan the Xiaomi QR code. Open **Devices** to refresh the list and select accessories. Set up the HAP listener and private setup code to pair the bridge with Apple Home. The release executable embeds the dashboard and runs on its own. [HomeKit setup](specs/current/homekit-bridge.md)

### Linux with Docker Compose

Download [`compose.yml`](compose.yml) to a Linux AMD64 host. Run `ip -4 addr` on the Docker host and set `HOMEFERRY_HAP_ADDRESS` to the private IPv4 address on the LAN interface used by Apple Home. Set `HOMEFERRY_HAP_PORT` if you need a different HomeKit TCP port (default `51826`). The loopback dashboard uses `HOMEFERRY_PORT` (default `8080`). Docker creates a persistent volume for private state, including the generated pairing code. [Environment settings](specs/current/deployment.md#environment-settings)

The GHCR image requires package access. If Docker is not signed in, run `docker login ghcr.io` with your GitHub username and a classic personal access token with `read:packages` as the password.

```sh
docker compose up -d --pull always --wait
```

Open `http://127.0.0.1:8080/` on the Linux host. For a headless NAS, set `HOMEFERRY_BIND_IP` to its LAN IPv4 address and set `HOMEFERRY_ADMIN_USER` and `HOMEFERRY_ADMIN_PASSWORD` in Compose. Open `http://NAS_IP:8080/` on your computer and sign in. The dashboard uses plain HTTP in both modes. Keep direct access on a trusted LAN. [NAS dashboard access](specs/current/deployment.md#nas-dashboard-access)

Scan the Xiaomi sign-in QR code under **Connections**, select accessories under **Devices**, then use **Connections → Apple Home Bridge → Show pairing QR code** to add the bridge in Apple Home. Run the same Compose command to update. Keep the volume across updates. [Docker deployment](specs/current/deployment.md)

## Device support

| Device | Examples of HomeKit features |
| --- | --- |
| Aqara wall switches and Yeelight lamps | Power, with model-specific brightness and color temperature |
| Aqara curtains and Xiaomi air conditioners | Curtain position and native thermostat controls |
| Aqara contact, MiaoMiaoCe climate and Xiaomi presence sensors | Contact, temperature, humidity, occupancy and illuminance |
| P8 fan and M2 purifier | Discrete speed and swing, purifier modes, air quality and filter life |
| M1 Super airer and Viomi V1 bath heater | Separate airer lift and light accessories, and bath heater lighting |

The dashboard also covers model-specific appliance features such as vacuum docking, TV and speaker volume, and laundry settings. Check the mapping contract for supported model revisions and the controls each integration exposes. [HomeKit device support](specs/current/xiaomi-homekit.md) · [Dashboard controls](specs/current/dashboard.md)

## Development

Run `lefthook install` once per clone to enable formatting checks on commit.

```sh
npm test --prefix web
npm run build --prefix web
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

See the specs and acceptance checklist for live device and controller verification. Git version tags trigger the Linux image workflow. [Specs](specs/current/overview.md) · [Acceptance checklist](docs/mvp-testing.md) · [Container releases](specs/current/deployment.md#container-releases)

HomeFerry is released under the [MIT license](LICENSE).
