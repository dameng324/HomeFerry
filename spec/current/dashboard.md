# Web Dashboard

The React, TypeScript, Vite and Tailwind frontend is in `web/`. Build it on native Windows with Node.js 22.12 or newer, then start the Rust service. A Cargo release build embeds the generated assets; the executable does not need Node.js, WSL, Docker or the `web/dist` folder at runtime.

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

Open `http://127.0.0.1:8080/` and choose **Connections** to start QR sign-in. Use the configured `HOMEFERRY_PORT` if different. A Rust-only build without generated web assets serves a setup message at `/` and retains the diagnostic APIs. [Account authorization](authentication.md)

## Live account readiness

The Windows acceptance instance completed Xiaomi QR sign-in, loaded device inventory, and paired with an iPhone. A Windows host and iPhone must share a trusted private network for mDNS. For failures, record the displayed diagnostic ID and consult the local logs. [Diagnostics](diagnostics.md)

## First bridge setup

The overview guides the operator through Xiaomi authorization, a verified device selection, publication, and Apple Home pairing. QR approval starts an inventory refresh. The overview derives its next action from the active account, current inventory, saved selections and bridge status, including after a page reload. It recommends a verified device and requires the operator to confirm the selection. The existing device list remains available for another choice.

Once a selected device is published, the overview shows the pairing QR for an unpaired, advertising bridge. For an existing pairing it shows whether a verified controller has read the current catalog, then asks the operator to check the accessory in Apple Home. Use a second screen to display the QR when the pairing device is the operator's phone. [Setup feature](../features/2026-11-26-first-bridge-setup/spec.md)

## Device browsing

The Devices page groups the snapshot by Xiaomi home and room. Each card uses the device name as its heading. Model identifiers remain available in search and device details. Offline cards are informational and show an Offline label. They offer no card actions or state polling. Devices with unknown connectivity show an Unknown label and retain their available controls. Devices with a verified HomeKit projection use an upper-right plus or minus toggle for bridge selection. The toggle tooltip lists the projected HomeKit features. A small publication indicator appears when the live bridge publishes the device. A device appears in each of its rooms, with one selection shared by its rows. Overall totals count each device once. Devices with only a home placement appear under **Unassigned room**. Devices with no home appear under **Directly shared** or **Unassigned home** in the all-homes view. Search by name, model or ID and combine it with the home and selected-only filters.

## Device controls

Supported switch, light and air conditioner cards have a quick power control. Relays use a sliding switch. Lights use a borderless bulb toggle with color-coded power and an accessible state. The lit icon uses the observed color temperature for tint and brightness for intensity. When an observation is missing, its visual parameter uses a default. Clicking the rest of the card opens the device dialog. The quick control operates the first channel by service IID on a multi-channel device. Bridge selection remains an independent action. Open the dialog with the keyboard and close it with Escape or its close button.

Switch dialogs show relay power, channel names and declared modes. Light dialogs show power and any supported brightness, color temperature and mode. Brightness uses percent and color temperature uses Kelvin. A slider changes the draft value, and **Apply** sends one write. Read-only levels appear as readouts.

The M1 Super airer dialog has light power and up, down and pause commands. The Viomi V1 bath heater dialog has light power. Both cards have a quick light toggle. [Airer capabilities](xiaomi/0000A00D-airer.md) · [Bath heater capabilities](xiaomi/0000A028-bath-heater.md)

The dashboard uses the device's native MIoT ranges and steps for temperature and light adjustments. [HomeKit range mapping](xiaomi-homekit.md#commands-and-state)

The air conditioner dialog puts the setpoint in the center, with step buttons and an **Apply temperature** action. Room temperature and humidity appear when declared. The mode buttons show Off and the model's native operating modes, which can include Cool, Heat, Dry, Fan and Auto. The Off button writes Boolean power even on models that also declare an Off mode code. Selecting a mode powers on the unit first when necessary. Fan speed and each swing axis appear when the model declares them. The dialog rereads the provider state after a write so it can show the result of partial success. [Air conditioner capabilities](xiaomi/0000A004-air-conditioner.md)

A power change on either the card or the dialog holds the requested state after the provider acknowledges the command. The control remains busy while up to four targeted reads confirm the state. On timeout it shows the latest readable state, or unknown if no read succeeded, and reports the unconfirmed change. Only a `409` busy response can trigger a write retry.

The dashboard refreshes power and readings for up to 24 visible device cards in one request. The AQ2 shows door or window state. T1 and T9 show temperature and humidity. Xiaomi 03 shows occupancy and illuminance. P8 shows power, native fan level and horizontal swing. M2 shows power, native mode, PM2.5, filter life, temperature and humidity. Open any of these cards to continue polling its readings in the detail dialog. Missing readings are shown individually. The dashboard presents native values, including zero lux and temperatures below zero.

Aqara curtain cards show position and movement. The dialog adds the target opening, endpoint buttons, a `0–100%` slider with an explicit Apply button, and Pause. Position and movement are independent of the target. Pause sends the model's declared motor enum value.

Appliance cards show selected model-specific readouts. Their dialogs show available readouts, settings and commands. The [appliance model registry](../../web/src/appliance-models.json) records exact MIoT revisions for fans, purifiers, vacuums, TV and speakers, laundry and kitchen appliances, camera settings and other devices. The server validates the modeled fields and commands against the public instance specification. An acknowledged setting is followed by targeted readback. Momentary commands report acknowledgement and refresh the displayed state. Dashboard access is independent of HomeKit selection.

