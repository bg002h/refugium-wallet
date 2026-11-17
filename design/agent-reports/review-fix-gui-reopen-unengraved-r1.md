**⚠ r1: 0C/2I/6M/1N**

# Review r1: FIX_gui_reopen_unengraved (refugium-wallet 9df4879, base 02fa78a)

- Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-16. Read-only on the worktree; probes ran in a
  `git archive 9df4879` copy at /scratch/cache/rw-r1-probe-reopen, CARGO_TARGET_DIR
  /scratch/cache/rw-r1-probe-reopen-target, cargo 1.92.0, `--locked`.
- Round: r1, the only review round of the small-fix track. The FIX was written by Claude Opus 5.5
  (claude-opus-5-5). No earlier fix commit, so 0 findings come from a previous round's fix.
- Not re-run (machine-checked by the author, per the brief): RED-1, RED-2, spec-saveload-gate counts.

## Findings

### I-1 (Important): replaying a Build my own Mint depends on the computer's clock, which nothing stores. On realistic setups, Continue (the default answer) gives T31.

Location: FIX D2 and D3 (design/FIX_gui_reopen_unengraved.md:15-16), S3 and S4 (:41, :44).

From the code: a Build my own request carries a shapes file written by
`derive::shapes_file(people, plane, advanced, height, now)` (crates/refugium-view/src/create/run.rs:155-162).
`now` is `CreateModel.now`, the computer's clock (`set_now`, which `draw` calls on every refresh:
crates/mr-gui/src/create_round.rs:1771). A Not before in Date mode counts only while
`nb_refusal(now)` passes: `lo = today+1`, or `today+457` for a Secondary heir path
(crates/refugium-view/src/create/menu/path.rs:478-500). Once the clock passes that bound,
`after_value` gives None and the lock leaves the template (path.rs:572-580). The Create draft does
not store `now` (`now: _`, crates/refugium-view/src/create/draft.rs:244). `parse_draft` copies the
loading model's clock (draft.rs:328). D2's 17 bytes do not store it either. So Continue runs the
call at the stored tip with today's clock.

Probe (run): /scratch/cache/rw-r1-probe-reopen/crates/refugium-view/tests/probe_reopen_now.rs.
It sets up a Build my own model with one Multisig path, Not before Date 2026-12-01, and mints on
2026-11-16. It then loads the kept draft into a model whose clock reads 2026-12-02, and builds the
shapes file at the same stored tip.
`cargo nextest run --locked -p refugium-view --test probe_reopen_now --no-capture` fails:
```
AT MINT:   template wsh(and_v(v:pkh(@0),after(1796083200)))  ... delta-seconds 31536000
AT REOPEN: template wsh(pk(@0))
```
The replayed card is a different card. D3's comparison catches it, so no wrong card is shown.
But every such setup then gives T31 on its default answer for good:
- A primary path dated "tomorrow" fails from that date on.
- A Secondary heir path at its minimum date (today+457, the date its refusal text names) fails
  from the next day on.

This breaks D11's own rule ("never ask a question whose Continue cannot work"). T31's advice
("This version of Refugium cannot make this setup's card again") is also wrong for this case: no
version can, and the cause is the date. The FIX's BMO fixture (`bmo_mintable`, no Not before, clock
fixed at NOW) cannot see this.

Fix (exact text):
- D2: "Kind 0x000A, home tier 2, 25 bytes: the tip the Mint's call used (`MintedView.tip`: its
  blocks, then its median time, each a u64 LE), then the clock the Mint's request was built with
  (`CreateModel.now` when the Mint's job started, Unix seconds, u64 LE; Build my own's shapes file
  and its dates read it, run.rs:155-162, path.rs:478-500), then one consents byte (…as now…). A
  record with any other length, or with bits 5 to 7 set, is not valid."
- D3: add "…at the stored tip, clock and consents (the model's `set_now` is the stored clock for
  the call and for reading its result; the next redraw sets the live clock again, as for a
  session that crosses a date, mod.rs:3455-3463)."
- S3: "17 bytes: the tip of the Mint's call, its blocks and then its median time, each a u64 LE,
  then one byte" becomes "25 bytes: the tip of the Mint's call, its blocks and then its median
  time, then the clock the Mint's request was built with (Unix seconds), each a u64 LE, then one
  byte". S4: "of 17 bytes" becomes "of 25 bytes", and "at the replay record's tip and consents"
  becomes "at the replay record's tip, clock and consents".
