# FIX_xr_send_stale_review: a Refresh that no longer lists every coin the PSBT spends withholds Send's Review (s8 OQ-1)

- Track: small fix, funds path (Send) (RULES-main "Process"). Brian's ruling of 2026-11-11 (yes) closed the one open question (OQ-1). It adds no flag, type or command, touches only refugium-wallet, adds one holder-visible line, COINS_GONE_TEXT (section 2; architect xr-send-stale-review-s1), and changes no `mr` or `md-cli` flag or printed text (no toolkit manual change). Funds path: every sentence a holder could rely on has a row (section 8).
- Base: refugium-wallet `ec0c90880921b209497a8287f3780c60782216b8` (rw PR 108's head, main merged in; it is the head of `fix/xr-send-change-refuge`). Line numbers below are from that commit.
- Source: coordinator `briefs/xr-followups-rw-entries.md` (entry `xr-2026-11-11-s8-oq1-stale-review`), `agent-reports/xr-grade-rw.md` section 3b question 5, and the slice-8 report `agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (OQ-1, with its demonstration test `/scratch/cache/xr-s8/red/OQ1-demo-test.diff`, which passes on the base).
- Gate: `scripts/xr-send-stale-review-fix-gate.sh`. It extracts this document's `diff fix-*` blocks and runs every row below (section 9).
- Architect xr-send-stale-review-s1 ruled the case of FEWER confirmed outputs but some left (Q1 (b)) and kept "hidden, not dropped" (Q2); both cases are built here under one rule (section 2).

## 1. The items

| # | item key | FOLLOWUPS | what changes |
|---|---|---|---|
| 1 | send | `xr-2026-11-11-s8-oq1-stale-review` (closed by this FIX) | After Build, while the From member is not chosen, or a Balance read that ended after the Build does not list, with 1 or more confirmations, every output the PSBT spends, Send shows no Review, no "Save unsigned PSBT…" and no "Saved to" lines, shows COINS_GONE_TEXT in Build's result area, and `psbt()` holds no bytes. Today (`send/mod.rs:428-451`, `:740-753`) the Review is shown whenever its Build's Watching stands, whatever the latest read lists |

Blocks are tagged ```` ```diff fix-<kind>-<key> ````: kind D is production code, T a test that changes, R a new row. The build applies them in document order with `git apply --recount` (the gate does this).

| block | kind | file |
|---|---|---|
| `fix-D-send` | D | crates/refugium-view/src/send/{mod,build,texts}.rs, crates/refugium-view/src/balance/{mod,read}.rs |
| `fix-R-rows` | R | crates/refugium-view/tests/send.rs (fourteen rows and four read helpers, after `stop_1_balance_refresh_hides_then_restores`) and tests/send_support/mod.rs (the text COINS_GONE) |
| `fix-T-doc` | T | crates/refugium-view/tests/send.rs (that row's doc comment names the exception) |

Commits: RED = blocks `fix-R-rows` and `fix-T-doc` (section 7's RED tree); GREEN = block `fix-D-send`, the spec delta S1 (section 3) and the section 10 FOLLOWUPS edits.

## 2. What the holder sees

The state is: a Build has shown its Review under the latest run's Watching; then a Balance Refresh ends. "Listed" means From lists the member: at least one output of 1 or more confirmations in Balance's latest read (`SendModel::listed`, `send/mod.rs:253`). "Spends" means the outputs Build gave walletcreatefundedpsbt (every one Core spends with add_inputs false); only a Balance read that ended after the Build is compared with them. The holder's choice of From, Pay to, Amount and Fee rate are kept in every case (no field changes).

| # | Refresh ends | what the holder sees | built here | row |
|---|---|---|---|---|
| 1 | fails or is not a read of amounts (scanning, row R10, row R14) | Send disabled with Balance's text; no Review, no Save; after a good Refresh that lists the member, the same Review and Save are shown again. UNCHANGED | no | `stop_1_balance_refresh_hides_then_restores` (existing; its doc comment changes, block `fix-T-doc`) |
| 2 | good, the From member's outputs unchanged | Review, Save and PSBT as before the Refresh. UNCHANGED (a guard row: it passes on the base) | no | `stop_1_refresh_same_outputs_keeps_review` |
| 3 | good, a read after the Build no longer lists, with 1 or more confirmations, some output the PSBT spends, the member still listed (spent elsewhere, or 0 confirmations after a reorg) | From still chosen; no Review, no Save, COINS_GONE_TEXT in Build's result area; Build enabled; psbt() holds nothing; Save writes nothing | yes | stop_1_refresh_fewer_outputs_drops_review |
| 4 | good, the From member has NO confirmed output left, no member has one | From shows "No member has confirmed funds yet." (existing text, `FROM_NONE_TEXT`) and lists nothing; nothing is chosen; no Review, no Save, COINS_GONE_TEXT in Build's result area; Build disabled (no reason line); `psbt()` holds nothing; Save writes nothing | yes | `stop_1_refresh_from_member_gone_drops_review` |
| 5 | good, the From member has no confirmed output left, other members do | From lists those members, none chosen, and shows no "none" text; no Review, no Save; Build disabled; Save writes nothing and creates no file; COINS_GONE_TEXT in Build's result area | yes | `stop_1_refresh_other_member_left_drops_review` |
| 6 | good, after the rows 3, 4 or 5 state, a read lists every output the PSBT spends again | the SAME Review and Save, no COINS_GONE_TEXT, From chosen, Build enabled, no new Build | yes | stop_1_refresh_from_member_returns_shows_review, stop_1_refresh_fewer_outputs_returns_shows_review |
| 7 | as 4, after the PSBT was saved | the "Saved to <path>" and same-coins lines go with the Review, and come back with it in row 6's state | yes | `stop_1_refresh_from_member_gone_hides_saved_lines` |
| 8 | good, the From member has a new confirmed output and every one the PSBT spends | Review, Save, PSBT unchanged (rule (b), not (c)) | yes (guard) | stop_1_refresh_new_output_keeps_review |
| 9 | no read since the Build, which spent an output Balance's earlier read showed at 0 confirmations | the Review and Save as built | yes (guard) | stop_1_build_after_older_read_shows_review |
| 10 | good, a swap: one output the PSBT spends is gone and a new confirmed one is added (the member's count of confirmed outputs is the same) | as row 3: no Review, no Save, `psbt()` holds nothing (membership decides, not the count) | yes | `stop_1_swap_same_count_hidden` |
| 11 | as 3, after the PSBT was saved | the "Saved to <path>" and same-coins lines go with the Review; COINS_GONE_TEXT in the result area | yes | `stop_1_saved_lines_hidden_fewer` |
| 12 | as 3, then a failed read, then a good read that again lacks an output, then a good read that lists every output again | `psbt()` holds nothing and no Review through the failed read and the second short read; after the last read the SAME Review is shown | yes | `stop_1_gone_then_failed_read_then_good` |
| 13 | as 3, then Build pressed again and it ends well | the NEW Review and Save are shown | yes | `stop_1_second_build_after_gone_shows_new_review` |
| 14 | as 3, then Build pressed again and it ends at row R14 (the node's newest block is more than 2 hours old) | no Review, no PSBT; the result area shows COINS_GONE_TEXT first, then the failed Build's lines (its reason: the R14 text), so the holder sees why the Build failed | yes | `stop_1_rebuild_fail_after_gone_shows_reason` |

Why "hidden, not dropped" (case 6): STOP 1(b) as ratified (FOLLOWUPS `gui-d23-7-provisional-stops`) is "the Review and Save are hidden while Send is disabled and shown again after a good Refresh; nothing is dropped", and the ruling adds the one exception to the "shown again". An output that Core stops listing can return (a spending transaction that left the mempool, or a reorg), and the PSBT is then still valid. The rule is evaluated on each view: Balance counts its stored reads, a Build records the count it started at and the outputs it spends, and a read records its confirmed outputs (section 4).

The file a holder already saved stays on disk (this FIX never touches it). A Build result that is not a PSBT (`Shows::Text`, `Shows::Change`: a refusal, "Addresses disagree") is unchanged by this FIX in every case: it names no output.

One new line, shown first in Build's result area (SendView.result) whenever the Review is withheld, followed by the lines of any failed Build kept beside the earlier Built (row 14; ruled by the coordinator): COINS_GONE_TEXT, "Balance's latest read no longer shows every coin this PSBT spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, may not be accepted; build a new one." (architect xr-send-stale-review-s1 ruled the line; this wording is Brian's of 2026-11-12, whole-diff s1 I-1: the earlier wording told a holder who had signed and sent the PSBT to build a new one). mr-gui already renders that area; no GUI change.

## 3. Spec delta (design/SPEC_ui_refugium_wallet.md)

The spec is silent on a Refresh after Build: STOP 1(b) lives only in FOLLOWUPS (`gui-d23-7-provisional-stops`, ratified by Brian 2026-10-21) and in the row's doc comment. The spec sentence below records it with the ruled exception.

**S1 (L6122-6123, §12.3 Build).**

Old:
> and the PSBT (a PSBT not yet saved is dropped) and enables Build again; Save is never
> shown without the Review of the PSBT it writes. A Core reply to any of these calls is

New:
> and the PSBT (a PSBT not yet saved is dropped) and enables Build again; Save is never
> shown without the Review of the PSBT it writes.
> A Balance Refresh drops nothing: while Send is disabled the Review and Save are not shown,
> and after a good Refresh they are shown again, unless a Balance read that ended after the
> Build does not list, with 1 or more confirmations, every output the PSBT spends; then, until
> a good Refresh lists them all again, the Review, Save and "Saved to" lines are not shown and
> Build's result reads "Balance's latest read no longer shows every coin this PSBT spends as
> confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, may not be accepted; build a new one."
> A Core reply to any of these calls is

## 4. Code delta

Balance's read records each confirmed output's (txid, vout) for the members (read.rs Counted.confirmed_outpoints, a BTreeSet; an entry without a readable txid or vout records none, so it can only withhold) and BalanceModel counts its stored reads (reads()). Build records the outputs it gave walletcreatefundedpsbt (Built.spent, from the mine list) and BuildCall/BuildDone carry Balance's count at "Build PSBT" into Shows::Built.read. SendModel::coins_gone is true when From is not chosen, or when balance.reads() differs from read and the latest counted read lacks one of Built.spent. view shows COINS_GONE_TEXT in result and no Review/Save/Saved lines when it is true; psbt returns None. Read::Counted boxes its Counted (clippy large_enum_variant). Nothing in result is cleared.

```diff fix-D-send
diff --git a/crates/refugium-view/src/balance/mod.rs b/crates/refugium-view/src/balance/mod.rs
index dc7440c..7c96b72 100644
--- a/crates/refugium-view/src/balance/mod.rs
+++ b/crates/refugium-view/src/balance/mod.rs
@@ -135,7 +135,7 @@ pub struct ReceiveView {
 #[derive(Clone, Debug, PartialEq, Eq)]
 enum Read {
     /// The sums shown, and the read they came from (Send's From, MD24-10).
-    Counted(Sums, read::Counted),
+    Counted(Sums, Box<read::Counted>),
     Scanning(u32),
     Failed(String),
 }
@@ -162,6 +162,9 @@ struct RecvAt {
 #[derive(Debug, Default)]
 pub struct BalanceModel {
     read: Option<ReadAt>,
+    /// How many reads ended with a result this session (a Build records
+    /// the count it started at).
+    reads: u64,
     recv: Option<RecvAt>,
 }
 
@@ -326,14 +329,20 @@ impl BalanceModel {
                     return;
                 }
             },
-            (read::Outcome::Counted(c), None) => Read::Counted(sums_of(&c, at), c),
+            (read::Outcome::Counted(c), None) => Read::Counted(sums_of(&c, at), Box::new(c)),
             (read::Outcome::Scanning(p), None) => Read::Scanning(p),
             (read::Outcome::Unreadable(m), None) => Read::Failed(read::unreadable_text(m)),
             (read::Outcome::Ended, None) => return,
         };
+        self.reads += 1;
         self.read = Some(ReadAt { stamp, read });
     }
 
+    /// How many reads ended with a result this session.
+    pub(crate) fn reads(&self) -> u64 {
+        self.reads
+    }
+
     /// Open Balance, or press its Refresh, and run the read on this thread.
     pub fn read(
         &mut self,
@@ -361,7 +370,7 @@ impl BalanceModel {
             return None;
         }
         match self.read_now(restore.watch_stamp(node)) {
-            Some(Read::Counted(_, c)) => Some(c),
+            Some(Read::Counted(_, c)) => Some(c.as_ref()),
             _ => None,
         }
     }
diff --git a/crates/refugium-view/src/balance/read.rs b/crates/refugium-view/src/balance/read.rs
index ae73407..24cc047 100644
--- a/crates/refugium-view/src/balance/read.rs
+++ b/crates/refugium-view/src/balance/read.rs
@@ -7,7 +7,7 @@
 //! own (ruling S1): it runs only when the holder opens Balance or presses
 //! Refresh.
 
-use std::collections::HashMap;
+use std::collections::{BTreeSet, HashMap};
 
 use mr_codec::api::WatchDescriptor;
 use refugium_node::core::{Core, Method};
@@ -77,6 +77,9 @@ pub(crate) struct Counted {
     /// Each member's count of outputs with 1 confirmation or more (§12.3
     /// From), in the same order.
     pub(crate) confirmed_outputs: Vec<usize>,
+    /// The members' outputs with 1 confirmation or more, as (txid, vout)
+    /// (Send: a Review is withheld when one it spends is not here).
+    pub(crate) confirmed_outpoints: BTreeSet<(String, u64)>,
     /// `mine.trusted` plus `mine.untrusted_pending` less the members' total.
     pub(crate) difference: i128,
 }
@@ -135,6 +138,8 @@ fn object(raw: &RawValue) -> Option<HashMap<String, Box<RawValue>>> {
 
 /// One `listunspent` entry, as the split needs it.
 struct Output {
+    /// Its txid and vout; `None` when either is missing or not readable.
+    outpoint: Option<(String, u64)>,
     sats: u64,
     confirmations: u64,
     parents: Vec<String>,
@@ -153,7 +158,15 @@ fn outputs(raw: &RawValue) -> Option<Vec<Output>> {
                 Some(p) => serde_json::from_str::<Vec<String>>(p.get()).ok()?,
                 None => Vec::new(),
             };
+            let outpoint = e
+                .get("txid")
+                .and_then(|t| serde_json::from_str::<String>(t.get()).ok())
+                .zip(
+                    e.get("vout")
+                        .and_then(|v| serde_json::from_str::<u64>(v.get()).ok()),
+                );
             Some(Output {
+                outpoint,
                 sats,
                 confirmations,
                 parents,
@@ -174,9 +187,12 @@ fn core_total(raw: &RawValue) -> Option<u64> {
 /// The split (§12.2): an output counts when its `parent_descs` include the
 /// `descriptor` (with its checksum) of one of the export's
 /// `WatchDescriptor`s, for that descriptor's member.
-fn count(descs: &[WatchDescriptor], outs: &[Output]) -> (Vec<MemberRow>, Vec<usize>) {
+type Split = (Vec<MemberRow>, Vec<usize>, BTreeSet<(String, u64)>);
+
+fn count(descs: &[WatchDescriptor], outs: &[Output]) -> Split {
     let (labels, of) = members(descs);
     let mut confirmed_outputs = vec![0; labels.len()];
+    let mut confirmed_outpoints = BTreeSet::new();
     let mut rows: Vec<MemberRow> = labels
         .into_iter()
         .map(|label| MemberRow {
@@ -197,11 +213,14 @@ fn count(descs: &[WatchDescriptor], outs: &[Output]) -> (Vec<MemberRow>, Vec<usi
             if let Some(n) = confirmed_outputs.get_mut(i) {
                 *n += 1;
             }
+            if let Some(p) = &o.outpoint {
+                confirmed_outpoints.insert(p.clone());
+            }
         } else {
             row.unconfirmed = row.unconfirmed.saturating_add(o.sats);
         }
     }
-    (rows, confirmed_outputs)
+    (rows, confirmed_outputs, confirmed_outpoints)
 }
 
 fn tip_blocks(raw: &RawValue) -> Option<u64> {
@@ -243,7 +262,7 @@ fn calls(call: &ReadCall, job: &mut JobRun<'_>) -> Result<Outcome, Stop> {
     let outs = outputs(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(Method::ListUnspent)))?;
     let raw = send(n, Method::GetBalances, vec![])?;
     let core = core_total(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(Method::GetBalances)))?;
-    let (members, confirmed_outputs) = count(&call.descriptors, &outs);
+    let (members, confirmed_outputs, confirmed_outpoints) = count(&call.descriptors, &outs);
     let total: u128 = members
         .iter()
         .map(|m| u128::from(m.confirmed) + u128::from(m.unconfirmed))
@@ -253,6 +272,7 @@ fn calls(call: &ReadCall, job: &mut JobRun<'_>) -> Result<Outcome, Stop> {
         blocks,
         members,
         confirmed_outputs,
+        confirmed_outpoints,
         difference,
     }))
 }
diff --git a/crates/refugium-view/src/send/build.rs b/crates/refugium-view/src/send/build.rs
index a4a2eb1..2c043e1 100644
--- a/crates/refugium-view/src/send/build.rs
+++ b/crates/refugium-view/src/send/build.rs
@@ -49,6 +49,8 @@ pub struct BuildCall {
     /// Fee rate in thousandths of a sat/vB.
     pub(crate) fee: u64,
     pub(crate) stamp: WatchStamp,
+    /// Balance's read count when "Build PSBT" was pressed.
+    pub(crate) read: u64,
 }
 
 impl BuildCall {
@@ -84,6 +86,9 @@ pub(crate) struct Built {
     pub(crate) fee: u64,
     pub(crate) inputs: usize,
     pub(crate) inputs_sum: u64,
+    /// The outputs it spends, as (txid, vout): every one Build gave
+    /// `walletcreatefundedpsbt` (with `add_inputs` false Core spends each).
+    pub(crate) spent: Vec<(String, u64)>,
 }
 
 /// How a Build ended.
@@ -119,6 +124,8 @@ pub struct BuildDone {
     /// `getaddressinfo`'s `ismine`, when the Build got that far.
     pub(crate) ismine: Option<bool>,
     pub(crate) stamp: WatchStamp,
+    /// [`BuildCall`]'s `read`.
+    pub(crate) read: u64,
 }
 
 enum Stop {
@@ -384,6 +391,7 @@ fn calls(
         fee,
         inputs,
         inputs_sum,
+        spent: mine.iter().map(|o| (o.txid.clone(), o.vout)).collect(),
     }))
 }
 
@@ -407,6 +415,7 @@ pub fn run_build(
     };
     BuildDone {
         stamp: call.stamp,
+        read: call.read,
         ticket: call.ticket,
         end,
         outcome,
diff --git a/crates/refugium-view/src/send/mod.rs b/crates/refugium-view/src/send/mod.rs
index 22887a1..6502853 100644
--- a/crates/refugium-view/src/send/mod.rs
+++ b/crates/refugium-view/src/send/mod.rs
@@ -11,6 +11,13 @@
 //! Build's result is shown only while
 //! the latest run's Watching it was built under stands (rows E1, E8, E18,
 //! E25 and a new run drop it), and a later Build's own result replaces it.
+//! STOP 1 (b) (a good Balance Refresh shows a hidden Review again) has one
+//! exception (Brian 2026-11-11, architect xr-send-stale-review-s1): while a
+//! Balance read that ended after the Build does not list, with 1 or more
+//! confirmations, every output the PSBT spends, the Review, "Save unsigned
+//! PSBT…" and the PSBT are not shown or held out and the coins-gone line is
+//! shown; nothing is dropped, so a later good Refresh that lists them all
+//! again shows them again.
 
 mod amounts;
 mod build;
@@ -144,6 +151,8 @@ enum Shows {
         /// shown beside the kept Review until the next Build starts (D23-7
         /// STOP 1 (c), ratified, Brian 2026-10-21 ratification batch).
         failed: Vec<String>,
+        /// Balance's read count when its Build started.
+        read: u64,
     },
     Text(Vec<String>),
     Change {
@@ -305,6 +314,32 @@ impl SendModel {
         parse_fee(self.fee.text()).filter(|v| (FEE_MIN..=FEE_MAX).contains(v))
     }
 
+    /// The PSBT's coins are gone: the From member is not chosen (not
+    /// listed), or a Balance read that ended after its Build (`read` is the
+    /// count it started at) does not list, with 1 or more confirmations,
+    /// every output it spends.
+    fn coins_gone(
+        &self,
+        built: &build::Built,
+        read: u64,
+        balance: &BalanceModel,
+        restore: &RestoreModel,
+        node: &Node,
+    ) -> bool {
+        if self.chosen(&self.listed(balance, restore, node)).is_none() {
+            return true;
+        }
+        if balance.reads() == read {
+            return false;
+        }
+        balance.latest_counted(restore, node).is_some_and(|c| {
+            built
+                .spent
+                .iter()
+                .any(|p| !c.confirmed_outpoints.contains(p))
+        })
+    }
+
     fn shown_result(&self, restore: &RestoreModel, node: &Node) -> Option<&Latest> {
         let stamp = restore.watch_stamp(node);
         self.result.as_ref().filter(|r| Some(r.stamp) == stamp)
@@ -427,10 +462,20 @@ impl SendModel {
         }
         if let Some(r) = self.shown_result(restore, node) {
             match &r.shows {
+                Shows::Built {
+                    built,
+                    read,
+                    failed,
+                    ..
+                } if self.coins_gone(built, *read, balance, restore, node) => {
+                    v.result = vec![COINS_GONE_TEXT.to_owned()];
+                    v.result.extend(failed.iter().cloned());
+                }
                 Shows::Built {
                     built,
                     saved,
                     failed,
+                    ..
                 } => {
                     v.result = failed.clone();
                     v.review = Some(review_of(built, &r.any_time));
@@ -615,6 +660,7 @@ impl SendModel {
             amount,
             fee,
             stamp,
+            read: balance.reads(),
         })
     }
 
@@ -634,6 +680,7 @@ impl SendModel {
             outcome,
             ismine,
             stamp,
+            read,
         } = done;
         let reply = end.reply.clone();
         node.finish_job(ticket, end);
@@ -660,6 +707,7 @@ impl SendModel {
                 built,
                 saved: None,
                 failed: Vec::new(),
+                read,
             },
             (build::Outcome::PayToInvalid, None) => {
                 self.pay_to_invalid = true;
@@ -747,7 +795,11 @@ impl SendModel {
             return None;
         }
         match &self.shown_result(restore, node)?.shows {
-            Shows::Built { built, .. } => Some(&built.psbt),
+            Shows::Built { built, read, .. }
+                if !self.coins_gone(built, *read, balance, restore, node) =>
+            {
+                Some(&built.psbt)
+            }
             _ => None,
         }
     }
diff --git a/crates/refugium-view/src/send/texts.rs b/crates/refugium-view/src/send/texts.rs
index 501fa28..e7ea60b 100644
--- a/crates/refugium-view/src/send/texts.rs
+++ b/crates/refugium-view/src/send/texts.rs
@@ -49,6 +49,11 @@ pub const FEE_WARNING_TEXT: &str = "The fee is more than a tenth of the amount."
 pub const SAME_COINS_TEXT: &str =
     "Building another PSBT may spend the same coins; only one of them can confirm.";
 
+/// In place of a Review whose coins Balance's latest read no longer shows
+/// as confirmed (architect xr-send-stale-review-s1).
+pub const COINS_GONE_TEXT: &str = "Balance's latest read no longer shows every coin this PSBT \
+spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, may not be accepted; build a new one.";
+
 /// Amount's refusal text, `sum` in satoshis (From's confirmed sum, or the
 /// sum Build's `listunspent` found).
 pub fn amount_refused(sum: u64) -> String {
```

## 5. New rows

Block `fix-R-rows` adds four read helpers and fourteen rows to `crates/refugium-view/tests/send.rs`, after `stop_1_balance_refresh_hides_then_restores`, and the text COINS_GONE to `crates/refugium-view/tests/send_support/mod.rs`. The rows are the `stop_1_*` family (D23-7 STOP 1(b)); none needs Core, so none is a regtest row.

```diff fix-R-rows
diff --git a/crates/refugium-view/tests/send.rs b/crates/refugium-view/tests/send.rs
index 01586f6..df5af37 100644
--- a/crates/refugium-view/tests/send.rs
+++ b/crates/refugium-view/tests/send.rs
@@ -1859,6 +1859,363 @@ fn stop_1_balance_refresh_hides_then_restores() {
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
+/// Watching shows the Review and Save again, unless a Balance read that ended
+/// after the Build no longer lists, with 1 or more confirmations, every output
+/// the PSBT spends (`stop_1_refresh_from_member_gone_drops_review`,
+/// `stop_1_refresh_fewer_outputs_drops_review`). Here no member has one: From
+/// says so, and neither the Review, Save nor the PSBT is held out.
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
+    assert_eq!(v.result, owned(&[COINS_GONE]), "the coins-gone line");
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
+    assert_eq!(v.result, owned(&[COINS_GONE]), "the coins-gone line");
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
+    assert!(v.result.is_empty(), "no line beside the Review");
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
+/// A Balance read in which member (0, 0) keeps only its receive output
+/// (`case` "spent": the change output is gone) or holds the change output
+/// with 0 confirmations (`case` "unconfirmed", as after a reorg); member
+/// (0, 1) is unchanged.
+fn script_read_fewer(sc: &ScriptedCore, case: &str) {
+    let mut outs = vec![
+        out(1, 0, "0.00150000", 3, &[&d(0)]),
+        out(4, 2, "0.00300000", 2, &[&d(2)]),
+    ];
+    if case == "unconfirmed" {
+        outs.push(out(2, 1, "0.00050000", 0, &[&d(1)]));
+    }
+    script_read(
+        sc,
+        TIP_HEIGHT,
+        &unspent(&outs),
+        &balances("0.00450000", "0.00000000"),
+    );
+}
+
+/// (b) amended (architect xr-send-stale-review-s1, Q1 (b)): a good Refresh
+/// that leaves the From member listed and chosen but no longer lists, with 1
+/// or more confirmations, every output the PSBT spends: no Review, no Save,
+/// no PSBT held out, and the coins-gone line; Build stays enabled.
+#[test]
+fn stop_1_refresh_fewer_outputs_drops_review() {
+    for case in ["spent", "unconfirmed"] {
+        let (mut s, mut b, m, mut node, sc) = built();
+        script_read_fewer(&sc, case);
+        read(&mut b, &m, &mut node, &sc).unwrap();
+        sc.clear();
+        let v = view(&s, &b, &m, &node);
+        assert!(v.gate.enabled, "{case}: Send enabled");
+        assert_eq!(v.chosen, Some(0), "{case}: From still chosen");
+        assert!(v.review.is_none(), "{case}: no Review");
+        assert!(v.save_label.is_none(), "{case}: no Save");
+        assert_eq!(
+            v.result,
+            owned(&[COINS_GONE]),
+            "{case}: the coins-gone line"
+        );
+        assert!(v.build.enabled, "{case}: Build enabled");
+        assert!(s.psbt(&b, &m, &node).is_none(), "{case}: no PSBT held out");
+        let path = tmp(&format!("stop1b-fewer-{case}")).join("unsigned.psbt");
+        assert_eq!(
+            s.save(&b, &m, &node, &path, false),
+            SaveResult::NothingToSave,
+            "{case}"
+        );
+        assert!(!path.exists(), "{case}: nothing written");
+    }
+}
+
+/// Hidden, not dropped (Q2): a later good Refresh that lists every output
+/// the PSBT spends again shows the same Review, with no line beside it.
+#[test]
+fn stop_1_refresh_fewer_outputs_returns_shows_review() {
+    let (s, mut b, m, mut node, sc) = built();
+    let before = view(&s, &b, &m, &node);
+    script_read_fewer(&sc, "spent");
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert!(view(&s, &b, &m, &node).review.is_none(), "fewer: no Review");
+    script_read_send(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "returned");
+    let v = view(&s, &b, &m, &node);
+    assert_eq!(v.review, before.review, "the same Review");
+    assert!(v.result.is_empty(), "no line beside the Review");
+}
+
+/// Q1 (b), not (c): a good Refresh that lists a new confirmed output of the
+/// From member, and every output the PSBT spends, keeps the Review and Save.
+#[test]
+fn stop_1_refresh_new_output_keeps_review() {
+    let (s, mut b, m, mut node, sc) = built();
+    let before = view(&s, &b, &m, &node).review;
+    let mut outs = outputs_all();
+    outs.push(out(5, 0, "0.00020000", 1, &[&d(0)]));
+    script_read(
+        &sc,
+        TIP_HEIGHT,
+        &unspent(&outs),
+        &balances("0.00520000", "0.00010000"),
+    );
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "new output");
+    let v = view(&s, &b, &m, &node);
+    assert_eq!(v.review, before, "the same Review");
+    assert!(v.result.is_empty(), "no line beside the Review");
+}
+
+/// Only a Balance read that ended after the Build decides: a Build that
+/// spends an output Balance's earlier read showed with 0 confirmations (it
+/// confirmed before Build's `listunspent`) shows its Review.
+#[test]
+fn stop_1_build_after_older_read_shows_review() {
+    let (m, mut node, sc) = watching_fast();
+    let mut b = BalanceModel::new();
+    script_read(
+        &sc,
+        TIP_HEIGHT,
+        &unspent(&[
+            out(1, 0, "0.00150000", 3, &[&d(0)]),
+            out(2, 1, "0.00050000", 0, &[&d(1)]),
+            out(4, 2, "0.00300000", 2, &[&d(2)]),
+        ]),
+        &balances("0.00450000", "0.00050000"),
+    );
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    let mut s = SendModel::new();
+    fill(&mut s, &b, &m, &node, PAY);
+    script_build(&sc);
+    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "built after the older read");
+    assert!(
+        view(&s, &b, &m, &node).result.is_empty(),
+        "no line beside the Review"
+    );
+}
+
+fn read_fewer_spent(sc: &ScriptedCore) {
+    script_read(
+        sc,
+        TIP_HEIGHT,
+        &unspent(&[
+            out(1, 0, "0.00150000", 3, &[&d(0)]),
+            out(4, 2, "0.00300000", 2, &[&d(2)]),
+        ]),
+        &balances("0.00450000", "0.00000000"),
+    );
+}
+
+#[test]
+fn stop_1_swap_same_count_hidden() {
+    let (s, mut b, m, mut node, sc) = built();
+    script_read(
+        &sc,
+        TIP_HEIGHT,
+        &unspent(&[
+            out(1, 0, "0.00150000", 3, &[&d(0)]),
+            out(5, 0, "0.00050000", 1, &[&d(0)]),
+            out(4, 2, "0.00300000", 2, &[&d(2)]),
+        ]),
+        &balances("0.00500000", "0.00000000"),
+    );
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    let v = view(&s, &b, &m, &node);
+    assert!(v.review.is_none(), "swap: no Review");
+    assert!(v.save_label.is_none(), "swap: no Save");
+    assert!(s.psbt(&b, &m, &node).is_none(), "swap: no PSBT");
+}
+
+#[test]
+fn stop_1_saved_lines_hidden_fewer() {
+    let (mut s, mut b, m, mut node, sc) = built();
+    let path = tmp("rv-saved-fewer").join("unsigned.psbt");
+    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
+    read_fewer_spent(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    let v = view(&s, &b, &m, &node);
+    assert!(v.saved.is_empty(), "no Saved lines");
+    assert_eq!(v.result, owned(&[COINS_GONE]));
+}
+
+#[test]
+fn stop_1_gone_then_failed_read_then_good() {
+    let (s, mut b, m, mut node, sc) = built();
+    read_fewer_spent(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
+    sc.reply(Method::GetWalletInfo, walletinfo(0));
+    sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert!(s.psbt(&b, &m, &node).is_none(), "failed read: no PSBT");
+    assert!(
+        view(&s, &b, &m, &node).review.is_none(),
+        "failed read: no Review"
+    );
+    read_fewer_spent(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert!(s.psbt(&b, &m, &node).is_none(), "fewer again: no PSBT");
+    script_read_send(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "back");
+}
+
+#[test]
+fn stop_1_second_build_after_gone_shows_new_review() {
+    let (mut s, mut b, m, mut node, sc) = built();
+    read_fewer_spent(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    script_build(&sc);
+    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
+    sc.clear();
+    assert_review_held(&s, &b, &m, &node, "rebuilt");
+}
+
+#[test]
+fn stop_1_rebuild_fail_after_gone_shows_reason() {
+    let (mut s, mut b, m, mut node, sc) = built();
+    read_fewer_spent(&sc);
+    read(&mut b, &m, &mut node, &sc).unwrap();
+    sc.clear();
+    sc.reply(
+        Method::GetBlockchainInfo,
+        chain_info("signet", TIP_HEIGHT, TIP_HEIGHT, NOW - 3 * 3600, TIP_TIME),
+    );
+    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
+    sc.clear();
+    let v = view(&s, &b, &m, &node);
+    assert!(v.review.is_none(), "rebuild failed: no Review");
+    assert!(s.psbt(&b, &m, &node).is_none());
+    eprintln!("RESULT AREA: {:?}", v.result);
+    assert!(
+        v.result.iter().any(|l| l.contains("more than 2 hours old")),
+        "the failed rebuild's reason is shown: {:?}",
+        v.result
+    );
+}
+
 /// (c) ratified (Brian 2026-10-21 ratification batch): "Build PSBT" pressed again (no field change) and ended by
 /// row R10 or R14, or by a result it cannot use (row R10's text): the earlier
 /// Review and Save stay, that row's text beside them, until the next Build
diff --git a/crates/refugium-view/tests/send_support/mod.rs b/crates/refugium-view/tests/send_support/mod.rs
index 89225e4..bc518cc 100644
--- a/crates/refugium-view/tests/send_support/mod.rs
+++ b/crates/refugium-view/tests/send_support/mod.rs
@@ -41,6 +41,9 @@ pub const CHANGE_MARK: &str = "Change, back to this setup";
 pub const FEE_WARNING: &str = "The fee is more than a tenth of the amount.";
 pub const SAME_COINS: &str =
     "Building another PSBT may spend the same coins; only one of them can confirm.";
+/// The coins-gone line (architect xr-send-stale-review-s1).
+pub const COINS_GONE: &str = "Balance's latest read no longer shows every coin this PSBT spends as \
+confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, may not be accepted; build a new one.";
 
 pub fn amount_refused(sum: &str) -> String {
     format!(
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
@@ -1816,7 +1816,10 @@ fn stop_1_new_watching_drops_psbt() {
 
 /// (b) ratified (Brian 2026-10-21 ratification batch): a Balance Refresh that ends at item 6 or 7 under the
 /// same Watching hides the Review and Save while Send is disabled; a good
-/// Refresh shows them again.
+/// Refresh shows them again, unless a Balance read that ended after the Build
+/// no longer lists, with 1 or more confirmations, every output the PSBT spends
+/// (`stop_1_refresh_from_member_gone_drops_review`,
+/// `stop_1_refresh_fewer_outputs_drops_review`).
 #[test]
 fn stop_1_balance_refresh_hides_then_restores() {
     for case in ["(6) scanning", "(7) row R10", "(7) row R14"] {
```

## 7. RED rows

Each command runs from the tree root, in the `nix develop .#` devShell, with the tree's own `target/`. The gate runs each as printed. "RED tree" is the base plus blocks `fix-R-rows` and `fix-T-doc`, with no D block. "Proof tree" is the base plus every block. A plant is a `sed -i` edit (one line; PREAD deletes three lines and PSWAP replaces four) that the gate makes on the proof tree and then reverts. Every plant and the RED run use the family filter `test(/^stop_1_/)`.

- **PVIEW** on `crates/refugium-view/src/send/mod.rs`: `view` shows the Review whatever `coins_gone` says. Breaks the nine rows that need a withheld Review.

  ```sh
  sed -i 's/} if self\.coins_gone(built, \*read, balance, restore, node) => {$/} if false => {/' crates/refugium-view/src/send/mod.rs
  ```

- **PPSBT** on `crates/refugium-view/src/send/mod.rs`: `psbt` holds the bytes whatever `coins_gone` says. Breaks `stop_1_refresh_fewer_outputs_drops_review`, `stop_1_refresh_from_member_gone_drops_review`, `stop_1_refresh_other_member_left_drops_review`, `stop_1_swap_same_count_hidden`, `stop_1_gone_then_failed_read_then_good` and `stop_1_rebuild_fail_after_gone_shows_reason`.

  ```sh
  sed -i 's/^                if !self\.coins_gone(built, \*read, balance, restore, node) =>$/                if true =>/' crates/refugium-view/src/send/mod.rs
  ```

- **PREAD** on `crates/refugium-view/src/send/mod.rs`: `coins_gone` compares a read that did not end after the Build (the count check is removed). Breaks `stop_1_build_after_older_read_shows_review` and `stop_1_second_build_after_gone_shows_new_review`.

  ```sh
  sed -i '/^        if balance\.reads() == read {$/,+2d' crates/refugium-view/src/send/mod.rs
  ```

- **PANY** on `crates/refugium-view/src/send/mod.rs`: `coins_gone` is true whenever a read ended after the Build. Breaks seven rows, among them `stop_1_gone_then_failed_read_then_good`, the guards `stop_1_refresh_same_outputs_keeps_review`, `stop_1_refresh_new_output_keeps_review` and the existing `stop_1_balance_refresh_hides_then_restores`.

  ```sh
  sed -i 's/\.any(|p| !c\.confirmed_outpoints\.contains(p))/.any(|_| true)/' crates/refugium-view/src/send/mod.rs
  ```

- **PUNCONF** on `crates/refugium-view/src/balance/read.rs`: Balance's read records an output at 0 confirmations as confirmed. Breaks `stop_1_refresh_fewer_outputs_drops_review` (its "unconfirmed" case).

  ```sh
  sed -i 's/^            row\.unconfirmed = row\.unconfirmed\.saturating_add(o\.sats);$/&\n            if let Some(p) = \&o.outpoint {\n                confirmed_outpoints.insert(p.clone());\n            }/' crates/refugium-view/src/balance/read.rs
  ```

- **PSWAP** on `crates/refugium-view/src/send/mod.rs`: `coins_gone` compares the From member's count of confirmed outputs with the number of outputs the PSBT spends, in place of membership of each spent output. Breaks `stop_1_swap_same_count_hidden`. The sed replaces the four lines from `            built` to the `.any(|p| !c.confirmed_outpoints.contains(p))` line.

  ```sh
  sed -i '/^            built$/,/^                \.any(|p| !c\.confirmed_outpoints\.contains(p))$/c\            c.confirmed_outputs.first().copied().unwrap_or(0) < built.spent.len()' crates/refugium-view/src/send/mod.rs
  ```

- **PNOTEXT** on `crates/refugium-view/src/send/mod.rs`: `view` withholds the Review but does not put COINS_GONE_TEXT in `result`. Breaks `stop_1_refresh_fewer_outputs_drops_review`, `stop_1_refresh_from_member_gone_drops_review`, `stop_1_refresh_other_member_left_drops_review` and `stop_1_saved_lines_hidden_fewer`.

  ```sh
  sed -i 's/^                    v\.result = vec!\[COINS_GONE_TEXT\.to_owned()\];$/                    let _ = COINS_GONE_TEXT;/' crates/refugium-view/src/send/mod.rs
  ```

**RED-1, the whole STOP 1 family.**

```sh
cargo nextest run --locked -j 8 -p refugium-view --test send --no-fail-fast -E 'test(/^stop_1_/)'
```

- RED tree: `18 tests run: 8 passed, 10 failed`. Each failure panics at its first assertion about the Review, the Saved lines or the PSBT:
  - `stop_1_refresh_from_member_gone_drops_review`: `no Review`
  - `stop_1_refresh_other_member_left_drops_review`: `no Review`
  - `stop_1_refresh_from_member_returns_shows_review`: `gone: no Review`
  - `stop_1_refresh_from_member_gone_hides_saved_lines`: `no Saved lines`
  - `stop_1_refresh_fewer_outputs_drops_review`: `spent: no Review`
  - `stop_1_refresh_fewer_outputs_returns_shows_review`: `fewer: no Review`
  - `stop_1_swap_same_count_hidden`: `swap: no Review`
  - `stop_1_saved_lines_hidden_fewer`: `no Saved lines`
  - `stop_1_gone_then_failed_read_then_good`: `fewer again: no PSBT`
  - `stop_1_rebuild_fail_after_gone_shows_reason`: `rebuild failed: no Review`
  - The guards `stop_1_refresh_same_outputs_keeps_review`, `stop_1_refresh_new_output_keeps_review`, `stop_1_build_after_older_read_shows_review` and `stop_1_second_build_after_gone_shows_new_review` pass on the base, as do the four existing rows.
- Proof tree: `18 tests run: 18 passed`.
- PVIEW on the proof tree: `18 tests run: 9 passed, 9 failed`.
- PPSBT on the proof tree: `18 tests run: 12 passed, 6 failed`.
- PREAD on the proof tree: `18 tests run: 16 passed, 2 failed`.
- PANY on the proof tree: `18 tests run: 11 passed, 7 failed`.
- PUNCONF on the proof tree: `18 tests run: 17 passed, 1 failed`.
- PSWAP on the proof tree: `18 tests run: 17 passed, 1 failed`.
- PNOTEXT on the proof tree: `18 tests run: 14 passed, 4 failed`.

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
| Q1 (b): a read after the Build lacking a spent output, member still listed (spent or 0 confirmations) | stop_1_refresh_fewer_outputs_drops_review |
| Q2: hidden, not dropped, fewer case | stop_1_refresh_fewer_outputs_returns_shows_review |
| (b) not (c) | stop_1_refresh_new_output_keeps_review |
| only reads after the Build decide | stop_1_build_after_older_read_shows_review |
| COINS_GONE_TEXT shown | the three drops_review rows |
| a swap (one spent output gone, a new confirmed one added, same count) withholds the Review (any spent output not listed with 1 or more confirmations) | `stop_1_swap_same_count_hidden` |
| the "Saved to" lines go with the Review in the fewer-outputs case too | `stop_1_saved_lines_hidden_fewer` |
| gone, then a failed read, then a good read: hidden until a read lists every spent output again, then the same Review | `stop_1_gone_then_failed_read_then_good` |
| a second Build after a gone read shows the new Review | `stop_1_second_build_after_gone_shows_new_review` |
| a Build pressed again after the coins went and ended at row R14 shows its reason after COINS_GONE_TEXT (coordinator ruling, review r1 I-1) | `stop_1_rebuild_fail_after_gone_shows_reason` |
| a Text or Change result after a gone read: not pinned (code-read only; FOLLOWUPS `xr-send-stale-review-r1-m3`) | none |
| mr-gui `on_open_save` opens no dialog when `psbt()` is empty (`balance_round.rs:253`) | covered through `psbt()` in the rows above; no GUI row (not covered, section 11) |

## 9. Gate

`scripts/xr-send-stale-review-fix-gate.sh` (mode `all`: `red` then `proof`; `self-test` separately):

```sh
FIX=design/FIX_xr_send_stale_review.md nix develop .# -c scripts/xr-send-stale-review-fix-gate.sh all
FIX=design/FIX_xr_send_stale_review.md nix develop .# -c scripts/xr-send-stale-review-fix-gate.sh self-test
```

It extracts the blocks, checks that the RED tree fails each RED row for its stated reason, applies the D block and shows the rows pass, plants PVIEW, PPSBT, PREAD, PANY, PUNCONF, PSWAP and PNOTEXT and shows the rows each must break fail, runs the CI jobs that apply to this change on the proof tree (fmt, nextest workspace and mr-gui `sitting`, doc tests, clippy, the policy scripts), and ends `RESULT: 0 failure(s)`. `self-test` must end `RESULT: 1 failure(s)` with the line `FAIL PVIEW (broken row): stop_1_refresh_from_member_gone_drops_review should fail`: a row that lost its Review, Save and coins-gone-line assertions lets PVIEW through (`18 tests run: 10 passed, 8 failed`), and the gate says so. `self-test` exits 0 exactly when that one FAIL line is printed and the failure count is 1, and non-zero otherwise (a compile error or a mis-applied block is then a failure, and so is any other FAIL line). Its header says what it does not cover.

## 10. FOLLOWUPS edits (design/FOLLOWUPS.md, in the GREEN commit)

**F1.** Entry `gui-d23-7-provisional-stops`, the line beginning "- STOP 1 (b) (a Balance Refresh ending at item 6 or 7 under the same Watching)". Old (the end of the first sentence):

> the Review and Save are hidden while Send is disabled and shown again after a good Refresh; nothing is dropped.

New:

> the Review and Save are hidden while Send is disabled and shown again after a good Refresh, unless a Balance read that ended after the Build does not list every output the PSBT spends with 1 or more confirmations (Brian 2026-11-11; architect xr-send-stale-review-s1; rows `stop_1_refresh_from_member_gone_drops_review` and `stop_1_refresh_fewer_outputs_drops_review`); nothing is dropped.

**F2.** Entry `xr-2026-11-11-s8-oq1-stale-review`. Old:

> - Status: open (ruled; small FIX owed)

New (the build writes the GREEN commit's short sha in place of `<sha>`):

> - Status: closed (design/FIX_xr_send_stale_review.md, GREEN `<sha>`; the fewer-outputs case ruled by architect xr-send-stale-review-s1 and built in the same FIX)

**F3.** A new entry, appended after F2's entry (the repo file's form):

```
## xr-send-stale-review-r1-m3
- Tier: FIX_xr_send_stale_review Opus review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-send-stale-review-r1.md` (M-3)
- Owed: no row pins a Text or Change result (`Shows::Text`, `Shows::Change`) after a gone read; code-read only (the arm for those results is unchanged and names no output).
```

## 11. Not in this FIX

- A saved file on disk is not flagged; COINS_GONE_TEXT names "any copy saved".
- Dropping the built PSBT (clearing `result`): not done; the show is conditional (section 2, "Why hidden").
- A Build result that is a refusal or an "Addresses disagree" (`Shows::Text`, `Shows::Change`): unchanged.
- A PSBT already saved to a file: the file stays; this FIX does not delete or flag it.
- A GUI row: `balance_round.rs` renders `SendView` and asks `psbt()`; the rows pin both. The gate's `mr-gui` nextest runs show no mr-gui row changes. No window-level row is added.
- A Refresh during a running Build (the job lock stops it) and a Refresh in a new Watching (already dropped by `stop_1_new_watching_drops_psbt`).
