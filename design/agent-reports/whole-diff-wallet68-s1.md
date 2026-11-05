# Whole-diff review: wallet#68 (mr-codec d954848b bump), slice 1

Reviewer: Opus, medium effort. Target `deps/mr-codec-d954848b` head 0d69e8a5, diff 8f9e3c49..0d69e8a5.
Scratch: `/scratch/cache/whole-diff-wallet68/s1/`. First review round (no previous fix commit).

## Findings (appended as found)

### Probes run (all on head 0d69e8a5, scratch copy `/scratch/cache/whole-diff-wallet68/s1/wt`)

- **Real signet Mints through the model** (`CreateModel` + the real `api::create` behind the test
  `Recorder`, `mint_at`), probe `s1_probe` appended to the scratch copy of
  `crates/refugium-view/tests/create_round.rs`; log `s1/probe1.log`. Five cases:
  `owner-heir` example and `classic` (17 slots) at TIP 324,700 / 1,790,985,704; example at
  height 100 / 2026 time; classic at height 100 / 2021-06-01; example at height 975,000.
  - Set-end rows: mr prints `warning: slot 0 ends at epoch 9,488 (height 499,949,280, estimated
    after the year 9999)` (example) and `warning: slots 0-16 end at epoch 9,488 (...)` (classic).
    `is_set_end` is true for each, and neither line is in `MintedView::warnings`; each is in the
    panel (amber Warning mark). The filter follows mr.
  - Heir date: the Minted "Who can spend" line reads `Your heir: from block 1,260,000, estimated
    between 2043-08-25 and 2045-06-04 (Heir)`; mr's own panel for the same Mint prints
    `deadline: height 1,260,000 (estimated between 2043-08-25 and 2045-06-04)` and the kit's
    `@1 from height 1,260,000 (estimated between 2043-08-25 and 2045-06-04)`. Same band, same
    tip, so no second date for one block. Same agreement at 975,000 (2031-11-26 … 2032-06-11) and
    at the 2021 tip (2044-03-03 … 2046-07-26).
  - Δ: the panel prints `delta: 52,560 blocks` / `1 epoch ≈ 347 … 383 days`, which is exactly
    the tail of `fixtures/wizard.rs` `epoch_step_line()`.
  - Late unlock (`accept_late_unlock` never set): height 100 at 2026 time is Refused with
    `mr: paths that open in 2046 or later, by the earliest estimate:`, `why: …`,
    `override: --accept-late-unlock`, the two tip warnings above it, generic lead "mr refused to
    mint this card." and §4.1.1's reason. It fails closed. The holder cannot pass the flag the panel
    names; this is the never-set pattern of the filed Minor `create-accept-late-unlock-consent`
    (not re-reported). Create is signet-only (`create/run.rs:17`), so a regtest node never reaches
    this path through the wallet. At a real signet tip the preset clears 2046 by about 2 years.
- **Seat-binding parsers** (`create/refusal.rs` lead rows, `create/kits.rs` headers): every
  mr phrase they key on (`not at this seat's path `, `equal master fingerprints need one letter,
  not `, ` hold one seed`, ` are two different seeds with letter `, ` lists seed `, `which no seat
  of this card uses`, `kit {} ({}):`, `  ms1 plates: `, `  mk1 plates: `) is present in mr-codec
  src at both eddde265 and d954848b with the same count. mr's new `executor` role prints as
  `executor`, which `kits.rs:85` would drop. But the wallet only ever sends `helper`, which is
  the filed Minor `create-executor-role-without-letters`. Send's `any_time_parts` (`; ` split,
  ` any time` suffix): no `any time` text changed in the mr-codec src diff.
- **CI jobs the build did not run:** regtest on Core 31.1, 16 rows run, 16 passed
  (`s1/regtest31.log`); Core 26.0, 3 rows run, 3 passed (`s1/regtest26.log`). These are the
  exact `scripts/regtest.sh` nextest invocations with my own target dir. I did not run xvfb,
  nix, Windows-gnu clippy or deny.sh.
- **Goldens:** looked at `dashboard-overview-signet-full-narrow@1x.png` (status pills "Funded",
  "Empty", "Refresh soon" all inside their cards, three-line bands) and
  `dashboard-overview-regtest-no-node@1x.png` (band plus "(estimated, no node)" fits). The
  360 px strip holds at the narrow golden.
- **Deviations judged:** (1) the card-id swap only in `mr_api_smoke.rs`, with `support::CARD`
  kept. This is what mr itself does at d954848b: `mr-codec/tests/api.rs:1863/1869` and
  `mr-cli/tests/api_parity.rs:16/22` keep the old `CARD` for verify/restore and pin the new
  minted string separately. An old card still restores, since it carries its own Δ. Accepted.
  (2) The `TIP_100` split: the refugium-view `TIP_W1/W2` stay for the step-3 path call at the
  session tip, and `TIP_100_W1/W2` cover Mints at TIP_100. The probe's classic@h100-2021 warnings
  are byte-equal to `TIP_100_W1/W2`. Accepted.

