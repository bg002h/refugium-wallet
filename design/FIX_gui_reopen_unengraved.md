# FIX_gui_reopen_unengraved: opening a minted setup with no engraving recorded asks whether to continue it in Create or open it in Restore

- Track: small fix (RULES-main "Process"). It touches only refugium-wallet (refugium-view and mr-gui). It adds two texts (T30, T31), three button labels, one list kind word and one record kind (0x000A). It changes no `mr` or `md-cli` flag or printed text, so the toolkit manual does not change.
- Base: refugium-wallet `02fa78a` (origin/main, "Merge pull request #120"). Line numbers below are from the base unless a cite says `@9565dc06`.
- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-16.
- Source: Brian's walk of 2026-11-16 and his ruling (coordinator `status/mrgui-open-save-walk.md` notes 1 to 5). Recon: coordinator `agent-reports/recon-mrgui-reload-sidebar.md`. Today a Create-made finished setup always opens in Restore on step 3, Plates (`saveload/model.rs:1418-1426`, `restore/draft.rs:118-130`, `mr-gui/src/save_load.rs:553-562`), and the Mint's save removes the Create draft record (`saveload/items.rs:225-246`, spec §SL-11). That matches the spec. Brian rules that the spec changes.
- Ruling (Brian 2026-11-16, binding): opening a saved setup that is minted, with no engraving recorded, ASKS the holder to choose. "Continue at <step>" goes to the Create rail on the step after Check and mint, with Engrave next (still disabled in this build). "Open in Restore" does what the app does today. A Create draft saved before Mint still reopens on its saved step (§SL-5, unchanged).
- Brian's priorities, used for every decision below: correct results first, then the fewest holder steps, then the lowest build cost.

## 1. Decisions (each one is binding on the build)

