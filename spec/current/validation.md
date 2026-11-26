# Verification

## Normal checks

Use native Windows for local development. Rust CI runs on Windows and Linux. Normal tests use synthetic fixtures and local mock servers, including the independent software controller for the HAP protocol. Run the following commands for service and dashboard changes as appropriate to the approved feature. Install the repository's pre-commit hook with `lefthook install` once per clone. [Rust CI](../../.github/workflows/rust.yml) · [Development hooks](overview.md#development-hooks)

```sh
npm ci --prefix web
npm test --prefix web
npm run build --prefix web
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

For a documentation-only change, check paths, section links, navigation, feature states and `git diff --check`.

## Explicit acceptance

Use the manual acceptance procedure for a consenting Xiaomi account, actual devices, iPhone, Apple Home or the target NAS. Obtain authorization for the specific live test and record its platform, version, network and result. Use synthetic data in ordinary tests. Report real account approval, software controller interoperability and physical hardware results separately. Redact credentials, setup codes and household data from evidence. [Acceptance checklist](../../docs/mvp-testing.md) · [Diagnostics](diagnostics.md)

## Recorded evidence

- The Windows acceptance instance completed Xiaomi QR sign-in, loaded inventory and paired with an iPhone. The acceptance checklist records the scope of the live path. [Acceptance checklist](../../docs/mvp-testing.md)
- The NAS preview for the QR long-polling fix passed the automated regression and was accepted by the NAS operator after retesting. [QR long polling](../features/2026-11-26-xiaomi-qr-long-polling/spec.md#verification)
- The Linux Compose smoke test verified the dashboard bind and login lifecycle with HTTP requests. [NAS dashboard login](../features/2026-11-26-nas-dashboard-bind-and-login/spec.md#verification)
