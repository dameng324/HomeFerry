# Windows Web Dashboard

The React, TypeScript, Vite and Tailwind frontend is in `web/`. Build it on native Windows with Node.js 22.12 or newer, then start the Rust service. A Cargo release build embeds the generated assets; the executable does not need Node.js, WSL, Docker or the `web/dist` folder at runtime.

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

Open `http://127.0.0.1:8080/` and choose **Connections** to start QR sign-in. Use the configured `HOMEFERRY_PORT` if different. A Rust-only build without generated web assets serves a setup message at `/` and retains the diagnostic APIs. [Account authorization](authentication.md)

## Live account readiness

The Windows acceptance instance completed Xiaomi QR sign-in, loaded device inventory, and paired with an iPhone. A Windows host and iPhone must share a trusted private network for mDNS. Management remains on loopback. For failures, record the displayed diagnostic ID and consult the local logs. [Diagnostics](diagnostics.md)

## Device browsing

The Devices page groups the snapshot by Xiaomi home and room. Each room has a grid of device cards with online status and a bridge selection action. Selected cards show whether the live bridge has published the device. A device appears in each of its rooms, with one selection shared by its rows. Overall totals count each device once. Devices with only a home placement appear under **Unassigned room**. Devices with no home appear under **Directly shared** or **Unassigned home** in the all-homes view. Search by name, model or ID and combine it with the home and selected-only filters.

## Device controls

Supported switch and light cards have a quick power button. Clicking the rest of the card opens the device dialog. The quick button operates the first channel by service IID on a multi-channel device. Bridge selection remains an independent action. Open the dialog with the keyboard and close it with Escape or its close button.

Switch dialogs show relay power, channel names and declared modes. Light dialogs show power and any supported brightness, color temperature and mode. Brightness uses percent and color temperature uses Kelvin. A slider changes the draft value, and **Apply** sends one write. Read-only levels appear as readouts.

The dashboard refreshes power for up to 24 visible switch and light cards in one request. An unavailable power value disables the toggle until a current value is read. The dialog can refresh all of its channel values. Device control uses the active Xiaomi account and inventory and works with the bridge disabled or with a device outside its selection.

## HTTP contract

- `GET /` loads the dashboard. Static assets are embedded and served from `/ui-assets/`. `GET /api/management/status` reports service version and HAP address, mode, pairing flag, published accessory count, published device IDs, current revision and the last revision served to a paired controller in this process when active. No setup codes, tokens or provider URLs are returned.
- `POST /api/management/hap/setup-qr` returns a no-store `image/png` for the unpaired advertised bridge. The exact local Host and Origin are required. The Connections page displays the image on request and hides it when pairing completes.
- `POST /api/management/hap/refresh` increments the configuration revision for an advertised bridge. `POST /api/management/hap/reset-pairings` with `{ "confirm": true }` clears controller pairings and restores the setup QR when advertising is on. Both require the local Host and Origin.
- `GET /api/miot/inventory/selection` reports whether selection is available, selected IDs, selectable IDs and the limit. `POST` with `{ "id": "device-id", "selected": true }` updates existing selection and returns `204`. Inventory configuration is required for both routes.
- `POST /api/miot/controls/power` accepts `{ "ids": ["device-id"] }` and returns the primary channel, channel count and power per supported switch or light. `POST /api/miot/switches/power` has the same contract for switches.
- `POST /api/miot/switches/state` and `POST /api/miot/lights/state` accept `{ "id": "device-id" }` and return `{ "channels": [...] }`. Each supported light level includes `min`, `max`, `step`, `writable` and `value`. A failed or missing property read yields `null` as its value.
- `POST /api/miot/switches/write` and `POST /api/miot/lights/write` accept `{ "id": "device-id", "siid": 2, "field": "power", "value": true }`. Use `field: "mode"` with a declared numeric mode value when writable. For lights, writable `brightness` and `color_temperature` fields accept numeric values within the spec's range and on its step. The server returns `204` after a matching provider acknowledgement, `409` when busy, and `422` for an unsupported channel or value. Device control requests require the exact local Host and Origin.
- The dashboard starts, displays and polls a browser-bound QR challenge using `/api/miot/auth/qr/`.
- Management routes require the local Host. Account and inventory mutations also require the exact local Origin. This UI is for the local operator.
