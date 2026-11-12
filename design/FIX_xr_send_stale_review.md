# FIX_xr_send_stale_review: a Refresh that leaves the From member no confirmed output drops Send's Review (s8 OQ-1)

- Track: small fix, funds path (Send) (RULES-main "Process"). Brian's ruling of 2026-11-11 (yes) closed the one open question (OQ-1). It adds no flag, type or command, touches only refugium-wallet, adds no holder-visible word (section 2: every text shown is an existing one), and changes no `mr` or `md-cli` flag or printed text (no toolkit manual change). Funds path: every sentence a holder could rely on has a row (section 8).
- Base: refugium-wallet `ec0c90880921b209497a8287f3780c60782216b8` (rw PR 108's head, main merged in; it is the head of `fix/xr-send-change-refuge`). Line numbers below are from that commit.
- Source: coordinator `briefs/xr-followups-rw-entries.md` (entry `xr-2026-11-11-s8-oq1-stale-review`), `agent-reports/xr-grade-rw.md` section 3b question 5, and the slice-8 report `agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (OQ-1, with its demonstration test `/scratch/cache/xr-s8/red/OQ1-demo-test.diff`, which passes on the base).
- Gate: `scripts/xr-send-stale-review-fix-gate.sh`. It extracts this document's `diff fix-*` blocks and runs every row below (section 9).
- One point is undecided and is a STOP for the architect, not built here (section 2, case 3, and "STOP-1" in the author's report): a Refresh that leaves the From member FEWER confirmed outputs but some. This FIX is built for the ruled case only (none left).

## 1. The items

| # | item key | FOLLOWUPS | what changes |
|---|---|---|---|
| 1 | send | `xr-2026-11-11-s8-oq1-stale-review` (closed by this FIX) | After Build, while the From member that Build used is not listed in Balance's latest read (no output of 1 or more confirmations), Send shows no Review, no "Save unsigned PSBT…" and no "Saved to" lines, and `psbt()` holds no bytes. Today (`send/mod.rs:428-451`, `:740-753`) the Review is shown whenever its Build's Watching stands, whatever the latest read lists |

Blocks are tagged ```` ```diff fix-<kind>-<key> ````: kind D is production code, T a test that changes, R a new row. The build applies them in document order with `git apply --recount` (the gate does this).

| block | kind | file |
|---|---|---|
| `fix-D-send` | D | crates/refugium-view/src/send/mod.rs (module doc, `view`, `psbt`) |
| `fix-R-rows` | R | crates/refugium-view/tests/send.rs (five rows and two read helpers, after `stop_1_balance_refresh_hides_then_restores`) |
| `fix-T-doc` | T | crates/refugium-view/tests/send.rs (that row's doc comment names the exception) |

Commits: RED = blocks `fix-R-rows` and `fix-T-doc` (section 7's RED tree); GREEN = block `fix-D-send`, the spec delta S1 (section 3) and the section 10 FOLLOWUPS edits.

## 2. What the holder sees

The state is: a Build has shown its Review under the latest run's Watching; then a Balance Refresh ends. "Listed" means From lists the member: at least one output of 1 or more confirmations in Balance's latest read (`SendModel::listed`, `send/mod.rs:253`). The holder's choice of From, Pay to, Amount and Fee rate are kept in every case (no field changes).

| # | Refresh ends | what the holder sees | built here | row |
|---|---|---|---|---|
| 1 | fails or is not a read of amounts (scanning, row R10, row R14) | Send disabled with Balance's text; no Review, no Save; after a good Refresh that lists the member, the same Review and Save are shown again. UNCHANGED | no | `stop_1_balance_refresh_hides_then_restores` (existing; its doc comment changes, block `fix-T-doc`) |
| 2 | good, the From member's outputs unchanged | Review, Save and PSBT as before the Refresh. UNCHANGED (a guard row: it passes on the base) | no | `stop_1_refresh_same_outputs_keeps_review` |
| 3 | good, the From member has FEWER confirmed outputs but some left (partly spent elsewhere, or fewer confirmed) | UNDECIDED. The code shows the Review and Save unchanged (the member is still listed), and the PSBT may spend an output that no longer exists, so it may fail at broadcast. The spec does not say. STOP for the architect; no row, no code | no (STOP) | none |
| 4 | good, the From member has NO confirmed output left, no member has one | From shows "No member has confirmed funds yet." (existing text, `FROM_NONE_TEXT`) and lists nothing; nothing is chosen; no Review, no Save, no text beside a Review; Build disabled (no reason line); `psbt()` holds nothing; Save writes nothing | yes | `stop_1_refresh_from_member_gone_drops_review` |
| 5 | good, the From member has no confirmed output left, other members do | From lists those members, none chosen, and shows no "none" text; no Review, no Save; Build disabled; Save writes nothing and creates no file | yes | `stop_1_refresh_other_member_left_drops_review` |
| 6 | good, after the rows 4 or 5 state, the member is listed again | the SAME Review and Save are shown again, From is chosen again, Build is enabled, and no new Build is needed: the held PSBT is saved as built. Nothing was dropped (STOP 1(b): "nothing is dropped"); only the show is conditional | yes (follows from the code: nothing is cleared) | `stop_1_refresh_from_member_returns_shows_review` |
| 7 | as 4, after the PSBT was saved | the "Saved to <path>" and same-coins lines go with the Review, and come back with it in row 6's state | yes | `stop_1_refresh_from_member_gone_hides_saved_lines` |

Why "hidden, not dropped" (case 6): STOP 1(b) as ratified (FOLLOWUPS `gui-d23-7-provisional-stops`) is "the Review and Save are hidden while Send is disabled and shown again after a good Refresh; nothing is dropped", and the ruling adds the one exception to the "shown again". An output that Core stops listing can return (a spending transaction that left the mempool, or a reorg), and the PSBT is then still valid. The rule is evaluated on each read, so it needs no new state and no `&mut` step. If the architect rules case 3 as "drop", row 6 changes with it (a later read would then not bring the same PSBT back): that is why case 3 is a STOP and not a guess.

The file a holder already saved stays on disk (this FIX never touches it). A Build result that is not a PSBT (`Shows::Text`, `Shows::Change`: a refusal, "Addresses disagree") is unchanged by this FIX in every case: it names no output.

No new word: the only text shown in the new state is `FROM_NONE_TEXT`, already in Send's spec (§12.3 From, "No member has confirmed funds yet."; the line is `send/texts.rs:30`).

## 3. Spec delta (design/SPEC_ui_refugium_wallet.md)

The spec is silent on a Refresh after Build: STOP 1(b) lives only in FOLLOWUPS (`gui-d23-7-provisional-stops`, ratified by Brian 2026-10-21) and in the row's doc comment. The spec sentence below records it with the ruled exception.

**S1 (L6122-6123, §12.3 Build). P-1 (proposed): the wording is the author's; the architect may reword or leave the spec silent. No row depends on the spec's wording.**

Old:
> and the PSBT (a PSBT not yet saved is dropped) and enables Build again; Save is never
> shown without the Review of the PSBT it writes. A Core reply to any of these calls is

New:
> and the PSBT (a PSBT not yet saved is dropped) and enables Build again; Save is never
> shown without the Review of the PSBT it writes. A Balance Refresh drops nothing: while
> Send is disabled the Review and Save are not shown, and after a good Refresh they are
> shown again, unless the From member has no output of 1 or more confirmations left in
> Balance's latest read; then they are not shown until a good Refresh lists that member
> again. A Core reply to any of these calls is

## 4. Code delta

`view` (`send/mod.rs:428`) skips a `Shows::Built` result while no member is chosen (`chosen` is `None` exactly when the From member is not listed and selectable, which under one Watching means: not listed). `psbt` (`:740`) returns `None` on the same condition, so "Save unsigned PSBT…" (`balance_round.rs:253`, `on_open_save`) opens no dialog and `save` returns `NothingToSave`. Nothing in `result` is cleared. The module doc names the exception.

```diff fix-D-send
diff --git a/crates/refugium-view/src/send/mod.rs b/crates/refugium-view/src/send/mod.rs
--- a/crates/refugium-view/src/send/mod.rs
+++ b/crates/refugium-view/src/send/mod.rs
@@ -11,6 +11,11 @@
 //! Build's result is shown only while
 //! the latest run's Watching it was built under stands (rows E1, E8, E18,
 //! E25 and a new run drop it), and a later Build's own result replaces it.
+//! STOP 1 (b) (a good Balance Refresh shows a hidden Review again) has one
+//! exception (Brian 2026-11-11): while the From member has no output of 1 or
+//! more confirmations in Balance's latest read, the Review, "Save unsigned
+//! PSBT…" and the PSBT are not shown or held out; nothing is dropped, so a
+//! later good Refresh that lists the member again shows them again.
 
 mod amounts;
 mod build;
@@ -427,6 +432,7 @@ impl SendModel {
         }
         if let Some(r) = self.shown_result(restore, node) {
             match &r.shows {
+                Shows::Built { .. } if chosen.is_none() => {}
                 Shows::Built {
                     built,
                     saved,
@@ -746,6 +752,7 @@ impl SendModel {
         if !self.gate(balance, restore, node).enabled {
             return None;
         }
+        self.chosen(&self.listed(balance, restore, node))?;
         match &self.shown_result(restore, node)?.shows {
             Shows::Built { built, .. } => Some(&built.psbt),
             _ => None,
```

## 5. New rows

Block `fix-R-rows` adds two read helpers and five rows to `crates/refugium-view/tests/send.rs`, after `stop_1_balance_refresh_hides_then_restores`. The rows are the `stop_1_*` family (D23-7 STOP 1(b)); none needs Core, so none is a regtest row.

```diff fix-R-rows
diff --git a/crates/refugium-view/tests/send.rs b/crates/refugium-view/tests/send.rs
--- a/crates/refugium-view/tests/send.rs
+++ b/crates/refugium-view/tests/send.rs
@@ -1858,6 +1858,127 @@ fn stop_1_balance_refresh_hides_then_restores() {
     }
 }
 
+/// A Balance read in which only member (0, 1) has an output.
+fn script_read_member_1_only(sc: &ScriptedCore) {
+    script_read(
+        sc,
+        TIP_HEIGHT,
+        &unspent(&[out(4, 2, "0.00300000", 2, &[&d(2)])]),
+        &balances("0.00300000", "0.00000000"),
+    );
+}
+
+/// A Balance read in which no member has an output.
+fn script_read_no_outputs(sc: &ScriptedCore) {
+    script_read(
+        sc,
+        TIP_HEIGHT,
+        &unspent(&[]),
+        &balances("0.00000000", "0.00000000"),
+    );
+}
+
+/// (b) amended (ruling of Brian, 2026-11-11): a good Refresh under the same
+/// Watching shows the Review and Save again, unless the From member has no
+/// confirmed output left. Here no member has one: From says so, and neither
+/// the Review, Save nor the PSBT is held out.
+#[test]
+fn stop_1_refresh_from_member_gone_drops_review() {
+    let (s, mut b, m, mut node, sc) = built();
+    script_read_no_outputs(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    let v = view(&s, &b, &m, &node);
+    assert!(v.gate.enabled, "Send enabled");
+    assert_eq!(v.from_none, Some(send::FROM_NONE_TEXT), "From says none");
+    assert!(v.from.is_empty(), "From lists no member");
+    assert_eq!(v.chosen, None, "nothing chosen");
+    assert!(v.review.is_none(), "no Review");
+    assert!(v.save_label.is_none(), "no Save");
+    assert!(v.result.is_empty(), "no text beside a Review");
+    assert!(!v.build.enabled, "Build disabled");
+    assert!(s.psbt(&b, &m, &node).is_none(), "no PSBT held out");
+}
+
+/// The same when other members still have outputs: only the From member's
+/// outputs decide.
+#[test]
+fn stop_1_refresh_other_member_left_drops_review() {
+    let (mut s, mut b, m, mut node, sc) = built();
+    script_read_member_1_only(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    let v = view(&s, &b, &m, &node);
+    assert!(v.gate.enabled, "Send enabled");
+    assert_eq!(v.from.len(), 1, "From lists the member that has an output");
+    assert_eq!(v.from_none, None, "From does not say none");
+    assert_eq!(v.chosen, None, "the From member is not listed");
+    assert!(v.review.is_none(), "no Review");
+    assert!(v.save_label.is_none(), "no Save");
+    assert!(!v.build.enabled, "Build disabled");
+    assert!(s.psbt(&b, &m, &node).is_none(), "no PSBT held out");
+    let path = tmp("stop1b-other").join("unsigned.psbt");
+    assert_eq!(
+        s.save(&b, &m, &node, &path, false),
+        SaveResult::NothingToSave
+    );
+    assert!(!path.exists(), "nothing written");
+}
+
+/// A good Refresh that lists the From member again shows the same Review
+/// and Save, with From chosen and no new Build.
+#[test]
+fn stop_1_refresh_from_member_returns_shows_review() {
+    let (mut s, mut b, m, mut node, sc) = built();
+    let before = view(&s, &b, &m, &node);
+    script_read_no_outputs(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert!(view(&s, &b, &m, &node).review.is_none(), "gone: no Review");
+    script_read_send(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "returned");
+    let v = view(&s, &b, &m, &node);
+    assert_eq!(v.review, before.review, "the same Review");
+    assert_eq!(v.chosen, before.chosen, "From chosen again");
+    assert!(v.build.enabled, "Build enabled");
+    let path = tmp("stop1b-return").join("unsigned.psbt");
+    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
+    assert_eq!(std::fs::read(&path).unwrap(), PSBT_BYTES);
+}
+
+/// A good Refresh with the From member's outputs unchanged keeps the Review
+/// and Save.
+#[test]
+fn stop_1_refresh_same_outputs_keeps_review() {
+    let (s, mut b, m, mut node, sc) = built();
+    let before = view(&s, &b, &m, &node).review;
+    script_read_send(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "same outputs");
+    assert_eq!(view(&s, &b, &m, &node).review, before, "the same Review");
+}
+
+/// The "Saved to" lines go with the Review and come back with it.
+#[test]
+fn stop_1_refresh_from_member_gone_hides_saved_lines() {
+    let (mut s, mut b, m, mut node, sc) = built();
+    let path = tmp("stop1b-saved").join("unsigned.psbt");
+    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
+    let saved = view(&s, &b, &m, &node).saved;
+    assert_eq!(saved.len(), 2, "the two lines after a save");
+    script_read_no_outputs(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert!(view(&s, &b, &m, &node).saved.is_empty(), "no Saved lines");
+    script_read_send(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert_eq!(view(&s, &b, &m, &node).saved, saved, "the lines return");
+}
+
 /// (c) ratified (Brian 2026-10-21 ratification batch): "Build PSBT" pressed again (no field change) and ended by
 /// row R10 or R14, or by a result it cannot use (row R10's text): the earlier
 /// Review and Save stay, that row's text beside them, until the next Build
```

## 6. Tests that change

| test | file | why |
|---|---|---|
| `stop_1_balance_refresh_hides_then_restores` | crates/refugium-view/tests/send.rs | Only its doc comment (the exception is named, with the row that pins it). Block `fix-T-doc`. Its assertions pass unchanged: its good Refresh leaves the From member's outputs as they were |

No other test changes. These rows pass unchanged and pin the behaviour this FIX keeps; section 9 runs the whole workspace suite:

- `stop_1_new_watching_drops_psbt`, `stop_1_rebuild_reply_keeps_review`, `stop_1_rebuild_state_drops_review`, `stop_2_review_line_forms` (send.rs): the From member stays listed in all of them.
- The mr-gui Send rows (`crates/mr-gui/tests/send_behaviour.rs`: `send_screen_builds_and_saves`, `send_replace_writes_only_the_file_asked`): they build and save with no Refresh between, so the From member stays listed (the gate's workspace nextest and `mr-gui --features sitting` runs show they pass).

```diff fix-T-doc
diff --git a/crates/refugium-view/tests/send.rs b/crates/refugium-view/tests/send.rs
--- a/crates/refugium-view/tests/send.rs
+++ b/crates/refugium-view/tests/send.rs
@@ -1816,7 +1816,8 @@ fn stop_1_new_watching_drops_psbt() {
 
 /// (b) ratified (Brian 2026-10-21 ratification batch): a Balance Refresh that ends at item 6 or 7 under the
 /// same Watching hides the Review and Save while Send is disabled; a good
-/// Refresh shows them again.
+/// Refresh shows them again, unless the From member has no confirmed output
+/// left (`stop_1_refresh_from_member_gone_drops_review`).
 #[test]
 fn stop_1_balance_refresh_hides_then_restores() {
     for case in ["(6) scanning", "(7) row R10", "(7) row R14"] {
```

## 7. RED rows

Each command runs from the tree root, in the `nix develop .#` devShell, with the tree's own `target/`. The gate runs each as printed. "RED tree" is the base plus blocks `fix-R-rows` and `fix-T-doc`, with no D block. "Proof tree" is the base plus every block. A plant is a one-line `sed -i` edit that the gate makes on the proof tree and then reverts:

- **PVIEW** on `crates/refugium-view/src/send/mod.rs`: `view` shows the Review whatever is chosen.

  ```sh
  sed -i '/^                Shows::Built { \.\. } if chosen\.is_none() => {}$/d' crates/refugium-view/src/send/mod.rs
  ```

- **PPSBT** on `crates/refugium-view/src/send/mod.rs`: `psbt` holds the bytes whatever is chosen.

  ```sh
  sed -i '/^        self\.chosen(&self\.listed(balance, restore, node))?;$/d' crates/refugium-view/src/send/mod.rs
  ```

**RED-1, the new rows.**

```sh
cargo nextest run --locked -j 8 -p refugium-view --test send --no-fail-fast -E 'test(/^stop_1_refresh_/)'
```

- RED tree: `5 tests run: 1 passed, 4 failed`. Each failure panics at its first assertion about the Review or the Saved lines (and, in row 5, the same):
  - `stop_1_refresh_from_member_gone_drops_review`: `no Review`
  - `stop_1_refresh_other_member_left_drops_review`: `no Review`
  - `stop_1_refresh_from_member_returns_shows_review`: `gone: no Review`
  - `stop_1_refresh_from_member_gone_hides_saved_lines`: `no Saved lines`
  - `stop_1_refresh_same_outputs_keeps_review` passes on the base (the guard).
- Proof tree: `5 tests run: 5 passed`.
- PVIEW on the proof tree: ``5 tests run: 1 passed, 4 failed` (the four new failing rows fail)`.
- PPSBT on the proof tree: ``5 tests run: 3 passed, 2 failed` (`stop_1_refresh_from_member_gone_drops_review` and `stop_1_refresh_other_member_left_drops_review` fail on `no PSBT held out`)`.

**RED-2, the whole STOP 1 family (the existing rows must still pass).**

```sh
cargo nextest run --locked -j 8 -p refugium-view --test send --no-fail-fast -E 'test(/^stop_1_/)'
```

- RED tree: ``9 tests run: 5 passed, 4 failed``.
- Proof tree: ``9 tests run: 9 passed``.

## 8. Coverage map (spec sentence or ruling -> row)

| sentence | row |
|---|---|
| Ruling (Brian 2026-11-11): after Build, a good Refresh that shows the From member with no confirmed output left drops the Review and "Save unsigned PSBT…" (no member has one) | `stop_1_refresh_from_member_gone_drops_review` |
| the same, when other members still have outputs (only the From member decides) | `stop_1_refresh_other_member_left_drops_review` |
| Today the holder can save a PSBT that cannot be broadcast: Save writes nothing, creates no file, `psbt()` is empty | `stop_1_refresh_other_member_left_drops_review` (`save` -> `NothingToSave`, no file), `stop_1_refresh_from_member_gone_drops_review` (`psbt()` -> `None`) |
| §12.3 "Save is never shown without the Review of the PSBT it writes" (both hidden together, the "Saved to" lines too) | the two rows above (`review` and `save_label` both `None`), `stop_1_refresh_from_member_gone_hides_saved_lines` |
| STOP 1(b) "a good Refresh shows them again" (the unchanged half, From's outputs as before) | `stop_1_refresh_same_outputs_keeps_review`, and existing `stop_1_balance_refresh_hides_then_restores` |
| STOP 1(b) "nothing is dropped": the member listed again brings the same Review, Save and Saved lines back, From chosen, Build enabled, no new Build | `stop_1_refresh_from_member_returns_shows_review`, `stop_1_refresh_from_member_gone_hides_saved_lines` |
| a Refresh that fails or does not read amounts: hidden, then restored (unchanged) | `stop_1_balance_refresh_hides_then_restores` |
| From says "No member has confirmed funds yet." when none is listed (existing text, reached in the new state) | `stop_1_refresh_from_member_gone_drops_review` |
| Case 3 (fewer outputs, some left) | no row: STOP for the architect |
| mr-gui `on_open_save` opens no dialog when `psbt()` is empty (`balance_round.rs:253`) | covered through `psbt()` in the rows above; no GUI row (not covered, section 11) |

## 9. Gate

`scripts/xr-send-stale-review-fix-gate.sh` (mode `all`: `red` then `proof`; `self-test` separately):

```sh
FIX=design/FIX_xr_send_stale_review.md nix develop .# -c scripts/xr-send-stale-review-fix-gate.sh all
FIX=design/FIX_xr_send_stale_review.md nix develop .# -c scripts/xr-send-stale-review-fix-gate.sh self-test
```

It extracts the blocks, checks that the RED tree fails each RED row for its stated reason, applies the D block and shows the rows pass, plants PVIEW and PPSBT and shows the rows fail, runs the CI jobs that apply to this change on the proof tree (fmt, nextest workspace and mr-gui `sitting`, doc tests, clippy, the policy scripts), and ends `RESULT: 0 failure(s)`. `self-test` must end `RESULT: 1 failure(s)` (exit 1) with the line `FAIL PVIEW (broken row): stop_1_refresh_from_member_gone_drops_review should fail`: a row that lost its Review and Save assertions lets PVIEW through, and the gate says so. Its header says what it does not cover.

## 10. FOLLOWUPS edits (design/FOLLOWUPS.md, in the GREEN commit)

**F1.** Entry `gui-d23-7-provisional-stops`, the line beginning "- STOP 1 (b) (a Balance Refresh ending at item 6 or 7 under the same Watching)". Old (the end of the first sentence):

> the Review and Save are hidden while Send is disabled and shown again after a good Refresh; nothing is dropped.

New:

> the Review and Save are hidden while Send is disabled and shown again after a good Refresh, unless the From member has no confirmed output left (Brian 2026-11-11; row `stop_1_refresh_from_member_gone_drops_review`); nothing is dropped.

**F2.** Entry `xr-2026-11-11-s8-oq1-stale-review`. Old:

> - Status: open (ruled; small FIX owed)

New (the build writes the GREEN commit's short sha in place of `<sha>`):

> - Status: closed (design/FIX_xr_send_stale_review.md, GREEN `<sha>`; the case of FEWER confirmed outputs but some left is open for the architect: see `xr-send-stale-review-fewer-outputs`)

**F3.** One entry is added, at the end of the file:

```
## xr-send-stale-review-fewer-outputs
- Tier: author STOP of FIX_xr_send_stale_review (undecided product point)
- Status: open (architect)
- Owning phase: the Send track
- Source: design/FIX_xr_send_stale_review.md section 2, case 3
- Owed: after Build, a good Balance Refresh in which the From member has FEWER confirmed outputs but some left keeps the Review, Save and PSBT shown (the member is still listed), and the PSBT may spend an output that no longer exists (fails at broadcast; no funds lost). The spec does not decide whether that Refresh drops the Review. If it drops it, row stop_1_refresh_from_member_returns_shows_review changes with it.
```

## 11. Not in this FIX

- Case 3 (the From member has fewer confirmed outputs but some left): a STOP for the architect (F3). Nothing changes there.
- A Refresh that lowers the From member's total below Amount while some output is left: the same case; Build's own sum check ("When the From member's outputs ... sum to less than Amount") still guards a new Build.
- Dropping the built PSBT (clearing `result`): not done; the show is conditional (section 2, "Why hidden").
- A Build result that is a refusal or an "Addresses disagree" (`Shows::Text`, `Shows::Change`): unchanged.
- A PSBT already saved to a file: the file stays; this FIX does not delete or flag it.
- A GUI row: `balance_round.rs` renders `SendView` and asks `psbt()`; the rows pin both. The gate's `mr-gui` nextest runs show no mr-gui row changes. No window-level row is added.
- A Refresh during a running Build (the job lock stops it) and a Refresh in a new Watching (already dropped by `stop_1_new_watching_drops_psbt`).