| # | point | decision | why |
|---|---|---|---|
| D1 | What lets Open tell "minted, not engraved" apart | A finished setup (item kind 3) made by a Mint keeps its Create draft record (0x0002) and gains a Mint replay record (0x000A). It "can continue" when it holds exactly one of each, the draft loads (§SL-5) and the replay record is valid (D2). No item kind is added. | To show Plate plan, Create needs the Minted state, and that state needs the inputs and the Mint's tip. A new item kind would make 02fa78a hide the item, or show T14 when it is the only item (§SL-9 "any other item is kept byte for byte, never listed"). Keeping kind 3 lets old builds open the item in Restore exactly as they do today |
| D2 | Mint replay record bytes | Kind 0x000A, home tier 2, 25 bytes: the tip the Mint's call used (`MintedView.tip`: its blocks, then its median time, each a u64 LE), then the clock the Mint's request was built with (`CreateModel.now` when the Mint's job started, Unix seconds, u64 LE; Build my own's shapes file and its dates read it, run.rs:155-162, path.rs:478-500), then one consents byte (the consents the card was minted under: bit 0 same_seed, bit 1 reorder_slot, bit 2 lockup_slot, bit 3 lockup_no_window, bit 4 hot_cold_seed, in `Consent::index` order at `create/mod.rs:193-201`; bits 5 to 7 zero). A record with any other length, or with bits 5 to 7 set, is not valid | The Create draft holds no consent tick and no tip (§SL-4). The card does not depend on the tip, but its kit notes do (`saveload/model.rs:1360`, SL-E31). So the stored tip gives back the same kit notes, the same set line and the same rail |
| D3 | How Continue rebuilds the Minted card | It makes Mint's `api::create` call again, at the stored tip, clock and consents (the model's `set_now` is the stored clock for the call and for reading its result; the next redraw sets the live clock again, as for a session that crosses a date, mod.rs:3455-3463) and with the draft's inputs, on a worker thread with the codec stack. It makes no Core call and needs no node. It accepts the result only if the card's strings equal the 0x0004 lines and its digest equals the 0x0005 record and its kit notes equal the 0x0009 record. Any other result gives T31 | The card is never computed from text the app has stored, and a card that differs from the one saved in the file is never shown as this setup's card. mr-codec 3815bb4e's `create` reads no RNG: a grep of `crates/mr-codec/src` for OsRng, getrandom, thread_rng and `rand::` finds nothing. A later mr-codec pin that changes the card gives T31, never a wrong card |
| D4 | Which step Continue opens | The step after Check and mint: step 5 "Plate plan" for a preset (9-step rail) and step 6 "Backup kits" for Build my own (10-step rail, `create/menu/mod.rs:38-49`). The draft's saved `step` field is not used | Brian: "step 5 Plate plan, Engrave next". In Build my own the same place is step 6 |
| D5 | Texts and buttons | T30 and T31 as in S4. The buttons, in this order: "Continue at <step>" (primary, *default*), "Open in Restore", "Go back" | Continuing is what Brian asked for, so it is the default. "Go back" is the save dialogs' cancel word |
| D6 | While Continue runs | The message line reads T12 "Opening…" and all three buttons are disabled, so pressing twice runs one call | Reuses an existing text |
| D7 | Continue fails | T31 shows in the message line. "Continue at <step>" stays disabled while this question shows, and the other two buttons are enabled. Create and Restore are left as they were | Correct results first: the holder still reaches the wallet in one press |
| D8 | "Go back" and closing | From the list, the list shows again and the file stays open. From a direct open (a file with one item), the file closes as the list's "Go back" closes it (`model.rs:1242-1247`). Closing the window while the question shows (a call running included) asks no close question and writes nothing. No Escape binding is added (the other save/load modals have none) | No item is open and nothing is unsaved |
| D9 | Asked again | The question is asked at every open of an item that can continue, from the list or directly, whatever the earlier answer was. The answer is never written | Nothing records engraving, so the item is still minted and not engraved |
| D10 | Partial engraving | This build cannot record engraving: Engrave is a disabled stub. However many plates the holder has engraved outside the app, the item asks, and Continue opens D4's step. Whoever specifies the Engrave step owns its progress record, and decides when an item stops asking (FOLLOWUPS `reopen-unengraved-engrave-progress`) | Nothing in this build can record engraving progress |
| D11 | A damaged file | A Create-made finished setup whose 0x0002 or 0x000A record is missing or invalid (a damaged file: no file made by an earlier build is read, so nothing else can lack them) cannot continue. It fails closed and opens as today: Restore on step 3, with no question. Its inputs are not there, so nothing can rebuild Plate plan | Correct results: never ask a question whose Continue cannot work |
| D12 | New files opened by old builds | 02fa78a reads 0x0004, 0x0005, 0x0006 and 0x0007 only (`restore/draft.rs:25-42`), so it opens the item in Restore as today. A finished setup is never written (§SL-10), and every other save keeps each record in its place (§SL-2), so 0x0002 and 0x000A survive | Compatible both ways with no version bump |
| D13 | The list row | A setup that can continue shows the kind "Minted Refugium, engraving not recorded" and the step "Step 5: Plate plan" (preset) or "Step 6: Backup kits" (Build my own). Open only, no Delete | The holder sees the state before opening it. Delete stays refused (§SL-9: such a setup records cards that exist) |
| D14 | After Continue | The open item is the finished setup in Create (shape `SetupCreate`, as just after a Mint). §SL-11's rules after a Mint then hold unchanged. Moving between steps, a first-word tick and a Mint again that gives the same card write nothing. A change that clears the card starts a new Create draft item, and the finished setup keeps its two records (so it asks again next time). The card counts as saved, and the save line reads T2 | Reuses the live after-Mint path: no new save rule |
| D15 | Privacy | The kept 0x0002 is home tier 2, like any Create draft. It holds the inputs the file already held before the Mint (people's names included: Plate plan's kit titles need them, `create/mod.rs:4236-4250`) | Continuing needs those inputs, and Brian ruled continuing |

No STOP: every point above follows from the ruling and the three priorities.

## 2. Spec delta (design/SPEC_gui_save_load_v0.md, applied in the GREEN commit)

S1, §SL-9 "The list", after the sentence ending "`YYYY-MM-DD HH:MM`." insert:
> A finished setup that can continue (§SL-11 "Continuing a minted setup") shows the kind "Minted Refugium, engraving not recorded" and, as its step, the step its Continue opens: "Step 5: Plate plan" for a preset's setup, "Step 6: Backup kits" for Build my own's; its row has Open only.

S2, §SL-10 "Finishing", append to the paragraph:
> A finished setup that can continue asks §SL-11's question T30 first, and its "Open in Restore" opens it as this paragraph says.

