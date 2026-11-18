**⚠ One Important found (and closed by this fold): §W2-9 "Current" had no seat paths, so no plan to compare, when the hand-back is read without a Synced node.**

architect claude-opus-5-5: 4 answered; 0 prior rulings changed

Author: Claude Opus 5.5 (model id `claude-opus-5-5`), architect mode, 2026-11-17. Ruling applied: STOP-P3 (Brian 2026-11-18),
"Warn and proceed, but vet the warnings as words like maybe shouldn't be there" (coordinator status/w2-plan-rulings.md).
Inputs: rw `plan/w2-mr-gui-sitting` @ a72f1b8 (plan b641a38), mr 5c4f5966 (the spec gate's rev), the pin 3815bb4e, and 0e99b034c.

## Runs
- R1 (scratch `git archive a72f1b8` at /scratch/cache/arch-w2-p3; cargo 1.92.0 = pin; `RealApi`; mr-codec at the pin).
  These are probe tests, not to be committed: `zz_p3_*` in tests/create_round.rs and tests/create_menu.rs. Each makes step 3's
  path line call at a real tip (324700 / 1790985704) and at mr's signet anchor (height 0, time 1598918400), then compares the lines.
  Cases: owner-heir, 2of3-heir, 2of3-heir-tr, the Build-my-own example, and that example with Not before set to Blocks 1,
  Blocks 525600 and Date 2026-10-10. Result: `2 tests run: 2 passed` twice. All the lines are equal, for example
  `typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'`. Logs: /scratch/cache/arch-w2-p3-probe.log, -probe2.log.
- R1 plant: the anchor time set to 1598918399. Result: `FAIL … zz_p3_anchor_tip_same_paths`, `Other { … lead: ["mr: tip time
  1,598,918,399 (2020-08-31) is before this network's genesis block …`. Reverted. Log: /scratch/cache/arch-w2-p3-plant.log.
- R2: the anchor call's panel holds `tip = 0, ≈ 2020-09-01; this must be the current tip` (log -panel.log). This is why that
  panel is shown nowhere.
- R3: the fold below, applied in a clone at a72f1b8 (/scratch/cache/arch-w2-p3-git), then
  `scripts/plan-w2-gate.sh static` → `RESULT ok (static)`, with `spec-gate-w2: cites 58, quotes 22, symbols 28, … texts 70, trace rows 48 … 0
  failure(s)`. The base gave cites 54, symbols 27, texts 69. Plants: K28 cited at L60-61 → `FAIL symbol K28`; X-05 renamed X-06
  → `FAIL text W2-X-05 named but not defined`. Full patch: /scratch/cache/arch-w2-p3-edit/fold.patch (798 lines; spec,
  plan, TSV).
- Code facts checked at mr 5c4f5966 (origin/master). create.rs: the missing-tip usage error is at L1950-1953. The only use of the
  tip before the path line is `tip::check_tip` (L2081). The path line is made in `seat_keys` (L2176; its text is at L978). Every
  other use of the tip comes after it: L2466, L2662, L2740, L4319, L4390. On signet, `check_tip` refuses only an impossible tip
  (height ≥ 500,000,000 or a time before genesis): tip.rs L124-127, L194-204. The order is the same at the pin and at 0e99b034c.
  Mint needs Synced (rw mod.rs mint_gate L3451). I1 holds no lock line (mr SPEC_mr_sitting.md@5c4f5966:L224-249).

## Finding I-1 (Important, missing case; closed by this fold)
§W2-9: a hand-back is current iff "the plan mr-gui would export now" equals the exported bytes. With no Synced node,
the spec gave no seat paths (old refusal 1). A hand-back read on an unsynced node therefore had no defined result. The mechanism
below defines it, and leg L16 tests it.

A correction to the brief's premise: even with a Synced node, step 3's call never reaches mr's lock checks. The keyless call
stops in `seat_keys`, which comes before every lock check. So a Synced export does not check locks either. A warning that said
"not Synced, so the locks were not checked" would be false. W2-X-05 below avoids that causal claim.

## 1. Mechanism: RULED, use mr's signet anchor in place of the tip (exists today; no mr change)
The plan's paths come from the result of step 3's path line call when one is kept for the current inputs. Otherwise they come
from the same `api::create` call made with `mr_codec::tip::anchor(Network::Signet)` as the tip. That result is kept apart from
`path`, dropped on the same generation change, and shown nowhere. It is used for Export and for "Current". mr stays the
only source: it makes the numbering and the line, and mr-gui only parses the line with `seats::seat_path`. The anchor passes
mr's tip check by construction, and the path line comes before every other use of the tip (Runs). Step 3 stays as it is: its
panel would show `tip = 0 … this must be the current tip` (R2), which is stand-in data presented as real.
Rejected options, one line each:
- Last session tip: absent after a restart with no node.
- A placeholder tip mr-gui invents: not mr's value, and mr can refuse it (R1 plant).
- A new tip-free mr query: needs an mr spec, build and pin change for no gain in correctness.
- Always use the anchor, even when Synced: changes the Synced behaviour for no gain.
Cross-repo Build impact: none.

## 2. The warning: W2-X-05 (warning role)
When: the node is not Synced and no card is minted. Where: in "The sitting", under W2-SI-01, before and after Export. It asks
for nothing and Export proceeds (Brian: "warn and proceed"; the fewest holder steps). `<state>` is filled as S4's wait lines
fill it (`(Node: <state>)`).
Text: `Your node is not synced (Node: <state>). Export does not need it: a seat's path does not depend on the chain tip. mr has not checked the locks against the chain tip yet; it checks them at Mint (step 5), which waits for a synced node. If mr refuses a lock there, change that lock at step 3 and press Mint again: the plan holds no lock, so the hand-back still fits.`
Each claim checked:
- The path does not depend on the tip: card.rs@5c4f5966:L253-282 and R1.
- Mint checks the locks: run_mint calls `api::create` at the tip it reads, and mr's lock checks come after `seat_keys` (Runs).
- Mint waits for a synced node: mint_gate L3451.
- Locks are set at step 3: S4 sets them there, and mr-gui's own refusal says "Pick a later date at step 3" (run.rs L137).
- The plan holds no lock: the I1 grammar.
- The hand-back still fits: §W2-9, "A change that keeps the plan's bytes (… a lock value …) keeps the hand-back".
Vetting: the added lines were grepped for may, maybe, might, could, possibly, probably and should. There are no hits in the new
texts. Row w2p_unsynced_warning_scope tests this mechanically.

## 3. Spec erratum (design/SPEC_w2_mr_gui_sitting.md; lands in this plan's fold commit, not a build step)
- L162-177. Old: the block from `**Seat paths** come from step 3's path line (K10): seat \`@j\`'s path is` through
  `A plan with no seed cannot occur (step 3's gate needs a path, S4-6).`, which has old refusal 1
  `1. step 3's path line shows no paths (node not Synced, or a code 1 or 2 result): W2-X-01;` and
  `With no folder chosen yet, Export first opens the folder picker; cancelling it exports nothing.`
  New: the 29 lines saved in /scratch/cache/arch-w2-p3-edit/w25.txt. They are verbatim lines 162-190 of the patched spec.
  The new text keeps the refusal list order (1 no paths, 2 letter or role, 3 folder). Refusal 1 now reads
  `1. mr gives no seat paths (a code 1 or 2 result, \`PathLine::Other\`, K10): W2-X-01, followed by` /
  `   that result's lead lines (\`Shown::lead\`: mr's failure lines, or S4's usage-error text);`.
  The picker line now reads `With no folder chosen yet, Export checks refusals 1 and 2 first, then opens the folder picker;`.
  A new paragraph begins `**Node not Synced** (plan STOP-P3, Brian 2026-11-18: warn and proceed). Export does not wait for`.
- L543. Old: `  step 4 because seat paths come from step 3's path line (§W2-5).` New: `  step 4 because seat paths come from mr's path line call on steps 1 to 3 (§W2-5).`
- L575, W2-X-01 keeps its id with a new meaning (mr refused the paths). Old text: `The plan needs every seat's path, which step 3
  shows once your node is Synced and mr accepts the paths. Open step 3.` New text: `mr gave no seat paths for this plan, so nothing was exported:`
- New row after L578 (W2-X-04): `| W2-X-05 | warning | \`<the text of answer 2>\` |`.
- New row after K27: `| K28 | mr:crates/mr-codec/src/tip.rs@5c4f5966:L43-54 | pub fn anchor(network: Network) -> Option<Anchor> |`.
- L732, row `w2_export_refusals`. There is no new TRACE row, and the rows still number 48. New Fixture cell: `Example defaults, path line fixture,
  clock 1790985704: (1) a node never Synced (no session tip), a folder chosen; then the node Synced; (2) the path line
  call giving code 2, no folder chosen; (3) folder read-only; (4) no folder chosen`. New Expected cell: `(1) W2-X-05 with
  \`(Node: <state>)\` under W2-SI-01, nothing asked; the plan file's bytes equal fixture \`plan-example.txt\`; the one
  \`api::create\` call has height 0 and time 1598918400; step 3's path line still waits (S4's wait line); once Synced, no
  W2-X-05; (2) W2-X-01 then S4's usage-error text, the picker not opened, no file; (3) W2-X-03 with the folder and the OS
  error, no file; (4) the folder picker opens; cancelled: no file`.
- Not changed: L105 (the provisional letter: the same call), L177's sentence about step 3's gate (still true), W2-23 item 6.

## 4. Plan changes (design/PLAN_w2_mr_gui_sitting.md, -coverage.tsv)
- L73-79, STOP-P3. Old: from `### STOP-P3: Export when no folder is chosen and step 3 shows no paths` through `before the
  ruling.`. New: the heading ends with ` (RULED, Brian 2026-11-18; architect texts)`, followed by six lines. They quote Brian,
  state the anchor mechanism and W2-X-05, say that refusals 1 and 2 come before the picker (option (a), architect), and say that the spec
  fold lands in the plan's fold commit and step A3 builds it. The text is in the patch.
- Test seams: a new bullet before `- **Platform**:`, beginning `- **mr's path line call**: the rows use the \`CreateApi\` seam`.
  It covers the separate anchor `PathCall`, the result kept apart from `path`, and the `STACK_BYTES` worker at Export and for "Current".
- L264. Old: `| w2_export_refusals | stub writes a file in all three cases | refusal order; X-03 without the OS error; the picker skipped |`
  New: `| w2_export_refusals | stub writes a file in every case and shows no W2-X-05 | Export refused with no Synced node; a tip other than mr's signet anchor; the anchor call's result shown at step 3; the picker opened before refusal 1; X-03 without the OS error; the picker skipped |`
- After L271, a new A3 row: `| w2p_unsynced_warning_scope | stub shows no W2-X-05 | W2-X-05 shown with a Synced node, or after a card is minted with the node not Synced; \`<state>\` not the node's state name; W2-X-01 or W2-X-05 holding \`may\`, \`maybe\`, \`might\` or \`could\` (whole words) |`
- L359, leg L1. Old: `| L1 | w2_export_refusals | node not Synced and a folder that cannot be written; press Export | only W2-X-01 shows; no file | fails: stub writes | folder checked first |`
  New: `| L1 | w2_export_refusals | the path line call giving code 1 with one \`mr: \` failure line and no path line, the node not Synced, no folder chosen; press Export; then a folder that cannot be written; press Export | W2-X-01 then that \`mr: \` line, the picker not opened, no file; then only W2-X-01 and that line, no file | fails: stub writes | the picker opened or the folder checked before refusal 1 |`
- New legs after L13:
  - L15 (w2_export_refusals, RealApi): an export with a node never Synced and one with a node Synced at 324700 write equal bytes.
    It catches a tip mr refuses (R1 plant).
  - L16 (w2_handback_reads, A5): `handback-example.txt` read with a node never Synced gives filled key fields and a current
    hand-back, with Mint's reason being S4's wait line. It catches I-1.
- FILTER A3: `7 … w2p_export_refusal_missing` becomes `8 … w2p_export_refusal_missing w2p_unsynced_warning_scope`.
- Coverage TSV:
  - Dropped: the quotes at L170 (old refusal 1) and L176 (the old picker sentence).
  - The L162 quote is now capitalised `Seat \`@j\`'s path is …` and sits at L170.
  - Added: 8 quotes at L163, 165, 177, 184, 187, 188, 190 and 592 (W2-X-05), tagged w2_export_refusals with L1, L15, L16,
    w2p_unsynced_warning_scope or w2_texts_unique.
  - Every other line is renumbered to its quote's new start line by /scratch/cache/arch-w2-p3-edit/tsv.py (307 lines moved).
    plan-w2-check.py verifies all of them (R3).
- Tests that change: none. `path_call` and `path_line` are unchanged, so create_menu L4388-4434 and rv_refused_lock_dropped still hold.

## Open questions
None for Brian. Residual order point, ruled by the architect: when mr refuses the paths and no folder is chosen, the refusal
comes first and the picker does not open. This is the plan's own recommendation (a). Opening the picker and then refusing costs the holder a step.

## Essential files
- /scratch/cache/arch-w2-p3-edit/fold.patch (all 3 files); /scratch/cache/arch-w2-p3-edit/w25.txt
- design/SPEC_w2_mr_gui_sitting.md:L159-190, L299-327, L575-592 (patched numbering)
- design/PLAN_w2_mr_gui_sitting.md:L73-79, L258-275, L355-375 (base numbering)
- crates/refugium-view/src/create/mod.rs:L3239-3370; crates/refugium-view/src/create/run.rs:L150-256
- mr crates/mr-codec/src/app/create.rs@5c4f5966:L1950-1958, L2080-2082, L2176; tip.rs@5c4f5966:L43-54, L112-128, L194-204

Counts: Critical 0, Important 1 (closed by this fold), Minor 0, Nit 0; 4 questions answered, 0 STOPs, 0 prior rulings changed.
