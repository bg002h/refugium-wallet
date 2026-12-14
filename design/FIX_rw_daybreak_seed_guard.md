# FIX_rw_daybreak_seed_guard: numbered and `|`-separated seed words pass the field guard (RW-15, rw-5)

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14. Brief: coordinator `briefs/author-fix-rw-daybreak-1214.md`, PR plan row 9.
- Track: small fix (one item, no flag, command or holder text added). Review class **B** (computed below; the grade's B).
- Base: refugium-wallet origin/main `3553f47d` (Merge #319). Line numbers below are from that commit.
- Sources (decided, not reopened): coordinator `agent-reports/grade-daybreak-rw-1214.md` (RW-15 row of "Final grades",
  PR plan row 9, named change R15a, SECRET lines); `agent-reports/triage-daybreak-rw-b-1214.md` (RW-15 row, note 4).
- Code source: the current layer `rw-current.patch` (sha256 `4045bb3d5e29ea6e6954a29dcbf8ac3569caea860fe30aa5dd05b72b0b152bb9`)
  in `/scratch/code/codex-tmp/daybreak-2026-12-13/integration-2026-12-14/delivery/patches/`, called P below. Its hunks are
  taken as is; the grade departs from P only by adding row R2 (R15a).
- Branch: `fix/rw-daybreak-seed-guard`. No file under the mr helper pathspec changes, so no helper re-pin.

## 1. The item

| id | grade | FOLLOWUPS | what changes |
|---|---|---|---|
| RW-15 | M, SECRET (listed; blocks nothing) | `rw-seed-guard-rarer-numbering` (rw FOLLOWUPS line 9279; secret-criticals.md:665) and `rw-only-list-words-numbering-merge` (secret-criticals.md:865), both closed by this PR | The seed rule (`field_guard::check`, field_guard.rs:145) and the Enter-time list-words rule for public-record fields (`only_list_words`, field_guard.rs:206) split words the same new way: at whitespace, then at `,` `;` `:` `=` `|`, then skip a list number at the start of each word. |

## 2. What the holder sees

No new or changed text. The refusal texts stay as they are on main: the seed rule's text in an ordinary field, the
public-record refusal (`public_record_refusal_text()`, the seed-backup line then the rule's text) in Restore's scan field and
steps 2 to 4. What changes is which input is refused and cleared (and the clipboard cleared after a paste):

| # | input | main (3553f47d) | after this fix |
|---|---|---|---|
| 1 | 6 list words numbered `(1) w`, `[1] w`, `#1 w`, `1- w`, `1 - w`, unspaced `1.w,2.w,...`, or `w\|w\|...` (6 words), any field | taken (`1 - w` at Enter in a public-record field: already refused) | refused and cleared |
| 2 | a public-record field, at Enter, holding only list words in those layouts under 6 words (`1.bacon,2.flag,3.gas`, `(1) bacon`, `bacon\|flag\|gas`, `(1) bacon (2) flag (3) gas`) | taken (submitted) | refused and cleared |
| 3 | the same row 2 values typed without Enter | kept | kept (unchanged: under 6 words) |
| 4 | `bacon\|flag\|gas\|slice\|summer` (5 words), `bacon flag gas @3 - slice summer they`, `bacon flag gas 3 - - slice summer they` | taken | taken (unchanged) |
| 5 | every layout of `seed_rule_list_layouts_refused` (mr_panel.rs:524-575), refused or taken | as there | unchanged (that row passes on GREEN) |
| 6 | non-seed text whose BIP-39 words were kept apart only by a digit-dash compound or an unspaced `\|`, now a run of 6 (`buy 2-door car, 4-wheel drive, 1-hour trip`; `home\|office\|travel\|family\|bonus\|gift`), any field | taken | refused and cleared (the seed rule's text; fails closed; accepted with the settled splitter) |

## 3. Spec delta (SPEC_ui_refugium_wallet.md §4.6.1, "No other field takes a seed", lines 3099-3101)

P's hunk `@@ -3098,8 +3098,11 @@` (P lines 2142-2155), as is. The sentence from "refuses and clears text holding a run of
6 or more BIP-39 words (words split at spaces, ..." to "...whatever the checksum, and clears the clipboard after a paste." becomes,
exactly:

> refuses and clears text holding a run of 6 or more BIP-39 words or a word beginning
> with `ms1`, whatever the checksum, and clears the clipboard after a paste.
> Split words at whitespace and then at `,` `;` `:` `=` `|`. Skip list numbers at the start
> of each word, including `1.`, `2)`, `3:`, `(4)`, `[5]`, `#6`, `7-` and `8 -`. Ignore punctuation
> around a word. Standalone punctuation outside these markers breaks a run. Its text says what

P's other two SPEC hunks (lines 1771 and 1841, checks-table row 1, rows R3 and R8) belong to rw-3 (RW-18, RW-20); do not take them.

## 4. Code (GREEN)

`crates/refugium-view/src/field_guard.rs`: P's whole hunk for that file (P lines 1234-1315), as is. It changes the module doc
(lines 5-12: the split list gains `|`; the list-number sentence names `(1)`, `[2]`, `#3`, `4-`, `5 -`), `check` (a spaced `N -`
marker's dash is skipped; pieces split at `,` `;` `:` `=` `|`, and `after_list_number` runs on each part), `only_list_words` (the
same split as `check`: this closes `rw-only-list-words-numbering-merge`) and `after_list_number` (it skips `(N)`, `[N]`, `#N`,
`N.`, `N)`, `N-` and a bare `N`; `@3` and digits inside other words stay). `field_guard::check`'s public signature is unchanged.

## 5. Rows

| row | file | source | RED on 3553f47d (expected, measured) | GREEN |
|---|---|---|---|---|
| R1 `seed_rule_numbered_lists_and_pipe_delimiters` | crates/refugium-view/tests/mr_panel.rs, after `mr_panel_mono_substitutes` | P lines 1669-1697 (P's whole mr_panel.rs diff), as is | FAIL: `panicked at crates/refugium-view/tests/mr_panel.rs:531:9:` with message `(1) bacon (2) flag (3) gas (4) slice (5) summer (6) they` | PASS |
| R2 `wedge_seed::public_scan_refuses_numbered_and_piped_words_at_enter` (R15a) | crates/mr-gui/tests/wedge_seed.rs, after `public_scan_refuses_words_one_per_line_at_enter` | block `fix-R-r15a` below | FAIL: `panicked at crates/mr-gui/tests/wedge_seed.rs:351:5:` with `taken at Enter: ["1.bacon,2.flag,3.gas", "(1) bacon", "bacon\|flag\|gas", "(1) bacon (2) flag (3) gas"]` | PASS |
| R3 `restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard` (8 lines added to this existing row) | crates/mr-gui/tests/restore_behaviour.rs, after the `"the refused seed stays on the clipboard"` assert (line 1292) | P lines 509-527 (P's whole restore_behaviour.rs diff), as is | FAIL: `panicked at crates/mr-gui/tests/restore_behaviour.rs:1296:5:` left "Unrecognized public record. Scan an mr1, mk1, card digest, public seat-key line or mint-issued seat check." right "Private seed input refused. Use the offline sitting for seeds." | PASS |

R2 covers R15a's three values verbatim and adds `(1) bacon (2) flag (3) gas`, so both readings of "a 3-word public-record field
typed as ... `(1) bacon`" are covered. It types each value one key at a time, checks the value is kept before Enter (table row
3), presses Enter, and records the value as taken if Enter submitted it, left text in the field, or showed no public-record
refusal; it resets the field between values and asserts none was taken.

```diff fix-R-r15a
diff --git a/crates/mr-gui/tests/wedge_seed.rs b/crates/mr-gui/tests/wedge_seed.rs
index d0e8b818..d90e7bae 100644
--- a/crates/mr-gui/tests/wedge_seed.rs
+++ b/crates/mr-gui/tests/wedge_seed.rs
@@ -322,6 +322,35 @@ fn public_scan_refuses_words_one_per_line_at_enter() {
     assert_eq!(w.get_accepted_text(), "mr1qqqq|");
 }
 
+/// RW-15 R15a (grade-daybreak-rw-1214): at Enter, a public-record field of
+/// list words only is refused whatever list numbers or `|` separate them; the
+/// same words typed without Enter stay (fewer than 6 words).
+#[test]
+fn public_scan_refuses_numbered_and_piped_words_at_enter() {
+    let msg = public_message();
+    let w = window(true);
+    let mut taken = Vec::new();
+    for s in [
+        "1.bacon,2.flag,3.gas",
+        "(1) bacon",
+        "bacon|flag|gas",
+        "(1) bacon (2) flag (3) gas",
+    ] {
+        type_all(&w, s);
+        assert_eq!(w.get_field_text(), s, "{s}: typed, no Enter");
+        let before = w.get_accepted_count();
+        enter(&w);
+        if w.get_accepted_count() != before
+            || !w.get_field_text().is_empty()
+            || !has_label(&w, &msg)
+        {
+            taken.push(s);
+        }
+        reset(&w);
+    }
+    assert!(taken.is_empty(), "taken at Enter: {taken:?}");
+}
+
 /// s1 I-3 (option a): Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y do nothing in a
 /// guarded field, so a refusal's stale undo item is never reached.
 #[test]
```

Tests that change: `restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard` gains 8 lines (R3: the public-kit paste of `1.bacon,2.flag,3.gas,4.slice,5.summer,6.they` is refused and the clipboard cleared); no other. Every existing row in refugium-view and in mr-gui's `wedge_seed::` and `restore_behaviour::` passes on
the GREEN tree (section 6).

Commits: RED = R1, R2 and R3; GREEN = section 4 and section 3.

## 6. Commands (each run by the author on 3553f47d; rcs measured)

Environment for every cargo line: coordinator `briefs/cargo-env-standard-1124.md` (jobserver prefix, `build-at-const-path`,
`TMPDIR` on /scratch/cache), from the worktree root. `X` is your own work dir (the author's extracts are in /scratch/cache/fix-rw-daybreak-seed-guard/work, read only).

1. `sha256sum <P>` prints `4045bb3d5e29ea6e6954a29dcbf8ac3569caea860fe30aa5dd05b72b0b152bb9`. rc 0.
2. Extract: `sed -n 1234,1315p <P> > $X/fg.patch`; `sed -n 1669,1697p <P> > $X/mp.patch`; `sed -n 509,527p <P> > $X/rb.patch`; `{ sed -n 2116,2119p <P>; sed -n 2142,2155p <P>; } > $X/spec.patch`; ``awk '/^```diff fix-R-r15a/{f=1;next} /^```/{f=0} f' design/FIX_rw_daybreak_seed_guard.md > $X/wedge.patch``.
   `git apply --check` on each of the five at 3553f47d: rc 0, 0, 0, 0, 0.
3. RED (after `git apply $X/mp.patch $X/wedge.patch $X/rb.patch`): `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6
   --no-fail-fast -p refugium-view -p mr-gui --test mr_panel --test gui_tests -E 'test(=seed_rule_numbered_lists_and_pipe_delimiters)
   | test(=wedge_seed::public_scan_refuses_numbered_and_piped_words_at_enter) | test(=restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard)'`: rc 100, 3 tests run: 0 passed, 3 failed, all three with section 5's output.
4. GREEN (after also `git apply $X/fg.patch $X/spec.patch`): `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6
   --no-fail-fast -p refugium-view -p mr-gui -E 'package(refugium-view) | test(/^wedge_seed::/) | test(/^restore_behaviour::/)'`:
   rc 0, `1496 tests run: 1496 passed, 864 skipped`, R1, R2 and R3 PASS.
5. `nix develop .# -c cargo fmt --all --check` on the GREEN tree: rc 0. Clippy was not run by the author (the gate runs it).
6. Build gate (the builder, on the GREEN head; not run by the author): `coordinator/scripts/build-gate.sh <worktree> origin/main
   --rows 'test(=seed_rule_numbered_lists_and_pipe_delimiters) | test(=wedge_seed::public_scan_refuses_numbered_and_piped_words_at_enter) | test(=restore_behaviour::cx1205_rwa4_public_paste_seed_clears_clipboard)'
   --rows-expect 3`, with the `[refugium-wallet]` section of `coordinator/scripts/build-gate.conf` (fmt, clippy, nextest, the
   extras including xvfb-tests, and mutation; `receipt = full`). Mutation on field_guard.rs is the s2 lens the class B review uses.
7. Review class: a temporary commit of sections 3-5 on 3553f47d, `coordinator/scripts/review-class.sh <worktree> origin/main`:
   rc 0, `B funds path: crates/refugium-view/src/field_guard.rs`; `D: wedge_seed.rs, mr_panel.rs, restore_behaviour.rs, SPEC_ui_refugium_wallet.md`;
   REVIEW `s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors`. Reset after.

## 7. Journey CI (lessons 452, 460)

Holder-visible screens or texts added or changed: none (section 2). Behaviour change: section 2 rows 1 and 2 are refused.
Driver greps at 3553f47d over `scripts/offline-sitting-journey.py scripts/offline_sitting_gui.py scripts/visible_wallet_journey.py
scripts/recovery-drill.sh scripts/regtest.sh scripts/creator-sheet-drill.sh ci/regtest ci/fresh-recovery`:
- list markers before a word, `grep -rnE '(\([0-9]+\)|\[[0-9]+\]|#[0-9]+|[0-9]-|[0-9] - )[ ]?[a-z]{3,8}'`: 44 hits, all code,
  tarball names, report prose and `--seat-check <fp>:@N=sc:<hex groups>` fixture lines; no value of list words typed into a field.
- `|` between letters, `grep -rnE '[A-Za-z]\|[A-Za-z]'`: 34 hits, all regexes, usage strings and shell `case` arms.
- the guard's texts, `grep -rnE 'This looks like seed words|Private seed input refused|seed backup'`: 1 hit,
  offline-sitting-journey.py:144 (`Record the seed backup`, an mr-sitting title, not the guard).
Expected driver result: unchanged. The PR changes no mr `crates/` file and no launcher; no re-pin, no drill or fresh-recovery
run is owed beyond rw's own CI.

## 8. WORDING_REVIEW and toolkit manual

No new holder text, so no WORDING_REVIEW row. No `mr` or `md-cli` flag or printed text changes, so no toolkit manual lockstep.

## 9. Proposed FOLLOWUPS lines (listed here only; direct-pushed after the PR merges, `<merge-sha>` filled then)

    - [rw-seed-guard-rarer-numbering] status=closed@<merge-sha> grade=M kind=secret owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s1.md repo=rw :: Seed guard still passes rarer numbered layouts `(1) w`, `[1] w`, `#1 w`, `1- w`, `1 - w`, unspaced `1.w,2.w,...` and `w|w|...` (probe at 15fdfdfe); fails open, needs a holder pasting one of these less common layouts. (2026-12-14: fixed by rw-5, design/FIX_rw_daybreak_seed_guard.md)
    - [rw-only-list-words-numbering-merge] status=closed@<merge-sha> grade=N kind=secret owner=none filed=2026-12-14 src=agent-reports/triage-daybreak-rw-b-1214.md refs=rw-seed-guard-rarer-numbering repo=rw :: field_guard.rs only_list_words (rw#305) uses the old list-number split; when rw-seed-guard-rarer-numbering is fixed it must take the new splitter too, else the Enter-time word-list rule for a public-record field misses (1) w, 1.w,2.w and w|w layouts under 6 words. (2026-12-14: fixed by rw-5 with check's split, design/FIX_rw_daybreak_seed_guard.md)

The second id has no line on rw main at 3553f47d (its open line is the triage's proposal); if that open line was never pushed,
the closing line above is its first. Both are `kind=secret`: their rows 665 and 865 in coordinator `status/secret-criticals.md`
are closed by the coordinator with the same sha.

## 10. Not in this FIX

P's two other SPEC hunks (lines 1771 and 1841) belong to rw-3 (section 3).
