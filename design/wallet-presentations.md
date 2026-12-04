# Adapting the wallet appearance

A palette supplies colors. A design chooses the structure of the page. Either can change while a wallet is open. The choices live in application preferences and apply to each wallet opened in that application.

## Add a palette

Add a named WalletPalette to Palettes.choices in `crates/mr-gui/ui/palettes.slint`. Settings builds its controls from that list and persists the palette name. Keep existing names stable. The light flag selects artwork suitable for a light background. The original Paper and Midnight preferences still load.

## Add or replace a design

Register a stable choice in `crates/mr-gui/src/designs.rs`. Both Settings and the dashboard read that list. Compose the dashboard in DashboardPresentation in `ui/dashboard/presentations.slint` and define shared design properties in `ui/theme.slint`. SectionSurface in `ui/widgets.slint` controls how a section looks on wallet, transaction, creation, and plate screens. The existing detail and transaction components retain their callbacks when arranged in a different order.

Use GridBridge.rows for refuge order and wallet values. Identify wallets by their `(k, e)` keys. GridBridge.footer supplies the ordered union of displayed epochs and their totals. A missing wallet at an epoch has no entry. A wallet with zero funds has an entry and can be opened. Route opens through ShellBridge.open-wallet and reordering through GridBridge so keyboard, pointer, saved ordering, and read data agree.

The appearance_gallery example renders the actual Slint components for fixture wallets. Compare dashboard, wallet detail and Move Forward images against `design/interaction-studies/`, use the grid in `design/visual-concepts/folio-0.svg` for Paper Cards, and check both narrow and wide layouts after changing components.
