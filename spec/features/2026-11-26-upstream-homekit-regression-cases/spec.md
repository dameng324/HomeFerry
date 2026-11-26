# 0021 Upstream HomeKit regression cases

**Status** Implemented

**Legacy record** 0021. Original status `Completed`.

## Scope

Port compatible test scenarios from `hap-rs`, `homecore-hap`, `hap-transport`, `hap-model`, HAP-python and Home Assistant HomeKit into the Rust CI suite. Use synthetic fixtures and independent controller clients. Record each case's source and how it maps to HomeFerry. Cases for HA-only infrastructure and unsupported services are outside the bridge's current feature set.

## Ported cases and provenance

| Source revision | Upstream cases | HomeFerry coverage |
| --- | --- | --- |
| [`hap-rs` `acf45bd`](https://github.com/ewilken/hap-rs/tree/acf45bdb00e23c81b67b3d5116c113335dc83f16/src) | `test_aid_cache_storage`, `test_pairing_storage`, `test_json_serialization` | Keep allocated AIDs through removal, reordering and reopen. Verify pairing persistence and characteristic metadata via the local controller. |
| [`homecore-hap` 0.1.0-alpha.0](https://docs.rs/crate/homecore-hap/0.1.0-alpha.0/source/src/server.rs) | `unauthenticated_accessory_request_is_gated`, `pair_setup_m1_returns_real_srp_challenge` | Gate all affected HTTP routes and verify the SRP salt, public key and response state. |
| [`hap-transport` 1.3.1](https://docs.rs/crate/hap-transport/1.3.1/source/tests/) | `record_vectors.rs`, `http_codec.rs`, `discovery_txt.rs` | Check an independently generated frame, fragmented requests and consecutive requests, and the advertised pairing flag, revision and setup hash. |
| [`hap-model` 1.2.0](https://docs.rs/crate/hap-model/1.2.0/source/tests/) | `database.rs`, `accessories.rs`, `characteristics.rs` | Parse the actual accessory graph and verify unique AIDs and IIDs, primary services and per-item read and write results. |
| [HAP-python `9b4f079`](https://github.com/ikalchev/HAP-python/tree/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/tests) | Subscription permission, fragmented input and idle lifecycle tests | Verify `-70406` and mixed results and exercise event subscriptions across idleness and reconnect. |
| [Home Assistant `65ad08e`](https://github.com/home-assistant/core/tree/65ad08efb8c9f567ae606d58f2e07dc40e9fc264/tests/components/homekit) | `test_aid_generation`, `test_no_aid_collision`, `test_iid_generation_and_restore`, bridge add and removal tests | Exercise allocation and database restore and compare live device identities after catalog changes. |
| [Home Assistant `65ad08e`](https://github.com/home-assistant/core/tree/65ad08efb8c9f567ae606d58f2e07dc40e9fc264/tests/components/homekit) | `test_outlet_set_state`, `test_switch_set_state`, `test_temperature`, `test_humidity`, `test_light_set_brightness_and_color_temp`, `test_windowcovering_set_cover_position`, thermostat mode and setpoint cases | Exercise supported mappings using a synthetic signed Xiaomi backend. Check grouped commands, valid values, direction, setpoint quantization, rejected writes and events. |

The cases use HomeFerry's Rust fixtures and an independent HAP controller wherever a network connection is relevant. The HAP frame vector uses Python cryptography to generate the expected bytes from an application-controlled key and message. These adaptations use the upstream scenarios with original Rust test code.

## Acceptance

The 32 Rust tests and two frontend tests passed on Windows, along with strict Clippy and the locked release build. The existing Windows and Linux CI matrix runs the ported tests through `cargo test --locked --workspace`. The release also passed an independent `aiohomekit` LAN check for discovery, pairing, read and write, persisted identity and encrypted reconnect. The port uncovered and covered two additional fixes for notifications on non-notifiable characteristics and grouped light commands.
