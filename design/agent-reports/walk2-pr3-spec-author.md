# Spec author report: signet walk 2, PR 3 (plain summaries)

- Branch `spec/walk2-pr3`, off origin/main af08994 (PR 1's and PR 2's spec, plan and build
  merged). Brief: coordinator `briefs/walk2-pr3-spec.md`; spec-level brief
  `design/agent-reports/walk2-fix-spec-brief.md` ("the brief" below).
- Scope: W-6, W-21, W-24, W-25, W-26, W-29, W-30, the showing part of W-31, W-39, W-40, W-41;
  errata D24-E20, D24-E25's summary (its W-24 and W-31 parts; its first-word checks were
  PR 2's), D24-E26 to D24-E29. W-14, the choice of the heir's deadline (W-31) and W-38
  (D24-E31, the last PR) are not written. No code.
- Files: `design/SPEC_ui_refugium_wallet.md`, `design/FOLLOWUPS.md`, and a new check
  `scripts/spec-walk2-pr3-check.py`. `design/SPEC_framework_slint.md` is not touched: the
  brief targets it only for D24-E30 (PR 1) and D24-E31 (the last PR); PR 3's one Slint limit
  (no dashed stroke) is decided in the UI text.
- Spec commit: 23558f0 (`spec: walk-2 PR 3 errata D24-E20, E25-E29 (plain summaries)`).

## What each erratum writes

