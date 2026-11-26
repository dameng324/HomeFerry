# 0047 Xiaomi QR long polling on NAS

**Status** Implemented

**Legacy record** 0047. Original status `Completed`.

The NAS reported Xiaomi QR polling denial about 39 seconds after each of two sign-in attempts. A disposable, unscanned QR challenge reproduced upstream HTTP 403 under repeated eight-second requests. A separate unscanned request remained pending through 48 seconds on the same NAS. The evidence supports keeping the provider connection open across dashboard polls. It does not establish why Xiaomi rejected the original signed-in attempts.

## Design

Keep a single upstream request for the active challenge, bounded by the remaining QR lifetime. Return an authorizing status after eight seconds while the upstream request continues. Reuse its result during later dashboard polls. Release the request when the challenge is replaced or cleared. Keep the original browser-cookie check and the global account operation guard for dashboard requests and state changes.

Log the upstream step and HTTP status or numeric provider code for explicit rejection. Show a QR-specific denial or verification message. Preserve Xiaomi verification, destination restrictions and rate-limit handling.

## Source comparison

Miot Auto at `8ac4df7005aefb6a92ae5f66f53fa56e2e548c16` uses the password-based Xiaomi service login, passes additional verification through its own flow, and distinguishes STS rejection after login. The previously reviewed MIT `mihome-pc-unofficial` revision `c0a0ab5e6bafd73829c1cc7d06052448802dcbf2` uses the same QR endpoint with a 55-second per-request wait. HomeFerry implements its own poll lifecycle and retains QR approval. [Miot Auto account flow](https://github.com/al-one/hass-xiaomi-miot/blob/8ac4df7005aefb6a92ae5f66f53fa56e2e548c16/custom_components/xiaomi_miot/core/xiaomi_cloud.py#L597) · [QR reference](https://github.com/shallow-seek-nothing/mihome-pc-unofficial/blob/c0a0ab5e6bafd73829c1cc7d06052448802dcbf2/mihome_pc/xiaomi/auth.py#L210)

## Acceptance

- A delayed mock poll spans multiple dashboard requests while the upstream connection count stays at one. Its eventual approval is saved only for the initiating browser.
- A rejected mock poll returns a QR-specific error without exposing credentials, URLs or raw provider replies.
- Build `0.1.5-preview.1` on the `fnos` Docker context with the display-only `HOMEFERRY_BUILD_VERSION` build argument. Verify its version in a disposable container before tagging it as `latest` in the NAS image store. The running deployment is handled separately by its operator.

## Verification

Formatting, strict Clippy, 55 Rust tests, 10 frontend tests and production builds passed. The delayed approval fixture used one upstream connection across dashboard requests and preserved browser ownership. The same fixture checked that a rejected upstream request did not relay its body. The `fnos` engine built the preview and an isolated container reported `0.1.5-preview.1` from its status endpoint and logs. The NAS operator accepted the preview after retesting the QR sign-in flow.
