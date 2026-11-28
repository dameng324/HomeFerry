<h1 align="center">HomeFerry</h1>
<p align="center">Bridge Xiaomi Home devices into Apple Home with a lightweight standalone Rust service.</p>

<p align="center">
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml"><img alt="Windows and Linux CI" src="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml/badge.svg"></a>
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml"><img alt="Release and container publish" src="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-137a6e"></a>
</p>

<p align="center">
  <a href="README.md">简体中文</a> · English
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> · <a href="#why-homeferry">Why HomeFerry</a> · <a href="#device-support">Devices</a> · <a href="#security-and-privacy">Security</a> · <a href="spec/current/deployment.md">Deployment</a>
</p>

## What HomeFerry does

- Open **连接设置** (*Connections*) in the local web dashboard and scan a Xiaomi-hosted QR code to load your homes, rooms, and devices.
- Control supported devices in **设备** (*Devices*) and toggle **加入桥接** (*Select for bridge*) while inspecting **Apple 家庭配件预览** (*Apple Home accessory preview*) on each card.
- Pair the native HomeKit IP bridge on your LAN (**连接设置 → Apple 家庭桥接 → 显示配对二维码**). HomeFerry persists accessory identities and controller pairings in its private state directory across restarts and upgrades.

```mermaid
flowchart LR
    Xiaomi["Xiaomi Home"] <-->|"Signed regional requests"| Ferry["HomeFerry"]
    Ferry <-->|"Native HomeKit IP"| Apple["Apple Home"]
    Browser["Local web dashboard"] <-->|"Loopback HTTP"| Ferry
```

> Note: The embedded web dashboard UI is currently in Simplified Chinese. Key UI labels are paired in parentheses below. Redacted screenshots will be added once available.

## Why HomeFerry

HomeFerry is built for users who want a dedicated, low-overhead Xiaomi-to-HomeKit bridge without maintaining a full automation platform:

| Aspect | HomeFerry | Home Assistant (`xiaomi_miot`) | Homebridge |
| --- | --- | --- | --- |
| **Runtime** | Single Rust executable with embedded UI | Python runtime + component dependencies | Node.js runtime + npm plugins |
| **External dependencies** | None (embedded `redb` store) | Recorder/config ecosystem | Plugin & JSON management |
| **Onboarding** | Built-in **首次桥接** (*First bridge*) QR wizard | Integration + entity + HomeKit Bridge setup | Plugin search, token extraction, manual config |
| **Security defaults** | Loopback `127.0.0.1` by default; no Xiaomi password input | Broad surface area | Varies by third-party plugin |

### Non-goals

HomeFerry focuses strictly on bridging Xiaomi Home devices into Apple Home via native HAP IP:
- Matter or multi-ecosystem hub plugins
- Camera video streaming (RTSP / HomeKit Secure Video)
- General-purpose automation scripting engine

## Quick start

### Option 1: Prebuilt binaries (Windows / Linux)

Download the latest release archive from [GitHub Releases](https://github.com/dameng324/HomeFerry/releases) (no Rust or Node.js required):
- **Windows x64**: `homeferry-vX.Y.Z-windows-x86_64.zip`
- **Linux x86_64**: `homeferry-vX.Y.Z-linux-x86_64.tar.gz`
- **Linux ARM64**: `homeferry-vX.Y.Z-linux-aarch64.tar.gz`

Set your LAN IPv4 address and start the executable (Windows PowerShell example):

```powershell
$env:HOMEFERRY_HAP_ADDRESS = "192.168.1.50"   # Replace with your host LAN IPv4
.\homeferry.exe
```

Open `http://127.0.0.1:8080/` and follow **首次桥接** (*First bridge setup*) on **总览** (*Overview*): **连接设置** (*Connections*) QR sign-in → **设备** (*Devices*) selection → Apple Home QR pairing.

### Option 2: Linux with Docker Compose

Prebuilt multi-architecture images (`linux/amd64` and `linux/arm64`) are publicly pullable **without `docker login`** from GHCR (or `docker.cnb.cool/dameng324/homeferry:latest` for mainland China mirrors).

### Headless NAS such as flyNAS

1. Save [compose.yml](compose.yml) on the NAS. Find its LAN IPv4 address with `ip -4 addr`. In the Compose environment, set both `HOMEFERRY_HAP_ADDRESS` and `HOMEFERRY_BIND_IP` to that address. Set `HOMEFERRY_ADMIN_USER` and `HOMEFERRY_ADMIN_PASSWORD`. Keep the named `/state` volume.
2. Pull and start the service (no login required; users in mainland China can switch `image` to `docker.cnb.cool/dameng324/homeferry:latest`):

   ```sh
   docker compose up -d --pull always --wait
   ```

3. From a computer on the same trusted LAN, open `http://NAS_IP:8080/` and sign in with your dashboard account. Check the running version in the sidebar or run `docker compose logs homeferry`. Follow **首次桥接** (*First bridge setup*) on **总览** (*Overview*). If the page is unreachable or pairing fails, verify `HOMEFERRY_BIND_IP`, `HOMEFERRY_HAP_ADDRESS`, `network_mode: host`, UDP `5353`, and TCP `51826`. [NAS troubleshooting](spec/current/deployment.md#nas-dashboard-access)

For Linux desktops with a local browser, keep the default `127.0.0.1` loopback dashboard and open `http://127.0.0.1:8080/`. [Deployment settings](spec/current/deployment.md#environment-settings) · [Compatibility](spec/current/compatibility.md)

### Option 3: Build from source (Windows)

Install stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, and Node.js 22.12 or newer:

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

The release executable embeds `web/dist` and runs on its own. [HomeKit setup](spec/current/homekit-bridge.md)

## Device support

| Device | Examples of HomeKit features |
| --- | --- |
| Aqara wall switches and Yeelight lamps | Power, with model-specific brightness and color temperature |
| Aqara curtains and Xiaomi air conditioners | Curtain position and native thermostat controls |
| Aqara contact, MiaoMiaoCe climate and Xiaomi presence sensors | Contact, temperature, humidity, occupancy and illuminance |
| P8 fan and M2 purifier | Discrete speed and swing, purifier modes, air quality and filter life |
| M1 Super airer and Viomi V1 bath heater | Separate airer lift and light accessories, and bath heater lighting |

The dashboard also covers model-specific appliance features such as vacuum docking, TV and speaker volume, and laundry settings. [HomeKit device support](spec/current/xiaomi-homekit.md) · [Dashboard controls](spec/current/dashboard.md)

## Security and privacy

- **Official QR authorization**: HomeFerry never collects or stores your Xiaomi account password or SMS verification codes.
- **Loopback by default**: Management HTTP listens only on `127.0.0.1` unless explicitly bound to a LAN IP, which enforces administrator credentials.
- **Redacted diagnostics**: Logs and copied diagnostic excerpts omit cookies, tokens, setup codes, device IDs, and device names.
- **Public MIoT specs**: Device specification lookups query `miot-spec.org` strictly by public URN without account credentials or device IDs.
- **Clean MIT licensing**: All source code is MIT-licensed without restricted integration code.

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

Git version tags (`vX.Y.Z`) trigger multi-arch container builds (GHCR + CNB) and GitHub Release binary archives. [Specifications](spec/README.md) · [Acceptance checklist](docs/mvp-testing.md) · [Container releases](spec/current/deployment.md#container-releases)

HomeFerry is released under the [MIT license](LICENSE).
