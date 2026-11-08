# PLAN: W-14 Stage 2 S6, step 6 "Backup kits" for Build my own (slim)

**What this is.** The build plan for `design/SPEC_w14s2_s6_kits.md` (spec closed after r3 FINAL plus
the controller-checked fold; landing as PR 77). It is a **slim plan**: the spec holds every decision,
text, refusal and case; this plan holds order, rows, gates, commit shapes and the names the
implementer would otherwise choose. Where plan and spec disagree the spec wins and the plan is the
defect. Any point neither decides is a STOP (list below). The S6-13 STOPs are ruled and are not
reopened. Brian's walk rulings bind (K1 to K6, quoted in the spec): "Backup kits" for the title and
the rail; a two-kit person's cards titled with the role; the emergency-plate line on the Creator's
kit; Sealed by default per Heir row and sealing follows the Heir role only; a per-kit Save and a
saved state on every Save of Build my own; one closing line.

**Starts from.** refugium-wallet main **after the S5 build has merged** (S5 is building now; its draft
PR comes from `/scratch/cache/build-w14s2-s5`). That is the plan's base assumption: S6-12 item 2 puts
S6's SPEC_ui pointer under S5's, and S5's pointer (`s5-spec-ui-pointer`) lands with S5's build. The
S6 build branches from that main. The static gate runs on a tree without S5 (it only reads the plan,
the spec, the coverage map and FOLLOWUPS); the `green` mode fails if S5's pointer is absent from
SPEC_ui (FOLLOWUPS `s6-spec-r3-m8`), and then the build STOPs. S4 is built. Slint 1.18.1, Rust 1.92.0.
mr-codec's pin does not change (this delta makes no `mr` call and no `mr` argument). The installed
`mr` is `mr 0.1.0-alpha.1 (93643997)`; the spec gate ran against it (after S0: 15 cites, 8 texts, 10 W,
9 mr rows, 4 subcommands, 0 failures; after the I-1 fold: 16 cites, 10 mr rows).

**S6 steps that touch files S5 changes** (the implementer re-reads each after S5 landed; the code
cites below are from the pre-S5 tree, so find every item by name, never by line):
`crates/refugium-view/src/create/mod.rs` (S5 changes its seed, seat and page items; S6 changes
`page_intro`, `action_bar`, `Minted`, `take_result`, `save*`, `step5`: steps G1, G3 to G6),
`crates/mr-gui/src/create_round.rs` (S5 changes `seed_blocks()`; S6 changes the save callbacks and the
kit-card model: G5 to G7), `crates/mr-gui/ui/round/create.slint` (S5 changes the step 4 page; S6
changes `KitCardView`, `Step5` and the save dialog: G7),
`crates/refugium-view/tests/create_menu.rs` and `crates/mr-gui/tests/create_menu_behaviour.rs` (all
groups), `design/SPEC_ui_refugium_wallet.md` section 8.3 (S5's pointer sits there: G2, G8) and
`design/FOLLOWUPS.md`. The test helpers are S5's: `creator_seed(p)`, `cosigner_seed(p)`,
`heir_seed(p)`, `emerg(p)` (S5 replaced `seed(p)`); S6's fixtures use them. `m15d()` is S5's version
(Bob has a Co-signer seed M and a Heir seed G); if it differs, STOP.

**Who builds it.** One implementer, one git worktree off `/tmp`, test first: each group's RED commit
(tests seen to fail), then its GREEN commit. Follow `coordinator/RULES.md` and "Implementer protocol"
below. There is no toolkit-manual step: no `mr` or `md-cli` flag or printed text changes (spec S6-12
last paragraph).

**What the build changes** (and nothing else): `crates/refugium-view` (`create/kits.rs`,
`create/texts.rs`, `create/menu/mod.rs`, `create/mod.rs`), `crates/mr-gui` (`src/create_round.rs`,
`ui/round/create.slint`), this repo's `design/` (`SPEC_w14s2_s6_kits.md` text edits E1 to E9, `SPEC_w14s2_s4_create.md` and `SPEC_w14s2_s5_seeds.md` cite re-points (their `(at design/SPEC_ui_refugium_wallet.md:<line>` cites that G2's and G8's SPEC_ui edits move),
`SPEC_ui_refugium_wallet.md` section 8.3 and 10.3, `FOLLOWUPS.md`), `scripts/s6-spec-gate.sh` (the
temp-dir fix, T1). **Not touched:** mnemonic-refugium (mr, mr-codec), the mr-codec pin, the Preset
entry's code and texts (S6-13 STOP-1; presets are frozen, W71), `.github/`, and `ci/` (this PR, the
plan's, adds the plan's files to `ci/run-decision.sh` CODE_DOCS and both `ci.yml` filters because the
gate names them; the build PR changes neither).

## STOP and report (do not choose) when

- A test or text the spec does not decide turns up (a name, a wording, an order, an edge case).
- An existing test NOT on the "tests that change" list fails at a GREEN.
- S5's pointer is not in SPEC_ui when G8 runs, or `m15d()` is not S5's version: the base assumption
  is broken.
- A GREEN moves a line a spec cite names (for example `texts.rs`) and the spec gate then fails: that
  is not a STOP; re-point the cite in the same commit and re-run `scripts/s6-spec-gate.sh`,
  `scripts/s5-spec-gate.sh` and `scripts/s4-spec-gate.sh`.

## Phases and step order

Each group is a RED commit (stubs of the group's new public items with `unimplemented!()` bodies, the
tests, the rewrites of existing tests the group changes) and a GREEN commit (bodies, the Slint or text
edits the group needs, the FOLLOWUPS lines it closes). A RED commit must show every named row failing,
and nothing else newly failing: the printed command (below, per group) and, from the worktree root
inside the devShell, `cargo nextest run --locked -p refugium-view --test create_menu --no-fail-fast -j 8
> red-<id>-all.txt 2>&1` (a group that touches another binary or crate: that one too), then `grep -E
'^\s+FAIL \[' red-<id>-all.txt`: every line names one of the group's FILTER rows or one of its CHANGE
tests; the build report pastes both. Commit shapes: `RED <id>: <title>` and `GREEN <id>: <title>`.

