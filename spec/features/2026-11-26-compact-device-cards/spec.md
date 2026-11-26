# 0041 Compact dashboard device cards

**Status** Implemented

**Legacy record** 0041. Original status `Completed`.

Move device names into card headings and keep model identifiers in search and details. Render devices marked offline as informational cards with an Offline label. Exclude those cards from interaction and state polling. Treat an unknown connection as unknown and retain available controls.

Use a compact bridge selection toggle in the upper-right corner. A notification dot indicates publication. Keep selection and publication distinguishable and provide accessible labels. Use a borderless, color-coded bulb for lamp power in cards and dialogs. Keep an accessible power label and busy state.

## Acceptance

Verify offline, unknown, selected, and published card states. Exercise the keyboard and independent card actions with synthetic UI data. Run the Windows checks and deploy the rebuilt dashboard with rollback available.

## Verification

A synthetic Chromium run covered the offline poll exclusion, title and model visibility, unknown connection state, bridge toggle and publication indicator, icon-only lamp color and keyboard interaction. It verified that the bridge, power and details controls operated independently. Windows formatting, strict Clippy, 50 Rust tests, nine web tests and the production builds passed. The acceptance instance served the rebuilt assets and reported the existing pairing at revision `45`. A rollback executable and bridge database were retained.
