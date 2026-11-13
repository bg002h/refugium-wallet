# FIX_mr_codec_pin_3815bb4e: move rw's `mr-codec` pin from 32dab049 to mr master 3815bb4e

- Track: small fix, dependency pin (RULES-main "Process"). Adds no flag, type or command, touches only refugium-wallet, changes no rw production code and no `mr` or `md-cli` flag or printed text (no toolkit manual change; the printed texts that change are mr-codec's, section 3, and landed with mnemonic-refugium PR 179 and the PRs before it).
- Base: refugium-wallet `ca7d9bd06a16de2970fa1f35398fc11d861e2b83` (origin/main). Line numbers below are from that commit.
- Source: coordinator `agent-reports/recon-rw-pin-bump-3815bb4e.md` (verdict: mechanical bump; controller-checked) and the runs of this document, whose logs are under `/scratch/cache/rw-pin-3815bb4e/logs/`.
- Why: mr-gui should carry the mr fixes landed since 32dab049 (mr clone `git log 32dab049..3815bb4e`; mr PR 179 is the newest merge). The new pin is `3815bb4e16cdbb6e662752ce10f711004bf3d417`.
- No gate script: the commands below are few. Each was run as printed and its result line pasted.

## 1. The delta

Three lines of `Cargo.toml` and one of `Cargo.lock`. The miniscript `[patch.crates-io]` rev stays: mr's `Cargo.toml` at 3815bb4e still patches miniscript rev `ff4732e5f75aa555682343cb180fa72ee3e8e9d5`, equal to rw's `Cargo.toml:53`.

| file | line | old | new |
|---|---|---|---|
| Cargo.toml | 43 | `# Pinned by git rev to mnemonic-refugium master 32dab049 (PR 163).` | `# Pinned by git rev to mnemonic-refugium master 3815bb4e (PR 179).` |
| Cargo.toml | 44 | `mr-codec = { git = "https://github.com/bg002h/mnemonic-refugium", rev = "32dab049e8848c3a4491d651f3758d540012553e", default-features = false }` | `mr-codec = { git = "https://github.com/bg002h/mnemonic-refugium", rev = "3815bb4e16cdbb6e662752ce10f711004bf3d417", default-features = false }` |
| Cargo.toml | 46 | `# Repeated exactly from mnemonic-refugium's workspace (32dab049): md-codec's own` | `# Repeated exactly from mnemonic-refugium's workspace (3815bb4e): md-codec's own` |
| Cargo.lock | 2934 | `source = "git+https://github.com/bg002h/mnemonic-refugium?rev=32dab049e8848c3a4491d651f3758d540012553e#32dab049e8848c3a4491d651f3758d540012553e"` | `source = "git+https://github.com/bg002h/mnemonic-refugium?rev=3815bb4e16cdbb6e662752ce10f711004bf3d417#3815bb4e16cdbb6e662752ce10f711004bf3d417"` |

The lock line is written by `nix develop .# -c cargo update -p mr-codec` (run in this document's worktree; its output, `logs/update.log`: "Removing mr-codec v0.1.0-alpha.1 (...?rev=32dab049e8848c3a4491d651f3758d540012553e#32dab049)" and "Adding mr-codec v0.1.0-alpha.1 (...?rev=3815bb4e16cdbb6e662752ce10f711004bf3d417#3815bb4e)"; "Locking 1 package"). No other lock line moves. The exact diff, block `fix-D-pin`:

```diff fix-D-pin
diff --git a/Cargo.lock b/Cargo.lock
index 49a9a15..01ca888 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -2931,7 +2931,7 @@ dependencies = [
 [[package]]
 name = "mr-codec"
 version = "0.1.0-alpha.1"
-source = "git+https://github.com/bg002h/mnemonic-refugium?rev=32dab049e8848c3a4491d651f3758d540012553e#32dab049e8848c3a4491d651f3758d540012553e"
+source = "git+https://github.com/bg002h/mnemonic-refugium?rev=3815bb4e16cdbb6e662752ce10f711004bf3d417#3815bb4e16cdbb6e662752ce10f711004bf3d417"
 dependencies = [
  "bip39",
  "bitcoin",
diff --git a/Cargo.toml b/Cargo.toml
index 504d58c..4c5e718 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -40,10 +40,10 @@ refugium-view = { path = "crates/refugium-view" }
 # Plan lane D23 (D23-2): the node client, GUI-free.
 refugium-node = { path = "crates/refugium-node" }
 # mr-codec has no features (MD13 (c)); the offline Sitting screens sit behind mr-gui's own `sitting` feature.
-# Pinned by git rev to mnemonic-refugium master 32dab049 (PR 163).
-mr-codec = { git = "https://github.com/bg002h/mnemonic-refugium", rev = "32dab049e8848c3a4491d651f3758d540012553e", default-features = false }
+# Pinned by git rev to mnemonic-refugium master 3815bb4e (PR 179).
+mr-codec = { git = "https://github.com/bg002h/mnemonic-refugium", rev = "3815bb4e16cdbb6e662752ce10f711004bf3d417", default-features = false }
 
-# Repeated exactly from mnemonic-refugium's workspace (32dab049): md-codec's own
+# Repeated exactly from mnemonic-refugium's workspace (3815bb4e): md-codec's own
 # `[patch]` does not apply to a dependent workspace, and mr-codec's does not
 # either, so the same rust-miniscript rev is patched here.
 # Kept by decision 2026-11-03 (architect miniscript-13-2): no 13.x port; drop
```

(The same diff is the file `/scratch/cache/rw-pin-3815bb4e/bump.patch`; `git apply --check` on a clean checkout of the base passes.)

Left alone, historical (cite the old pin as a past fact): `design/FOLLOWUPS.md:4472,4480,4488,4496`, `design/FIX_xr_send_change_refuge.md:31,77,396,435`, `design/PLAN_w14s4.md:372`, `design/agent-reports/*`, and the doc comment at `crates/refugium-view/tests/regtest_send.rs:338` ("the pinned 32dab049's").

Not in this FIX: `CHANGELOG.md:8-9` (stale, cites `93643997`): section 7's FOLLOWUPS entry.

## 2. The RED row (through rw's public API)

One row, `step5_verify_line_glosses_seeds_you_hold`, in `crates/refugium-view/tests/create_round.rs` (after `xf_card_text_at_save_tmp_survives_autosave`, the last test). It reuses the file's own helper `minted_example()` (a real `api::create` of the example setup at the test tip) and asserts one line three ways: `CreateModel::step5().checklist[1]` (the closing checklist the Create screen shows at step 5), the Minted panel's lines (mr's stdout), and `CreateModel::save_text()` (what "Save as text file" writes). The line is mr-codec's `verify` sentence (section 3, item 4a). It fails on the base for the reason "the old pin lacks the mr fix that glosses SEEDS_YOU_HOLD in the verify sentence" and passes with the bump. It does not test the rev string.

Name: given by review r1 (ruling 1, M-8): it names the text it tests, not a rev. The row pins the line's start and the new clause, not mr's whole sentence, so a later rewording of the rest of mr's sentence does not break it.

```diff fix-R-row
diff --git i/crates/refugium-view/tests/create_round.rs w/crates/refugium-view/tests/create_round.rs
index 343d4a7..6360094 100644
--- i/crates/refugium-view/tests/create_round.rs
+++ w/crates/refugium-view/tests/create_round.rs
@@ -6504,3 +6504,27 @@ fn xf_card_text_at_save_tmp_survives_autosave() {
         card.display()
     );
 }
+
+/// The closing checklist's verify line glosses `SEEDS_YOU_HOLD` (mr-codec
+/// from 3815bb4e; the pin 32dab049 does not), and the Create screen, the
+/// Minted panel and "Save as text file" show that one line alike.
+#[test]
+fn step5_verify_line_glosses_seeds_you_hold() {
+    let (m, out) = minted_example();
+    let s = m.step5().expect("step 5");
+    let line = &s.checklist[1];
+    assert!(
+        line.starts_with(
+            "  - this set is unrecoverable until this card is engraved and `mr verify "
+        ) && line.contains(
+            ", SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, \
+                 comma-separated inside the one pair of quotes, or one pair of quotes each"
+        ),
+        "the checklist's first line: {line}"
+    );
+    assert!(out.iter().any(|l| l == line), "mr's stdout");
+    assert!(
+        m.save_text().unwrap().contains(&format!("{line}\n")),
+        "the saved file"
+    );
+}
```

(The same diff is the file `/scratch/cache/rw-pin-3815bb4e/red-row-1.diff`; `cargo fmt --all --check` passes with it applied.)

Commands, from a worktree of the base, each run as printed (cargo for this repo runs inside `nix develop`; `--locked`, `-j 8`, no `--release`):

```
git apply /scratch/cache/rw-pin-3815bb4e/red-row-1.diff
nix develop .# -c cargo nextest run --locked -j 8 -p refugium-view --test create_round step5_verify_line_glosses_seeds_you_hold
git apply /scratch/cache/rw-pin-3815bb4e/bump.patch
nix develop .# -c cargo nextest run --locked -j 8 -p refugium-view --test create_round step5_verify_line_glosses_seeds_you_hold
```

| step | tree | expected result lines (pasted from `logs/fold_row1_red.log`, `logs/fold_row1_green.log`) |
|---|---|---|
| RED | base + row | `FAIL [   0.036s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold` and `Summary [   0.037s] 1 test run: 0 passed, 1 failed, 124 skipped`; the panic is at `create_round.rs:6516:5`, message `the checklist's first line: ` and the line, ending `..., MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each` (`logs/fold_row1_red.log`) |
| GREEN | base + row + bump | `PASS [   0.038s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold` and `Summary [   0.038s] 1 test run: 1 passed, 124 skipped` (`logs/fold_row1_green.log`) |

## 2b. The second RED row: the classic-slots warning (review r1, I-1)

An Advanced refuge whose Slot table pill is classic writes `slots classic` (`crates/refugium-view/src/create/menu/derive.rs:208-216`, `create/run.rs:158-163`). From 3815bb4e mr-codec warns on its repeated rows (item 6); the pin 32dab049 printed no such warning for a shapes file. The row `s4_advanced_classic_refuge_warns_repeated_rows` is appended after the last test of `crates/refugium-view/tests/create_menu.rs`, in the RED commit beside `fix-R-row`; it goes through `mr_run(&m, ..)` (`m.mint_request(G4_TIP)` plus `api::create`) with Alice and Bob, one Vault, Multisig 2-of-2 with wait 1000, Advanced and `set_refuge_classic(v, true)`. Probe on the base pin: code 0 and two warnings; with the bump: code 0 and a third, the classic-slots warning (reviewer's logs `/scratch/cache/review-fix-rw-pin-3815bb4e/logs/probe_classic_{base,new}.txt`).

```diff fix-R-row-2
diff --git i/crates/refugium-view/tests/create_menu.rs w/crates/refugium-view/tests/create_menu.rs
index 225cf4c..70f7930 100644
--- i/crates/refugium-view/tests/create_menu.rs
+++ w/crates/refugium-view/tests/create_menu.rs
@@ -7217,3 +7217,27 @@ fn xr_s10_shapes_write_fails_after_create_leaves_no_file() {
         "a half-written shapes file was left behind"
     );
 }
+
+/// An Advanced refuge whose Slot table is classic writes `slots classic`, and
+/// mr-codec from 3815bb4e warns on its repeated rows as it does for
+/// `--preset classic`; the pin 32dab049 printed no such warning for a
+/// shapes file.
+#[test]
+fn s4_advanced_classic_refuge_warns_repeated_rows() {
+    let (mut m, a) = alice_only();
+    let b = person(&mut m, "Bob", &[Role::Cosigner]);
+    let v = m.add_refuge(Band::Vault).unwrap();
+    let p = add_path(&mut m, v, &[a, b], PathKind::Multisig);
+    set_wait(&mut m, p, "1000");
+    letters(&mut m, &[(creator_seed(a), 'B'), (cosigner_seed(b), 'G')]);
+    m.set_level(Level::Advanced);
+    m.set_refuge_classic(v, true);
+    let words = [(creator_seed(a), "bacon"), (cosigner_seed(b), "gas")];
+    let (code, err, _) = mr_run(&m, &words, false);
+    assert_eq!(code, 0, "{err}");
+    let w: Vec<&str> = err
+        .lines()
+        .filter(|l| l.starts_with("warning: `slots classic` repeats rows on this template:"))
+        .collect();
+    assert_eq!(w.len(), 1, "{err}");
+}
```

(The same diff is the file `/scratch/cache/rw-pin-3815bb4e/red-row-2.diff`; `cargo fmt --all --check` passes with it applied.)

Commands, from a worktree of the base, each run as printed:

```
git apply /scratch/cache/rw-pin-3815bb4e/red-row-2.diff
nix develop .# -c cargo nextest run --locked -j 8 -p refugium-view --test create_menu s4_advanced_classic_refuge_warns_repeated_rows
git apply /scratch/cache/rw-pin-3815bb4e/bump.patch
nix develop .# -c cargo nextest run --locked -j 8 -p refugium-view --test create_menu s4_advanced_classic_refuge_warns_repeated_rows
```

| step | tree | expected result lines (pasted from `logs/fold_row2_red.log`, `logs/fold_row2_green.log`) |
|---|---|---|
| RED | base + row | `FAIL [   0.038s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows`, panic at `create_menu.rs:7242:5`, `left: 0` `right: 1`, and `Summary [   0.038s] 1 test run: 0 passed, 1 failed, 104 skipped` |
| GREEN | base + row + bump | `PASS [   0.034s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows` and `Summary [   0.034s] 1 test run: 1 passed, 104 skipped` |

## 3. The holder-visible texts that change

Source: `git diff 32dab049 3815bb4e -- crates/mr-codec/src` in the mr clone (saved as `/scratch/cache/rw-pin-3815bb4e/mr.diff`, 21 files, +903 -134), limited to quoted text in `-` lines (the recon's finding; the saved mr.diff line numbers are given). Rust format templates are shown as in source: `{...}` are filled by mr. Where rw shows each text was checked by one probe run (a test that wrote the example's Minted stdout to a file, on the base and with the bump; `logs/probe_base.log`, `logs/probe_new.log`; probe deleted, not in this branch): `diff out_base.txt out_new.txt` shows exactly one changed line, item 4a. Items 1, 2, 3, 5, 6 and 4b do not occur in the example's output on either pin (grep counts in the report). Item 6's classic-slots warning is reached by rw's Advanced menu Create and is run by the row of section 2b; the others are stated from the mr diff, not from an rw run.

### Item 4a: the closing checklist's verify sentence (mr `guard.rs`, mr.diff L898-923), the RED row's subject

Where shown: Create, step 5, closing checklist, first line (`CreateModel::step5().checklist[1]`); it is also one line of the Minted panel and of the text file "Save as text file" writes. Old (base, probe `out_base.txt` line 190, for the example, set id 881b843e8775d317):

```
  - this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network signet --set-id 881b843e8775d317 --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each
```

New:

```
  - this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network signet --set-id 881b843e8775d317 --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each
```

### Item 1: the hot kit's `SEEDS_YOU_HOLD` gloss (mr `app/create/hotrun.rs`, mr.diff L501-502)

Where shown: the hot (creator) kit's notes, in the Minted panel, the kit card and the saved kit file, for a kit with a hot seat. Not reached by the example. Old template:

```
"SEEDS_YOU_HOLD seed {l} and every other seed your role lists that has no passphrase of its own, a seed with its own passphrase given by its seat's plate or record in `--keys`; KEY_1, KEY_2 and so on the plate or record of each seat your kit holds one for, the hot seat's mk1 plate included, one quoted value each"
```

New template:

```
"SEEDS_YOU_HOLD seed {l} and every other seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each, a seed with its own passphrase given by its seat's plate or record in `--keys`; KEY_1, KEY_2 and so on the plate or record of each seat your kit holds one for, the hot seat's mk1 plate included, one quoted value each"
```

### Item 2: the `mr current` line of a kit (mr `app/create/policy.rs`, mr.diff L600-601)

Where shown: the kit notes of a card that has a `mr current` line (the example's stdout has one such line, unchanged, because `{chain_cards}` is empty there). The new tail is the cards of the set appended as ` --card ...` on an addendum (chain) card only. Old template:

```
- "choose your receiving epoch with `mr current {}{} --network {network} --height HEIGHT --time TIME --lead LEAD`, HEIGHT and TIME the chain tip's and LEAD your lead"
```

New template (third `{}` is empty, or a space and `mr_codec::chain_text::chain_cards(chain)`):

```
+ "choose your receiving epoch with `mr current {}{} --network {network} --height HEIGHT --time TIME --lead LEAD{}`, HEIGHT and TIME the chain tip's and LEAD your lead"
```

rw's Create has no addendum path (grep of `addendum` in `crates/*/src` finds none in `create/`), so rw's own Create output does not change; the line changes only for a card of a set with an addendum.

### Item 3: the kit bag listing (mr `app/create/kitrun.rs`, mr.diff L557-562)

Old: `format!("  sheet in the bag: {}", nb.line(l))`. New: `format!("  sheet in the bag: {}", m.unwrap_or_else(|| l.clone()))` where `m` is the line mapped to the typed numbering, except the lines of the re-mint sheet's shapes file (after the head line "the shapes file, in full, every block verbatim", each blank or indented), which are printed as the file is given. The wording stays; the line changes only for a sheet of a shapes file. The example's two `sheet in the bag` lines are identical on both pins (probe).

### Item 4b: the root-mode `verify` line, T20c (mr `error.rs` `t20_line_chain`, mr.diff L802-803)

Where shown: mr's root-mode day-0 `verify` line. rw has no root-mode path (no `root mode` or `t20_line` in `crates/*/src`), so no rw screen shows it. Finished (the recon cut it at 190 characters). Old:

```
"after `create`, export each seat's key again now from its loaded signer (a co-signer exports again from theirs; not the file given to `create`, which T20c already checked; a seat whose signer is not at this sitting: its mk1 plate) and run `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"SEEDS_YOU_HOLD\" --keys \"KEY_1\" \"KEY_2\"{cards}`, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`): it passes when it exits 0 and prints, for your seat, a line beginning `record <k> → seat @<i>` (a `, sc:…` suffix follows; it is the seat check, not a failure). If your signer's export has no fingerprint (you wrote `00000000` for `create`), write in its place the fingerprint `create` printed for that seat, as `[<fp>/<path>]XPUB`: a record left at `00000000` always fails this line. Deposit nothing until it passes. Never leave a seed out of `--seeds` to make this line pass. If it fails, never wipe a signer that holds someone else's seed (an heir's, a co-signer's, or yours from before); for a word set `mr child` printed (`mr child`, on the offline computer, and its prompt are where the root's passphrase is typed, never this line or a signer): {T23}; {}",
```

New:

```
"after `create`, export each seat's key again now from its loaded signer (a co-signer exports again from theirs; not the file given to `create`, which T20c already checked; a seat whose signer is not at this sitting: its mk1 plate) and run `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"SEEDS_YOU_HOLD\" --keys \"KEY_1\" \"KEY_2\"{cards}`, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`): it passes when it exits 0 and prints, for your seat, a line beginning `record <k> → seat @<i>` (a `, sc:…` suffix follows; it is the seat check, not a failure). If your signer's export has no fingerprint (you wrote `00000000` for `create`), write in its place the fingerprint `create` printed for that seat, as `[<fp>/<path>]XPUB`: a record left at `00000000` always fails this line. Deposit nothing until it passes. Never leave a seed out of `--seeds` to make this line pass. If it fails, never wipe a signer that holds someone else's seed (an heir's, a co-signer's, or yours from before); for a word set `mr child` printed (`mr child`, on the offline computer, and its prompt are where the root's passphrase is typed, never this line or a signer): {T23}; {}",
```

### Item 5: the `mr current` command printed by a refusal (mr `handout.rs`, mr.diff L924-980)

Old: ` --min-lead {d}`, `d` the whole days from `call.min_lead_days: Option<u32>`, printed when the run's lead is not 30. New: ` --min-lead {m}`, `m` the run's lead as given (`call.min_lead: Option<&str>`: `address`'s and `member`'s whole days, `current`'s own text, so `36h` stays `36h`), printed when it is not 30 days; and, when the run was given a set with an addendum, a ` --card ...` tail for each other card of the set. For the default and whole-day leads the printed command is unchanged. Whether and where rw shows it was not run (rw calls `mr_codec::api::address`); no rw row or spec sentence quotes it.

### Item 6: new refusals and warnings (new text, no old)

- `SeatNoFingerprintKnownLetterShared(n)` (mr `error.rs`, mr.diff L794-810): `seat {n}: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint`. The old, unchanged `SeatNoFingerprintKnown` ends `, or pass `--no-fingerprints``; the new text drops that clause where the flag run would be refused.
- `LetterNotComparedNoFingerprints{a,b,letter,upgrade,follows}`: `seat @{a} and seat @{b} have letter {letter}, but `{verb}` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, {remedy}` (`{verb}` is `upgrade` or `create`; `{remedy}` is mr's `no_tlv_letter_remedy`).
- `ListedFingerprintNoSeat{name,seed,letter}`: `role {name} lists seed {seed}, but seed {letter} fills no seat of this card, so no seat's fingerprint can confirm it: write `{letter}`, the letter alone`.
- `--shapes` block 0 order refusals (mr.diff L239 and L266): "`--shapes` block 0 is the new card's shape 0, ..." and "`--shapes` block 0 is the card's shape 0, ..." (two long texts; read them in mr.diff).
- A new warning, not a changed one: at 32dab049 the classic-repeat warning is printed for `--preset classic` only; from 3815bb4e a `--shapes` block whose slot table is `slots classic` gets it too (mr.diff L459-487), worded `slots classic`, `slots none` and `slots FILE` in place of `--preset classic`, `--preset none` and `--slots` (mr.diff L617-631), and named `shape {k}: ` on a card of two or more shapes. rw reaches it: an Advanced refuge whose Slot table pill is classic writes `slots classic` (`create/menu/derive.rs:208-216`), so step 5's Minted screen shows one more amber warning (SPEC_ui_refugium_wallet.md item 5 of the Minted screen) and "Save as text file" writes it. Its remedy names shapes-file keywords; `slots FILE` has no control in the GUI, as the preset path's `--slots` already has none (FOLLOWUPS `rw-classic-warning-shapes-keywords`). Row `s4_advanced_classic_refuge_warns_repeated_rows` pins its start.

These are reached through `api::create` and `api::address`/`export` and are shown by rw as mr's text; only the classic-slots warning has a row (section 2b); no rw row quotes the others.

### No rw sentence or test quotes an old text

The greps below were run in the worktree (base) and found nothing that quotes an old text; their hits are rw's own sentences or a different mr text:

```
bash -c 'grep -rnE "unrecoverable until|comma-separated inside|one pair of quotes|passphrase of its own|sheet in the bag|choose your receiving epoch|no master fingerprint known" crates design --include=*.rs --include=*.md --include=*.slint --include=*.tsv --exclude-dir=agent-reports --exclude-dir=target'
```

Result: no line quotes an old text. (A `--min-lead` grep finds `design/SPEC_ui_refugium_wallet.md:4125,5268`, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md:1059` and `design/FOLLOWUPS.md:5846`: they name the flag, not the printed command.) `design/SPEC_ui_refugium_wallet.md:5184` quotes a different mr text (the `MR1_CARD` placeholder refusal). `crates/refugium-view/src/create/texts.rs:556-561` and `design/SPEC_ui_refugium_wallet.md:4931` are rw's own legend for `SEEDS_YOU_HOLD`, a different sentence from item 1's; `design/SPEC_w14s2_s6_kits.md:243-290,484-498` describe the kit notes without quoting a changed string. No spec or test is part of the delta.

## 4. The tests that change

None. The recon ran the whole suite on the bumped tree (`/scratch/cache/recon-rw-pin-3815bb4e/logs/suite.log`): `Summary [  85.997s] 1084 tests run: 1084 passed (1 slow), 16 skipped`, exit 0, 0 FAIL lines; `sitting.log`: `341 tests run: 341 passed (1 slow), 15 skipped`; regtest 17 of 17 (Core 31.1) and 3 of 3 (Core 26.0). The four "pinned mr text" rows of `refugium-view/tests/wizard_texts.rs` pass (they read mr's own constants, which this range does not change). Two tests are added: the section 2 row and the section 2b row (the suite then runs 1086).

## 5. The planted-fault table

| # | plant | failing line |
|---|---|---|
| 1 | the bump undone (base `Cargo.toml` and `Cargo.lock`, row applied) | `FAIL [   0.036s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold`, panic at `create_round.rs:6516:5`, message `the checklist's first line: ` and the line (`logs/fold_row1_red.log`) |
| 1b | the bump undone (base `Cargo.toml` and `Cargo.lock`, section 2b's row applied) | `FAIL [   0.038s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows`, panic at `create_menu.rs:7242:5`, `left: 0` `right: 1` (`logs/fold_row2_red.log`) |
| 2 | half the bump: `Cargo.toml` changed, `Cargo.lock` not (row applied) | `error: the lock file /scratch/cache/wt-rw-pin-3815bb4e/Cargo.lock needs to be updated but --locked was passed to prevent this`, exit 102 (`logs/plant_tomlonly.log`) |

Plant 2 shows that the lock line is part of the delta: the `--locked` gate refuses a `Cargo.toml`-only bump.

## 6. Not run here; left to CI on the build's PR

Windows (windows-gnu clippy and nextest), the xvfb job, cargo-deny (`deny.toml:54` allows the repository URL only, no rev) and the Nix package builds (`flake.nix` vendors from `Cargo.lock` by crane `vendorCargoDeps`, with no `outputHashes` entry for mr-codec, so no hash is edited; a Nix build of it is unrun). The build also runs the repo's CI commands once on its head, each to its own file, from the worktree:

```
nix develop .# -c cargo nextest run --locked -j 8 --workspace --all-targets --no-fail-fast
nix develop .# -c cargo nextest run --locked -j 8 -p mr-gui --features sitting --all-targets --no-fail-fast
nix develop .# -c cargo test --locked --workspace --doc
nix develop .# -c cargo clippy --locked --workspace --all-targets -- -D warnings
nix develop .# -c cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings
nix develop .# -c cargo fmt --all --check
nix develop .# -c bash scripts/codec-check.sh
nix develop .# -c bash scripts/codec-check.sh --self-test
nix develop .# -c bash scripts/sitting-feature-check.sh
nix develop .# -c bash scripts/sitting-feature-check.sh --self-test
bash ci/code-docs-check.sh
nix develop .# -c scripts/regtest.sh /scratch/cache/rw-core-cache/run.AiELEM/bitcoin-31.1/bin
nix develop .# -c scripts/regtest.sh /scratch/cache/rw-core-cache/run.PkUKAc/bitcoin-26.0/bin
```

(The two Core directories are the cached, hash-checked extracts listed in `/scratch/cache/rw-core-cache/paths`.) The review (r1, I-2) ran this block as printed on head + `bump.patch` + both rows: all 13 commands rc 0; nextest `1086 tests run: 1086 passed (1 slow), 16 skipped`; sitting `341 tests run: 341 passed (1 slow), 15 skipped`; `regtest: Core 310100: 17 of 17 rows passed`; `regtest: Core 260000: 3 of 3 rows passed`. This fold did not rerun the block.

## 7. FOLLOWUPS entries (for the build to append to `design/FOLLOWUPS.md`)

```
## rw-changelog-stale-pin

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/recon-rw-pin-bump-3815bb4e.md` (section 1)
- Owed: `CHANGELOG.md:8-9` says the wallet links `mr-codec` at `93643997`; the pin is `3815bb4e` after design/FIX_mr_codec_pin_3815bb4e.md. Fix: replace "at `93643997` (pinned in `Cargo.lock`)" with "by git rev (pinned in `Cargo.lock`)".

## rw-classic-warning-shapes-keywords

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (I-1)
- Owed: from mr-codec 3815bb4e, an Advanced refuge with the classic Slot table gets mr's warning "`slots classic` repeats rows on this template: ... `slots none` gives one slot, and `slots FILE` a table whose rows differ" on step 5; the GUI has the Slot table pills none and classic and no slot-table file, as the preset path's "`--slots` a table" already has none. Decide whether the Minted screen glosses these keywords (a legend line in the placeholder-legend style) or shows the warning as it is.

## rw-pin-3815bb4e-r1-m1

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-1)
- Owed: section 3 limits itself to quoted text in `-` lines and leaves out lost_text.rs (mr.diff L1430-1490: the `--held` value, "counted as gone", "at least N"). rw never calls `api::lost` (its `mr_codec::api` calls are create, address, verify and export), so these texts are unreachable; section 3 does not say so. Not fixed.

## rw-pin-3815bb4e-r1-m2

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-2)
- Owed: item 4b says "rw has no root-mode path", which is not true: the mr-gui Sitting has root cores (`crates/mr-gui/src/sitting/root.rs:10-13`). The real reason is that rw's `CreateRequest` never sets `root` (`create/run.rs:154-193`). Not fixed.

## rw-pin-3815bb4e-r1-m3

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-3)
- Owed: item 5 says "Whether and where rw shows it was not run"; it can be settled by reading: rw sets no `min_lead` and passes no chain, so the printed command is unchanged in rw. Not fixed.

## rw-pin-3815bb4e-r1-m4

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-4)
- Owed: the sentence "These are reached through `api::create` and `api::address`/`export`" after item 6 is too broad. Only the classic warning and the no-fingerprint text can be reached from rw; the `--shapes` block 0 refusals, `ListedFingerprintNoSeat` and `LetterNotComparedNoFingerprints` cannot (rw numbers seats in plane, path and person order, `create/menu/derive.rs:34-63`; it writes letters only, `create/mod.rs:2903-2920`; its `CreateRequest` sets neither `--no-fingerprints` nor a chain, `create/run.rs:154-193`). The block 0 refusals need not be pasted in full, but item 6 does not say they are unreachable. Not fixed.

## rw-pin-3815bb4e-r1-m5

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-5)
- Owed: item 3 describes the changed bag lines only; it also changes the kit notes (`print_kits`, `kit_views`, mr.diff L289-300 and L489-497). With rw's identity numbering there is no visible change; item 3 does not say so. Not fixed.

## rw-pin-3815bb4e-r1-m6

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-6)
- Owed: section 6 calls a subset of the repo's CI commands "the full gate"; its printed bare `scripts/regtest.sh` exits at once with its usage line (it needs the Core directory), and the list leaves out the `sitting` nextest and clippy, the doc tests, the `codec-check.sh` and `sitting-feature-check.sh` self-tests and `ci/code-docs-check.sh`. Not fixed.