| Id | Step | Rows built |
|---|---|---|
| S0 | spec text edits E1 to E9, the FOLLOWUPS entry F1, the spec-gate temp-dir fix T1 (no RED) | gate `s0` mode: `RESULT: 0 failure(s)` (before S0 it fails on E1 to E9, F1 and T1) |
| G0 | `s6_sealing_follows_heir`, written GREEN: the K4 regression row (one commit, no RED) | 1 view row |
| G1 | page title, intro and rail title (S6-1 item 1, S6-2) | 1 view row, 3 CHANGE |
| G2 | kit card titles and the two-kit no-card line (S6-3, S6-12 item 7) | 2 view rows, 1 CHANGE+ |
| G3 | the emergency plate line (S6-4) | 1 view row |
| G4 | the closing line (S6-7) | 1 view row |
| G5 | the whole-file Save's saved state (S6-6) | 1 view row |
| G6 | the per-kit Save and its saved state (S6-6) | 1 view row |
| G7 | mr-gui: the kit page drawn and the save dialog's two targets (S6-1 to S6-7) | 1 gui row |
| G8 | SPEC_ui section 10.3 and the pointer, FOLLOWUPS closure, full CI (the controller then runs `coordinator/scripts/mutation-gate.sh <worktree> origin/main` with `MUTATION_GATE_JOBS=2` before review, per RULES-main "Mutation gate and risk class"; not an implementer step) | gate green |

Order is fixed: S0, G0 to G8. Each row sits after everything it asserts on: G3 needs G2's
`KitCard.role`; G6 needs G2's `KitCard.role` and `multi`, and G5's saved-state plumbing; G7 draws what
G1 to G6 model. G0 sits first so the regression is pinned before any other group touches `kits.rs`.

**S0 text edits (the spec file only; all nine are exact; the old and the new text are in the checker):**

