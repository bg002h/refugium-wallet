# FIX_sec-rw-sl-dialog-pw: the Save and Open dialogs' typed passwords and the save layer's draft bytes are wiped when emptied or dropped

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22, FIX author for the secret backlog fan-out (unit
`sec-rw-sl-dialog-pw`). Base: origin/main 4656cd307aa5ce7cd738b40ad82907b56330512e. Track: small (the coordinator
confirms, section 0). Class: other (no funds path). Rows: `saveload-plaintext-not-zeroized` (I) and its duplicate
`k-saveload-plaintext` (I) in coordinator `status/secret-criticals.md`; also the Minor
`rw163-s1-m1-model-draft-plaintext`. Recon: coordinator `agent-reports/secret-recon-rw-1122.md` (unit 2).

Everything executable here is run by `scripts/sec-rw-sl-dialog-pw-fix-gate.sh` (section 9): the two diff blocks are
extracted from this document and applied to the base; the rows are seen to fail without the production block and to
pass with it; five planted mutants are each caught; then fmt, clippy and refugium-view's suite run on the result.

## 0. Track, and the two questions (ruled)

Track. The recon proposes small; the earlier build brief (coordinator `briefs/build-saveload-zeroize.md:28`) put the
dialog password out of scope as "A5b", and `agent-reports/sweep-1122/grade-rw.md:29` says "A5b full track". This
FIX adds no flag, command, holder-visible text or refusal; no type reaches the Slint bridge (`SaveLoadBridge` still
carries `string` properties; mr-gui does not change at all); every public signature of `SaveDialog`, `OpenDialog`,
`SaveSession` and `Password` stays as it is (mr-gui and the tests compile unchanged). It uses the `zeroize` crate the
crate already depends on (`crates/refugium-view/Cargo.toml:50`, 1.9.0) and adds one private type alias
(`SaveAsItem`) that clippy's `type_complexity` asks for. Track: small, confirmed by coordinator agent-reports/architect-sec-dialogpw-guiresidual.md: the "A5b full track" labels name A5b's locked arena and secret widget, which this FIX does not touch.