S3, §SL-11 "After a Mint, an open Create draft": the clause "the item's Create draft record (kind 0x0002) is removed." becomes:
> the item keeps its Create draft record (kind 0x0002), holding the draft as it was when the Mint's save wrote it, and gains a Mint replay record (kind 0x000A, home tier 2, 25 bytes: the tip of the Mint's call, its blocks and then its median time, then the clock the Mint's request was built with (Unix seconds), each a u64 LE, then one byte of the consents the card was minted under, bit 0 same_seed, bit 1 reorder_slot, bit 2 lockup_slot, bit 3 lockup_no_window and bit 4 hot_cold_seed, bits 5 to 7 zero). Every finished setup a Mint makes, through T24's Save, from an open Create draft or as a second finished setup, holds these two records.

S4, §SL-11: a new paragraph before "**The card's close question.**":
> **Continuing a minted setup.** A finished setup can continue when it holds exactly one Create draft record, which loads as §SL-5's Create draft does, and exactly one Mint replay record, of 25 bytes with bits 5 to 7 of its last byte zero; any other finished setup opens as §SL-10 says, with no question. Opening one that can continue, from the list or directly, opens no item and asks, in a modal, T30 "<name> is minted, and no engraving is recorded. Continue at <step>, or open it in Restore to watch its wallet?" (its `<name>` the item's name, §SL-9, and its `<step>` the title of the step Continue opens: "Plate plan" for a preset's setup, "Backup kits" for Build my own's) with "Continue at <step>" (primary, *default*), "Open in Restore" and "Go back", in that order. This version records no engraving (Engrave is not built), so every such setup asks at every open, however many plates were engraved, and the answer is never written. "Continue at <step>" shows T12 "Opening…" in the question's message line with its three buttons disabled, loads the Create draft, and makes the Mint's mr call again off the event loop, with no node call, at the replay record's tip, clock and consents, with those consents ticked in Create as the card was minted under them. If that call cannot start, the question's three buttons are enabled again, its message line is empty, and a press of "Continue at <step>" tries again. When that call gives a Minted card whose strings, digest and kit notes equal the item's card text, digest and kit notes records, the question closes and Create shows that card on step 5 (Plate plan), step 6 (Backup kits) for Build my own, as after that Mint; the finished setup is the open item, the open writes nothing, the save line reads T2, and the card counts as saved. Any other result shows T31 "This version of Refugium Wallet cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet." in the message line, disables "Continue at <step>" while this question shows, enables the other two buttons, and leaves Create and Restore as they were. "Open in Restore" opens the item as §SL-10 says. "Go back" opens no item: from the list, the list shows again; from a direct open, the file closes as the list's "Go back" closes it. Closing the window while the question shows asks no close question and writes nothing. After Continue, this section's rules after a Mint hold: a change that clears the card starts a new Create draft item and the finished setup keeps its records.

S5, §SL-14 TRACE: add the fourteen rows of section 3 (Rule, Spec sentence, Expected behaviour, phase 5). Keep `sl5_create_made_opens_plates`, and change its Expected behaviour to "A finished setup made by Mint, answered Open in Restore, opens Restore on step 3 with the card and digest filled and no plates". Keep `sl5_draft_replaced`, and change its Expected behaviour to "After Mint the item holds the card, the digest, kit notes equal to the text-file save's text, the kept draft and the replay record, kind finished setup".

S6, §SL-15 Errata, append:
- **SL-E33 (Brian 2026-11-16, reopen walk).** §SL-11 (at design/SPEC_gui_save_load_v0.md@origin/main:L428 "the item's Create draft record (kind 0x0002) is removed") becomes "the item keeps its Create draft record (kind 0x0002) … and gains a Mint replay record (kind 0x000A …)". Why: Brian ruled that a minted setup with no engraving recorded can be continued in Create, and only the kept inputs and the Mint's tip and consents can rebuild its Minted card.
- **SL-E34 (Brian 2026-11-16, reopen walk).** §SL-10 (at design/SPEC_gui_save_load_v0.md@origin/main:L403-L405 "Restore opens on step 5 (Check); a finished setup with no plate record (a Create-made one,") gains: a finished setup that can continue asks T30 first, and only its "Open in Restore" opens it so (§SL-11 "Continuing a minted setup"). Why: Brian's ruling, "ask on open".

