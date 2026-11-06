architect plan-r1: 55 edits, 18 FOLLOWUPS; gate RESULT: 0 failure(s)

# Architect rulings: S4 plan review r1 (refugium-wallet PR 70, head cdd2d0b)

Scratch: `/scratch/cache/arch-s4-plan-r1` (`base/` = `git archive HEAD` copy, git-inited, with
`origin/main` and `origin/design/w14s2-staging` fetched from the worktree).
Baseline on the unmodified copy: static gate `RESULT: 0 failure(s)`; `bash ci/code-docs-check.sh
origin/main` -> `code-docs check: ok (225 code files, 387 docs files, 24 listed as code)`.

## Working notes (appended as found)
- I-2 arithmetic (python3 datetime): 2028-01-01 00:00 UTC = 1830297600; 2026-09-01 + 457 d =
  2027-12-02. Tip times 1790976600 / 1790976601 / 1790982600 give 39321000 / 39320999 / 39315000 s:
  spec accept / refuse / refuse, mutant (>= 39312000) accept / accept / accept.
- "Tip's time" is `mediantime` (refugium-view create/mod.rs:1854 `time: ... tip.mediantime`).
  Check 7 compares getblockchaininfo `time` with the Clock (refugium-node checks.rs:133), so the
  row's node reply must carry `time` = the row's clock and `mediantime` = the tip time.
- Reachability: with mediantime on the clock's own UTC day, step 3's floor (today + 457 d) leaves
  every acceptable date >= 456 d past the tip, so Mint's 455.1-day check can only fire when the
  tip time is later than the clock's day. The fixture therefore needs clock < tip time.
- `mnemonic convert` (0.106.0) bacon j=1 gives fp 9a6a2580, tpubDCCa6we...Tmkn, equal to
  create_round.rs SS1: the derivation is the existing one; the fingerprint is the master one.
- I-5 probe (mr 93643997, `probe/seats_n.py`): one refuge, seven people, Multisig paths of
  7,7,7,7,4 = 32 seats: with keys exit 0, keyless exit 1 "create needs a key for every seat";
  7,7,7,7,5 = 33 seats: exit 1 "mr: template: @32 is out of range: a card holds at most 32 keys,
  @0 … @31" with and without keys. Names "a<U+200B>b", "a<U+2028>b": mr accepts (keyless refusal
  only).
- Edited copy (`edited/`, edits applied by `probe/edits.py` + the TSV awk): checker 0 failures;
  static gate RESULT 0 failure(s) (spec gate `cites 24, W 16, U 12, mr rows 34, failures 0`, both
  new rows ok; 3 new records red proofs ok); code-docs-check ok (225 code files).
- `build` mode on the edited copy: RESULT 12 failure(s) (pin; 10 FILTER lines list 0; records
  file missing), and both list-count red proofs ok on the built `create_round` binary. Old
  pipeline (no `-T human`) on two built create_round names counts 0; with `-T human` it prints
  `refugium-view::create_round:` then `    create_page_heads`, `    create_step1_guided_presets`.
- I-1 check (base copy): pointer line after SPEC_ui line 4291 alone -> spec gate failures 15
  (15 `FAIL cite`); plus the printed perl shift (16 occurrences, 15 lines) -> `cites 24, W 16,
  U 12, mr rows 32, failures 0`.
- I-10 printed command -> `1 test run: 1 passed, 387 skipped`.
- I-8 printed commands on the edited copy (unmodified code): `REFUGIUM_UPDATE_GOLDENS=1 cargo
  nextest run --locked -p mr-gui --test screenshots -j 8` -> `3 tests run: 3 passed, 0 skipped`;
  `git status --short crates/mr-gui/tests/goldens` prints nothing; the rerun without the variable
  -> `3 tests run: 3 passed`. `wizard-create-mainnet` is step 1 wide (mr-gui src/wizard.rs:531,
  src/screenshot.rs:182), so it joins the expected re-blessed set.
- All 53 replacement anchors occur exactly once in HEAD (checked by script).
- Sequential replay check: the 55 edits of Appendix A, applied in that order as exact text
  replacements (each Old counted once at the moment of use) to a fresh `git archive cdd2d0b`, plus
  step T, give a tree `diff -r` identical to the gated copy `final/` (diff rc 0). Two moved bullets
  forced the order: their deletions (edits 5 and 6) come before their re-insertions. (Re-run with
  the PATH guard edit 52 added: the replay is again identical, `bash -n` ok.)
- Final copy: static gate `RESULT: 0 failure(s)` (checker `coverage: 301 units, every one
  mapped`, `10 FILTER lines cover the 47 rows`; spec gate self-test ok; records red proofs: `84
  derived records pass`, `one record changed fails`, `one record deleted fails`); code-docs
  `code-docs check: ok (225 code files, 387 docs files, 24 listed as code)`.

## Rulings

**Q1 (I-2): use the reviewer's tip values, and add a clock earlier than the tip.** Reachability
needs it: when the tip time falls on the clock's own UTC day, step 3's floor (today + 457 d)
leaves every date that step 3 accepts at least 456 d past the tip. Mint's check then cannot fire.
- Clock 1,788,264,000 (2026-09-01 12:00 UTC). Step 3's floor is then 2027-12-02.
- Path 2 is a Secondary heir path with Date 2028-01-01 = `after(1830297600)`.
- Node `time` = clock, so check 7 passes (checks.rs:133). The tip time is `mediantime`
  (create/mod.rs:1854).
- 1830297600 - 1790976600 = 39,321,000 s, which is 455 x 86,400 + 9,000. The spec's limit is
  455 d + 9,000 s.

| mediantime | gap (s) | spec | mutant `>= 455*86400` | mutant `>` |
|---|---|---|---|---|
| 1,790,976,600 | 39,321,000 | accept | accept | refuse |
| 1,790,976,601 | 39,320,999 | refuse | accept | refuse |
| 1,790,982,600 | 39,315,000 | refuse | accept | refuse |

Row 1 kills the `>` mutant. Rows 2 and 3 kill the 455-day one. The values were computed with
python3 datetime (notes above). The refusal text is the spec's verbatim text (edit at plan
lines 397-399).

**Q2 (I-4): ADD the check.** It is cheaper than deleting. The 84 records are derived, not
reviewed, and the derivation command is `mnemonic convert` 0.106.0, which matches create_round
SS1 (notes).
- `records()` in the gate runs `mnemonic convert` for 7 words x j = 0..11 and compares the
  records file.
- Two red proofs pass: one record changed, and one record deleted.
- Before S2 creates the file, `build` reports the missing file as a FAIL (counted in its 12).

**Q3 (I-5): spec erratum S4-E1, step 3 gate item 13, plus mr rows S4-M22 and S4-M22b.**
- Correct results and the fewest holder steps both point here. Without item 13, a request that
  passes items 1-12 has the holder type every key at step 4, and is then refused at Mint. That
  refusal names a step-3 remedy.
- Text: "This card needs <n> seats, and one card holds at most 32: put fewer people on one
  refuge's spending paths, or remove a person at step 2." (n = S4-8's seat count.) It shows at the
  top, like items 9-11 (edit 3).
- RED rows:
  - S4-M22 (33 seats, mr exit 1 `@32 is out of range`) proves mr's limit.
  - S4-M22b (32 seats, exit 0) proves the boundary.
  - s4_refuges_gate_order gains the item 13 legs (33 refused, 32 accepted). Its mutants are
    `>= 32` and a per-refuge sum.
- The mr rows run in the static gate. Their result is in the notes above (`mr rows 34, failures
  0`).
- Erratum handling (`ruling-needs-erratum`): the one-line Why is inline in item 13.
- Wording handling (`wording-review-deferred`): the wording is auto-approved and goes on the
  master list. FOLLOWUPS `s4-plan-r1-i5-gate13-wording` carries it. **The coordinator must append
  it to mnemonic-refugium `design/WORDING_REVIEW.md`**, which this worktree cannot edit.

## Reviewer fix wording (I-1, I-3, I-6..I-10)

- **I-1: not exact.** The reviewer's text inserts the pointer after SPEC_ui line 4291 and shifts
  nothing.
  - Run on the base copy, that insertion breaks 15 cites (`FAIL cite` x15).
  - The exact text (edit in the 249-255 block) does three things: it adds the pointer, it adds the
    printed perl shift (+2 for every cite past 4291: 16 occurrences on 15 lines), and it adds a
    re-point rule.
  - It requires spec gate `failures 0`. Run with the shift: `failures 0`.