| Id | Follow-up | Where | Change |
|---|---|---|---|
| E1 | s6-spec-r1-n1 | S6-13 STOP-2 | delete the stray "The" ending the line before "Ruled (b)." |
| E2 | s6-spec-r3-m1 | S6-10 | the second erratum labelled "S6-E7" (the W65, W66 one) is relabelled "S6-E8" |
| E3 | s6-spec-r3-m4 | S6-0 | in the cite of "**Step 6's kit cards**", `L728` becomes `L725` (the anchor is on that line of S4's spec at 8b0d8d16; the cite has no "(at", so the gate does not read it: the builder checks it with `git show`) |
| E4 | s6-spec-r3-m9 | S6-9 | row S6-M07's title: "an Executor who keeps no heir's card still gets a kit (helper1, no card: none line); the Sealed heir's kit (heir1) holds the bag" |
| E5 | s6-spec-r3-m3 | S6-6 | "differs only in the re-mint line's `--height` and `--time`," reads "differs only in the re-mint line's `--height`, `--time` and consent flags," |
| E6 | s6-spec-r3-n3 | S6-7 | "(`Verify`, `Procedure` in\nat mr:crates/mr-cli/src/main.rs@e329ab29:L121" reads "(`Verify`, `Procedure` in mr:crates/mr-cli/src/main.rs\n(at mr:crates/mr-cli/src/main.rs@e329ab29:L121" so the gate reads the cite (cites 14 become 15) |
| E7 | s6-spec-r2-m1 | S6-3 | the paragraph of E7 (architect-s6-plan-r2m1.md): inserted after the line ending "Carol's kit (Executor)."" |
| E8 | s6-spec-r2-m1 | S6-10 | erratum S6-E10, added after the S6-E9 bullet |
| E9 | s6-spec-r2-m1 | S6-11 | row s6_executor_kit_plain, added after the s6_two_kit_titles row |

- **F1** (s6-spec-r3-m2): append to `design/FOLLOWUPS.md` the entry `## s6-no-card-line-executor-kit` with
  "- Tier: S6 (mr-gui Create step 6)", "- Status: owed-to-build", "- Owning phase: S6 build", "- Source:
  design/SPEC_w14s2_s6_kits.md §S6-12 item 7, §S6-3, S6-E7 (walk K2)" and "- Owed: SPEC_ui §8.3 gets,
  directly under the no-card line, the bullet: on Build my own, when the row whose token mr's `card: none`
  line names has more than one kit, the line (hint role) "The card and this heir's key plates are in <the
  Executor row's title>'s kit (Executor)."; texts.rs gets `NO_CARD_LINE_EXECUTOR_KIT` holding it, listed
  in WALK2_PR3_SPEC." (the text of the r3 review's M-2 fix, verbatim).
- **T1** (s6-spec-gate-tmp-leak): `scripts/s6-spec-gate.sh` removes both temp dirs on every exit (a
  `trap`), keeping them only when the environment variable `S6GATE_KEEP` is set (the name is the plan's).
  Never edited while a job runs it. Proof: this plan's gate runs the spec gate and its `--self-test` with
  `TMPDIR` set to a gate-owned directory and, after S0, requires that directory empty.

## Implementer protocol

- `$HOME/.cargo/bin` first in PATH outside the devShell; inside it (`nix develop .# -c ...`) the
  devShell's own 1.92.0 cargo stays first: mr-gui test binaries linked by `$HOME/.cargo/bin`'s cargo
  inside the devShell cannot load libfontconfig, so mr-gui tests run in the devShell WITHOUT
  `$HOME/.cargo/bin` first. `cargo --version` is 1.92.0. Always `--locked`; never `--release`; nextest
  `-j 8`. Capture the gate once, from the worktree root, to a file, then grep it (see "Gates").
- A RED commit's proof is its printed command run before the GREEN; the output is pasted in the build
  report. A row is "seen to fail" only for the reason its entry gives.
- Each RED row names the wrong implementation it catches. At each GREEN the implementer plants that
  mutant in a scratch copy, runs the printed command and sees the row fail, then reverts; the report
  lists them. mr-gui mutation runs (the controller's) need `MUTATION_GATE_JOBS=2`.
- Windows: the launcher test can flake; a failed Windows run is re-run once before it is called a
  failure.
- A step-number or label bug has twins: after G1, `grep -rn "Plate plan\|What each kit gets"
  crates/*/tests` may list only the Preset entry's tests (`create_round.rs`, `wizard_model.rs`,
  `wizard_behaviour.rs`); the gate's "twins" check requires zero hits in `create_menu.rs` and
  `create_menu_behaviour.rs` once G1 is green, outside `s6_page_title_intro` (its Preset legs
  name the Preset's titles).
- Test seams. View rows go in `crates/refugium-view/tests/create_menu.rs`, the gui row in
  `crates/mr-gui/tests/create_menu_behaviour.rs`. Rows that need mr's truth reach Minted as
  `s4_minted_who_can_spend` does (`ready`, then `mint_now(&mut m, &RealApi)`: `mr_codec::api::create`
  in-process, in-memory I/O), never the `mr` binary, a node or a network. The gui row (G7) uses
  `script()`, `open_bmo` and `settle` with the scripted node and builds F-M01C on screen in a new helper `fm01c_on_screen(app: &AppWindow) -> CreateModel` (not `bmo_ready_at_step5`: its `one_seed_state` is Alice alone, one seed, no consent). Each `CreateBridge` call is mirrored on a `twin()` model, and the bridge gets the twin's raw ids (`RowId.0`, `RefugeId.0`, `PathId.0` as `i32`; `add-person`'s returned id is asserted equal to the twin's). Step 2: `set-person-name` Alice (`people()[0]`); Bob (`add-person`, `set-person-name`, `tick-role` with the `Role::ALL` index of Co-signer, then of Heir); Carol (Helper); `set-person-heir-card(<bob>, "executor:<carol id>")`. Step 3: `add-refuge` (the `Band::ALL` index) Vault, then three paths, each by `open-picker`, `picker-tick`, `picker-choose` (the `PathKind::ALL` index) and `picker-add`: a Multisig of Alice and Bob, an Emergency key of Alice, and a Primary heir of Bob; `set-path-wait-on(p, true)` and `set-path-field(p, 1, ..)` set the Emergency path to 61215 and the Primary heir path to 26280; then the Everyday refuge and its Multisig of Alice alone. Letters B, M, F, G go to Alice's seed, Bob's Co-signer seed, Alice's emergency key and Bob's Heir seed by `set-seed-letter` (1 plus the index in `build_seeds()`), through H, I, J, K first, as `letters` does. Step 4 (`settle` after `open-step(4)`): `edit-key` for each of the twin's `seat_count()` seats with the record `fill_keys` uses (the file includes `crates/refugium-view/tests/support/menu_records.rs` by `#[path = "../../refugium-view/tests/support/menu_records.rs"]`), `set-sibling(true)`, and `toggle-first-word` for each of `get_first_words()`. Step 5: `settle`; Mint is enabled. The row presses `mint` and `settle`s: refused, not Minted, one consent offered. It then pushes a second GetBlockchainInfo reply, the one `script()` pushes, because the scripted core's replies are a queue and the Mint used the first (without it the consent's job fails "cannot reach Bitcoin Core"). It calls `toggle-consent("--hot-cold-seed")` and `settle`s (Minted), then `open-step(6)` and `settle`, and asserts that `kit-cards` holds four cards, two with the token `cosigner1`, before any leg. A per-kit or
  whole-file save in a view row writes to a directory the test creates under the system temp dir
  (`std::env::temp_dir()` plus a unique name, removed at the end), never under the repo. Test seeds are
  signet only. Fixtures: **F-M01** is `m15d()` (S5's) minted: row S6-M01 (Alice Creator B with emergency
  key F, Bob Co-signer M and Heir G with his Heir card handed to Executor Carol); **F-M09** is row
  S6-M09's setup (Alice Creator B; Bob Heir M with card mode Executor Carol; Carol Heir G, Sealed, and
  Executor; both heirs on 26,280-block paths); **F-M04** is row S6-M04's (Alice Creator B; Bob and Carol
  Co-signers on a Decaying multisig, 52,560 blocks); **F-M08** is row S6-M08's (Alice's only path an
  Emergency key path, her only seed the emergency key F; Bob Heir G); **F-M01C** (every consent leg: G5 leg (a), G6's "while a consent waits" sentence, all of G7) is F-M01 plus an Everyday refuge whose one path is a Multisig of Alice alone (after `m15d()`: `let e = m.add_refuge(Band::Everyday).unwrap(); add_path(&mut m, e, &[a], PathKind::Multisig);`). Then `ready` and `mint_now(&mut m, &RealApi)`: mr refuses it (`mint_shown()` has state `Refused` and its lead names `--hot-cold-seed`; `refused()` stays `None`, so do not read it). A new helper `tick_now(&mut m, Consent::HotColdSeed)` repeats `mint_now`'s `connected(324_700)` and its tip reply (`tip_reply_at(NOW, 324_700, u64::from(TIP_TIME))`), then runs `big(|| m.tick_consent(c, &mut node, &mut core, &CLOCK, &RealApi)).unwrap()`. It gives Minted under the consent. `untick_consent(Consent::HotColdSeed)` then makes the consent wait: Build my own starts in Guided, so `save_gate().reason` is "Switch to Advanced and tick the consent again to save this card.". F-M01C's headers are `kit creator (creator):`, `kit cosigner1 (co-signer):`, `kit cosigner1 (heir):` with `card: none (the card and the mk1 plates are with executor helper1)`, and `kit helper1 (helper):` (run on the S5 head 0e42f95, architect-s6-plan-r3.md). Each fixture's test first asserts
  the `kit ...` header lines and the `card: none` line the row's `out` lines name are in the panel's lines
  (`panel_lines(&m)`), so the model is the row's.
- Names the plan decides (the spec does not name them; they are code, not holder text):
  `KitCard` (`create/kits.rs`) gains `role: String` (mr's header word: `creator`, `co-signer`, `heir`,
  `helper`, set on a plain card too), `multi: bool` (two or more headers with this token, plain or not) and
  `emergency_line: Option<String>`; `Minted` gains `creator_letters: Option<(Option<char>, Option<char>)>`
  (the Creator's seed letter M and emergency key letter E as the Mint's request had them: captured in the
  Mint, from the same letters that build `--seat-map`, never re-read from the live model) and
  `kit_saved: BTreeMap<(String, String), PathBuf>` (key: header token and role; carried to a new `Minted`
  by `take_result` exactly as `saved_path` is, when `same_card` holds); constants in
  `create/menu/mod.rs`: `BMO_INTRO_6`, `SAVED_AGAIN_WHOLE` ("Saved. Save again…"), `SAVE_KIT_NOTES`,
  `SAVED_AGAIN_KIT`, `KITS_CLOSING_LINE`, `KIT_EMERGENCY_LINE` (the S6-T4 template with `<E>` and `<M>`);
  in `create/texts.rs`: `KIT_TITLE_WITH_ROLE` ("<row title>'s kit (<role>)") and
  `NO_CARD_LINE_EXECUTOR_KIT` (listed in `WALK2_PR3_SPEC`); model methods `save_label()`,
  `kit_save_label(card: usize)`, `kit_save_gate()` (is `save_gate()`), `kit_save_text(card)`,
  `kit_save_dialog_path(home, card)`, `save_kit(card, path, replace) -> SaveResult`, `kit_saved_to(card)`;
  `Step5` gains `closing_line: Option<&'static str>`; mr-gui: the bridge callback `open-kit-save(int)` and a
  `SaveTarget` (`Whole` or `Kit(usize)`) the save dialog's `save` and `replace` callbacks read. Every other
  name follows the existing items.
- TRACE rows: the S6-11 table's Asserts cell and the plan legs below are binding. A plan leg is a case the
  spec decides on a sentence a TRACE row quotes; a case the spec does not decide is a STOP.
- Intermediate commits are not releasable; the PR merges as a whole.

## Deferred minors: disposition (every `s6-*` follow-up)

Machine-read: one `DISP <name> <state> <note>` line per FOLLOWUPS `## s6-` entry. "Parked" means the exact
holder-visible text or the fix is not decided in the spec (so it is not a leg or a row), or the owner
is another stage; the owner is named.

DISP s6-emergency-key-own-kit parked Preset multi-role phase (needs mr to allow a Creator's second role)
DISP s6-spec-ui-pointer closed GREEN G8 (S6-12 item 2)
DISP s6-w66-grown-seed-plates parked the stage that ships grown seeds (S6-8, S6-12 item 3)
DISP s6-staging-ledger-fold parked the coordinator at landing: the staging file and the walk ledger live on other branches (S6-12 item 4)
DISP s6-wording-review parked WORDING_REVIEW, coordinator at landing: S6-W1 to S6-W5 landed (PR 161); S6-W6 (below) and S6-W7 (FOLLOWUPS entry) owed
DISP s6-preset-kit-save parked Preset multi-role phase (S6-13 STOP-1)
DISP s6-spec-r1-m1 parked next S6 spec fold: adds a table row and a sentence to S6-9, a spec change; the answer "None" holds
DISP s6-spec-r1-m2 parked next S6 spec fold: what a stale saved state shows is a product point; a row would choose it
DISP s6-spec-r1-m3 parked WORDING_REVIEW: `s6-wording-review` lists "Save this kit's notes" as S6-W4, so the fix would contradict it
DISP s6-spec-r1-m4 parked WORDING_REVIEW numbering: the coordinator adds S6-W1 to S6-W5 (and S6-W6) at landing
DISP s6-spec-r1-n1 applied S0 E1
DISP s6-spec-r1-n2 applied plan leg of `s6_emergency_plate_line`: letter C is Alice's seed, K her emergency key
DISP s6-spec-r1-n3 parked a11y pass: note only; the gui row finds a saved button by its label and counts labels, so several cards do not confuse it
DISP s6-spec-r2-m1 closed GREEN G2 (ruled by S0 E7 to E9; architect-s6-plan-r2m1.md)
DISP s6-spec-ui-files-written closed GREEN G8 (S6-12 item 8)
DISP s6-spec-r3-m1 applied S0 E2
DISP s6-spec-r3-m2 applied S0 F1 files it; GREEN G2 closes it
DISP s6-spec-r3-m3 applied S0 E5
DISP s6-spec-r3-m4 applied S0 E3
DISP s6-spec-r3-m5 parked next S6 spec fold: adds a Tab-order sentence the spec does not hold; the implementer lays a card out left to right, top to bottom, which gives the fix text's order; no row
DISP s6-spec-r3-m6 parked next S6 spec fold: extends s6-spec-r1-m2 (a kit saved over another kit's file)
DISP s6-spec-r3-m7 parked WORDING_REVIEW S6-W6: Build my own's "Keep a copy" pointer wording is a wording choice (the brief rules: do not choose)
DISP s6-spec-r3-m8 applied base assumption (S6 starts after S5 lands) and the gate's green-docs check
DISP s6-spec-r3-m9 applied S0 E4
DISP s6-spec-r3-n1 parked next S6 spec fold: which rows the sentence cites is a spec wording point
DISP s6-spec-r3-n2 moot the plan finds the pinned-constants list by name (`WALK2_PR3_SPEC`), not by line
DISP s6-spec-r3-n3 applied S0 E6
DISP s6-spec-gate-tmp-leak applied S0 T1
DISP s6-plan-r1-m1 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-m2 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-m3 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-m4 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-m5 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-m6 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-m7 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-n1 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r1-n2 parked the S6 build (deferred-minor, review-s6-plan-r1.md)
DISP s6-plan-r2-m1 parked the S6 build (deferred-minor, review-s6-plan-r2.md)
DISP s6-plan-r2-m2 parked the S6 build (deferred-minor, review-s6-plan-r2.md)
DISP s6-r3-i1 closed GREEN G7 (owed-to-build, architect-s6-plan-r3.md)
DISP s6-r3-i2 closed GREEN G6 (owed-to-build, architect-s6-plan-r3.md)
DISP s6-r3-i3 closed GREEN G8 (owed-to-build, review-s6-plan-r3.md)
DISP s6-plan-r3-m1 parked the S6 build (deferred-minor, review-s6-plan-r3.md)
DISP s6-plan-r3-m2 parked the S6 build (deferred-minor, review-s6-plan-r3.md)
DISP s6-plan-r3-m3 parked the S6 build (deferred-minor, review-s6-plan-r3.md)
DISP s6-plan-r3-m4 parked the S6 build (deferred-minor, review-s6-plan-r3.md)
DISP s6-plan-r3-n1 parked the S6 build (deferred-minor, review-s6-plan-r3.md)
DISP s6-plan-r3-n2 parked the S6 build (deferred-minor, review-s6-plan-r3.md)
DISP s6-no-card-line-executor-kit closed GREEN G2 (filed by S0 F1)
DISP s6-kit-save-target-key parked the next phase that touches create_round.rs (deferred-minor, whole-diff-s6-s1.md M-2, architect-s6-wholediff-i1.md Q2)
DISP s6-whole-diff-s1-n1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s1.md N-1)
DISP s6-whole-diff-s1-n2 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s1.md N-2)
DISP s6-whole-diff-s2-m1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s2.md M1)
DISP s6-whole-diff-s2-n1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s2.md N1)

