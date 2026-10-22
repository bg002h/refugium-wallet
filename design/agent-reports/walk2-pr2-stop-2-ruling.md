# walk-2 PR 2 build: STOP 2 ruling

Ruled by an Opus decision agent (high effort), under Brian's 2026-10-21 autonomy grant.
Inputs: `design/agent-reports/walk2-pr2-stop-2.md` (head f0412d9), the S4 GREEN candidate
(`refs/wip/walk2-pr2-s4-green`, 36d8e23; the same content as the worktree's uncommitted
diff), `design/PLAN_walk2_pr2.md` (S4, "Existing tests it contradicts", the witness rule,
"Implementer protocol"), spec §4.1.1 "Showing an `Outcome`", §5.2 "Type roles", §8.3,
D24-E19, D24-E23, D24-E32 (5), D24-E33, framework spec G-2, G-3 and G-18.

**Spec text needed: yes, for item 1 only.** Item 1 is the spec giving the holder a wrong
result: §5.2 puts mr's verbatim text in IBM Plex Mono, G-2/G-18 require every glyph from
the app's own faces, and no IBM Plex Mono release maps "Δ" (U+0394), which mr prints. The
three cannot all hold, so the fix is a new erratum item, D24-E33 (19), PROVISIONAL
owed-to-brian. Item 2 is a plan defect (a test the "Existing tests it contradicts" list
missed): no spec text.

## Machine checks run for this ruling

All ran in throwaway worktrees under `/scratch/code/shibboleth/stop2-probe/` (removed
afterwards; own target dir). The build worktree and the wip ref were not touched.

- **Font facts** (fontTools 4.64.0 on the cmaps). Shipped `IBMPlexMono-Regular.ttf` and
  `-Medium.ttf` (version 2.3): no U+0394; U+2206 maps to the glyph named `Delta` (advance
  600, as every Plex Mono glyph). Plex Sans 400/500/600 (3.201) and Cinzel 600/700 map
  U+0394. The latest upstream, `@ibm/plex-mono` 2.5.0 from the npm registry (font version
  2.005, dated 2026-04-21): still no U+0394; its only Greek-block code point is U+03C0.
  `OFL-IBMPlex.txt`: "Copyright © 2017 IBM Corp. with Reserved Font Name "Plex"".
  Rendered side by side, Plex Mono's U+2206 and Plex Sans's U+0394 are the same triangle.
- **mr's text** (`git grep` at mnemonic-refugium 922027fe, `crates/mr-cli/src` and
  `crates/mr-codec/src`, comment lines dropped): every non-ASCII character checked
  against Plex Mono's cmap. Missing: "Δ" (printed only at `crates/mr-codec/src/app/create.rs:3929`,
  Create's report, the line the tour shows; the other hits are test-corpus notes), "σ"
  (refusals, `error.rs:3362`, `chain_text.rs:29`, `:38`), "⁺" (`error.rs:3699`; Plex Sans
  lacks it too) and "≡" (test-corpus notes only). So at 922027fe only the panel ever
  shows "Δ", and "σ"/"⁺" are refusal-only (FOLLOWUPS line below).
- **Slint 1.18.1 fallback** (`i-slint-core` 1.18.1 `textlayout/sharedparley/shaping.rs`
  L86-108): a text's family list is its one `font-family` then the generic families
  (`sharedfontique::FALLBACK_FAMILIES`), which fontique fills from the host's fontconfig.
  No family list in `font-family`; a per-script fallback needs the `unstable-fontique-011`
  feature (a `Cargo.toml` change the plan forbids).