- **I-3: line 76 is exact. The red proof was left open.** I wrote it.
  - `listed()` holds the reviewer's `-T human` pipeline, and line 76 calls it.
  - Two list-count proofs on the built `create_round` binary: two real names give `2 of 2`;
    adding `no_such_test_s4` gives 1, so the proof fails as it should.
  - Plan lines 468-471 describe both.
  - Run: old pipeline 0, `-T human` 2, both proofs ok.
- **I-6: not exact as it stands.** Its `PLAN=...` prefix runs outside the devShell, which fails
  for the I-9 reason.
  - The exact text merges I-6 and I-9: `mkdir -p /scratch/cache/w14s2-s4-build-out && nix develop
    .# -c env PLAN=... scripts/plan-w14s2-s4-gate.sh green > .../gate.txt 2>&1`, then "Every gate
    mode in this plan runs in this form" (plan lines 85-87).
  - It was run with my output dir.
- **I-7: the FILTER lines and step counts are exact. The moves were not.** I used the reviewer's
  FILTER lines and counts verbatim. The reviewer left these open, and I wrote each one:
  - which bullet moves where: G1 -> G2/G5, G2 -> G3b, s4p_plane_card_parts -> G3c,
    s4p_inherited_texts -> G7;
  - the new Setup line of s4_remove_person_removes_paths;
  - the closing-table owners: r3-i4 G7, r3-i6 G3c, r3-i7 G3b;
  - the api::create leg of s4_refuge_name_refusals, which moves to s4_shapes_file.
  The checker gives `10 FILTER lines cover the 47 rows` and `coverage: 301 units`.
- **I-8: not exact.**
  - Its expected re-blessed set misses `wizard-create-mainnet`, which is drawn from step 1
    (wizard.rs:531, screenshot.rs:182). The exact text expects the 12 files of
    `wizard-create-mainnet` and `wizard-step1-*`, and any other file is a STOP.
  - Its printed commands were run on unmodified code: `3 tests run: 3 passed, 0 skipped`, git
    status empty; then without the variable, 3 passed.
- **I-9: not exact.** The wording I adopted is right, but run alone it fails. Moving `green` into
  the devShell while gate line 21 still puts `$HOME/.cargo/bin` first fails two steps:
  `FAIL existing gui tests` and `FAIL ci: nextest`. The mr-gui test binaries cannot load
  libfontconfig (notes).
  - Edit 52 is the exact fix: `[ -n "${IN_NIX_SHELL:-}" ] || export PATH=...`, which keeps the
    devShell's own 1.92.0 cargo.
  - Edit 53, the header, and plan line 85 (edit 39) say the same.
  - Proof: with the guard and a fresh target, the six existing gui tests give `6 tests run: 6
    passed`. Without the guard they fail with the libfontconfig error.
  - Plan lines 454-458 end with `<mode>` and give the build RED count of `12`.
- **I-10: exact.** It was adopted as the reviewer wrote it, with its command. Run on the edited
  copy: `1 test run: 1 passed, 387 skipped`.
  - Consequence: FOLLOWUPS line 2016 (s4-build-spec-ui-8-3) is rewritten. It names
    `create_round::create_texts_are_the_specs` and the I-1 cite shift.

## Files a gate grep may hit
- design/PLAN_w14s2_s4.md
- design/SPEC_w14s2_s4_create.md
- design/PLAN_w14s2_s4-coverage.tsv
- design/FOLLOWUPS.md
- scripts/plan-w14s2-s4-gate.sh
- scripts/plan-w14s2-s4-check.py
- scripts/s4-spec-gate.sh
- design/SPEC_ui_refugium_wallet.md (the G9/I-1 cites)
- Cargo.toml and Cargo.lock (the pin)
- crates/refugium-view/tests/support/menu_records.rs (records)
- crates/refugium-view/tests/create_menu.rs and create_round.rs (list proofs and FILTERs)
- crates/mr-gui/tests/goldens/
- the toolkit manual `docs/manual/src/40-cli-reference/45-mr.md` (G9)

## Notes for the coordinator
- The report is over 150 lines only because of Appendix A (the word-for-word edits).
- The green capture (I-6/I-9 printed form) was run with two changes: its output dir is
  `/scratch/cache/arch-s4-plan-r1/build-out2` (scratch rule), and TMPBASE is my scratch dir.
  - Result after edit 52: `RESULT: 23 failure(s)`.
  - Each failure is expected at the plan head, before the build:
    - E1-E11 not yet applied (11)
    - the mr-codec pin
    - 10 `filter G<x> lists 0 of <n>`
    - the records file missing
    - 10 `FAIL GREEN G<x>`
  - Every other check passes: `ok   6 existing view tests pass`, `ok   6 existing gui tests pass`,
    and every `ok   ci:` step (fmt, nextest, doc, clippy, clippy-windows, deny-self-test,
    codec-check and its self-test, unwrap-deny, run-decision-test, code-docs-check).
  - Both list-count proofs pass under the devShell's nextest 0.9.146.
- Papercut for the coordinator to log (my brief lets me edit only the report): "nix develop
  with `~/.cargo/bin` first links mr-gui tests that cannot load libfontconfig; cargo then reuses
  them inside nix too · guard the PATH on IN_NIX_SHELL and rebuild the target · refugium-wallet".
- No Critical or Important of my own. The ten Importants are the reviewer's, and these edits fold
  them.
- Green capture (printed I-6/I-9 form, own output dir, TMPBASE mine) on `final/`: `RESULT: 25
  failure(s)`. Expected at the plan head: E1-E11 (11), pin, 10 `filter lists 0`, records missing,
  10 GREEN groups. NOT expected: `FAIL existing gui tests` and `FAIL ci: nextest`. Cause:
  mr-gui test binaries fail to load (`libfontconfig.so.1: cannot open shared object file`). They
  carry the nix interpreter (`/nix/store/...glibc-2.44-25/lib/ld-linux-x86-64.so.2`) and a RUNPATH
  of only `final/outputs/out/lib`. Gate line 22 puts `$HOME/.cargo/bin` (rustup cargo, nextest
  0.9.140) before the devShell's toolchain (`rust-minimal-1.92.0`, nextest 0.9.146). The reviewer's
  I-9 run covered only `static`, deny and clippy-windows inside nix, never a full `green`.
- PATH guard proof: the planted guard alone, reusing the target built by the mixed toolchain,
  still fails (cargo reuses the bad binaries). With a fresh target the devShell cargo links
  RUNPATH `.../fontconfig-2.18.3-lib/lib:.../freetype-2.14.3/lib:...`, and the six existing gui
  tests give `6 tests run: 6 passed, 240 skipped`. Static after the guard: `RESULT: 0
  failure(s)`; code-docs `ok (225 code files, 387 docs files, 24 listed as code)`.
## Appendix A: ordered edits

Apply in this order as exact text replacements (each Old occurs exactly once in the file at the moment it is applied; replayed this way on a `git archive` of cdd2d0b, plus step T, the result is byte-identical to the gated copy). The cdd2d0b line numbers are a guide only. Step T runs after edit 4.

### Edit 1: design/SPEC_w14s2_s4_create.md (cdd2d0b lines 1288-1288)

Old:
~~~~text
| s4_refuges_gate_order | S4-6: items 1 to 12 in order; item 10 at 17 seeds, with and without an emergency key; item 11 for the Everyday offer pressed twice ("Everyday 2 is the same as Everyday: …"), and not for those two refuges with slot tables none and classic; item 12 for a Decaying multisig of 10 people at the default keys (6, then 1) and of 8 people needing 8, then 1, and not for 9 people at the default; item 12 fires exactly where `mr create` prints "more than 4,096 spending paths", over one Decaying multisig of n = 2 to 12 people at every k0 and k1 and over two Decaying multisigs in one refuge |
~~~~
New:
~~~~text
| s4_refuges_gate_order | S4-6: items 1 to 13 in order; item 10 at 17 seeds, with and without an emergency key; item 11 for the Everyday offer pressed twice ("Everyday 2 is the same as Everyday: …"), and not for those two refuges with slot tables none and classic; item 12 for a Decaying multisig of 10 people at the default keys (6, then 1) and of 8 people needing 8, then 1, and not for 9 people at the default; item 12 fires exactly where `mr create` prints "more than 4,096 spending paths", over one Decaying multisig of n = 2 to 12 people at every k0 and k1 and over two Decaying multisigs in one refuge; item 13 for row S4-M22's refuge (33 seats) and not for row S4-M22b's (32 seats) |
~~~~

