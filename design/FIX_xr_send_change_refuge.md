# FIX_xr_send_change_refuge: Send's change stays in the From member's refuge (s10 C-1)

- Track: small fix (RULES-main "Process"). Brian's ruling of 2026-11-11 closed the one open question (OQ-1: change "stays" in the refuge it came from; no refusal). It changes two spec passages (section 3), adds no flag, type or command, touches only refugium-wallet, and changes no `mr` or `md-cli` flag or printed text (no toolkit manual change).
- Base: refugium-wallet `569889ab4b47530f2957b480206b6ed9c376c5d8` (`fix/saveload-test-pins`, PR #105, which contains main `5fb33a1b`). Line numbers below are from that commit; #105 changes none of the lines this FIX touches.
- Source of every decision: coordinator `agent-reports/xr-grade-rw.md` section 2 "FIX-rw-1" (the "stays" answer) and the s10 seams report's C-1 ("Fix text (code)", "Fix text (spec)"). Its code is `/scratch/cache/xr-s10/red/C-1-fix.patch`, kept as written; this FIX adds only two doc-comment rewordings in it (block `fix-D-send`).
- Funds path: every sentence a holder could rely on has a row (section 8).
- Gate: `scripts/xr-send-change-fix-gate.sh`. It extracts this document's `diff fix-*` blocks and runs every row below (section 9).

## 1. The items

| # | item key | FOLLOWUPS | what changes |
|---|---|---|---|
| 1 | send | `ui-spec-d24-r1-create-balance-send-deferred` (the ungraded-concern line, :624; annotated, not closed) | Build's change step uses member (0, 0) of the From member's own shape: its change descriptor, and `api::address` given that shape (`None` for shape 0). Today it always uses the first member (0, 0) in export order (shape 0's), so change from refuge k > 0 lands in refuge 0 |

Blocks are tagged ```` ```diff fix-<kind>-<key> ````: kind D is production code, T a test that changes, R a new row. The build applies them in document order with `git apply --recount` (the gate does this).

| block | kind | file |
|---|---|---|
| `fix-D-send` | D | crates/refugium-view/src/send/mod.rs, crates/refugium-view/src/send/build.rs |
| `fix-R-fast` | R | crates/refugium-view/tests/send.rs (two rows after `send_change_address`, SND-10) |
| `fix-R-regtest` | R | crates/refugium-view/tests/regtest_send.rs (one row, appended, and its card) |
| `fix-T-count` | T | scripts/regtest.sh (`EXPECT_310100` 16 -> 17) |

Commits: RED = blocks `fix-R-fast`, `fix-R-regtest`, `fix-T-count` (section 7's RED tree); GREEN = block `fix-D-send`, the spec delta S1 and S2 (section 3) and the section 10 FOLLOWUPS edit.

## 2. What the holder sees

- **A card with two or more refuges** (Build my own mints up to 8; mr calls each a shape). A Send from a member of refuge k now pays its change to the change chain of member (0, 0) of refuge k, at its first unused index, as Core derives it and mr confirms it for shape k. Review marks that output "Change, back to this setup" as before (the text does not change), and the saved PSBT pays it there. The signers and timed paths that guard refuge k (for S4-M02's Vault: its co-signers, its heir, its emergency key) guard the change too. On main the change went to refuge 0's change chain, a different spending policy (for the Vault, the Everyday key alone).
- **A Send from refuge 0** (shape 0) on such a card: no change (refuge 0's change chain, and `api::address` given no `shape`, as today).
- **A card with one refuge**: no change. Every member's change goes to member (0, 0)'s change chain, the one right after Receive's R, as today.
- **A From member whose label has no `shape k (id ...)` part.** mr at the pinned rev ends every member label with that part (mr-codec 32dab049 `app/export.rs:2533-2540`, "the shape's display id ends the head"), so a holder does not meet this. If one did, Build stops at the change step with the existing state **No member (0, 0)** and its text "mr listed no receive descriptor for member (0, 0). This version cannot hand out an address for this setup." (fails closed: no PSBT). On main it built with refuge 0's change chain.
- **A From member of refuge k when mr lists no member (0, 0) of shape k** (its slot 0 is not valid at epoch 0, or the row check refuses it): Build stops at the change step with **No member (0, 0)**, with "Send everything" too (fails closed: no PSBT). On main it built with refuge 0's change chain. Its text names member (0, 0) without its shape (section 11).
- **Receive** does not change: it still hands out member (0, 0) of shape 0 (PMD-7a).
- **An "Addresses disagree" or a refusal** at the change step stops Send with that state (for example a refuge k > 0 that has a path that spends at any time and a Not before under 30 days out, so its first receivable epoch is 1: mr's epoch-0 deadline refusal, FOLLOWUPS `receive-refusal-printed-command-fails`, owned by the Receive track; on main that Send built with refuge 0's change. On S4-M03e itself the epoch-1 refuge is refuge 0, which From greys; there main refused a Send from refuge 1 (it asked mr for shape 0) and this FIX builds it), as today. mr now answers for shape k, so a wrong pick of descriptor (or a request without the shape) disagrees with Core and stops (the PPICK and PSHAPE plants, section 7).

## 3. Spec delta (design/SPEC_ui_refugium_wallet.md)

**S1 (L6128-6131, §12.3 Build, "Change address").**

Old:
> **Change address.** As Receive's steps 1 to 4 on member (0, 0)'s change descriptor
> (the `WatchDescriptor` right after R, `change` true), with `api::address` given
> `change` true and Build's tip (its first call; no second tip read); an "Addresses disagree" or a refusal there stops Send with that state
> (*pending* MD23-15).

New:
> **Change address.** As Receive's steps 1 to 4 on the change descriptor of
> member (0, 0) of the From member's own shape: the `WatchDescriptor` right after
> the first one (export order) whose `change` is false, whose label begins
> `member (0, 0) ` and whose label's last `; ` part is `shape k (id
> ...)` with the same k as the last part of the From member's label (a From member whose label
> does not end in a `shape k (id ...)` part has no such descriptor: Receive's step 1, No member
> (0, 0)); with `api::address` given `change` true, `shape` k when k is not 0,
> and Build's tip (its first call; no second tip read); an "Addresses disagree" or a refusal there stops Send with that state
> (*pending* MD23-15). On a card with one shape that descriptor is the one right after R.
> Change never leaves the From member's shape (its refuge).

The new words are the s10 report's "Fix text (spec)" as written. Its replacement ends at "Build's tip"; the sentence's existing tail "(its first call; ...) (*pending* MD23-15)." stays attached to "Build's tip", and the report's last two sentences follow it.

**S2 (L6374-6377, MD23-15).**

Old:
> - **MD23-15 Where change goes.** (a) Member (0, 0)'s change chain at its first unused
>   index, checked by mr and Core [§12.3]; (b) the spent member's own change chain.
>   **Recommend (a)**: mr's closing checklist asks that change go to the current epoch
>   ("migrate on spend"), which this round's Receive member is.

New:
> - **MD23-15 Where change goes.** (a) Member (0, 0)'s change chain at its first unused
>   index, checked by mr and Core [§12.3]; (b) the spent member's own change chain.
>   **Recommend (a)**: mr's closing checklist asks that change go to the current epoch
>   ("migrate on spend"), which this round's Receive member is. On a card with two or
>   more shapes, member (0, 0) here is the From member's own shape's.

## 4. Code delta

`begin_build` (send/mod.rs :572) picks the change descriptor after the first `member (0, 0) ` receive descriptor whose label's last `; ` part names the From member's shape (`shape_of`, new), in place of `receive_descriptor` (the first `member (0, 0) ` in export order). A label with no readable shape part gives `None` (the `shape.is_some()` guard), so `has_r` is false and `change_address` returns the existing `Outcome::NoMember`. `BuildCall` gains `shape` (the From member's k, `None` for 0, which is mr's default), and `change_request` puts it in `AddressRequest.shape` (the field exists at the pinned mr-codec 32dab049). Receive (`balance/mod.rs:416`) still calls `receive_descriptor`, unchanged.

```diff fix-D-send
diff --git a/crates/refugium-view/src/send/build.rs b/crates/refugium-view/src/send/build.rs
index 914c966..fd6297e 100644
--- a/crates/refugium-view/src/send/build.rs
+++ b/crates/refugium-view/src/send/build.rs
@@ -34,10 +34,13 @@ pub struct BuildCall {
     pub(crate) wallet: String,
     /// The From member's descriptors (its receive and change chains).
     pub(crate) from: Vec<String>,
-    /// Member (0, 0)'s receive descriptor R and the change descriptor
-    /// after it (PMD-7b: `None` without R).
+    /// The change descriptor right after member (0, 0)'s receive descriptor
+    /// of the From member's shape (PMD-7b: `None` without that receive
+    /// descriptor).
     pub(crate) change: Option<WatchDescriptor>,
     pub(crate) has_r: bool,
+    /// The From member's shape k, when it is not shape 0 (mr's default).
+    pub(crate) shape: Option<usize>,
     pub(crate) inputs: Inputs,
     /// Pay to's text, spaces and line breaks removed at both ends (PMD-7s).
     pub(crate) pay_to: String,
@@ -92,8 +95,8 @@ pub(crate) enum Outcome {
     PayToInvalid,
     /// From's outputs in Build's `listunspent` sum to less than Amount.
     SumShort(u64),
-    /// PMD-7b: no member (0, 0) receive descriptor (or no change
-    /// descriptor after it).
+    /// PMD-7b: no member (0, 0) receive descriptor of the From member's
+    /// shape (or no change descriptor after it).
     NoMember,
     /// Every change index 0 to 999 has received a payment.
     NoUnused,
@@ -146,13 +149,20 @@ fn list(o: &Obj, k: &str) -> Option<Vec<Obj>> {
 }
 
 /// Receive's item 3 for the change: the card, keys and seat checks of
-/// §12.1, `epoch` 0, `slot` 0, `index` `i`, `change` true and Build's tip;
-/// every other field at its default.
-fn change_request(inputs: &Inputs, index: u32, tip: Tip) -> Option<AddressRequest> {
+/// §12.1, `epoch` 0, `slot` 0, the From member's `shape` k (`None` for
+/// shape 0), `index` `i`, `change` true and Build's tip; every other field
+/// at its default.
+fn change_request(
+    inputs: &Inputs,
+    shape: Option<usize>,
+    index: u32,
+    tip: Tip,
+) -> Option<AddressRequest> {
     Some(AddressRequest {
         card: inputs.card.clone(),
         epoch: 0,
         slot: 0,
+        shape,
         index,
         keys: inputs.keys(),
         seat_checks: inputs.seat_checks(),
@@ -203,8 +213,8 @@ fn change_address(
         }
     }
     let (index, core_address) = found.ok_or(Stop::Outcome(Outcome::NoUnused))?;
-    let req =
-        change_request(&call.inputs, index, tip).ok_or(unreadable(Method::GetBlockchainInfo))?;
+    let req = change_request(&call.inputs, call.shape, index, tip)
+        .ok_or(unreadable(Method::GetBlockchainInfo))?;
     let mut io = ScriptedIo::new("");
     let o = api.address(req, mr_network(call.ticket.network()), &mut io);
     let shown = Shown::of(&o, &io);
diff --git a/crates/refugium-view/src/send/mod.rs b/crates/refugium-view/src/send/mod.rs
index 93d71d1..22887a1 100644
--- a/crates/refugium-view/src/send/mod.rs
+++ b/crates/refugium-view/src/send/mod.rs
@@ -29,7 +29,7 @@ pub use build::{BuildCall, BuildDone, ReviewOutput, run_build};
 pub use texts::*;
 
 use crate::balance::read::members;
-use crate::balance::receive::receive_descriptor;
+use crate::balance::receive::MEMBER_00_PREFIX;
 use crate::balance::{AddressApi, BalanceModel, NO_MEMBER_TEXT, NO_UNUSED_TEXT, disagree_text};
 use crate::create::{Gate, SaveResult, save_failed};
 use crate::field_guard::GuardedText;
@@ -187,6 +187,12 @@ fn any_time_parts(label: &str) -> Vec<String> {
         .collect()
 }
 
+/// The number k of the label's last part, `shape k (id ...)`.
+fn shape_of(label: &str) -> Option<usize> {
+    let part = label.rsplit("; ").next()?;
+    part.strip_prefix("shape ")?.split(' ').next()?.parse().ok()
+}
+
 /// Pay to's text, spaces and line breaks removed at both ends (PMD-7s).
 fn pay_to_trimmed(text: &str) -> &str {
     text.trim_matches([' ', '\n', '\r'])
@@ -569,7 +575,16 @@ impl SendModel {
             .filter(|w| of.get(&w.descriptor) == Some(&mi))
             .map(|w| w.descriptor.clone())
             .collect();
-        let r = receive_descriptor(&kept.descriptors);
+        // Change stays in the From member's own refuge: member (0, 0) of the
+        // From member's shape (the label's last part, `shape k (id ...)`),
+        // which on a card with one shape is Receive's R.
+        let shape = shape_of(&item.label);
+        let r = kept.descriptors.iter().find(|w| {
+            !w.change
+                && w.label.starts_with(MEMBER_00_PREFIX)
+                && shape.is_some()
+                && shape_of(&w.label) == shape
+        });
         let change = r.and_then(|r| {
             let at = kept.descriptors.iter().position(|w| std::ptr::eq(w, r))?;
             kept.descriptors.get(at + 1).filter(|w| w.change).cloned()
@@ -593,6 +608,7 @@ impl SendModel {
             wallet: kept.wallet,
             from,
             has_r: r.is_some(),
+            shape: shape.filter(|k| *k != 0),
             change,
             inputs,
             pay_to,
```

## 5. New rows

### 5.1 The model rows (crates/refugium-view/tests/send.rs, after `send_change_address`, SND-10)

No Core: the scripted Core and the constructed kept list of `watching_set` (`tests/send_support`), so the default `cargo nextest` run (the linux CI job) fails on the fault.

- `send_change_stays_in_its_refuge`: a kept list of two shapes, each with members (0, 0) and (0, 1) (labels ending `; shape 0 (id bba93cf8)` and `; shape 1 (id c2a070fd)`), three funded members. For each From member it checks the one `deriveaddresses` call's descriptor and the `shape` of the one recorded `api::address` request (`Recording`, the real call): From shape 0's member (0, 1) -> `wsh(pk(A00c))#aaaaaaab` (shape 0's member (0, 0) change chain) and `None`; From shape 1's member (0, 0) -> `wsh(pk(B00c))#aaaaaaaf` and `Some(1)`; From shape 1's member (0, 1) -> `wsh(pk(B00c))#aaaaaaaf` and `Some(1)` (member (0, 0) of its shape, not its own change chain: MD23-15 (a)).
- `send_change_no_shape_part`: a From member (0, 1) whose label has no `shape k (id ...)` part, beside a member (0, 0) with its shape part (case 1) and without one (case 2). Build's calls end at `getaddressinfo` (no `deriveaddresses`), no `api::address` call, and the result is the No member (0, 0) text.

```diff fix-R-fast
diff --git a/crates/refugium-view/tests/send.rs b/crates/refugium-view/tests/send.rs
index f2874f9..1d18963 100644
--- a/crates/refugium-view/tests/send.rs
+++ b/crates/refugium-view/tests/send.rs
@@ -1117,6 +1117,177 @@ fn send_change_address() {
     }
 }
 
+/// A label of member (0, `i`) of shape `k` (display id `id`), any time.
+fn shape_member(k: usize, i: u32, id: &str) -> String {
+    format!(
+        "member (0, {i}) [card 688c769b]: chain {}, change chain {}; {ANY}; shape {k} (id {id})",
+        2 * i,
+        2 * i + 1
+    )
+}
+
+/// The `deriveaddresses` calls' descriptors, in order.
+fn derived(sc: &ScriptedCore) -> Vec<Value> {
+    sc.events()
+        .into_iter()
+        .filter_map(|e| match e {
+            Event::Call {
+                method: Method::DeriveAddresses,
+                params,
+                ..
+            } => params.first().cloned(),
+            _ => None,
+        })
+        .collect()
+}
+
+/// FIX_xr_send_change_refuge: on a card with two shapes, change goes to the
+/// change chain of member (0, 0) of the From member's own shape, and the
+/// change step's `api::address` is given that shape (`None` for shape 0).
+#[test]
+fn send_change_stays_in_its_refuge() {
+    let descs = vec![
+        wd(
+            &shape_member(0, 0, "bba93cf8"),
+            "wsh(pk(A00))#aaaaaaaa",
+            false,
+        ),
+        wd("", "wsh(pk(A00c))#aaaaaaab", true),
+        wd(
+            &shape_member(0, 1, "bba93cf8"),
+            "wsh(pk(A01))#aaaaaaac",
+            false,
+        ),
+        wd("", "wsh(pk(A01c))#aaaaaaad", true),
+        wd(
+            &shape_member(1, 0, "c2a070fd"),
+            "wsh(pk(B00))#aaaaaaae",
+            false,
+        ),
+        wd("", "wsh(pk(B00c))#aaaaaaaf", true),
+        wd(
+            &shape_member(1, 1, "c2a070fd"),
+            "wsh(pk(B01))#aaaaaaag",
+            false,
+        ),
+        wd("", "wsh(pk(B01c))#aaaaaaah", true),
+    ];
+    let outputs = [
+        send_support::out(1, 0, "0.00200000", 1, &["wsh(pk(A01))#aaaaaaac"]),
+        send_support::out(2, 0, "0.00200000", 1, &["wsh(pk(B00))#aaaaaaae"]),
+        send_support::out(3, 0, "0.00200000", 1, &["wsh(pk(B01))#aaaaaaag"]),
+    ];
+    for (i, from, change, shape) in [
+        (
+            0,
+            shape_member(0, 1, "bba93cf8"),
+            "wsh(pk(A00c))#aaaaaaab",
+            None,
+        ),
+        (
+            1,
+            shape_member(1, 0, "c2a070fd"),
+            "wsh(pk(B00c))#aaaaaaaf",
+            Some(1),
+        ),
+        (
+            2,
+            shape_member(1, 1, "c2a070fd"),
+            "wsh(pk(B00c))#aaaaaaaf",
+            Some(1),
+        ),
+    ] {
+        let (mut s, b, m, mut node, sc) = watching_set(descs.clone(), &outputs);
+        assert_eq!(view(&s, &b, &m, &node).from[i].label, from, "From {i}");
+        assert!(s.choose_from(&b, &m, &node, i));
+        assert!(!s.edit_pay_to(PAY));
+        assert!(!s.edit_amount("0.0015"));
+        assert!(!s.edit_fee("1.5"));
+        script_tip(&sc);
+        script_validate(&sc, PAY, true);
+        script_addressinfo(&sc, PAY, false);
+        script_change(&sc, 0);
+        let rec = Recording::default();
+        build(&mut s, &b, &m, &mut node, &sc, &rec).unwrap();
+        assert_eq!(
+            derived(&sc),
+            vec![json!(change)],
+            "From {from}: the change chain of member (0, 0) of its own shape"
+        );
+        assert_eq!(rec.count(), 1, "From {from}");
+        assert_eq!(
+            rec.0.lock().unwrap()[0].shape,
+            shape,
+            "From {from}: api::address given its shape"
+        );
+    }
+}
+
+/// FIX_xr_send_change_refuge: a From member whose label has no `shape k
+/// (id ...)` part gives no change descriptor: Build stops at the change step
+/// with the state No member (0, 0), and no `api::address` call.
+#[test]
+fn send_change_no_shape_part() {
+    let bare = |i: u32| {
+        format!(
+            "member (0, {i}) [card 688c769b]: chain {}, change chain {}; {ANY}",
+            2 * i,
+            2 * i + 1
+        )
+    };
+    for (case, label00) in [
+        ("member (0, 0) with its shape part", member(0, ANY)),
+        ("member (0, 0) without one", bare(0)),
+    ] {
+        let descs = vec![
+            wd(&label00, "wsh(pk(A00))#aaaaaaaa", false),
+            wd("", "wsh(pk(A00c))#aaaaaaab", true),
+            wd(&bare(1), "wsh(pk(A01))#aaaaaaac", false),
+            wd("", "wsh(pk(A01c))#aaaaaaad", true),
+        ];
+        let (mut s, b, m, mut node, sc) = watching_set(
+            descs,
+            &[send_support::out(
+                1,
+                0,
+                "0.00200000",
+                1,
+                &["wsh(pk(A01))#aaaaaaac"],
+            )],
+        );
+        assert_eq!(view(&s, &b, &m, &node).from[0].label, bare(1), "{case}");
+        assert!(s.choose_from(&b, &m, &node, 0), "{case}");
+        assert!(!s.edit_pay_to(PAY));
+        assert!(!s.edit_amount("0.0015"));
+        assert!(!s.edit_fee("1.5"));
+        let n = sc.events().len();
+        script_tip(&sc);
+        script_validate(&sc, PAY, true);
+        script_addressinfo(&sc, PAY, false);
+        let api = change_api();
+        build(&mut s, &b, &m, &mut node, &sc, &api).unwrap();
+        assert_eq!(
+            calls_after(&sc, n),
+            vec![
+                Method::GetBlockchainInfo,
+                Method::ValidateAddress,
+                Method::GetAddressInfo
+            ],
+            "{case}: stopped at the change step"
+        );
+        assert_eq!(
+            *api.calls.lock().unwrap(),
+            0,
+            "{case}: no api::address call"
+        );
+        assert_eq!(
+            view(&s, &b, &m, &node).result,
+            vec![NO_MEMBER.to_owned()],
+            "{case}"
+        );
+    }
+}
+
 // ---- SND-11 --------------------------------------------------------------------------
 
 #[test]
```

### 5.2 The regtest row (crates/refugium-view/tests/regtest_send.rs, appended)

`regtest_send_change_stays_in_its_refuge`, on a real Core 31.1 with the real `api::address` on `Network::Regtest`. Its card is the two-refuge card of the s10 run (minted by `mr create` at mnemonic-refugium fe4e09b8, whose crates are the pinned 32dab049's; Everyday `wsh(pk(@0))`, Vault `wsh(or_i(multi(2,@1,@2),and_v(v:pkh(@3),older(26280))))`, set id d61ec4786a1ce74d), with its two strings, four plates (from `/scratch/cache/xr-s10/work/ev-plates.txt`) and four seat checks written into the file, in place of the s10 test's `XR_TWO_PLATES` and `XR_TPRVS` files (the row signs nothing, so it needs no private key). It restores the card, pays 0.01 to the Vault's receive address at index 0, sends 0.004 from the Vault (From's only member) and checks: the Review's one change output is the Vault's change chain at index 0, and the saved PSBT's two outputs are Pay to and that address, not the Everyday change address at index 0. `scripts/regtest.sh` runs it on Core 31.1 (its filter is every `regtest_` row but the Core 26 one).

```diff fix-R-regtest
diff --git a/crates/refugium-view/tests/regtest_send.rs b/crates/refugium-view/tests/regtest_send.rs
index c925796..d217b3d 100644
--- a/crates/refugium-view/tests/regtest_send.rs
+++ b/crates/refugium-view/tests/regtest_send.rs
@@ -11,19 +11,21 @@ mod watch_support;
 
 use std::collections::BTreeSet;
 use std::path::Path;
+use std::sync::Arc;
 use std::time::{Duration, Instant};
 
 use base64::Engine;
 use mr_codec::api::Network as MrNetwork;
 use refugium_node::core::{Failure, Method};
 use refugium_node::job::JobKind;
-use refugium_node::node::SystemClock;
+use refugium_node::node::{Network, Node, SystemClock};
 use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
 use refugium_view::create::SaveResult;
+use refugium_view::restore::Step6State;
 use refugium_view::send::{self, SendModel};
 use regtest_support::*;
 use serde_json::{Map, Value, json};
-use watch_support::N;
+use watch_support::{N, model};
 
 const AT: ClockTime = ClockTime {
     hour: 14,
@@ -329,3 +331,145 @@ fn regtest_amount_strings_accepted() {
         "\"0.00150000\" at \"1.500\""
     );
 }
+
+// ---- FIX_xr_send_change_refuge: a card with two refuges ----------------------------
+
+/// Two refuges on one card, minted by `mr create` (mnemonic-refugium fe4e09b8,
+/// whose crates are the pinned 32dab049's) from a shapes file as Build my own
+/// writes one: shape 0 "Everyday" `wsh(pk(@0))`, shape 1 "Vault"
+/// `wsh(or_i(multi(2,@1,@2),and_v(v:pkh(@3),older(26280))))`; set id
+/// d61ec4786a1ce74d.
+const TWO: &str = "mr1l7032qsqzs3zzpqrmyyyqpq3p332ml40veqpqqgqpsg5z6pxn2ykqzpqakgxcnm7h2fxl\nmr1l7032qsgsqrqnyvzz9xd9ecqqqv65qhe3rr7y5qyzcdvwwja8zphvqk63nfkw2kvf5v";
+/// The four seats' plates (`@j=` and the plate's two strings).
+const TWO_PLATES: [&str; 4] = [
+    "@0=mk1qphr22pqqsqeyz84jzdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7d0jetxzm00srzp9 mk1qphr22ppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5m349rlqsnq0kz40z8rjmmu",
+    "@1=mk1qp70gnpqqsqeeawdg6x8ufgqlcpue0vssqygrqyqsqygrqyqsqyqgdv8eukzwm62nd2r29k222un0dak94cxl6zuarshqnrv0uh76nwqp9u6 mk1qp70gnpp3s3que6jsgd6caqx5adgy2grwy0ygr9gpfw0lecl2zmdnpd38hxqyw8yend63fjz09ly57q09pt085f6wcp9e4qv97jve67w0",
+    "@2=mk1qpgnt5pqqsqeeawdgczcdvwwlcpue0vssqygrqyqsqyg9qyqsqyqgdv8e77pvdfk4rsuk359lwfqvtwpzjas5zhe5frvzwu6gxd9nks0h80s mk1qpgnt5ppfe9fjywmq6na6afpjwms7ucz5yj52qt52d0tfvnducdrqysl6ll5jw56rrj2y4cj5t792z0amm45f46ydy3naytcj72mvvhlm",
+    "@3=mk1qpcv5gpqqsqeeawdgewn3qmklcpue0vssqygrqyqsqyg8qyqsqyqgdv8eucqhdw0vvj3j2ljv7dte6f6aavymvad9aj056kg3lza2xym093k mk1qpcv5gppx0mz2mdrsfk5symyyrwzxyqz6wsnrngmr323648juvc6ckhd4cdlk43xlc32cglsllsujt9jrj3vx2yv2vfgwwqnyf3ywgt2v",
+];
+/// The four seat checks.
+const TWO_SC: [&str; 4] = [
+    "d61ec4786a1ce74d:@0=sc:e07e-8190-bc26-c1aa-d55d-aa99-832c-0592",
+    "d61ec4786a1ce74d:@1=sc:2f26-6231-f435-75ec-5fb0-f928-c5c0-95a3",
+    "d61ec4786a1ce74d:@2=sc:613a-a00b-a7fa-f460-a834-2446-57d8-fd1c",
+    "d61ec4786a1ce74d:@3=sc:bb8c-61e9-5f92-f7c9-45c3-0e02-c110-64d5",
+];
+
+/// A session on [`TWO`] that reaches Watching by an import.
+fn two_refuge_session(r: &Regtest) -> Session {
+    let mut node = Node::new(Network::regtest(), r.cookie());
+    node.edit_port(&r.rpc_port.to_string());
+    node.edit_cookie_file(r.cookie().to_str().unwrap());
+    let mut s = Session {
+        node,
+        m: model(TWO, &TWO_PLATES, &TWO_SC),
+        log: Arc::default(),
+        before: Arc::default(),
+        after: Arc::default(),
+    };
+    s.connect();
+    s.check();
+    s.watch_through();
+    assert_eq!(
+        s.state(),
+        Step6State::Watching,
+        "{:?}",
+        s.m.step6(&s.node, Duration::ZERO).lines
+    );
+    s
+}
+
+/// Wallet `w`'s outputs with 1 confirmation or more, once it lists `n`.
+fn confirmed_in(r: &Regtest, w: &str, n: usize) {
+    let until = Instant::now() + Duration::from_secs(60);
+    loop {
+        let v: Value =
+            serde_json::from_str(&r.cli(&[&format!("-rpcwallet={w}"), "listunspent", "1"]))
+                .unwrap();
+        if v.as_array().unwrap().len() >= n {
+            return;
+        }
+        assert!(Instant::now() < until, "wallet {w} did not see {n} outputs");
+        std::thread::sleep(Duration::from_millis(100));
+    }
+}
+
+/// s10 C-1 (Brian 2026-11-11: change stays in its refuge): a partial spend
+/// from the Vault (shape 1) puts its change on the Vault's own change chain,
+/// in the Review and in the saved PSBT, never on the Everyday refuge's.
+#[test]
+#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
+fn regtest_send_change_stays_in_its_refuge() {
+    let Some(r) = Regtest::start("send-refuge") else {
+        return;
+    };
+    let mut s = two_refuge_session(&r);
+    assert_eq!(
+        s.node.version(),
+        Some(expected_version()),
+        "RW_CORE_VERSION"
+    );
+    let kept = s.m.kept(&s.node).unwrap();
+    let (everyday, vault) = (kept.descriptors[0].clone(), kept.descriptors[2].clone());
+    assert!(
+        everyday.label.ends_with("; shape 0 (id 3fb05f4e)"),
+        "{}",
+        everyday.label
+    );
+    assert!(
+        vault.label.ends_with("; shape 1 (id c2a070fd)"),
+        "{}",
+        vault.label
+    );
+    assert!(kept.descriptors[1].change && kept.descriptors[3].change);
+    let fa = funder(&r);
+    pay(&r, &mr_addr(&s, 2, 0), "0.01000000");
+    r.cli(&["generatetoaddress", "1", &fa]);
+    confirmed_in(&r, &kept.wallet, 1);
+
+    let mut b = BalanceModel::new();
+    balance_read(&mut s, &mut b);
+    let mut send = SendModel::new();
+    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
+    assert_eq!(v.from.len(), 1, "{:?}", v.from);
+    assert_eq!(v.from[0].label, vault.label);
+    assert!(v.from[0].selectable, "{:?}", v.from[0].reason);
+    assert!(send.choose_from(&b, &s.m, &s.node, 0));
+    let to = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
+    assert!(!send.edit_pay_to(&to));
+    assert!(!send.edit_amount("0.004"));
+    assert!(!send.edit_fee("2"));
+    build(&mut s, &mut send, &b);
+    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
+    let review = v
+        .review
+        .unwrap_or_else(|| panic!("{:?} {:?}", v.result, v.shown));
+    let (vault0, everyday0) = (mr_addr(&s, 3, 0), mr_addr(&s, 1, 0));
+    let marked: Vec<&str> = review
+        .outputs
+        .iter()
+        .filter(|o| o.change)
+        .map(|o| o.address.as_str())
+        .collect();
+    assert_eq!(
+        marked,
+        vec![vault0.as_str()],
+        "the Vault's change is on the Vault's change chain at index 0, not the Everyday \
+         refuge's ({everyday0})"
+    );
+    let path = save_dir("refuge").join("unsigned.psbt");
+    assert_eq!(
+        send.save(&b, &s.m, &s.node, &path, false),
+        SaveResult::Saved
+    );
+    let d = decode_saved(&r, &path);
+    let outs: Vec<String> = d["tx"]["vout"]
+        .as_array()
+        .unwrap()
+        .iter()
+        .map(|o| o["scriptPubKey"]["address"].as_str().unwrap().to_owned())
+        .collect();
+    assert_eq!(outs.len(), 2, "{outs:?}");
+    assert!(outs.contains(&to) && outs.contains(&vault0), "{outs:?}");
+    assert!(!outs.contains(&everyday0), "{outs:?}");
+}
```

## 6. Tests that change

| test | file | why |
|---|---|---|
| `scripts/regtest.sh` `EXPECT_310100` | scripts/regtest.sh | The Core 31.1 run counts its rows and fails on any other count: 16 -> 17 for `regtest_send_change_stays_in_its_refuge`. `EXPECT_260000` stays 3 (the row is not in the Core 26 filter) |

No test on the base changes. These rows pin the one-refuge behaviour and pass unchanged with the FIX (section 9 runs the whole suite, and RED-3 the whole Core 31.1 and Core 26 regtest sets):

- `send_change_address` (send.rs, SND-10) case (a): From member (0, 0) of a one-shape card; the request is `(epoch, slot, shape, index) == (0, 0, None, 0)`, `change` true, Build's tip; the change address is member (0, 0)'s change chain (`addr(1, 0)`). Case (d): no member (0, 0) receive descriptor -> No member (0, 0) (PMD-7b).
- `send_one_member_per_psbt` (send.rs): From member (0, 1) of a one-shape card; `changeAddress` is member (0, 0)'s change chain (`addr(1, 0)`).
- `regtest_send_psbt_member_inputs_only` (regtest_send.rs): on Core 31.1, From member (0, 0); the change is member (0, 0)'s change chain at its first unused index (1), in the PSBT and the Review.
- Receive's rows (`receive_descriptor_r` in receive.rs, PMD-7a and PMD-7b; `regtest_receive_pay_next_index` in regtest_balance.rs): Receive still calls `receive_descriptor` (`balance/mod.rs:416`), which this FIX does not touch.

```diff fix-T-count
diff --git a/scripts/regtest.sh b/scripts/regtest.sh
index 45a54f4..410fe1c 100755
--- a/scripts/regtest.sh
+++ b/scripts/regtest.sh
@@ -1,7 +1,7 @@
 #!/usr/bin/env bash
 # scripts/regtest.sh <core-bin-dir>: the regtest rows on one Bitcoin Core (plan lane D23).
 set -uo pipefail
-EXPECT_310100=16
+EXPECT_310100=17
 EXPECT_260000=3
 dir=${1:?usage: scripts/regtest.sh <core-bin-dir>}
 first=$("$dir/bitcoind" -version 2> /dev/null | head -n 1)
```

## 7. RED rows

Each row's command runs from the tree root, in the `nix develop .#` devShell, with the tree's own `target/`. `$CORE31` is Bitcoin Core 31.1's bin directory, as `ci/regtest/get-core.sh 31.1` prints it (`$CORE26` likewise for 26.0). The gate runs each one as printed.

"RED tree" is the base plus blocks `fix-R-fast`, `fix-R-regtest` and `fix-T-count`, with no D block. "Proof tree" is the base plus every block. A plant is a one-line `sed -i` edit that the gate makes on the proof tree and then reverts:

- **PSHAPE** on `crates/refugium-view/src/send/build.rs`: the change request without the From member's shape (mr then answers for shape 0).

  ```sh
  sed -i '/^fn change_request(/,/^}/{/^        shape,$/d}' crates/refugium-view/src/send/build.rs
  ```

- **PPICK** on `crates/refugium-view/src/send/mod.rs`: the pick of member (0, 0) ignores the shape (it takes the first in export order, as on the base, while the request still names shape k).

  ```sh
  sed -i '/^                && shape_of(&w\.label) == shape$/d' crates/refugium-view/src/send/mod.rs
  ```

- **PNONE** on `crates/refugium-view/src/send/mod.rs`: the `shape.is_some()` guard removed (a From label with no shape part then matches a member (0, 0) label with none).

  ```sh
  sed -i '/^                && shape\.is_some()$/d' crates/refugium-view/src/send/mod.rs
  ```

**RED-1, the model rows.**

```sh
cargo nextest run --locked -j 8 -p refugium-view --test send --no-fail-fast -E 'test(=send_change_stays_in_its_refuge) | test(=send_change_no_shape_part)'
```

- RED tree: `2 tests run: 0 passed, 2 failed`. `send_change_stays_in_its_refuge` panics with ``assertion `left == right` failed: From member (0, 0) [card 688c769b]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (≈ 2042-10-04); shape 1 (id c2a070fd): the change chain of member (0, 0) of its own shape``, `left: [String("wsh(pk(A00c))#aaaaaaab")]`, `right: [String("wsh(pk(B00c))#aaaaaaaf")]`: From shape 1's member (0, 0) derives shape 0's change chain. `send_change_no_shape_part` panics with ``assertion `left == right` failed: member (0, 0) with its shape part: stopped at the change step``, `left: [GetBlockchainInfo, ValidateAddress, GetAddressInfo, DeriveAddresses]`, `right: [GetBlockchainInfo, ValidateAddress, GetAddressInfo]`: the base builds a change address for a From member with no shape part.
- Proof tree: `2 tests run: 2 passed`.
- Proof tree with PSHAPE: `2 tests run: 1 passed, 1 failed`; `send_change_stays_in_its_refuge` panics with `... shape 1 (id c2a070fd): api::address given its shape`, `left: None`, `right: Some(1)`.
- Proof tree with PPICK: `2 tests run: 1 passed, 1 failed`; `send_change_stays_in_its_refuge` panics with `... shape 1 (id c2a070fd): the change chain of member (0, 0) of its own shape`, `left: [String("wsh(pk(A00c))#aaaaaaab")]`.
- Proof tree with PNONE: `2 tests run: 1 passed, 1 failed`; `send_change_no_shape_part` panics with ``member (0, 0) without one: stopped at the change step``, `left: [GetBlockchainInfo, ValidateAddress, GetAddressInfo, DeriveAddresses]`.

**RED-2, the regtest row.**

```sh
RW_BITCOIN_BIN=$CORE31 RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 cargo nextest run --locked -j 8 -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest --test regtest_send --run-ignored only --no-fail-fast -E 'test(=regtest_send_change_stays_in_its_refuge)'
```

- RED tree: `1 test run: 0 passed, 1 failed`. It panics with ``assertion `left == right` failed: the Vault's change is on the Vault's change chain at index 0, not the Everyday refuge's (bcrt1q3mry4gv6tkqgv2wxc6wj03jr4500wx3evhssyq8n84tels2dg8esnfexp6)``, `left: ["bcrt1q3mry4gv6tkqgv2wxc6wj03jr4500wx3evhssyq8n84tels2dg8esnfexp6"]`, `right: ["bcrt1q6crat9cs6qzv63axfxqfzzyhzwnh376yyg888yv7as50t52u430qfsyctc"]`: the Review's change is the Everyday refuge's change address at index 0 (the s10 run's address).
- Proof tree: `1 test run: 1 passed`.
- Proof tree with PSHAPE, and with PPICK: `1 test run: 0 passed, 1 failed`; no Review: the row's panic prints Send's result `["Refugium (mr) and Bitcoin Core derived different addresses for member (0, 0), index 0. Do not deposit to either. This is a bug in Refugium."]` and mr's panel, whose lines begin `shape 0: ...` (PSHAPE: mr answered for shape 0, Core derived the Vault's chain) or `shape 1: ...` (PPICK: mr answered for shape 1, Core derived the Everyday chain). The mr-against-Core address check stops both faults on a real Core.

**RED-3, the Core 31.1 regtest set and its count.**

```sh
scripts/regtest.sh "$CORE31"
```

- RED tree: it exits 1 and prints `regtest: FAIL [ <time>] (<n>/17) refugium-view::regtest_send regtest_send_change_stays_in_its_refuge` and `regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)`.
- Proof tree: `regtest: Core 310100: 17 of 17 rows passed`.
- `scripts/regtest.sh "$CORE26"` prints `regtest: Core 260000: 3 of 3 rows passed` on both trees (unchanged).

## 8. Coverage map (spec sentence or ruling -> row)

| sentence or ruling | row |
|---|---|
| S1: the change descriptor is that of member (0, 0) of the From member's own shape | `send_change_stays_in_its_refuge` (From shape 1's member (0, 0) and member (0, 1) -> `B00c`; the PPICK plant), `regtest_send_change_stays_in_its_refuge` (the PPICK plant) |
| S1: the `WatchDescriptor` right after the first one (export order) whose `change` is false, whose label begins `member (0, 0) ` and whose label's last `; ` part is `shape k (id ...)` with the same k as the last part of the From member's label (a From member whose label does not end in a `shape k (id ...)` part has no such descriptor: Receive's step 1, No member (0, 0)) | `send_change_stays_in_its_refuge` (the one `deriveaddresses` descriptor is the change descriptor right after shape k's member (0, 0)) |
| S1: `api::address` given `change` true, `shape` k when k is not 0, and Build's tip (its first call; no second tip read) | `send_change_stays_in_its_refuge` (`shape` `Some(1)` for shape 1, `None` for shape 0; the PSHAPE plant), `send_change_address` (a) (`change` true, `shape` `None`, Build's tip, one tip read), `regtest_send_change_stays_in_its_refuge` (the PSHAPE plant) |
| S1: an "Addresses disagree" or a refusal there stops Send with that state | `send_change_address` (b) and (c) (unchanged); on Core 31.1, the PSHAPE and PPICK plants of `regtest_send_change_stays_in_its_refuge` (Addresses disagree, no Review) |
| S1: on a card with one shape that descriptor is the one right after R | `send_change_address` (a), `send_one_member_per_psbt` (From member (0, 1)), `regtest_send_psbt_member_inputs_only` |
| S1: change never leaves the From member's shape (its refuge) | `regtest_send_change_stays_in_its_refuge` (Review and saved PSBT, Core 31.1), `send_change_stays_in_its_refuge` |
| S2: on a card with two or more shapes, member (0, 0) is the From member's own shape's | `send_change_stays_in_its_refuge` (all three From members), `regtest_send_change_stays_in_its_refuge` |
| Grading report FIX-rw-1: a label with no `shape k (id ...)` part gives no change descriptor; Build stops at No member (0, 0) (fails closed) | `send_change_no_shape_part` (both cases; the PNONE plant) |
| PMD-7b (unchanged): no member (0, 0) receive descriptor -> No member (0, 0), no `walletcreatefundedpsbt` | `send_change_address` (d) |
| PMD-7a (unchanged): Receive hands out shape 0's member (0, 0) | `receive_descriptor_r`, `regtest_receive_pay_next_index` |
| The regtest runner counts 17 rows on Core 31.1, 3 on Core 26 | RED-3 (`scripts/regtest.sh` on both Cores) |

## 9. Gate

`FIX=design/FIX_xr_send_change_refuge.md nix develop .# -c bash scripts/xr-send-change-fix-gate.sh all` does three things:

1. It extracts the four blocks and builds both trees from the base, each in its own `target/`.
2. It runs every row in section 7, red and proof, with the three plants, and `scripts/regtest.sh` on Core 31.1 and Core 26 on both trees.
3. It runs the CI of the linux, policy and regtest jobs on the proof tree: fmt, nextest (whole workspace, and mr-gui with `sitting`), doc tests, clippy (workspace, mr-gui with `sitting`, the Windows target, and the regtest features), the two `test-regtest` checks, deny self-test, codec-check and its self-test, sitting-feature-check and its self-test, unwrap-deny and its plant test, run-decision-test and code-docs-check. It also runs code-docs-check on this checkout.

`FIX=design/FIX_xr_send_change_refuge.md nix develop .# -c bash scripts/xr-send-change-fix-gate.sh self-test` takes the `shape` assertion out of `send_change_stays_in_its_refuge` and shows the gate going RED: PSHAPE then survives the row, the gate prints `FAIL PSHAPE fast (broken row): ...` and `RESULT: 1 failure(s)`, and it exits 1. That exit is the expected result.

The script header lists what the gate does not cover: the windows job, the xvfb job and the G-13 workflow (CI on the head), the spec delta and the FOLLOWUPS annotation (prose), and the items of section 11.

## 10. FOLLOWUPS edit (design/FOLLOWUPS.md, in the GREEN commit)

Line 624 (entry `ui-spec-d24-r1-create-balance-send-deferred`, the ungraded design concern) stays open for its other half, and gains an annotation. Old:

> - The report's ungraded design concern (change from any member goes to member (0, 0)'s change chain, *pending* MD23-15) is recorded there, not graded.

New:

> - The report's ungraded design concern (change from any member goes to member (0, 0)'s change chain, *pending* MD23-15) is recorded there, not graded. [across refuges: settled by design/FIX_xr_send_change_refuge.md (xhigh review s10 C-1; Brian 2026-11-11: change stays in the From member's refuge, at member (0, 0) of its own shape); within one refuge (a member of another epoch or slot): still open]

No entry closes: s10 C-1 has no FOLLOWUPS slug of its own. One entry is added, at the end of the file:

```
## send-no-member-text-names-no-shape
- Tier: review r1 M-b of FIX_xr_send_change_refuge (Minor, unfixed)
- Status: deferred-minor
- Owning phase: Receive track (SPEC_receive_refuges_epochs)
- Source: review r1 M-b of FIX_xr_send_change_refuge
- Owed: When mr's export lists no member (0, 0) of the From member's shape while it lists shape 0's, Send and Receive stop at No member (0, 0) with the text 'mr listed no receive descriptor for member (0, 0)', which names no shape and is untrue of shape 0. Name the shape in the No member (0, 0) and No unused texts.
```

## 11. Not in this FIX

- Change from a member of another epoch or slot of the same refuge (it still goes to that refuge's member (0, 0)): the open half of the FOLLOWUPS:624 concern, and Brian's question 2 (later epochs), which edits the same `change_request` after this FIX lands.
- Review's "Change, back to this setup" names neither member nor refuge (s10 N-3); the Addresses-disagree text and the No member (0, 0) and No unused texts name "member (0, 0)" but not its shape. Both are wordings, unchanged here.
- A card with several seatings (not reachable today: the wallet's export gives no seeds and no `try_seatings`, so mr emits one seating, `export.rs:2023-2029`): each seating's member (0, 0) of shape k carries the same `shape k (id ...)` part, and Build takes the first in export order, as Receive does (PMD-7a). No seating is chosen here.
- Refuge names on Receive (Brian's question 3; a cross-repo ask of mr).
- Signing a PSBT that Send builds (s10 M-2): the regtest row decodes the PSBT; it does not sign it.
- `design/IMPLEMENTATION_PLAN_mr_gui_v1.md:3825` (`send_change_address`'s plan row says "member (0, 0)'s change descriptor"): not edited here; this document's section 8 traces the new rows.