**S6-W6** (new, for the coordinator's WORDING_REVIEW list): step 5's "Keep a copy" text on Build my own ends
"Each holder needs their own kit's part (step 5 shows which)." but the kits are on step 6 beside the per-kit
Save; the fix needs a Build my own form of that sentence. This plan does not choose it; the build leaves
step 5's text as it is.

## Rows

TRACE rows: the Rule cell (S6-11's Asserts) and its plan legs are binding. All view rows are in
`crates/refugium-view/tests/create_menu.rs`, the gui row in
`crates/mr-gui/tests/create_menu_behaviour.rs`. Every row's RED reason: G1 to G6 rows fail at their first
assertion of S6 behaviour against today's code (`assertion `left == right` failed` or `assertion failed`);
the model methods the rows call that do not exist yet are stubs added by the RED commit
(`unimplemented!()`, so those rows panic "not implemented" at the first call). The G7 row fails at its
first lookup of an element that is not drawn (the title "Backup kits" is drawn since G1's GREEN, so the row
asserts it first and then looks up the first card's "Save this kit's notes" button, which is not found: the
helper panics naming that label). `s6_sealing_follows_heir` passes at its commit (G0). There are 8 view rows and 1
gui row.

**Row index** (machine-read by the gate; one line per row: row, crate, group):

| Row | Crate | Group |
|---|---|---|
| `s6_sealing_follows_heir` | view | G0 |
| `s6_page_title_intro` | view | G1 |
| `s6_two_kit_titles` | view | G2 |
| `s6_executor_kit_plain` | view | G2 |
| `s6_emergency_plate_line` | view | G3 |
| `s6_closing_line` | view | G4 |
| `s6_whole_save_saved_state` | view | G5 |
| `s6_kit_save_writes_notes` | view | G6 |
| `s6_creator_only_kit_save_holds_extra_plates` | view | G6 |
| `s6_kit_page_on_screen` | gui | G7 |

GREENONLY s6_sealing_follows_heir

**Filters** (machine-read: group, crate, test binary, names):

FILTER G0 view create_menu s6_sealing_follows_heir
FILTER G1 view create_menu s6_page_title_intro
FILTER G2 view create_menu s6_two_kit_titles s6_executor_kit_plain
FILTER G3 view create_menu s6_emergency_plate_line
FILTER G4 view create_menu s6_closing_line
FILTER G5 view create_menu s6_whole_save_saved_state
FILTER G6 view create_menu s6_kit_save_writes_notes s6_creator_only_kit_save_holds_extra_plates
FILTER G7 gui create_menu_behaviour s6_kit_page_on_screen

**Tests that change** (machine-read: the three of S6-11, and the one this plan adds with `CHANGE+`;
group = the last group that edits the test; any other existing test failing at a GREEN is a STOP):

CHANGE view create_menu s4_rail_ten_steps G1
CHANGE view create_menu s2_bmo_rail_gates_pages_and_bar G1
CHANGE gui create_menu_behaviour s4c_bmo_step5_mint_button_mints G1
CHANGE+ view create_round create_pr3_texts_are_the_specs G2

Notes on the changes. `s4_rail_ten_steps`: the rail's sixth title and page title 6 become "Backup kits". `s2_bmo_rail_gates_pages_and_bar`:
`m.page_intro(6)` is S6-T2 (not `preset.page_intro(5)`), `page_intro(5)` of the preset is unchanged, and
"Continue to Plate plan" (line 4259 pre-S5) becomes "Continue to Backup kits". `s4c_bmo_step5_mint_button_mints`
presses "Continue to Backup kits" (G1's RED fails it at the missing button). `create_pr3_texts_are_the_specs`
(`tests/create_round.rs`) is data-driven: G2's RED adds `NO_CARD_LINE_EXECUTOR_KIT` to `WALK2_PR3_SPEC` with
SPEC_ui still lacking the text, so it fails until G2's GREEN edits SPEC_ui section 8.3. Unchanged and kept as
regressions (the spec names them): `s4_two_role_kit_lines`, `s4_two_role_kit_lone_owner`,
`s4_minted_who_can_spend`, `s4c_bmo_step6_save_opens_save` (it presses "Save as text file…" before any save)
and every Preset-entry test (`create_page_heads`, `create_action_bar` keep "Plate plan").

### G0: sealing follows the Heir role (S6-5), written GREEN

- `s6_sealing_follows_heir`. As S6-11: an Heir row untouched sends `heir-card <token>=sealed` and its card
  has the bag (F-M01 built without
  m15d's `set_person_heir_card` call, so Bob's Heir mode is never touched; never set it to `HeirCard::Sealed`
  explicitly, which hides the people.rs:70 plant: the panel holds `kit cosigner1 (heir):` and
  `sealed in a tamper-evident bag`, and Bob's `KitCard.sealed` is true); a Co-signer on a Decaying multisig
  (F-M04) gets no bag (no card `sealed`, no line holds the bag text). **This row passes on base; its TRACE row
  says so.** At its commit the implementer shows each half failing once under a scratch plant, then reverts:
  the Heir half with a new Heir row's default set to `HeirCard::Open` (`menu/people.rs`); the Co-signer half
  with `kits.rs`'s `sealed` set true for every kit. Mutants: those two. The commit message carries both
  failing outputs and the passing run. Command (inside the devShell):
  `cargo nextest run --locked -p refugium-view --test create_menu -E 'test(=s6_sealing_follows_heir)' -j 8`
  gives `1 test run: 1 passed`.

### G1: title, intro and rail (S6-1 item 1, S6-2)

- `s6_page_title_intro`. Build my own's `page_title(6)` is "Backup kits" and `page_intro(6)` is S6-T2 exactly;
  the Preset entry's `page_title(5)` and `page_intro(5)` are today's ("What each kit gets" and the step 5
  intro). Plan legs: (a) the Build my own rail title 6 is "Backup kits" and the Preset rail title 5 is "Plate
  plan" (S6-2's rail sentences); (b) the kicker on Build my own's step 6 is "STEP VI OF X" with X as the
  rail's count (S6-1 item 1, unchanged: the leg pins that it stays). Mutant: the title changed in the Preset
  array too (leg (a) and the Preset half fail); the intro left as step 5's.
- Printed RED command (inside the devShell): `cargo nextest run --locked -p refugium-view --test create_menu
  -E 'test(=s6_page_title_intro) | test(=s4_rail_ten_steps) | test(=s2_bmo_rail_gates_pages_and_bar)' -j 8
  --no-fail-fast` gives `3 tests run: 0 passed, 3 failed`; and `cargo nextest run --locked -p mr-gui --test
  create_menu_behaviour -E 'test(=s4c_bmo_step5_mint_button_mints)' -j 8` gives `1 test run: 0 passed, 1
  failed`.

### G2: kit card titles (S6-3, S6-12 item 7)

- `s6_two_kit_titles`. As S6-11: F-M01 gives the four titles of S6-T3 in mr's order; Bob only Heir (one kit):
  "Bob's kit"; a plain card stays "Kit"; each card's spoken label is its title; F-M09: Carol's cards are
  "Carol's kit (Heir)" and "Carol's kit (Executor)", Bob's no-card line is "The card and this heir's key
  plates are in Carol's kit (Executor)."; F-M01: the Executor has one kit and Bob's Heir no-card line is "The
  card and this heir's key plates are in Carol's kit.". A plain card is fed to `kits::read` as the existing
  kit tests feed it (lines `kit <token> (<role>), ...` that do not read, as `s4_two_role_kit_lines` has
  them). Plan legs: (a) the role line under a two-kit person's title is unchanged ("Co-signer · cosigner1 in
  mr's text", "Heir · cosigner1 in mr's text"); (b) the Executor's card titled "Carol's kit" with F-M01, and
  the Creator's "Alice's kit" with no role word. Mutants: the role word added to every title; the two-kit no-card form applied when the Executor has one
  kit; the role word taken from the role line ("Executor" for `helper` mapped wrong, e.g. "Helper").
- `s6_executor_kit_plain`. As S6-11. `kits::read` demotes a kit whose `card: none`
  executor token has no reading `(helper)` kit to a plain card (KIT_PLAIN_TITLE, its notes, no tiles). Mutants:
  demote on any plain card (Alice's card fails); check only a plain `(helper)` card, not an absent one (the last
  leg fails); match the token on any role, not `(helper)` (Carol's Heir kit reads, so the two-kit leg fails).
  Printed RED command: `cargo nextest run --locked -p refugium-view --test create_menu -E
  'test(=s6_executor_kit_plain)' -j 8` gives `1 test run: 0 passed, 1 failed` (panic `Bob's card reads: …`).
- The same GREEN adds `NO_CARD_LINE_EXECUTOR_KIT` text to SPEC_ui section 8.3 directly under the existing
  no-card bullet (the bullet of FOLLOWUPS `s6-no-card-line-executor-kit`, F1), closes that entry, and
  `create_pr3_texts_are_the_specs` passes. The same GREEN re-points the S4 and S5 spec cites the bullet moves and re-runs `scripts/s4-spec-gate.sh` and `scripts/s5-spec-gate.sh`; neither may gain a failure (their output is pasted in the build report).
- Printed RED command: `cargo nextest run --locked -p refugium-view --test create_menu -E
  'test(=s6_two_kit_titles)' -j 8` gives `1 test run: 0 passed, 1 failed`; and `cargo nextest run --locked
  -p refugium-view --test create_round -E 'test(=create_pr3_texts_are_the_specs)' -j 8` gives `1 test run: 0
  passed, 1 failed`.

### G3: the emergency plate line (S6-4)

- `s6_emergency_plate_line`. As S6-11: S6-T4 on Alice's card only (F-M01), after the count line in her card's
  spoken description; with letters C and K picked at step 4 it reads "Keep seed plate K in a different place
  from seed plate C; ..." (**plan leg, s6-spec-r1-n2: letter C is Alice's seed, K her emergency key**);
  none with no emergency key; none when Alice's only seed is the emergency key (F-M08). Plan legs: (a) a
  plain Creator card shows no such line (it holds only mr's lines); (b) the line is absent from Bob's cards
  and Carol's. Mutants: the line shown whenever the Creator has an emergency key; `<E>` and `<M>` swapped.
  (Equivalent in Build my own, not planted: a letter change clears the card, mod.rs `set_seed_letter`; only
  the Creator's kit lists her seed plates.)
- Printed RED command: `cargo nextest run --locked -p refugium-view --test create_menu -E
  'test(=s6_emergency_plate_line)' -j 8` gives `1 test run: 0 passed, 1 failed`.

### G4: the closing line (S6-7)

- `s6_closing_line`. S6-T8 once on Build my own's step 6, after item 6's note (`end_note`) and before "Saved
  to <path>." (the order of the drawn items, read from `Step5` and the model's saved line). Plan leg: the
  Preset entry's step 5 data has no closing line (S6-13 STOP-1) and Build my own's step 5 (Mint) page shows
  none. Mutant: the line shown on the Preset entry.
- Printed RED command: `cargo nextest run --locked -p refugium-view --test create_menu -E
  'test(=s6_closing_line)' -j 8` gives `1 test run: 0 passed, 1 failed`.

### G5: the whole-file Save's saved state (S6-6)

- `s6_whole_save_saved_state`. As S6-11. Plan legs: (a) while a consent the card was minted under is unticked
  after a save, the button is disabled with today's reason and keeps the label "Saved. Save again…" (S6-6
  "Their gate is today's"); (b) the second whole-file save to a new path replaces "Saved to <path>." and the
  label stays; (c) a per-kit save (G6's method) does not change the whole-file label (kept for G6's row;
  asserted there). Mutants: the label tied to the Preset entry too; the saved flag set before the write
  succeeds; the label cleared by a Mint that gives the same card.
- Printed RED command: `cargo nextest run --locked -p refugium-view --test create_menu -E
  'test(=s6_whole_save_saved_state)' -j 8` gives `1 test run: 0 passed, 1 failed`.

### G6: the per-kit Save (S6-6)

- `s6_kit_save_writes_notes`. As S6-11. Plan legs (each is a sentence S6-6 decides): (a) Bob's Co-signer kit
  starts at `kit-notes-<set id>-cosigner1-co-signer.txt` (the role as the header prints it; a hyphenated
  word); mutant: the role mapped to "cosigner"; (b) "Each kit's state is its own": saving Bob's Co-signer
  kit leaves Bob's Heir kit at "Save this kit's notes" with no "Saved to" line; mutant: state keyed by token
  alone; (c) a write that fails (a path in a directory that does not exist) returns the dialog's failure
  text "Refugium could not write <path>: <error>.", the label stays "Save this kit's notes" and no "Saved to"
  line shows; mutant: the state set before the write; (d) a save to an existing path asks the replace
  question and writes nothing; with replace it writes; mutant: the question skipped; (e) the saved file's
  bytes equal `kit_save_text` and "Show this kit's notes" (a plain card: its block); mutant: a trailing line
  break missing on the last line. Printed RED command: `cargo nextest run --locked -p refugium-view --test
  create_menu -E 'test(=s6_kit_save_writes_notes)' -j 8` gives `1 test run: 0 passed, 1 failed`.
- `s6_creator_only_kit_save_holds_extra_plates` (fold I1, after G8: commits `RED I1: …` and `GREEN I1: …`;
  S6-E11). As S6-11. Plan legs: (a) Alice's kit notes hold mr's eight extra-plate lines in mr's order;
  mutant: `step5` calling `kits::read` for Build my own; (b) each prefix counts; mutants: `for seed ` or
  `extra mk1 plate for seat ` dropped from `extra_line`; (c) the preset reader keeps them in
  `other_lines`; mutant: `read` passing `true`. Printed RED command: `cargo nextest run --locked -p
  refugium-view --test create_menu -E 'test(=s6_creator_only_kit_save_holds_extra_plates)' -j 8` gives
  `1 test run: 0 passed, 1 failed` with `Alice's kit notes lack "extra plate, set " (in mr's order)`.

### G7: mr-gui (S6-1 to S6-7 drawn)

- `s6_kit_page_on_screen`. As S6-11. Plan legs (each a sentence S6-6/S6-7/S6-2 decides): Order inside the row: first assert the title "Backup kits" is shown, then find (do not press) the first card's "Save this kit's notes" button by its accessible label, then legs (a) to (e). (The RED fails at that find.) (a) the closing line
  is drawn on step 6 under the "Create ends here" note and above "Saved to <path>."; (b) after a whole-file
  save through the dialog, step 6's bar button and step 5's "Keep a copy" button are found by the accessible
  label "Saved. Save again…"; (c) after one kit's save, exactly one button is found by the label "Saved. Save
  again" (s6-spec-r1-n3: several cards share the name); (d) Bob's two cards are drawn titled "Bob's kit
  (Co-signer)" and "Bob's kit (Heir)"; (e) last, after a second `toggle-consent("--hot-cold-seed")` unticks the consent (no job), pressing a disabled per-kit button (a consent waits) opens no
  dialog (it "ignores clicks"). Mutants: the per-kit button wired to the whole-file dialog; the saved line
  drawn above the buttons row; the closing line drawn above the "Create ends here" note; the K3 line drawn on every card; the reason line drawn on a card.
- Printed RED command (inside the devShell, without `$HOME/.cargo/bin` first): `cargo nextest run --locked -p
  mr-gui --test create_menu_behaviour -E 'test(=s6_kit_page_on_screen)' -j 8` gives `1 test run: 0 passed, 1
  failed`. The screenshot tests stay at 3 passed and no golden changes (the Create round has no golden).

### G8: SPEC_ui, closure, full CI

SPEC_ui section 10.3 "This round" gets S6-12 item 8's two edits (the five-kinds sentence and "the text files
hold role tokens, never names"); section 8.3 gets the pointer "Step 6 of the Build my own entry is specified
in design/SPEC_w14s2_s6_kits.md." directly under S5's pointer (STOP if S5's is absent); `FOLLOWUPS.md`:
`s6-spec-ui-pointer` and `s6-spec-ui-files-written` get `Status: closed (GREEN G8)`; the cite re-points; the
three spec gates re-run; full CI.

## S6-12 map, S6-10 errata and the S6-11 tests

Machine-read: one line per S6-12 item and per erratum, with the step that builds it.

ITEM 1 parked FOLLOWUPS s6-emergency-key-own-kit (Preset multi-role phase); not built
ITEM 2 G8 the SPEC_ui pointer under S5's
ITEM 3 parked FOLLOWUPS s6-w66-grown-seed-plates (the grown-seed stage); not built
ITEM 4 parked FOLLOWUPS s6-staging-ledger-fold (other branches); not built
ITEM 5 parked FOLLOWUPS s6-wording-review (coordinator at landing, with S6-W6); not built
ITEM 6 parked FOLLOWUPS s6-preset-kit-save (Preset multi-role phase); not built
ITEM 7 G2 the two-kit no-card line: SPEC_ui bullet, `NO_CARD_LINE_EXECUTOR_KIT`, the pinned list
ITEM 8 G8 SPEC_ui section 10.3's five kinds

ERRATUM S6-E1 G1 page title, rail title and intro
ERRATUM S6-E2 G2 two-kit card titles
ERRATUM S6-E3 G0 sealing follows the Heir role (the regression row; the staging-file fold is ITEM 4)
ERRATUM S6-E4 G5 the whole-file Save's saved state (and G6 for the per-kit Save)
ERRATUM S6-E5 G4 the closing line's place
ERRATUM S6-E6 G3 no spec text contradicted; the line is the addition
ERRATUM S6-E7 G2 the two-kit no-card line (the first "S6-E7"; the second is E8 after S0 E2)
ERRATUM S6-E8 G0 no spec text affected (W65, W66): nothing to build
ERRATUM S6-E9 G8 SPEC_ui section 10.3 (the per-kit file is a fifth kind)
ERRATUM S6-E10 G2 a no-card line naming an unreadable Executor kit: that kit is plain too
ERRATUM S6-E11 G6 mr's extra-plate lines belong to the Creator's kit (fold I1, architect-s6-wholediff-i1.md)

## Coverage map

`design/PLAN_w14s2_s6-coverage.tsv`: one line per normative sentence of S6-1 to S6-8: a quote (one spec line,
occurring exactly once), the section, the row. The row is an index row, `existing:<test fn>`,
`GATE:<id>` (an S6-9 mr-row, verify-row or mr-cmd the spec gate runs, or `walk-texts`, the gate's comparison
of the `text S6-T..` blocks with the walk notes) or `NOT:<owner>`, several joined by commas. The gate checks
that each of the spec's 48 units (paragraph, list item, table row, fenced block) has a line, every quote
occurs, every row resolves, and every S6-11 test is used by some line. A unit with several sentences has
one line per sentence the author listed; the checker cannot see a sentence the author left out. Not this
plan's: S6-1 items 2 and 5, and item 4 but for its extra-plate lines (unchanged from step 5, SPEC_ui section 8.3); the PROVISIONAL words (WORDING_
REVIEW); W63 and W66 (S6-8: no change, grown-seed stage).
Before S0 runs, the checker reads the spec with S0's E7 to E9 applied in memory, so the E7 coverage line (which quotes the E7 paragraph) and the 48th unit are checked now and again after S0 (E1 to E6 change no quote).

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| Follow-up | Closed by |
|---|---|
| `s6-spec-ui-pointer` | GREEN G8 (the pointer under S5's) |
| `s6-spec-ui-files-written` | GREEN G8 (section 10.3) |
| `s6-no-card-line-executor-kit` | GREEN G2 (filed by S0 F1) |
| `s6-spec-r2-m1` | GREEN G2 (ruled by S0 E7 to E9) |

Each closing GREEN sets `Status: closed (GREEN <id>)` on its entry. S6-12 items 1, 3, 4, 5, 6 are already
`deferred` or `deferred-minor` and stay parked (table above).

## Gates

`scripts/plan-w14s2-s6-gate.sh` (header lists its environment). Run it from the worktree root inside the
devShell (cargo-deny and MinGW-w64 come only from it):
`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md SPEC_UI=design/SPEC_ui_refugium_wallet.md
CARGO_TARGET_DIR=/scratch/cache/w14s2-s6-build-out/target scripts/plan-w14s2-s6-gate.sh <mode> >
/scratch/cache/w14s2-s6-gate.out 2>&1`, then `grep -E '^(FAIL|RESULT)' /scratch/cache/w14s2-s6-gate.out`
(PLAN, SPEC and COV default to this plan, the spec and the coverage map; they are on `CODE_DOCS` in
`ci/run-decision.sh` and in both `ci.yml` filters). Modes: `static` (parts 1 to 3), `build` (part 4), `red
<group>` (the group's FILTER rows and CHANGE tests exist and ALL fail; `red G0` expects them all to pass),
`green` (everything). Parts:

1. Plan checks (`scripts/plan-w14s2-s6-check.py`): the row index equals S6-11's new tests, none twice;
   the CHANGE lines equal S6-11's existing tests plus the CHANGE+ line; FILTER counts; the coverage map
   is complete and every row resolves; S6-12 items and S6-10 errata have lines; every `s6-` follow-up has
   a DISP line; E1 to E9 (before S0 the old text, after it the new).
2. The spec gate: `scripts/s6-spec-gate.sh` and its `--self-test`, against the installed `mr` (93643997 or
   later) and `mnemonic`, with `TMPDIR` in the gate's output directory (after S0 that directory must be
   empty: T1).
3. Red proofs: the checker on broken copies (a deleted coverage line, a bad quote, a bad row, a wrong row
   name, a removed DISP line, a removed CHANGE line, a removed ITEM line, a removed ERRATUM line) each exits
   1 with its failure line.
4. Build state: the mr-codec pin is unchanged (93643997 or a descendant); `cargo nextest list -T human` for
   each FILTER gives its count (and the count is shown to see 2 of 2 built names and 1 with a name missing);
   every CHANGE test exists; the twins check (zero "Plate plan" hits in `create_menu.rs` and
   `create_menu_behaviour.rs` once G1 is green, outside `s6_page_title_intro` (its Preset legs name the Preset's titles)).
5. Run (green mode): each group's filter and its CHANGE tests pass (1, 1 view + 1 gui, 1 + 1, 1, 1, 1, 1 and
   1 tests; G0 1 test); the checker with `--want-post-edits --want-green-docs` (SPEC_ui holds the pointer
   under S5's, the bullet, section 10.3); full CI as RULES "Builds and tests" says: `cargo fmt --all
   --check`; `cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`; `cargo test
   --locked --workspace --doc`; `cargo clippy --locked --workspace --all-targets -- -D warnings` and with
   `--target x86_64-pc-windows-gnu`; the policy job's `scripts/deny.sh --self-test`, `scripts/codec-check.sh`
   and `--self-test`, `scripts/check-unwrap-deny.sh`, `ci/run-decision-test.sh`, `ci/code-docs-check.sh`;
   the mutation self-tests are those `--self-test` runs plus the spec gate's `--self-test`. The build's own
   gate is full CI plus the controller's mutation gate (G8).

**Does not cover:** whether a row's expected text is what the spec means beyond the quoted texts; screen
layout, wording as drawn, spoken text, the not-allowed cursor and styling (only the build's reviewer; no
golden draws the Create round); a spec sentence the coverage author did not list; the xvfb job and the
real-window tests (`scripts/xvfb-tests.sh` needs Xvfb; run on CI), the regtest job and the Windows job (CI
on the head); the planted-mutant runs at each GREEN (the report lists them); the parked follow-ups; the
Preset flow beyond the existing tests; the E3 cite (it has no "(at", so the spec gate does not read it); the
toolkit manual (no change).