- **Candidate plus both changes below** (`nix develop .#`): `cargo nextest run --locked
  --workspace --all-targets --no-fail-fast` gave **624 run, 621 passed, 3 failed**, 9
  skipped. The 3 are the `screenshots` rows, failing only on `shell-start` and
  `shell-start-narrow` (2099 / 4279 / 7170 pixels at 1x / 1.5x / 2x), which the plan
  re-blesses in their own commit after `GREEN(S4)`. `round_screens_fonts`,
  `status_bar_state_text_block`, `fonts::every_text_is_drawn_from_its_own_face` and
  `walk1_i1_save_by_tab_from_copy_all` passed. The new `mr_panel_mono_substitutes`
  passed (run alone after the suite). `cargo fmt --all --check` passed (after putting
  the test's `use` in rustfmt's order, as given below). `cargo clippy --locked -p
  refugium-view -p mr-gui --all-targets -- -D warnings` passed.
- **Build mutant** (no substitute): `panel_view` reverted to `l.text.as_str()` and
  `panel.copy_all()`. `round_screens_fonts` fails, "fallback faces would be used
  (G-18): Create step 4, Minted: "… Δ = 65,536 blocks ≈ 409.6 days …" in
  IBMPlexMono-Regular.ttf lacks {'Δ'}" (4 entries: the panel's lines and its block,
  on Minted and under the save dialog).
- **Mutant (in-page)** for test 2: `Footer`'s `bar-state` given `in-page: true`
  (`ui/shell.slint` L225). The rewritten test fails at round_screens.rs:2441, "focusing
  the bar's block scrolled the page" (left 71.0, right 142.0).
- **RED proof** at `RED(S4)` b9476ec with only the two test changes:
  `status_bar_state_text_block` panics at round_screens.rs:2397:10, "the step's page
  title in the page". `tests/mr_panel.rs` does not build: "error[E0432]: unresolved
  imports `refugium_view::mr_panel::MONO_SUBSTITUTES`, `refugium_view::mr_panel::for_mono`".
- **Plan gate, static part** (a worktree at df9e05e with b9476ec's plan, maps, spec,
  FOLLOWUPS and checker, as the STOP 1 ruling ran it): `python3
  scripts/plan-walk2-pr2-check.py check` passed 89, failed 0 before the addendum below
  and passed 89, failed 0 after all 17 edits of section 3. Red proofs: with the new
  witness line dropped, "FAIL witnesses: S4 round_screens_fonts: named 2 times in Build
  mutants, 1 witness lines from them". With the new coverage line dropped, "FAIL
  coverage: no map line for sentence … "Δ" (U+0394) …". `bash ci/code-docs-check.sh`:
  ok. `bash ci/run-decision-test.sh`: 72 passed, 0 failed.

## 1. `round_screens_fonts`: draw "Δ" from Plex Mono's own glyph (U+2206)

**Ruling (own option: (d) narrowed to one same-glyph code point).** When the app shows
mr's text in Plex Mono, it shows "Δ" (U+0394) as "∆" (U+2206), which IBM Plex Mono maps
to its own glyph `Delta`. Pixel for pixel the holder sees the Δ mr printed, in mr's face,
with no fallback face. It is the smallest change that keeps every guarantee the row checks.

Options weighed:
- (a) A Plex Mono that maps U+0394. No upstream release has it (2.3 shipped, 2.005
  latest). Adding the cmap entry makes a Modified Version, which the OFL's Reserved Font
  Name "Plex" forbids naming "Plex". So it becomes a renamed face, a G-3 change (pinned
  script, sha256s), and a `Theme.mono` family change. Too large for S4, and it changes
  the build's reproducibility inputs.
- (b) Exempting mr's text from the cmap check loosens the test, and the holder still
  gets a host face or a missing glyph. Not taken.
- (c) mr's lines in Plex Sans contradicts §5.2 for every line, to fix one character.
  Not taken. A per-glyph fallback face is not reachable in Slint 1.18.1 without an
  unstable feature and a `Cargo.toml` change.
- (d) as the report wrote it ("rewriting Δ") is taken only in this narrow form: one
  code point, to a code point Plex Mono draws with the same glyph. No wording changes.
  What a selection or "Copy all" puts on the clipboard is U+2206; nothing parses the
  panel's text.
