# FIX_xr_create_entry_shapes: each Create entry keeps its own inputs, and Build my own says why its working file failed (four items)

- Track: small fix (RULES-main "Process"). It adds two spec sentences (section 3), adds no flag, type or command, touches only refugium-wallet, and changes no `mr` or `md-cli` flag or printed text (no toolkit manual change). A draft's format does not change (ruling s7 OQ-1).
- Base: refugium-wallet 569889ab4b47530f2957b480206b6ed9c376c5d8 (`fix/saveload-test-pins`, rw PR #105, test-only, over main 5fb33a1b). #105 changes none of the files below except by appending to other test files, so the line numbers below hold on main 5fb33a1b too. Line numbers are from the base.
- Source and rulings (they bind and are not re-decided here): coordinator `agent-reports/xr-grade-rw.md`, section 1 (grades: s7 I-1 Critical; s10 I-1 Important, absorbing s7 M-3 and s10 N-1's partial-file half; s7 M-2 Minor, fixed inline), section 2 FIX-rw-2 and FIX-rw-3 (joined here), section 3a (s7 OQ-1: a draft saved in Build my own does not keep the Preset seats; after a load the other entry's seats start empty), and section 5 (FIX-rw-2 lands before FIX-rw-3: both add a `CreateModel` field and a line after `cards_minted: _,` in `create/draft.rs`; here item A's blocks come first and item B's apply on top).
- Gate: `scripts/xr-create-entry-fix-gate.sh`. It extracts this document's `diff fix-*` blocks and runs every row below (section 9).

## 1. The items

| # | item key | finding | what changes |
|---|---|---|---|
| 1 | a | s7 I-1 (Critical) | A switch from the Preset entry to Build my own and back gives the Preset seats back as the holder left them. After a draft saved in Build my own is loaded, a switch to a preset starts the Preset seats empty, never Build my own's letters |
| 2 | a2 | s7 M-2 (Minor, inline) | `hot_cold_seed` is Build my own's: a preset neither offers its tick (`consent_offers`) nor sends it (the request's `hot_cold_seed`) |
| 3 | b | s10 I-1 with s7 M-3 (Important) | When Build my own's working file (the shapes file) cannot be written, no `api::create` call is made: Mint ends with the wallet's text, and the path line shows it in place of its waiting text |
| 4 | b2 | s10 N-1 (Nit, inline) | `write_shapes` removes the file it made when `write_all` fails |

