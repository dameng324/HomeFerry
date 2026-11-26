# HomeFerry Agent Guide

HomeFerry is a standalone Rust bridge from Xiaomi Home to Apple Home. Keep the runtime lightweight and ship a single service executable. Use Tokio, Axum, Serde and Tracing. Introduce Reqwest, Rumqttc and React/TypeScript/Vite/Tailwind when their features need them. Use embedded storage and plan for Docker without requiring an external database.

- `src/` holds the service. Keep Xiaomi transport, MIoT parsing, the device registry, HomeKit and management behind clear module boundaries as they appear. Avoid premature crates and abstractions.
- `experiments/` contains isolated technical probes. Keep experiment dependencies out of the service build. `docs/` contains operator guides and the roadmap. `spec/research/` holds research evidence.
- Write identifiers, comments and repository documentation in English. Use Chinese for user-facing development discussions.

## Specs and delivery

Start with the [specification guide](spec/README.md), then read the affected [current contracts](spec/current/README.md) and feature records. This repository uses `spec/` as its specification root.

- Put new features and changes to public behavior, compatibility or recovery in `spec/features/YYYY-MM-DD-short-name/spec.md` before implementation. Record scope, acceptance criteria and open decisions. Use `Draft`, `Approved`, `Implemented` or `Superseded`. A user request to implement approves its stated scope. Record the approval date, scope and open items.
- Update the feature and confirm changes to approved scope or external behavior with the user. Make routine implementation choices within scope directly.
- After testing, update `spec/current/` with verified behavior before marking a feature `Implemented`. Keep historical evidence in the feature folder, and record the replacement when marking a feature `Superseded`. Resolve code/spec discrepancies explicitly.

After completing each task, create a Git commit containing its changes before reporting completion. Keep the commit scoped to that task.

## Licensing and security

- Release HomeFerry source under MIT. Verify third-party code and data licenses at the exact revision and preserve required notices. Reference Xiaomi's official integration for the design of the personal-use cloud client. Keep restricted Xiaomi integration code and post-v0.7.37 project-owned `mihome-pc-unofficial` code out of HomeFerry.
- Treat API permission separately from source licensing. Validate standalone QR approval with a consenting account. Respect authorization scopes, MFA, access controls, TLS and rate limits. Review commercial API terms when distribution becomes a goal.
- Own the HAP accessory server and bridge identity model. Use `hap-rs` and `homecore-hap` as references and maintained libraries for cryptographic primitives.
- Keep credentials, keys and household data out of logs, fixtures and Git. Bind unauthenticated management surfaces to loopback. Protect future remote management with authentication and transport security.
- Bound timeouts, queues and retries. Handle shutdown, offline devices and stale state explicitly. Preserve established HomeKit identities on restarts and topology changes.

## Checks

Use native Windows for local development and validation. CI verifies Windows and Linux. Keep the production dashboard real-account-only; isolate synthetic provider data in automated tests.

Run `lefthook install` once per clone. The pre-commit hook checks Rust formatting for the service and the isolated HAP probe.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

Use synthetic fixtures and local mock servers for protocol and mapping tests. Record hardware and live-account acceptance separately from automated results. Check links and `git diff --check` for documentation-only changes. See the [validation guide](spec/current/validation.md) for verification scope and recorded evidence.