### Critical / Important

None. The one question is answered **yes** on every path I could reach through the model/API
layer. The wallet shows mr's band verbatim, and at the Mint's tip it is the same band mr's panel
and kit print. Δ comes from `guard::SUGGESTED_DELTA_BLOCKS`/`delta_duration`. Set-end rows are
kept out of the warnings list and stay in the panel. The epoch tags sit inside the card at the
narrow golden. `grown` and `accept_late_unlock` stay at their defaults on every Create request,
`create_request_fields_exhaustive` asserts that, and the only effect (the late-unlock refusal)
fails closed.

### Minor

- **M-1** `crates/mr-gui/tests/round_screens.rs:7515` (`create_minted_section_on_screen`): half
  of the "set-end line shown outside the details" guard can no longer fail. It looks for
  `contains("warning: slot 0 ends at epoch 7,610")`, but at d954848b this Mint prints
  `warning: slot 0 ends at epoch 9,488 (height 499,949,280, …)` (probe log line 210). The
  `get_warnings` row-count half still catches the model path, and the sibling test at L7774 uses a
  number-free prefix. Fix: `.any(|t| t.text.contains("warning: slot 0 ends at epoch "))`. I ran
  that edit on the scratch copy with `cargo nextest run --locked -p mr-gui --test round_screens
  -E 'test(=create_minted_section_on_screen)'`; result below.
- **M-2** `design/SPEC_ui_refugium_wallet.md:4886-4888`: the set-end example is now a quote that no
  mr ever printed. It is labelled "`guard.rs` L2495-2560 at 922027fe" and given as "warning: slot 0 ends at
  epoch 7,610 (height 499,988,960, estimated after the year 9999)". 922027fe printed "≈ after the
  year 9999", and d954848b prints epoch 9,488 / height 499,949,280. Fix: cite d954848b
  (`guard.rs` `set_end_warning`, L2647) and paste the probe's lines: "warning: slot 0 ends at
  epoch 9,488 (height 499,949,280, estimated after the year 9999)" and "warning: slots 0-16 end
  at epoch 9,488 (…)". The same stale epoch/height is in the test constant `SET_END`
  (`crates/refugium-view/tests/create_round.rs:1535-1536`) and the `minted_warnings_set_end`
  literals (L3691-3697). Those only feed constructed panels, so they are not wrong, just no
  longer mr's numbers.
- **M-3** Step 9's placeholder still says "about Mon YYYY" after §5.4 dropped that form:
  `design/SPEC_ui_refugium_wallet.md:4208`, `crates/refugium-view/src/wizard/texts.rs:44`
  (`FIRST_ADDRESS_LIMITS`), `fixtures/wizard.rs:566` (the `fill` key) and the doc at
  `fixtures/wizard.rs:92`. The filled text is correct: "before block 1,260,000 (estimated between
  … and …)". But the spec template names a date form the wallet no longer prints. Ruling Q3 listed
  L4108/L4424/L4860 and missed this one. Fix: in all four places, "block H (about Mon YYYY)" ->
  "block H (estimated between <e> and <l>)". Change the spec, the const and the `fill` key
  together, since `fill` matches the literal.
- **M-4** `crates/refugium-view/src/dashboard/fixtures.rs:566`: the stand-in "Stand-in for mr's
  words: @1 can spend from block 98,200, about Mar 2026" now imitates a date form that neither mr
  nor the wallet prints. Fix: word it with `format::when(98_200, …)` or "estimated between …".

### Nit

- **N-1** `dashboard/format.rs:103`: with no node a date reads "estimated between A and B
  (estimated, no node)", so "estimated" appears twice. The label is UI §4.2's; record it for the
  next wording pass.
- **N-2** `dashboard/mod.rs:670` (103 chars) and `format.rs:110` (106 chars): doc comment lines run past the
  wrapped width ("estimated between 2025-10-28 and 2025-11-04`. A height the tip has reached reads
  …").
- **N-3** CHANGELOG records only the pin. The holder-visible changes (date band in place of
  "about Mon YYYY", default Δ 52,560, the 2046 refusal) have no line.

M-1 fix result: with the edit, `create_minted_section_on_screen` passes (1 run, 1 passed;
`s1/fix7515.log`). The guard then matches the line mr prints, so it can fail again.

### Not covered

xvfb, nix, Windows-gnu clippy and deny.sh jobs (not run). Mutation survivors and tests-can-fail
are slice 2's. The dashboard's epoch columns and banners are fixture data (CLAUDE.md "Fixtures
versus real rounds"), so I checked them as pass-through of `tip::height_when` and against the
goldens, not against a real kit.

Critical 0 / Important 0 / Minor 4 / Nit 3
C / I / M / N: 0 / 0 / 4 / 3