Item keys tag the blocks: ```` ```diff fix-<kind>-<key> ````. Kind D is production code and R is a new row; no test that is on the base changes (section 6). The build applies the blocks in document order: D-a, D-a2, D-b, D-b2, R-a, R-b. Each one applies with `git apply --recount` (the gate does this).

Commits: RED = blocks R-a and R-b (section 7's RED tree); GREEN = blocks D-a, D-a2, D-b and D-b2, with the spec delta S1 and S2 (section 3). After S1 and S2 are applied to the spec file, rerun the gate's `proof`; its text check line must end `(spec file: S2 present )`.

## 2. What the holder sees

- **a.** In the Preset entry, a holder who picks Build my own and then picks a preset again finds step 2's seat pickers as they left them, with their first-word ticks. Build my own's first-word ticks are kept the same way across a switch to a preset and back. Every key field is still cleared by each switch, with the step 1 notice when a field held text (S4-1, unchanged). On the base the seats came back empty after a bare round trip, and after Build my own's step 4 letters were set they came back holding Build my own's letters in Build my own's seat order, so step 2's gate was on and Mint would mint a seat binding the holder never chose (2of3-heir, chosen B, F, G, P: "Key 3 of 3" got the Heir's seed P, and "Heir" got the co-signer's seed G). After a draft saved while Build my own was the entry is loaded, a switch to a preset starts the seat pickers empty, and step 2's gate reads "Choose the seed for Key 1 of 3." (2of3-heir). After loading a draft saved in a preset, a switch to Build my own starts its first-word checks unticked: Build my own has no seat pickers (S4-3, "no seat pickers. Letters move to step 4"), and its people, refuges and letters are the draft's, as on the base.
- **a2.** On a preset, in Guided or Advanced, the `hot_cold_seed` tick ("I accept: …" naming the seeds) is not shown, even after a Build my own refusal named it or the holder ticked it there, and a preset's Mint does not send `--hot-cold-seed`. Back in Build my own the tick is as the holder left it. On the base the tick stayed offered on the preset, its label named Build my own's seeds, and a ticked one went with the preset's Mint (mr then warns that the flag changes nothing).
- **b.** In Build my own, when the computer's temporary folder is missing, full or not writable, pressing Mint makes no call and mints nothing; it ends as S4-9's refusal does, with the text "Refugium could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again.". The path line shows the same text in place of its waiting text. On the base mr was asked anyway, without the file, and refused with "mr: create needs a template, or --template-preset NAME", a remedy the holder cannot follow in the wallet. The text is approved by Brian (2026-11-12) (section 10).
- **b2.** No change on screen. A working file whose write fails is removed from the temporary folder rather than left half-written.

## 3. Spec delta (design/SPEC_w14s2_s4_create.md)

**S1 (L74, S4-1, the entry switch).** The sentence stays and gains one after it.

Old:
> A switch between the two entries keeps each entry's inputs separately for the session.

New:
> A switch between the two entries keeps each entry's inputs separately for the session. A draft saved in Build my own does not keep the Preset seat choices: after loading it, a switch to a preset starts the Preset seat choices empty, and after loading a draft saved in a preset, a switch to Build my own starts its first-word checks unticked. (Every draft keeps Build my own's letters.)

**S2 (L635-637, "The request", the `shapes` item).** The item gains one sentence.

Old:
> - `shapes` = the path of the file, written fresh for each call into a new file under the
>   OS temporary directory and removed after the call returns. It holds templates and
>   names, no key.

New:
> - `shapes` = the path of the file, written fresh for each call into a new file under the
>   OS temporary directory and removed after the call returns. It holds templates and
>   names, no key. When the file cannot be written, the call is not made: Mint ends as S4-9's refusal does, and the path line shows in place of its waiting text, the text "Refugium could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again."

Item a2 needs no spec sentence: SPEC_ui §8.3 already leaves `hot_cold_seed` at its default outside Build my own (design/SPEC_ui_refugium_wallet.md:4830, "Build my own sets `shapes` and offers `hot_cold_seed` as a fifth consent"), and S1's sentence above it ("keeps each entry's inputs separately") is the same root. Item b2 needs none: L636 already says the file is removed.

## 4. Code delta

### 4.1 a: the Preset seats kept across Build my own (crates/refugium-view/src/create/mod.rs :640, :747, :1041, :2066; create/draft.rs :275)

The ruled amended patch (coordinator report section 2 FIX-rw-2; `/scratch/cache/xr-grade-rw/plants/fix-s7-I1-amended.patch`), unchanged but for one line: rustfmt puts the `preset_kept` assignment in `choose_build_my_own` on one line (the patch's two-line form fails `cargo fmt --all --check`). A new `CreateModel` field `preset_kept` holds the Preset seats and first-word ticks while Build my own is the entry. `choose_build_my_own` takes the seats into it; `choose_preset`, coming back from Build my own, takes them out, or starts empty when nothing is kept (a model loaded from a draft starts with `preset_kept: None`, because `from_draft` builds a new model, draft.rs:311). A second new field `bmo_first_words` keeps Build my own's first-word ticks the other way round: `choose_preset`, leaving Build my own, takes them into it, and `choose_build_my_own` gives them back when it holds some. The draft holds neither field (`preset_kept: _`, `bmo_first_words: _`), so a draft file is unchanged. The reviewer's unamended patch kept Build my own's seats when nothing was kept; the gate's PA2 plant puts that back and shows the draft row failing.

```diff fix-D-a
diff --git a/crates/refugium-view/src/create/draft.rs b/crates/refugium-view/src/create/draft.rs
index fed700f..c79eb8c 100644
--- a/crates/refugium-view/src/create/draft.rs
+++ b/crates/refugium-view/src/create/draft.rs
@@ -273,6 +273,7 @@ impl CreateModel {
             open_details: _,
             mints_minted: _,
             cards_minted: _,
+            preset_kept: _,
+            bmo_first_words: _,
         } = self;
         let v = json!({
             "schema": SCHEMA,
diff --git a/crates/refugium-view/src/create/mod.rs b/crates/refugium-view/src/create/mod.rs
index d6fd583..3c7065d 100644
--- a/crates/refugium-view/src/create/mod.rs
+++ b/crates/refugium-view/src/create/mod.rs
@@ -640,6 +640,9 @@ pub struct CreateModel {
     mints_minted: u64,
     /// The Mints that gave a card other than the one kept (SL-11's setup key).
     cards_minted: u64,
+    /// The Preset entry's seat letters and first-word ticks while Build my own
+    /// is the entry (S4-1: each entry's inputs are kept separately).
+    preset_kept: Option<(Vec<Option<char>>, BTreeSet<char>)>,
+    /// Build my own's first-word ticks while a preset is the entry (the same
+    /// rule, the other way round).
+    bmo_first_words: Option<BTreeSet<char>>,
 }
 
 impl Default for CreateModel {
@@ -747,6 +750,7 @@ impl CreateModel {
             open_details: BTreeSet::new(),
             mints_minted: 0,
             cards_minted: 0,
+            preset_kept: None,
+            bmo_first_words: None,
         }
     }
 
@@ -1041,6 +1045,7 @@ impl CreateModel {
         if self.entry != Entry::BuildMyOwn {
             // Every key field goes with the switch; the notice is the step 1
             // one when a field held text.
+            self.preset_kept = Some((std::mem::take(&mut self.seats), self.first_words.clone()));
+            // Back from a preset: the ticks Build my own kept, or none (a
+            // draft keeps one entry's ticks only; S4-1 is for the session).
+            self.first_words = self.bmo_first_words.take().unwrap_or_default();
             let held = self.clear_all_keys();
             self.entry = Entry::BuildMyOwn;
             self.step1_changed();
@@ -2066,6 +2071,13 @@ impl CreateModel {
             return false;
         };
         if self.preset != Some(p) || self.entry != Entry::Preset {
+            // Back from Build my own: the Preset seats it kept, or none (a
+            // draft keeps one entry's seats only; S4-1 is for the session).
+            if self.entry == Entry::BuildMyOwn {
+                self.bmo_first_words = Some(std::mem::take(&mut self.first_words));
+                let (seats, ticks) = self.preset_kept.take().unwrap_or_default();
+                self.seats = seats;
+                self.first_words = ticks;
+            }
             self.preset = Some(p);
             self.entry = Entry::Preset;
             self.step1_changed();
```

### 4.2 a2: hot_cold_seed in Build my own only (crates/refugium-view/src/create/mod.rs :2923, :3714)

`consent_offers` drops `HotColdSeed` unless Build my own is the entry, and the Preset branch of `inputs` sends `hot_cold_seed` false. The tick itself stays in `consents`, so it is there again in Build my own. Filtering in `inputs` also keeps it out of the Mint's recorded consents (run.rs:295), so a preset card's Save never waits on it.

```diff fix-D-a2
diff --git a/crates/refugium-view/src/create/mod.rs b/crates/refugium-view/src/create/mod.rs
index 3c7065d..dd7a4b7 100644
--- a/crates/refugium-view/src/create/mod.rs
+++ b/crates/refugium-view/src/create/mod.rs
@@ -2932,7 +2932,12 @@ impl CreateModel {
             seat_map,
             heir_card,
             keys: self.keys_values(),
-            consents: self.consents,
+            // Build my own's `hot_cold_seed` tick stays with that entry.
+            consents: {
+                let mut c = self.consents;
+                c[Consent::HotColdSeed.index()] = false;
+                c
+            },
             creator_letters: None,
             shapes: None,
         }
@@ -3724,6 +3729,9 @@ impl CreateModel {
         Consent::EVERY
             .into_iter()
             .filter(|c| self.level == Level::Advanced || *c == Consent::HotColdSeed)
+            // `hot_cold_seed` is Build my own's (UI §8.3 "Fields left at
+            // their default"): a preset neither offers nor sends it.
+            .filter(|c| *c != Consent::HotColdSeed || self.entry == Entry::BuildMyOwn)
             .filter(|c| self.named[c.index()] || self.consents[c.index()])
             .map(|c| ConsentOffer {
                 consent: c,
```

### 4.3 b: no call without the shapes file (crates/refugium-view/src/create/run.rs :104, :227, :304; create/mod.rs :619, :734, :781, :3231, :3283; create/draft.rs :262)

The s10 reviewer's patch as written (`/scratch/cache/xr-s10/red/I-1-fix.patch`; its added lines unchanged). The holder text is ONE named constant, `SHAPES_FILE_TEXT` in run.rs. `run_path_call` makes no call when Build my own's request lost its shapes file, and gives the text as `PathDone.refusal`; `finish_path_call` keeps it in a new `CreateModel` field `path_text`, which `path_line` shows as `PathLine::Waiting` and every steps-1-or-2 change clears. `run_mint` sets the text as its refusal in place of the call. After a working-file refusal `path` stays `None`, so the path line call is tried again at the next node change.

```diff fix-D-b
diff --git a/crates/refugium-view/src/create/draft.rs b/crates/refugium-view/src/create/draft.rs
index c79eb8c..8a7cad5 100644
--- a/crates/refugium-view/src/create/draft.rs
+++ b/crates/refugium-view/src/create/draft.rs
@@ -260,6 +260,7 @@ impl CreateModel {
             key_ids,
             current,
             path: _,
+            path_text: _,
             generation: _,
             path_generation: _,
             consents: _,
diff --git a/crates/refugium-view/src/create/mod.rs b/crates/refugium-view/src/create/mod.rs
index dd7a4b7..7ad6d55 100644
--- a/crates/refugium-view/src/create/mod.rs
+++ b/crates/refugium-view/src/create/mod.rs
@@ -619,6 +619,9 @@ pub struct CreateModel {
     key_ids: Vec<(menu::seeds::SeedId, Option<char>)>,
     current: u8,
     path: Option<run::Called>,
+    /// A path line call that was not made, with its text (Build my own: the
+    /// shapes file could not be written).
+    path_text: Option<String>,
     /// Moves on every change to steps 1 to 3 and on a dropped consent; a
     /// call made before a change gives no result (STOP 8's defence for a
     /// Mint).
@@ -737,6 +740,7 @@ impl CreateModel {
             keys: Vec::new(),
             current: 1,
             path: None,
+            path_text: None,
             generation: 0,
             path_generation: 0,
             consents: [false; 5],
@@ -785,6 +789,7 @@ impl CreateModel {
         if paths {
             self.path_generation += 1;
             self.path = None;
+            self.path_text = None;
         }
         self.clear_card();
         self.sanitize_picker();
@@ -3248,7 +3253,8 @@ impl CreateModel {
     /// 1 or 2 is dropped (the next opening calls again).
     pub fn finish_path_call(&mut self, done: PathDone) {
         if done.generation == self.path_generation {
-            self.path = Some(done.result);
+            self.path = done.result;
+            self.path_text = done.refusal;
         }
     }
 
@@ -3300,6 +3306,9 @@ impl CreateModel {
         if node.state() != &NodeState::Synced {
             return PathLine::Waiting(path_waits(node.state().name()));
         }
+        if let Some(t) = &self.path_text {
+            return PathLine::Waiting(t.clone());
+        }
         let Some(r) = &self.path else {
             return PathLine::Waiting(path_waits(node.state().name()));
         };
diff --git a/crates/refugium-view/src/create/run.rs b/crates/refugium-view/src/create/run.rs
index 13845df..8c951c2 100644
--- a/crates/refugium-view/src/create/run.rs
+++ b/crates/refugium-view/src/create/run.rs
@@ -104,6 +104,12 @@ fn write_shapes(text: &str) -> Option<std::path::PathBuf> {
     None
 }
 
+/// Build my own: the shapes file could not be written, so `api::create` is not
+/// called (a request without it would be refused by mr for another reason).
+pub(crate) const SHAPES_FILE_TEXT: &str = "Refugium could not write its working file in this \
+     computer's temporary folder, so mr was not asked and nothing was minted. Free some space \
+     there, or make it writable, then try again.";
+
 /// The least seconds a Secondary heir path's Date may lie past the tip's time
 /// (455 days, plus the 65,535-unit older() granularity; U9, S4-9).
 const SECONDARY_DATE_GAP: u64 = 39_321_000;
@@ -227,15 +233,21 @@ pub struct PathCall {
 /// A path line call's result, for [`crate::create::CreateModel::finish_path_call`].
 #[derive(Debug)]
 pub struct PathDone {
-    pub(crate) result: Called,
+    /// `None` when the call was not made (`refusal`).
+    pub(crate) result: Option<Called>,
     pub(crate) generation: u64,
+    /// Build my own: the shapes file could not be written.
+    pub(crate) refusal: Option<String>,
 }
 
 /// Run a path line call (on a `STACK_BYTES` thread). It makes no Core call.
 pub fn run_path_call(c: PathCall, api: &dyn CreateApi) -> PathDone {
+    let req = c.inputs.request(Some(c.tip), false);
+    let unwritten = c.inputs.shapes.is_some() && req.shapes.is_none();
     PathDone {
-        result: call(api, c.inputs.request(Some(c.tip), false), Some(c.tip)),
+        result: (!unwritten).then(|| call(api, req, Some(c.tip))),
         generation: c.generation,
+        refusal: unwritten.then(|| SHAPES_FILE_TEXT.to_owned()),
     }
 }
 
@@ -304,7 +316,13 @@ pub fn run_mint(
                 if refusal.is_some() {
                     None
                 } else {
-                    Some(call(api, inputs.request(Some(tip), true), Some(tip)))
+                    let req = inputs.request(Some(tip), true);
+                    if inputs.shapes.is_some() && req.shapes.is_none() {
+                        refusal = Some(SHAPES_FILE_TEXT.to_owned());
+                        None
+                    } else {
+                        Some(call(api, req, Some(tip)))
+                    }
                 }
             }
             _ => None,
```

### 4.4 b2: a half-written shapes file is removed (crates/refugium-view/src/create/run.rs :97)

On the base `f.write_all(...).ok()?` returns before anything removes the file. The file is closed first so that Windows can remove it.

```diff fix-D-b2
diff --git a/crates/refugium-view/src/create/run.rs b/crates/refugium-view/src/create/run.rs
index 8c951c2..0d0e9b0 100644
--- a/crates/refugium-view/src/create/run.rs
+++ b/crates/refugium-view/src/create/run.rs
@@ -94,7 +94,13 @@ fn write_shapes(text: &str) -> Option<std::path::PathBuf> {
             .open(&path)
         {
             Ok(mut f) => {
-                f.write_all(text.as_bytes()).ok()?;
+                if f.write_all(text.as_bytes()).is_err() {
+                    // A half-written file is not left behind (closed first,
+                    // so Windows can remove it).
+                    drop(f);
+                    let _ = std::fs::remove_file(&path);
+                    return None;
+                }
                 return Some(path);
             }
             Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
```

## 5. New rows

All nine rows go into `crates/refugium-view/tests/create_menu.rs` and keep the names the coordinator report gives them (the B2 row's name is this FIX's). They use the file's own helpers `add_path` (:632), `letters`, `creator_seed`, `emerg`, `heir_seed`, `G4_TIP` (:1716, the reviewer's `TIP`, same value), `NOW` (:24, same value), `example`, `ready`, `connected`, `press`, `Rec`, `Fake` and `big`.

### 5.1 a and a2 (after `s4p_entry_and_step1_rules`, :463-506)

From `/scratch/cache/xr-s7/red/xr_s7_entry_switch.rs` (2 rows), `/scratch/cache/xr-grade-rw/red/xr_grade_draft_switch.rs` (1 row) and `/scratch/cache/xr-s7/red/xr_s7_minors.rs` (`xr_s7_hot_cold_consent_leaks_into_preset`), with these changes:

- One helper, `xr_s7_bmo_vault`, holds the Build my own Vault setup the switch row and the draft row both made inline, through the file's `letters` helper.
- The draft row loads the draft into the same model (which holds kept Preset seats) rather than a new one, and asserts the ruled result, the seat pickers empty and step 2's gate "Choose the seed for Key 1 of 3.", where the grader's row accepted the holder's own seats too. It is RED on the base for the same reason.
- `xr_s7_preset_setup` also ticks the first word of seed F (through a new helper, `xr_s7_ticked`), and the round-trip row asserts that tick after the return. The round-trip row ends with a direct change from the set-up preset to `owner-heir`, which keeps the first seat's seed B as it does on the base (it pins that the guard in `choose_preset` is Build my own's only).
- One new row, `xr_s7_bmo_first_word_ticks_survive_a_preset_visit`: in Build my own's example Vault, seeds B and P ticked, a switch to a preset and back gives the same two ticks. It passes on the base, which keeps them, and fails on this FIX without `bmo_first_words` (the PM2 plant).
- One new row (whole-diff review s1, I-1), `xr_s7_preset_draft_ticks_stay_with_the_preset`, after the draft row: with the Preset tick F set, a draft saved in the preset and loaded, a switch to Build my own shows no tick (S1's new clause), and the return to the preset gives the Preset tick F back. It is RED at the build's head before block D-a's `unwrap_or_default` line (`left: ['F']` / `right: []`).
- The hot/cold row asserted the base's behaviour (it was evidence). Here it asserts the fix: nothing offered on the preset after a Build my own refusal named the consent; then, with the tick ticked in Build my own, nothing offered and the preset's request `hot_cold_seed` false; and the tick still ticked back in Build my own.

```diff fix-R-a
diff --git a/crates/refugium-view/tests/create_menu.rs b/crates/refugium-view/tests/create_menu.rs
index 0c08ad2..b209832 100644
--- a/crates/refugium-view/tests/create_menu.rs
+++ b/crates/refugium-view/tests/create_menu.rs
@@ -505,6 +505,207 @@ fn s4p_entry_and_step1_rules() {
     assert!(bar.primary.unwrap().enabled);
 }
 
+// ---- xr-2026-11-11 slice 7, I-1 and M-2: each entry keeps its own inputs (S4-1) ----------
+
+/// 2of3-heir, Guided: Ann (Creator, B), Cid (Co-signer, F), Dee (Co-signer, G),
+/// Ben (Heir, P); seats chosen B, F, G, P.
+fn xr_s7_preset_setup() -> CreateModel {
+    let mut m = CreateModel::new();
+    assert!(m.choose_preset("2of3-heir"));
+    let ann = m.participants()[0];
+    m.set_name(ann, "Ann");
+    m.toggle_kit_letter(ann, Role::Creator, 'B');
+    for (name, role, l) in [
+        ("Cid", Role::Cosigner, 'F'),
+        ("Dee", Role::Cosigner, 'G'),
+        ("Ben", Role::Heir, 'P'),
+    ] {
+        let r = m.add_participant();
+        assert!(m.tick_row_role(r, role, true));
+        m.set_name(r, name);
+        m.toggle_kit_letter(r, role, l);
+    }
+    for (s, l) in ['B', 'F', 'G', 'P'].into_iter().enumerate() {
+        assert!(m.choose_seat_seed(s, l));
+    }
+    assert!(m.step2_gate().enabled, "{:?}", m.step2_gate());
+    m.set_first_word_tick('F', true);
+    assert_eq!(xr_s7_ticked(&m), ['F']);
+    m
+}
+
+/// The letters whose first-word check is ticked.
+fn xr_s7_ticked(m: &CreateModel) -> Vec<char> {
+    m.first_word_checks()
+        .into_iter()
+        .filter(|c| c.ticked)
+        .map(|c| c.letter)
+        .collect()
+}
+
+/// Build my own's example Vault (Multisig, Emergency key, Primary heir,
+/// Secondary heir) with the letters B, F, P, G: the Preset seats' letters in
+/// another order.
+fn xr_s7_bmo_vault(m: &mut CreateModel) {
+    m.set_now(NOW);
+    let a = m.people()[0];
+    let b = m.add_person();
+    m.tick_role(b, Role::Heir, true);
+    let c = m.add_person();
+    m.tick_role(c, Role::Heir, true);
+    let vault = m.add_refuge(Band::Vault).unwrap();
+    add_path(m, vault, &[a], PathKind::Multisig);
+    add_path(m, vault, &[a], PathKind::Emergency);
+    add_path(m, vault, &[b], PathKind::PrimaryHeir);
+    add_path(m, vault, &[c], PathKind::SecondaryHeir);
+    letters(
+        m,
+        &[
+            (creator_seed(a), 'B'),
+            (emerg(a), 'F'),
+            (heir_seed(b), 'P'),
+            (heir_seed(c), 'G'),
+        ],
+    );
+}
+
+/// Only opening Build my own and coming back.
+#[test]
+fn xr_s7_entry_round_trip_keeps_seat_choices() {
+    let mut m = xr_s7_preset_setup();
+    assert_eq!(m.mint_request(G4_TIP).seat_map.as_deref(), Some("B,F,G,P"));
+    assert!(m.choose_build_my_own());
+    assert!(m.choose_preset("2of3-heir"));
+    let seats: Vec<Option<char>> = (0..4).map(|s| m.seat_letter(s)).collect();
+    assert_eq!(
+        seats,
+        [Some('B'), Some('F'), Some('G'), Some('P')],
+        "seat choices lost"
+    );
+    assert_eq!(
+        xr_s7_ticked(&m),
+        ['F'],
+        "the first-word tick was not given back"
+    );
+    // A change straight to another preset is no round trip: the seats keep
+    // what they kept on the base.
+    let mut m = xr_s7_preset_setup();
+    assert!(m.choose_preset("owner-heir"));
+    assert_eq!(
+        m.seat_letter(0),
+        Some('B'),
+        "a direct change to another preset emptied the seat choices"
+    );
+}
+
+/// Build my own's first-word ticks, across a switch to a preset and back.
+#[test]
+fn xr_s7_bmo_first_word_ticks_survive_a_preset_visit() {
+    let mut m = CreateModel::new();
+    assert!(m.choose_build_my_own());
+    xr_s7_bmo_vault(&mut m);
+    m.set_first_word_tick('B', true);
+    m.set_first_word_tick('P', true);
+    assert_eq!(xr_s7_ticked(&m), ['B', 'P']);
+    assert!(m.choose_preset("2of3-heir"));
+    assert!(m.choose_build_my_own());
+    assert_eq!(
+        xr_s7_ticked(&m),
+        ['B', 'P'],
+        "Build my own's first-word ticks were not given back"
+    );
+}
+
+/// Build my own's example Vault with its own letters, then back to the preset.
+#[test]
+fn xr_s7_entry_switch_does_not_rebind_seats() {
+    let mut m = xr_s7_preset_setup();
+    assert!(m.choose_build_my_own());
+    xr_s7_bmo_vault(&mut m);
+    // Back to the preset the holder set up.
+    assert!(m.choose_preset("2of3-heir"));
+    println!("gate after return: {:?}", m.step2_gate());
+    println!(
+        "seat_map after return: {:?}",
+        m.mint_request(G4_TIP).seat_map
+    );
+    assert_eq!(
+        m.mint_request(G4_TIP).seat_map.as_deref(),
+        Some("B,F,G,P"),
+        "the Preset entry's seat binding changed without the holder choosing it"
+    );
+}
+
+/// Build my own's example Vault saved as a draft and loaded into the same
+/// model, then back to the preset: the Preset seats start empty and step 2
+/// asks again (S4-1, ruling s7 OQ-1), never Build my own's letters in Build
+/// my own's order, nor the seats the session kept before the load.
+#[test]
+fn xr_grade_draft_in_bmo_does_not_rebind_preset_seats() {
+    let mut m = xr_s7_preset_setup();
+    assert!(m.choose_build_my_own());
+    xr_s7_bmo_vault(&mut m);
+    let draft = m.to_draft();
+    assert!(m.from_draft(&draft), "the draft loads");
+    assert!(m.choose_preset("2of3-heir"));
+    let seats: Vec<Option<char>> = (0..4).map(|s| m.seat_letter(s)).collect();
+    let map = m.mint_request(G4_TIP).seat_map.clone();
+    let gate = m.step2_gate();
+    println!("after load and return: seat_map {map:?}, step 2 gate {gate:?}");
+    assert_eq!(
+        seats, [None; 4],
+        "a loaded Build my own draft gives the Preset seats letters: seat_map {map:?}, step 2 gate {gate:?}"
+    );
+    assert!(!gate.enabled);
+    assert_eq!(
+        gate.reason.as_deref(),
+        Some("Choose the seed for Key 1 of 3.")
+    );
+}
+
+/// A draft saved in a preset, loaded, then Build my own: its first-word
+/// checks start unticked, never the Preset ticks (S4-1).
+#[test]
+fn xr_s7_preset_draft_ticks_stay_with_the_preset() {
+    let mut m = xr_s7_preset_setup();
+    assert!(m.choose_build_my_own());
+    xr_s7_bmo_vault(&mut m);
+    assert!(xr_s7_ticked(&m).is_empty());
+    assert!(m.choose_preset("2of3-heir"));
+    let draft = m.to_draft();
+    assert!(m.from_draft(&draft), "the draft loads");
+    assert_eq!(xr_s7_ticked(&m), ['F'], "the Preset tick loads");
+    assert!(m.choose_build_my_own());
+    assert_eq!(
+        xr_s7_ticked(&m),
+        Vec::<char>::new(),
+        "a Preset first-word tick shows in Build my own after a load"
+    );
+    assert!(m.choose_preset("2of3-heir"));
+    assert_eq!(
+        xr_s7_ticked(&m),
+        ['F'],
+        "the Preset tick was not given back"
+    );
+}
+
+/// Build my own's fifth consent (`hot_cold_seed`) is offered and sent in
+/// Build my own only (UI §8.3 "Fields left at their default"): a refusal
+/// that named it, and its tick, stay with Build my own.
+#[test]
+fn xr_s7_hot_cold_consent_leaks_into_preset() {
+    use refugium_view::create::Consent;
+    // Named by a refusal in Build my own, then a preset in Guided.
+    let (mut node, _sc) = connected(324_700);
+    let mut m = CreateModel::new();
+    assert!(m.choose_build_my_own());
+    m.note_refusal(
+        &["mr: a constructed refusal naming --hot-cold-seed".to_owned()],
+        G4_TIP,
+    );
+    assert!(m.choose_preset("owner-heir"));
+    let offered: Vec<Consent> = m
+        .consent_offers(&node)
+        .into_iter()
+        .map(|o| o.consent)
+        .collect();
+    println!("Preset entry, Guided, offers: {offered:?}");
+    assert_eq!(
+        offered,
+        [],
+        "the Build my own consent is offered on a preset"
+    );
+    // Ticked in Build my own, then a preset: not offered, not sent.
+    let mut m = example().m;
+    ready(&mut m);
+    m.note_refusal(
+        &["mr: a constructed refusal naming --hot-cold-seed".to_owned()],
+        G4_TIP,
+    );
+    assert!(matches!(
+        m.begin_consent(Consent::HotColdSeed, &mut node),
+        Ok(Some(_))
+    ));
+    assert!(m.consent_ticked(Consent::HotColdSeed));
+    assert!(m.choose_preset("owner-heir"));
+    let offered: Vec<Consent> = m
+        .consent_offers(&node)
+        .into_iter()
+        .map(|o| o.consent)
+        .collect();
+    let sent = m.mint_request(G4_TIP).hot_cold_seed;
+    println!("Preset entry after a tick: offers {offered:?}, request hot_cold_seed {sent}");
+    assert_eq!(
+        offered,
+        [],
+        "the ticked Build my own consent is offered on a preset"
+    );
+    assert!(
+        !sent,
+        "a preset's request carries Build my own's hot_cold_seed tick"
+    );
+    // Back in Build my own the tick is as left.
+    assert!(m.choose_build_my_own());
+    assert!(m.consent_ticked(Consent::HotColdSeed));
+}
+
 // ---- G3a: refuge containers and names (S4-4) -----------------------------------
 
 use refugium_view::create::menu::Band;
```

### 5.2 b and b2 (appended at the end)

The two rows of `/scratch/cache/xr-s10/red/I-1-red-rows.patch` as written, in rustfmt's layout (the patch has two lines `cargo fmt --all --check` refuses), then this FIX's B2 row. The path line row also asserts that a step change takes the text away, and the two child-running parents assert that the child ran one test (`" 1 passed;"` in its output), so a misspelt name fails instead of passing on `running 0 tests`. The B2 row runs itself again in a child, under `/bin/sh` with SIGXFSZ ignored and `ulimit -f 0`, with `TMPDIR` a new empty directory: `create_new` makes the file and its first write fails (EFBIG). The parent then lists the directory. It is `#[cfg(unix)]`.

```diff fix-R-b
diff --git a/crates/refugium-view/tests/create_menu.rs b/crates/refugium-view/tests/create_menu.rs
index b209832..08c3e24 100644
--- a/crates/refugium-view/tests/create_menu.rs
+++ b/crates/refugium-view/tests/create_menu.rs
@@ -7000,3 +7000,136 @@ fn s6_creator_only_kit_save_holds_extra_plates() {
             .any(|l| l.starts_with("extra ") || l.starts_with("for seed "))
     );
 }
+
+// ---- xr-2026-11-11 slice 10, I-1: the shapes file cannot be written -------------
+
+/// Runs test `name` of this binary again, in a child whose temporary folder
+/// (`TMPDIR`; `TMP` and `TEMP` on Windows) names a directory that does not
+/// exist. True in the parent, once the child has passed; false in the child.
+fn in_child_without_temp_dir(name: &str) -> bool {
+    if std::env::var_os("XR_S10_NO_TEMP_DIR").is_some() {
+        assert!(
+            !std::env::temp_dir().exists(),
+            "the child's temp dir exists"
+        );
+        return false;
+    }
+    let missing = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xr-s10-no-such-dir");
+    assert!(!missing.exists());
+    let out = std::process::Command::new(std::env::current_exe().unwrap())
+        .args(["--exact", name, "--nocapture"])
+        .env("TMPDIR", &missing)
+        .env("TMP", &missing)
+        .env("TEMP", &missing)
+        .env("XR_S10_NO_TEMP_DIR", "1")
+        .output()
+        .unwrap();
+    assert!(
+        out.status.success(),
+        "{name} without a temp dir:\n{}\n{}",
+        String::from_utf8_lossy(&out.stdout),
+        String::from_utf8_lossy(&out.stderr)
+    );
+    assert!(
+        String::from_utf8_lossy(&out.stdout).contains(" 1 passed;"),
+        "{name}: the child ran no test"
+    );
+    true
+}
+
+/// Mint: no `api::create` call without the shapes file, and a text of the wallet's.
+#[test]
+fn xr_s10_red_shapes_unwritable_mint() {
+    if in_child_without_temp_dir("xr_s10_red_shapes_unwritable_mint") {
+        return;
+    }
+    let mut m = example().m;
+    ready(&mut m);
+    let api = Rec::with(Fake::Card);
+    let (mut node, sc) = connected(324_700);
+    press(
+        &mut m,
+        &mut node,
+        &sc,
+        &api,
+        NOW,
+        324_700,
+        u64::from(TIP_TIME),
+    );
+    assert_eq!(
+        (api.calls(), m.minted().is_some()),
+        (0, false),
+        "a create call was made with no shapes file: job text {:?}",
+        m.job_text()
+    );
+    let text = m.job_text().expect("the wallet says why");
+    assert!(text.contains("temporary folder"), "{text}");
+}
+
+/// The keys step's path line: the wallet's text, not mr's "create needs a template".
+#[test]
+fn xr_s10_red_shapes_unwritable_path_line() {
+    if in_child_without_temp_dir("xr_s10_red_shapes_unwritable_path_line") {
+        return;
+    }
+    let (node, _sc) = connected(324_700);
+    let mut m = example().m;
+    assert!(big(
+        || m.open_seat_step(&node, &refugium_view::create::RealApi)
+    ));
+    let line = m.path_line(&node);
+    let shown = format!("{line:?}");
+    assert!(
+        !shown.contains("create needs a template"),
+        "the path line blames a missing template: {shown}"
+    );
+    let PathLine::Waiting(text) = line else {
+        panic!("{shown}");
+    };
+    assert!(text.contains("temporary folder"), "{text}");
+    // A change at step 1 or 2 takes the text away: the call is made again later.
+    m.add_person();
+    let after = format!("{:?}", m.path_line(&node));
+    assert!(
+        !after.contains("temporary folder"),
+        "the path line call text stayed after a step change: {after}"
+    );
+}
+
+/// s10 N-1: a shapes file whose write fails after the file is made is removed,
+/// not left half-written. The row runs itself again in a child whose temporary
+/// folder is a new empty directory and whose file size limit is 0 (`ulimit -f
+/// 0`, with SIGXFSZ ignored): the file is made, and its first write fails.
+#[cfg(unix)]
+#[test]
+fn xr_s10_shapes_write_fails_after_create_leaves_no_file() {
+    const NAME: &str = "xr_s10_shapes_write_fails_after_create_leaves_no_file";
+    if std::env::var_os("XR_S10_NO_FILE_ROOM").is_some() {
+        let req = example().m.path_request(G4_TIP);
+        assert_eq!(
+            req.shapes, None,
+            "a shapes file was named though its write failed"
+        );
+        return;
+    }
+    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
+        .join(format!("xr-s10-no-file-room-{}", std::process::id()));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).unwrap();
+    let out = std::process::Command::new("/bin/sh")
+        .args([
+            "-c",
+            "trap '' XFSZ; ulimit -f 0 && exec \"$0\" --exact \"$1\" --nocapture",
+        ])
+        .arg(std::env::current_exe().unwrap())
+        .arg(NAME)
+        .env("TMPDIR", &dir)
+        .env("XR_S10_NO_FILE_ROOM", "1")
+        .output()
+        .unwrap();
+    let left: Vec<String> = std::fs::read_dir(&dir)
+        .unwrap()
+        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
+        .collect();
+    let _ = std::fs::remove_dir_all(&dir);
+    assert!(
+        out.status.success(),
+        "{NAME} with no room for a file:\n{}\n{}",
+        String::from_utf8_lossy(&out.stdout),
+        String::from_utf8_lossy(&out.stderr)
+    );
+    assert!(
+        String::from_utf8_lossy(&out.stdout).contains(" 1 passed;"),
+        "{NAME}: the child ran no test"
+    );
+    assert_eq!(
+        left,
+        Vec::<String>::new(),
+        "a half-written shapes file was left behind"
+    );
+}
```

## 6. Tests that change

None. The full suite on the proof tree passes with no test on the base edited (section 9, step 3).

## 7. RED rows

Each row's command runs from the tree root, in the `nix develop .#` devShell, with the tree's own `target/`. The gate runs each one as printed.

"RED tree" is the base plus blocks R-a and R-b, with no D block. "Proof tree" is the base plus every block. A plant is a one-line `sed -i` edit that the gate makes on the proof tree and then reverts:

- **PA1** on `crates/refugium-view/src/create/mod.rs`. It deletes `choose_build_my_own`'s `preset_kept` assignment, so nothing is kept. The round-trip and switch rows fail; the draft row passes.

  ```sh
  sed -i '/self\.preset_kept = Some((std::mem::take(&mut self\.seats)/d' crates/refugium-view/src/create/mod.rs
  ```

- **PA2** on `crates/refugium-view/src/create/mod.rs`. It puts back the reviewer's unamended return: with nothing kept, the Preset seats keep Build my own's. The draft row fails.

  ```sh
  sed -i 's/self\.preset_kept\.take()\.unwrap_or_default()/self.preset_kept.take().unwrap_or_else(|| (self.seats.clone(), self.first_words.clone()))/' crates/refugium-view/src/create/mod.rs
  ```

- **PA2O** on `crates/refugium-view/src/create/mod.rs`. It deletes `consent_offers`' Build my own filter. The hot/cold row fails on its first half.

  ```sh
  sed -i '/\.filter(|c| \*c != Consent::HotColdSeed || self\.entry == Entry::BuildMyOwn)/d' crates/refugium-view/src/create/mod.rs
  ```

- **PA2R** on `crates/refugium-view/src/create/mod.rs`. It deletes the preset request's `hot_cold_seed` reset. The hot/cold row fails on its request assertion.

  ```sh
  sed -i '/c\[Consent::HotColdSeed\.index()\] = false;/d' crates/refugium-view/src/create/mod.rs
  ```

- **PBP** on `crates/refugium-view/src/create/run.rs`. The path line call is made without the shapes file. The path line row fails.

  ```sh
  sed -i 's/let unwritten = c\.inputs\.shapes\.is_some() && req\.shapes\.is_none();/let unwritten = false;/' crates/refugium-view/src/create/run.rs
  ```

- **PBM** on `crates/refugium-view/src/create/run.rs`. Mint is made without the shapes file. The Mint row fails.

  ```sh
  sed -i 's/if inputs\.shapes\.is_some() && req\.shapes\.is_none() {/if false {/' crates/refugium-view/src/create/run.rs
  ```

- **PB2** on `crates/refugium-view/src/create/run.rs`. `write_shapes` no longer removes a half-written file. The B2 row fails.

  ```sh
  sed -i '/let _ = std::fs::remove_file(&path);/d' crates/refugium-view/src/create/run.rs
  ```

Every row runs as

```sh
cargo nextest run --locked -j 8 -p refugium-view --test create_menu -E 'test(=<row>)' --no-fail-fast
```

with `<row>` its name. On the RED tree each prints `1 test run: 0 passed, 1 failed` and these lines (gate run, `red-*.txt`):

| row | item | RED tree output | proof tree |
|---|---|---|---|
| `xr_s7_entry_round_trip_keeps_seat_choices` | a | `... failed: seat choices lost` / `left: [None, None, None, None]` / `right: [Some('B'), Some('F'), Some('G'), Some('P')]` | passes; fails with PA1 |
| `xr_s7_entry_switch_does_not_rebind_seats` | a | `... failed: the Preset entry's seat binding changed without the holder choosing it` / `left: Some("B,F,P,G")` / `right: Some("B,F,G,P")` | passes; fails with PA1 |
| `xr_grade_draft_in_bmo_does_not_rebind_preset_seats` | a | `after load and return: seat_map Some("B,F,P,G"), step 2 gate Gate { enabled: true, reason: None }` / `... failed: a loaded Build my own draft gives the Preset seats letters: ...` / `left: [Some('B'), Some('F'), Some('P'), Some('G')]` / `right: [None, None, None, None]` | passes, printing `after load and return: seat_map Some(",,,"), step 2 gate Gate { enabled: false, reason: Some("Choose the seed for Key 1 of 3.") }`; fails with PA2 |
| `xr_s7_preset_draft_ticks_stay_with_the_preset` | a | `... failed: the Preset tick loads` / `left: []` / `right: ['F']` (the base loses the Preset tick across the load, an earlier assertion than the one the row pins at the build's head, where it fails with `a Preset first-word tick shows in Build my own after a load` / `left: ['F']` / `right: []`) | passes; the GREEN line in D-a is what it pins |
| `xr_s7_hot_cold_consent_leaks_into_preset` | a2 | `... failed: the Build my own consent is offered on a preset` / `left: [HotColdSeed]` / `right: []` | passes, printing `Preset entry after a tick: offers [], request hot_cold_seed false`; fails with PA2O (offers) and PA2R (`a preset's request carries Build my own's hot_cold_seed tick`) |
| `xr_s10_red_shapes_unwritable_mint` | b | `... failed: a create call was made with no shapes file: job text None` / `left: (1, true)` / `right: (0, false)` | passes; fails with PBM |
| `xr_s10_red_shapes_unwritable_path_line` | b | `the path line blames a missing template: Other { heading: "Correct what mr names before the paths can be shown.", shown: Shown { state: Refused, lead: ["mr: create needs a template, or --template-preset NAME"], ...` | passes; fails with PBP |
| `xr_s10_shapes_write_fails_after_create_leaves_no_file` | b2 | `... failed: a half-written shapes file was left behind` / `left: ["refugium-shapes-<pid>-0.txt"]` / `right: []` | passes; fails with PB2 |

The two B rows print a second panic line first: each runs itself again in a child, and the parent's `assert!(out.status.success(), ...)` reports the child's failure. Eight rows are RED on the base for their stated reason, not a build error: no row needs a seam this FIX adds. The ninth, `xr_s7_bmo_first_word_ticks_survive_a_preset_visit`, passes on the base (the base keeps Build my own's ticks) and is RED on this FIX's tree without the `bmo_first_words` field (the PM2 plant); the gate's red stage checks that it passes there.

Four more plants, on the proof tree, show the assertions added in review r1: **PN1** deletes `choose_preset`'s `self.first_words = ticks;` (the round-trip row fails on its tick assertion), **PN2** makes the Build my own guard in `choose_preset` always true (the round-trip row fails on its direct-change assertion), **PN3** deletes `changed`'s `self.path_text = None;` (the path line row fails on its step-change assertion) and **PM2** deletes `choose_preset`'s `self.bmo_first_words = ...` line (the ninth row fails). The plant lines are in the gate (`PN1`, `PN2`, `PN3`, `PM2`).

```sh
sed -i '/self\.first_words = ticks;/d' crates/refugium-view/src/create/mod.rs
sed -i '/self\.path_text = None;/d' crates/refugium-view/src/create/mod.rs
sed -i '/self\.bmo_first_words = Some(std::mem::take(&mut self\.first_words));/d' crates/refugium-view/src/create/mod.rs
```

The gate also misspells the two names the child-running rows run (`..._unwritable_mint` as `..._unwritable_minX`, `..._leaves_no_file` as `..._leaves_no_filX`) and requires both rows to fail with "the child ran no test".

The gate's text check (proof tree) reads S2's quoted text out of this document and `SHAPES_FILE_TEXT` out of run.rs as Rust reads it (a `\` line continuation drops the newline and the next line's leading blanks), and requires them equal. When S2 is already in `design/SPEC_w14s2_s4_create.md` of the checkout that runs the gate, it reads S2's quote there too and requires it equal as well.

## 8. Coverage map (spec sentence or ruling -> row)

| sentence or ruling | row |
|---|---|
| S1 (L74, kept): a switch keeps each entry's inputs separately; the Preset seats survive a bare round trip | `xr_s7_entry_round_trip_keeps_seat_choices` (RED on the base; the PA1 plant) |
| S1 (L74, kept): Build my own's letters never become the Preset seats | `xr_s7_entry_switch_does_not_rebind_seats` (RED on the base; the PA1 plant) |
| S1 (new) and ruling s7 OQ-1: a draft saved in Build my own does not keep the Preset seat choices; after loading it, a switch to a preset starts the Preset seat choices empty | `xr_grade_draft_in_bmo_does_not_rebind_preset_seats` (RED on the base; the PA2 plant, the reviewer's unamended return) |
| S1 (L74) with SPEC_ui:4830, s7 M-2: a preset neither offers nor sends `hot_cold_seed`; Build my own keeps its tick | `xr_s7_hot_cold_consent_leaks_into_preset` (RED on the base; the PA2O and PA2R plants) |
| S2: Mint makes no call without the file and ends with the text | `xr_s10_red_shapes_unwritable_mint` (RED on the base; the PBM plant) |
| S2: the path line shows the text in place of its waiting text | `xr_s10_red_shapes_unwritable_path_line` (RED on the base; the PBP plant) |
| S2: the text is the one quoted | the gate's text check (the S2 quote equals `SHAPES_FILE_TEXT` as Rust reads it) |
| S1 (new, whole-diff s1 I-1): after loading a draft saved in a preset, a switch to Build my own starts its first-word checks unticked | `xr_s7_preset_draft_ticks_stay_with_the_preset` (RED on the base, on its earlier `the Preset tick loads` assertion; RED at the build's head on the leaked tick, which is the RED commit of this fold) |
| S1 (L74, kept): each entry keeps its inputs separately; Build my own's first-word ticks survive a switch to a preset and back (section 2) | `xr_s7_bmo_first_word_ticks_survive_a_preset_visit` (passes on the base; the PM2 plant) |
| S1 (L74, kept): the Preset first-word ticks come back after the round trip; a direct change to another preset keeps the seats as the base does | `xr_s7_entry_round_trip_keeps_seat_choices` (its tick assertion: the PN1 plant; its direct-change assertion: the PN2 plant) |
| S2: a step 1 or 2 change takes the path line text away (the call is made again at the next node change) | `xr_s10_red_shapes_unwritable_path_line` (its step-change assertion: the PN3 plant) |
| S2, L636: the children of the three child-running rows ran their test | the `" 1 passed;"` assertions in the helper and in the B2 row (the gate's misspelt-name check) |
| L636 "removed after the call returns", s10 N-1: a failed write leaves no file | `xr_s10_shapes_write_fails_after_create_leaves_no_file` (RED on the base; the PB2 plant; the gate's self-test) |

## 9. Gate

`FIX=design/FIX_xr_create_entry_shapes.md nix develop .# -c bash scripts/xr-create-entry-fix-gate.sh all` does three things:

1. It extracts the six blocks and builds both trees from the base (569889ab; `BASE=` names another).
2. It runs every row in section 7 (the nine), red and proof, with the plants, the misspelt-name check and the text check.
3. It runs the full CI suite on the proof tree: fmt, nextest (whole workspace, and mr-gui with `sitting`), doc tests, clippy (native, `sitting`, windows-gnu, and the regtest job's `test-regtest` clippy), deny self-test, codec-check and its self-test, sitting-feature-check and its self-test, unwrap-deny and its plant-target test, run-decision-test and code-docs-check. It also runs code-docs-check on this checkout.

`FIX=design/FIX_xr_create_entry_shapes.md nix develop .# -c bash scripts/xr-create-entry-fix-gate.sh self-test` takes the "nothing left behind" assertion out of the B2 row and shows the gate going RED: the PB2 plant then survives, the gate prints `FAIL B2 (broken row): ...` and `RESULT: 1 failure(s)`, and it exits 1. That exit is the expected result. The script header lists what the gate does not cover: the xvfb, windows, regtest and G-13 jobs (CI on the head), the B2 row on Windows (the FOLLOWUPS entry in section 10), the spec file before S2 is applied to it, and the wording.

The review r1 fold's run (base 569889ab, 2026-11-12; logs under /scratch/cache/fold-xr-create-entry-r1/):

- `red`: the seven rows each fail for the reason in section 7, and the eighth passes (`ok   RED tree: xr_s7_bmo_first_word_ticks_survive_a_preset_visit (the base keeps Build my own's ticks): 1 passed`).
- `proof`: `ok   GREEN the eight rows: 8 passed`; the text check `ok   B text: one text: ... (spec file: S2 not yet applied )`; the eleven plants each make their row fail; `ok   misspelt names: 2 failed`; every CI step `ok`; whole-workspace nextest `1057 tests run: 1057 passed (5 slow), 16 skipped` (the whole workspace, so every refugium-view and mr-gui test); mr-gui with `sitting` `331 tests run: 331 passed (3 slow), 15 skipped`.
- `all`: `RESULT: 0 failure(s)`.
- `self-test`: `FAIL B2 (broken row): the half-written file kept: expected a failure showing 'a half-written shapes file was left behind' (rc 0, ...)`, `RESULT: 1 failure(s)`, exit 1 (the expected result).

## 10. FOLLOWUPS and the holder text

No `design/FOLLOWUPS.md` entry names these findings, so none closes. This FIX adds two entries (below): B2's Windows case, which no row tests. The coordinator report's section 4 entries (s7 M-1, the s7 I-2 residual, s7 N-3/s10 N-4 and the rest) are not this FIX's.

The holder text of item b is the coordinator report's question 4 text, as written; it is approved by Brian (2026-11-12). A changed wording goes in two places, together: the constant `SHAPES_FILE_TEXT` in `crates/refugium-view/src/create/run.rs` (block D-b) and the quoted text in S2's sentence in `design/SPEC_w14s2_s4_create.md`. The gate's text check compares the constant with S2's quote in this document and, once S2 is in `design/SPEC_w14s2_s4_create.md` (the checkout that runs the gate), with the spec's quote too; it fails while any two differ. The two B rows assert only that the text contains "temporary folder"; a wording without those words changes them too.

```
## xr-create-entry-r1-m5

- Tier: review r1 of FIX_xr_create_entry_shapes (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-create-entry-r1.md` (M-5)
- Owed: `write_shapes` closes the file (`drop(f)`) before `remove_file` so that Windows can remove it (`crates/refugium-view/src/create/run.rs`), and no test tries that: the B2 row `xr_s10_shapes_write_fails_after_create_leaves_no_file` is `#[cfg(unix)]` (`ulimit -f` has no Windows twin). Fix: a row that makes a write fail on Windows and lists the temporary folder.

## xr-create-entry-fold-scoped-minors

- Tier: scoped re-review of the FIX_xr_create_entry_shapes fold (3 Minor, 2 Nit, unfixed)
- Status: deferred-minor
- Owning phase: rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-create-entry-fold-scoped.md` (M-1, M-2, M-3, N-1, N-2)
- Owed: M-1 and M-2: the gate header and this FIX's section 9 say the misspelt-name check covers the three child-running rows; it plants two of them (not `xr_s10_red_shapes_unwritable_path_line`). M-3: the direct-change assertion checks seat 0 only. N-1: section 8 says "The two B rows" print a second panic line, while three rows run a child. N-2: the gate header's first line no longer names the FIX file.
```

## 11. Not in this FIX

- s7 M-1, the s7 I-2 residual, s7 N-1, N-2, N-3/s10 N-4 (test runs leave `refugium-shapes-*` files: `mint_request` and `path_request` write the file and nothing removes it), s10 M-7 (the shapes file's mode): the coordinator report's section 4 FOLLOWUPS entries.
- FIX-rw-1 (Send's change), FIX-rw-4 (Replace) and FIX-rw-5 (the on-screen hot/cold tick). FIX-rw-5 reads `consent_offers`, which item a2 filters to Build my own: consistent (report section 5).
- mr's own texts s10 lists under "Outside my slice" (the mr grading pass).