The protected Aqara outlet is excluded. Event-only buttons need an authorized event transport. Video streaming needs a separate integration. The walking pad publishes readings and a stop button.

The QR account session uses HTTP polling for these reads. Provider event subscriptions require a separate verified source. [Xiaomi property event feasibility](../features/2026-11-26-xiaomi-property-event-feasibility/spec.md) An unavailable power value disables the toggle until a current value is read. The dialog can refresh all of its channel values. Device control uses the active Xiaomi account and inventory and works with the bridge disabled or with a device outside its selection.

## Dashboard login

A LAN bind requires administrator credentials. Enable login on loopback by setting the same username and password. The welcome page stores the username and a random session token in browser `localStorage`. The session survives page reloads and browser restarts during the same service run. The server keeps up to 16 sessions for 30 days in memory. Exiting the dashboard session revokes the current token and clears browser storage. Restarting the service clears its sessions. [NAS dashboard access](deployment.md#nas-dashboard-access)

## HTTP contract

- With administrator login enabled, `POST /api/management/login` accepts `{ "user": "…", "password": "…" }` and returns `{ "token": "…" }`. Send `Authorization: Bearer <token>` to use the management APIs. `POST /api/management/logout` revokes the current token. Missing, expired or revoked tokens on protected routes return `401` with a Bearer challenge. The welcome page and embedded static assets are public.

- `GET /` loads the dashboard. Static assets are embedded and served from `/ui-assets/`. `GET /api/management/status` reports service version and HAP address, mode, pairing flag, published accessory count, published device IDs, current revision and the last revision served to a paired controller in this process when active. No setup codes, tokens or provider URLs are returned.
- `POST /api/management/hap/setup-qr` returns a no-store `image/png` for the unpaired advertised bridge. The exact local Host and Origin are required. The Connections page displays the image on request and hides it when pairing completes.
- `POST /api/management/hap/refresh` increments the configuration revision for an advertised bridge. `POST /api/management/hap/reset-pairings` with `{ "confirm": true }` clears controller pairings and restores the setup QR when advertising is on. Both require the local Host and Origin.
- `GET /api/miot/inventory/selection` reports whether selection is available, selected IDs, selectable IDs, their `capabilities` and the limit. `POST` with `{ "id": "device-id", "selected": true }` requires a verified HomeKit projection and returns `204` on update. A missing specification returns `503`. A resolved unsupported entry returns `400`. A stored choice can always be removed within its inventory scope. Inventory configuration is required for both routes.
- `POST /api/miot/controls/power` accepts `{ "ids": ["device-id"] }` and returns the primary channel, channel count and power per supported switch, light or air conditioner. A valid observed `brightness` in percent or `color_temperature` in Kelvin is included for lights when available. Set `include_room_state` to `true` to also retrieve supported room device rows with a tagged `room_state` object or an `appliance` object with fields and commands. Unavailable property readings use `null`. `POST /api/miot/switches/power` retains the power-only contract for switches.
- `POST /api/miot/switches/state` and `POST /api/miot/lights/state` accept `{ "id": "device-id" }` and return `{ "channels": [...] }`. Each supported light level includes `min`, `max`, `step`, `writable` and `value`. A failed or missing property read yields `null` as its value.
- `POST /api/miot/switches/write` and `POST /api/miot/lights/write` accept `{ "id": "device-id", "siid": 2, "field": "power", "value": true }`. Use `field: "mode"` with a declared numeric mode value when writable. For lights, writable `brightness` and `color_temperature` fields accept numeric values within the spec's range and on its step. The server returns `204` after a matching provider acknowledgement, `409` when busy, and `422` for an unsupported channel or value. Device control requests require the exact local Host and Origin.
- `POST /api/miot/airers/{state,write}` and `POST /api/miot/bath-heaters/{state,write}` use the shared device envelopes with the light service IID. Airer state includes `lift: true` for the supported motor. Send `field: "lift"` with `"up"`, `"down"` or `"pause"` to execute a motor command.
- `POST /api/miot/air-conditioners/state` uses the same request and channel envelope. The channel's `climate` object supplies `target` with the setpoint range, step, write access and value in Celsius. It also supplies `fan` with enumerated choices and `vertical_swing` and `horizontal_swing` with Boolean state and write access. Ambient `temperature` and `humidity` are omitted when unsupported and `null` when a supported reading is unavailable.
- `POST /api/miot/air-conditioners/write` uses the same write envelope and the main channel `siid`. `power`, `vertical_swing` and `horizontal_swing` accept Boolean values. `mode` and `fan` accept codes declared by the model. `target_temperature` accepts an in-range value on the declared Celsius step. For a mode write, the server verifies power and acknowledges any required power-on before writing the mode.
- `POST /api/miot/appliances/write` accepts `{ "id": "device-id", "operation": "set", "field": "target", "value": 50 }` or `{ "id": "device-id", "operation": "command", "command": "pause" }`. It resolves the inventory model and accepts only fields or commands declared for that model. A matching provider acknowledgement returns `204`. Commands can use a write-only property with a named enum member or a zero-argument MIoT action.
- The dashboard starts, displays and polls a browser-bound QR challenge using `/api/miot/auth/qr/`.
- Management routes require the configured Host. Mutations also require the exact Origin for that address and port.
