**⚠** r3: 0C/3I/4M/2N

# S6 plan review r3 FINAL (Opus 5.5, medium)

Head reviewed: plan/w14s2-s6 59fbc5d (rw draft PR #78). Scratch worktree: detached S5 build head 62e62d0
plus the plan's six files copied in (/scratch/cache/r3rev-s6-wt, own CARGO_TARGET_DIR), removed at the end.

## Findings (appended as found)

### I-1 [pre-existing, plan author a4f0ee2 era; not from 6b73c6a/59fbc5d] G7's named helpers cannot reach the row's legs: the gui fixture is undecided (architect)
- Where: PLAN_w14s2_s6.md:136-137 ("The gui row uses the existing `script()`, `open_bmo`, `bmo_ready_at_step5`
  and `settle` helpers with the scripted node.") against G7 :383-390 and S6-11's mr-gui row (spec :530).
- Failure: `bmo_ready_at_step5` (create_menu_behaviour.rs:1116 on the S5 head 62e62d0) calls `one_seed_state`
  (:707: "Alice's Everyday refuge on both sides: a seed with one seat"): Alice alone, one seed, no emergency
  key, no Heir, no consent. Minted from it, step 6 has one card ("Alice's kit"), so leg (d) ("Bob's two cards
  are drawn titled ...") cannot be found, S6-11's "the K3 line" cannot show (S6-4: only when the Creator's
  kit lists seed <E> and seed <M>), and legs (e) and the spec's "while a consent waits ... each per-kit
  button's accessible description is the bar's reason" need a card minted under a consent, which no mr-gui
  test reaches today (`grep -n consent crates/mr-gui/tests/create_menu_behaviour.rs`: no hits; the view's
  only consent fixture is `s4_hot_cold_consent`, create_menu.rs:2373). The gui helpers' handle is forgotten
  (`std::mem::forget(shell::install(...))`, :74), so a scripted `CreateApi` (CreateHandle::set_api) is not
  reachable either. A Sonnet implementer following the plan literally builds a row that cannot pass at GREEN,
  or chooses its own multi-person bridge fixture (people, picker paths, waits, letters, keys, first words,
  a refusal plus `toggle-consent`): a decision the plan does not make. Model calls and bridge callbacks do
  not share names one-to-one (`set_sibling_tick` vs `set-sibling`, `set_first_word_tick` vs
  `toggle-first-word`, `set_wait` vs `set-path-field`/`set-path-wait-on`), so "mirror m15d" is not mechanical.
- Fix: needs the architect (a fixture choice). Candidate fix text, replacing PLAN:136-137 "The gui row uses
  the existing `script()`, `open_bmo`, `bmo_ready_at_step5` and `settle` helpers with the scripted node.":
  "The gui row uses `script()`, `open_bmo` and `settle` with the scripted node and builds F-M01 on screen: it
  makes, through the CreateBridge, the calls `m15d()` and `ready()` make on the model, each mirrored on a
  `twin()` model as `s4_editor_on_screen` does (people: `add-person`, `set-person-name`, `tick-role`,
  `set-person-heir-card`; refuge and paths: `add-refuge`, `open-picker`, `picker-tick`, `picker-choose`,
  `picker-add`, waits through `set-path-wait-on` and `set-path-field`; seeds and keys: `set-seed-letter`,
  `edit-key`, `set-sibling`, `toggle-first-word`), then `invoke_mint()`, `settle`, `invoke_open_step(6)`,
  and asserts the twin's minted kit titles are drawn before any leg. Leg (e)'s consent comes from the
  setup of `s4_hot_cold_consent` built the same way, minted with the consent ticked (`toggle-consent`), then
  unticked. A model call with no bridge callback is a STOP." (Prose; no command to run. The architect
  confirms the callback list against create.slint's `export global CreateBridge` and S5's final helpers.)

### I-2 [pre-existing; not from 6b73c6a/59fbc5d] No fixture gives a Build my own card minted under a consent, yet G5 leg (a) and G6 assert on one (architect)
- Where: PLAN_w14s2_s6.md:140-147 (the fixture list F-M01, F-M09, F-M04, F-M08), G5 leg (a) :358-360 ("while a
  consent the card was minted under is unticked after a save, the button is disabled with today's reason"),
  and S6-11's s6_kit_save_writes_notes cell (spec :527, "disabled with the whole-file reason, keeping its
  label, while a consent waits").
- Failure: none of the four named fixtures is refused by mr, so each mints with no consent and
  `untick_consent` has nothing to drop: the legs cannot be written from them. On the S5 head no Build my own
  test mints under a consent (`grep -n "tick_consent\|untick_consent\|save_gate" crates/refugium-view/tests/create_menu.rs`:
  no hits); the only precedents are Preset ones in create_round.rs (`step5_bar_save_gate` :4447 with
  `same_seed_fixture` and `tick_at`, helpers create_menu.rs does not have). The implementer must pick a
  refused Build my own setup, which consent, and how to tick it (`tick_consent` needs node, core, clock and
  api, not `mint_now`): a fixture decision the plan says it makes ("Fixtures: ...") and does not.
- Fix: needs the architect (fixture choice; the candidate below is NOT run). Candidate text, appended to the
  Fixtures sentence at PLAN:147 after "so the model is the row's.": " **F-HC** (G5 leg (a), G6's consent
  leg): the `s4_hot_cold_consent` grid cell "one person, no lock, quorum true" (`hc_model(true, false)`, an
  Everyday Multisig of Alice alone, a Middle Multisig of Alice and the second person, `hc_letters`), `ready`,
  minted by pressing Mint (refused, naming `--hot-cold-seed`), then `tick_consent(Consent::HotColdSeed, ...)`
  as create_round.rs `tick_at` does, Minted under the consent; the leg then calls
  `untick_consent(Consent::HotColdSeed)`." The architect runs it on the S5 head (refusal, then Minted) before
  it goes in.

## Minors and nits
- M-1 [pre-existing, a4f0ee2] PLAN:128-130: the twins grep as printed, run on the S5 head, also lists `crates/mr-gui/tests/round_screens.rs` (7 hits, :5696-8956, all Preset step 4/5 flows), which the parenthetical "(`create_round.rs`, `wizard_model.rs`, `wizard_behaviour.rs`)" omits; fails safe (the gate's twins check reads only the two Build my own files, and editing a Preset test would fail it). Fix: add "`round_screens.rs`" to the list.

### I-3 [pre-existing, a4f0ee2; not from 6b73c6a/59fbc5d] G2's and G8's SPEC_ui edits break S4's (and S5's) unpinned SPEC_ui cites, but the plan forbids editing those specs and no gate catches it
- Where: PLAN_w14s2_s6.md:41-44 ("**What the build changes** (and nothing else): ... this repo's `design/`
  (`SPEC_w14s2_s6_kits.md` text edits E1 to E9, `SPEC_ui_refugium_wallet.md` section 8.3 and 10.3,
  `FOLLOWUPS.md`)") against :56-58 ("re-point the cite in the same commit and re-run
  `scripts/s6-spec-gate.sh`, `scripts/s5-spec-gate.sh` and `scripts/s4-spec-gate.sh`") and :400 ("the cite
  re-points").
- Failure (run): S4's spec cites SPEC_ui by working-tree line with no rev (`(at
  design/SPEC_ui_refugium_wallet.md:5113 "Gating this round"` at SPEC_w14s2_s4_create.md:677, `:5138` at
  :76; S4 and S5 specs hold 20 such SPEC_ui cites from :1958 to :5138). On the S5 head 62e62d0 plus G2's
  GREEN SPEC_ui bullet (F1's text inserted under the no-card bullet, 3 lines), `scripts/s4-spec-gate.sh`
  gives `failures 3`: the two SPEC_ui cites ("anchor ... not there") plus the S5-owed `mod.rs:2027`; after
  re-pointing them to 5116 and 5141 in `design/SPEC_w14s2_s4_create.md` it gives `failures 1` (only
  the S5-owed one). G8's pointer, inserted near §8.3's head, moves every cite from :4301 on. The fix
  therefore edits `SPEC_w14s2_s4_create.md` (and `SPEC_w14s2_s5_seeds.md` for G8), files the plan's
  "(and nothing else)" list excludes: a Sonnet implementer must choose between the two sentences. Nothing
  enforces either: the plan gate's part 2 runs only the S6 spec gate, and `ci/run-decision.sh:119-121` says
  the S4 and S5 spec gates are "not run by CI". S5's plan lists these re-points in its change list
  (PLAN_w14s2_s5.md:27-28); S6's dropped them.
- Fix text (two edits):
  1. PLAN:43, after "`SPEC_w14s2_s6_kits.md` text edits E1 to E9," insert " `SPEC_w14s2_s4_create.md` and
     `SPEC_w14s2_s5_seeds.md` cite re-points (their `(at design/SPEC_ui_refugium_wallet.md:<line>` cites
     that G2's and G8's SPEC_ui edits move),".
  2. PLAN:326-328, after "and `create_pr3_texts_are_the_specs` passes." append " The same GREEN re-points
     the S4 and S5 spec cites the bullet moves and re-runs `scripts/s4-spec-gate.sh` and
     `scripts/s5-spec-gate.sh`; neither may gain a failure (their output is pasted in the build report)."
  (Run: `TMPDIR=/scratch/cache/r3rev-tmp scripts/s4-spec-gate.sh` on 62e62d0 + the G2 bullet: `failures 3`;
  after the re-point: `failures 1`, the pre-existing S5-owed `mod.rs:2027`, which S5's G7 re-points.)
- M-2 [fold c3b395e, Sonnet judgement fold] PLAN:231-232 "There are 7 view rows and 1 gui row": the index (:238-246) has 8 view rows since E9 added `s6_executor_kit_plain`; text only (the gate counts from the index). Fix: "8 view rows".
- M-3 [pre-existing, a4f0ee2] PLAN:478 "(1, 1 view + 1 gui, 1 + 1, 1, 1, 1, 1 and 1 tests; G0 1 test)": G1 runs 3 view + 1 gui and G2 2 + 1 (the gate computes the right counts: `red G1` gave 3 and 1, `red G2` 2 and 1). Fix: "(G0 1; G1 3 view + 1 gui; G2 2 + 1; G3 to G7 1 each)".
- M-4 [pre-existing, a4f0ee2] The twins check (gate part 5) flags the comment create_menu_behaviour.rs:1156 ("// Minted: the primary is \"Continue to Plate plan\" ...") inside `s4c_bmo_step5_mint_button_mints`, which the "Notes on the changes" (PLAN:271-272) only tell the implementer to re-press; run on 62e62d0 with G1's test edits it is the one hit. Fails closed with the line named. Fix: add to the s4c note "and its comment's \"Continue to Plate plan\"".
- N-1 [pre-existing] gate `run_group` prints "RED G2 create_round: 1 tests run, all fail" (plural for one).
- N-2 [pre-existing] Stale source comments naming "Continue to Plate plan" on Build my own (refugium-view create/mod.rs:366, create.slint:2177) are in no step.

## Run log (S5 head 62e62d0 + plan files, own CARGO_TARGET_DIR)
- Gate `build` as printed: pin ok; 8 FILTER fails (rows absent, as expected before RED); CHANGE 1/1, 2/2, 1/1 listed; both list-count red proofs ok; `RESULT: 8 failure(s)`.
- G1 printed RED commands, with s6_page_title_intro written and the three CHANGE tests rewritten per the notes: `3 tests run: 0 passed, 3 failed` and `1 test run: 0 passed, 1 failed` (panic at create_menu_behaviour.rs:1140, `bar_button` "no button"). Gate `red G1`: `RESULT: 0 failure(s)`.
- G2: `NO_CARD_LINE_EXECUTOR_KIT` added to texts.rs and WALK2_PR3_SPEC: gate `red G2` (with failing stubs of the two rows) `RESULT: 0 failure(s)`; create_pr3_texts_are_the_specs fails "not in the spec: §8.3 NO_CARD_LINE_EXECUTOR_KIT". With F1's bullet text inserted verbatim in SPEC_ui under the no-card bullet, the whole create_round binary: `106 tests run: 106 passed`.
- s4/s5/s6 spec gates after G2's SPEC_ui bullet: see I-3.
- Not run: G0, G3 to G7 printed commands (rows need the build's code; the r2 reviewer probed G0's fixture); `green` (needs the build).

## Deferred minors in touched text
6b73c6a changed G7's leg list; the open deferred minors there (`s6-plan-r1-m2` K3-line leg, `s6-plan-r1-m4` Preset no per-kit Save leg) stay Minor. 59fbc5d touched only FOLLOWUPS and DISP lines: nothing to re-grade.

## Fold accounting
From 6b73c6a/59fbc5d (Haiku folder + controller): 0 C, 0 I, 0 M, 0 N. From c3b395e (Sonnet judgement fold): M-2. Older text (a4f0ee2, Sonnet plan author): I-1, I-2, I-3, M-1, M-3, M-4, N-1, N-2.

## Design concern (ungraded)
The gui row carries most of S6's on-screen legs but mr-gui tests have never driven a multi-person Build my own Mint; a bridge-built fixture helper (once, shared by later stages) may be worth planning on its own.

0 C / 3 I / 4 M / 2 N
