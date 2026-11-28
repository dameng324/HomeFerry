<h1 align="center">HomeFerry</h1>
<p align="center">Bridge Xiaomi Home devices into Apple Home with a standalone Rust service.</p>

<p align="center">
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml"><img alt="Windows and Linux CI" src="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml/badge.svg"></a>
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml"><img alt="GHCR release workflow" src="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-137a6e"></a>
</p>

<p align="center">
  <a href="README.md">简体中文</a> · English
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> · <a href="#device-support">Devices</a> · <a href="spec/current/homekit-bridge.md">HomeKit setup</a> · <a href="spec/current/deployment.md">Deployment</a>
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

Open `http://127.0.0.1:8080/`, choose **Connections**, and scan the Xiaomi QR code. Open **Devices** to refresh the list and select accessories. Set up the HAP listener and private setup code to pair the bridge with Apple Home. The release executable embeds the dashboard and runs on its own. [HomeKit setup](spec/current/homekit-bridge.md)

### Linux with Docker Compose

### Headless NAS such as flyNAS

1. Save [compose.yml](compose.yml) on the NAS. Find its LAN IPv4 address with `ip -4 addr`. In the Compose environment, set both `HOMEFERRY_HAP_ADDRESS` and `HOMEFERRY_BIND_IP` to that address. Set `HOMEFERRY_ADMIN_USER` and `HOMEFERRY_ADMIN_PASSWORD`. Keep the named state volume in the file.
2. On the NAS, sign in to GHCR with a GitHub account that can read the package and a classic personal access token with `read:packages`.

   ```sh
   docker login ghcr.io
   docker compose up -d --pull always --wait
   ```

3. From a computer on the same trusted LAN, open `http://NAS_IP:8080/` and sign in with your dashboard account. Check the running version in the sidebar or run `docker compose logs homeferry`. Follow **首次桥接** (First bridge setup) on the overview. If the page is unreachable, check the assigned LAN address, `HOMEFERRY_BIND_IP`, the dashboard port and firewall settings. [NAS troubleshooting](spec/current/deployment.md#nas-dashboard-access)

For Linux systems with a local browser, keep the default loopback dashboard and open `http://127.0.0.1:8080/`. The management listener uses HTTP. See the compatibility matrix for platform, network and device evidence. [Deployment settings](spec/current/deployment.md#environment-settings) · [Compatibility](spec/current/compatibility.md)

## Device support

| Device | Examples of HomeKit features |
| --- | --- |
| Aqara wall switches and Yeelight lamps | Power, with model-specific brightness and color temperature |
| Aqara curtains and Xiaomi air conditioners | Curtain position and native thermostat controls |
| Aqara contact, MiaoMiaoCe climate and Xiaomi presence sensors | Contact, temperature, humidity, occupancy and illuminance |
| P8 fan and M2 purifier | Discrete speed and swing, purifier modes, air quality and filter life |
| M1 Super airer and Viomi V1 bath heater | Separate airer lift and light accessories, and bath heater lighting |

The dashboard also covers model-specific appliance features such as vacuum docking, TV and speaker volume, and laundry settings. Check the mapping contract for supported model revisions and the controls each integration exposes. [HomeKit device support](spec/current/xiaomi-homekit.md) · [Dashboard controls](spec/current/dashboard.md)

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

See the specs and acceptance checklist for live device and controller verification. Git version tags trigger the Linux image workflow. [Specifications](spec/README.md) · [Acceptance checklist](docs/mvp-testing.md) · [Container releases](spec/current/deployment.md#container-releases)

HomeFerry is released under the [MIT license](LICENSE).