Q1 (zxcvbn), ruled by architect-sec-dialogpw-guiresidual. SL-13's weak-password check passes the typed text to
`zxcvbn::zxcvbn` (`crates/refugium-view/src/saveload/model.rs:225@4656cd30`); mr-gui runs it on every edit of
"Password" from the 12th character on, through the probe at `crates/mr-gui/src/save_load.rs:243-247@4656cd30`. One
call on a 22-character password frees 144 heap blocks that still hold it (section 8, M1). This FIX wipes the probe's
own copy. zxcvbn's copies are row `secfix-rw-sldlg-zxcvbn-copies`, closed by the separate small-track unit
`sec-rw-mrgui-zero-free` (mr-gui's global allocator zeroes every freed block); SL-13 does not change.
`k-saveload-plaintext` closes at this FIX's build merge.

Q2 (the draft plaintext outside the save layer). M-1 of coordinator
`agent-reports/review-rw163-zeroize-s1.md` predicted this and the allocator confirms it: the Create and Restore
models free copies of the decrypted draft every time they build or parse one. One `CreateModel::to_draft` call frees
4 blocks holding a participant's name. One `SaveSession::is_due_with` call frees 3. One open of a Create item frees 37
(serde_json parse, `items.rs` names and rows) (section 8, M2). mr-gui runs a due check on each refresh. This FIX wipes
every draft copy that `saveload/model.rs` keeps between saves (the long-lived ones: `last_written`, `tried`, the Save
dialog's draft, the jobs, `Loaded::Item`) and the three functions the row names. The models' churn is A5b (the
models hold the text on purpose; M-1). Ruled by architect-sec-dialogpw-guiresidual: the freed copies (the models'
churn, `items.rs` `loaded_draft`'s clone and `Continuation` when T30 closes) are wiped by `sec-rw-mrgui-zero-free`;
the copies the models and `Continuation` hold live are A5b's locked arena (`k-arena-absent`).
`saveload-plaintext-not-zeroized` is narrowed at this FIX's build merge and closes when `sec-rw-mrgui-zero-free` has
also merged.

The FIX is complete as written under both rulings: the
zero-free allocator wipes only freed blocks, while this FIX also wipes live buffers when they are emptied (T5, T13)
and keeps no stale draft copy alive.

## 1. The items

| # | Where @4656cd30 | Defect | Fix |
|---|---|---|---|
| A1 | `saveload/model.rs:233-234,516` | `SaveDialog.password`, `.again`, `OpenDialog.password` are plain `String` | `Zeroizing<String>` |
| A2 | `model.rs:275,285,554` | `set_password`/`set_again` assign `text.to_owned()`: the old `String` is freed unwiped on every press | assign a new `Zeroizing`, so the old one is wiped when it drops |
| A3 | `model.rs:390-391,433-434,697` | T5, the first save's success and T13 empty the fields with `clear()`: the bytes stay in the live block | `zeroize()` (wipes the whole capacity, keeps the block) |
| A4 | `saveload/format.rs:143-147` | `Password::new` collects the NFKD form into a `String` that regrows, freeing partial copies unwiped | size the `String` first (a counting pass over `nfkd()`), then extend it |
| A5 | `mr-gui/src/save_load.rs:243-247` | the probe `SaveDialog` copies the text on each edit and frees it unwiped | closed by A1/A2 (the probe drops a `Zeroizing`); zxcvbn's own copies are Q1 |
| B1 | `model.rs:1983-1992` `item_draft` | returns `r.data.clone()` as plain `Vec<u8>` | returns `Zeroizing<Vec<u8>>` |
| B2 | `model.rs:2065` `records_bytes` | plain `Vec<u8>`, grown by `extend_from_slice` (each regrowth frees a partial copy) | `Zeroizing<Vec<u8>>`, sized first |
| B3 | `model.rs:1113` `save_as_item` | returns a plain clone of `last_written` | returns `Zeroizing` (via the private alias `SaveAsItem`) |
| B4 | `model.rs:238,823,838` | `SaveDialog.draft`, `SaveSession.last_written`, `.tried` plain; each save frees the previous one unwiped | `Zeroizing<Vec<u8>>` |
| B5 | `model.rs:462-473,2200,2235,2011-2016,883` | `First::{Create,Setup,Item}`, `SaveJob.draft`, `SaveDone.draft`, `Loaded::Item`, `install`'s draft, the `pending`/`writable` tuples, `setup_work`'s stamp: plain | `Zeroizing<Vec<u8>>`; a `First::Create` draft moves into its `Record` (which zeroizes on drop) by `mem::take`, with no copy |
| B6 | `model.rs:1955-1970,2081` `setup_work`, `card_part` | the stamp and the card part grow by `extend_from_slice`; `setup_work` clones the step record | sized first, `Zeroizing`; the step record is borrowed, not cloned |

## 2. What the holder sees

Nothing changes. No text, refusal, exit code, order or timing changes. T5 still empties both password fields and
T13 still empties "Password" (the model's fields read `""` as before; mr-gui copies them back to the Slint fields as
before).

## 3. Spec delta (design/SPEC_gui_save_load_v0.md)

S1. §SL-18 item 8 (at design/SPEC_gui_save_load_v0.md@4656cd30:L744, which ends "until then, warned and accepted
(Brian's standing rule).") gets this sentence after it. Confirmed (architect-sec-dialogpw-guiresidual):

"Until then, the Save and Open dialogs' models hold a typed password in a buffer that is wiped when it is emptied or dropped, and the save session wipes the draft copies it keeps between saves; the Slint fields, the strength check's copies, the T30 question's copy of a finished setup's records and the Create and Restore models are not wiped (FIX_sec-rw-sl-dialog-pw)."

## 4. Code delta (block `fix-D-zeroize`)

Apply to the base with `git apply --recount`. It touches only `crates/refugium-view/src/saveload/model.rs` (outside
its `tests` module) and `crates/refugium-view/src/saveload/format.rs`. Notes for the builder:
- Never write `*self.password = text.to_owned()`. Assigning through `Zeroizing`'s `DerefMut` drops the old `String`
  without wiping it. Plant PDEREF in the gate proves that the rows catch it.
- `last_written`/`tried` comparisons use `.as_deref().map(Vec::as_slice)`, so they still compare bytes with bytes.
- Public `press_save(draft: Vec<u8>)` and `begin_save(draft: Vec<u8>)` keep their signatures and wrap the moved
  `Vec` (a move, no copy).

```diff fix-D-zeroize
diff --git a/crates/refugium-view/src/saveload/format.rs b/crates/refugium-view/src/saveload/format.rs
index a8411954..a748055c 100644
--- a/crates/refugium-view/src/saveload/format.rs
+++ b/crates/refugium-view/src/saveload/format.rs
@@ -141,9 +141,11 @@ pub struct Password(SecretBytes);
 impl Password {
     /// The password `text` after Unicode NFKD normalization.
     pub fn new(text: &str) -> Password {
-        let mut normalized: String = text.nfkd().collect();
-        let bytes = std::mem::take(&mut normalized).into_bytes();
-        Password(SecretBytes::new(bytes))
+        // Sized first, so the NFKD form never grows into a new block and frees a copy.
+        let len = text.nfkd().map(char::len_utf8).sum();
+        let mut normalized = String::with_capacity(len);
+        normalized.extend(text.nfkd());
+        Password(SecretBytes::new(normalized.into_bytes()))
     }
     /// The bytes the KDF takes.
     pub fn as_bytes(&self) -> &[u8] {
diff --git a/crates/refugium-view/src/saveload/model.rs b/crates/refugium-view/src/saveload/model.rs
index 8e32fca0..8e0a4226 100644
--- a/crates/refugium-view/src/saveload/model.rs
+++ b/crates/refugium-view/src/saveload/model.rs
@@ -25,6 +25,7 @@ use super::texts::{
 use crate::create::{CLOSE_QUESTION, CreateApi, CreateModel, ReplayDone, run_replay};
 use crate::restore::RestoreModel;
 use crate::restore::scan_record::{ConfigOs, config_dir};
+use zeroize::{Zeroize, Zeroizing};
 
 /// The save line under the header Save (SL-4).
 #[derive(Clone, Debug, PartialEq, Eq)]
@@ -230,12 +231,12 @@ pub fn weak_password(password: &str) -> bool {
 /// The Save dialog (SL-4 "The first Save").
 pub struct SaveDialog {
     path: String,
-    password: String,
-    again: String,
+    password: Zeroizing<String>,
+    again: Zeroizing<String>,
     message: Option<String>,
     busy: bool,
     resolved: PathBuf,
-    draft: Vec<u8>,
+    draft: Zeroizing<Vec<u8>>,
     /// The screen whose work the first save stores.
     shape: Shape,
 }
@@ -245,12 +246,12 @@ impl SaveDialog {
     pub fn new(svc: &SaveServices) -> SaveDialog {
         SaveDialog {
             path: start_text(svc),
-            password: String::new(),
-            again: String::new(),
+            password: Zeroizing::default(),
+            again: Zeroizing::default(),
             message: None,
             busy: false,
             resolved: PathBuf::new(),
-            draft: Vec::new(),
+            draft: Zeroizing::default(),
             shape: Shape::Create,
         }
     }
@@ -267,22 +268,22 @@ impl SaveDialog {
 
     /// "Password".
     pub fn password(&self) -> &str {
-        &self.password
+        self.password.as_str()
     }
 
     /// Set "Password".
     pub fn set_password(&mut self, text: &str) {
-        self.password = text.to_owned();
+        self.password = Zeroizing::new(text.to_owned());
     }
 
     /// "Password again".
     pub fn again(&self) -> &str {
-        &self.again
+        self.again.as_str()
     }
 
     /// Set "Password again".
     pub fn set_again(&mut self, text: &str) {
-        self.again = text.to_owned();
+        self.again = Zeroizing::new(text.to_owned());
     }
 
     /// Whether "Save" is enabled.
@@ -321,7 +322,7 @@ impl SaveDialog {
 
     /// Press "Save" with Create's draft: SL-4's checks 1 to 3 at once.
     pub fn press_save(&mut self, svc: &SaveServices, draft: Vec<u8>) -> Option<CreateJob> {
-        self.start(svc, First::Create(draft))
+        self.start(svc, First::Create(Zeroizing::new(draft)))
     }
 
     /// Press "Save" on Restore's screen: as [`SaveDialog::press_save`], the new
@@ -387,8 +388,8 @@ impl SaveDialog {
         }
         if self.password != self.again {
             self.message = Some(T5.to_owned());
-            self.password.clear();
-            self.again.clear();
+            self.password.zeroize();
+            self.again.zeroize();
             return None;
         }
         let path = typed_path(svc, &self.path);
@@ -430,8 +431,8 @@ impl SaveDialog {
                 let item = file.body().items.first().map(|i| i.id);
                 session.install(file, item, std::mem::take(&mut self.draft), self.shape);
                 self.message = None;
-                self.password.clear();
-                self.again.clear();
+                self.password.zeroize();
+                self.again.zeroize();
                 return true;
             }
             Err(CreateError::Exists) => T6.to_owned(),
@@ -461,15 +462,15 @@ pub struct CreateJob {
 /// What a first save stores as the new file's one item.
 enum First {
     /// A Create draft's bytes.
-    Create(Vec<u8>),
+    Create(Zeroizing<Vec<u8>>),
     /// A Restore draft's records, without the name.
     Restore(Vec<Record>),
     /// A Minted card's finished setup: its set id, the key that stands for it
     /// in the written state and its records, without the name.
-    Setup(String, Vec<u8>, Vec<Record>),
+    Setup(String, Zeroizing<Vec<u8>>, Vec<Record>),
     /// Save as: the open item as the next save would leave it: kind, every record (the name
     /// included), the shape it holds and the bytes its screen compares against.
-    Item(u8, Vec<Record>, Shape, Vec<u8>),
+    Item(u8, Vec<Record>, Shape, Zeroizing<Vec<u8>>),
 }
 
 impl CreateJob {
@@ -485,9 +486,13 @@ impl CreateJob {
         let now = self.svc.clock.now_secs();
         let clock = self.svc.clock.as_ref();
         let (kind, records) = match self.first {
-            First::Create(draft) => {
+            First::Create(mut draft) => {
                 let name = items::name_to_write(None, &draft, clock, now);
-                (ITEM_KIND_CREATE, draft_records(draft, name))
+                // The bytes move into the record, which zeroizes them.
+                (
+                    ITEM_KIND_CREATE,
+                    draft_records(std::mem::take(&mut *draft), name),
+                )
             }
             First::Restore(records) => {
                 let name = items::restore_name_to_write(None, clock, now);
@@ -513,7 +518,7 @@ impl CreateJob {
 /// The Open dialog (SL-5).
 pub struct OpenDialog {
     path: String,
-    password: String,
+    password: Zeroizing<String>,
     message: Option<String>,
     busy: bool,
     resolved: PathBuf,
@@ -526,7 +531,7 @@ impl OpenDialog {
     pub fn new(svc: &SaveServices) -> OpenDialog {
         OpenDialog {
             path: last::read(svc).unwrap_or_else(|| start_text(svc)),
-            password: String::new(),
+            password: Zeroizing::default(),
             message: None,
             busy: false,
             resolved: PathBuf::new(),
@@ -546,12 +551,12 @@ impl OpenDialog {
 
     /// "Password".
     pub fn password(&self) -> &str {
-        &self.password
+        self.password.as_str()
     }
 
     /// Set "Password".
     pub fn set_password(&mut self, text: &str) {
-        self.password = text.to_owned();
+        self.password = Zeroizing::new(text.to_owned());
     }
 
     /// Whether "Open" is enabled.
@@ -670,7 +675,12 @@ impl OpenDialog {
                         // A minted setup with no engraving recorded asks first (SL-11): no item
                         // opens and Create is untouched.
                         Some(Loaded::Ask(question)) => {
-                            session.install(file, None, create.to_draft(), Shape::Create);
+                            session.install(
+                                file,
+                                None,
+                                Zeroizing::new(create.to_draft()),
+                                Shape::Create,
+                            );
                             session.question = Some(*question);
                             self.message = None;
                             return true;
@@ -679,7 +689,12 @@ impl OpenDialog {
                     },
                     // Two or more: the list, Create untouched.
                     _ => {
-                        session.install(file, None, create.to_draft(), Shape::Create);
+                        session.install(
+                            file,
+                            None,
+                            Zeroizing::new(create.to_draft()),
+                            Shape::Create,
+                        );
                         session.list = Some(rows);
                         // D8: a file that holds several items is read only in this window.
                         session.several = true;
@@ -694,7 +709,7 @@ impl OpenDialog {
             Err(OpenError::LockFailed(e)) => with_error(T19, &path, &e),
             Err(OpenError::Read(e)) => with_error(T18, &path, &e),
             Err(OpenError::Unreadable) => {
-                self.password.clear();
+                self.password.zeroize();
                 T13.to_owned()
             }
         };
@@ -820,7 +835,7 @@ pub struct SaveSession {
     file_name: String,
     running: bool,
     /// The draft the last successful save (or the open) wrote.
-    last_written: Option<Vec<u8>>,
+    last_written: Option<Zeroizing<Vec<u8>>>,
     /// The filled SL-7 text of the last save, when it failed.
     last_error: Option<String>,
     /// T20 filled, until a save succeeds or Create has no input.
@@ -835,7 +850,7 @@ pub struct SaveSession {
     /// The save line shows a failed Close's text.
     close_failed: bool,
     /// The draft of the last save that failed: autosave tries again only at the next change (SL-7).
-    tried: Option<Vec<u8>>,
+    tried: Option<Zeroizing<Vec<u8>>>,
     /// Create's Mint count at the last [`SaveSession::note_create`].
     seen: u64,
     /// T24 is offered: a Mint happened with no file open and was not answered.
@@ -880,7 +895,13 @@ impl SaveSession {
     /// opened (`None`: the list shows), `shape` what it holds and `draft` the
     /// bytes the screen that owns it compares against. A file still open closes
     /// first (one open file; Save as relies on it).
-    fn install(&mut self, file: OpenFile, item: Option<[u8; 16]>, draft: Vec<u8>, shape: Shape) {
+    fn install(
+        &mut self,
+        file: OpenFile,
+        item: Option<[u8; 16]>,
+        draft: Zeroizing<Vec<u8>>,
+        shape: Shape,
+    ) {
         if let Some(mut old) = self.file.take() {
             old.close();
         }
@@ -999,13 +1020,13 @@ impl SaveSession {
 
     /// Whether `draft` is not yet written.
     pub fn is_due(&self, draft: &[u8]) -> bool {
-        self.is_open() && self.last_written.as_deref() != Some(draft)
+        self.is_open() && self.last_written.as_deref().map(Vec::as_slice) != Some(draft)
     }
 
     /// Whether the autosave should save `draft`: it is due and is not the draft
     /// whose save last failed (SL-7: autosave tries again at the next change).
     pub fn autosave_due(&self, draft: &[u8]) -> bool {
-        self.is_due(draft) && self.tried.as_deref() != Some(draft)
+        self.is_due(draft) && self.tried.as_deref().map(Vec::as_slice) != Some(draft)
     }
 
     /// Start a save; `None` with no open file or while a save runs. With a
@@ -1017,7 +1038,7 @@ impl SaveSession {
         if self.running || self.several {
             return None;
         }
-        self.start(Action::Save(item), draft, Vec::new())
+        self.start(Action::Save(item), Zeroizing::new(draft), Vec::new())
     }
 
     /// The save due on either screen, with the bytes it will leave as the
@@ -1028,11 +1049,11 @@ impl SaveSession {
         &self,
         create: &CreateModel,
         restore: &RestoreModel,
-    ) -> Option<(Action, Vec<u8>, Vec<Record>)> {
+    ) -> Option<(Action, Zeroizing<Vec<u8>>, Vec<Record>)> {
         if !self.is_open() {
             return None;
         }
-        let differs = |bytes: &[u8]| self.last_written.as_deref() != Some(bytes);
+        let differs = |bytes: &[u8]| self.last_written.as_deref().map(Vec::as_slice) != Some(bytes);
         // A Minted card: Create's work is a finished setup now (SL-11).
         let setup = setup_work(create);
         match (self.item, self.shape) {
@@ -1040,13 +1061,13 @@ impl SaveSession {
                 if let Some((set_id, bytes, records)) = setup {
                     return Some((Action::FinishCreate(id, set_id), bytes, records));
                 }
-                let draft = create.to_draft();
+                let draft = Zeroizing::new(create.to_draft());
                 differs(&draft).then_some((Action::Save(id), draft, Vec::new()))
             }
             (Some(id), Shape::SetupCreate) => {
                 if let Some((set_id, bytes, records)) = setup {
                     // The same card with another step record: only that record is written.
-                    let held = self.last_written.as_deref();
+                    let held = self.last_written.as_deref().map(Vec::as_slice);
                     if held.is_some_and(|h| stamp_card(h) == stamp_card(&bytes)) {
                         let record: Vec<Record> = records
                             .into_iter()
@@ -1063,7 +1084,7 @@ impl SaveSession {
                 // The card was cleared: the work after it is a new Create draft.
                 create
                     .has_input()
-                    .then(|| (Action::Add, create.to_draft(), Vec::new()))
+                    .then(|| (Action::Add, Zeroizing::new(create.to_draft()), Vec::new()))
             }
             (Some(id), Shape::Restore) => {
                 let records = restore.to_draft();
@@ -1110,11 +1131,7 @@ impl SaveSession {
     /// D5 a): the item as the next save would leave it (kind and every record byte for byte,
     /// computed in memory, nothing written), the shape it holds and the bytes its screen
     /// compares against. `None` with no file or item.
-    fn save_as_item(
-        &self,
-        create: &CreateModel,
-        restore: &RestoreModel,
-    ) -> Option<(u8, Vec<Record>, Shape, Vec<u8>)> {
+    fn save_as_item(&self, create: &CreateModel, restore: &RestoreModel) -> Option<SaveAsItem> {
         let file = self.file.as_ref()?;
         let id = self.item?;
         if let Some((action, draft, records)) = self.writable(create, restore) {
@@ -1153,7 +1170,7 @@ impl SaveSession {
         &self,
         create: &CreateModel,
         restore: &RestoreModel,
-    ) -> Option<(Action, Vec<u8>, Vec<Record>)> {
+    ) -> Option<(Action, Zeroizing<Vec<u8>>, Vec<Record>)> {
         self.pending(create, restore)
             .filter(|(action, _, _)| self.blocked(action).is_none())
     }
@@ -1161,8 +1178,9 @@ impl SaveSession {
     /// Whether the autosave should save: either screen's work is due and is not
     /// what the last failed save tried (SL-7).
     pub fn autosave_due_with(&self, create: &CreateModel, restore: &RestoreModel) -> bool {
-        self.writable(create, restore)
-            .is_some_and(|(_, bytes, _)| self.tried.as_deref() != Some(&bytes[..]))
+        self.writable(create, restore).is_some_and(|(_, bytes, _)| {
+            self.tried.as_deref().map(Vec::as_slice) != Some(&bytes[..])
+        })
     }
 
     /// Whether a save is due on either screen (a failed one included).
@@ -1210,7 +1228,7 @@ impl SaveSession {
         }
         let records = restore.to_draft();
         let bytes = records_bytes(&records, false);
-        if self.running || self.tried.as_deref() == Some(&bytes[..]) {
+        if self.running || self.tried.as_deref().map(Vec::as_slice) == Some(&bytes[..]) {
             return None;
         }
         self.start(Action::Finish(id, set_id.to_owned()), bytes, records)
@@ -1231,7 +1249,7 @@ impl SaveSession {
         }
         let (action, bytes, records) = self.writable(create, restore)?;
         let setup = matches!(action, Action::FinishCreate(..) | Action::AddSetup(_));
-        if !setup || self.tried.as_deref() == Some(&bytes[..]) {
+        if !setup || self.tried.as_deref().map(Vec::as_slice) == Some(&bytes[..]) {
             return None;
         }
         self.start(action, bytes, records)
@@ -1278,7 +1296,12 @@ impl SaveSession {
     }
 
     /// Hand the open file to a job doing `action`.
-    fn start(&mut self, action: Action, draft: Vec<u8>, records: Vec<Record>) -> Option<SaveJob> {
+    fn start(
+        &mut self,
+        action: Action,
+        draft: Zeroizing<Vec<u8>>,
+        records: Vec<Record>,
+    ) -> Option<SaveJob> {
         let file = self.file.take()?;
         self.running = true;
         self.close_failed = false;
@@ -1777,7 +1800,7 @@ impl SaveSession {
             return None;
         }
         let id = row.id;
-        self.start(Action::Delete(id), Vec::new(), Vec::new())
+        self.start(Action::Delete(id), Zeroizing::default(), Vec::new())
     }
 
     /// The list's Go back: as [`SaveSession::close`].
@@ -1909,7 +1932,7 @@ impl SaveSession {
         }
         self.item = None;
         self.shape = Shape::Create;
-        self.last_written = Some(CreateModel::new().to_draft());
+        self.last_written = Some(Zeroizing::new(CreateModel::new().to_draft()));
         self.last_error = None;
         self.close_failed = false;
         self.tried = None;
@@ -1936,7 +1959,7 @@ pub enum Closing {
 /// new work (SL-11: a second finished setup), and a Mint again that gives the
 /// same card is not, though its kit notes name a later tip (SL-E31: the setup
 /// keeps the notes of the Mint that wrote it).
-fn setup_work(create: &CreateModel) -> Option<(String, Vec<u8>, Vec<Record>)> {
+fn setup_work(create: &CreateModel) -> Option<(String, Zeroizing<Vec<u8>>, Vec<Record>)> {
     let (set_id, records) = items::setup_records(create)?;
     // The kit notes carry the tip of the Mint that printed them: not part of the key (SL-E31).
     let card: Vec<Record> = records
@@ -1952,21 +1975,21 @@ fn setup_work(create: &CreateModel) -> Option<(String, Vec<u8>, Vec<Record>)> {
         })
         .cloned()
         .collect();
-    let mut key = records_bytes(&card, false);
-    key.extend_from_slice(&create.cards_minted().to_le_bytes());
+    // The card's key: its records, then the Mint count.
+    let card = records_bytes(&card, false);
+    let minted = create.cards_minted().to_le_bytes();
+    let key_len = card.len() + minted.len();
     // The stamp: the card's key, its length first, then the step record (C9-20 item 6). A tick
     // changes the stamp, so it is work due; it does not change the card.
-    let record = records
+    let record: &[u8] = records
         .iter()
         .find(|r| r.kind == KIND_STEP_RECORD)
-        .map(|r| r.data.clone())
-        .unwrap_or_default();
-    let mut stamp = u32::try_from(key.len())
-        .unwrap_or(u32::MAX)
-        .to_le_bytes()
-        .to_vec();
-    stamp.extend_from_slice(&key);
-    stamp.extend_from_slice(&record);
+        .map_or(&[], |r| &r.data);
+    let mut stamp = Zeroizing::new(Vec::with_capacity(4 + key_len + record.len()));
+    stamp.extend_from_slice(&u32::try_from(key_len).unwrap_or(u32::MAX).to_le_bytes());
+    stamp.extend_from_slice(&card);
+    stamp.extend_from_slice(&minted);
+    stamp.extend_from_slice(record);
     Some((set_id, stamp, records))
 }
 
@@ -1980,7 +2003,7 @@ fn stamp_card(stamp: &[u8]) -> &[u8] {
 }
 
 /// `item`'s Create draft in `file`'s body.
-fn item_draft(file: &OpenFile, item: [u8; 16]) -> Option<Vec<u8>> {
+fn item_draft(file: &OpenFile, item: [u8; 16]) -> Option<Zeroizing<Vec<u8>>> {
     file.body()
         .items
         .iter()
@@ -1988,7 +2011,7 @@ fn item_draft(file: &OpenFile, item: [u8; 16]) -> Option<Vec<u8>> {
         .records
         .iter()
         .find(|r| r.kind == KIND_CREATE_DRAFT)
-        .map(|r| r.data.clone())
+        .map(|r| Zeroizing::new(r.data.clone()))
 }
 
 /// A Create draft item's records: the draft (tier 2), then its name (tier 1).
@@ -2007,10 +2030,14 @@ fn draft_records(draft: Vec<u8>, name: Vec<u8>) -> Vec<Record> {
     ]
 }
 
+/// What Save as writes as the new file's one item: kind, every record, the shape it holds and
+/// the bytes its screen compares against ([`SaveSession::save_as_item`]).
+type SaveAsItem = (u8, Vec<Record>, Shape, Zeroizing<Vec<u8>>);
+
 /// What opening an item gives.
 enum Loaded {
     /// The item is loaded: the shape it opens as and the bytes its screen compares against.
-    Item(Shape, Vec<u8>),
+    Item(Shape, Zeroizing<Vec<u8>>),
     /// A minted setup with no engraving recorded: T30 asks first; nothing is loaded.
     Ask(Box<Reopen>),
 }
@@ -2062,9 +2089,11 @@ fn load_item(
 
 /// `records` as bytes, to compare what Restore holds with what the file does;
 /// the step record only when `with_step`.
-fn records_bytes(records: &[Record], with_step: bool) -> Vec<u8> {
-    let mut out = Vec::new();
-    for r in records.iter().filter(|r| with_step || r.kind != KIND_STEP) {
+fn records_bytes(records: &[Record], with_step: bool) -> Zeroizing<Vec<u8>> {
+    let kept = || records.iter().filter(|r| with_step || r.kind != KIND_STEP);
+    // Sized first, so it never grows into a new block and frees a copy.
+    let mut out = Zeroizing::new(Vec::with_capacity(kept().map(|r| 6 + r.data.len()).sum()));
+    for r in kept() {
         out.extend_from_slice(&r.kind.to_le_bytes());
         out.extend_from_slice(
             &u32::try_from(r.data.len())
@@ -2078,8 +2107,9 @@ fn records_bytes(records: &[Record], with_step: bool) -> Vec<u8> {
 
 /// The card and digest records of `bytes` (as [`records_bytes`] wrote them), in order: what makes
 /// a finished setup this Refugium and no other (D7).
-fn card_part(bytes: &[u8]) -> Vec<u8> {
-    let mut out = Vec::new();
+fn card_part(bytes: &[u8]) -> Zeroizing<Vec<u8>> {
+    // At most `bytes`: it never grows into a new block.
+    let mut out = Zeroizing::new(Vec::with_capacity(bytes.len()));
     let mut rest = bytes;
     while let (Some(kind), Some(len)) = (rest.get(..2), rest.get(2..6)) {
         let kind = u16::from_le_bytes([kind[0], kind[1]]);
@@ -2197,7 +2227,7 @@ fn plan(action: &Action, file: &OpenFile, draft: &[u8], records: Vec<Record>) ->
 pub struct SaveJob {
     file: OpenFile,
     action: Action,
-    draft: Vec<u8>,
+    draft: Zeroizing<Vec<u8>>,
     /// Restore's records for a Restore action; empty otherwise.
     records: Vec<Record>,
 }
@@ -2232,7 +2262,7 @@ impl SaveJob {
 /// A later save's result.
 pub struct SaveDone {
     file: OpenFile,
-    draft: Vec<u8>,
+    draft: Zeroizing<Vec<u8>>,
     action: Action,
     /// The item written, added or removed.
     result: Result<[u8; 16], SaveError>,
```

## 5. New rows (block `fix-R-rows`)

The rows are new; no existing test changes. Two are unit tests in `saveload/model.rs`'s `tests` module, because they
read the field's own block after it is emptied: `String::as_mut_vec().spare_capacity_mut()`, read only, on bytes
that were written. Seven are in a new integration test binary, `crates/refugium-view/tests/save_residue.rs`. Its
`#[global_allocator]` hands out zeroed blocks. While a window is armed, it looks in every block it frees for the
8-byte marker `Qz7Lw2Vx`, and each block freed with the marker in it is a copy that was not wiped. Each test runs in
its own process under nextest, so the counter is the test's own.

| Row | Shows | RED on base (as run) |
|---|---|---|
| `slpw_save_dialog_frees_no_password` | A1, A2 (Save) | `left: 4` |
| `slpw_open_dialog_frees_no_password` | A1, A2 (Open) | `left: 2` |
| `slpw_password_new_frees_no_copy` | A4 | `left: 2` |
| `slpw_first_save_and_open_free_no_password` | A1-A4 across a real first save and open (KdfParams::TEST, argon2 with its zeroize feature) | `left: 4` at the first save |
| `saveload::model::tests::slpw_save_mismatch_wipes_in_place` | A3 at T5 | panics `Password's block` |
| `saveload::model::tests::slpw_open_t13_wipes_in_place` | A3 at T13 | panics `Password's block` |
| `sldraft_create_session_drop_frees_no_draft` | B1, B4, B5 (`last_written` after a first save and after an open) | `left: (1, 1)` |
| `sldraft_restore_records_bytes_frees_no_copy` | B2, B4, B5 (a Restore first save with two plates, then the session drop) | `left: (1, 1)` |
| `sldraft_later_saves_free_no_draft` | B4 tried, B5 SaveJob/SaveDone/finish_save (a later save that works, then one that fails, then the session drop) | `left: (0, 2)` |

The windows are drawn to exclude the models' own churn (Q2) and `SaveJob::run`
(`items::name_to_write` parses the draft there). The draft is built before the window, and the models outlive it.
The rows go red if a plain copy is kept by the dialogs, `Password::new`, the first save, an open, a later or failed
save or the session. `setup_work`'s stamp, `card_part`, `save_as_item` and `First::Setup`/`First::Item` have no row:
they are covered by their types only (a regrowth there, planted, passes every row).

```diff fix-R-rows
diff --git a/crates/refugium-view/src/saveload/model.rs b/crates/refugium-view/src/saveload/model.rs
index e7372c36..8e32fca0 100644
--- a/crates/refugium-view/src/saveload/model.rs
+++ b/crates/refugium-view/src/saveload/model.rs
@@ -2367,4 +2367,54 @@ mod tests {
         assert_eq!(folder_of(Path::new("a/work.dat")), Path::new("a"));
         assert_eq!(folder_of(Path::new("/a/b/work.dat")), Path::new("/a/b"));
     }
+
+    /// Services that touch no file: no app-data folder, no home.
+    fn bare_services() -> SaveServices {
+        use super::super::file::{OsRandom, StdOps, SystemClock};
+        use super::super::format::KdfParams;
+        use std::sync::Arc;
+        SaveServices {
+            clock: Arc::new(SystemClock),
+            ops: Arc::new(StdOps),
+            kdf: KdfParams::TEST,
+            random: Arc::new(OsRandom),
+            env: Default::default(),
+        }
+    }
+
+    /// Whether every byte of `text`'s block (its whole capacity) is zero once it is empty.
+    fn block_is_zero(text: &mut String) -> bool {
+        assert!(text.is_empty(), "the field was emptied");
+        assert!(text.capacity() > 0, "the field kept its block");
+        // SAFETY: nothing is written; every byte of the block was written when the field held
+        // the typed text, so reading it back is reading initialized bytes.
+        let block = unsafe { text.as_mut_vec() }.spare_capacity_mut();
+        block.iter().all(|b| unsafe { b.assume_init() } == 0)
+    }
+
+    // T5 empties both fields: their blocks are wiped, not only emptied.
+    #[test]
+    fn slpw_save_mismatch_wipes_in_place() {
+        let svc = bare_services();
+        let mut d = SaveDialog::new(&svc);
+        d.set_path("work.dat");
+        d.set_password("one-password-typed");
+        d.set_again("another-password-typed");
+        assert!(d.press_save(&svc, Vec::new()).is_none());
+        assert_eq!(d.message(), Some(T5));
+        assert!(block_is_zero(&mut d.password), "Password's block");
+        assert!(block_is_zero(&mut d.again), "Password again's block");
+    }
+
+    // T13 empties the password: its block is wiped, not only emptied.
+    #[test]
+    fn slpw_open_t13_wipes_in_place() {
+        let svc = bare_services();
+        let mut d = OpenDialog::new(&svc);
+        d.set_password("a-password-typed");
+        let (mut create, mut session) = (CreateModel::new(), SaveSession::new());
+        assert!(!d.finish(Err(OpenError::Unreadable), &mut create, &mut session));
+        assert_eq!(d.message(), Some(T13));
+        assert!(block_is_zero(&mut d.password), "Password's block");
+    }
 }
diff --git a/crates/refugium-view/tests/save_residue.rs b/crates/refugium-view/tests/save_residue.rs
new file mode 100644
index 00000000..98b5ccb9
--- /dev/null
+++ b/crates/refugium-view/tests/save_residue.rs
@@ -0,0 +1,312 @@
+//! Save/load secret residue (FIX_sec-rw-sl-dialog-pw): a typed password and a saved draft leave
+//! no copy in freed heap. This test binary's allocator hands out zeroed blocks and, while armed,
+//! looks in every block it frees for a marker; a block freed with the marker in it is a copy
+//! that was not zeroized. Every `#[test]` here is one TRACE row, named as the FIX names it.
+//!
+//! It does NOT cover: copies still live when a window ends (the models hold their work on
+//! purpose), memory this allocator never sees (stack, registers, Slint's C++ side and the OS),
+//! the copies the zxcvbn strength check frees, and the copies the Create and Restore models free
+//! while they build or parse a draft (FIX_sec-rw-sl-dialog-pw section 8).
+
+#![allow(clippy::unwrap_used, clippy::expect_used)]
+
+use std::alloc::{GlobalAlloc, Layout, System};
+use std::fs;
+use std::path::{Path, PathBuf};
+use std::sync::Arc;
+use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
+
+use refugium_view::create::CreateModel;
+use refugium_view::restore::RestoreModel;
+use refugium_view::restore::scan_record::ConfigEnv;
+use refugium_view::saveload::file::{Clock, OsRandom, SaveServices, StdOps};
+use refugium_view::saveload::format::{KdfParams, Password};
+use refugium_view::saveload::model::{OpenDialog, SaveDialog, SaveSession};
+
+/// The marker: eight bytes no test text holds by chance.
+const MARK: &[u8] = b"Qz7Lw2Vx";
+/// A typed password that starts with the marker and is longer than a first String block.
+const PW: &str = "Qz7Lw2Vx-pass-Kt9Rm4Hs";
+
+static ARMED: AtomicBool = AtomicBool::new(false);
+static HITS: AtomicUsize = AtomicUsize::new(0);
+
+struct Scan;
+
+// SAFETY: every call goes to `System`; `alloc` zeroes the block so `dealloc` reads only bytes
+// that were written, and it reads them before the block is given back.
+unsafe impl GlobalAlloc for Scan {
+    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
+        unsafe { System.alloc_zeroed(layout) }
+    }
+    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
+        if ARMED.load(Ordering::SeqCst) && layout.size() >= MARK.len() {
+            let block = unsafe { std::slice::from_raw_parts(ptr, layout.size()) };
+            if block.windows(MARK.len()).any(|w| w == MARK) {
+                HITS.fetch_add(1, Ordering::SeqCst);
+            }
+        }
+        unsafe { System.dealloc(ptr, layout) }
+    }
+}
+
+#[global_allocator]
+static A: Scan = Scan;
+
+/// Blocks freed with the marker in them while `f` runs.
+fn freed_with_mark(f: impl FnOnce()) -> usize {
+    HITS.store(0, Ordering::SeqCst);
+    ARMED.store(true, Ordering::SeqCst);
+    f();
+    ARMED.store(false, Ordering::SeqCst);
+    HITS.load(Ordering::SeqCst)
+}
+
+struct TestClock(AtomicU64);
+
+impl Clock for TestClock {
+    fn now_secs(&self) -> u64 {
+        self.0.load(Ordering::SeqCst)
+    }
+}
+
+/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
+fn scratch(name: &str) -> PathBuf {
+    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
+        .join("save-residue")
+        .join(name);
+    let _ = fs::remove_dir_all(&d);
+    fs::create_dir_all(d.join("home")).unwrap();
+    d
+}
+
+fn services(dir: &Path) -> SaveServices {
+    let cfg = dir.join("cfg").to_string_lossy().into_owned();
+    SaveServices {
+        clock: Arc::new(TestClock(AtomicU64::new(1_000))),
+        ops: Arc::new(StdOps),
+        kdf: KdfParams::TEST,
+        random: Arc::new(OsRandom),
+        env: ConfigEnv {
+            xdg_config_home: Some(cfg.clone()),
+            home: Some(dir.join("home").to_string_lossy().into_owned()),
+            appdata: Some(cfg),
+        },
+    }
+}
+
+/// The first save of `draft` (a Create draft) to `path`, password "pw": the open session.
+fn saved_create(svc: &SaveServices, path: &Path, draft: Vec<u8>) -> SaveSession {
+    let mut session = SaveSession::new();
+    let mut d = SaveDialog::new(svc);
+    d.set_path(&path.to_string_lossy());
+    d.set_password("pw");
+    d.set_again("pw");
+    let job = d.press_save(svc, draft).expect("the checks pass");
+    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
+    session
+}
+
+/// A Create model whose first participant's name holds the marker.
+fn marked_create() -> CreateModel {
+    let mut m = CreateModel::new();
+    assert!(m.choose_preset("owner-heir"));
+    let a = m.participants()[0];
+    m.set_name(a, "Qz7Lw2Vx-Ann");
+    m
+}
+
+#[test]
+fn slpw_save_dialog_frees_no_password() {
+    let dir = scratch("slpw-save-dialog");
+    let svc = services(&dir);
+    let n = freed_with_mark(|| {
+        let mut d = SaveDialog::new(&svc);
+        d.set_password(PW);
+        d.set_password(PW);
+        d.set_again(PW);
+        d.set_again(PW);
+        drop(d);
+    });
+    assert_eq!(n, 0, "blocks freed holding the Save dialog's password");
+}
+
+#[test]
+fn slpw_open_dialog_frees_no_password() {
+    let dir = scratch("slpw-open-dialog");
+    let svc = services(&dir);
+    let n = freed_with_mark(|| {
+        let mut d = OpenDialog::new(&svc);
+        d.set_password(PW);
+        d.set_password(PW);
+        drop(d);
+    });
+    assert_eq!(n, 0, "blocks freed holding the Open dialog's password");
+}
+
+#[test]
+fn slpw_password_new_frees_no_copy() {
+    let n = freed_with_mark(|| drop(Password::new(PW)));
+    assert_eq!(
+        n, 0,
+        "blocks freed holding the password while it was normalized"
+    );
+}
+
+#[test]
+fn slpw_first_save_and_open_free_no_password() {
+    let dir = scratch("slpw-save-open");
+    let svc = services(&dir);
+    let path = dir.join("home").join("work.dat");
+    let draft = CreateModel::new().to_draft();
+    let mut session = SaveSession::new();
+    let n = freed_with_mark(|| {
+        let mut d = SaveDialog::new(&svc);
+        d.set_path(&path.to_string_lossy());
+        d.set_password(PW);
+        d.set_again(PW);
+        let job = d.press_save(&svc, draft).expect("the checks pass");
+        assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
+        drop(d);
+    });
+    assert_eq!(n, 0, "blocks freed holding the password: first save");
+    session.close();
+    let mut create = CreateModel::new();
+    let mut session = SaveSession::new();
+    let n = freed_with_mark(|| {
+        let mut d = OpenDialog::new(&svc);
+        d.set_path(&path.to_string_lossy());
+        d.set_password(PW);
+        let job = d.press_open(&svc).expect("the checks pass");
+        assert!(
+            d.finish(job.run(), &mut create, &mut session),
+            "{:?}",
+            d.message()
+        );
+        drop(d);
+    });
+    assert_eq!(n, 0, "blocks freed holding the password: open");
+}
+
+#[test]
+fn sldraft_create_session_drop_frees_no_draft() {
+    let dir = scratch("sldraft-create");
+    let svc = services(&dir);
+    let path = dir.join("home").join("c.dat");
+    let m = marked_create();
+    let session = saved_create(&svc, &path, m.to_draft());
+    let after_save = freed_with_mark(|| drop(session));
+    let mut create = CreateModel::new();
+    let mut session = SaveSession::new();
+    let mut d = OpenDialog::new(&svc);
+    d.set_path(&path.to_string_lossy());
+    d.set_password("pw");
+    let job = d.press_open(&svc).expect("the checks pass");
+    assert!(
+        d.finish(job.run(), &mut create, &mut session),
+        "{:?}",
+        d.message()
+    );
+    let after_open = freed_with_mark(|| drop(session));
+    assert_eq!(
+        (after_save, after_open),
+        (0, 0),
+        "blocks freed holding the draft when the session drops: after the first save, after the open"
+    );
+}
+
+#[test]
+fn sldraft_restore_records_bytes_frees_no_copy() {
+    let dir = scratch("sldraft-restore");
+    let svc = services(&dir);
+    let path = dir.join("home").join("r.dat");
+    let mut r = RestoreModel::new();
+    let i = r.add_plate();
+    let _ = r.edit_plate(i, "Qz7Lw2Vx-first-plate");
+    let j = r.add_plate();
+    let _ = r.edit_plate(j, "second-plate-text-that-makes-the-bytes-grow");
+    assert!(r.has_input());
+    let mut session = SaveSession::new();
+    let at_save = freed_with_mark(|| {
+        let mut d = SaveDialog::new(&svc);
+        d.set_path(&path.to_string_lossy());
+        d.set_password("pw");
+        d.set_again("pw");
+        let job = d.press_save_restore(&svc, &r).expect("the checks pass");
+        assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
+        drop(d);
+    });
+    let at_drop = freed_with_mark(|| drop(session));
+    assert_eq!(
+        (at_save, at_drop),
+        (0, 0),
+        "blocks freed holding a plate's text: the first save, the session drop"
+    );
+}
+
+use refugium_view::saveload::file::{FileOps, LockError, LockGuard, WriteFile};
+
+/// `StdOps`, except that creating a file fails while `FAIL_WRITES` is set (a later save fails).
+static FAIL_WRITES: AtomicBool = AtomicBool::new(false);
+
+struct Flaky;
+
+impl FileOps for Flaky {
+    fn len(&self, path: &Path) -> std::io::Result<u64> {
+        StdOps.len(path)
+    }
+    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
+        StdOps.read(path)
+    }
+    fn create(&self, path: &Path) -> std::io::Result<Box<dyn WriteFile>> {
+        if FAIL_WRITES.load(Ordering::SeqCst) {
+            return Err(std::io::Error::other("planted write failure"));
+        }
+        StdOps.create(path)
+    }
+    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
+        StdOps.rename(from, to)
+    }
+    fn sync_dir(&self, dir: &Path) -> std::io::Result<()> {
+        StdOps.sync_dir(dir)
+    }
+    fn remove(&self, path: &Path) -> std::io::Result<()> {
+        StdOps.remove(path)
+    }
+    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
+        StdOps.lock(path)
+    }
+}
+
+#[test]
+fn sldraft_later_saves_free_no_draft() {
+    let dir = scratch("sldraft-later");
+    let mut svc = services(&dir);
+    svc.ops = Arc::new(Flaky);
+    let path = dir.join("home").join("l.dat");
+    let mut session = saved_create(&svc, &path, CreateModel::new().to_draft());
+    // A later save that works, then one that fails: last_written and tried hold marked drafts.
+    let saved = marked_create().to_draft();
+    let mut m = marked_create();
+    let b = m.participants()[1];
+    m.set_name(b, "Qz7Lw2Vx-Ben");
+    let failed = m.to_draft();
+    // The job's run is outside the windows: items::name_to_write parses the draft there (section 8).
+    let mut job = None;
+    let mut at_saves = freed_with_mark(|| job = session.begin_save(saved));
+    let done = job.take().expect("an item is open").run();
+    at_saves += freed_with_mark(|| session.finish_save(done));
+    assert!(!session.save_failed());
+    FAIL_WRITES.store(true, Ordering::SeqCst);
+    at_saves += freed_with_mark(|| job = session.begin_save(failed));
+    let done = job.take().expect("an item is open").run();
+    FAIL_WRITES.store(false, Ordering::SeqCst);
+    at_saves += freed_with_mark(|| session.finish_save(done));
+    assert!(session.save_failed());
+    let at_drop = freed_with_mark(|| drop(session));
+    assert_eq!(
+        (at_saves, at_drop),
+        (0, 0),
+        "blocks freed holding the draft: the later saves, the session drop"
+    );
+}
```

## 6. RED rows

RED-1 (base plus the row block, no production block; run by the gate's `red` mode, and by hand in the author's proof
tree at the base plus the rows):

    cargo nextest run --locked --build-jobs 2 -j 2 -p refugium-view --lib --test save_residue --no-fail-fast -E 'test(/slpw_|sldraft_/)'

Expected and seen: `9 tests run: 0 passed, 9 failed`, with the failures named in section 5 (each row's own
assertion text: "blocks freed holding the Save dialog's password", "... the Open dialog's password", "... the password
while it was normalized", "... the password: first save", "Password's block" twice, "blocks freed holding the draft
when the session drops: after the first save, after the open", "blocks freed holding a plate's text: the first save,
the session drop", "blocks freed holding the draft: the later saves, the session drop").

GREEN (base plus both blocks): the same command gives `9 tests run: 9 passed`.

## 7. Tests that change

None. No signature that a test calls changes. With both blocks applied, refugium-view's whole suite runs green, the
gate's `proof` mode runs it, and the author ran the gate once (`all`, 2026-11-22: `fails: 0`; refugium-view `1105 tests run: 1105 passed, 1 skipped`).

## 8. Residue this FIX leaves (measured, not closed)

The probes ran in the author's proof tree with the section 5 allocator and the FIX applied. They are not committed
rows, because they cannot go green under this FIX.
- M1 (Q1): `SaveDialog::weak_warning(Signet)` on a 22-character password frees 144 blocks holding it (zxcvbn).
- M2 (Q2): with a Create draft open whose first name holds the marker, one `CreateModel::to_draft()` frees 4 blocks
  holding it and one `SaveSession::is_due_with` frees 3. One open of that item through `OpenDialog::finish` frees 37.
  The first save's job frees 1 (`items::name_to_write` parses the draft).
- Also left: `items.rs` `loaded_draft` and `Continuation` (plain clones of decrypted records, and `String`s of the
  card text, digest and kit notes, while T30 shows); the Slint `SharedString`s (P-13, accepted); the live text in
  `CreateModel`/`RestoreModel` (A5b).

## 9. Gate

    FIX=design/FIX_sec-rw-sl-dialog-pw.md scripts/sec-rw-sl-dialog-pw-fix-gate.sh all

`red` applies the row block only and expects 9 of 9 rows to fail for their reasons. `proof` applies both blocks and
expects 9 of 9 rows to pass. It then plants five mutants, each caught by its row: PNFKD, an unsized NFKD collect; PCLEAR,
`clear()` at T5; PDEREF, assigning through the deref; PGROW, an unsized `records_bytes`; PTRIED, a plain
`Vec<u8>` for the failed save's `tried` draft. Last, it runs
`cargo fmt --check`, workspace clippy `-D warnings` and refugium-view's whole nextest suite. The script's header
lists what it does not cover: the windows, xvfb and regtest jobs, other crates' suites, the deny, codec and
unwrap-deny jobs, and the prose.

## 10. Status and FOLLOWUPS

Proposed status text (the coordinator edits `status/secret-criticals.md`; nothing is edited here):
- `saveload-plaintext-not-zeroized`: narrowed when the build merges: "save session copies and dialog passwords wiped by FIX_sec-rw-sl-dialog-pw; freed copies (model churn, items.rs loaded_draft and Continuation) close with sec-rw-mrgui-zero-free; live copies are k-arena-absent".
- `k-saveload-plaintext`: closed at the build merge; zxcvbn copies are secfix-rw-sldlg-zxcvbn-copies.
- `rw163-s1-m1-model-draft-plaintext`: closed by B1-B3 at the build's merge (its three named functions return
  `Zeroizing`). The churn it pointed to is secfix-rw-sldlg-model-draft-churn.

FOLLOWUPS lines (refugium-wallet `design/FOLLOWUPS.md`; listed here, appended by direct push after the build
merges, not in the PR):

    - [secfix-rw-sldlg-zxcvbn-copies] status=open grade=I kind=secret owner=sec-rw-mrgui-zero-free filed=2026-11-22 src=design/FIX_sec-rw-sl-dialog-pw.md#0 refs=saveload-secret-hardening :: SL-13's zxcvbn check (model.rs weak_password) frees 144 heap blocks still holding the typed save password per call, run on every edit of Password via mr-gui's probe; closed by FIX sec-rw-mrgui-zero-free (architect-sec-dialogpw-guiresidual Q1).
    - [secfix-rw-sldlg-model-draft-churn] status=open grade=M kind=secret owner=sec-rw-mrgui-zero-free filed=2026-11-22 src=design/FIX_sec-rw-sl-dialog-pw.md#0 refs=saveload-secret-hardening :: CreateModel::to_draft (4 blocks per call), SaveSession due checks (3) and an open (37, serde_json and items.rs) free unwiped copies of decrypted draft text; the save layer's kept copies are wiped by FIX_sec-rw-sl-dialog-pw (freed copies close with sec-rw-mrgui-zero-free; live copies are A5b).

The `saveload-secret-hardening` entry (FOLLOWUPS.md:3471, old format) stays open. It also holds the secret widget,
the K1 arena, backup exclusion and last-save-path. The old-format line at FOLLOWUPS.md:5226 (the probe copy) is left
as it is; it is converted when it is next touched.

## 11. Not in this FIX

- No toolkit-manual lockstep: no `mr` or `md-cli` flag or printed text changes.
- No mr-gui change, no Slint change, no `.github/` change.
- The K1 locked arena, the secret widget, backup exclusion and last-save-path (A5b).
- The zxcvbn copies and the models' freed churn (sec-rw-mrgui-zero-free).
