# FIX_cx1205_rw_create: a failed step 9 retry drops the old address, and the hand-back read is bounded

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-05.
- Track: small fix (coordinator RULES.md "Authors"). It touches only refugium-wallet (refugium-view `create/`, plus tests in
  refugium-view and mr-gui, and the W2 spec and TRACE). It adds no printed-text id; it fills W2-HB-01's `<os error>` slot with two
  new strings (§2, §7). It changes no `mr` or `md-cli` flag or printed text, so the toolkit manual does not change. No `.github/` change.
- Base: refugium-wallet `main` at `a7ed491b` ("FOLLOWUPS: 10 lines from walk 12-05 GUI fixes (#251)"). Every `file:line` below is
  `@a7ed491b` unless it says otherwise.
- Source (binding): coordinator `agent-reports/grade-codex-audit-1205.md`: items rwb-1 (grade I) and rwa-3 (grade M, rider), the
  Rulings "rwb-1 fix shape" and "rwa-3 cap", and FIX documents item 2. Background: coordinator
  `agent-reports/triage-codex-audit2-rwb-1205.md` and `triage-codex-audit2-rwa-1205.md`, and their scratch diffs and logs in
  `/scratch/cache/triage2-rwb/` (`fix-rwb1.diff`, `tests-rwb123.diff` lines 1-41) and `/scratch/cache/triage2-rwa/`
  (`rwa3-fix.diff`, `rwa3-test.diff`).

## 0. The defects (still open at a7ed491b)

- **rwb-1 (I).** `CreateModel::finish_first_address` (crates/refugium-view/src/create/first_address.rs:367-406) returns at line 392
  (`if outcome == FirstOutcome::Ended { return; }`) before it touches `m.late.first`. `FirstOutcome::Ended` is the outcome of a run
  whose node reply failed (first_address.rs:99-100, 177). So after a run that showed a ticked address, a retry whose RPC fails leaves
  the old `Ready` in `m.late.first`, and `first_address_view` (first_address.rs:434-436) still shows that address with Copy enabled
  (`v.copy_enabled = m.late.first_address`). Step 9 offers an address that the current lead check has not passed. The comment at
  first_address.rs:395-398 describes this behaviour as intended ("leaves a saved tick; that tick alone holds back neither step 9's
  address (an in-memory Ready shows it) ..."). The grading cited 393-397 and 436-437; at a7ed491b the comment is 395-398 and the
  view's Ready arm is 434-436.
- **rwa-3 (M).** `CreateModel::read_handback` (crates/refugium-view/src/create/sitting.rs:1003-1020) reads the hand-back with
  `std::fs::read(&path)` (sitting.rs:1013), with no bound, on the UI thread: from the "Read the hand-back" button, from "Read a
  hand-back from another file…", and from mr-gui's watch (crates/mr-gui/src/create_round/sitting.rs:594 `watch_tick`, which checks
  `is_file` at :626, then reads through the model at :821). A 1 GiB file at the hand-back path grows the process's peak resident
  memory by 1022 MiB (RED row below) before the parser refuses it.

## 1. Decisions (binding on the build)

