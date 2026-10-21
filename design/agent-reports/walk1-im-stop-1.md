# walk1-im STOP 1: disabled buttons over AT-SPI (walk1 M-3)

Taken PROVISIONAL as recommended (option A); listed in FOLLOWUPS
`walk1-provisional-stops` for Brian.

## Question

The brief's remedy for M-3 is "accessible-enabled or Slint's equivalent".
That is already in place: every round button (`WizButton`, `IceButton`,
`TickBox`, `ModeTab`) binds `accessible-enabled: root.enabled`, and Slint
1.18.1 turns a false value into an AccessKit `disabled` flag
(i-slint-backend-winit 1.18.1 `accesskit.rs`, `build_node_without_children`:
`node.set_disabled()`). The row `walk1_m3_disabled_buttons_accessible_state`
passes on 926db85 for that reason.

The cause is one layer down. Slint's accessibility stack resolves
`accesskit_atspi_common` 0.19.1 (through accesskit_unix 0.22.1, under the
`slint =1.18.1` pin, G-1). Its `NodeWrapper::state` gives AT-SPI `Enabled |
Sensitive` to every node whose role has no read-only state, disabled or not:

```rust
if state.is_read_only_supported() && state.is_read_only_or_disabled() {
    atspi_state.insert(State::ReadOnly);
} else {
    atspi_state.insert(State::Enabled | State::Sensitive);
}
```

`is_read_only_supported` is true for text inputs, checkboxes, radio buttons,
sliders and the like, and false for `Button` and `Tab`. So a disabled text
field reports not-enabled (the walk saw this) and a disabled button reports
enabled. Upstream fixed it by 0.21.0 (`src/node.rs`):

```rust
if !state.is_disabled() {
    if state.is_read_only_supported() && state.is_read_only() {
        atspi_state.insert(State::ReadOnly);
    } else {
        atspi_state.insert(State::Enabled | State::Sensitive);
    }
}
```

No 0.19.x release has it (0.19.1 is the last 0.19), and 0.20 or later needs a
newer accesskit_unix, so a newer Slint. The spec does not decide how to get a
fix past the pin.

## Spec

§5.5: "full keyboard operation with a visible focus ring; real buttons,
inputs and labels; screen-reader names for every icon-only control." Nothing
on dependency patches; the framework addendum G-1 pins `slint =1.18.1`.

## Options

- **A (recommended, built).** Patch `accesskit_atspi_common` in the
  workspace: `third_party/accesskit_atspi_common/` is the crates.io 0.19.1
  source (its `.crate` sha256 `023da0e5…d636`, the `Cargo.lock` checksum;
  `src/` byte-identical to it) with that one hunk from 0.21.0, wired by
  `[patch.crates-io]` in the root `Cargo.toml` and excluded from the
  workspace members. Linux only (the crate is not built for Windows).
  `tests/atspi_state.rs` (`walk1_m3_atspi_disabled_button_state`) drives the
  crate's own `Adapter` with a disabled and an enabled `Button` and `Tab`
  and asserts the AT-SPI states. Cost: 5 source files of a third-party crate
  in the repo, dropped at the Slint upgrade that brings 0.21 or later.
  Side effect, as upstream: a disabled text field no longer reports
  `ReadOnly` either (it still reports neither `Enabled` nor `Sensitive`).
- **B.** No patch. Keep the Slint-level row, record the AT-SPI defect as a
  FOLLOWUPS item closed by a Slint upgrade. M-3 stays visible to a screen
  reader until then (a disabled button announced as available; pressing it
  does nothing, so it fails closed).
- **C.** Upgrade Slint. Out of this PR's scope (G-1 pin, every golden and
  row re-baselined).

## Recommendation

A. It is the only way the walk's symptom goes before a Slint upgrade, the
hunk is upstream's own, and the copy is checkable against the registry crate
in one command:

```
diff -r ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/accesskit_atspi_common-0.19.1/src \
        third_party/accesskit_atspi_common/src
```

(run in this build: the only difference is the hunk above). Reverting A is
the third_party directory, the `[patch]` lines and `Cargo.lock`.