### Edit 2: design/SPEC_w14s2_s4_create.md (cdd2d0b lines 1240-1241)

Old:
~~~~text
err~ mr: the member has more than 4,096 spending paths
```
~~~~
New:
~~~~text
err~ mr: the member has more than 4,096 spending paths
```

```mr-row S4-M22 33 seats in one refuge (seven people on Multisig paths of 7, 7, 7, 7 and 5): refused by mr's 32-key limit, which S4-6 item 13 pre-empts at step 3
seats bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer
role creator=creator:B
role cosigner1=cosigner:F
role cosigner2=cosigner:G
role cosigner3=cosigner:M
role cosigner4=cosigner:N
role cosigner5=cosigner:O
role cosigner6=cosigner:P
keyless
shape
template wsh(or_i(multi(7,@0,@1,@2,@3,@4,@5,@6),or_i(and_v(v:multi(6,@7,@8,@9,@10,@11,@12,@13),older(4320)),or_i(and_v(v:multi(5,@14,@15,@16,@17,@18,@19,@20),older(13140)),or_i(and_v(v:multi(4,@21,@22,@23,@24,@25,@26,@27),older(26280)),and_v(v:multi(1,@28,@29,@30,@31,@32),older(52560)))))))
slots none
name Vault
exit 1
err~ mr: template: @32 is out of range: a card holds at most 32 keys
```

```mr-row S4-M22b the same with a last path of 4 people: 32 seats, which mint (S4-6 item 13 does not apply)
seats bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice
role creator=creator:B
role cosigner1=cosigner:F
role cosigner2=cosigner:G
role cosigner3=cosigner:M
role cosigner4=cosigner:N
role cosigner5=cosigner:O
role cosigner6=cosigner:P
shape
template wsh(or_i(multi(7,@0,@1,@2,@3,@4,@5,@6),or_i(and_v(v:multi(6,@7,@8,@9,@10,@11,@12,@13),older(4320)),or_i(and_v(v:multi(5,@14,@15,@16,@17,@18,@19,@20),older(13140)),or_i(and_v(v:multi(4,@21,@22,@23,@24,@25,@26,@27),older(26280)),and_v(v:multi(1,@28,@29,@30,@31),older(52560)))))))
slots none
name Vault
exit 0
```
~~~~

### Edit 3: design/SPEC_w14s2_s4_create.md (cdd2d0b lines 522-523)

Old:
~~~~text
Items 2 to 8 and 12 also show in amber under the item they name. Items 9, 10 and 11 show at the top
of the plane. Each is its own selectable block.
~~~~
New:
~~~~text
Items 2 to 8 and 12 also show in amber under the item they name. Items 9, 10, 11 and 13 show at the top
of the plane. Each is its own selectable block.
~~~~

### Edit 4: design/SPEC_w14s2_s4_create.md (cdd2d0b lines 520-520)

