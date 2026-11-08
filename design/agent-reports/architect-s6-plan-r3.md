architect s6-plan-r3: 2 answered; 0 prior rulings changed

# Architect ruling: S6 plan r3 I-1 and I-2 (rw#78, review-s6-plan-r3.md at 3b3bc0d)

Scratch: a detached worktree at build/w14s2-s5 0e42f95 (S5's final head, after 62e62d0), its own
CARGO_TARGET_DIR, cargo 1.92.0, `--locked`, nextest. Worktree and target removed afterwards. Nothing in
/scratch/cache/w14s2-s6-plan was edited except this report.

## Ruling: one fixture, F-M01C, for every consent leg (I-2) and for the whole gui row (I-1)

F-M01C = F-M01 (`m15d()`) plus an Everyday refuge whose one path is a Multisig of Alice alone. Alice's
seed B can then spend alone at once and is also a key of the Vault's Multisig, so mr refuses it naming
`--hot-cold-seed`. Ticking the consent gives a card minted under it, with F-M01's four kits: Bob's two
cards, and Alice's kit listing seeds B and F (the K3 line). That one setup reaches G5 leg (a), G6's
"while a consent waits" sentence and G7's legs (a) to (e). Why one fixture: a single definition serves
the view rows and the gui row, so the plan text and the build stay smaller, and it is the only candidate
that has a consent, two kits for one person and an emergency key all at once.
Rejected: the reviewer's I-2 candidate (S4-M03, `hc_model`). It runs too (below), but it has two kits
and no emergency key, so G7 would still need a second fixture. Rejected: the reviewer's I-1 text as
written. It names no consent fixture that reaches Minted, and it misses the second tip reply (below).
Rejected: a test seam that injects a model into the shell. It adds production code to save test code.

### Evidence (run on 0e42f95)
- View (scratch rows in create_menu.rs; `cargo nextest run --locked -p refugium-view --test create_menu
  -E 'test(/^arch_/)' -j 4`): `2 tests run: 2 passed`.
  - F-M01C, first Mint: `mint_shown()` is `Shown { state: Refused, lead: ["mr: seat @0's seed alone
    spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds
    that quorum key too; pass `--hot-cold-seed` to accept"] ...}`. `refused()` was `None`, so a test that
    reads `refused()` would wrongly see no refusal. The reviewer's text did not say this.
  - After `tick_consent(Consent::HotColdSeed, ..)` (mod.rs:3337): Minted. Its headers are
    `kit creator (creator):`, `kit cosigner1 (co-signer):`, `kit cosigner1 (heir):` with
    `card: none (the card and the mk1 plates are with executor helper1)`, and `kit helper1 (helper):`.
    The Creator's plates are `ms1 plate of seed B` and `seed F`. The panel also has the line
    `warning: `--hot-cold-seed`: ...`.
  - `save_gate()` is enabled after the tick. After `untick_consent` it is `enabled=false`, with
    `reason=Some("Switch to Advanced and tick the consent again to save this card.")`. Build my own
    starts in Guided (`level=Guided`), so this is "today's reason" (mod.rs:3637-3652).
  - S4-M03 also gives refused, then Minted, then the gate off, but only kits creator and cosigner1.
- GUI (scratch row in create_menu_behaviour.rs; `cargo nextest run --locked -p mr-gui --test
  create_menu_behaviour -E 'test(/^arch_/)' -j 2`): `1 test run: 1 passed`.
  - The bridge-built F-M01C reached step 5 with Mint enabled. Mint gave `minted=false` and one consent
    offer, "I accept: Alice's seed can spend alone at once or within about 15 days, and is also one key
    of a multisig." (unticked, enabled).
  - First run: `toggle-consent` failed with "Refugium cannot reach Bitcoin Core: no node answers at
    127.0.0.1:38332...". `ScriptedCore::reply` pushes onto a queue (refugium-node fake.rs:103-107).
    `script()` pushes one GetBlockchainInfo reply and the Mint uses it. After a second reply was pushed,
    it passed.
  - At step 6, `kit-cards` held four cards. Tokens and role lines: creator "Creator · creator in mr's
    text" (5 plates); cosigner1 "Co-signer · cosigner1 in mr's text" (5 plates); cosigner1 "Heir ·
    cosigner1 in mr's text" (1 plate, no-card line "The card and this heir's key plates are in Carol's
    kit."); helper1 "Executor · helper1 in mr's text". `save-enabled=true`.
  - A second `toggle-consent("--hot-cold-seed")` unticked it with no job (create_round.rs:379-390):
    `minted=true save-enabled=false`, and `bar-reason` read "Switch to Advanced and tick the consent
    again to save this card."
  - Bridge encodings, checked in mr-gui src/create_round.rs:
    - ids are raw: `row_id`, `refuge_id`, `path_id` (:540, :1107-1113);
    - `set-seed-letter` takes a 1-based index into `build_seeds()` (:1179-1188);
    - an Heir card mode is `"executor:<id>"` (:544-553);
    - `tick-role`, `add-refuge` and `picker-choose` take the index in `Role::ALL`, `Band::ALL` and
      `PathKind::ALL`;
    - `set-path-field` field 1 is the Wait (:1215-1226).
  - The mr-gui test file compiled with `#[path = "../../refugium-view/tests/support/menu_records.rs"]`.

## Fix texts (PLAN_w14s2_s6.md; apply verbatim, in this order)

Each OLD string occurs once (checked with grep -c = 1 on 3b3bc0d).

FIX 1 (I-1), line 136. OLD:
`in-process, in-memory I/O), never the `mr` binary, a node or a network. The gui row uses the existing`
NEW:
`in-process, in-memory I/O), never the `mr` binary, a node or a network. The gui row (G7) uses`

FIX 2 (I-1), line 137. OLD:
`  `script()`, `open_bmo`, `bmo_ready_at_step5` and `settle` helpers with the scripted node. A per-kit or`
NEW:
`  `script()`, `open_bmo` and `settle` with the scripted node and builds F-M01C on screen in a new helper `fm01c_on_screen(app: &AppWindow) -> CreateModel` (not `bmo_ready_at_step5`: its `one_seed_state` is Alice alone, one seed, no consent). Each `CreateBridge` call is mirrored on a `twin()` model, and the bridge gets the twin's raw ids (`RowId.0`, `RefugeId.0`, `PathId.0` as `i32`; `add-person`'s returned id is asserted equal to the twin's). Step 2: `set-person-name` Alice (`people()[0]`); Bob (`add-person`, `set-person-name`, `tick-role` with the `Role::ALL` index of Co-signer, then of Heir); Carol (Helper); `set-person-heir-card(<bob>, "executor:<carol id>")`. Step 3: `add-refuge` (the `Band::ALL` index) Vault, then three paths, each by `open-picker`, `picker-tick`, `picker-choose` (the `PathKind::ALL` index) and `picker-add`: a Multisig of Alice and Bob, an Emergency key of Alice, and a Primary heir of Bob; `set-path-wait-on(p, true)` and `set-path-field(p, 1, ..)` set the Emergency path to 61215 and the Primary heir path to 26280; then the Everyday refuge and its Multisig of Alice alone. Letters B, M, F, G go to Alice's seed, Bob's Co-signer seed, Alice's emergency key and Bob's Heir seed by `set-seed-letter` (1 plus the index in `build_seeds()`), through H, I, J, K first, as `letters` does. Step 4 (`settle` after `open-step(4)`): `edit-key` for each of the twin's `seat_count()` seats with the record `fill_keys` uses (the file includes `crates/refugium-view/tests/support/menu_records.rs` by `#[path = "../../refugium-view/tests/support/menu_records.rs"]`), `set-sibling(true)`, and `toggle-first-word` for each of `get_first_words()`. Step 5: `settle`; Mint is enabled. The row presses `mint` and `settle`s: refused, not Minted, one consent offered. It then pushes a second GetBlockchainInfo reply, the one `script()` pushes, because the scripted core's replies are a queue and the Mint used the first (without it the consent's job fails "cannot reach Bitcoin Core"). It calls `toggle-consent("--hot-cold-seed")` and `settle`s (Minted), then `open-step(6)` and `settle`, and asserts that `kit-cards` holds four cards, two with the token `cosigner1`, before any leg. A per-kit or`

FIX 3 (I-2), line 145. OLD:
`  Emergency key path, her only seed the emergency key F; Bob Heir G). Each fixture's test first asserts`
NEW:
`  Emergency key path, her only seed the emergency key F; Bob Heir G); **F-M01C** (every consent leg: G5 leg (a), G6's "while a consent waits" sentence, all of G7) is F-M01 plus an Everyday refuge whose one path is a Multisig of Alice alone (after `m15d()`: `let e = m.add_refuge(Band::Everyday).unwrap(); add_path(&mut m, e, &[a], PathKind::Multisig);`). Then `ready` and `mint_now(&mut m, &RealApi)`: mr refuses it (`mint_shown()` has state `Refused` and its lead names `--hot-cold-seed`; `refused()` stays `None`, so do not read it). A new helper `tick_now(&mut m, Consent::HotColdSeed)` repeats `mint_now`'s `connected(324_700)` and its tip reply (`tip_reply_at(NOW, 324_700, u64::from(TIP_TIME))`), then runs `big(|| m.tick_consent(c, &mut node, &mut core, &CLOCK, &RealApi)).unwrap()`. It gives Minted under the consent. `untick_consent(Consent::HotColdSeed)` then makes the consent wait: Build my own starts in Guided, so `save_gate().reason` is "Switch to Advanced and tick the consent again to save this card.". F-M01C's headers are `kit creator (creator):`, `kit cosigner1 (co-signer):`, `kit cosigner1 (heir):` with `card: none (the card and the mk1 plates are with executor helper1)`, and `kit helper1 (helper):` (run on the S5 head 0e42f95, architect-s6-plan-r3.md). Each fixture's test first asserts`

FIX 4 (I-1, G7 leg (e)), line 388. OLD:
`(e) pressing a disabled per-kit button (a consent waits) opens no`
NEW:
`(e) last, after a second `toggle-consent("--hot-cold-seed")` unticks the consent (no job), pressing a disabled per-kit button (a consent waits) opens no`

FIX 5 (DISP lines; the plan check needs one for each `## s6-...` FOLLOWUPS head, check.py:252-260).
Line 213. OLD:
`DISP s6-plan-r2-m2 parked the S6 build (deferred-minor, review-s6-plan-r2.md)`
NEW (three lines):
`DISP s6-plan-r2-m2 parked the S6 build (deferred-minor, review-s6-plan-r2.md)`
`DISP s6-r3-i1 closed GREEN G7 (owed-to-build, architect-s6-plan-r3.md)`
`DISP s6-r3-i2 closed GREEN G6 (owed-to-build, architect-s6-plan-r3.md)`

## FOLLOWUPS (design/FOLLOWUPS.md, appended at the end; one `owed-to-build` line each)

The slugs are lowercase (`s6-r3-i1`, not the brief's `s6-r3-I1`). check.py:252 reads heads with
`^## (s6-[a-z0-9-]+)$`, so an uppercase head would escape the DISP check without being flagged.

```
## s6-r3-i1

- Tier: S6 (mr-gui Create step 6)
- Status: owed-to-build
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md I-1; ruling architect-s6-plan-r3.md
- Owed: G7 s6_kit_page_on_screen builds F-M01C through the bridge (`fm01c_on_screen`, with the second GetBlockchainInfo reply before `toggle-consent`) and unticks the consent for leg (e); RED row: G7's printed command `cargo nextest run --locked -p mr-gui --test create_menu_behaviour -E 'test(=s6_kit_page_on_screen)' -j 8` gives `1 test run: 0 passed, 1 failed`; closed by GREEN G7.

## s6-r3-i2

- Tier: S6 (mr-gui Create step 6)
- Status: owed-to-build
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md I-2; ruling architect-s6-plan-r3.md
- Owed: F-M01C and `tick_now` in create_menu.rs serve G5 leg (a) and G6's "while a consent waits" sentence (refusal read from `mint_shown()`, not `refused()`); RED rows: G5's and G6's printed commands (`-E 'test(=s6_whole_save_saved_state)'`, `-E 'test(=s6_kit_save_writes_notes)'`) each give `1 test run: 0 passed, 1 failed`; closed by GREEN G6.
```

The printed RED commands are unchanged; the fixes change the rows' setup, not their commands. Fold
needed: yes (FIX 1 to 5 and the FOLLOWUPS block). After the fold, run `scripts/plan-w14s2-s6-gate.sh
static`: the DISP lines and FOLLOWUPS heads must stay paired.

## Open questions
None. These are fixture choices, which are within the plan's remit; no holder text changes.

Essential files
- design/PLAN_w14s2_s6.md:134-147, 207-214, 356-362, 383-394
- crates/mr-gui/src/create_round.rs:240-300, 345-390, 540-553, 1107-1230 (S5 head 0e42f95)
- crates/mr-gui/tests/create_menu_behaviour.rs:28-131, 707-716, 1116-1131 (0e42f95)
- crates/refugium-view/tests/create_menu.rs:34-66, 601-646, 1709-1727, 2541-2545, 3234-3241, 3429-3461, 3581-3603, 3720-3729 (0e42f95)
- crates/refugium-view/src/create/mod.rs:3305-3365, 3599-3606, 3637-3652 (0e42f95)
- crates/refugium-node/src/fake.rs:103-108
- scripts/plan-w14s2-s6-check.py:252-265

Counts: 2 answered (I-1, I-2); 0 prior rulings changed; 5 fix texts; 2 FOLLOWUPS entries; fold needed.