(The `@origin/main` line numbers are those at 9565dc06, the gate's SL_BASE_REV, which is where the gate reads them: `git show 9565dc06:design/SPEC_gui_save_load_v0.md`, line 428, and lines 403 to 405.)

S7, §SL-16 Rulings record, append the row `| Brian 2026-11-16, reopen walk: ask on open for a minted, unengraved setup | Yes: SL-E33, SL-E34 |`.

S8, §SL-17 "Existing tests that change", append the rows of section 5 in the table's `crate file::fn` form.

S9, §SL-19, first bullet: after "T28 and T29" add "T30 and T31". Second bullet: add "the question's buttons "Continue at <step>" and "Open in Restore"". Third bullet: add "the list kind "Minted Refugium, engraving not recorded"". All three are auto-approved (wordings deferred). `saveload-wording-review` carries them to the master list, as it already does for the other §SL-19 texts (refugium-wallet has no `design/WORDING_REVIEW.md`).

S10, §SL-18 item 2: "the errata SL-E1 to SL-E32 are folded" becomes "the errata SL-E1 to SL-E34 are folded", and after the item's last sentence ("…with phases 5 and 4.") add:
> SL-E33 and SL-E34 land with FIX_gui_reopen_unengraved (phase 5) and edit only this spec.

## 3. Rows (TRACE rows, phase 5; tests carry these names exactly)

Model rows go in `crates/refugium-view/tests/save_file.rs`, and the GUI row goes in `crates/mr-gui/tests/save_load_behaviour.rs`. "Preset" means the `example()` model. "BMO" means `bmo_mintable()`. Both are minted with `CardApi` at `support::TIP_HEIGHT`/`TIP_TIME` and no consent ticked (`sl5_continue_consented` ticks one, as its text says).

| Rule | Spec sentence (verbatim in S1 to S4) | Expected behaviour |
|---|---|---|
| sl5_mint_keeps_inputs | the item keeps its Create draft record (kind 0x0002), holding the draft as it was when the Mint's save wrote it | Preset and BMO, Mint in an open file: the item (kind 3) holds one 0x0002, tier 2, equal to `to_draft()` right after the Mint, and one 0x000A, tier 2, equal to TIP_HEIGHT u64 LE, TIP_TIME u64 LE, NOW u64 LE, 0x00 |
| sl5_t24_save_keeps_inputs | Every finished setup a Mint makes, through T24's Save, from an open Create draft or as a second finished setup, holds these two records. | T24's Save (`first_save_create`): the same two records. Leg: Mint, clear the card (step-2 name change), Mint again: the second finished setup holds its own pair, and the first keeps its own |
| sl5_reopen_asks_first | Opening one that can continue, from the list or directly, opens no item and asks | Preset, one-item file, `open_both`: ok, `is_open()` true, `item_open()` false, Restore's and Create's drafts equal those of new models (T30's text is pinned by `sl5_gui_reopen_question`) |
| sl5_reopen_list_row | shows the kind "Minted Refugium, engraving not recorded" | Preset setup and a Create draft: row 0 is ("Minted Refugium, engraving not recorded", Some("Step 5: Plate plan"), deletable false). The list's Open on it leaves `item_open()` false and Restore's draft fresh. Leg, BMO: Some("Step 6: Backup kits"). In both legs the question's T30 reads with `<step>` filled ("Plate plan"; "Backup kits" for BMO) and `reopen_continue_label()` is "Continue at <step>" so filled |
| sl5_damaged_setup_opens_plates | any other finished setup opens as §SL-10 says, with no question. | A damaged file: the setup with its 0x0002 and 0x000A removed (`file_of`): opens in Restore on step 3, card filled, no question. Legs, each opens the same way: 0x000A of 24 and of 26 bytes; last byte 0x20, 0x40, 0x80; two 0x000A; 0x0002 with no 0x000A; 0x000A with no 0x0002; 0x0002 that does not load (`{"schema":999}`) |
| sl5_continue_opens_plate_plan | the question closes and Create shows that card on step 5 (Plate plan) | Preset, Continue: `current_step()` 5, Minted strings and digest equal the file's 0x0004/0x0005, `item_open()` and not `item_on_restore()`, `begin_save_with` None, no close question (`close_question_with` None), file bytes unchanged. `save_text()` equals the 0x0009 text. Leg, BMO: step 6. Leg, BMO with a Multisig path whose Not before is the date the day after NOW (Date mode), minted at NOW; Continue with the session's CreateModel clock at NOW + 2 days: step 6, the card and digest equal 0x0004/0x0005, `save_text()` equals 0x0009 |
| sl5_continue_consented | at the replay record's tip, clock and consents | `same_seed_fixture("2of3-heir")` (ported from create_round.rs:393) minted in an open file: the Mint is refused, then same_seed is ticked and the card is Minted. Untick same_seed, then Close: the file's 0x000A last byte is 0x01. Reopen, Continue: step 5, card and digest equal the file's, `consent_ticked(SameSeed)` true, `save_gate().enabled` true. Leg (no file): Mint, tick same_seed, answer T24 "Not now", untick same_seed, then the first save (`first_save_create`): the last byte is still 0x01 |
| sl5_continue_busy | shows T12 "Opening…" in the question's message line with its three buttons disabled | Between the Continue press and the job's finish, the message is T12 and all three buttons are disabled. A second press starts no job |
| sl5_continue_other_card_refused | Any other result shows T31 | The 0x0005 record's text has its last character changed (`file_of`): Continue gives T31, Continue disabled, the other two enabled, no item open, Create's draft fresh. Then "Open in Restore" opens Restore on step 3. Legs, each giving T31, `item_open()` false, Create's draft fresh and the file unchanged: the 0x000A tip blocks + 1000; its tip time + 86400; its consents byte set to 0x01; its consents bits 1, 2 and 3 each set; the 0x0004 text edited; the 0x0009 text edited (the replayed kit notes differ from the 0x0009 record). Leg: an API that refuses (code 2) gives T31 |
| sl5_replay_bytes_each_consent | bit 0 same_seed, bit 1 reorder_slot, bit 2 lockup_slot, bit 3 lockup_no_window and bit 4 hot_cold_seed, bits 5 to 7 zero | A replay record with one consent set at a time (consents 1 to 4 and 0), tip 7/9, clock 11: byte 24 of `to_bytes` is `1 << i` for consent i, and `from_bytes` gives the record back |
| sl5_abandon_continue_restores_buttons | If that call cannot start, the question's three buttons are enabled again, its message line is empty, and a press of "Continue at <step>" tries again. | Continue pressed and its worker cannot start (job dropped), then `abandon_continue`: all three buttons enabled again, "Opening…" cleared (no message), and Continue runs again and opens the item |
| sl5_question_open_in_restore | "Open in Restore" opens the item as §SL-10 says. | Restore on step 3, card and digest filled, no plates, `item_on_restore()`, Create fresh, nothing due to save |
| sl5_question_go_back | "Go back" opens no item: from the list, the list shows again; from a direct open, the file closes | One-item file: Go back leaves `is_open()` false and the lock is free (a second open succeeds). Two-item file, from the list: the list shows again with the same rows, `is_open()` true |
| sl5_question_every_open | the answer is never written. | One-item file: open, answer Open in Restore, Close; Open saved work (the one-row list), Open: the question shows again; answer Continue, Close, open again: it shows again. The file's bytes are identical to those after the Mint throughout (no answer and no Close writes) |
| sl5_question_close_window | Closing the window while the question shows asks no close question and writes nothing. | With the question showing: `close_question_with` gives None, and the file is byte-identical |
| sl5_gui_reopen_question | with "Continue at <step>" (primary, *default*), "Open in Restore" and "Go back", in that order. | GUI: after T24's Save, the window is closed and the file is opened in a new window. T30 is shown, the three buttons are present in that order (Tab order), the focus is on "Continue at Plate plan" (a preset's setup), and the route is still Start. Then each answer is tried in a fresh window. Continue: `Route::CreateSetup`, `CreateBridge.get_step()` 5, step 6's rail item disabled. Open in Restore: `Route::Restore`, step 3. Go back: `Route::Start`, and the lock is released (`lock_held` false) |

The texts row: `mut_p5_texts_match_spec` gains ("T30", texts::T30) and ("T31", texts::T31) (section 5). Its RED is that the constants do not exist.

## 4. RED rows (run against 02fa78a)

Run them in a `git archive 02fa78a` copy at `/scratch/cache/rw-red-reopen-02fa78a`, with the test text appended to the two test files. The text is kept, for reference only (not binding), at `/scratch/cache/rw-red-reopen-02fa78a.tests.diff`. The rows in section 3 that need the question's new model API (the Continue, Open in Restore and Go back presses and the message line) cannot compile on the base, so their RED is a compile failure. The RED commit records that failure for them; they were not run here. Only the six rows below were run.

RED-1, model:

`cargo nextest run --locked -p refugium-view --test save_file --no-fail-fast -E 'test(/^sl5_(mint_keeps_inputs|t24_save_keeps_inputs|reopen_asks_first|reopen_list_row|damaged_setup_opens_plates)$/)'`

On the base: `5 tests run: 1 passed, 4 failed`.
- `sl5_mint_keeps_inputs`: `one Create draft record kept, owner-heir` (left 0, right 1). The base removes 0x0002.
- `sl5_t24_save_keeps_inputs`: `one Create draft record kept` (left 0, right 1). Same reason, T24 path.
- `sl5_reopen_asks_first`: `no item is open before the answer`. The base opens the setup in Restore at once.
- `sl5_reopen_list_row`: left `("Finished setup", None, false)`, right `("Minted Refugium, engraving not recorded", Some("Step 5: Plate plan"), false)`.
- `sl5_damaged_setup_opens_plates` passes. It is the guard: it must pass before and after.

RED-2, GUI:

`cargo nextest run --locked -p mr-gui --test save_load_behaviour -E 'test(=sl5_gui_reopen_question)'`

On the base: `1 test run: 0 passed, 1 failed`, panicking with `no question T30; route Restore`. The T24 save and the close of the first window passed, and the reopen went straight to Restore. Only the first part of the row ran here (the question and its three buttons); the Continue, Open in Restore and Go back legs need the new modal and are written in the RED commit.

RED for `sl5_continue_opens_plate_plan`'s dated-Not-before leg (probe run by the reviewer on 9df4879, at `/scratch/cache/rw-r1-probe-reopen/crates/refugium-view/tests/probe_reopen_now.rs`: a Build my own model with one Multisig path, Not before Date 2026-12-01, minted on 2026-11-16, then its kept draft loaded into a model whose clock reads 2026-12-02 and its shapes file built at the same stored tip):

`cargo nextest run --locked -p refugium-view --test probe_reopen_now --no-capture`

It fails with:
```
AT MINT:   template wsh(and_v(v:pkh(@0),after(1796083200)))  ... delta-seconds 31536000
AT REOPEN: template wsh(pk(@0))
```
The replayed card is a different card, so without the stored clock Continue gives T31. The full leg needs the new API, so its RED in the RED commit is a compile failure, as for the other rows of this class.

Plausible wrong builds these rows catch:
- Recording the progress in the item kind (an old build would then hide the item): `sl5_damaged_setup_opens_plates` and D12. The rows pin kind 3.
- Asking for every Create-made setup, a damaged one included: the guard row.
- Re-minting at the node's current tip, or calling the node: the 0x000A equality in `sl5_mint_keeps_inputs`, and the `save_text()` equality in `sl5_continue_opens_plate_plan`, whose ScriptedCore scripts no reply.
- Writing 0x000A from the live `consents` instead of the Minted card's (`Minted.consents`, mod.rs:577-579), writing the bits out of order, or replaying with the consents only in the request (`Inputs.consents`) while the live `consents` stay false (then `save_gate`, mod.rs:4017-4029, turns "Save as text file…" off after Continue): `sl5_continue_consented`. Its RED is a compile failure (it needs the new API); it was not run here. A probe run by the reviewer on 9df4879 (`probe_replay_needs_minted_consents`, in a copy's `crates/refugium-view/tests/create_round.rs`) shows a replay without the consent is refused.
- Trusting the replayed card without comparing it to the file: `sl5_continue_other_card_refused`.
- Opening at the draft's saved step (4) instead of D4's step: `sl5_continue_opens_plate_plan`, preset and BMO.

