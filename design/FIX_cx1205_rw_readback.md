# FIX_cx1205_rw_readback: the physical readback refuses a mixed-case record, and Paste whole kit clears a refused seed from the clipboard

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-05.
- Track: small fix (coordinator RULES.md "Authors"). Touches only refugium-wallet `crates/mr-gui` (no refugium-view source change). Review class: **A** (see §9). It adds one holder-visible text (§2, T-RB1). It changes no `mr` or `md-cli` flag or printed text, so the toolkit manual does not change. No `.github/` change.
- Base: refugium-wallet `main` at `a7ed491b` ("FOLLOWUPS: 10 lines from walk 12-05 GUI fixes (#251)"). Every line number below is `file:line@a7ed491b`.
- Source: coordinator `agent-reports/grade-codex-audit-1205.md`: rwb-4 graded I (Answers 3, Rulings "rwb-4 fix shape", FIX documents item 4); rwa-4 graded I, secret, UNRESOLVED (Grades "rwa-4", FOLLOWUPS line `cx1205-rwa-public-paste-clipboard`); the coordinator took option (a) (fix rwa-4 now as a rider here; coordinator brief `briefs/author-fix-cx1205.md`). Triage: `agent-reports/triage-codex-audit2-rwb-1205.md` §rwb-4, `agent-reports/triage-codex-audit2-rwa-1205.md` §4; scratch `/scratch/cache/triage2-rwb/fix-rwb4-and-test.diff`.
- Ruling (binding): rwb-4: "the readback records, per line, whether it has seen an upper-case and a lower-case letter. It keeps no input buffer, which keeps the module's invariant at model.rs:17. An encoded record is refused when both cases appear, if that kind's Restore parser refuses mixed case." rwa-4: "inject Rc<dyn Clipboard> as round_fields does, return a typed seed refusal, clear only if the clipboard still holds the refused text".

## 0. The defects

**rwb-4 (I).** `Checklist::push` (crates/mr-gui/src/kit_readback/model.rs:75-107@a7ed491b) lowercases each byte of an encoded record independently (:95-99), so a line typed or scanned as `Mr1Q2Qg...` (both cases) completes the record and `finish` (:110-140) returns `(true, "Matched · <label>")`. Restore's intake refuses that same string: `Kit::add_card` (crates/refugium-view/src/restore/scan.rs:71-76@a7ed491b) calls `mr_codec::codex32::unwrap` on the original case and refuses with "Unreadable Refugium plate. Rescan the mr1 record.", and `Kit::add_key` (:87-93) calls `mk_codec::string_layer::decode_string`, which refuses mixed case (§4 P1). The readback is the gate whose purpose is "this physical copy restores"; it gives a false PASS. The `cx1205_rwb4_*` rows of §4 show it on the base.

**rwa-4 (I, secret).** The "Paste whole kit" button (crates/mr-gui/ui/round/restore.slint:253@a7ed491b) calls `paste-public-kit`. Its handler (crates/mr-gui/src/restore_round/public_scan.rs:63-73@a7ed491b) builds its own `SystemClipboard` (:64), reads the text and calls `ingest`, which runs `RestoreModel::scan_public_records`; that refuses a seed (scan.rs:465-467@a7ed491b, `field_guard::check`) and shows "Private seed input refused. Use the offline sitting for seeds.", but nothing clears the clipboard. UI spec design/SPEC_ui_refugium_wallet.md:3099-3102@a7ed491b: "Every field except the hot-seed field and the two passphrase fields ... refuses and clears text holding a run of 6 or more BIP-39 words, or the prefix `ms1`, whatever the checksum, and clears the clipboard after a paste." The scan field beside the button is a `GuardedField` (restore.slint:238@a7ed491b) and already clears through `round_fields::guard` (round_fields.rs:55-79@a7ed491b); the button does not. The row `cx1205_rwa4_public_paste_seed_clears_clipboard` of §4 shows it (seam commit applied, fix not), which moves rwa-4 from UNRESOLVED to CONFIRMED.

