**⚠ STOP at the P3 RED step: the plan has no Names for P3's types or the local-time seam, so no stub can be written. Two commits pushed (sweep; Close-without-saving spec and plan); no RED, no GREEN.**

# build-saveload-p3 report

Worktree /scratch/cache/build-saveload-p3/wt, branch build/saveload-p3, draft PR #98 (not undrafted, not merged). Base 34b9b5ebf33821a68c013be17cac016613cc2131 (rw#97's head).

## Commits (both pushed)

1. `7dee962` followups: close P1/P2 deferred-minors already fixed (sweep). The 35 earlier-phase entries (coordinator ruling, option b): 20 closed as already fixed (each `- Closed:` cites a test or plan line), 9 fixed in this commit (plan, spec-gate and test-comment edits), 3 re-owned to P3, 3 P1-part notes (spec-r1-m4, spec-r3-m6, spec-r3-m7 stay open for P3's half), plus `saveload-kdf-benchmark` closed (KDF_FROZEN is set).
   - The 3 re-owned entries (DISP lines now "apply P3 re-owned by the sweep"): `saveload-plan-r1-m9`, `saveload-plan-r1-m11`, `saveload-plan-r1-m12`.
2. `6720853` spec+plan: Close without saving (SL-9 sentences, erratum SL-E24, the errata-fold sentence lists SL-E24 with phase 3, SL-19 wording list gains the button label, plan row `slp3_close_without_saving` in the index, FILTER P3 gui, rows table, ERRATA/MANUAL SL-E24 P3, coverage lines, DISP r2-m6 "apply P3"). RED P3 is now 18 rows (12 view, 6 gui). The gate `static` mode: `RESULT: 0 failure(s)` (both parts, spec gate: cites 74, trace rows 52, errata 24).

## Choice for the extra item: when "Close without saving" goes away

It is shown only while the save line shows the text of a failed Close. A later save of any kind (autosave or Save, success or failure), the end of the item (Close without saving, or a Close that succeeds) and Go back take it away. Pressing Close again after a failed autosave shows it again. Written into SL-9 and SL-E24. The label is a button label like "Go back" and "Delete", so the texts table and its count row do not change (it is on SL-19's wording list).

## The STOP: names the plan does not fix

The plan's STOP rule: a stub cannot be written when "an item's module, type or test name is not in Names". "Names" fixes the module `saveload::items` for P3 and nothing else (the P1b-d names list ends at P1d; `design/agent-reports/architect-saveload-names.md` has no P3 entry). The 12 view rows and 6 gui rows call items that no list names. Needed, with my proposal for the architect to accept or change:

1. Local-time seam (row `slp3_list_local_time`, "injected zone, +0 and +5:30"): a provided method `fn utc_offset_secs(&self) -> i64 { 0 }` on `saveload::file::Clock` (TestClock overrides it; `SystemClock` reads the OS zone). Needs a decision on how SystemClock gets the zone (chrono is in the lockfile; refugium-view does not depend on it yet).
2. `format::KIND_NAME: u16 = 0x0003`.
3. `items::ItemRow` (pub fields: `id: [u8;16]`, `name: String`, `kind: String` ("Create draft" ...), `step: Option<String>` ("Step n: title"), `last_saved: String`, `deletable: bool`) and `items::rows(body: &Body, clock: &dyn Clock) -> Vec<ItemRow>` (openable kinds only, a missing name made, D-16).
4. Session API on `SaveSession`: how an Open of a file with two or more openable items reaches the list while `OpenDialog::finish -> bool` stays (no existing test may change): a list accessor, `open_item(id, &mut CreateModel) -> bool`, `delete_question(id) -> Option<String>` (T22 filled), `delete_item(id) -> job`, `go_back()` (closes the file), and `close_item(...)` / `close_without_saving(...)` for SL-9's Close.
5. Texts constants `T8C`, `T22`, `T28`, and the button label constant (proposed `CLOSE_WITHOUT_SAVING`).
6. Bridge: slint callback and property names for the list screen, header Close and the save-line button (tests drive them).

Also open and cheap to rule at the same time: the started date for a pre-P3 item with no name record (proposed: the local date of its saved-at, SL-9 says only "made when the list is shown"); and `sl1_open_refused_with_work` (gui) and `slp1_open_refusal_rules` (view) still expect T8 where T8c belongs when a file and an open item exist; the plan's P3 "Earlier rows it changes" lists none, so either those two tests change (the plan says nothing) or T8c applies only where they do not reach. That is a second STOP at GREEN if not ruled.

## Not done

RED rows, GREEN code, closure of the P3-owned FOLLOWUPS lines (r1-m14, r1-n2, plan-r1-n3, whole-diff-r2s2-m2, the P3 halves of spec-r1-m4, spec-r3-m6, spec-r3-m7, the 3 re-owned, and r2-m6), mutation checks (no production code written, so no survivors), full local CI (no code change since the base; spec and plan edits only).

Counts: 0 Critical, 1 Important (STOP: missing P3 Names), 0 Minor, 0 Nit.