| Erratum | W | Where | What |
|---|---|---|---|
| D24-E20 | W-6, W-21, W-26, W-41 | §8 first paragraph; §4.1.1 "Showing an `Outcome`" and new "Show details"; §8.3 "Step 1's cards", new "Step 1's details", "The path for each seat", "Other Refugium cards" | The plain-summary principle (sources: inputs, `MintedCard`, the Mint's tip, library wording, mr's fixed-form lines with a verbatim fallback; mr's text always one press away); the disclosure and its state; mr's description off the step 1 cards into step 1's "Show details" with the 409/410-days sentence; step 3's whole path-call panel under "Show details" (its heading goes), "Path: see Show details"; step 3's other results without step 4's lead. |
| D24-E25 (summary) | W-24, W-31 (show) | §8.3 new "The summary before Mint"; "First-word checks" | "What Mint makes": preset title and lines at the session tip, a seat table (Seat, Seed, Held by, Key record), each heir's card mode, the kits sentence, Copy; not shown while Minted; the first-word checks follow it. |
| D24-E26 | W-25 | §8.3 "What step 4 shows", code 1 and the re-Mint bullet | "mr refused to mint this card." plus a lead from a five-row table (each row's line run at mr 922027fe), and "Correct it at step <n>, then press Mint again." as the code-1 reason line. |
| D24-E27 | W-26, W-29, W-30, W-31 (show), W-39, W-40 | §8.3 "What step 4 shows", Minted; "Minted's seat lines"; journey rows | The Minted section first on step 4, page from its top: headline and set line, values, "Who can spend, and when", "To do before the first deposit" (in place of the amber seat lines and the Minted text), warnings without mr's set-end line, "Keep a copy" with "Saved to <path>.", "Show details" with the placeholder legend; `kit-notes-<set id>.txt`. |
| D24-E28 | W-41 | §8.3 "What step 5 shows", "The action bar", "Tokens, not names"; §5.2 | Kit cards read from mr's kit blocks (title, role and token, MR1/MS1/MK1 tiles, the bag, the executor-mode line, the count line, "Show this kit's notes"), "Plates to engrave", the mk1 note, the checklist and mr's other plate lines behind disclosures, the end note; Save in step 5's bar. |
| D24-E29 | W-21, W-39 | §4.1.1 new "Create's legend lines" | Create's legend lines before Minted and on Minted. |

Also: the header's frozen-draft sentence (only D24-E31 still reserved); a header entry per
erratum with its Why; "Build impact (walk-2 PR 3)" items 1 to 9; §5.2's section-title
examples; five new journey rows and the wrong-letter row's Minted part.

## Fixes to the brief's PR 3 errata text (job step 4)

1. **E20, §4.1.1 "on Create's steps 3 to 5"**: step 5 shows no panel → steps 3 and 4.
2. **E20, a disclosure "closes when a change clears that content"** → each is closed at
   start and keeps its state for the session, also while its content changes: the two
   disclosures already built (Node's "Show details", step 2's letter table) behave so, and
   it is the smaller build (P-23).
3. **E20, §8's sources**: added the Mint request's tip (the set line, the dates of Minted)
   and the library constants used (`TEMPLATE_PRESETS`, `block_table()`), and that every
   parse of mr's lines has a verbatim fallback.
4. **W-6 (brief E22's last sentence)**: step 1's "Show details" cannot hold mr's privacy
   note or `3of5-2heirs` heir-1 note: both are private to mr-codec 922027fe
   (`app/create.rs` L1287-1299, `PRESET_PRIVACY`, `preset_notes`), and the to-deadline
   alternative is a `current` warning, not available without a call. Step 1 shows mr's names
   and descriptions; step 3's path call prints both notes (run), so step 3's "Show details"
   (the whole panel, fix 5) shows them. D24-E33 (7)'s spoken description drops mr's
   description with it. A sentence under the details says "409 days" and mr's "about 410
   days" are one wait (65,535 blocks, 409.6 days), which closes PR 2 r1 M-2.
5. **W-21 (brief E24)**: the brief moved only mr's path line under "Show details"; §4.1.1's
   panel rule puts the whole call's output there (template, privacy note, heir-1 note, tip
   line, mr's line). "Path: see Show details" is restored for a seat mr's line gives no path
   (PR 2 dropped it, having no details then). Step 3's other results were "shown as step 4
   shows code 1", which would now show "mr refused to mint this card." at step 3; they show
   §4.1.1's state without step 4's lead.
6. **E25**: "Above Mint (in the action bar)" → after step 4's intro, before the first-word
   checks; not shown while Minted (Minted has its own summary); "key <fingerprint>" made a
   column with "mk1 plate" and "not yet" (step 4 opens before every key is in); heir mode
   words written; <k> defined with its singular; "Nothing is engraved and nothing is sent."
   dropped (step 4's intro says it, corrected by PR 2 fix 6); Copy added under §5.5's rule
   for row summaries (P-18d).
7. **E26**: every row was run at mr 922027fe. mr's failure line begins `mr: `, so rows read
   the text after it. The sibling row is dropped (a Mint waits for the other-cards tick and
   always sends it, D24-E24). Added the reachable "seats @a and @b: equal master fingerprints
   need one letter, not B and C" (one seed's record pasted for two seats, Guided too). Row 1
   names every seat of a multi-clause line, and covers one record on two seats ("…it is the
   same key as typed @0's"). The `--same-seed` row points to Advanced's consent tick (mr's
   flag is its label). The role-letter row stays as a fallback (step 2's gate stops it first).
   The brief's general token→name replacement is dropped (only row 5 names a token, composed).
   "Correct it at step <n>…" is the code-1 reason line under the failure lines, not Mint's
   disabled reason: Mint stays enabled after a refusal (`mint_gate`, `create/mod.rs`
   L1669-1683; `create_round.rs` L990-995).
8. **E27**: the headline's "page-title style, 28 px" is no §5.2 role → section title role.
   The to-do "The command is in their kit notes" was wrong: the commands are in mr's seat
   lines and the closing checklist (run: the creator's kit notes hold no such `mr verify
   --seeds` run); now "in mr's text (Show details) and in step 5's closing checklist". The
   per-line "To do" text tag is replaced by the outstanding mark, spoken "To do:", under the
   heading. The set-end filter `^warning: slot \d+ ends …` missed `classic`'s "warning: slots
   0-16 end at …" (run; `guard.rs` L2495-2560) → widened. The placeholder legend missed
   NEW_CARD, EXECUTOR_KIT_PLATES, EXECUTOR_KIT_SEAT_CHECKS, XPUB, FP, PATH and LANGUAGE (all in
   mr's Minted text, run); THEIR_KIT_SEAT_LINES' "or better the name of their kit notes saved
   as a file" was wrong (the saved file holds every kit's `seat key:` lines and `--seat-lines`
   reads every such line) → "a file that holds just those lines"; THEIR_KIT_PLATES also takes
   key records before plates exist (PR 2's run); MR1_CARD quoting follows mr's own placeholder
   refusal. "Saved to" lived "until the next Mint", but a re-Mint that gives the same card keeps
   its saved state (`take_result`) → it goes when the card leaves or a Mint gives another card.
   The section's order against the summary and ticks, the page from its top, and each "Who can
   spend" line's seats per preset are decided; the old Minted text becomes the save to-do.
9. **E28**: "a kit runs to the next `kit <token> (<role>):` line or the end" would put every
   later plate line (ms1 instructions, the mk1 count, `mk encode` lines, spending costs) into
   the last kit (run) → a kit is its header and following two-space lines; later lines join a
   kit by its token; the rest goes under "Show mr's other plate lines". Forms fixed against
   `kitrun.rs`: `ms1 plates: seed B, seed G` (not `seed B, G`), `mk1 plates: seats @0, @1`
   (plural) and `none`. "One silver mr1 tile (each kit holds the card)" is false for an
   executor-mode heir (`card: none (…)`, run) → a card tile only when held. The count line's
   singular form (`n_of`). "Back to Check, then mint the card" → "Back to Check and mint"
   (PR 2 fix 1, already in the bar). The end text moves from the bar to the page (the bar's
   slot beside the button holds Save's reason). Dashed bag outline → solid (no dashed stroke in
   Slint 1.18.1, `builtin_elements.rs` L515-572, L3039-3057). Tile text `#1D2A3C` (the
   concept's `#3A4A60` is 3.6:1 on the key tile's darker end). An mk1 tile can't hold "Key 1
   of 5" → its mark is the seat's seed letter, the seat names are in the count line. The
   "<token>: <name>" lines go, but each card keeps its token ("<role> · <token> in mr's text"),
   since the notes name tokens.
10. **E29**: before Minted the brief kept "`--seat-check` is the field Seat checks." and
    "`--digest` is the field Card digest.", fields Create lacks → "Create does not ask for
    it."; the Minted `--digest` / `--set-id` lines say where each is shown.
11. **§5.2**: the section-title examples "Export each seat's key at this path", "Kits",
    "Closing checklist" (gone) replaced by PR 3's titles; D24-E33 (17)'s sentence updated.

## Where an erratum leans on errata outside PR 3 (job step 2)

Nothing in PR 3 leans on D24-E31 (W-38). PR 3 uses PR 1's D24-E30/E32 block rule and PR 2's
D24-E19 roles, D24-E21 bar and D24-E33 decisions as merged. PR 1/2 text changed only where
PR 3 needs it: "Step 1's cards" (mr's description; D24-E33 (7)'s spoken description), §5.2
(D24-E33 (17)'s lines go), "The action bar" (step 5's right button and reason), "The path
for each seat" (mr's line under "Show details"), "Other Refugium cards" (its anchor),
"First-word checks" (its place), "Minted's seat lines" and the wrong-letter journey row.

## Selectable blocks and type roles for each new text

| Text | Block? | Role |
|---|---|---|
| "Show details" / "Hide details", "Show this kit's notes", "Show the closing checklist", "Show mr's other plate lines" | no (control labels) | button |
| Step 1 details lines (mr's names and descriptions, 409/410 sentence) | no (descriptions, hint; D24-E32 (11)) | hint |
| Step 3 panel under details | yes (§4.1.1, one block) | value (Plex Mono) |
| "Path: see Show details" | no (hint) | hint |
| "What Mint makes": title, preset title, lines, table, heir lines, kits sentence | no; Copy button (P-18d) | card title; body 600; body 14 px; glance headers, cells, fingerprint value; body |
| Refusal lead notice | yes (amber notice, D24-E32 (7)) | 14 px amber |
| "Correct it at step <n>…" | no (reason, as §4.1.1's) | hint |
| "Card minted" | no (title) | section title + `ice` check |
| "Set <id>, minted at block <h>." | yes | body |
| "Who can spend, and when" title / its lines | no / yes, one block | section title / body |
| "To do before the first deposit" / each to-do | no / yes, one per line with its mark | section title / body |
| Warnings (amber) | yes, one each | 14 px amber |
| "Keep a copy" title / its text | no / no (a note) | section title / body |
| "Saved to <path>." | yes (done notice) | body + `ice` check |
| Placeholder legend lines, Create legend lines | no (legend) | hint |
| "Plates to engrave: <n>" | yes | body |
| Kit card title, "<n> plates", role line, tiles, SEALED, executor line, count line | no (summary drawn from mr's lines) | card title; hint; hint; tile texts Plex Mono 12 / Cinzel 20; tag 12 px; hint; hint |
| A kit's notes, the checklist, mr's other plate lines (each one block) | yes (D24-E32 (14)) | value (Plex Mono) |
| "Before the first deposit, every item…", step 5 end note | no | body; hint |

No new text holds "Δ"; mr's text in Plex Mono keeps D24-E33 (19)'s substitution.

## PROVISIONAL owed-to-brian: 9

P-7b, P-14, P-15, P-16, P-17, P-18d, P-20, P-22, P-23, each marked in the spec and listed in
FOLLOWUPS `walk2-fix-provisional` with recommendation, alternative and switch. Build impact:
FOLLOWUPS `walk2-pr3-build-impact`, items 1 to 9, owed-to-build.
`walk2-pr2-spec-r1-deferred-minors` M-2 is closed by D24-E20 (P-7b).

## Rulings and the spec

- Brian 2026-10-21, PRs in series, W-38 last and separate: no spec text affected (D24-E31
  stays reserved).
- Brian 2026-10-04, the approved concept (`project/Plates.dc.html` read for step 5): written
  by D24-E28; departures at §5.1/§5.2 floors (12 px tile text and tag, `#1D2A3C` for
  contrast) and one Slint limit (solid bag outline).
- D12 (Roman kicker and disc): no PR 3 text affected.
- PR 1's P-1, P-3 ratified 2026-10-22: untouched.
- All 42 findings Important: not regraded.

## Machine checks run

- `python3 scripts/spec-walk2-pr3-check.py` (new; runs `mr 0.1.0-dev (922027fe)` with the
  example's records and the `2of3-heir` test records): exit 0, 107 `ok`, 0 `FAIL`. It checks
  the set-end pattern against 7 mints (preset `none` and `classic`; one match each, no other
  warning matches); kit reading on 7 mints (sealed, open, executor, taproot, classic, 2of3
  with a co-signer, 2of3 with two seeds in one kit): every kit reads, every later line names
  a kit or is "other", totals 6, 7, 14 and 9 as the spec quotes; the placeholder legend covers
  every capitalised placeholder and lists none mr does not print; each E26 row matches its
  run refusal. RED once: `SPEC=<copy without the LEAD line>` → exit 1, "FAIL placeholder
  legend covers every placeholder (missing: ['LEAD'])". Its docstring says what it does not
  cover (layout, focus, rendering, the leads' English, other screens).
- Citations at 922027fe and Slint 1.18.1 printed and fragment-checked (scratch script, 30 ok,
  0 miss; shown RED once on a wrong line number, then the spec cite fixed to L3039-3057):
  `app/create.rs` L1091, L1287, L1289, L1293; `seating.rs` L5781; `error.rs` L1808, L2479,
  L2775; `guard.rs` L2495, L2560; `kits.rs` L1601, L1607, L1708, L1714, L2051, L2150;
  `kitrun.rs` L273, L276, L298, L304, L340, L354, L438, L441; `builtin_elements.rs` L515,
  L572, L3039, L3048, L3057, and no `dash` property.
- Runs quoted in the text: `mr verify MR1_CARD --network signet --digest 7cd98b1f15bf0b1b` →
  exit 1, "mr: `MR1_CARD` is a placeholder from `mr`'s printed text: …"; path calls for
  `owner-heir` and `3of5-2heirs` print `--keys` only among the legend flags; the example's
  Minted text names `--keys`, `--seat-check`, `--digest`, `--set-id`, `--seeds`; `mr verify
  --help`: `--seat-lines` "a file, or the text itself; only lines that begin "seat key:" are
  read"; `mr current --help`: `--lead` "2y, 26w, 30d, 36h".
- Contrast (WCAG formula): `#1D2A3C` on `#9FB3C8` 6.73, `#C9A46A` 6.21, `#7FA9C9` 5.81;
  `#3A4A60` on `#7FA9C9` 3.62.
- Library outputs (`wait_text(65_535)` = "409 days", "block 1,260,000, about Oct 2042"):
  pinned by `dashboard_format.rs` L128 and `create_round.rs` L901, L1858, in the suite below.
- Cite check `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0,
  `mr citations: 52, misses: 0`, `rpc misses: 0` (base 53: the removed example cite
  `crates/mr-cli/src/create.rs:1567`).
- CI policy jobs: `bash ci/code-docs-check.sh` → `code-docs check: ok (205 code files, 340
  docs files, 18 listed as code)`; `bash ci/run-decision-test.sh` → `run-decision tests: 72
  passed, 0 failed`; `bash scripts/check-unwrap-deny.sh` passes; in `nix develop .#`:
  `scripts/codec-check.sh` and `--self-test` exit 0, `scripts/deny.sh --self-test` "self-test
  passed".
- CI linux job in `nix develop .#` (`cargo 1.92.0`), each step once, logs grepped: `cargo fmt
  --all --check` 0; `cargo nextest run --locked --workspace --all-targets --no-fail-fast` 0,
  `641 tests run: 641 passed (1 slow), 9 skipped`; `cargo test --locked --workspace --doc` 0;
  `cargo clippy … -D warnings` 0; the same with `--target x86_64-pc-windows-gnu` 0. The
  suite ran while the spec was still being edited, so the two spec-reading tests were run
  again on the committed text: `create_texts_are_the_specs`, `spec_texts_are_verbatim` → 2
  passed.

## Not covered

- Layout, focus order and rendering (no build in this PR); the tile sizes, the kit-card
  cards-per-row rule and the page-from-top rule are untested numbers.
- The leads' and texts' English (PROVISIONAL).
- `3of5-2heirs` was not minted (no test records for seats @4 to @6); its kit, placeholder and
  warning lines are taken to be of the same forms (`kitrun.rs` prints every preset alike);
  its path call was run.
- The frozen plan gates (`scripts/plan-gate-*.sh`) were not run: they read their own plans.
- CI's windows, Xvfb and regtest jobs were not run here; the draft PR's CI runs them.

## STOPs

None.