| # | point | decision | why |
|---|---|---|---|
| D1 | rwb-1 fix shape | In `finish_first_address`, on `FirstOutcome::Ended` (after the generation, digest and wallet checks, which stay first), set `m.late.first = None`, then return. `m.late.first_address` (the tick) is not touched. | The grading's ruling ("on `Ended`, set `m.late.first = None` and keep the tick"). With `first` empty, `first_address_view` shows no address, no tick and Copy off (first_address.rs:429-431 returns the empty view), and `receive_wait_for` (first_address.rs:557-560) holds Receive until a run in memory ends `Ready` for this wallet: the rw#240 principle. |
| D2 | rwb-1 comment | The comment at first_address.rs:395-398 is replaced by two comments. Above the `Ended` test: "A run that ended with no reply drops the last run's result and keeps the tick: with no result in memory step 9 shows no address and no Copy, and `receive_wait_for` holds the Receive hand-outs until a run in memory has both branches agree (rw#240)." After it, the existing first sentence alone: "A run that ends on anything but both branches agreeing un-ticks step 9." DECIDED (author): the ruling asks for the rewrite; this text says what the code now does. | Ruling "Rewrite the comment at first_address.rs:393-397". |
| D3 | rwb-1 spec text | None. SPEC_ui_refugium_wallet.md:4325 (§8 step 9) already says "the on-screen text and Copy unlock only then". | Ruling: "No spec text". |
| D4 | rwb-1 what the holder sees | After a failed retry, step 9 shows the button (as its gate decides) and no address, no tick and no Copy, as before any run. No new text. The job's failed reply shows where every node job's end shows today (`node.finish_job`, first_address.rs:376), unchanged. | D1; ruling. |
| D5 | rwa-3 cap | 1,048,576 bytes, a private `const HANDBACK_MAX_BYTES: u64 = 1_048_576` in create/sitting.rs. | Ruling "rwa-3 cap: 1 MiB (1,048,576 bytes)". |
| D6 | rwa-3 read | A private `fn read_capped(path: &Path) -> std::io::Result<Vec<u8>>` in create/sitting.rs replaces `std::fs::read(&path)` at sitting.rs:1013: `std::fs::metadata(path)` (it follows symbolic links); if that is not a regular file, `Err(io::Error::other("not a regular file"))`, before any open; then `File::open`; then `take(HANDBACK_MAX_BYTES + 1).read_to_end`; if more than `HANDBACK_MAX_BYTES` bytes came back, `Err(io::Error::other("file is larger than 1,048,576 bytes"))`. Every `Err` goes to the existing W2-HB-01 arm (sitting.rs:1015-1019), whose `<os error>` is `err.to_string()`. DECIDED (author): (a) the edge: a file of exactly 1,048,576 bytes is read and goes to the parser; 1,048,577 is refused. (b) The regular-file check reads the path's metadata before the open, not the opened file's: an open of a FIFO blocks until a writer opens it, so a check after the open would not stop that wait; and a check before the open gives a folder the same text on every platform, whatever an open of a folder does there (the refugium-view rows also run on CI's `windows` job; this author did not run Windows). A swap of the path between the check and the open is left (§9); the size bound holds regardless. | Ruling: "refused through W2_HB_01 with an io::Error naming the size (the tested triage fix)"; "a bounded read on an opened regular file" is the audit's and the mrc-2 ruling's shape. The audit asks for "a bounded read on an opened regular file"; the triage fix checked the opened file and refused at `>= 1 << 20` (a file of exactly 1 MiB refused); the repo's own capped read, `restore/lock_diag.rs:204-213` (`take(HOLDER_MAX_BYTES + 1)`, then `<= HOLDER_MAX_BYTES` kept), accepts the cap itself, and the mrc-2 ruling reads "through take(cap+1)". |
| D7 | rwa-3 texts | No new text id. W2-HB-01 ("The hand-back <path> could not be read (<os error>). If the sitting has not finished, finish it first.", SPEC_w2_mr_gui_sitting.md:666, create/texts.rs:940) is unchanged; its `<os error>` slot carries two new strings: `file is larger than 1,048,576 bytes` and `not a regular file`. DECIDED (author), logged for the wording review (§7). | The size string follows the OS-error form the slot already carries (lower case, no final full stop, like "No such file or directory (os error 2)") and names the size, as the ruling asks. "not a regular file" is the triage fix's text. |
| D8 | rwa-3 thread | The read stays on the UI thread. | Ruling: "Moving the read off the UI thread is not needed once the read is bounded." |
| D9 | What is not in this FIX | `prepare_check`'s reads (sitting.rs:860): a proposed FOLLOWUPS line (§8). DECIDED (author): outside the ruling, grade M. | The ruling names the hand-back read only. |

## 2. Spec delta (applied in the GREEN commit; no SPEC_ui_refugium_wallet.md change)

W2-HB-01 is specified in `design/SPEC_w2_mr_gui_sitting.md` (§W2-7 item 1 at :293-294, §W2-17 at :666), not in
`design/SPEC_ui_refugium_wallet.md`. So this FIX has no SPEC_ui hunk, and nothing in it rebases against FIX-rw-send-1205's SPEC_ui
edit (the grading's build-order note expected both to touch SPEC_ui; only FIX-rw-send does). The files this FIX's build touches
(§3, §11) are none of those the grading names for FIX-rw-send (send/, SPEC_ui, tests/send.rs, send/rate.rs). rwb-1 has
no spec text (D3).

1. SPEC_w2_mr_gui_sitting.md §W2-7 item 1 (:293-294). Old:

       1. the file cannot be read: W2-HB-01 (a missing file at the default path names the sitting
          as not finished);

   New:

       1. the file cannot be read: W2-HB-01 (a missing file at the default path names the sitting
          as not finished). Before any parse: a path that is not a regular file (a folder, a FIFO, a
          device) is W2-HB-01 with `<os error>` = `not a regular file`, checked before the file is
          opened; the read then takes at most 1,048,576 bytes, and a file longer than that is W2-HB-01
          with `<os error>` = `file is larger than 1,048,576 bytes`;

2. SPEC_w2_mr_gui_sitting.md §W2-21: a new row, inserted before the row `w2_handback_hot_parent_differs` (exact cells):

       | cx1205_rwa3_handback_cap_edge | §W2-7 | (1) a hand-back of 1,048,577 bytes (the example's hand-back, then newlines); (2) the same at 1,048,576 bytes (two empty lines in a row, which the parser refuses); (3) a folder chosen with "Read a hand-back from another file…"; (4) on Unix, a FIFO made with `mkfifo`, chosen the same way | (1) W2-HB-01 with `file is larger than 1,048,576 bytes`, nothing kept; (2) W2-HB-02 with the parser's line and reason (the read passed every byte on), nothing kept; (3) and (4) W2-HB-01 with `not a regular file`, nothing kept (the FIFO is never opened) |

3. SPEC_w2_mr_gui_sitting.md coverage paragraph (§W2-21). Old: `w2_brought_letter_record_clash, w2_networked_warns,
   w2_handback_hot_parent_differs. §W2-8:` New: `w2_brought_letter_record_clash, w2_networked_warns, w2_handback_hot_parent_differs,`
   newline `cx1205_rwa3_handback_cap_edge. §W2-8:`.

4. TRACE_w2_mr_gui_sitting.md: the same row as 2, with Phase `A` as its third cell, inserted after the row `w2_handback_refusals`;
   and in "Wiring rows", after the row `w2_wire_handback_reads, w2_wire_handback_missing, w2_wire_handback_other_file`:

       | rwa3_handback_read_is_bounded | §W2-7: "Read a hand-back from another file…" on a 1 GiB sparse file grows the process's peak resident memory by less than 64 MiB and shows W2-HB-01 with `file is larger than 1,048,576 bytes` |

   (The TRACE header's "the 48 rows" count is not touched; it was not maintained before this FIX.)

Checked: with exactly this delta applied to a7ed491b, `scripts/spec-gate-w2.sh design/SPEC_w2_mr_gui_sitting.md` prints
`spec-gate-w2: cites 58, quotes 22, symbols 28, file keys and flags 63, texts 80, trace rows 53, stops 12, build impact 20; 0 failure(s)`
(52 trace rows before).

Manual lockstep: none (no `mr` or `md-cli` flag or printed text changes).

## 3. Rows (tests carry these names exactly)

- `cx1205_rwb1_failed_retry_disables_copy` (refugium-view `tests/create_6_9.rs`, appended at the end; the triage's row from
  `/scratch/cache/triage2-rwb/tests-rwb123.diff` lines 1-41, unchanged). `preset_step9()`; run step 9 to `Ready` with the expected
  address; tick; Copy enabled (setup assert); a retry (`begin_first_address`, then `run_first_address` against
  `sc.clone()`, whose queued replies the first run used up (tests/support/c69.rs:277-279 queues one
  `getblockchaininfo` and two `deriveaddresses` replies), so the retry's call gets no reply and the run ends `Ended`); `finish_first_address`. Expected:
  `first_address_view(..).copy_enabled == false`. Covers D1, D4.
- `rwa3_handback_read_is_bounded` (mr-gui `tests/w2_sitting_wiring.rs`, appended; the triage's row from
  `/scratch/cache/triage2-rwa/rwa3-test.diff` with its last assert made exact). A 1 GiB sparse file (`set_len(1 << 30)`) chosen with
  "Read a hand-back from another file…" (`invoke_read_handback_other`); `VmHWM` from `/proc/self/status` before and after. Expected:
  peak RSS grows by less than 64 MiB; no hand-back notice; `handback_refusal` contains `(file is larger than 1,048,576 bytes)`.
  It reads Linux `/proc`; its module is `#![cfg(unix)]` (w2_sitting_wiring.rs:5), so CI's `windows` job does not build it, and
  no CI job runs macOS. Covers D5-D8 and the UI wiring.
- `cx1205_rwa3_handback_cap_edge` (refugium-view `tests/w2_sitting.rs`, appended; new). Fixture `example_at(EXPORT_T)`, `exported`.
  (1) `HANDBACK_FIXTURE` padded with `\n` to 1,048,577 bytes at the hand-back path: `read_handback(None)` ==
  `Refused(W2_HB_01` with `<path>` = the path and `<os error>` = `file is larger than 1,048,576 bytes`), nothing kept. (2) padded to
  1,048,576 bytes: `Refused(W2_HB_02` with `handback::parse(&bytes)`'s line and reason), nothing kept. (3) a fresh export, a folder
  `a-folder` in its temp dir chosen (`read_handback(Some(&folder))`): `Refused(W2_HB_01` with `not a regular file`), nothing kept.
  (4) `#[cfg(unix)]`: `mkfifo <tempdir>/a-fifo` (`std::process::Command`; found in the nix shell in the green2 run below, and CI's Linux job runs nextest in that shell, ci.yml:258),
  chosen the same way: the same refusal, nothing kept, and the call returns (no writer ever opens the FIFO). Covers D6 (a), (b)
  and D7's two strings.

## 4. RED rows (run on a7ed491b, the rows above added as a scratch change; then the scratch fix of §1; both removed)

Commands (from the worktree root; `run.sh` is
`env -u DISPLAY -u WAYLAND_DISPLAY CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only build-at-const-path nix develop .# -c cargo nextest run --locked --no-fail-fast --build-jobs 6 -j 6 "$@"`
after `. ~/bin/jobserver-env`, with `$HOME/.cargo/bin` first in PATH and `TMPDIR=/scratch/cache/tmp/cx1205-rw-create`):

    run.sh -E 'test(cx1205_rwb1_failed_retry_disables_copy) | test(cx1205_rwa3_handback_cap_edge) | test(/rwa3_handback_read_is_bounded$/)'

RED output (tests only, base code):

    FAIL [   0.020s] (1/3) refugium-view::w2_sitting cx1205_rwa3_handback_cap_edge
    thread 'cx1205_rwa3_handback_cap_edge' (29619) panicked at crates/refugium-view/tests/w2_sitting.rs:4724:5:
    FAIL [   0.065s] (2/3) refugium-view::create_6_9 cx1205_rwb1_failed_retry_disables_copy
    thread 'cx1205_rwb1_failed_retry_disables_copy' (29620) panicked at crates/refugium-view/tests/create_6_9.rs:2991:5:
    after a failed retry Copy must be off; address still shown: Some("tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n")
    FAIL [   1.512s] (3/3) mr-gui::gui_tests w2_sitting_wiring::rwa3_handback_read_is_bounded
    thread 'w2_sitting_wiring::rwa3_handback_read_is_bounded' (29622) panicked at crates/mr-gui/tests/w2_sitting_wiring.rs:2605:5:
    reading a 1 GiB file grew peak RSS by 1022 MiB
    Summary [   1.515s] 3 tests run: 0 passed, 3 failed, 2434 skipped
    FAIL [   0.020s] (1/3) refugium-view::w2_sitting cx1205_rwa3_handback_cap_edge
    FAIL [   0.065s] (2/3) refugium-view::create_6_9 cx1205_rwb1_failed_retry_disables_copy
    FAIL [   1.512s] (3/3) mr-gui::gui_tests w2_sitting_wiring::rwa3_handback_read_is_bounded
    exit 100

  `cx1205_rwa3_handback_cap_edge` after leg (2) was re-pinned (red2.log, the same command filtered to that row):

    thread 'cx1205_rwa3_handback_cap_edge' (449) panicked at crates/refugium-view/tests/w2_sitting.rs:4724:5:
    left: Refused("The hand-back <tmp>/refugium-handback-2290d2c2.txt is not a hand-back mr-sitting wrote: line 35: not this file's text: two empty lines in a row.")
    right: Refused("The hand-back <tmp>/refugium-handback-2290d2c2.txt could not be read (file is larger than 1,048,576 bytes). If the sitting has not finished, finish it first.")
    Summary [   0.020s] 1 test run: 0 passed, 1 failed, 2436 skipped
    exit 100

  Each fails for the stated reason: rwb-1 keeps the old address copyable; rwa-3 reads the whole 1 GiB; a file over the cap reaches
  the parser. Leg (3) is not reached on the base (leg (1) fails first).

Scratch GREEN (the §1 fix applied: `m.late.first = None` on `Ended`, and `read_capped` at sitting.rs:1013), whole workspace:

    run.sh --workspace --all-targets      (PATH also has /scratch/cache/fakebin first, as CI's stub terminal)

    PASS [   0.364s] ( 811/2415) mr-gui::gui_tests w2_sitting_wiring::rwa3_handback_read_is_bounded
    PASS [   0.167s] (1105/2415) refugium-view::create_6_9 codex_rw_change_unverified_reopened_tick_holds_receive_until_change_check
    PASS [   0.111s] (1111/2415) refugium-view::create_6_9 cx1205_rwb1_failed_retry_disables_copy
    PASS [   0.218s] (1113/2415) refugium-view::create_6_9 rw241_i1_one_checked_wallet_releases_the_whole_card
    PASS [   0.028s] (2262/2415) refugium-view::w2_sitting cx1205_rwa3_handback_cap_edge
    PASS [   0.005s] (2293/2415) refugium-view::w2_sitting w2_handback_refusals
    PASS [   0.009s] (2324/2415) refugium-view::w2_sitting w2_texts_unique
    Summary [ 254.308s] 2415 tests run: 2415 passed (2 slow), 22 skipped
    exit 0

  That run had a first form of D6 (the regular-file check on the opened file, and no leg (4)). D6 then moved the check before
  the open and leg (4) was added; re-run on the whole changed set (green2.log):

      run.sh -E 'binary(w2_sitting) | binary(create_6_9) | test(/rwa3_handback_read_is_bounded$/)'

      PASS [   0.267s] ( 16/177) mr-gui::gui_tests w2_sitting_wiring::rwa3_handback_read_is_bounded
      PASS [   0.105s] ( 64/177) refugium-view::create_6_9 cx1205_rwb1_failed_retry_disables_copy
      PASS [   0.044s] ( 78/177) refugium-view::w2_sitting cx1205_rwa3_handback_cap_edge
      Summary [   1.293s] 177 tests run: 177 passed, 2260 skipped
      exit 0

  Not run: leg (4) against the first form of D6 (an open before the check would wait for a FIFO writer, and the repo sets no
  nextest `slow-timeout` termination (no `.config/nextest.toml`), so that run would not end by itself).

  Logs: `/scratch/cache/cx1205-rw-create/{red,red2,green,green2}.log`; the whole scratch change (rows, fix, spec delta) is
  `/scratch/cache/cx1205-rw-create/all-scratch.diff`.

## 5. Tests that change

None of the existing tests changes. The scratch GREEN ran the whole workspace (2415 tests, 0 failed) with the fix and the
spec delta applied, including all create_6_9 rows (the grading's floor: the triage ran all 69 under the same rwb-1 fix), every
w2_sitting and mr-gui `gui_tests` row, and `w2_texts_unique` (W2-HB-01's text is unchanged).

New, appended (no existing line moves):
- crates/refugium-view/tests/create_6_9.rs, after the last test (`rw241_i1_one_checked_wallet_releases_the_whole_card`, ends :2963):
  `cx1205_rwb1_failed_retry_disables_copy`.
- crates/refugium-view/tests/w2_sitting.rs, at the end of the file: `cx1205_rwa3_handback_cap_edge`.
- crates/mr-gui/tests/w2_sitting_wiring.rs, after the last test (`walk1205_p3_guide_legend_names_each_token_and_no_name_reaches_the_plan`,
  ends :2583): the helper `peak_rss_kib` and `rwa3_handback_read_is_bounded`.

Comments that change: first_address.rs:395-398 (D2).

## 6. Coverage map (ruling sentence -> row)

- rwb-1 "on `Ended`, set `m.late.first = None`" (D1, D4) -> `cx1205_rwb1_failed_retry_disables_copy`.
- rwb-1 "keep the tick" and "the rw#240 Receive gate ... then holds Receive" -> `codex_rw_change_unverified_reopened_tick_holds_receive_until_change_check`
  and `rw241_i1_one_checked_wallet_releases_the_whole_card` (create_6_9.rs, unchanged, still pass under the fix).
- rwa-3 "1 MiB (1,048,576 bytes), refused through W2_HB_01 with an io::Error naming the size" (D5-D7) ->
  `cx1205_rwa3_handback_cap_edge` (1), (2); `rwa3_handback_read_is_bounded`.
- §2 item 1 "a path that is not a regular file ... checked before the file is opened" (D6) -> `cx1205_rwa3_handback_cap_edge` (3), (4).
- §2 item 1 "a missing file at the default path" (unchanged) -> `w2_handback_refusals` (1), unchanged.

## 7. Wording review

Proposed rows for mnemonic-refugium `design/WORDING_REVIEW.md` (direct push after the PR merges; not in this PR):

- **W2-HB-01 `<os error>` = `file is larger than 1,048,576 bytes`** (mr-gui "The sitting" hand-back refusal line, a hand-back file
  over the 1 MiB read cap; text decided by the FIX author under the grading's rwa-3 ruling; source: refugium-wallet
  design/FIX_cx1205_rw_create.md D7; status: settled when Brian tests). Shown whole: "The hand-back <path> could not be read (file is
  larger than 1,048,576 bytes). If the sitting has not finished, finish it first."
- **W2-HB-01 `<os error>` = `not a regular file`** (same line, a chosen path that is a folder, a FIFO or a device; text from the triage fix,
  kept by the FIX author; source as above; status: settled when Brian tests).

## 8. FOLLOWUPS (proposed in the builder's report, direct-pushed after the PR merges; none in the PR)

Linted: `followups-lint.py` exit 0 on this line; a planted `grade=X` is refused.

    - [cx1205-rwa3-check-read-unbounded] status=open grade=M kind=input owner=none filed=2026-12-05 src=design/FIX_cx1205_rw_create.md repo=rw :: prepare_check (refugium-view create/sitting.rs:860@a7ed491b, the "Check this plate" step) reads the plan and hand-back paths with unbounded std::fs::read to compare them with the draft's bytes; a huge file there stalls the UI thread like rwa-3; bound each read at the draft's length + 1 (a longer file is already "holds another file", no new text)

## 9. Not in this FIX

- `prepare_check`'s unbounded reads (sitting.rs:860): §8.
- A path swapped for a FIFO between D6's metadata check and the open (needs a local process racing the holder's click; the
  read then waits as it does today). The size bound holds in every case.
- Moving the read off the UI thread (D8).
- The other Codex audit 12-05 items (FIX-rw-send-1205, FIX-rw-saveload-1205, FIX-rw-readback-1205).

## 10. Review class

B (funds path). `review-class.sh` classes every `crates/refugium-view/src/create/` path B; both production files of the build
(`create/first_address.rs`, `create/sitting.rs`) are there. The grading's class is B. rwb-1 is the receive-address path: an address
the lead check has not passed must not be copyable.

Run on the scratch change committed temporarily on a7ed491b (then reset), `review-class.sh <wt> a7ed491b`:

    B funds path (2 files):
      crates/refugium-view/src/create/first_address.rs
      crates/refugium-view/src/create/sitting.rs
    D tests/docs/evidence (5 files):
      crates/mr-gui/tests/w2_sitting_wiring.rs
      crates/refugium-view/tests/create_6_9.rs
      crates/refugium-view/tests/w2_sitting.rs
      design/SPEC_w2_mr_gui_sitting.md
      design/TRACE_w2_mr_gui_sitting.md
    ---
    REVIEW: s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors.

## 11. Build order and base

- Base `main` at a7ed491b. The four rw FIXes touch disjoint code. FIX-rw-send-1205 merges first (funds path); this FIX touches none
  of the files the grading names for it (§2), so the second to merge rebases with no spec hunk to redo.
- Steps: (1) RED commit: the three rows of §3, each seen failing as §4 shows. (2) GREEN commit: D1-D2 in first_address.rs, D5-D7
  in sitting.rs (keep `read_capped` and the const above `#[cfg(test)] mod tests` so clippy's `items_after_test_module` stays
  quiet), §2's spec and TRACE delta.

## 12. Gate

The builder runs, once each, to a file, and greps it:
- `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 --workspace --all-targets --no-fail-fast` under
  `env -u DISPLAY -u WAYLAND_DISPLAY`, `/scratch/cache/fakebin` first in PATH: every §3 row passes and nothing else fails.
- `nix develop .# -c cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo fmt --check`.
- `scripts/spec-gate-w2.sh design/SPEC_w2_mr_gui_sitting.md` and its `--self-test`: 0 failure(s), trace rows 53.
- CI green on the PR head.

Not covered by this gate: a device chosen in the picker (leg (4) covers a FIFO, on Unix); a FIFO swapped in after the check (§9); a hand-back on a network file system; macOS and Windows
(`rwa3_handback_read_is_bounded` reads Linux `/proc`).
