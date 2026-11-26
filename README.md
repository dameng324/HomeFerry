# HomeFerry

> A lightweight, standalone smart home bridge written in Rust. Ferry your devices across ecosystems.

HomeFerry connects Xiaomi Home directly to an opt-in native HomeKit IP bridge for selected switches, outlets, lights, curtains, air conditioners, and temperature and humidity sensors. The dashboard uses Xiaomi's QR sign-in by default and includes device discovery and bridge selection. Live Xiaomi sign-in, inventory, iPhone pairing and light control have been exercised on Windows. Curtain and air conditioner actuation await a physical check.

## Run on Windows

Install stable Rust (MSVC with the Visual Studio C++ Build Tools) and Node.js 22.12 or newer. Run from the repository root in PowerShell:

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

Open `http://127.0.0.1:8080/` for the [Web dashboard](specs/current/dashboard.md). The installed `homeferry.exe` uses the embedded frontend and needs no Node.js or WSL at runtime. The `/healthz` endpoint returns HTTP 200 with `{"status":"ok"}`. Set `HOMEFERRY_PORT` to change the port and `RUST_LOG` to adjust logging. The listener is IPv4 loopback-only. Stop the process with Ctrl+C. On Unix, SIGTERM also initiates graceful shutdown.

## Xiaomi connection and HomeKit

- Xiaomi sign-in uses a QR code from Xiaomi's account service. [Account authorization](specs/current/authentication.md)
- Refresh the Xiaomi device list and choose supported devices for the bridge. [Device discovery](specs/current/device-discovery.md)
- Configure a trusted LAN interface and private pairing code to enable the native bridge. [HomeKit bridge](specs/current/homekit-bridge.md)
- See the supported device types and optional Docker deployment. [Capabilities](specs/current/xiaomi-homekit.md) · [Deployment](specs/current/deployment.md)

The full acceptance run still requires a Xiaomi account and an iPhone with a real device. [Acceptance checklist](docs/mvp-testing.md) · [Windows troubleshooting](docs/manual-testing.md)

## Development

Install [Lefthook](https://lefthook.dev/installation/) and run `lefthook install` once per clone. On commits with staged changes, the hook checks Rust formatting for the service and the isolated HAP probe against the working tree. Run `lefthook run pre-commit --force` to check both without staging files.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

Read the current contract and the feature workflow before changing the service. See [current specs](specs/current/overview.md), [specs guide](specs/README.md) and [agent guide](AGENTS.md).

See the roadmap, upstream research and isolated HAP probe for the path to device bridging. [Roadmap](docs/roadmap.md) · [Research](docs/upstream-research.md) · [Probe](experiments/hap-probe/README.md)

HomeFerry source is released under the [MIT license](LICENSE).