## 5. Tests that change

| Test | Change |
|---|---|
| refugium-view save_file::sl5_draft_replaced | Its line `assert!(recs_of(&items[0], 2).is_empty(), "no Create draft record")` goes. `sl5_mint_keeps_inputs` asserts the kept pair |
| refugium-view save_file::sl5_create_made_opens_plates | After `open_both`, answer "Open in Restore", then its asserts as they are |
| refugium-view save_file::mut_p5_two_string_card_opens_in_restore | After `open_both`, answer "Open in Restore", then its asserts as they are |
| refugium-view save_file::mut_p5_texts_match_spec | Its list gains T30 and T31 |
| mr-gui save_load_behaviour::sl5_card_saved_in_file | It uses `assert_finished_setup`, whose "a Create draft record is left" check becomes: exactly one 0x0002 record and exactly one 0x000A record of 25 bytes. The callers `slp5_gui_t24_save`, `slp5_gui_mint_with_restore_open`, `slp5_gui_header_save_after_not_now` and `slp5_gui_t24_save_on_any_screen` change through it, with no line of their own |

The list comes from a grep of the tests that mint, then open or inspect the setup item (it is not proof). If the GREEN gate fails any other test, that test is a STOP. Do not re-bless it.

## 6. Coverage map (spec sentence -> row)

