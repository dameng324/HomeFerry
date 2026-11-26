# 0022 Community HAP regression tests

**Status** Implemented

**Legacy record** 0022. Original status `Completed`.

## Scope

Port additional cases from pinned community HAP test suites. Run the cases against HomeFerry's loopback server with a test controller and temporary state. Keep the upstream assertions that apply to HomeFerry's published graph and protocol.

| Community source | Upstream cases | HomeFerry coverage |
| --- | --- | --- |
| [HAP-NodeJS `7ba6913` HAPServer.spec.ts](https://github.com/homebridge/HAP-NodeJS/blob/7ba691320f2da247d91aa5db7e41484d933b91ad/src/lib/HAPServer.spec.ts) | `reject pair-setup after already paired`, `m1 reset prevention`, `GET /characteristics aid.iid format validation` | Reject overlapping setup on one connection, allow a new connection to start after teardown, retain the paired administrator, and return HAP Invalid Value for malformed ID lists. |
| [HAP-NodeJS `7ba6913` Accessory.spec.ts](https://github.com/homebridge/HAP-NodeJS/blob/7ba691320f2da247d91aa5db7e41484d933b91ad/src/lib/Accessory.spec.ts) | `update pairing`, `update permission with non-matching public key`, `enabling and disabling event notifications` | Change the existing controller's permissions with the same key, refuse key replacement, and check event registration and cancellation over encrypted HAP. |
| [HAP-NodeJS `7ba6913` eventedhttp.spec.ts](https://github.com/homebridge/HAP-NodeJS/blob/7ba691320f2da247d91aa5db7e41484d933b91ad/src/lib/util/eventedhttp.spec.ts) | `ensure connection handling respects nature of unpair` | Finish the initiating connection's encrypted response and close every connection for the revoked pairing. |
| [brutella/hap `bc03ca6` server_test.go](https://github.com/brutella/hap/blob/bc03ca629d44dd58570c2979843f9f677818e31c/server_test.go) | `TestGetValueRequestPartialFailure` | On one read of two values, retain the successful row and its value when the other property is unavailable. |
| [HAP-python `9b4f079` test_hap_protocol.py](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/tests/test_hap_protocol.py) | `test_explicit_close` | Finish the response and close the socket when the client sends `Connection: close`. |

## Verification

The new loopback tests reproduced two discrepancies. A malformed characteristic ID returned an empty HTTP 400 response, and a request with `Connection: close` left the socket open. The fixes return HAP status `-70410` for malformed IDs and flush the response before closing the connection.

Native Windows formatting, strict Clippy, all 38 Rust tests and the locked release build passed. The Go case extends the signed-session fixture's end-to-end read assertions. An isolated Windows run with `aiohomekit` verified discovery, pairing, switch reads and writes, and encrypted reconnection after restart. The existing Windows and Linux CI matrix executes the Rust suite. The ports use original Rust fixtures and assertions derived from the cited community cases.
