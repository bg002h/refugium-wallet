# FIX_w14s2_s4_close: the S4 close build (seven owed items)

- Track: small fix (RULES-main "Process"). It changes three spec passages (section 3), adds no flag, type or command, and touches only refugium-wallet.
- Base: refugium-wallet `main` at `ebe9f81f` (PR #72). Line numbers below are from that commit.
- Rulings (they bind and are not re-decided here): coordinator `agent-reports/architect-s4-close.md` Q2 (choices15, I-1, r2-m2, the three one-liners) and Q4 (choices11).
- Gate: `scripts/s4-close-fix-gate.sh`. It extracts this document's `diff fix-*` blocks and runs every row below (section 9).

## 1. The items

| # | item key | FOLLOWUPS slug | what changes |
|---|---|---|---|
| 1 | i1 | (the r2 I-1 fix; carried by `s4-build-choices15-refresh-clock-row`) | A row that fails when start_mint's `set_now` line (create_round.rs:584) is deleted |
| 2 | c15 | `s4-build-choices15-refresh-clock-row` | The clock seam `CreateHandle::set_clock`, beside `set_api`, read at :584, :1543 and :619, and a refresh row |
| 3 | m2 | `s4-build-r2-m2-secondary-heir-crossing-row` | A refugium-view row: a Secondary heir's date drops under its floor when the day changes. No seam |
| 4 | m1 | `s4-build-r2-m1-gate-fn-name` | `date_refusal_gate` is renamed `step3_gate_off` |
| 5 | s26 | `s4-build-s2-6` | `Plane::default_name` takes at most `MAX_REFUGES + 1` candidates |
| 6 | n1 | `s4-wd-s1-n1-stale-pin-comment` | The Cargo.toml pin comments name 93643997, and the dangling "Upstream master" goes |
| 7 | c11 | `s4-build-choices11-a11y` | The spoken names of the path rows' Edit and Remove buttons and of the Keys steppers' buttons (Q4) |

Item keys tag the blocks: ```` ```diff fix-<kind>-<key> ````. Kind D is production code, T is a test that changes, and R is a new row. The build applies the blocks in document order. Each one applies with `git apply --recount` (the gate does this).

## 2. What the holder sees

- **c11.** Each spending path row's "Edit" and "Remove" keep their visible labels, but a screen reader now says "Edit spending path <j> of <refuge name>" and "Remove spending path <j> of <refuge name>". `<j>` is the row's own number in "Spending path <j>: …", and `<refuge name>` is the refuge's name as it stands now (the same as "Remove <refuge name>"). A Decaying multisig's two steppers say "Fewer keys at first" / "More keys at first" and "Fewer keys after the wait" / "More keys after the wait". A Multisig's one stepper still says "Fewer keys" / "More keys". Nothing else is spoken differently, and nothing visible changes.
- **i1, c15.** No change for the holder: the app keeps `SystemClock`. Only tests give Create a clock they move.
- **m2, m1, s26, n1.** No change.

## 3. Spec delta (design/SPEC_w14s2_s4_create.md)

**S1 (L240-241, S4-4, the refuge card's path rows).**

Old:
> (S4-5), then "Edit" and "Remove". The rows are numbered 1 to m in the order they were

New:
> (S4-5), then "Edit" and "Remove", spoken "Edit spending path <j> of <refuge name>" and "Remove spending path <j> of <refuge name>". The rows are numbered 1 to m in the order they were

**S2 (L337, S4-5, the editor's Keys, Multisig).**

Old:
> - Multisig: "Keys needed" with a stepper from 1 to n.

New:
> - Multisig: "Keys needed" with a stepper from 1 to n. Its buttons are spoken "Fewer keys" and "More keys".

**S3 (L338-340, S4-5, the editor's Keys, Decaying multisig).**

Old:
>   - Decaying multisig: "Keys needed at first" with a stepper from 2 to n, then "Keys
>     needed after the wait" with a stepper from 1 to (keys at first − 1). Lowering the
>     first value below the second lowers the second to (first − 1).

New:
>   - Decaying multisig: "Keys needed at first" with a stepper from 2 to n, then "Keys
>     needed after the wait" with a stepper from 1 to (keys at first − 1). Lowering the
>     first value below the second lowers the second to (first − 1). The first stepper's
>     buttons are spoken "Fewer keys at first" and "More keys at first", and the second's
>     "Fewer keys after the wait" and "More keys after the wait".

SPEC_ui §8.3 hands Build my own to this spec, so it needs no edit. No spec sentence changes for i1, c15, m2, m1, s26 or n1: the spec already says these behave this way (L122-123, S4-6, S4-9), and the items only add rows or tidy code.

## 4. Code delta

### 4.1 n1: Cargo.toml (lines 44, 47, 49)

Line 44 names the rev the pin actually holds. 93643997 is the merge of mnemonic-refugium PR #155, and its miniscript patch rev is ff4732e5, the one patched here. Line 47 does the same. Line 49 drops the fragment "Upstream master", which is left over from a sentence that was removed.

```diff fix-D-n1
diff --git a/Cargo.toml b/Cargo.toml
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -41,12 +41,12 @@ refugium-view = { path = "crates/refugium-view" }
 refugium-node = { path = "crates/refugium-node" }
 # Plan A0: the online build takes mr-codec WITHOUT the `sitting` feature
 # (plan A0d/D13; the feature itself arrives with plan M0d). Pinned by git rev
-# to mnemonic-refugium master d954848b (PR 146, the FIXED excision merge).
+# to mnemonic-refugium master 93643997 (PR 155).
 mr-codec = { git = "https://github.com/bg002h/mnemonic-refugium", rev = "93643997723a42eff286ae28d7022a8ab4c6cee2", default-features = false }
 
-# Repeated exactly from mnemonic-refugium's workspace (d954848b): md-codec's own
+# Repeated exactly from mnemonic-refugium's workspace (93643997): md-codec's own
 # `[patch]` does not apply to a dependent workspace, and mr-codec's does not
-# either, so the same rust-miniscript rev is patched here. Upstream master
+# either, so the same rust-miniscript rev is patched here.
 # Kept by decision 2026-11-03 (architect miniscript-13-2): no 13.x port; drop
 # when one release carries #910, #915, #911 and #929; the tripwire watches for
 # it.
```

### 4.2 c15 and i1: the clock seam (crates/mr-gui/src/create_round.rs)

- `Ctl` gains `clock: Arc<dyn Clock>`, and `install` sets it to `SystemClock`. `install`'s signature does not change, and no caller of `install` changes.
- `CreateHandle::set_clock` is added beside `set_api`.
- `start_mint` (:584), its `run_mint` argument (:619) and `refresh` (:1543) read `ctl.clock` instead of `SystemClock`.

```diff fix-D-c15
diff --git a/crates/mr-gui/src/create_round.rs b/crates/mr-gui/src/create_round.rs
--- a/crates/mr-gui/src/create_round.rs
+++ b/crates/mr-gui/src/create_round.rs
@@ -50,6 +50,7 @@ struct Ctl {
     model: CreateModel,
     node: NodeHandle,
     api: Arc<dyn CreateApi>,
+    clock: Arc<dyn Clock>,
     home: PathBuf,
     save_open: bool,
     ask_replace: bool,
@@ -83,6 +84,12 @@ impl CreateHandle {
     pub fn set_api(&self, api: Arc<dyn CreateApi>) {
         self.ctl.borrow_mut().api = api;
     }
+
+    /// The wall clock Create's dates are judged against and Mint reads:
+    /// tests give a clock they move; the app keeps `SystemClock`.
+    pub fn set_clock(&self, clock: Arc<dyn Clock>) {
+        self.ctl.borrow_mut().clock = clock;
+    }
 }
 
 /// The home directory the save dialog starts in.
@@ -104,6 +111,7 @@ pub fn install(app: &AppWindow, node: NodeHandle) -> CreateHandle {
         model: CreateModel::new(),
         node: node.clone(),
         api: Arc::new(RealApi),
+        clock: Arc::new(SystemClock),
         home: home_dir(),
         save_open: false,
         ask_replace: false,
@@ -581,7 +589,7 @@ fn start_mint(app: &AppWindow, c: &Shared, consent: Option<Consent>) {
         let mut guard = c.borrow_mut();
         let ctl = &mut *guard;
         let model = &mut ctl.model;
-        model.set_now(SystemClock.now());
+        model.set_now(ctl.clock.now());
         ctl.node.with(|n, _| match consent {
             Some(k) => model.begin_consent(k, n),
             None => model.begin_mint(n).map(Some),
@@ -600,9 +608,14 @@ fn start_mint(app: &AppWindow, c: &Shared, consent: Option<Consent>) {
             return;
         }
     };
-    let (node, api, tx) = {
+    let (node, api, clock, tx) = {
         let ctl = c.borrow();
-        (ctl.node.clone(), ctl.api.clone(), ctl.mint_tx.clone())
+        (
+            ctl.node.clone(),
+            ctl.api.clone(),
+            ctl.clock.clone(),
+            ctl.mint_tx.clone(),
+        )
     };
     let mut core = node.with(|_, make| make(call.values()));
     // The worker takes the call out; if its thread cannot start, the call is
@@ -616,7 +629,7 @@ fn start_mint(app: &AppWindow, c: &Shared, consent: Option<Consent>) {
             Some(create::run_mint(
                 call,
                 core.as_mut(),
-                &SystemClock,
+                clock.as_ref(),
                 api.as_ref(),
             ))
         },
@@ -1540,7 +1572,7 @@ fn refresh(app: &AppWindow, c: &Shared) {
     let mut guard = c.borrow_mut();
     let ctl = &mut *guard;
     // A session that crosses 00:00 UTC judges dates against the new day.
-    ctl.model.set_now(SystemClock.now());
+    ctl.model.set_now(ctl.clock.now());
     let b = app.global::<CreateBridge>();
     let m = &ctl.model;
     let drawn = &mut ctl.drawn;
```

### 4.3 c11: the spoken names (crates/mr-gui/src/create_round.rs, crates/mr-gui/ui/round/create.slint)

- `CrEdPart` gains `fewer-spoken` and `more-spoken`, and `CrPathRow` gains `edit-spoken` and `remove-spoken`. These are fields on existing Slint structs, not new types.
- `editor_parts` and `bands` fill the new fields.
- The four `QuietButton`s take their `spoken` from the fields.

```diff fix-D-c11
diff --git a/crates/mr-gui/src/create_round.rs b/crates/mr-gui/src/create_round.rs
--- a/crates/mr-gui/src/create_round.rs
+++ b/crates/mr-gui/src/create_round.rs
@@ -864,6 +877,8 @@ fn editor_parts(model: &CreateModel, p: PathId) -> Vec<CrEdPart> {
                         number: id_i32(model.path_keys(p)),
                         lo: id_i32(lo),
                         hi: id_i32(hi),
+                        fewer_spoken: "Fewer keys at first".into(),
+                        more_spoken: "More keys at first".into(),
                         ..base.clone()
                     });
                     let (lo, hi) = model.keys_after_range(p).unwrap_or((1, 1));
@@ -874,6 +889,8 @@ fn editor_parts(model: &CreateModel, p: PathId) -> Vec<CrEdPart> {
                         number: id_i32(model.path_keys_after(p)),
                         lo: id_i32(lo),
                         hi: id_i32(hi),
+                        fewer_spoken: "Fewer keys after the wait".into(),
+                        more_spoken: "More keys after the wait".into(),
                         ..base
                     });
                 } else {
@@ -884,6 +901,8 @@ fn editor_parts(model: &CreateModel, p: PathId) -> Vec<CrEdPart> {
                         number: id_i32(model.path_keys(p)),
                         lo: id_i32(lo),
                         hi: id_i32(hi),
+                        fewer_spoken: "Fewer keys".into(),
+                        more_spoken: "More keys".into(),
                         ..base
                     });
                 }
@@ -1025,9 +1044,22 @@ fn bands(model: &CreateModel) -> Vec<CrBand> {
                     let paths: Vec<CrPathRow> = model
                         .paths(r)
                         .into_iter()
-                        .map(|p| CrPathRow {
+                        .enumerate()
+                        .map(|(i, p)| CrPathRow {
                             id: id_i32(p.0),
                             row: model.path_row(p).into(),
+                            edit_spoken: format!(
+                                "Edit spending path {} of {}",
+                                i + 1,
+                                model.refuge_name(r)
+                            )
+                            .into(),
+                            remove_spoken: format!(
+                                "Remove spending path {} of {}",
+                                i + 1,
+                                model.refuge_name(r)
+                            )
+                            .into(),
                             editing: editing == Some(p),
                             parts: ModelRc::new(VecModel::from(if editing == Some(p) {
                                 editor_parts(model, p)
diff --git a/crates/mr-gui/ui/round/create.slint b/crates/mr-gui/ui/round/create.slint
--- a/crates/mr-gui/ui/round/create.slint
+++ b/crates/mr-gui/ui/round/create.slint
@@ -202,6 +202,8 @@ export struct CrEdPart {
     number: int,
     lo: int,
     hi: int,
+    fewer-spoken: string,
+    more-spoken: string,
     on: bool,
     enabled: bool,
     text: string,
@@ -211,6 +213,8 @@ export struct CrEdPart {
 export struct CrPathRow {
     id: int,
     row: string,
+    edit-spoken: string,
+    remove-spoken: string,
     editing: bool,
     parts: [CrEdPart],
 }
@@ -1271,7 +1275,7 @@ component MenuEdPart inherits VerticalLayout {
             alignment: start;
             QuietButton {
                 label: "−";
-                spoken: "Fewer keys";
+                spoken: root.part.fewer-spoken;
                 enabled: root.part.number > root.part.lo;
                 clicked => { CreateBridge.set-path-keys(root.path, root.part.id, root.part.number - 1); }
             }
@@ -1284,7 +1288,7 @@ component MenuEdPart inherits VerticalLayout {
             }
             QuietButton {
                 label: "+";
-                spoken: "More keys";
+                spoken: root.part.more-spoken;
                 enabled: root.part.number < root.part.hi;
                 clicked => { CreateBridge.set-path-keys(root.path, root.part.id, root.part.number + 1); }
             }
@@ -1427,11 +1431,13 @@ component MenuRefuge inherits Rectangle {
                 }
                 QuietButton {
                     label: "Edit";
+                    spoken: p.edit-spoken;
                     enabled: CreateBridge.inputs-enabled;
                     clicked => { CreateBridge.open-path-editor(root.refuge.index, pi + 1); }
                 }
                 QuietButton {
                     label: "Remove";
+                    spoken: p.remove-spoken;
                     enabled: CreateBridge.inputs-enabled;
                     clicked => { CreateBridge.remove-path(p.id); }
                 }
```

### 4.4 s26: crates/refugium-view/src/create/menu/plane.rs (:54)

At most `MAX_REFUGES` names are taken, so one of the first `MAX_REFUGES + 1` candidates is always free, and the result does not change.

```diff fix-D-s26
diff --git a/crates/refugium-view/src/create/menu/plane.rs b/crates/refugium-view/src/create/menu/plane.rs
--- a/crates/refugium-view/src/create/menu/plane.rs
+++ b/crates/refugium-view/src/create/menu/plane.rs
@@ -51,6 +51,7 @@ impl Plane {
         let title = band.title();
         std::iter::once(title.to_owned())
             .chain((2u32..).map(|n| format!("{title} {n}")))
+            .take(MAX_REFUGES + 1)
             .find(|n| !self.refuges.iter().any(|r| &r.name == n))
             .unwrap_or_else(|| title.to_owned())
     }
```

### 4.5 m1: crates/refugium-view/src/create/mod.rs (:2775, :2846, :2952, :2975)

```diff fix-D-m1
diff --git a/crates/refugium-view/src/create/mod.rs b/crates/refugium-view/src/create/mod.rs
--- a/crates/refugium-view/src/create/mod.rs
+++ b/crates/refugium-view/src/create/mod.rs
@@ -2772,7 +2772,7 @@ impl CreateModel {
     /// The path line call step 3 makes when it opens: none while the node is
     /// not Synced (§8.3); otherwise at the session tip, with no Core call.
     pub fn path_call(&self, node: &Node) -> Option<PathCall> {
-        if node.state() != &NodeState::Synced || self.date_refusal_gate().is_some() {
+        if node.state() != &NodeState::Synced || self.step3_gate_off().is_some() {
             return None;
         }
         Some(PathCall {
@@ -2843,7 +2843,7 @@ impl CreateModel {
     pub fn path_line(&self, node: &Node) -> PathLine {
         if let Some(Gate {
             reason: Some(r), ..
-        }) = self.date_refusal_gate()
+        }) = self.step3_gate_off()
         {
             return PathLine::Waiting(r);
         }
@@ -2949,7 +2949,7 @@ impl CreateModel {
         if let Some(line) = node.job_line() {
             return Gate::off(line);
         }
-        if let Some(g) = self.date_refusal_gate() {
+        if let Some(g) = self.step3_gate_off() {
             return g;
         }
         if !self.sibling {
@@ -2972,7 +2972,7 @@ impl CreateModel {
     /// refuse while step 4 or 5 is open (the clock passes it); the lock must
     /// then not be dropped from the template, so Mint and the path call
     /// refuse with step 3's reason.
-    fn date_refusal_gate(&self) -> Option<Gate> {
+    fn step3_gate_off(&self) -> Option<Gate> {
         if self.entry != Entry::BuildMyOwn {
             return None;
         }
```

## 5. New rows

### 5.1 i1 and c15 (crates/mr-gui/tests/create_round_behaviour.rs, appended)

`bmo_at_step5` builds a Build my own card through `install_round` and `CreateHandle::set_clock`:

1. It opens step 3 and adds an Everyday refuge.
2. It sets the refuge's path to Not before tomorrow (by the test clock).
3. It fills step 4 and opens step 5, with Mint enabled.

Then each row moves the clock a day without the app knowing:

- `s4c_mint_reads_the_clock` is row (a), the I-1 guard. It calls `CreateBridge.mint`, the callback the Mint button calls, and Mint refuses: no job is made, and the reason is step 3's.
- `s4c_redraw_reads_the_clock` is row (b). It opens step 5 again (a redraw) and does not press anything. Mint is disabled and shows step 3's reason.

Row (a) calls the callback and does not press the screen button. On main the Build my own step 5 bar button calls Save, not Mint (author report I-A, outside this FIX).

```diff fix-R-c15
diff --git a/crates/mr-gui/tests/create_round_behaviour.rs b/crates/mr-gui/tests/create_round_behaviour.rs
--- a/crates/mr-gui/tests/create_round_behaviour.rs
+++ b/crates/mr-gui/tests/create_round_behaviour.rs
@@ -2856,3 +2861,109 @@ fn create_step4_order_on_screen() {
     }
     assert!(failures.is_empty(), "{}", failures.join("\n"));
 }
+
+// ---- S4 close (FIX_w14s2_s4_close): Create's wall clock, `CreateHandle::set_clock` ----------
+
+/// A wall clock the row moves.
+struct MovedClock(std::sync::atomic::AtomicU64);
+
+impl Clock for MovedClock {
+    fn now(&self) -> u64 {
+        self.0.load(std::sync::atomic::Ordering::SeqCst)
+    }
+}
+
+/// Build my own over `clock`, at step 5 with Mint enabled: Alice's Everyday
+/// path with Not before the date of tomorrow (by `clock`), its seat's key
+/// entered and step 4's ticks given.
+fn bmo_at_step5(sc: &ScriptedCore, clock: &std::sync::Arc<MovedClock>) -> AppWindow {
+    use refugium_view::create::menu::{self, Offer, path};
+    init();
+    let app = AppWindow::new().unwrap();
+    app.window()
+        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
+    let installed = shell::install_round(
+        &app,
+        fixtures::profiles(),
+        Box::new(sc.factory()),
+        Rc::new(InstantClock::new()),
+    );
+    installed.create.set_clock(clock.clone());
+    std::mem::forget(installed);
+    app.show().unwrap();
+    shell::start_up_connect(&app);
+    settle(&app);
+    by_label(&app, "Create a setup").invoke_accessible_default_action();
+    let b = app.global::<CreateBridge>();
+    b.invoke_choose_preset(menu::BMO_CARD.into());
+    let mut m = create::CreateModel::new();
+    assert!(m.choose_build_my_own());
+    assert!(b.invoke_open_step(3));
+    assert!(m.open_step(3));
+    b.invoke_press_offer(0);
+    let r = m.offer_press(Offer::Everyday).unwrap();
+    let p = i32::try_from(m.paths(r)[0].0).unwrap();
+    let tomorrow = i64::try_from(clock.now() / 86_400).unwrap() + 1;
+    b.invoke_set_nb_on(p, true);
+    b.invoke_set_nb_mode(p, 1);
+    b.invoke_set_path_field(p, 2, path::date_text(tomorrow).into());
+    assert!(b.invoke_open_step(4));
+    settle(&app);
+    b.invoke_edit_key(0, REC0.into());
+    b.invoke_set_sibling(true);
+    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
+    for w in words {
+        b.invoke_toggle_first_word(w.letter);
+    }
+    assert!(b.invoke_open_step(5));
+    settle(&app);
+    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
+    app
+}
+
+/// Step 3's gate reason once Alice's Everyday Not before date is today.
+const DATE_GONE: &str = "Spending path 1 of Everyday: Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.";
+
+/// choices15 / r2 I-1 (S4-9 "Step 3's gate at steps 4 and 5"): the clock
+/// moves a day while step 5 is open and nothing redraws; Mint reads the
+/// clock first, so it refuses with step 3's reason and makes no Mint job.
+#[test]
+fn s4c_mint_reads_the_clock() {
+    let sc = script();
+    let clock = std::sync::Arc::new(MovedClock(now().into()));
+    let app = bmo_at_step5(&sc, &clock);
+    let b = app.global::<CreateBridge>();
+    let jobs = sc.made_jobs().len();
+    clock
+        .0
+        .fetch_add(86_400, std::sync::atomic::Ordering::SeqCst);
+    // Mint, through CreateBridge's `mint` callback.
+    b.invoke_mint();
+    settle(&app);
+    assert_eq!(
+        sc.made_jobs().len(),
+        jobs,
+        "Mint made a job: {}",
+        b.get_job_text()
+    );
+    assert!(!b.get_minted());
+    assert!(!b.get_mint_enabled());
+    assert_eq!(b.get_mint_reason().as_str(), DATE_GONE);
+}
+
+/// choices15 (refresh half): the clock moves a day while step 5 is open, and
+/// a redraw (step 5 opened again) reads it: Mint is disabled with step 3's
+/// reason before any press.
+#[test]
+fn s4c_redraw_reads_the_clock() {
+    let sc = script();
+    let clock = std::sync::Arc::new(MovedClock(now().into()));
+    let app = bmo_at_step5(&sc, &clock);
+    let b = app.global::<CreateBridge>();
+    clock
+        .0
+        .fetch_add(86_400, std::sync::atomic::Ordering::SeqCst);
+    assert!(b.invoke_open_step(5));
+    assert!(!b.get_mint_enabled());
+    assert_eq!(b.get_mint_reason().as_str(), DATE_GONE);
+}
```

### 5.2 m2 (crates/refugium-view/tests/create_menu.rs, a second block in `rv_refused_lock_dropped`)

The example's fourth Vault path is a Secondary heir. The block sets its date to today + 457, the earliest the path allows, and the model's `set_now` moves the clock a day. Step 3, Mint, the path call, the path line and `begin_mint` then all refuse with the Secondary heir date text. That text names the new floor, 2028-01-04.

```diff fix-R-m2
diff --git a/crates/refugium-view/tests/create_menu.rs b/crates/refugium-view/tests/create_menu.rs
--- a/crates/refugium-view/tests/create_menu.rs
+++ b/crates/refugium-view/tests/create_menu.rs
@@ -3944,6 +3944,38 @@ fn rv_refused_lock_dropped() {
     assert_eq!(ex.m.path_line(&unsynced), PathLine::Waiting(reason.clone()));
     let err = ex.m.begin_mint(&mut node).expect_err("Mint refused");
     assert_eq!(err.reason.as_deref(), Some(reason.as_str()));
+    // r2-m2: a Secondary heir's date at its earliest allowed day (today + 457)
+    // passes step 3; a day later it is under the floor, and Mint and the path
+    // call refuse with the Secondary heir date text, naming the new floor.
+    let mut ex = example();
+    let s = ex.m.paths(ex.vault)[3];
+    ex.m.set_nb_mode(s, NbMode::Date);
+    let first = i64::try_from(NOW / 86_400).unwrap() + 457;
+    ex.m.set_field(
+        s,
+        Field::NotBefore,
+        &refugium_view::create::menu::path::date_text(first),
+    );
+    assert_eq!(ex.m.field_refusal(s, Field::NotBefore), None);
+    ready(&mut ex.m);
+    let (mut node, _sc) = connected(324_700);
+    assert!(ex.m.refuges_gate().enabled);
+    assert!(ex.m.mint_gate(&node).enabled);
+    assert!(ex.m.path_call(&node).is_some());
+    ex.m.set_now(NOW + 86_400);
+    let reason = ex.m.refuges_gate().reason.expect("the step 3 reason");
+    assert_eq!(
+        reason,
+        "Spending path 4 of Vault: Enter a date as YYYY-MM-DD, from 2028-01-04 to 2038-01-19: a secondary heir's date is at least 455 days after Mint."
+    );
+    assert_eq!(
+        ex.m.mint_gate(&node).reason.as_deref(),
+        Some(reason.as_str())
+    );
+    assert!(ex.m.path_call(&node).is_none());
+    assert_eq!(ex.m.path_line(&node), PathLine::Waiting(reason.clone()));
+    let err = ex.m.begin_mint(&mut node).expect_err("Mint refused");
+    assert_eq!(err.reason.as_deref(), Some(reason.as_str()));
 }
 
 // ---- whole-diff s2: tests for the mutation survivors -------------------------------
```

### 5.3 c11 (crates/mr-gui/tests/create_menu_behaviour.rs, appended)

- `s4c_path_buttons_spoken`: two refuges, Everyday (two paths) and the one the M1 offer ("Add: <creator> alone after a wait") makes (one path). For each path, "Edit spending path <j> of <refuge name>" names exactly one button, and so does "Remove spending path <j> of <refuge name>". No button is named a bare "Edit" or "Remove". Pressing "Remove spending path 2 of <the first refuge>" removes that path, and the name is then gone from the screen.
- `s4c_stepper_buttons_spoken`: a Vault with a Decaying multisig of all three people (the creator and two heirs). Each of the four names labels exactly one button, and neither bare name, "Fewer keys" or "More keys", is spoken. Pressing "More keys at first" raises the first value by one, and the path row on screen matches the model's. Then a second Vault gets a Multisig of two people. Its editor has "Fewer keys" and "More keys", one button each, and no "Fewer keys at first".

```diff fix-R-c11
diff --git a/crates/mr-gui/tests/create_menu_behaviour.rs b/crates/mr-gui/tests/create_menu_behaviour.rs
--- a/crates/mr-gui/tests/create_menu_behaviour.rs
+++ b/crates/mr-gui/tests/create_menu_behaviour.rs
@@ -778,3 +788,149 @@ fn s2_editor_values_on_screen() {
         steppers_match(&app, &m, ms);
     }
 }
+
+// ---- S4 close (FIX_w14s2_s4_close): spoken names (architect s4-close Q4) ----------
+
+/// Each path row's "Edit" and "Remove" is spoken "Edit spending path <j> of
+/// <refuge name>" and "Remove spending path <j> of <refuge name>", one button
+/// each, and no button is spoken a bare "Edit" or "Remove".
+#[test]
+fn s4c_path_buttons_spoken() {
+    let sc = script();
+    let app = open_bmo(&sc);
+    let b = app.global::<CreateBridge>();
+    let mut m = twin();
+    assert!(b.invoke_open_step(2));
+    assert!(m.open_step(2));
+    let hid = b.invoke_add_person();
+    let h = m.add_person();
+    b.invoke_tick_role(hid, 2, true);
+    m.tick_role(h, Role::Heir, true);
+    assert!(b.invoke_open_step(3));
+    assert!(m.open_step(3));
+    b.invoke_press_offer(0);
+    let r1 = m.offer_press(Offer::Everyday).unwrap();
+    b.invoke_press_offer(1);
+    let r2 = m.offer_press(Offer::M1).unwrap();
+    // A second path in the first refuge: Alice's Emergency key.
+    click(&app, m.add_path_label(r1), 0);
+    m.open_picker(r1);
+    let a = m.people()[0];
+    click(&app, &m.person_title(a), 0);
+    m.picker_tick(a, true);
+    click(&app, PathKind::Emergency.label(), 0);
+    m.picker_choose(PathKind::Emergency);
+    click(&app, "Add this path", 0);
+    let e = m.picker_add().unwrap();
+    assert_eq!(m.paths(r1).len(), 2);
+    for (r, n) in [(r1, 2), (r2, 1)] {
+        for j in 1..=n {
+            for verb in ["Edit", "Remove"] {
+                let name = format!("{verb} spending path {j} of {}", m.refuge_name(r));
+                assert_eq!(
+                    by_role(&app, &name, AccessibleRole::Button).len(),
+                    1,
+                    "{name}"
+                );
+            }
+        }
+    }
+    assert!(!has_label(&app, "Edit"), "a bare \"Edit\" is spoken");
+    assert!(!has_label(&app, "Remove"), "a bare \"Remove\" is spoken");
+    // Each name is its own path's button: removing path 2 of the first refuge
+    // removes that path.
+    let name = format!("Remove spending path 2 of {}", m.refuge_name(r1));
+    by_role(&app, &name, AccessibleRole::Button)[0].invoke_accessible_default_action();
+    m.remove_path(e);
+    assert_eq!(m.paths(r1).len(), 1);
+    assert!(by_role(&app, &name, AccessibleRole::Button).is_empty());
+}
+
+/// A Decaying multisig's two steppers are spoken "Fewer keys at first" /
+/// "More keys at first" and "Fewer keys after the wait" / "More keys after
+/// the wait", one button each; a Multisig's stepper keeps "Fewer keys" /
+/// "More keys".
+#[test]
+fn s4c_stepper_buttons_spoken() {
+    let sc = script();
+    let app = open_bmo(&sc);
+    let b = app.global::<CreateBridge>();
+    let mut m = twin();
+    assert!(b.invoke_open_step(2));
+    assert!(m.open_step(2));
+    for _ in 0..2 {
+        let id = b.invoke_add_person();
+        let h = m.add_person();
+        b.invoke_tick_role(id, 2, true);
+        m.tick_role(h, Role::Heir, true);
+    }
+    assert!(b.invoke_open_step(3));
+    assert!(m.open_step(3));
+    // A Decaying multisig of all three people, in a Vault.
+    click(&app, menu::ADD_REFUGE_HERE, 2);
+    let v = m.add_refuge(Band::Vault).unwrap();
+    click(&app, menu::ADD_FIRST_PATH, 0);
+    m.open_picker(v);
+    for id in m.people() {
+        click(&app, &m.person_title(id), 0);
+        m.picker_tick(id, true);
+    }
+    click(&app, PathKind::Decaying.label(), 0);
+    m.picker_choose(PathKind::Decaying);
+    click(&app, "Add this path", 0);
+    let d = m.picker_add().unwrap();
+    b.invoke_open_path_editor(1, 1);
+    m.open_editor(d);
+    for name in [
+        "Fewer keys at first",
+        "More keys at first",
+        "Fewer keys after the wait",
+        "More keys after the wait",
+    ] {
+        assert_eq!(
+            by_role(&app, name, AccessibleRole::Button).len(),
+            1,
+            "{name}"
+        );
+    }
+    assert!(
+        !has_label(&app, "Fewer keys"),
+        "a bare \"Fewer keys\" is spoken"
+    );
+    assert!(
+        !has_label(&app, "More keys"),
+        "a bare \"More keys\" is spoken"
+    );
+    // "More keys at first" is the first stepper's button.
+    let k = m.path_keys(d);
+    by_role(&app, "More keys at first", AccessibleRole::Button)[0]
+        .invoke_accessible_default_action();
+    m.set_path_keys(d, k + 1);
+    assert_eq!(m.path_keys(d), k + 1);
+    all_shown(&app, &[m.path_row(d)]);
+    // A Multisig of two people, in a second Vault: "Fewer keys" / "More keys".
+    click(&app, "Done", 0);
+    m.close_editor();
+    click(&app, menu::ADD_REFUGE_HERE, 2);
+    let v2 = m.add_refuge(Band::Vault).unwrap();
+    click(&app, menu::ADD_FIRST_PATH, 0);
+    m.open_picker(v2);
+    for id in m.people().into_iter().take(2) {
+        click(&app, &m.person_title(id), 0);
+        m.picker_tick(id, true);
+    }
+    click(&app, PathKind::Multisig.label(), 0);
+    m.picker_choose(PathKind::Multisig);
+    click(&app, "Add this path", 0);
+    let ms = m.picker_add().unwrap();
+    b.invoke_open_path_editor(2, 1);
+    m.open_editor(ms);
+    for name in ["Fewer keys", "More keys"] {
+        assert_eq!(
+            by_role(&app, name, AccessibleRole::Button).len(),
+            1,
+            "{name}"
+        );
+    }
+    assert!(!has_label(&app, "Fewer keys at first"));
+}
```

## 6. Tests that change

| test | file | why |
|---|---|---|
| `s4_plane_on_screen` | crates/mr-gui/tests/create_menu_behaviour.rs | It read the path buttons by the bare "Edit" and "Remove". It now reads them by their spoken names |
| `steppers_match`, `step_keys` and the new `stepper_names` helper (used by `s2_editor_values_on_screen`) | crates/mr-gui/tests/create_menu_behaviour.rs | It found the stepper buttons by "Fewer keys" / "More keys". A Decaying multisig's buttons now carry the "at first" / "after the wait" names, and each name must label exactly one button |
| `gui_surv_edit_button_opens_its_own_refuges_path` | crates/mr-gui/tests/create_menu_survivors.rs | It clicked the second bare "Edit". It now clicks "Edit spending path 1 of <refuge name>" for each refuge |
| `app_with` (the `init` helper) | crates/mr-gui/tests/create_round_behaviour.rs | The once-only backend init moves into `init()` so `bmo_at_step5` can call `install_round` itself |

```diff fix-T-c11
diff --git a/crates/mr-gui/tests/create_menu_behaviour.rs b/crates/mr-gui/tests/create_menu_behaviour.rs
--- a/crates/mr-gui/tests/create_menu_behaviour.rs
+++ b/crates/mr-gui/tests/create_menu_behaviour.rs
@@ -159,8 +159,8 @@ fn s4_plane_on_screen() {
     let mut card = vec![
         m.path_row(p),
         "Refuge name".to_string(),
-        "Edit".into(),
-        "Remove".into(),
+        format!("Edit spending path 1 of {}", m.refuge_name(r)),
+        format!("Remove spending path 1 of {}", m.refuge_name(r)),
     ];
     card.push(m.add_path_label(r).into());
     card.push(m.remove_refuge_spoken(r));
@@ -575,6 +575,15 @@ fn all_labelled(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
     v
 }
 
+/// Stepper `i`'s spoken "fewer" and "more" names (architect s4-close Q4).
+fn stepper_names(m: &CreateModel, p: PathId, i: usize) -> (&'static str, &'static str) {
+    match (m.path_kind(p) == Some(PathKind::Decaying), i) {
+        (true, 0) => ("Fewer keys at first", "More keys at first"),
+        (true, _) => ("Fewer keys after the wait", "More keys after the wait"),
+        (false, _) => ("Fewer keys", "More keys"),
+    }
+}
+
 /// Each stepper's "Fewer keys" / "More keys" is enabled exactly when the model's
 /// range allows it, and the path's row is the model's (S4-5 "Keys needed").
 fn steppers_match(app: &AppWindow, m: &CreateModel, p: PathId) {
@@ -587,20 +596,21 @@ fn steppers_match(app: &AppWindow, m: &CreateModel, p: PathId) {
         let a = m.path_keys_after(p);
         want.push((a > lo, a < hi));
     }
-    let fewer = all_labelled(app, "Fewer keys");
-    let more = all_labelled(app, "More keys");
-    assert_eq!((fewer.len(), more.len()), (want.len(), want.len()));
     for (i, (f, mo)) in want.into_iter().enumerate() {
-        assert_eq!(fewer[i].accessible_enabled(), Some(f), "Fewer keys {i}");
-        assert_eq!(more[i].accessible_enabled(), Some(mo), "More keys {i}");
+        let (fewer, more) = stepper_names(m, p, i);
+        let (fewer, more) = (all_labelled(app, fewer), all_labelled(app, more));
+        assert_eq!((fewer.len(), more.len()), (1, 1), "stepper {i}");
+        assert_eq!(fewer[0].accessible_enabled(), Some(f), "Fewer keys {i}");
+        assert_eq!(more[0].accessible_enabled(), Some(mo), "More keys {i}");
     }
     all_shown(app, &[m.path_row(p)]);
 }
 
 /// Press stepper `i`'s button on the screen and in the twin.
 fn step_keys(app: &AppWindow, m: &mut CreateModel, p: PathId, i: usize, more: bool) {
-    let label = if more { "More keys" } else { "Fewer keys" };
-    all_labelled(app, label)[i].invoke_accessible_default_action();
+    let (fewer, plus) = stepper_names(m, p, i);
+    let label = if more { plus } else { fewer };
+    all_labelled(app, label)[0].invoke_accessible_default_action();
     let cur = if i == 0 {
         m.path_keys(p)
     } else {
diff --git a/crates/mr-gui/tests/create_menu_survivors.rs b/crates/mr-gui/tests/create_menu_survivors.rs
--- a/crates/mr-gui/tests/create_menu_survivors.rs
+++ b/crates/mr-gui/tests/create_menu_survivors.rs
@@ -128,8 +128,12 @@ fn gui_surv_edit_button_opens_its_own_refuges_path() {
             .first()
             .map(|e| e.accessible_checked())
     };
-    // The second refuge's Edit button (the second "Edit" on the page).
-    click(&app, "Edit", 1);
+    // The second refuge's Edit button.
+    click(
+        &app,
+        &format!("Edit spending path 1 of {}", m.refuge_name(r2)),
+        0,
+    );
     m.open_editor(p2);
     assert_eq!(m.editor_open(), Some(p2));
     assert_eq!(
@@ -140,7 +144,11 @@ fn gui_surv_edit_button_opens_its_own_refuges_path() {
     click(&app, "Done", 0);
     m.close_editor();
     // The first refuge's Edit button.
-    click(&app, "Edit", 0);
+    click(
+        &app,
+        &format!("Edit spending path 1 of {}", m.refuge_name(r1)),
+        0,
+    );
     m.open_editor(p1);
     assert_eq!(
         wait_box(),
```

```diff fix-T-c15
diff --git a/crates/mr-gui/tests/create_round_behaviour.rs b/crates/mr-gui/tests/create_round_behaviour.rs
--- a/crates/mr-gui/tests/create_round_behaviour.rs
+++ b/crates/mr-gui/tests/create_round_behaviour.rs
@@ -49,9 +49,14 @@ fn script() -> ScriptedCore {
     sc
 }
 
-fn app_with(sc: &ScriptedCore) -> AppWindow {
+/// Slint's testing backend, once per test binary.
+fn init() {
     static INIT: std::sync::Once = std::sync::Once::new();
     INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
+}
+
+fn app_with(sc: &ScriptedCore) -> AppWindow {
+    init();
     let app = AppWindow::new().unwrap();
     app.window()
         .set_size(slint::LogicalSize::new(1440.0, 40000.0));
```

## 7. RED rows

Each row's command runs from the tree root, in the `nix develop .#` devShell. The gate runs each one as printed. "RED tree" is main plus the T and R blocks, with no D block. "Proof tree" is main plus every block. A plant is a one-line edit the gate makes and then reverts.

"RED tree" is main plus the T and R blocks, with no D block. "Proof tree" is main plus every block. A plant is a one-line `sed -i` edit that the gate makes and then reverts:

- **P584** on `crates/mr-gui/src/create_round.rs`. It deletes the r2 I-1 fix line, which is :584 on main and reads `ctl.clock.now()` at :592 in the proof tree.

  ```sh
  sed -i '/^fn start_mint(/,/^}/{/model\.set_now(/d}' crates/mr-gui/src/create_round.rs
  ```

- **P1543** on `crates/mr-gui/src/create_round.rs`. It deletes refresh's `set_now` line.

  ```sh
  sed -i '/^fn refresh(/,/^}/{/ctl\.model\.set_now(/d}' crates/mr-gui/src/create_round.rs
  ```

- **PM2** on `crates/refugium-view/src/create/menu/path.rs`. It mutates nb_refusal's Secondary heir Date branch at :489.

  ```sh
  sed -i 's/let lo = if secondary { today + 457 }/let lo = if secondary { today - 457 }/' crates/refugium-view/src/create/menu/path.rs
  ```

- **PS26** on `crates/refugium-view/src/create/menu/plane.rs`. It deletes the `!` at :54.

  ```sh
  sed -i 's/\.find(|n| !self\.refuges/.find(|n| self.refuges/' crates/refugium-view/src/create/menu/plane.rs
  ```

The s26 rows bound the hang with `--config-file to.toml`. Here `to.toml` holds these two lines:

```toml
[profile.default]
slow-timeout = { period = "30s", terminate-after = 2 }
```

**RED-1 (i1), I-1 row (a).**

```sh
cargo nextest run --locked --no-fail-fast -p mr-gui --test create_round_behaviour -E 'test(=s4c_mint_reads_the_clock)'
```

- RED tree: the build fails with ``error[E0599]: no method named `set_clock` found for struct `CreateHandle` in the current scope``.
- Proof tree with P584: `1 test run: 0 passed, 1 failed`. It panics at `crates/mr-gui/tests/create_round_behaviour.rs:2943:5` with ``assertion `left == right` failed: Mint made a job: Your node's newest block is more than 2 hours old. Check its connection to peers, then press Mint.``, `left: 2`, `right: 1`. The job was made, and run_mint then read the moved clock.
- Proof tree, no plant: `1 test run: 1 passed` (run with RED-2 below, the gate sees `2 tests run: 2 passed`).

**RED-2 (c15), row (b).**

```sh
cargo nextest run --locked --no-fail-fast -p mr-gui --test create_round_behaviour -E 'test(=s4c_redraw_reads_the_clock)'
```

- RED tree: the build fails with the same E0599.
- Proof tree with P1543: `1 test run: 0 passed, 1 failed`. It panics at `crates/mr-gui/tests/create_round_behaviour.rs:2967:5` with `assertion failed: !b.get_mint_enabled()`.
- Proof tree, no plant: `1 test run: 1 passed`.

**RED-3 (m2).**

```sh
cargo nextest run --locked --no-fail-fast -p refugium-view --test create_menu -E 'test(=rv_refused_lock_dropped)'
```

- RED tree with PM2: `1 test run: 0 passed, 1 failed`. It panics at `crates/refugium-view/tests/create_menu.rs:3966:45` with `the step 3 reason`.
- Proof tree with PM2: the same.
- Proof tree, no plant: `1 test run: 1 passed`. The row also passes on main: it is a guard, and PM2 is its RED.

**RED-4 (m1).**

```sh
grep -c date_refusal_gate crates/refugium-view/src/create/mod.rs
grep -c step3_gate_off crates/refugium-view/src/create/mod.rs
```

- RED tree: `4`, then `0`.
- Proof tree: `0`, then `4`.

**RED-5 (s26).**

```sh
cargo nextest run --locked --no-fail-fast --config-file to.toml -p refugium-view --test create_menu -E 'test(=s4_refuge_name_refusals) | test(=s4p_plane_card_parts)'
```

- RED tree with PS26: the gate runs `s4_refuge_name_refusals` alone, and gets `TIMEOUT [  60.003s] (1/1) refugium-view::create_menu s4_refuge_name_refusals` and `1 test run: 0 passed, 1 timed out`.
- Proof tree with PS26: `2 tests run: 0 passed, 2 failed`, with no TIMEOUT. `s4_refuge_name_refusals` panics at `crates/refugium-view/tests/create_menu.rs:520:5` with `left: "Vault"` and `right: "Vault 2"`. `s4p_plane_card_parts` panics at `:1633:5` with `left: "Middle"` and `right: "Middle 2"`.
- Proof tree, no plant: both pass (they are in the full nextest run).

**RED-6 (n1).**

```sh
grep -c -e d954848b -e 'Upstream master$' Cargo.toml
grep -c 93643997 Cargo.toml
```

- RED tree: `3`, then `1`.
- Proof tree: `0`, then `3`.

**RED-7 (c11), the path rows.**

```sh
cargo nextest run --locked --no-fail-fast -p mr-gui --test create_menu_behaviour -E 'test(=s4c_path_buttons_spoken)'
```

- RED tree: `1 test run: 0 passed, 1 failed`, with ``assertion `left == right` failed: Edit spending path 1 of Everyday``, `left: 0`, `right: 1`.
- Proof tree: `1 test run: 1 passed`.

**RED-8 (c11), the steppers.**

```sh
cargo nextest run --locked --no-fail-fast -p mr-gui --test create_menu_behaviour -E 'test(=s4c_stepper_buttons_spoken)'
```

- RED tree: `1 test run: 0 passed, 1 failed`, with ``assertion `left == right` failed: Fewer keys at first``, `left: 0`, `right: 1`.
- Proof tree: `1 test run: 1 passed`.

**GREEN-T (the tests that change, proof tree).**

```sh
cargo nextest run --locked --no-fail-fast -p mr-gui --test create_menu_behaviour -E 'test(=s4c_path_buttons_spoken) | test(=s4c_stepper_buttons_spoken) | test(=s4_plane_on_screen) | test(=s2_editor_values_on_screen)'
cargo nextest run --locked --no-fail-fast -p mr-gui --test create_menu_survivors -E 'test(=gui_surv_edit_button_opens_its_own_refuges_path)'
```

- Proof tree: `4 tests run: 4 passed`, then `1 test run: 1 passed`.

The I-1 row is RED on main only as a build error, because the seam it needs is part of this FIX. The ruled RED, "fails with :584 deleted and passes with it present", is RED-1 on the proof tree, with and without P584. With the line deleted, `refresh` still sets step 3's reason after the press, so only the made-jobs assertion catches the plant. The gate's self-test removes that assertion and shows the gate going RED.

## 8. Coverage map (spec sentence or ruling -> row)

| sentence or ruling | row |
|---|---|
| S1: "Edit" spoken "Edit spending path <j> of <refuge name>" | `s4c_path_buttons_spoken`, `s4_plane_on_screen`, `gui_surv_edit_button_opens_its_own_refuges_path` |
| S1: "Remove" spoken "Remove spending path <j> of <refuge name>" (and it removes that path) | `s4c_path_buttons_spoken`, `s4_plane_on_screen` |
| S2: Multisig stepper spoken "Fewer keys" / "More keys" | `s4c_stepper_buttons_spoken` (second half), `s2_editor_values_on_screen` (through `steppers_match`) |
| S3: Decaying multisig steppers' four names | `s4c_stepper_buttons_spoken`, `s2_editor_values_on_screen` (through `steppers_match`) |
| Q2 row (a) / I-1: Mint after the day changes refuses with step 3's reason (L122-123, S4-9 "Step 3's gate at steps 4 and 5") | `s4c_mint_reads_the_clock` (and the P584 plant) |
| Q2 row (b): a redraw after the day changes shows step 3's reason (S4-9) | `s4c_redraw_reads_the_clock` (and the P1543 plant) |
| Q2 seam: `CreateHandle::set_clock`, beside `set_api`, defaulting to `SystemClock` | both s4c_ rows in create_round_behaviour (they compile only with the seam) |
| r2-m2: a Secondary heir's date crossing its floor refuses at step 3, Mint and the path call with the S4-6 Secondary heir date text | `rv_refused_lock_dropped` second block (and the PM2 plant) |
| s2-6: `default_name` bounded, and its `!` mutant fails fast | `s4_refuge_name_refusals`, `s4p_plane_card_parts` (the PS26 plant: TIMEOUT on main, 2 failed with the fix) |
| r2-m1: the rename | the grep row (4 -> 0, and `step3_gate_off` at 4 sites) |
| wd-s1-n1: the stale pin comment | the grep row (3 -> 0, and 93643997 on 3 lines) |

## 9. Gate

`FIX=design/FIX_w14s2_s4_close.md nix develop .# -c bash scripts/s4-close-fix-gate.sh all` does three things:

1. It extracts the blocks and builds both trees from `origin/main`.
2. It runs every row in section 7, red and proof, with the plants.
3. It runs the full CI suite on the proof tree: fmt, nextest (whole workspace), doc tests, clippy (both targets), deny self-test, codec-check and its self-test, unwrap-deny, run-decision-test and code-docs-check. It also runs code-docs-check on this checkout.

`FIX=design/FIX_w14s2_s4_close.md nix develop .# -c bash scripts/s4-close-fix-gate.sh self-test` takes the made-jobs assertion out of the I-1 row and shows the gate going RED: the P584 plant then survives, the gate prints `FAIL I-1 (broken row): ...` and `RESULT: 1 failure(s)`, and it exits 1. That exit is the expected result. The script header lists what the gate does not cover.

## 10. FOLLOWUPS closure edits (design/FOLLOWUPS.md, in the GREEN commit)

In each of the six entries below, the line `- Status: owed-to-build` becomes `- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)`:

- `s4-build-choices11-a11y`
- `s4-build-choices15-refresh-clock-row`
- `s4-build-r2-m2-secondary-heir-crossing-row`
- `s4-build-r2-m1-gate-fn-name`
- `s4-build-s2-6`
- `s4-wd-s1-n1-stale-pin-comment`

The I-1 guard has no slug of its own. It closes with `s4-build-choices15-refresh-clock-row`, which carries row (a).

## 11. Not in this FIX

- s2-1 to s2-5, and the two two-role kit lines (Q3: their own phase).
- The c11 words on the WORDING_REVIEW master list: that list is in mnemonic-refugium, outside this PR. The author report records this as a must-decide.
- Build my own step 5's "Mint" bar button calls Save (author report I-A): a must-decide for the coordinator.