Old:
~~~~text
12. "<refuge name> has more ways to sign than mr can check (over 4,096 spending paths). Give its Decaying multisig fewer people or fewer keys at first, or use a Multisig instead." (the first refuge, in plane order, whose S4-8 template mr-codec's own work-limit test refuses: `mr_codec::cost::path_limit` (at crates/mr-codec/src/cost.rs@34e5a635:69 "pub fn path_limit") on the root of `mr_codec::walk::unit_walk` (at crates/mr-codec/src/walk.rs@34e5a635:256 "pub fn unit_walk") of the descriptor of `mr_codec::template::parse_template(<template>, Keys::Synthetic, <the session's network>)` (at crates/mr-codec/src/template.rs@34e5a635:261 "pub fn parse_template") returns `Error::TooManyPaths`; any other result leaves the refuge to Mint; no key is needed, so the holder sees it before step 4; row S4-M21)
~~~~
New:
~~~~text
12. "<refuge name> has more ways to sign than mr can check (over 4,096 spending paths). Give its Decaying multisig fewer people or fewer keys at first, or use a Multisig instead." (the first refuge, in plane order, whose S4-8 template mr-codec's own work-limit test refuses: `mr_codec::cost::path_limit` (at crates/mr-codec/src/cost.rs@34e5a635:69 "pub fn path_limit") on the root of `mr_codec::walk::unit_walk` (at crates/mr-codec/src/walk.rs@34e5a635:256 "pub fn unit_walk") of the descriptor of `mr_codec::template::parse_template(<template>, Keys::Synthetic, <the session's network>)` (at crates/mr-codec/src/template.rs@34e5a635:261 "pub fn parse_template") returns `Error::TooManyPaths`; any other result leaves the refuge to Mint; no key is needed, so the holder sees it before step 4; row S4-M21)
13. "This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person at step 2." (n is S4-8's seat count, over 32; mr refuses a 33rd seat with "@32 is out of range: a card holds at most 32 keys", rows S4-M22 and S4-M22b; erratum S4-E1, the architect's plan-r1 ruling on plan review r1 I-5. Why: without it a request that passes every other item asks for every key at step 4 and is then refused at Mint with a text whose remedy is at step 3)
~~~~

### Step T: design/PLAN_w14s2_s4-coverage.tsv (run from the repo root)

~~~~sh
awk -F'\t' -v OFS='\t' '$1 >= 521 { $1++; $2++ } { print } $1 == 520 && $2 == 520 { print 521, 521, "\"This card needs <n> seats, and one card holds", "s4_refuges_gate_order" }' design/PLAN_w14s2_s4-coverage.tsv > design/PLAN_w14s2_s4-coverage.tsv.new && mv design/PLAN_w14s2_s4-coverage.tsv.new design/PLAN_w14s2_s4-coverage.tsv
~~~~

### Edit 5: design/PLAN_w14s2_s4.md (cdd2d0b lines 387-390)

Old:
~~~~text
- `s4p_inherited_texts` (s4-spec-r3-i4). The cleared-keys notice says "at step 4" in both texts
  and shows at steps 1, 2, 3 until step 4 opens; Mint's gate reason "Mint waits for your answer
  about other cards (step 4)."; a change at steps 1 to 4 clears a Minted card and a code 1 or 2
  result. Mutant: "step 3" left in either text.
~~~~
New: nothing. Delete the old lines with their line ends.

### Edit 6: design/PLAN_w14s2_s4.md (cdd2d0b lines 302-306)

Old:
~~~~text
- `s4p_plane_card_parts` (S4-4 refuge card parts in order, "Add the first spending path"/"Add a
  spending path", "Remove refuge" spoken "Remove <refuge name>", W22 once, plane order, default
  names). Plan leg (s4-spec-r3-i6, owed-to-build): the default is the first of "<band>", "<band> 2",
  "<band> 3" no refuge is named; with Vault, Vault 2, Vault 3 and then Vault 2 removed, the next
  add is "Vault 2", not "Vault 4". Mutant: a counter of refuges ever added.
~~~~
New: nothing. Delete the old lines with their line ends.

### Edit 7: design/PLAN_w14s2_s4.md (cdd2d0b lines 468-471)

Old:
~~~~text
3. Red proofs: the checker on broken copies (a deleted coverage line, a wrong row name, a bad
   quote, a removed disposition) each exits 1 with its failure line.
4. Build state: `Cargo.lock` mr-codec is 93643997 or a descendant; `cargo nextest list` for each
   FILTER gives its count; the support records equal `mnemonic convert`; the manual grep.
~~~~
New:
~~~~text
3. Red proofs: the checker on broken copies (a deleted coverage line, a wrong row name, a bad
   quote, a removed disposition) each exits 1 with its failure line; the records check passes 84
   records derived with `mnemonic convert` and fails them with one record changed or one deleted.
4. Build state: `Cargo.lock` mr-codec is 93643997 or a descendant; `cargo nextest list -T human`
   for each FILTER gives its count (the count is shown on the built `create_round` binary: 2 of 2
   existing names, and 1 when one name is missing); the support records equal `mnemonic convert`;
   the manual grep.
~~~~

### Edit 8: design/PLAN_w14s2_s4.md (cdd2d0b lines 454-458)

Old:
~~~~text
`scripts/plan-w14s2-s4-gate.sh` (header lists its environment). Run it from the worktree root with
`PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md`
(the script names no docs file itself, so `ci/code-docs-check.sh` is not tripped by it).
Shown RED once on the unmodified spec head fb22bb90: `scripts/plan-w14s2-s4-gate.sh build` gives
11 failures (pin is d954848b; every FILTER lists 0 of its rows) while `static` gives 0. Modes: `static` (parts 1 to 3),
~~~~
New:
~~~~text
`scripts/plan-w14s2-s4-gate.sh` (header lists its environment). Run it from the worktree root inside
the devShell (cargo-deny and MinGW-w64 come only from it):
`nix develop .# -c env PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-w14s2-s4-gate.sh <mode>`
(the script names no docs file itself, so `ci/code-docs-check.sh` is not tripped by it).
Shown RED on this plan's head (pin d954848b, nothing built): `build` in that form gives
12 failures (the pin; every FILTER lists 0 of its rows; the support records file is missing)
while `static` gives 0.
~~~~

### Edit 9: design/PLAN_w14s2_s4.md (cdd2d0b lines 439-439)

Old:
~~~~text
| s4-spec-r3-i7 | GREEN G2 (`s4_remove_person_removes_paths`) |
~~~~
New:
~~~~text
| s4-spec-r3-i7 | GREEN G3b (`s4_remove_person_removes_paths`) |
~~~~

### Edit 10: design/PLAN_w14s2_s4.md (cdd2d0b lines 438-438)

Old:
~~~~text
| s4-spec-r3-i6 | GREEN G3a (`s4p_plane_card_parts`) |
~~~~
New:
~~~~text
| s4-spec-r3-i6 | GREEN G3c (`s4p_plane_card_parts`) |
~~~~

### Edit 11: design/PLAN_w14s2_s4.md (cdd2d0b lines 436-436)

Old:
~~~~text
| s4-spec-r3-i4 | GREEN G6 (`s4p_inherited_texts`) |
~~~~
New:
~~~~text
| s4-spec-r3-i4 | GREEN G7 (`s4p_inherited_texts`) |
~~~~

### Edit 12: design/PLAN_w14s2_s4.md (cdd2d0b lines 407-409)

Old:
~~~~text
- `s4p_mr_warnings_shown` (Warning C and the closing S4-9 paragraph: mr's warnings, including the
  W-LOUD line from row S4-M16 and the alone line from row S4-M10, show above the fold verbatim).
  Mutant: drops mr warnings for this entry.
~~~~
New:
~~~~text
- `s4p_mr_warnings_shown` (Warning C and the closing S4-9 paragraph: mr's warnings, including the
  W-LOUD line from row S4-M16 and the alone line from row S4-M10, show above the fold verbatim).
  Mutant: drops mr warnings for this entry.
- `s4p_inherited_texts` (s4-spec-r3-i4). The cleared-keys notice says "at step 4" in both texts
  and shows at steps 1, 2, 3 until step 4 opens; Mint's gate reason "Mint waits for your answer
  about other cards (step 4)."; a change at steps 1 to 4 clears a Minted card and a code 1 or 2
  result. Mutant: "step 3" left in either text.
~~~~

### Edit 13: design/PLAN_w14s2_s4.md (cdd2d0b lines 397-399)

Old:
~~~~text
- `s4_secondary_date_mint_refusal`. Under 39,321,000 s refused with its text; exactly 39,321,000
  accepted. Mutant: 455 x 86,400 = 39,312,000 s (a date 39,315,000 s ahead is refused by the spec
  and accepted by the mutant).
~~~~
New:
~~~~text
- `s4_secondary_date_mint_refusal`. Fixture (this row only): the clock is 1,788,264,000
  (2026-09-01 12:00:00 UTC), so step 3's Secondary heir Date field takes dates from 2027-12-02;
  one refuge "Vault": path 1 the Creator alone, path 2 a Secondary heir path for heir1 with Date
  2028-01-01, which step 3 accepts and S4-8 writes `after(1830297600)`; keys from the support
  records. Mint runs with the `Recorder` style fake at tip height 324,700, the node's
  `getblockchaininfo` `time` equal to the clock (check 7) and its `mediantime` (the tip's time)
  one of: 1,790,976,600 (39,321,000 s before the date): accepted, the fake gets one `create`
  call; 1,790,976,601 (39,320,999 s): refused before the call (the fake gets none) with "Spending
  path 2 of Vault: its date must be at least 455 days after the current block's time. Pick a
  later date at step 3."; 1,790,982,600 (39,315,000 s): refused the same way. Mutant: 455 x
  86,400 = 39,312,000 s (accepts 1,790,982,600); `>` for `>=` (refuses 1,790,976,600).
~~~~

### Edit 14: design/PLAN_w14s2_s4.md (cdd2d0b lines 372-378)

Old:
~~~~text
- `s4_refuges_gate_order`. As S4-12. Plan legs: (E7) a path with a refusing wait and a refusing
  Not before reports the wait; (E11) item 9 for the Creator row has no "or remove them at step 2";
  (s4-spec-r2-n3) item 5's Creator variant text; (s4-spec-r3-i8) item 7 names the first such heir
  in step 2 order when two heirs can spend alone; item 12 agrees with `api::create` over n = 2 to
  12 at every k0 and k1 (the check is the exact text "more than 4,096 spending paths") and for two
  Decaying multisigs in one refuge; item 11 not for slot tables none against classic. Mutant:
  limit `>= 4096`; item 10 off by one (16 seeds refused).
~~~~
New:
~~~~text
- `s4_refuges_gate_order`. As S4-12. Plan legs: (E7) a path with a refusing wait and a refusing
  Not before reports the wait; (E11) item 9 for the Creator row has no "or remove them at step 2";
  (s4-spec-r2-n3) item 5's Creator variant text; (s4-spec-r3-i8) item 7 names the first such heir
  in step 2 order when two heirs can spend alone; item 12 agrees with `api::create` over n = 2 to
  12 at every k0 and k1 (the check is the exact text "more than 4,096 spending paths") and for two
  Decaying multisigs in one refuge; item 11 not for slot tables none against classic; (erratum
  S4-E1) item 13 with n = 33 for row S4-M22's refuge (one refuge, the seven people in step 2 order
  on Multisig paths of 7, 7, 7, 7 and 5 people, built at step 3), shown at the top of the plane,
  and not for row S4-M22b's (the last path of 4 people, 32 seats), nor for two refuges each with
  row S4-M22b's first four paths, the second with path 2's wait 4,321 blocks (28 seats on the
  card, as a seed fills one seat across refuges). Mutant: limit `>= 4096`; item 10 off by one (16
  seeds refused); item 13 at `>= 32` seats; item 13 counting seats per refuge and adding them (56).
- `s4p_page_intros_and_statuses` (S4-2 intros, Step 5's "steps 1 to 4", step 4 no gate, statuses).
  Expect step 2 and 3 intro texts verbatim; step 5 intro reads "steps 1 to 4"; rail statuses:
  step 1 done with a card, step 2 done while the people gate passes, step 3 while the refuges gate
  passes. Mutant: statuses one step off.
~~~~

### Edit 15: design/PLAN_w14s2_s4.md (cdd2d0b lines 351-351)

Old:
~~~~text
- `s4_shapes_file`. Block text, delta lines per lock kind, classic. Mutant: both deltas always.
~~~~
New:
~~~~text
- `s4_shapes_file`. Block text, delta lines per lock kind, classic. Plan leg (E10, from
  `s4_refuge_name_refusals`): refuges named "a<U+200B>b" and "a<U+2028>b" each mint through
  `api::create` (mr accepts both names). Mutant: both deltas always.
~~~~

### Edit 16: design/PLAN_w14s2_s4.md (cdd2d0b lines 339-340)

Old:
~~~~text
- `s4_eight_refuges_cap`. The ninth refused with its reason once under the first band. Mutant:
  cap of 9 or the reason shown per offer.
~~~~
New:
~~~~text
- `s4_eight_refuges_cap`. The ninth refused with its reason once under the first band. Mutant:
  cap of 9 or the reason shown per offer.
- `s4p_plane_card_parts` (S4-4 refuge card parts in order, "Add the first spending path"/"Add a
  spending path", "Remove refuge" spoken "Remove <refuge name>", W22 once, plane order, default
  names). Plan leg (s4-spec-r3-i6, owed-to-build): the default is the first of "<band>", "<band> 2",
  "<band> 3" no refuge is named; with Vault, Vault 2, Vault 3 and then Vault 2 removed, the next
  add is "Vault 2", not "Vault 4". Mutant: a counter of refuges ever added.
~~~~

### Edit 17: design/PLAN_w14s2_s4.md (cdd2d0b lines 330-332)

Old:
~~~~text
- `s4p_editor_model` (editor parts in order, Keys steppers 1 to n and 2 to n then 1 to (first
  minus 1), lowering the first lowers the second, whole numbers with or without commas, Δ fixed,
  "To change who signs..." hint, Done, one editor open at a time). Mutant: stepper range 0 to n.
~~~~
New:
~~~~text
- `s4p_editor_model` (editor parts in order, Keys steppers 1 to n and 2 to n then 1 to (first
  minus 1), lowering the first lowers the second, whole numbers with or without commas, Δ fixed,
  "To change who signs..." hint, Done, one editor open at a time). Mutant: stepper range 0 to n.
- `s4_remove_person_removes_paths`. Setup: paths added with the G3b editor. Expect notice text, singular and plural,
  and leaving Executor as a row's only role removes its paths. Plan legs: n = 0 shows nothing;
  two removals in a row stack their notices in order, all cleared at the next change at step 3
  (s4-spec-r3-i7); n = 1 on the executor-only text reads "was removed", n = 2 "were removed" (E9).
  Mutant: shows the notice for n = 0; "were" for n = 1.
- `s4p_people_rows` (S4-3 page changes, A new Create starts with one Creator row, "Add a person"
  adds a row with no role, amber notices under rows for items 2, 4, 5, 6 (6 under the later row),
  a name change renames everywhere, any other role change keeps the paths). Mutant: a role change
  drops paths.
~~~~

### Edit 18: design/PLAN_w14s2_s4.md (cdd2d0b lines 298-301)

Old:
~~~~text
- `s4_refuge_name_refusals`. The five texts in order. Plan leg (E10): "a<U+0085>b" and "a\tb" give
  item 4; a name with an outer U+00A0 gives item 3 (not 4); "a<U+200B>b" and "a<U+2028>b" are
  accepted and both mint through `api::create` (mr accepts them); a 41-character name gives item 2.
  Mutant: `trim_matches(' ')` only (outer NBSP slips through) or `char::is_ascii_control` (U+0085 slips).
~~~~
New:
~~~~text
- `s4_refuge_name_refusals`. The five texts in order. Plan leg (E10): "a<U+0085>b" and "a\tb" give
  item 4; a name with an outer U+00A0 gives item 3 (not 4); "a<U+200B>b" and "a<U+2028>b" are
  accepted (that mr mints them is `s4_shapes_file`'s leg); a 41-character name gives item 2.
  Mutant: `trim_matches(' ')` only (outer NBSP slips through) or `char::is_ascii_control` (U+0085 slips).
~~~~

### Edit 19: design/PLAN_w14s2_s4.md (cdd2d0b lines 285-294)

Old:
~~~~text
- `s4_remove_person_removes_paths`. Setup: a model whose paths are inserted through the person-path store
  that G2 introduces (the G3b editor is not needed). Expect notice text, singular and plural,
  and leaving Executor as a row's only role removes its paths. Plan legs: n = 0 shows nothing;
  two removals in a row stack their notices in order, all cleared at the next change at step 3
  (s4-spec-r3-i7); n = 1 on the executor-only text reads "was removed", n = 2 "were removed" (E9).
  Mutant: shows the notice for n = 0; "were" for n = 1.
- `s4p_people_rows` (S4-3 page changes, A new Create starts with one Creator row, "Add a person"
  adds a row with no role, amber notices under rows for items 2, 4, 5, 6 (6 under the later row),
  a name change renames everywhere, any other role change keeps the paths). Mutant: a role change
  drops paths.
~~~~
New: nothing. Delete the old lines with their line ends.

### Edit 20: design/PLAN_w14s2_s4.md (cdd2d0b lines 282-284)

Old:
~~~~text
- `s4_role_ticks`. Four checkboxes; Co-signer, Heir and Executor together on one row; no
  "Executor: <row title>" pill on the row's own heir card; title fallback of the first role.
  Mutant: the pill offered for the row itself.
~~~~
New:
~~~~text
- `s4_role_ticks`. Four checkboxes; Co-signer, Heir and Executor together on one row; no
  "Executor: <row title>" pill on the row's own heir card; title fallback of the first role.
  Mutant: the pill offered for the row itself.
- `s4p_entry_and_step1_rules` (S4-1 "Picking it makes the setup's entry", "keeps each entry's
  inputs separately", "Pick a shape for this setup first." while no card is chosen, no Details).
  Setup: choose a preset, change a slot table, switch to Build my own, add a person, switch back.
  Expect: each entry's inputs are as left; the reason text shows with no card. Mutant: one shared
  state (the person or the slot table leaks across).
~~~~

### Edit 21: design/PLAN_w14s2_s4.md (cdd2d0b lines 267-275)

Old:
~~~~text
- `s4p_entry_and_step1_rules` (S4-1 "Picking it makes the setup's entry", "keeps each entry's
  inputs separately", "Pick a shape for this setup first." while no card is chosen, no Details).
  Setup: choose a preset, change a slot table, switch to Build my own, add a person, switch back.
  Expect: each entry's inputs are as left; the reason text shows with no card. Mutant: one shared
  state (the person or the slot table leaks across).
- `s4p_page_intros_and_statuses` (S4-2 intros, Step 5's "steps 1 to 4", step 4 no gate, statuses).
  Expect step 2 and 3 intro texts verbatim; step 5 intro reads "steps 1 to 4"; rail statuses:
  step 1 done with a card, step 2 done while the people gate passes, step 3 while the refuges gate
  passes. Mutant: statuses one step off.
~~~~
New: nothing. Delete the old lines with their line ends.

### Edit 22: design/PLAN_w14s2_s4.md (cdd2d0b lines 249-255)

Old:
~~~~text
Goldens `screenshots::screens_match_their_goldens_at_scale_1`, `screenshots::screens_match_their_goldens_at_scale_1_5` and `screenshots::screens_match_their_goldens_at_scale_2` change: RED is the test failing
on the unmodified Slint; GREEN re-blesses only the goldens the run shows differ (expected: the
`wizard-step1-*` screens), in a separate commit "goldens: step 1 fourth card", listing each file.
`wizard_texts::spec_texts_are_verbatim` is not on S4-12's list but reads SPEC_ui: the new
`PAGE_INTROS[0]` must be in SPEC_ui in the same GREEN, so G1's GREEN replaces SPEC_ui §8.3's
table row 1 intro with S4-1's text (S4-13 item 1, first half; the grep before is 1 hit of the old
text, after is 1 hit of the new). The pointer line is G9's.
~~~~
New:
~~~~text
Goldens `screenshots::screens_match_their_goldens_at_scale_1`, `screenshots::screens_match_their_goldens_at_scale_1_5` and `screenshots::screens_match_their_goldens_at_scale_2` change.
The goldens are not RED rows: they pass at RED G1 and fail at GREEN G1 once the step 1 card
changes. After GREEN G1, run `REFUGIUM_UPDATE_GOLDENS=1 cargo nextest run --locked -p mr-gui --test screenshots -j 8`,
then `git status --short crates/mr-gui/tests/goldens`. Commit only the files that command lists
in a separate commit "goldens: step 1 fourth card", listing each file. Expected: some or all of
the 12 files of `wizard-create-mainnet` and `wizard-step1-*` (step 1 is drawn there); any other
file listed is a STOP. Then run the same command without the variable; it must give `3 tests run: 3 passed`.
`create_round::create_texts_are_the_specs` (not `wizard_texts::spec_texts_are_verbatim`, which
never reads `PAGE_INTROS`) is not on S4-12's list but checks every `create::WALK2_SPEC` text
against SPEC_ui: the new `PAGE_INTROS[0]` must be in SPEC_ui in the same GREEN, and no new S4
constant is added to `WALK2_SPEC`, so G1's GREEN replaces SPEC_ui §8.3's
table row 1 intro with S4-1's text (S4-13 item 1, first half; the grep before is 1 hit of the old
text, after is 1 hit of the new), then runs `cargo nextest run --locked -p refugium-view -j 8 -E 'test(=create_texts_are_the_specs)'`,
which gives `1 test run: 1 passed`. The pointer line is G9's: G9's GREEN inserts, after SPEC_ui's
line `### 8.3 Create this round (draft 23, signet; node rules as draft 24)`, one blank line and the
line "The Build my own entry (step 1's fourth card) is specified in design/SPEC_w14s2_s4_create.md.",
and in the same commit runs `perl -pi -e 's{(design/SPEC_ui_refugium_wallet\.md:)(\d+)}{$1.($2 > 4291 ? $2 + 2 : $2)}ge' design/SPEC_w14s2_s4_create.md`
(4291 is that title's line; the 16 cites past it move by 2, anchors unchanged). Any GREEN that
moves a line a spec cite names (e.g. `crates/refugium-view/src/create/mod.rs:1006 "fn token"`)
re-points that cite in the same commit. Each such GREEN runs `scripts/s4-spec-gate.sh`, expecting
`failures 0`.
~~~~

### Edit 23: design/PLAN_w14s2_s4.md (cdd2d0b lines 232-232)

Old:
~~~~text
FILTER G7 view create_menu s4_secondary_date_mint_refusal s4_mint_leads_step_four s4_what_mint_makes s4_minted_who_can_spend s4p_who_is_who s4p_mr_warnings_shown
~~~~
New:
~~~~text
FILTER G7 view create_menu s4_secondary_date_mint_refusal s4_mint_leads_step_four s4_what_mint_makes s4_minted_who_can_spend s4p_who_is_who s4p_mr_warnings_shown s4p_inherited_texts
~~~~

### Edit 24: design/PLAN_w14s2_s4.md (cdd2d0b lines 231-231)

Old:
~~~~text
FILTER G6 view create_menu s4p_seat_blocks s4p_key_fields_after_change s4p_inherited_texts s4p_keyless_path_call
~~~~
New:
~~~~text
FILTER G6 view create_menu s4p_seat_blocks s4p_key_fields_after_change s4p_keyless_path_call
~~~~

### Edit 25: design/PLAN_w14s2_s4.md (cdd2d0b lines 230-230)

Old:
~~~~text
FILTER G5 view create_menu s4_dominated_path_warning s4p_domination_phases s4_short_heir_wait_warning s4_creator_never_spends_warning s4_refuges_gate_order
~~~~
New:
~~~~text
FILTER G5 view create_menu s4_dominated_path_warning s4p_domination_phases s4_short_heir_wait_warning s4_creator_never_spends_warning s4_refuges_gate_order s4p_page_intros_and_statuses
~~~~

### Edit 26: design/PLAN_w14s2_s4.md (cdd2d0b lines 228-228)

Old:
~~~~text
FILTER G3c view create_menu s4_plane_bands_and_offers s4_eight_refuges_cap
~~~~
New:
~~~~text
FILTER G3c view create_menu s4_plane_bands_and_offers s4_eight_refuges_cap s4p_plane_card_parts
~~~~

### Edit 27: design/PLAN_w14s2_s4.md (cdd2d0b lines 227-227)

Old:
~~~~text
FILTER G3b view create_menu s4_picker_type_gating s4_type_defaults s4_editor_field_refusals s4_days_encoding s4_unit_switch_empties_waits s4_path_summaries s4p_picker_parts s4p_editor_model
~~~~
New:
~~~~text
FILTER G3b view create_menu s4_picker_type_gating s4_type_defaults s4_editor_field_refusals s4_days_encoding s4_unit_switch_empties_waits s4_path_summaries s4p_picker_parts s4p_editor_model s4_remove_person_removes_paths s4p_people_rows
~~~~

### Edit 28: design/PLAN_w14s2_s4.md (cdd2d0b lines 226-226)

Old:
~~~~text
FILTER G3a view create_menu s4_refuge_name_refusals s4p_plane_card_parts
~~~~
New:
~~~~text
FILTER G3a view create_menu s4_refuge_name_refusals
~~~~

### Edit 29: design/PLAN_w14s2_s4.md (cdd2d0b lines 225-225)

Old:
~~~~text
FILTER G2 view create_menu s4_people_gate_order s4_role_ticks s4_remove_person_removes_paths s4p_people_rows
~~~~
New:
~~~~text
FILTER G2 view create_menu s4_people_gate_order s4_role_ticks s4p_entry_and_step1_rules
~~~~

### Edit 30: design/PLAN_w14s2_s4.md (cdd2d0b lines 224-224)

Old:
~~~~text
FILTER G1 view create_menu s4_build_my_own_card s4_rail_ten_steps s4_action_bar_texts s4p_entry_and_step1_rules s4p_page_intros_and_statuses
~~~~
New:
~~~~text
FILTER G1 view create_menu s4_build_my_own_card s4_rail_ten_steps s4_action_bar_texts
~~~~

### Edit 31: design/PLAN_w14s2_s4.md (cdd2d0b lines 207-207)

Old:
~~~~text
| `s4p_inherited_texts` | view | G6 |
~~~~
New:
~~~~text
| `s4p_inherited_texts` | view | G7 |
~~~~

### Edit 32: design/PLAN_w14s2_s4.md (cdd2d0b lines 183-183)

Old:
~~~~text
| `s4p_plane_card_parts` | view | G3a |
~~~~
New:
~~~~text
| `s4p_plane_card_parts` | view | G3c |
~~~~

### Edit 33: design/PLAN_w14s2_s4.md (cdd2d0b lines 181-181)

Old:
~~~~text
| `s4p_people_rows` | view | G2 |
~~~~
New:
~~~~text
| `s4p_people_rows` | view | G3b |
~~~~

### Edit 34: design/PLAN_w14s2_s4.md (cdd2d0b lines 180-180)

Old:
~~~~text
| `s4_remove_person_removes_paths` | view | G2 |
~~~~
New:
~~~~text
| `s4_remove_person_removes_paths` | view | G3b |
~~~~

### Edit 35: design/PLAN_w14s2_s4.md (cdd2d0b lines 177-177)

Old:
~~~~text
| `s4p_page_intros_and_statuses` | view | G1 |
~~~~
New:
~~~~text
| `s4p_page_intros_and_statuses` | view | G5 |
~~~~

### Edit 36: design/PLAN_w14s2_s4.md (cdd2d0b lines 176-176)

Old:
~~~~text
| `s4p_entry_and_step1_rules` | view | G1 |
~~~~
New:
~~~~text
| `s4p_entry_and_step1_rules` | view | G2 |
~~~~

### Edit 37: design/PLAN_w14s2_s4.md (cdd2d0b lines 132-134)

Old:
~~~~text
Legs these edits add (each lives in the row named): E3 and E4 in `s4_request_fields`; E5 in
`s4_mint_leads_step_four`; E6 in `s4_picker_type_gating`; E7, E11 in `s4_refuges_gate_order`; E9
in `s4_remove_person_removes_paths`; E10 in `s4_refuge_name_refusals`. E1, E2, E8 add no row.
~~~~
New:
~~~~text
Legs these edits add (each lives in the row named): E3 and E4 in `s4_request_fields`; E5 in
`s4_mint_leads_step_four`; E6 in `s4_picker_type_gating`; E7, E11 in `s4_refuges_gate_order`; E9
in `s4_remove_person_removes_paths`; E10 in `s4_refuge_name_refusals` (the refusals) and
`s4_shapes_file` (the names mr accepts). E1, E2, E8 add no row.
~~~~

### Edit 38: design/PLAN_w14s2_s4.md (cdd2d0b lines 99-102)

Old:
~~~~text
  file `crates/refugium-view/tests/support/menu_records.rs`: a table of (word, j, record) for
  bacon, flag, gas, slice, summer, they and zebra at `m/270028'/1'/<j>'` for j = 0 to 11, derived
  as the spec gate derives them (`mnemonic convert`, signet); the gate recomputes each. The tip
  is 324,700 / 1,790,985,704; "now" for dates is a fixed clock passed in.
~~~~
New:
~~~~text
  file `crates/refugium-view/tests/support/menu_records.rs`: a table of (word, j, record) for
  bacon, flag, gas, slice, summer, they and zebra at `m/270028'/1'/<j>'` for j = 0 to 11, derived
  as the spec gate derives them (`mnemonic convert`, signet), each entry written
  `("<word>", <j>, "@<j>=[<fp>/270028'/1'/<j>']<tpub>")`, 84 entries; the gate's part 4
  recomputes each and fails on any difference, a missing entry or an extra one. The tip is
  324,700 / 1,790,985,704; "now" for dates is a fixed clock passed in, 1,790,986,000 (as
  `tests/create_round.rs`'s `NOW`) unless a row gives its own.
~~~~

### Edit 39: design/PLAN_w14s2_s4.md (cdd2d0b lines 85-87)

Old:
~~~~text
- `$HOME/.cargo/bin` first in PATH; `cargo --version` is 1.92.0. Always `--locked`; never
  `--release`. Capture the gate once: `scripts/plan-w14s2-s4-gate.sh green > /scratch/cache/w14s2-s4-build/gate.txt 2>&1`
  then grep it. The environment variables the gate needs are in its header.
~~~~
New:
~~~~text
- `$HOME/.cargo/bin` first in PATH outside the devShell (inside it, the gate keeps the devShell's own
  1.92.0 cargo first: mr-gui test binaries linked by `$HOME/.cargo/bin`'s cargo inside the devShell
  cannot load libfontconfig); `cargo --version` is 1.92.0. Always `--locked`; never
  `--release`. Capture the gate once, from the worktree root: `mkdir -p /scratch/cache/w14s2-s4-build-out && nix develop .# -c env PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-w14s2-s4-gate.sh green > /scratch/cache/w14s2-s4-build-out/gate.txt 2>&1`,
  then grep it. Every gate mode in this plan runs in this form (`nix develop .# -c env PLAN=... FOLLOWUPS=...`), with `green` replaced by the mode.
~~~~

### Edit 40: design/PLAN_w14s2_s4.md (cdd2d0b lines 66-66)

Old:
~~~~text
| G7 | step 5: Mint and Minted | 6 view rows |
~~~~
New:
~~~~text
| G7 | step 5: Mint and Minted | 7 view rows |
~~~~

### Edit 41: design/PLAN_w14s2_s4.md (cdd2d0b lines 65-65)

Old:
~~~~text
| G6 | step 4 page | 4 view rows |
~~~~
New:
~~~~text
| G6 | step 4 page | 3 view rows |
~~~~

### Edit 42: design/PLAN_w14s2_s4.md (cdd2d0b lines 64-64)

Old:
~~~~text
| G5 | step 3 warnings and gate | 5 view rows |
~~~~
New:
~~~~text
| G5 | step 3 warnings and gate | 6 view rows |
~~~~

### Edit 43: design/PLAN_w14s2_s4.md (cdd2d0b lines 62-62)

Old:
~~~~text
| G3c | bands, offers, refuge cap | 2 view rows |
~~~~
New:
~~~~text
| G3c | bands, offers, refuge cap | 3 view rows |
~~~~

### Edit 44: design/PLAN_w14s2_s4.md (cdd2d0b lines 61-61)

Old:
~~~~text
| G3b | paths: picker, types, defaults, editor, summaries | 8 view rows |
~~~~
New:
~~~~text
| G3b | paths: picker, types, defaults, editor, summaries | 10 view rows |
~~~~

### Edit 45: design/PLAN_w14s2_s4.md (cdd2d0b lines 60-60)

Old:
~~~~text
| G3a | refuge containers and names | 2 view rows |
~~~~
New:
~~~~text
| G3a | refuge containers and names | 1 view row |
~~~~

### Edit 46: design/PLAN_w14s2_s4.md (cdd2d0b lines 59-59)

Old:
~~~~text
| G2 | people and roles | 4 view rows |
~~~~
New:
~~~~text
| G2 | people and roles | 3 view rows |
~~~~

### Edit 47: design/PLAN_w14s2_s4.md (cdd2d0b lines 58-58)

Old:
~~~~text
| G1 | entry, rail, bar, intros, step 1 card | 5 view rows, 6 existing view tests, 3 existing gui tests, 3 goldens |
~~~~
New:
~~~~text
| G1 | entry, rail, bar, intros, step 1 card | 3 view rows, 6 existing view tests, 3 existing gui tests, 3 goldens |
~~~~

### Edit 48: scripts/plan-w14s2-s4-gate.sh (cdd2d0b lines 78-78)

Old:
~~~~text
  done < <(filters)
~~~~
New:
~~~~text
  done < <(filters)
  got=$(listed view create_round create_ create_page_heads create_step1_guided_presets)
  [ "$got" = 2 ] && good "red proof base: the list count sees 2 of 2 built create_round tests" || bad "red proof base: the list count gives $got of 2 built create_round tests"
  got=$(listed view create_round create_ create_page_heads no_such_test_s4)
  [ "$got" = 1 ] && good "red proof: with one name missing the list count gives 1 of 2 (its FILTER would fail)" || bad "red proof: with one name missing the list count gives $got, not 1"
  records crates/refugium-view/tests/support/menu_records.rs || bad "support records (see the FAIL records lines)"
~~~~

### Edit 49: scripts/plan-w14s2-s4-gate.sh (cdd2d0b lines 76-76)

Old:
~~~~text
    got=$(cargo nextest list --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" 2>/dev/null | grep -c '^    s4')
~~~~
New:
~~~~text
    got=$(listed "$c" "$b" s4 $names)
~~~~

### Edit 50: scripts/plan-w14s2-s4-gate.sh (cdd2d0b lines 62-63)

Old:
~~~~text
  prove "removed disposition" "deferred-minor with no disposition" PLAN="$w/plan-disp"
}
~~~~
New:
~~~~text
  prove "removed disposition" "deferred-minor with no disposition" PLAN="$w/plan-disp"
  records --emit > "$w/rec-good.rs" && records "$w/rec-good.rs" > "$w/rec-good.txt" && good "red proof base: 84 derived records pass the records check" || bad "red proof base: the derived records fail the records check"
  sed "1s/']tpub/']tpuc/" "$w/rec-good.rs" > "$w/rec-typo.rs"; sed '1d' "$w/rec-good.rs" > "$w/rec-gone.rs"
  rprove() { # label expected-text file
    local o rc; o=$(records "$3" 2>&1); rc=$?
    if [ $rc -eq 1 ] && grep -q "$2" <<<"$o"; then good "red proof: $1 fails ($2)"; else bad "red proof: $1 did not fail as expected (rc=$rc)"; fi
  }
  rprove "one record changed" "is not mnemonic convert's record" "$w/rec-typo.rs"
  rprove "one record deleted" "not the seven words at j = 0 to 11" "$w/rec-gone.rs"
}
~~~~

### Edit 51: scripts/plan-w14s2-s4-gate.sh (cdd2d0b lines 34-34)

Old:
~~~~text
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
~~~~
New:
~~~~text
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
# How many of the named tests `cargo nextest list` shows. -T human: on a pipe the default is
# oneline, whose lines are not indented; human prints one indented name per line.
listed() { # crate binary prefix names...
  local c=$1 b=$2 p=$3; shift 3
  cargo nextest list --locked -T human -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" 2>/dev/null | grep -c "^    $p"
}
# The support records: every ("<word>", <j>, "<record>") entry of the file equals the spec gate's
# derivation (`mnemonic convert`, signet), and the entries are the seven words at j = 0 to 11,
# once each. `records --emit` prints the 84 entries, one per line.
records() { # file | --emit
  python3 -I - "$1" <<'PY'
import os, re, subprocess, sys
P = {"bacon": 138, "flag": 705, "gas": 768, "slice": 1627, "summer": 1737, "they": 1796, "zebra": 2044}
def record(word, j):
    hx = "%064x" % int("".join(format(P[word], "011b") for _ in range(24))[:256], 2)
    r = subprocess.run([os.environ.get("MNEMONIC", "mnemonic"), "convert", "--from", "entropy=-", "--path",
                        "m/270028'/1'/%d'" % j, "--to", "xpub,fingerprint", "--network", "signet"],
                       input=hx, capture_output=True, text=True, check=True)
    fp = re.search(r"fingerprint: (\S+)", r.stdout).group(1); xp = re.search(r"xpub: (\S+)", r.stdout).group(1)
    return "@%d=[%s/270028'/1'/%d']%s" % (j, fp, j, xp)
if sys.argv[1] == "--emit":
    for w in P:
        for j in range(12): print('    ("%s", %d, "%s"),' % (w, j, record(w, j)))
    sys.exit(0)
try: src = open(sys.argv[1], encoding="utf-8").read()
except OSError: print("FAIL records: %s not found" % sys.argv[1]); sys.exit(1)
got = re.findall(r'\(\s*"(\w+)",\s*(\d+),\s*"([^"]*)",?\s*\)', src)
bad = 0
if sorted((w, int(j)) for w, j, _ in got) != sorted((w, j) for w in P for j in range(12)):
    print("FAIL records: the %d entries are not the seven words at j = 0 to 11 once each" % len(got)); bad += 1
for w, j, rec in got:
    if w in P and rec != record(w, int(j)):
        print("FAIL records: %s j=%s is not mnemonic convert's record" % (w, j)); bad += 1
if not bad: print("ok   records: %d entries equal mnemonic convert" % len(got))
sys.exit(1 if bad else 0)
PY
}
~~~~

### Edit 52: scripts/plan-w14s2-s4-gate.sh (cdd2d0b lines 21-21)

Old:
~~~~text
export PATH="$HOME/.cargo/bin:$PATH"
~~~~
New:
~~~~text
# Outside the devShell, rustup's cargo comes first. Inside it, the devShell's own 1.92.0 cargo stays
# first (rustup's cargo there links mr-gui test binaries that cannot load libfontconfig).
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
~~~~

### Edit 53: scripts/plan-w14s2-s4-gate.sh (cdd2d0b lines 13-13)

Old:
~~~~text
# Needs $HOME/.cargo/bin first in PATH, the installed `mr` (93643997 or later) and `mnemonic`.
~~~~
New:
~~~~text
# Needs the `nix develop .#` devShell (cargo-deny, MinGW-w64, and the toolchain that links mr-gui's
# tests), with $HOME/.cargo/bin on its PATH for the installed `mr` (93643997 or later) and `mnemonic`.
~~~~

### Edit 54: design/FOLLOWUPS.md (cdd2d0b lines 2016-2016)

Old:
~~~~text
- SPEC_ui §8.3 table row 1's intro is replaced with S4-1's text in the GREEN of plan group G1 (`wizard_texts::spec_texts_are_verbatim` reads it), and the pointer line to S4 is added in G9. Closed by G9 GREEN.
~~~~
New:
~~~~text
- SPEC_ui §8.3 table row 1's intro is replaced with S4-1's text in the GREEN of plan group G1 (`create_round::create_texts_are_the_specs` reads it), and the pointer line to S4 is added in G9 with the 16 SPEC_ui cites past §8.3's title moved by 2 (plan G1 paragraph). Closed by G9 GREEN.
~~~~

### Edit 55: design/FOLLOWUPS.md, append at end of file (after its final newline)

~~~~text

## s4-plan-r1-m1-step-p-stale

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-1.
- PLAN line 11 and Step P are stale: 19e935e (now on main) already made both the ci.yml and run-decision.sh edits, so Step P has nothing left to do. Fix: drop Step P and its table row, or say it is done.

## s4-plan-r1-m2-s1-proof-command

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-2.
- S1 (the E1 to E11 spec edits) prints no proof command; only `green` passes `--want-post-edits`. Fix: add to S1 "`scripts/plan-w14s2-s4-check.py --want-post-edits` (with the gate's PLAN, SPEC, COV and FOLLOWUPS) gives 0 failures".

## s4-plan-r1-m3-s1-no-reflow

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-3.
- A reflow of the spec paragraphs at S1 moves coverage line numbers and fails part 1. Fix: tell the implementer "edit in place, no reflow" (E1 to E11 applied inline give 0 failures).

## s4-plan-r1-m4-new-once-claim

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-4.
- The plan says the checker proves the E-edit "new present once", but the checker tests only presence, not the count. Fix: count the new text, or say "present".

## s4-plan-r1-m5-red-reason

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-5.
- `red <group>` checks that all of the group's rows fail, not that they fail for the stated reason (`not implemented`) or that nothing else newly fails. Fix: grep the run log for the panic text per row, and run the workspace suite at RED.

## s4-plan-r1-m6-g1-existing-red

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-6.
- G1's rewritten existing tests have no printed RED command or expected count (on the unmodified code with the new assertions: view 6 failed; gui 3 failed and 3 passed). Fix: print both commands and counts.

## s4-plan-r1-m7-e11-position

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-7.
- E11's position in the spec (which text it replaces, or which paragraph it goes after) is not stated. Fix: name the anchor (gate item 9's Creator variant).

## s4-plan-r1-m8-455-current-text

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-8.
- The row `s4_secondary_date_mint_refusal` lacks the "use the current text until the follow-up is decided" sentence that the plan gives the other parked texts (s4-spec-r3-2, s4-spec-r4-6). Fix: add it to the row.

## s4-plan-r1-m9-pin-bump-closer

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-9.
- FOLLOWUPS `s4-build-pin-bump` says "Closed by the S0 commit once G9's gate is green"; S0 is not a GREEN and the plan's closing table says S0 then G9. Fix: pick one wording.

## s4-plan-r1-m10-card-mutant

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-10.
- The `s4_build_my_own_card` mutant ("appends the card to the preset list") cannot be told apart by the row as written. Fix: pin the card count (4) and its position (last).

## s4-plan-r1-m11-key-typed-field

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-11.
- "with a key typed" (`s4p_key_fields_after_change`) does not say which entry field. Fix: name the field (seat 1's key record).

## s4-plan-r1-m12-e5-leg-fixture

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-12.
- The E5 advice "pick its letter at step 4" has nothing to pick when L1 and L2 already differ. Fix: make the row's fixture's letters collide, or drop the leg.

## s4-plan-r1-m13-g8-red-stub

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-13.
- G8 RED for the Slint properties does not say how the stub fails (a missing property is a compile error, not a test failure). Fix: RED declares the properties unbound (empty), so each row fails on its assertion.

## s4-plan-r1-n1-gate-pin-var

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-1.
- Gate line 67 assigns an unused `pin`; `grep -q "$rev"` passes on an empty `$rev`. Fix: drop `pin`; fail when `$rev` is empty.

## s4-plan-r1-n2-mutants-part

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-2.
- The plan's implementer protocol names a gate part "mutants"; no such part exists (the numeric mutants are the checker's section 8). Fix: say "part 1 (checker section 8)".

## s4-plan-r1-n3-sets-equal

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-3.
- The plan says the existing-tests "sets are equal"; the checker tests only that each name occurs. Fix: say "each is named", or compare sets.

## s4-plan-r1-n4-round-mutant

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-4.
- `s4_days_encoding`'s mutant text "floor or round instead of ceil (d = 1 gives 4194472)": round gives 4194473 (= ceil) at d = 1; only floor gives 4194472, and d = 91 catches both. Fix: "floor (d = 1 gives 4194472) or round (d = 91 gives 4209660)".

## s4-plan-r1-i5-gate13-wording

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: wording review (mnemonic-refugium `design/WORDING_REVIEW.md` master list)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` I-5 (architect ruling, erratum S4-E1).
- The new step 3 gate item 13 text "This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person at step 2." is auto-approved (Brian 2026-10-14, wordings deferred) and goes on the master list for the dedicated wording review.
~~~~


## Essential files
- /scratch/cache/w14s2-s4-plan/design/agent-reports/review-w14s2-s4-plan-r1.md:17-104 (the ten Importants)
- /scratch/cache/w14s2-s4-plan/design/PLAN_w14s2_s4.md:83-102, 132-134, 221-260, 280-420, 450-475
- /scratch/cache/w14s2-s4-plan/design/SPEC_w14s2_s4_create.md:505-525, 1225-1245, 1285-1290
- /scratch/cache/w14s2-s4-plan/scripts/plan-w14s2-s4-gate.sh:10-80, 145-155
- /scratch/cache/w14s2-s4-plan/scripts/plan-w14s2-s4-check.py:76-120
- /scratch/cache/w14s2-s4-plan/design/FOLLOWUPS.md:2010-2020 and its end
- /scratch/cache/arch-s4-plan-r1/rendered3.json (the machine form of Appendix A; the replay script is in this report's notes)

Counts: rulings 3 (Q1 values, Q2 add, Q3 erratum S4-E1); edits 55 + step T; FOLLOWUPS 18 (13 M, 4 N, 1 wording); C/I of my own 0 (the devShell PATH failure belongs to I-9 and is folded as edit 52)