| sentence | row |
|---|---|
| S1 | sl5_reopen_list_row |
| S2 | sl5_reopen_asks_first, sl5_question_open_in_restore |
| S3, the kept draft and replay bytes | sl5_mint_keeps_inputs |
| S3, every Mint path | sl5_t24_save_keeps_inputs |
| S4, "can continue" and the fallback (a damaged file) | sl5_damaged_setup_opens_plates |
| S4, asks, T30, the name | sl5_reopen_asks_first, sl5_reopen_list_row (from the list) |
| S4, buttons and order, default | sl5_gui_reopen_question |
| S4, asks at every open, never written | sl5_question_every_open |
| S4, T12 and disabled buttons | sl5_continue_busy |
| S4, the replay's tip, clock and consents, ticked in Create | sl5_continue_consented |
| S4, the call at the stored tip, no node | sl5_continue_opens_plate_plan (ScriptedCore has no reply scripted, `save_text()` equal) |
| S4, the card shown, step 5 or 6, nothing written, T2, counts as saved | sl5_continue_opens_plate_plan |
| S4, T31 and the button states | sl5_continue_other_card_refused |
| S3, replay record bytes, consents at their bits | sl5_replay_bytes_each_consent |
| S4, buttons back when the worker cannot start | sl5_abandon_continue_restores_buttons |
| S4, Open in Restore | sl5_question_open_in_restore, sl5_create_made_opens_plates |
| S4, Go back | sl5_question_go_back |
| S4, closing the window | sl5_question_close_window |
| S4, after Continue | sl5_question_every_open (Continue, then Close), existing sl5_change_after_mint_new_item (unchanged) |
| D12, an old build reads a new file | not testable in this tree (02fa78a's code). Argued from `restore/draft.rs:25-42` and §SL-2, and covered by `sl1_unknown_kinds_kept` for 0x000A |

## 7. Gate

Run each command once, to a file, and grep the file:
- `cargo nextest run --locked --workspace` and the mr-gui `--features sitting` leg, as CI runs them.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`.
- `cargo fmt --check`.
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-gates.sh`. On the base (run 2026-11-16) spec-saveload-gate passes with `cites 86, trace rows 52, errata 33, tests-that-change 9, stops left 0, build-impact slugs 9: 0 failures`. s4-spec-gate (17 failures), s5-spec-gate (2) and preset-spec-gate (27) already fail there because of drifted SPEC_ui and source cites. This FIX touches none of their files. After S1 to S10, spec-saveload-gate must report `cites 88, trace rows 66, errata 35, tests-that-change 14, stops left 0, build-impact slugs 9: 0 failures`, and the other three must keep their base failure counts. The author checked this by applying S1 to S10 with `/scratch/cache/rw-fix-reopen-tools/apply_spec_delta.py` (it reads the texts from this document) to a copy of the base spec. It covers the spec gate only: no row's code and no wording.
- `scripts/plan-saveload-check.py` is not a standing gate. It already fails on the base (17 failures, run 2026-11-16), so this FIX does not update the plan or its coverage TSV.

## 8. FOLLOWUPS edits (design/FOLLOWUPS.md, in the GREEN commit)

Add `## reopen-unengraved-engrave-progress`:
- Tier: save/load v0 (mr-gui)
- Status: deferred
- Owning phase: the Create Engrave step's spec
- Source: design/FIX_gui_reopen_unengraved.md D10
- Owed: decide how engraving progress, per plate, is recorded on a finished setup, and when such an item stops asking T30 (the kept 0x0002 and 0x000A go, or a new record says engraving is done)

## 9. Not in this FIX

- The Engrave step and steps 7 to 9 (still disabled stubs).
- Changing the Restore path, the Create draft's schema, or files saved before the Mint (§SL-5 reopen-at-step, unchanged).