- Rows:
  - `sl5_mint_keeps_inputs`: the 0x000A equality gains NOW u64 LE before 0x00.
  - `sl5_old_setup_opens_plates`: the "16 bytes" leg becomes "24 bytes".
  - Section 5's `assert_finished_setup`: "of 17 bytes" becomes "of 25 bytes".
  - New leg of `sl5_continue_opens_plate_plan`: "BMO with a Multisig path whose Not before is the
    date the day after NOW (Date mode), minted at NOW; Continue with the session's CreateModel
    clock at NOW + 2 days: step 6, the card and digest equal 0x0004/0x0005, `save_text()` equals
    0x0009."
  - That leg's RED is the probe above: it fails on 9df4879 as shown. The full leg needs the new
    API, so its RED is a compile failure (the FIX's class for such rows).
- Alternative, if Brian prefers not to store the clock: D11 must name this case (BMO with a dated
  Not before asks, and its Continue gives T31 once the date's bound passes), and T31 needs a
  wording that does not blame the version. That is a product point for Brian, so the stored clock
  above is the default.

### I-2 (Important): no row covers a card minted under a consent. Wrong consents-byte builds pass every row and break Continue or its save gate.

Location: FIX section 3 header (:63, "Both are minted … and no consent ticked"); D2/S3 consents byte;
S4 "at the replay record's tip and consents".

Every row mints with no consent, so the consents byte is always 0x00. The byte is load-bearing.
Probe (run): appended to /scratch/cache/rw-r1-probe-reopen/crates/refugium-view/tests/create_round.rs.
`cargo nextest run --locked -p refugium-view --test create_round -E 'test(=probe_replay_needs_minted_consents)' --no-capture`
passes, which shows:
- a `same_seed_fixture("2of3-heir")` card minted under same_seed, its draft reloaded into a fresh
  model and minted at the same tip, is refused (`replay without consent: minted=false`);
- the same replay with same_seed ticked gives the identical strings and digest.

Plausible wrong builds that pass all thirteen section-3 rows:
- (a) Writing 0x000A from the live `consents` (`CreateModel.consents`) rather than the Minted card's
  (`Minted.consents`, mod.rs:577-579). `untick_consent` after a Mint keeps the card
  (mod.rs:3732-3739), so a T24 Save made after an untick stores the bit as 0. Continue then gives
  T31 for good.
- (b) Writing the bits out of order.
- (c) Replaying with the stored consents put only into the request (`Inputs.consents`) while the
  live `consents` stay false. `save_gate` (mod.rs:4017-4029) then turns "Save as text file…" off
  after Continue, with "Tick the consent again to save this card." (in Guided: "Switch to Advanced
  and tick the consent again…"). That advice is wrong for a card the holder never changed.

Fix (exact text):
- S4: after "at the replay record's tip and consents" add ", with those consents ticked in Create
  as the card was minted under them".
- New row `sl5_continue_consented`. Spec sentence: "at the replay record's tip and consents".
  Expected:
  1. `same_seed_fixture("2of3-heir")` (ported from create_round.rs:393) minted in an open file.
     The Mint is refused, then same_seed is ticked and the card is Minted.
  2. Untick same_seed, then Close. The file's 0x000A last byte is 0x01.
  3. Reopen, Continue: step 5, card and digest equal the file's, `consent_ticked(SameSeed)` true,
     `save_gate().enabled` true.
  4. Leg (no file): Mint, tick same_seed, answer T24 "Not now", untick same_seed, then the first save (`first_save_create`). The last byte is
     still 0x01.
- The row needs the new API, so its RED is a compile failure. Its consents-byte equality can be
  added to RED-1 as a leg of `sl5_mint_keeps_inputs`: it fails on 02fa78a (no 0x000A), as that
  row's other asserts do.

## Case table: opening a kind-3 item, and Continue (each case and its decided output)

| case | decided output | where |
|---|---|---|
| exactly one 0x0002 that loads and one valid 0x000A | T30, no item open | S4, D1 |
| no 0x0002 and no 0x000A (02fa78a and earlier, a Restore-made setup) | Restore step 3/5, no question | D11, S4 |
| 0x000A of the wrong length, bits 5-7 set, two of either, one without the other, 0x0002 that does not load | as above | S4, row legs |
| T30 Continue, card equals the file's | Create step 5 (preset) or 6 (BMO), SetupCreate, nothing written, T2 | S4, D4, D14 |
| T30 Continue, a different card or a refusal (mr pin changed, hand-edited draft) | T31, Continue disabled, the other two enabled | D7 |
| T30 Continue, BMO with a dated Not before past its bound | **T31 on the default answer, though the inputs are intact (I-1)** | not decided as a case |
| T30 Continue, card minted under a consent | decided in text (S4 "and consents"), **untested (I-2)** | — |
| T30 Continue, temp folder unwritable (BMO shapes file) | T31 (decided as "any other result"); its wording is wrong (M3) | S4 |
| Open in Restore | as §SL-10 | S2 |
| Go back: from the list / from a direct open | list again / the file closes | D8 |
| window closed while asking or replaying | no close question, nothing written | D8 |
| after Continue: a step move, a first-word tick, a re-Mint with the same card | nothing written | D14 (existing guards, M2) |
| after Continue: a change that clears the card | a new Create draft item; the setup keeps its pair | D14 |
| new file in 02fa78a | Restore, as today. No 02fa78a action rewrites a kind-3 item: SetupRestore saves are `AddRestore` and SetupCreate saves are `AddSetup`/`Add` (model.rs:869-889), so 0x0002 and 0x000A survive unchanged | D12, confirmed |
| old file in the new build | no question (D11) | D11 |

Compatibility is confirmed from code both ways. 02fa78a's `from_setup` reads only 0x0004-0x0007
(restore/draft.rs:25-42, 117-126), and `setup_row` loads the row the same way (items.rs:184-190).
A save by 02fa78a never rewrites the item (table above). Nothing loses 0x0002 or 0x000A, or makes
it stale.

Mint replay determinism, shown from code:
- The preset request is a function of the draft, the tip and the consents (run.rs:146-197,
  mod.rs:2918-2957; `inputs()` reads no clock for a preset).
- mr-codec 3815bb4's src has no OsRng, getrandom, thread_rng, `rand::`, SystemTime or Instant::now
  (grep run). Its HashMap/HashSet uses (seeds.rs, eval.rs, app/common.rs) are lookups and
  membership tests. Any residual nondeterminism would give T31, never a wrong card, because of
  D3's comparison.
- Build my own also depends on the clock (I-1). The consents are load-bearing (I-2).

## Minor
- M1: D2's rationale says "The card does not depend on the tip". It does: the request carries
  height and time (run.rs:180-183), and a Build my own Not before in Blocks mode is
  `height + n` (path.rs:577). Harmless, because the tip is stored. Fix: "The card and its kit
  notes depend on the tip".
- M2: The FIX does not say that 0x0002 and 0x000A stay out of `setup_work`'s key (model.rs:1360-1369,
  as the kit notes do). It also does not name the existing guards that catch a key holding them:
  `sl5_change_after_mint_new_item` (the "p5-change-none" leg: `open_step(2)` changes the draft's
  `step`) and `slp5_remint_same_card_later_tip_writes_nothing` (the tip changes). Add one D14
  sentence and a "plausible wrong build" bullet.
- M3: The shapes file can fail to be written (`SHAPES_FILE_TEXT`, run.rs:112-115), for example when
  the temp folder is full. T31 then reads "This version of Refugium cannot make this setup's card
  again", which names the wrong cause: a reopen works once there is space. Fix: on that refusal,
  show `SHAPES_FILE_TEXT` in the message line instead of T31, keeping Continue enabled.
- M4: `sl5_continue_opens_plate_plan` asserts "`save_text()` equals the 0x0009 text" for the preset
  only. Its BMO leg reads "step 6". State that the BMO leg asserts the same kit-notes equality.
- M5: S4/D3 do not say that the replay skips Mint's gate (`mint_gate`: other-cards tick,
  first-word ticks, key records, node; mod.rs:3430-3452). A first save made after the Mint can hold
  an unticked first word (a tick leaves the card). Add "without Mint's gate" to D3.
- M6: Whether 0x000A joins `KNOWN_KINDS` (file.rs:711-721) is not stated. It is harmless today,
  because no save rewrites a kind-3 item. State "0x000A joins `KNOWN_KINDS`, as 0x0009 did".

## Nit
- N1: T30 with a setup that has no name record (`setup_row`'s fallback "Finished setup") reads
  "Finished setup is minted, and no engraving…". Every Mint writes a name record, so this is
  unreachable in practice.

## Design concern (ungraded)
Nothing ever stops the question: after Continue and a change, after old-build Restore plates, or
after engraving outside the app, the setup asks at every open until the Engrave spec's FOLLOWUP
lands.

C / I / M / N: 0 / 2 / 6 / 1