## rw-pin-3815bb4e-r1-m9

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-9)
- Owed: rw's `SEEDS_YOU_HOLD` legend (`create/texts.rs:554-563`, SPEC_ui_refugium_wallet.md:4931-4933, "the seed words ... of whoever runs the command") now sits on the step 5 panel beside mr's narrower gloss (no seed with its own passphrase). It is not contradictory, but a holder who reads only the legend may put a passphrase seed in `--seeds`. File it for the legend's next fold. Not fixed.

## rw-pin-3815bb4e-r1-n2

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (N-2)
- Owed: the grep printed in section 3 has no hit in `create/texts.rs` (the phrase breaks across L546-547), yet the text after it reads as if `texts.rs:556-561` were a hit. Not fixed.

## rw-pin-3815bb4e-r1-n3

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (N-3)
- Owed: section 8 step 2's "apply `fix-D-pin` (run `cargo update -p mr-codec` rather than editing the lock by hand ...)" reads two ways. The review's wording: "edit the three `Cargo.toml` lines of section 1, run `nix develop .# -c cargo update -p mr-codec`, and check that `git diff Cargo.toml Cargo.lock` equals `fix-D-pin`." Not fixed.
```

## 8. Build order

1. RED commit: apply `fix-R-row` and section 2b's row; both RED lines.
2. GREEN commit: apply `fix-D-pin` (run `cargo update -p mr-codec` rather than editing the lock by hand and check the diff equals the block); section 2's GREEN line and section 2b's; section 7's entries in `design/FOLLOWUPS.md`.
3. The commands of section 6 once on the head, each to its own file, grepped.
