# README showcase, UI localization and product positioning

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## Problem and scope

The repository presentation currently has language and discovery gaps for prospective open-source users:
1. [README.md](../../../README.md) and all [current contracts](../../current/README.md) are written in English, whereas the embedded dashboard in [web/src/main.tsx](../../../web/src/main.tsx) uses hardcoded Simplified Chinese labels (such as `总览`, `设备`, `连接设置`), causing navigation names in documentation (such as **Connections** and **Devices**) not to match what users see on screen.
2. The README lacks visual screenshots or walkthrough media showing the QR onboarding flow, device cards, and paired Apple Home accessories.
3. Prospective users evaluating alternatives have no concise explanation of how HomeFerry differs from Home Assistant (`xiaomi_miot`) or Homebridge, what its non-goals are, and how it protects account credentials and local privacy.

This feature aligns documentation language, UI localization, visual showcase assets, and product positioning. Translating the internal `spec/` documents into Chinese is out of scope. [Dashboard contract](../../current/dashboard.md)

## Requirements

1. **Dashboard internationalization (i18n)**: Extract hardcoded UI strings across `web/src/` into a lightweight localization dictionary supporting English (`en`) and Simplified Chinese (`zh-CN`), selectable in the UI or defaulting from browser locale (`navigator.language`) with persisted preference. Ensure navigation, setup wizard, diagnostic messages, and capability labels match the documented terms in each language.
2. **Bilingual README entry point**: Keep [README.md](../../../README.md) in English as the primary entry point and provide a synchronized `README.zh-CN.md` linked at the top of both files, matching the verified quick start and device support scope.
3. **Visual showcase**: Add sanitized screenshots or animated walkthroughs (using synthetic or redacted device names/IDs with no real credentials or setup codes) demonstrating Xiaomi QR login, the room-grouped device dashboard with Apple Home preview, and Apple Home pairing/control.
4. **Positioning, non-goals, and security summary**: Add a concise comparison section explaining HomeFerry's target niche (single binary, zero external database, low memory footprint, guided UI, native HAP) versus general-purpose platforms (Home Assistant / Homebridge), clearly list current non-goals (Matter, camera video streaming, multi-ecosystem plugins), and highlight the existing security/privacy guarantees (loopback-by-default dashboard, redacted logs, public-only MIoT spec fetches, MIT source boundary).

## Open decisions

- Decide whether to introduce a minimal typed translation table without external runtime dependencies (to keep `web/dist` small) or use an i18n library.
- Decide whether error strings returned by the Rust backend (or mapped via error codes in `web/src/api.ts`) also need structured codes so both English and Chinese UIs render consistent localized messages.
- Confirm which sanitized dashboard views and Apple Home screenshots best represent the v0.1.x experience without leaking real household data.

## Acceptance criteria

- Switching the dashboard between English and Simplified Chinese updates all navigation, setup wizard, device control, and diagnostic UI text cleanly without layout overflow.
- `README.md` navigation labels match the English UI, and `README.zh-CN.md` navigation labels match the Chinese UI.
- All showcase images committed to the repository contain zero real tokens, QR codes, IP addresses, or personal household names, and render in GitHub Markdown.
- Existing `npm test --prefix web` and `npm run build --prefix web` pass with added i18n coverage tests.

## Verification

Pending review and implementation.
