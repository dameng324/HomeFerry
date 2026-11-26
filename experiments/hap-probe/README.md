# Isolated HAP Probe

This Cargo package exercises candidate libraries on loopback with synthetic temporary state. Its dependencies are confined to its own lockfile and do not enter the HomeFerry binary.

```sh
cargo fmt --manifest-path experiments/hap-probe/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path experiments/hap-probe/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path experiments/hap-probe/Cargo.toml
```

- `homecore-hap` starts twice with the same persisted bridge identifier and key. Its loopback server denies an unauthenticated accessory request with HTTP 470. A test-only provisioning retry is bounded and handles the release's exact verifier-width error. The upstream `srp` dependency encodes the verifier as a minimal-width value and the server store requires 384 bytes.
- `redb` commits and reopens a synthetic device-to-ID row. An independently parsed switch projection preserves the accessory, service and On characteristic IDs across a name and state change.
- The published `homecore-hap` library's own 46 tests also passed on Windows under its lockfile. They include a synthetic persisted controller record, Pair-Setup M1–M6 and an encrypted loopback read after Pair-Verify.

The independent Rust client's pairing attempt returned `Accessory(2)` on Windows and Linux. The reproducer is ignored during the default tests. Run it explicitly when assessing a fix or alternate releases.

```sh
cargo test --locked --manifest-path experiments/hap-probe/Cargo.toml independent_controller_can_pair_over_loopback -- --ignored
```

That failure applies only to the pinned upstream combination in this experiment. The [native HomeFerry bridge](../../spec/current/homekit-bridge.md) passed independent software testing for pairing, reconnect, topology publication, writes and mDNS. Apple Home hardware acceptance is pending. The [research record](../../spec/research/upstream-research.md) explains the candidate library decisions.