- mr printing "delta" is the clean long-term fix. It is a mnemonic-refugium change and
  a rev bump, which this PR does not make, so it is filed as the alternative on the
  FOLLOWUPS line.

**Exact behaviour (S4's GREEN owns it).**
- `crates/refugium-view/src/mr_panel.rs`, after `COPY_ALL`:

```rust
/// D24-E33 (19): mr's characters that IBM Plex Mono maps only under another
/// code point, each with that code point: "Δ" (U+0394) is drawn as U+2206,
/// Plex Mono's same glyph.
pub const MONO_SUBSTITUTES: [(char, char); 1] = [('\u{0394}', '\u{2206}')];

/// `text` as a Plex Mono display of mr's text shows (and copies) it: each
/// character that is a `MONO_SUBSTITUTES` first replaced by its second, every
/// other character kept.
pub fn for_mono(text: &str) -> String {
    text.chars()
        .map(|c| {
            MONO_SUBSTITUTES
                .iter()
                .find(|(from, _)| *from == c)
                .map_or(c, |(_, to)| *to)
        })
        .collect()
}
```

  (No docs path in these comments: `ci/code-docs-check.sh` fails on a code file naming
  an unlisted docs file.)
- `crates/mr-gui/src/round_fields.rs` `panel_view`: `text: mr_panel::for_mono(&l.text).into(),`
  in place of `text: l.text.as_str().into(),`, and `copy_text:
  mr_panel::for_mono(&panel.copy_all()).into(),` in place of `copy_text:
  panel.copy_all().into(),`. `top` and `legend` are Plex Sans and keep mr's text as is.
  `Panel` and `copy_all` do not change, so every model test keeps mr's bytes.
- No other Plex Mono display changes. At mr 922027fe, only Create's report (the panel)
  prints "Δ".

**New test, in the STOP 2 RED commit** (`crates/refugium-view/tests/mr_panel.rs`,
appended; not a step row, so S4's filter keeps its 7 rows):

```rust
/// D24-E33 (19) (STOP 2 ruling): in mr's text shown in Plex Mono, "Δ"
/// (U+0394) is shown as "∆" (U+2206), Plex Mono's same glyph; nothing else
/// changes.
#[test]
fn mr_panel_mono_substitutes() {
    use refugium_view::mr_panel::{MONO_SUBSTITUTES, for_mono};
    assert_eq!(MONO_SUBSTITUTES, [('\u{0394}', '\u{2206}')]);
    assert_eq!(
        for_mono("Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset"),
        "\u{2206} = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset"
    );
    assert_eq!(for_mono("σ_base … § → ≈ · abc"), "σ_base … § → ≈ · abc");
}
```

**The row's Expected is unchanged** ("every text item of every tour window is drawn
from one of the app's own faces, every character in that face's cmap"). **The mutant it
catches:** `round_fields::panel_view` drawing mr's lines without `mr_panel::for_mono`.
That fails as run above. A substitute to any character Plex Mono lacks fails the same
way, and any other wrong table fails `mr_panel_mono_substitutes`.

**Witness line** (the plan's rule needs one: the mutant is added to S4's "Build
mutants", which then names `round_screens_fonts` twice). Tab-separated, and verbatim
in section 3:

```
S4	round_screens_fonts	`round_fields::panel_view` drawing mr's lines without	every character in that face's cmap
```

**S4 closes green.** There is no deferral. With this change and test 2's, the whole
suite fails only the 3 `screenshots` rows, and the plan's golden commit re-blesses those.

## 2. `status_bar_state_text_block`: the marker becomes step 2's page title

**Ruling (the report's option).** The scroll marker is the element inside `RoundPage`
spoken "Who holds each seat?" (step 2's `PageTitle`, F-5), not "People and roles". The
spec is right (§8.3 "Each step's page": step 2's title is `PAGE_TITLES[1]`, P-6); the
plan's "Existing tests it contradicts" missed this test's use of the old `Section`
heading as a marker. That makes the plan the defect.

**Exact change** (`crates/mr-gui/tests/round_screens.rs`, in `status_bar_state_text_block`):

```rust
        .match_predicate(|e| e.accessible_label().as_deref() == Some("Who holds each seat?"))
        .find_first()
        .expect("the step's page title in the page");
```

This replaces `== Some("People and roles"))` and `.expect("the step's heading in the
page")`. Every assertion and its order are unchanged. The literal is the one
`walk1_n1_steps_open_at_top` already uses.

**New Expected:**
- Node not reachable on Create step 2: one read-only `TextInput` in the bar, holding
  the state's text.
- The state's name is a plain `Text`, once.
- At 1440 x 560, a wheel of -200 px over the page moves step 2's page title "Who holds
  each seat?" up, and a wheel of +400 px returns it to its top.
- With nothing focused, Shift+Tab focuses the bar's Retry, then the bar's block. After
  each, the title's y is unchanged.

**The mutant it still catches:** (in-page) the bar's block setting `PanelFocus`
(`Footer`'s `bar-state` with `in-page: true`). It fails at "focusing the bar's block
scrolled the page", as run above. No witness line is needed: the test is not a step
row, and the plan's witness rule covers only mutants named in a Catches cell or a
"Build mutants" list.

**Commit.** One commit holds this test change and `mr_panel_mono_substitutes`. It comes
after `RED(S4): numerals, kickers, heads, type roles` and before `GREEN(S4)`:
`RED(S4): status_bar_state_text_block's marker, and mr_panel_mono_substitutes (STOP 2)`.
Both fail at that commit, as run above, and both pass at `GREEN(S4)`. The builder
commits only these two test files' hunks, leaving the GREEN candidate's other hunks
for `GREEN(S4)`.

## 3. Plan addendum, spec erratum and FOLLOWUPS lines (verbatim)

The 17 edits below were applied together, as written, and checked as shown under
"Machine checks". The "spec" and "followups" edits are section 4's erratum and
FOLLOWUPS text: the spec's D24-E33 item (19) and its marks in §5.2 and §4.1.1, the
`walk2-fix-provisional` line STOP2-1 [PR 2], and a new `deferred-minor` section. The
"plan", "coverage", "witnesses" and "checker" edits are the plan addendum. The checker
edit is needed because `check_e33` lists fold items by number
(`E33_FOLD`). Each "Replace" text occurs exactly once in b9476ec's file.

#### spec: `design/SPEC_ui_refugium_wallet.md`

Replace

````
> the plan's, `design/PLAN_walk2_pr2.md` "Open points"; item (18) is the plan review r1
> fold's, FOLLOWUPS line R1-1 [PR 2], record `design/agent-reports/walk2-pr2-plan-r1-fold.md`).
````

with

````
> the plan's, `design/PLAN_walk2_pr2.md` "Open points"; item (18) is the plan review r1
> fold's, FOLLOWUPS line R1-1 [PR 2], record `design/agent-reports/walk2-pr2-plan-r1-fold.md`;
> item (19) is build STOP 2's, FOLLOWUPS line STOP2-1 [PR 2], record
> `design/agent-reports/walk2-pr2-stop-2-ruling.md`).
````

#### spec: `design/SPEC_ui_refugium_wallet.md`

Replace

````
> 14 px, 400, `on-frost` on the `ice` box. Why: it is the box's mark, not a text of §5.2's
> table, and the smaller build keeps it.
````

with

````
> 14 px, 400, `on-frost` on the `ice` box. Why: it is the box's mark, not a text of §5.2's
> table, and the smaller build keeps it.
> (19) (STOP2-1): in mr's text shown in Plex Mono (the panel "What mr printed", its
> selectable block and its "Copy all", §4.1.1), "Δ" (U+0394) is shown, and copied, as
> "∆" (U+2206), which IBM Plex Mono draws with the same glyph; no other character
> changes. mr 922027fe prints it in Create's preset line "Δ = 65,536 blocks ≈ 409.6 days
> at 9 minutes per block, from the preset". Why: no IBM Plex Mono release maps U+0394
> (the shipped 2.3, and 2.005 of `@ibm/plex-mono` 2.5.0, checked 2026-10-22), so the
> line needs a face the app does not ship, which G-18 forbids and a host without one
> draws as a missing glyph; a Plex Mono with U+0394 added is a modified font, which
> the OFL's reserved name "Plex" makes rename (a G-3 change); drawing mr's text in
> Plex Sans breaks §5.2's Plex Mono for it.
````

#### spec: `design/SPEC_ui_refugium_wallet.md`

Replace

````
14 px, 400, `on-frost`) [D24-E33 (18)]. No
````

with

````
14 px, 400, `on-frost`) [D24-E33 (18)]. In mr's text shown in Plex Mono, "Δ" (U+0394),
which Plex Mono does not map, is shown and copied as "∆" (U+2206), Plex Mono's same
glyph [D24-E33 (19)]. No
````

#### spec: `design/SPEC_ui_refugium_wallet.md`

Replace

````
shown in amber at the top of the panel as well. Nothing in the panel is reworded,
merged or dropped, and it is selectable text
````

with

````
shown in amber at the top of the panel as well. Nothing in the panel is reworded,
merged or dropped (one character is drawn under another code point: §5.2's "Δ"
[D24-E33 (19)]), and it is selectable text
````

#### followups: `design/FOLLOWUPS.md`

Replace

````
Alternative: the body role (Plex Sans 15 px), or an icon in place of the glyph. Switch: `TickBox`'s check mark `Text` in `ui/round/create.slint`.
````

with

````
Alternative: the body role (Plex Sans 15 px), or an icon in place of the glyph. Switch: `TickBox`'s check mark `Text` in `ui/round/create.slint`.
- STOP2-1 [PR 2, D24-E33 (19)] (owed-to-brian): in mr's text shown in Plex Mono (the "What mr printed" panel, its block and its "Copy all"), "Δ" (U+0394) is shown and copied as "∆" (U+2206), Plex Mono's same glyph; nothing else changes. Why: no IBM Plex Mono release maps U+0394 (2.3 shipped; 2.005, `@ibm/plex-mono` 2.5.0, checked 2026-10-22), and G-18 forbids a fallback face (record `design/agent-reports/walk2-pr2-stop-2-ruling.md`). Alternatives: a renamed Plex Mono with U+0394 added (the OFL's reserved name "Plex"; a G-3 change), or mr printing "delta" in place of "Δ" (a mnemonic-refugium change, after which the substitute goes). Switch: `refugium_view::mr_panel::MONO_SUBSTITUTES`.
````

#### followups: `design/FOLLOWUPS.md`

Replace

````
## walk2-key-record-how-to
````

with

````
## walk2-pr2-build-stop-2-deferred-minors

- Tier: mr's printed text (cross-repo: mnemonic-refugium) and the app's fonts (framework G-3)
- Status: deferred-minor
- Owning phase: ownerless
- Source: `design/agent-reports/walk2-pr2-stop-2-ruling.md` (STOP 2 ruling, item 1).
- M (STOP 2 ruling): mr 922027fe's printed text holds two more characters IBM Plex Mono does not map and has no same-glyph code point for: "σ" (U+03C3) in the refusals `malformed: σ_base is 0 on an addendum card` (`crates/mr-codec/src/error.rs:3362`) and `σ_base <x> of card <card> is not the chain's next slot …` (`crates/mr-codec/src/chain_text.rs:29`, `:38`), and "⁺" (U+207A, which Plex Sans lacks too) in `P⁺ is <n> bits long; total_bits is at most 20,480 (spec §3)` (`error.rs:3699`). Each is a refusal (fails closed) that a holder reaches only with a crafted card or an addendum set; its panel line would take a host fallback face or show a missing glyph. Fix when one becomes reachable: mr's text in ASCII ("sigma_base", "P+"; companion in mnemonic-refugium), or a face that maps them (G-3).

## walk2-key-record-how-to
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
the action bar, step 1's cards; `restore`'s numerals and kicker), `crates/mr-gui` (the
````

with

````
the action bar, step 1's cards; `restore`'s numerals and kicker; `mr_panel`'s Plex Mono
substitute, D24-E33 (19)), `crates/mr-gui` (the
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
record `design/agent-reports/walk2-pr2-plan-r1-fold.md`): a tick's check mark keeps its
look, Plex Sans 14 px 400 `on-frost`; row `round_type_roles`. A point found during the
build that is not here is a STOP.
````

with

````
record `design/agent-reports/walk2-pr2-plan-r1-fold.md`): a tick's check mark keeps its
look, Plex Sans 14 px 400 `on-frost`; row `round_type_roles`. Build STOP 2 left one
more, decided by D24-E33 (19) (S4; FOLLOWUPS `walk2-fix-provisional` line
"STOP2-1 [PR 2, …]"; record `design/agent-reports/walk2-pr2-stop-2-ruling.md`): in
mr's text shown in Plex Mono, "Δ" (U+0394) is shown and copied as "∆" (U+2206);
row `round_screens_fonts`. A point found during the build that is not here is a STOP.
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
| D24-E33 (18) | S4 | none: `TickBox`'s check mark `Text` in `ui/round/create.slint` keeps its look; `round_type_roles`' list of other looks |
````

with

````
| D24-E33 (18) | S4 | none: `TickBox`'s check mark `Text` in `ui/round/create.slint` keeps its look; `round_type_roles`' list of other looks |
| D24-E33 (19) | S4 | `refugium_view::mr_panel::MONO_SUBSTITUTES` and `for_mono`, applied by `mr_gui::round_fields::panel_view` |
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
- `restore`: `RestoreModel::rail()` fills `numeral` (I to VI) and `status:
  RailStatus::None`.
````

with

````
- `restore`: `RestoreModel::rail()` fills `numeral` (I to VI) and `status:
  RailStatus::None`.
- `mr_panel` (D24-E33 (19), STOP 2 ruling) gains, after `COPY_ALL`: `pub const
  MONO_SUBSTITUTES: [(char, char); 1] = [('\u{0394}', '\u{2206}')];` and `pub fn
  for_mono(text: &str) -> String` (each character that is a `MONO_SUBSTITUTES` first
  replaced by its second, every other kept). `Panel` and `copy_all` do not change.
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
*mr-gui.*
````

with

````
*mr-gui.*
- `round_fields::panel_view` (D24-E33 (19)): each `PanelLine.text` is
  `mr_panel::for_mono(&l.text)` and `copy_text` is `mr_panel::for_mono(&panel.copy_all())`;
  `top`, `legend` and the title unchanged.
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
Cites R-4, R-5 and D24-E33 (1) to (6), (15), (17) and (18). Spec: §5.1's
````

with

````
Cites R-4, R-5 and D24-E33 (1) to (6), (15), (17), (18) and (19). Spec: §5.1's
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
"Inter"` (`round_screens_fonts`); `create-card` left at `Theme.body-min`
````

with

````
"Inter"` (`round_screens_fonts`); `round_fields::panel_view` drawing mr's lines without
`mr_panel::for_mono` (`round_screens_fonts`); `create-card` left at `Theme.body-min`
````

#### plan: `design/PLAN_walk2_pr2.md`

Replace

````
  `seat_text_empty` interim in "Names", `create_round.rs`); from S7 the field is gone.
````

with

````
  `seat_text_empty` interim in "Names", `create_round.rs`); from S7 the field is gone.
- **STOP 2, `status_bar_state_text_block`** (`round_screens.rs`; its own commit
  `RED(S4): status_bar_state_text_block's marker, and mr_panel_mono_substitutes (STOP
  2)`, after `RED(S4): numerals, kickers, heads, type roles` and before `GREEN(S4)`). Its
  scroll marker inside `RoundPage` is the element spoken "Who holds each seat?" (step
  2's `PageTitle`, F-5) in place of "People and roles" (the old `Section`), and its
  `expect` reads "the step's page title in the page"; every assertion and its order
  unchanged. It fails at that commit (no `PageTitle` before GREEN: "the step's page
  title in the page") and passes at `GREEN(S4)`.
- **STOP 2, `mr_panel_mono_substitutes`** (`crates/refugium-view/tests/mr_panel.rs`, new,
  in the same commit; D24-E33 (19)): `MONO_SUBSTITUTES` is `[('\u{0394}',
  '\u{2206}')]`; `for_mono("Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from
  the preset")` is the same text with "∆" (U+2206) first; `for_mono("σ_base … § → ≈ ·
  abc")` is unchanged. At that commit the file does not build (no `for_mono`); it
  passes at `GREEN(S4)`. It is not a step row (S4's filter keeps its 7 rows).
````

#### coverage: `design/PLAN_walk2_pr2-coverage.tsv`

Replace

````
UI	5.2	A tick's check mark keeps its look (Plex Sans 14 px, 400, `on-frost`) [D24-E33 (18)].	round_type_roles
````

with

````
UI	5.2	A tick's check mark keeps its look (Plex Sans 14 px, 400, `on-frost`) [D24-E33 (18)].	round_type_roles
UI	5.2	In mr's text shown in Plex Mono, "Δ" (U+0394), which Plex Mono does not map, is shown and copied as "∆" (U+2206), Plex Mono's same glyph [D24-E33 (19)].	round_screens_fonts
````

#### witnesses: `design/PLAN_walk2_pr2-witnesses.tsv`

Replace

````
S4	round_blocks_keep_their_look	`signin-value` with `font-family: Theme.mono`	LOOKS row `node-signin` names element `signin-value`: `SelectableText`, `Theme.body`
````

with

````
S4	round_blocks_keep_their_look	`signin-value` with `font-family: Theme.mono`	LOOKS row `node-signin` names element `signin-value`: `SelectableText`, `Theme.body`
S4	round_screens_fonts	`round_fields::panel_view` drawing mr's lines without	every character in that face's cmap
````

#### checker: `scripts/plan-walk2-pr2-check.py`

Replace

````
E33_FOLD = {18: "R1-1"}
````

with

````
E33_FOLD = {18: "R1-1", 19: "STOP2-1"}
````

## 4. Spec erratum: summary

- **Where the text goes.** The erratum text is D24-E33 item (19) (label STOP2-1), in
  section 3's first two "spec" edits. Its marks [D24-E33 (19)] go in §5.2 "Type roles"
  and §4.1.1 "Showing an `Outcome`". It is **PROVISIONAL owed-to-brian**: D24-E33's
  header makes every item so, and the header edit names item (19) and its record.
- **FOLLOWUPS.** The `walk2-fix-provisional` line is "STOP2-1 [PR 2, D24-E33 (19)]
  (owed-to-brian)", section 3's first "followups" edit. The "σ"/"⁺" residue goes in the
  new section `walk2-pr2-build-stop-2-deferred-minors` (`deferred-minor`, ownerless).
  It is Minor by the likelihood test:
  - it fails closed: each line is a refusal, so the result is still refused;
  - no printed command fails;
  - the holder needs a crafted card, or an addendum set the GUI v1 does not make.
- **Who applies it.** The coordinator applies the spec and FOLLOWUPS text with the plan
  addendum, before `GREEN(S4)`.

## Seen in passing (not part of this STOP)

G-3 builds the shipped "IBM Plex Sans" 400/500/600 by instancing the upstream variable
font, then normalising the name table. Under the OFL, an instanced font is a Modified
Version, and IBM reserves the name "Plex". So the shipped Plex Sans files may stand
where option (a) would have: they may need a new name, or a swap to IBM's own static
Plex Sans TTFs. This is a framework-spec (G-3) question for Brian, not a build defect.
It is not filed here.