## 1. Decisions (each one is binding on the build)

| # | point | decision | why |
|---|---|---|---|
| D1 | Which encoded kinds refuse a mixed-case line | All three encoded kinds the readback knows (`mr1`, `mk1`, `md1`, model.rs:28-32). No per-kind table. | Run on the pinned codecs (§4 P1, P2): mixed-case mr1 is refused by `codex32::unwrap` and `chunked::decode_strings` (mr-codec a904ac9b); mixed-case mk1 by `decode_string` (mk-codec 0.5.0); mixed-case md1 by `decode_md1_string`, `reassemble` and `decode_with_correction` (md-codec c8cde234, its own `tests/mixed_case_reject.rs`, 8/8). Uniform upper and uniform lower are accepted by all three. md1 never reaches the readback today (public_kit.rs:83 drops md1 rows; Restore's intake has no md1 branch, scan.rs:197-219), so its inclusion changes nothing visible; it keeps the rule one sentence. |
| D2 | What "a letter" and "a line" are | A letter is an ASCII byte with `is_ascii_alphabetic()`; digits, spaces and punctuation have no case and are ignored. The prefix letters (`m`, `r`, `k`, `d`) count, as BIP-173 applies to the whole string (md-codec's `decode_md1_string_rejects_mixed_hrp`). A line is the bytes from the first `push` after `new`, `finish` or `reset_line` to the next `finish`. | Same rule as `codex32::parse` (mr-codec codex32.rs:59-63@a904ac9b) and md-codec `is_mixed_case`. |
| D3 | State kept (no input buffer) | `Checklist` gains two private fields: `upper_seen: bool`, `lower_seen: bool`. Both are set to `false` where `push` starts a line (the `if !self.started` block, model.rs:76-89) and are updated on every pushed letter. No byte of the input is stored. | The ruling's shape; keeps model.rs:17 ("The input itself is never buffered"). |
| D4 | Where the refusal happens | Matching stays as today (case-folded for encoded records, model.rs:95-100). In `finish`, after the existing "no complete candidate" and "fits multiple records" outcomes (unchanged, in that order), when the single complete record is `encoded` and both `upper_seen` and `lower_seen` are true, `finish` returns `Some((false, T-RB1))` and does not change that record's `matched` (a record already matched stays matched; a record not yet matched stays in "Still needed"). Non-encoded records (card digest, seat key, seat check) keep their exact-case comparison and are never refused by this rule. | Refusing in `finish` rather than dropping candidates in `push` (the triage scratch fix) lets the readback name the problem: the holder sees why the copy fails, now, instead of "No match" here and "Unreadable Refugium plate" at Restore years later. |
| D5 | T-RB1 | "This record mixes capital and small letters, and Restore refuses it. A record must be all capitals or all small letters, on the copy and in the scan." A `const` in model.rs; `finish` returns it verbatim. DECIDED by the FIX author (the ruling leaves the text open): it says what failed, that Restore (not just this check) refuses it, and the one remedy; definite words; no person names. | The grading (Answers 3) faults the later Restore text for not naming the case; the readback is where the holder can still remake the copy. |
| D6 | The clipboard seam (rwa-4) | `restore_round::install` (restore_round.rs:241@a7ed491b) gains a fourth parameter `clipboard: Rc<dyn Clipboard>` and passes it to `public_scan::install(app, &ctl, clipboard)`, which uses it in place of the `SystemClipboard::default()` at public_scan.rs:64. `shell::install_round` (shell.rs:59-100@a7ed491b) makes one `Rc<dyn Clipboard>` holding `SystemClipboard::default()` and passes clones to `round_fields::install` (shell.rs:88) and `restore_round::install` (shell.rs:91). Installing Restore again replaces its callbacks (the round_fields pattern, round_fields.rs:20-21: "a test installs its own clipboard after the shell's"). No other caller exists (`grep -rn 'restore_round::install' crates` at a7ed491b: shell.rs:91 only). | "inject Rc<dyn Clipboard> as round_fields does". One shared `SystemClipboard` keeps one `arboard` handle for the window. |
| D7 | The typed seed refusal | The paste handler decides "this paste was a seed" with `refugium_view::field_guard::check(&text)`, whose `Err(SeedRefused)` is the typed refusal (field_guard.rs:130@a7ed491b) — the same function on the same text that `scan_public_records` runs at scan.rs:465. `ingest` and `scan_public_records` keep their signatures and texts. The handler, in order: read `clipboard.text()` into `Zeroizing`; on `None`, today's "The clipboard contains no text." (unchanged); otherwise compute `seed = field_guard::check(&text).is_err()`, call `ingest(&app, &c, &text)` (unchanged feedback), then if `seed`, read `clipboard.text()` again (into `Zeroizing`) and call `clipboard.clear()` only when that second read is `Some` and byte-equal to the pasted text. | No string matching on a refusal text. Deciding the seed before `ingest` means the clipboard is cleared even when `scan_public_records` refuses earlier for another reason (inputs busy, scan.rs:456-461; too large, :463-464): the seed still left the clipboard into this window, and the spec rule has no exception. |
| D8 | "Still holds the refused text" | Byte equality of the whole second read with the whole pasted text (no whitespace folding). | `round_fields::pasted_from` folds whitespace because a one-line field drops line breaks (round_fields.rs:100-108); the paste button takes the clipboard text verbatim, so equality is exact. Another program's later copy is never cleared. |
| D9 | What the holder sees on a seed paste | Unchanged: the scan feedback line shows `scan_public_records`'s refusal ("Private seed input refused. Use the offline sitting for seeds." when inputs are open; otherwise the earlier refusal, unchanged) with `scan-error` true. The clipboard is now empty afterwards. No new text, no exit code (mr-gui keeps running). | The ruling adds the clear, not a text. The spec-text mismatch is a separate FOLLOWUPS line (§8). |

## 2. Spec delta

None. No spec sentence covers the kit readback or the "Paste whole kit" button: `grep -rn 'Already scanned\|No match. Check the wallet\|kit_readback\|Paste whole kit' design/*.md` at a7ed491b (FOLLOWUPS excluded) finds nothing. UI spec 3099-3102 already states the clipboard rule this FIX makes true.

Holder-visible text, new (shown in "Check physical copies", the readback notice line, `KitReadbackBridge.notice`, kit_readback.slint:92@a7ed491b, failure style since `ok` is false):

- old: none (the line showed `Matched · <label>`, a false PASS)
- new (T-RB1, DECIDED, D5): `This record mixes capital and small letters, and Restore refuses it. A record must be all capitals or all small letters, on the copy and in the scan.`

No other text changes. Toolkit manual: no change (mr-gui only; no `mr`/`md-cli` flag or print).

## 3. Rows (tests carry these names exactly)

| row | file | kind |
|---|---|---|
| `cx1205_rwb4_mixed_case_mr1_not_matched` | crates/mr-gui/src/kit_readback/model.rs `mod tests` | RED |
| `cx1205_rwb4_mixed_case_mk1_not_matched` | crates/mr-gui/src/kit_readback/model.rs `mod tests` | RED |
| `cx1205_rwa4_public_paste_seed_clears_clipboard` | crates/mr-gui/tests/restore_behaviour.rs | RED (after the seam commit) |
| `cx1205_rwa4_public_paste_keeps_other_clipboard` | crates/mr-gui/tests/restore_behaviour.rs | guard (passes on the seam commit; pins D7/D8's boundary) |

Row contents (the builder writes the code; these are the assertions):

- `cx1205_rwb4_mixed_case_mr1_not_matched`: MR1 = `mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc` (the signet card of test_hooks.rs:179); `mixed` = MR1 with every even-index char upper-cased. Controls: `mr_codec::codex32::unwrap(MR1)` is `Ok`, `unwrap(&mixed)` is `Err`. A `Checklist` of `[("Card", MR1)]` reads `mixed` and gives `Some((false, T-RB1))`; `remaining().count()` is 1. Fresh checklists read `MR1.to_ascii_uppercase()` and `MR1` and each give `Some((true, "Matched · Card"))`.
- `cx1205_rwb4_mixed_case_mk1_not_matched`: MK1 = `mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx` (first string of test_hooks.rs:180's PLATE0). One `Checklist` of `[("Key", MK1)]`: the even-index-upper form gives `Some((false, T-RB1))`; `"Mk1 " + MK1[3..]` (only the prefix mixed, with a space) gives `Some((false, T-RB1))`; `remaining().count()` is 1; then `MK1.to_ascii_uppercase()` gives `Some((true, "Matched · Key"))`.
- `cx1205_rwa4_public_paste_seed_clears_clipboard`: `app_installed(&script())` (restore_behaviour.rs:61-75@a7ed491b), keep `installed` alive; a test clipboard `Held` (text in `Rc<RefCell<Option<String>>>`, as tests/clipboard_clear.rs:14-34) re-installed with `restore_round::install(&app, installed.node.clone(), Rc::new(InstantClock::new()), Rc::new(held.clone()))`. Put the 12 words `abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about` (the BIP-39 all-zero test vector, test data only) on it; `RestoreBridge::invoke_paste_public_kit()`. Assert `get_scan_error()` is true, `get_scan_feedback()` is `Private seed input refused. Use the offline sitting for seeds.`, and `held.text()` is `None` (message `"the refused seed stays on the clipboard"`).
- `cx1205_rwa4_public_paste_keeps_other_clipboard`: same set-up. (a) Clipboard `card digest: 0000000000000000` (not a seed); paste; `held.text()` is still that text and the clear count is 0. (b) Clipboard the 12 words, with the fake set to replace its text by `copied later` right after the first read (a field `after_read: Rc<RefCell<Option<String>>>` the fake's `text()` takes and stores after returning the current text); paste; `get_scan_error()` is true and `held.text()` is `Some("copied later")`, clear count 0.

## 4. RED rows and probes (run against a7ed491b)

Environment for every run (coordinator briefs/cargo-env-standard-1124.md, wrapped): from the worktree root, `export TMPDIR=/scratch/cache/tmp/cx1205-rw-readback PATH=$HOME/.cargo/bin:$PATH && . ~/bin/jobserver-env && env -u DISPLAY -u WAYLAND_DISPLAY CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only build-at-const-path nix develop .# -c cargo nextest run --locked --no-fail-fast <args>` (written `RUN <args>` below).

Every scratch change below was removed after its run; the worktree is clean at a7ed491b apart from this document. The scratch diffs are kept for the builder at `/scratch/cache/cx1205-rw-readback/scratch/rwb4-scratch-fix-and-tests.diff` and `/scratch/cache/cx1205-rw-readback/scratch/rwa4-scratch-seam-fix-and-tests.diff` (code there is a sketch, not binding; §1 and §3 bind).

**R1 (rwb-4 RED).** Scratch: the two `cx1205_rwb4_*` rows of §3 added to model.rs `mod tests`, production code unchanged. `RUN -p mr-gui --lib cx1205_rwb4`:

    FAIL [   0.004s] (1/2) mr-gui kit_readback::model::tests::cx1205_rwb4_mixed_case_mk1_not_matched
      left: Some((true, "Matched · Key"))
    FAIL [   0.005s] (2/2) mr-gui kit_readback::model::tests::cx1205_rwb4_mixed_case_mr1_not_matched
    thread '...cx1205_rwb4_mixed_case_mr1_not_matched' panicked at crates/mr-gui/src/kit_readback/model.rs:233:9:
      left: Some((true, "Matched · Card"))
     Summary [   0.005s] 2 tests run: 0 passed, 2 failed, 37 skipped

It fails for the stated reason: the mixed-case line is `Matched` (the mr1 row's two controls, `unwrap(MR1)` Ok and `unwrap(&mixed)` Err, ran first and passed). (The RED run's expected text was a first draft of T-RB1; the GREEN run below uses the text of §2.)

**R1 scratch GREEN.** Scratch fix: D3 and D4 (two flags, reset at line start, the `finish` check with T-RB1). Same rows, plus the module's two existing tests and probe P1. `RUN -p mr-gui -p refugium-view --success-output immediate -E 'test(/kit_readback::model::/) | binary(cx1205_probe)'`:

    PASS (1/5) mr-gui kit_readback::model::tests::cx1205_rwb4_mixed_case_mr1_not_matched
    PASS (2/5) mr-gui kit_readback::model::tests::cx1205_rwb4_mixed_case_mk1_not_matched
    PASS (3/5) refugium-view::cx1205_probe probe_mixed_case
    PASS (4/5) mr-gui kit_readback::model::tests::saved_records_are_expectations_and_duplicates_do_not_increment
    PASS (5/5) mr-gui kit_readback::model::tests::readback_accepts_minted_check_with_or_without_its_option
     Summary [   0.010s] 5 tests run: 5 passed, 2343 skipped

**P1 (probe, scratch `crates/refugium-view/tests/cx1205_probe.rs`, printed in the run above; not a row).** The Restore parsers on the §3 vectors, even-index-upper as "mixed":

    PROBE mr1 lower: codex32::unwrap = Ok("ok")          PROBE mr1 lower: chunked::decode_strings = Ok("ok")
    PROBE mr1 upper: codex32::unwrap = Ok("ok")          PROBE mr1 upper: chunked::decode_strings = Ok("ok")
    PROBE mr1 mixed: codex32::unwrap = Err(MixedCase)    PROBE mr1 mixed: chunked::decode_strings = Err(MixedCase)
    PROBE mk1 lower: mk_codec decode_string = Ok(0)      PROBE mk1 upper: mk_codec decode_string = Ok(0)
    PROBE mk1 mixed: mk_codec decode_string = Err(MixedCase)
    PROBE mk1 Mk1-prefix: mk_codec decode_string = Err(MixedCase)

(Restore stores card rows lower-cased after `unwrap` checks the original case, scan.rs:74-84, so `chunked::decode_strings` at :250 sees only lower case; the refusal a holder meets is `unwrap`'s at :74.)

**P2 (probe, md1).** md-codec at `c8cde2346114ae461cbeb3be93ed9b46b00cc31b` (the rev rw's Cargo.lock pins), detached worktree of descriptor-mnemonic, its own test file, toolchain 1.85.0: `cargo nextest run --locked -p md-codec --features derive --test mixed_case_reject`:

    PASS (1/8) md-codec::mixed_case_reject decode_md1_string_rejects_mixed_case_data_char
    PASS (2/8) md-codec::mixed_case_reject decode_md1_string_rejects_mixed_hrp
    PASS (3/8) md-codec::mixed_case_reject decode_md1_string_accepts_uppercase_round_trip
    PASS (4/8) md-codec::mixed_case_reject reassemble_accepts_cross_chunk_case_heterogeneity
    PASS (5/8) md-codec::mixed_case_reject decode_with_correction_accepts_all_upper
    PASS (6/8) md-codec::mixed_case_reject decode_with_correction_rejects_mixed_chunk
    PASS (7/8) md-codec::mixed_case_reject reassemble_rejects_internally_mixed_chunk
    PASS (8/8) md-codec::mixed_case_reject decode_with_correction_rejects_mixed_with_symbol_error
     Summary 8 tests run: 8 passed, 0 skipped

**R2 (rwa-4 RED).** Scratch: the seam D6 only (no clear) plus the two `cx1205_rwa4_*` rows of §3 in restore_behaviour.rs. `RUN -p mr-gui --test gui_tests cx1205_rwa4`:

    PASS [   0.066s] (1/2) mr-gui::gui_tests restore_behaviour::cx1205_rwa4_public_paste_keeps_other_clipboard
    FAIL [   0.069s] (2/2) mr-gui::gui_tests restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard
    thread 'restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard' panicked at crates/mr-gui/tests/restore_behaviour.rs:1287:5:
    assertion `left == right` failed: the refused seed stays on the clipboard
      left: Some("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about")
     right: None
     Summary [   0.071s] 2 tests run: 1 passed, 1 failed, 870 skipped

It fails for the stated reason: the seed was refused (`scan-error` true and the exact refusal text, asserted first, passed) and stays on the clipboard. This confirms rwa-4 (UNRESOLVED -> CONFIRMED). The keep-other row passes on the seam alone, as a guard should.

**R2 scratch GREEN.** Scratch fix: D7 and D8 in the paste handler. The rows plus every test of restore_behaviour (17), round_fields (2) and clipboard_clear (2). `RUN -p mr-gui --test gui_tests -E 'test(/restore_behaviour::|round_fields::|clipboard_clear::/)'`:

    PASS [   0.054s] ( 1/21) mr-gui::gui_tests restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard
    PASS [   0.086s] ( 7/21) mr-gui::gui_tests restore_behaviour::cx1205_rwa4_public_paste_keeps_other_clipboard
     Summary [   4.008s] 21 tests run: 21 passed, 851 skipped

## 5. Tests that change

- New: the four rows of §3 (grading floor: `cx1205_rwb4_mixed_case_mr1_not_matched`; the other three are added by this FIX).
- Existing tests: none change. Checked: model.rs:152-184@a7ed491b `saved_records_are_expectations_and_duplicates_do_not_increment` (reads `MK1 DEF`, `mk1def`, `mk1abc`: each uniform case) and :186-213 `readback_accepts_minted_check_with_or_without_its_option` (non-encoded records, exact case kept by D4) pass with the scratch fix (R1 GREEN). No test calls `restore_round::install` (grep at a7ed491b), so D6's new parameter touches only shell.rs:91; restore_behaviour, round_fields and clipboard_clear pass with D6 and D7 applied (R2 GREEN).

## 6. Coverage map (ruling / decision -> row)

| sentence | row |
|---|---|
| rwb-4 ruling "An encoded record is refused when both cases appear" (mr1); D2, D4, D5 | `cx1205_rwb4_mixed_case_mr1_not_matched` |
| rwb-4 ruling, mk1 (the FIX author's pin); D1, D2 (prefix letters count) | `cx1205_rwb4_mixed_case_mk1_not_matched` |
| uniform upper and lower still match; record stays in "Still needed" (D4) | both rwb4 rows |
| non-encoded records keep exact case (D4) | existing `readback_accepts_minted_check_with_or_without_its_option` |
| md1 refuses mixed case (D1) | probe P2 (md-codec's own tests; no rw row: md1 never reaches the readback) |
| rwa-4 "inject Rc<dyn Clipboard> as round_fields does" (D6) | both rwa4 rows (they install through it) |
| rwa-4 "typed seed refusal", the clear (D7, D9) | `cx1205_rwa4_public_paste_seed_clears_clipboard` |
| rwa-4 "clear only if the clipboard still holds the refused text" (D8); a non-seed paste is never cleared (D7) | `cx1205_rwa4_public_paste_keeps_other_clipboard` |
| UI spec 3099-3102 "clears the clipboard after a paste" for the Paste whole kit button | `cx1205_rwa4_public_paste_seed_clears_clipboard` |

## 7. Wording review

Proposed row for mnemonic-refugium `design/WORDING_REVIEW.md` (direct push after the PR merges; not in this PR):

- **T-RB1** (mr-gui "Check physical copies" readback notice line, a scanned or typed line that completes an mr1, mk1 or md1 record but mixes capital and small letters; text decided by the FIX author, FIX-rw-readback-1205; source: refugium-wallet design/FIX_cx1205_rw_readback.md; status: settled when Brian tests): > This record mixes capital and small letters, and Restore refuses it. A record must be all capitals or all small letters, on the copy and in the scan.

## 8. FOLLOWUPS (proposed in the builder's report, direct-pushed after the PR merges; none in the PR)

The grading's open line for rwa-4 was not pushed to rw's FOLLOWUPS at a7ed491b (`grep cx1205-rw design/FOLLOWUPS.md` finds nothing), so after merge it is pushed once, closed (the builder fills the GREEN sha):

    - [cx1205-rwa-public-paste-clipboard] status=closed@<green-sha> grade=I kind=secret owner=none filed=2026-12-05 src=agent-reports/grade-codex-audit-1205.md#rwa-4 repo=rw :: Paste whole kit (mr-gui restore_round/public_scan.rs:64-72) refused a seed but never cleared the clipboard, against UI spec "clears the clipboard after a paste"; fixed by FIX_cx1205_rw_readback (Clipboard injected into restore_round::install, cleared only while it still holds the refused text; row cx1205_rwa4_public_paste_seed_clears_clipboard).

New, found while authoring:

    - [cx1205-rw-paste-seed-text] status=open grade=M kind=secret owner=none filed=2026-12-05 src=design/FIX_cx1205_rw_readback.md#0 repo=rw :: Restore's public-record intake refuses a seed with "Private seed input refused. Use the offline sitting for seeds." (refugium-view restore/scan.rs:466), not UI spec 3103-3106 seed text, so a seed pasted with Paste whole kit or imported from a kit file is not told to treat that seed as exposed (the scan field shows the spec text through GuardedField); decide whether the intake shows the spec text.

## 9. Review class

`scripts/review-class.sh` (coordinator) by path: `crates/mr-gui/src/kit_readback/model.rs`, `crates/mr-gui/src/restore_round.rs`, `crates/mr-gui/src/restore_round/public_scan.rs`, `crates/mr-gui/src/shell.rs` match neither its A list nor its B list, so **C**; `crates/mr-gui/tests/restore_behaviour.rs` and this document are D. Raised to **A** by judgement (the grading: "A by judgement if it adds a refusal text"): T-RB1 is a new holder-facing refusal. rwa-4 is a secret-handling change, so the s1 review also checks D7/D8 against the UI spec rule. Review per the script's A line: s1 Opus executed advice review (follow T-RB1 on real signet kit records, mr1 and mk1), s2 Sonnet tests-can-fail against mutation-gate survivors.

## 10. Build order and gate

Base `origin/main` a7ed491b; branch `fix/cx1205-rw-readback` (this document's commit). No dependency on any other cx1205 FIX (FIX-rw-send/create/saveload touch other files; none edits model.rs, public_scan.rs, restore_round.rs or shell.rs at a7ed491b).

1. RED commit (rwb-4): the two rwb4 rows; run R1; paste its two FAIL lines.
2. GREEN commit (rwb-4): D2-D5 in model.rs; run R1 GREEN's filter (without the probe).
3. Seam commit (rwa-4): D6 only, plus the two rwa4 rows; run R2; the seed row fails as pasted in §4, the guard row passes.
4. GREEN commit (rwa-4): D7, D8; run R2 GREEN's filter.
5. Gate, once each, to a file, grepped (from the worktree, `. ~/bin/jobserver-env && build-at-const-path nix develop .# -c ...`, `env -u DISPLAY -u WAYLAND_DISPLAY`, the cargo-env-standard variables): `cargo fmt --all --check`; `cargo nextest run --locked --workspace --exclude mr-gui-ui --all-targets --no-fail-fast` (all pass; each §3 name matches exactly one test); `cargo test --locked --workspace --doc`; `cargo clippy --locked --workspace --exclude mr-gui-ui --all-targets -- -D warnings`, `cargo clippy --locked -p mr-gui-ui --lib -- -D warnings`, and both with `--target x86_64-pc-windows-gnu`; then CI green on the PR head (every ci.yml job, including `windows` and the xvfb steps, which this gate does not run locally).

Not covered by this gate: macOS; a real system clipboard (the rows use the injected fake; `SystemClipboard` itself is unchanged); a hardware scanner (the readback rows push bytes as kit_readback.rs:60-77 does).
