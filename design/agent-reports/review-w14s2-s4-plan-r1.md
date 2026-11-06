**⚠** r1: 0C/10I/13M/4N

# Review r1: S4 slim plan (refugium-wallet PR 70, head 00b7f71b)

Reviewer: independent adversarial, round r1. Author of the artifact: Sonnet implementer, medium.
All findings are [pre-existing] to this round (first round; 0 from a prior fix commit).
Scratch: worktree `/scratch/cache/rv-s4p-r1/wt` (detached at 00b7f71b), own target dir.

## Machine checks run by this reviewer

- `static` at head in a git worktree: 25 ok, 0 failures (reproduces controller).
- E1 to E11 applied inline (no reflow) in scratch: checker `--want-post-edits` 0 failures, spec gate 0 failures.
- G9's pointer line inserted under SPEC_ui §8.3's title in scratch: spec gate 15 cite failures (see I-1).

## Findings

### I-1. G9's own SPEC_ui pointer line turns the spec gate red (part 2 of `green`)

- Location: `design/PLAN_w14s2_s4.md:68` (G9), `:255` ("The pointer line is G9's"), `:466` (part 2); `design/FOLLOWUPS.md` `s4-build-spec-ui-8-3`.
- Failure: S4-13 item 1 puts the pointer line "under its title", i.e. after SPEC_ui line 4291. The spec cites 15 SPEC_ui lines, all after 4291 (4348 ... 5136), by line number. Run in a scratch worktree at 00b7f71b: inserting a blank line plus the pointer line after 4291, then `scripts/s4-spec-gate.sh` -> rc 1, 15 `FAIL cite design/SPEC_ui_refugium_wallet.md:<n>` lines. So G9's GREEN, which the plan says ends in "gate green", cannot pass `green` as written, and the plan gives no step, so the implementer must choose: re-point the cites, put the pointer somewhere else, or STOP. The same can happen at G1 to the cite `crates/refugium-view/src/create/mod.rs:1006 "fn token"` if `CreateModel`'s new `entry` field or a new import lands above line 1006.
- Fix wording (G9 row and the G1 paragraph): "G9's GREEN inserts, after SPEC_ui line 4291, one blank line and the line "The Build my own entry (step 1's fourth card) is specified in design/SPEC_w14s2_s4_create.md.". In the same commit it adds 2 to every `design/SPEC_ui_refugium_wallet.md:<n>` cite in SPEC_w14s2_s4_create.md with n > 4291 (line numbers only, anchors unchanged). Any GREEN that moves a line a spec cite names (e.g. `crates/refugium-view/src/create/mod.rs:1006 "fn token"`) re-points that cite in the same commit. Each such GREEN runs `scripts/s4-spec-gate.sh`, expecting `failures 0`." I ran exactly this in scratch (insert 2 lines, +2 on the 15 cites): `cites 24, W 16, U 12, mr rows 32, failures 0`.

### I-2. `s4_secondary_date_mint_refusal` cannot be built at the plan's fixed tip, and its mutant passes there

- Location: `design/PLAN_w14s2_s4.md:101-102` ("The tip is 324,700 / 1,790,985,704; "now" for dates is a fixed clock passed in") and `:397-399` (the row).
- Failure: a Date Not before is `after(<the date's 00:00:00 UTC>)` (spec S4-5). Tip time 1,790,985,704 is 2026-10-03 00:01:44 UTC, and +39,321,000 s is 2028-01-01 02:31:44, not a midnight. At the fixed tip the nearest dates are 2028-01-01 (39,311,896 s, refused) and 2028-01-02 (39,398,296 s, accepted). So "exactly 39,321,000 accepted" and "a date 39,315,000 s ahead" cannot be built, and the 455 x 86,400 mutant gives the same answers as the spec on both dates (not caught). The row needs another tip time and a "now" the plan does not give. Also, with "now" on the tip's own day, step 3's field (from today + 457 days = 2028-01-03) refuses every date Mint's check could refuse, so Mint is never reached. The implementer must choose both values.
- Fix wording (row): "Date 2028-01-01 (`after(1830297600)`), "now" 2026-09-01 (the field's floor is then 2027-12-02, so step 3 accepts it). Mint's tip time 1,790,976,600 (39,321,000 s before): accepted. 1,790,976,601 (39,320,999 s): refused with S4-9's text. 1,790,982,600 (39,315,000 s): refused; the mutant 455 x 86,400 accepts it. The tip height stays 324,700." Checked with python3 `datetime` (midnight 1830297600, 2026-09-01 + 457 d = 2027-12-02) and against the spec rule ">= 39,321,000 accepted": accept / refuse / refuse, mutant accept / accept / accept.

### I-3. Part 4's filter count can never pass: nextest 0.9.140 lists one test per line when piped

- Location: `scripts/plan-w14s2-s4-gate.sh:76` (`cargo nextest list ... 2>/dev/null | grep -c '^    s4'`); plan `:221-222`, `:457-458`, `:471`.
- Failure: `cargo nextest list --help` (0.9.140): `-T, --message-format` "auto: human if stdout is an interactive terminal, oneline otherwise". In the gate stdout is a pipe, so lines read `refugium-view::create_menu s4_build_my_own_card` with no indent. Run: a scratch test file holding `s4_a` and `s4p_b`, then `cargo nextest list --locked -p refugium-view --test zz_probe -E 'test(=s4_a) | test(=s4p_b)' 2>/dev/null | grep -c '^    s4'` -> `0`. With `-T human` added it gives `2`. So once G1 is built, `build` and `green` still print `FAIL filter G<x> lists 0 of <n>` for every group and the gate can never go green. The author's "build is RED, 11 failures (0 of 47 rows listed)" was RED for this reason as well as for the stated one: it proves nothing about part 4.
- Fix wording (gate line 76): `got=$(cargo nextest list --locked -T human -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" 2>/dev/null | grep -c '^    s4')`. Ran: `-T human` prints `refugium-view::create_round:` then `    create_page_heads`, and on the probe file `grep -c '^    s4'` gives 2. Add a red proof of part 4 that runs the count on a built test binary, not only on the unbuilt head.

### I-4. The gate claims to check the support records against `mnemonic convert`, and does not

- Location: plan `:101` ("the gate recomputes each"), `:471` (part 4: "the support records equal `mnemonic convert`"); gate header `:6` ("support records") and `:13` ("Needs ... `mnemonic`"). `part_build` (`:65-80`) has no such step, and `mnemonic` is never called (grep: only the header names it).
- Failure: a typo in one of the 84 records in `crates/refugium-view/tests/support/menu_records.rs` passes the gate, which the plan says it pre-empts. The `api::create` rows then fail for a reason unrelated to the row, or (worse) a record that is valid but at the wrong j makes a row pass against the wrong seat path. A gate that claims a check it does not run is a blocking defect under the severity rules.
- Fix wording: either add to `part_build` "for each (word, j) in `menu_records.rs`, the record equals `@j=[<fp>/270028'/1'/<j>']<xpub>` from `mnemonic convert --from entropy=- --path m/270028'/1'/<j>' --to xpub,fingerprint --network signet` (the derivation `scripts/s4-spec-gate.sh` uses, lines 89-98), or FAIL", with a red proof that corrupts one record; or delete the two claims and the header word. The derivation command runs as printed: the spec gate uses it, and so did my probe `/scratch/cache/rv-s4p-r1/probe/seats.py`.

### I-5. An mr refusal no gate item or row pre-empts: more than 32 seats (design question)

- Location: spec S4-8 "Seats" (a seed takes a new seat for each path of one refuge that uses it) against mr-codec `template.rs:57` `MAX_KEYS = 32` at 93643997; plan `:36-43` (STOP list) and `:360-378` (G5) carry no case for it.
- Failure, run: one refuge, the 7 test people, a hand-made "decaying ladder" of 5 Multisig paths of all 7 (5-of-7 any time; 4-of-7 `older(4320)`; 3-of-7 `older(13140)`; 2-of-7 `older(26280)`; 1-of-7 `older(52560)`). S4-8 gives it 35 seats. It passes every step 3 gate item: 7 seeds (item 10), no Decaying multisig (item 12), one refuge (item 11). Step 4 asks for 35 key records, then Mint calls mr: `mr create ... ` exits 1 with `mr: template: @32 is out of range: a card holds at most 32 keys, @0 … @31` (probe `/scratch/cache/rv-s4p-r1/probe/seats.py 5`; with 4 paths, 28 seats, exit 0). That line matches no S4-9 lead, so the holder gets §4.1.1's "mr refused: correct what its text names, then try again." The text names `@32`, which this entry never shows (S4-9 "Who is who" shows tokens only), and the remedy (fewer paths in a refuge, or fewer people on its paths) is at step 3, not step 4. The refusal fails closed (no funds risk), but the advice cannot be followed, and the holder has already brought 35 keys.
- Fix: a design question for the spec's next fold, e.g. a gate item 13: "<refuge name> needs <n> seats, and one card holds at most 32: put fewer people on its spending paths, or split them across refuges." The plan cannot pick the text. Plan fix wording now: add to "STOP and report": "A Build my own request whose seats number more than 32 (mr: "a card holds at most 32 keys") has no gate item: no row may build one; report it." Optionally add a test that pins today's behaviour (35 seats -> code 1, the `@32` line) so the fold's change shows up.

### I-6. The implementer protocol's gate command fails as printed

- Location: `design/PLAN_w14s2_s4.md:86-87`: `scripts/plan-w14s2-s4-gate.sh green > /scratch/cache/w14s2-s4-build/gate.txt 2>&1`, "The environment variables the gate needs are in its header."
- Failure: run as printed it fails twice. (1) `/scratch/cache/w14s2-s4-build` does not exist (`ls`: No such file or directory), so the shell refuses the redirect before the gate starts. (2) With the directory present, the gate exits 2 with `FAIL environment variable PLAN not set` (run in my worktree with PLAN/SPEC/COV/FOLLOWUPS unset). The header does not hold the values either: it says "the values are in the plan's "Gates" section" (`:10`), which sends the implementer back to plan line 455. This is the one command the protocol tells the implementer to capture.
- Fix wording (line 86): "Capture the gate once, from the worktree root: `mkdir -p /scratch/cache/w14s2-s4-build-out && PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-w14s2-s4-gate.sh green > /scratch/cache/w14s2-s4-build-out/gate.txt 2>&1`, then grep it." Use the same `PLAN=... FOLLOWUPS=...` prefix wherever the plan prints a gate mode (`:457`, and the `red <group>` proof of each RED). I ran this command with my own output directory in place of `w14s2-s4-build-out` (so as not to create a directory the build may use as its worktree path). It runs to its end and writes its RESULT line (result in the machine-checks section).

### I-7. Step order: seven rows assert on items from a later group, so their GREEN cannot pass

- Location: `design/PLAN_w14s2_s4.md:70-72` ("Each row sits after everything it asserts on"), the row index `:171-219`, FILTER lines `:224-233`, and the row texts below.
- Failure: each of these rows needs public items that only a later group adds. Under the plan's rule (later items are `unimplemented!()` stubs, or do not exist yet), the row cannot pass at its own GREEN, and the implementer must choose: build the later group early, change the row, or STOP.
  - `s4p_entry_and_step1_rules` (G1): "add a person" (G2's "Add a person", row `s4p_people_rows`).
  - `s4p_page_intros_and_statuses` (G1): "step 2 done while the people gate passes" (G2) and "step 3 while the refuges gate passes" (G5).
  - `s4_remove_person_removes_paths` (G2): the notice names refuges (G3a), and the notices clear "at the next change at step 3" (G3a/G3b). The plan's way round it, "the person-path store that G2 introduces", is an API the plan does not define, which G3a and G3b must then fit.
  - `s4p_people_rows` (G2): "any other role change keeps the paths", "a name change renames everywhere" (paths, G3b).
  - `s4p_plane_card_parts` (G3a): "Add a spending path" once a path exists (G3b); plane order and band default names (bands, G3c).
  - `s4_refuge_name_refusals` (G3a), leg "both mint through `api::create`": the shapes file and request (G4).
  - `s4p_inherited_texts` (G6), leg "a change at steps 1 to 4 clears a Minted card": Minted (G7).
- Fix wording: move rows to the first group that holds all they need, and update the step table counts (G1 3, G2 3, G3a 1, G3b 10, G3c 3, G5 6, G6 3, G7 7 view rows) and the FOLLOWUPS closing table:
  - index: `s4p_entry_and_step1_rules` G2; `s4p_page_intros_and_statuses` G5; `s4_remove_person_removes_paths` and `s4p_people_rows` G3b; `s4p_plane_card_parts` G3c; `s4p_inherited_texts` G7;
  - FILTER lines, exactly:
    `FILTER G1 view create_menu s4_build_my_own_card s4_rail_ten_steps s4_action_bar_texts`
    `FILTER G2 view create_menu s4_people_gate_order s4_role_ticks s4p_entry_and_step1_rules`
    `FILTER G3a view create_menu s4_refuge_name_refusals`
    `FILTER G3b view create_menu s4_picker_type_gating s4_type_defaults s4_editor_field_refusals s4_days_encoding s4_unit_switch_empties_waits s4_path_summaries s4p_picker_parts s4p_editor_model s4_remove_person_removes_paths s4p_people_rows`
    `FILTER G3c view create_menu s4_plane_bands_and_offers s4_eight_refuges_cap s4p_plane_card_parts`
    `FILTER G5 view create_menu s4_dominated_path_warning s4p_domination_phases s4_short_heir_wait_warning s4_creator_never_spends_warning s4_refuges_gate_order s4p_page_intros_and_statuses`
    `FILTER G6 view create_menu s4p_seat_blocks s4p_key_fields_after_change s4p_keyless_path_call`
    `FILTER G7 view create_menu s4_secondary_date_mint_refusal s4_mint_leads_step_four s4_what_mint_makes s4_minted_who_can_spend s4p_who_is_who s4p_mr_warnings_shown s4p_inherited_texts`
  - closings: s4-spec-r3-i7 GREEN G3b, s4-spec-r3-i6 GREEN G3c, s4-spec-r3-i4 GREEN G7;
  - the `api::create` leg of `s4_refuge_name_refusals` moves to `s4_shapes_file` (G4).
  Ran: these edits applied to a copy of the plan, then `scripts/plan-w14s2-s4-check.py` -> `ok 10 FILTER lines cover the 47 rows`, `RESULT: 0 failure(s)`.

### I-8. G1's goldens RED cannot be shown: the goldens pass on the unmodified Slint

- Location: `design/PLAN_w14s2_s4.md:249-251` ("RED is the test failing on the unmodified Slint").
- Failure: at G1 RED nothing in the Slint has changed, so the three `screens_match_their_goldens_*` tests pass. Ran on head 00b7f71b: `cargo nextest run --locked -p mr-gui --test screenshots -j 8` gives `3 tests run: 3 passed, 0 skipped`. The RED the plan asks for cannot be produced. The implementer has to choose between faking it, skipping it, or STOPping.
- Fix wording: replace the sentence with "The goldens are not RED rows: they pass at RED G1 and fail at GREEN G1 once the step 1 card changes. After GREEN G1, run `REFUGIUM_UPDATE_GOLDENS=1 cargo nextest run --locked -p mr-gui --test screenshots -j 8`, then `git status --short crates/mr-gui/tests/goldens`. Commit only the files that command lists (expected: the `wizard-step1-*` screens) in a separate commit, "goldens: step 1 fourth card", listing each file. Then run the same command without the variable; it must give `3 tests run: 3 passed`."
  Ran on the unmodified head: the re-bless command exits 0 with `3 tests run: 3 passed, 0 skipped`, and `git status --short crates/mr-gui/tests/goldens` prints nothing. On unchanged code the re-bless is a no-op, so the listing shows exactly the files GREEN changed.

### I-9. `green` fails as printed outside the Nix devShell (clippy-windows, deny-self-test)

- Location: `design/PLAN_w14s2_s4.md:454-456` (the "Run it from the worktree root with `PLAN=...`" command) and `scripts/plan-w14s2-s4-gate.sh:13` ("Needs $HOME/.cargo/bin first in PATH, the installed `mr` ... and `mnemonic`").
- Failure: I ran the printed form on head 00b7f71b on this machine, outside Nix, with `TMPBASE` set. It gives `FAIL ci: clippy-windows`, because cc-rs reports `failed to find tool "x86_64-w64-mingw32-gcc"`, and `FAIL ci: deny-self-test`, because cargo reports `error: no such command: deny`. Both tools come only from the flake devShell (ci.yml lines 24-32). Every earlier plan in this repo says "inside `nix develop .#`" (for example PLAN_d24_e35_e31.md:545); this one does not. So at the final head the implementer meets two failures that no code change can fix.
- Fix wording, Gates: "Run it from the worktree root inside the devShell: `nix develop .# -c env PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-w14s2-s4-gate.sh <mode>`." In the gate header, add "and the `nix develop .#` devShell (cargo-deny, MinGW-w64)" to line 13.
  Ran: `nix develop .# -c env PLAN=... SPEC=... COV=... FOLLOWUPS=... TMPBASE=/scratch/cache/rv-s4p-r1 scripts/plan-w14s2-s4-gate.sh static` gave rc 0 and `RESULT: 0 failure(s)`. Inside `nix develop .# -c`, `bash scripts/deny.sh --self-test` exits 0, and `cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` exits 0. In the same green run, every other ci step passed: fmt, nextest `699 tests run: 699 passed (1 slow), 15 skipped`, doc, clippy, codec-check and its self-test, unwrap-deny, run-decision-test, and code-docs-check.

### I-10. G1 carries the wrong test: `PAGE_INTROS[0]` is guarded by `create_round::create_texts_are_the_specs`, not `wizard_texts::spec_texts_are_verbatim`

- Location: `design/PLAN_w14s2_s4.md:252-255`. The brief asks me to grade only whether G1 carries the author's I-2 correctly.
- Failure:
  - `wizard_texts::spec_texts_are_verbatim` iterates `wizard::texts::SPEC`, and that list holds no `PAGE_INTROS`; `grep PAGE_INTROS crates/refugium-view/src/wizard/texts.rs` finds no hits. `PAGE_INTROS[0]` is in `create::texts::WALK2_SPEC` (texts.rs:328), and `create_round::create_texts_are_the_specs` (create_round.rs:2424) checks that list against SPEC_ui.
  - Experiment on head 00b7f71b: I changed only the §8.3 row 1 intro in SPEC_ui (line 4340) and ran `cargo nextest run --locked -p refugium-view -j 8 --no-fail-fast -E 'test(=spec_texts_are_verbatim) | test(=create_texts_are_the_specs)'`. Output: `PASS ... wizard_texts spec_texts_are_verbatim`, `FAIL ... create_round create_texts_are_the_specs`, `2 tests run: 1 passed, 1 failed`.
  - So the test the plan names cannot fail on this edit. The SPEC_ui replacement the plan prescribes is still the right edit: one table line, so no cite moves, and it keeps the real test green.
  - But the guard is neither on S4-12's list nor in G1's filter. The plan also says nothing about whether the new S4 constants (the fourth card's title, blurb and lines, and the new step texts) go into `WALK2_SPEC`. If they go in, they fail that test, because they live in the S4 spec, not SPEC_ui. The implementer must choose.
- Fix wording (replace the start of line 252): "`create_round::create_texts_are_the_specs` (not `wizard_texts::spec_texts_are_verbatim`, which never reads `PAGE_INTROS`) is not on S4-12's list but checks every `create::WALK2_SPEC` text against SPEC_ui: the new `PAGE_INTROS[0]` must be in SPEC_ui in the same GREEN, and no new S4 constant is added to `WALK2_SPEC`, so G1's GREEN replaces ..." (the rest unchanged). Add to G1's GREEN: "`cargo nextest run --locked -p refugium-view -j 8 -E 'test(=create_texts_are_the_specs)'` gives `1 test run: 1 passed`."
  Ran: the edited copy passes `scripts/plan-w14s2-s4-check.py` with `RESULT: 0 failure(s)`. The printed filter selects exactly that test; see the experiment above, which ran it in a two-test union.

## Minors

- M-1 `PLAN:11` and Step P (`:74-81`) are stale: 19e935e (now on main) already made both the ci.yml and run-decision.sh edits, so Step P has nothing left to do.
- M-2 S1 (the E1-E11 spec edits) prints no proof command; only `green` passes `--want-post-edits`. Add "`scripts/plan-w14s2-s4-check.py --want-post-edits` gives 0 failures" to S1.
- M-3 A reflow of the spec paragraphs at S1 moves coverage line numbers and fails part 1. Tell the implementer "edit in place, no reflow". (Verified: E1-E11 applied inline gives 0 failures.)
- M-4 The plan says the checker proves "new present once", but the checker tests only presence, not the count.
- M-5 `red <group>` checks that all rows fail. It does not check that they fail for the stated reason (`not implemented`), or that nothing else newly fails.
- M-6 G1's rewritten existing tests have no printed RED command or expected count. On the unmodified code with the new assertions I expect view 6 failed, and gui 3 failed and 3 passed.
- M-7 E11's position in the spec (which paragraph it goes after) is not stated.
- M-8 The 455-day row (`:397-399`) lacks the "use the current text until the follow-up is decided" sentence that `:159` gives the other parked texts.
- M-9 FOLLOWUPS `s4-build-pin-bump` says "Closed by the S0 commit once G9's gate is green". S0 is not a GREEN, and the closing table says G9. Pick one wording.
- M-10 The `s4_build_my_own_card` mutant ("appends to the preset list") cannot be told apart by the row as written. Pin the card count (4) and its position (last).
- M-11 "with a key typed" (`s4p_key_fields_after_change`) does not say which entry field.
- M-12 The E5 advice "pick its letter at step 4" has nothing to pick when L1 ≠ L2 already holds. The row's fixture should make the letters collide, or the leg should be dropped.
- M-13 G8 RED for the Slint properties does not say how the stub fails (a missing property is a compile error, not a test failure).

## Nits

- N-1 Gate line 67 assigns an unused `pin`; `grep -q "$rev"` passes on an empty `$rev`.
- N-2 `PLAN:92` refers to a gate part "mutants"; no such part exists (the numeric mutants are checker section 8).
- N-3 The plan says the existing-tests "sets are equal"; the checker tests only substrings.
- N-4 `:322` "floor or round instead of ceil (d = 1 gives 4194472)": round gives 169 = ceil at d = 1. Only floor gives 4194472; d = 91 catches both.

## Mandatory check notes

- Check 4: the rows that run `api::create` (that is, mr) with a fixture and an expected exit or text are `s4_refuge_name_refusals`, `s4_hot_cold_consent`, `s4_refuges_gate_order` (item 12), `s4p_keyless_path_call`, `s4_minted_who_can_spend`, `s4p_mr_warnings_shown`, and `s4_shapes_file` (G4). Every other row pins model text or logic only.
- Check 5: refuge names (mr's rule is equal to or looser than the wallet's), two equal paths (mr exits 0), 8 refuges x 28 seats (exit 0), and 4,096 paths (pre-empted) are covered. The 32-key card limit is not pre-empted (I-5).
- Check 6: BIP-68 raw text (curl'd and grepped): type flag `1 << 22`, 512 s granularity, mask `0x0000ffff`. The plan's values 4194473/4209661/4224679/4259779 equal 4194304 + ceil(d x 86400/512). 388 days = 65,532 units, inside 65,535, and 389 days would overflow, so the 1-388 range is right.
- This is a first round, so 0 C/I/M/N come from a previous fix commit.

## Design concerns (ungraded)

- The gate's `green` cannot cover the xvfb job, the real-window tests or the regtest job, so the final head needs CI green before merge, not just the local gate.
- 47 rows across 10 groups, with mr reached only through `api::create`: a single mr-side regression shows up only in the 7 command rows.

0 C / 10 I / 13 M / 4 N
