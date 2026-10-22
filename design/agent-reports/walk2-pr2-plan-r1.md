r1: 0C/5I/8M/1N

# Walk-2 PR 2 plan review r1 (refugium-wallet PR #52, head 5c69db6)

- Reviewer: Opus, medium effort. Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr2-r1`
  (detached 5c69db6). Brief: coordinator `briefs/walk2-pr2-plan-r1.md` with
  `review-brief-template.md`.
- Artifact: `design/PLAN_walk2_pr2.md`, its coverage and witness maps, spec erratum
  D24-E33 (056a278), the plan's E33 citations (65907e5). Authors: plan 78afeff (Opus,
  high); D24-E33 and its plan fold 056a278 / 65907e5 (Opus, high). This is r1, so no
  finding comes from a previous round's fix; each is tagged with the commit that wrote it.
- Gate re-run once: `bash scripts/plan-gate-walk2-pr2.sh` exit 0, "plan-walk2-pr2-check:
  88 passed, 0 failed", "plan-gate-walk2-pr2: 30 passed, 0 failed" (as the authors said).
- Run by me: `mr create --network signet --template-preset owner-heir --preset none
  --role creator=creator:B --role heir1=heir:P --role cosigner1=cosigner:B --seat-map B,P
  --heir-card heir1=executor: --no-other-cards-on-these-paths --height 327424 --time
  1792634352` (mr 922027fe, the `step2_letter_loss` (8) case with Eve as a Co-signer):
  exit 1, "mr: `--heir-card` value 1: the executor names no helper role (the run declares
  no helper role)"; with `--role helper1=helper --heir-card heir1=executor:helper1`: the
  "create needs a key for every seat" line. So D24-E33 (8) fails closed as the row says.
  Also checked: Slint 1.18.1 `line-height-factor` (Text, `i_slint_core` items/text.rs
  L62), `FlexboxLayout` `spacing` / `alignment`, `AccessibleRole::RadioButton`,
  `accessible-expandable/expanded`; Plex Sans hhea = typo metrics 1025/-275/0 (1.3 em);
  Plex Sans covers U+2713 and U+00B7, Cinzel every title glyph; `format::when` at 9 min
  per block gives "about Oct 2042"; the Theme tokens the plan names all exist.

## D24-E33: consistency and wrong results

No D24-E33 choice gives a wrong card, a wrong seat binding or an unrunnable command.
(8) fails closed at step 3 and at Mint (run above; a re-used Executor id cannot happen:
`next_id` only grows). (10), (16) clear nothing a holder did not change. Text
inconsistencies are M-1 to M-3; (6) against the plan is I-5.

## Important

### I-1 [78afeff] F-2 cannot rewrite two existing tests it is assigned to

Location: plan "Existing tests it contradicts", row `crates/refugium-view/tests/create_round.rs`
G1 ("S1 RED: F-2; …"), and rule F-2.

`create_step2_seat_map` (L502-511) sets seats `"b", "B", "F", "p"` on a fresh `2of3-heir`
model in Guided with no letter ticked in any kit; `create_step3_path_line` (L700-710)
switches `owner_heir()` to `2of3-heir` (Guided) and sets seats `B, B, F, P` before the
Co-signer holding F is added, then expects step 3's call ("typed @3 at …"). F-2 says
"first ticks X in the kit of the row that holds the seat's present letter": seats 2 and 3
have no present letter (and in `create_step2_seat_map` no row holds any letter), and in
Guided `choose_seat_seed(1, 'B')` is refused because seat 0 chose B, so `seat_map` is not
"B,B,F,P" and `create_step3_path_line`'s gate fails (step 3 never opens). Neither test is
named, so the implementer must invent the rewrite or STOP at S1 RED.

Fix text (add to the G1 row's Rule cell for `create_round.rs`): "`create_step2_seat_map`:
after `choose_preset`, `m.set_level(Level::Advanced)` first, then ticks B and F in the
start row's kit and P in a second row's (role Heir) before the seats; the letters upper
case; expected `seat_map` "B,B,F,P" unchanged. `create_step3_path_line`: before the step 1
change, `m.set_level(Level::Advanced)`; the Co-signer row with F is added and ticked
before the seats loop, and the loop calls `assert!(m.choose_seat_seed(seat, l))` with
'B', 'B', 'F', 'P'; the rest unchanged." (Advanced is what the fixture already means:
B on two seats is the same-seed shape.)

### I-2 [78afeff] `round_blocks_keep_their_look` cannot tell Sign in with from Address

Location: Names, "`ShownValue` gains `in property <string> value-family: Theme.mono`,
`Theme.body` on Sign in with (R-4)"; S4 row `round_blocks_keep_their_look` ("`node-signin`'s
look Plex Sans, `body-size`, `text`").

The test reads looks from Slint source by element id (`look_of`, round_screens.rs
L2631-2664, `element_at` L2445). Both LOOKS rows `node-address` (L2505) and `node-signin`
(L2516) name the one element `value-block` inside `ShownValue` (node.slint L80). With the
Names design, `value-block` reads `font-family: root.value-family`, so `look_of` returns
"root.value-family" for both rows: `node-address` (expects `Theme.mono`) and `node-signin`
(expects `Theme.body`) both fail at S4 GREEN whatever the screen draws. The implementer
must redesign the harness or the component, which the plan does not decide.

Fix text (Names, replace the `ShownValue` sentence): "`ShownValue` is unchanged (Address).
Sign in with is no longer a `ShownValue`: `node-signin := VerticalLayout { spacing: 6px; }`
holding the same label `Text` and `signin-value := SelectableText { text: "Cookie file";
font-family: Theme.body; font-size: Theme.body-size; color: Theme.text; min-width: 0px; }`."
S4 row `round_blocks_keep_their_look`: "LOOKS row `node-signin` names element
`signin-value`: `SelectableText`, `Theme.body`, `Theme.body-size`, `Theme.text`;
`node-address` unchanged (`value-block`, `Theme.mono`)." Build mutant (S4):
"`signin-value` with `font-family: Theme.mono` (`round_blocks_keep_their_look`)".

### I-3 [78afeff] Create step 4's card strings: 15 px required, 14 px pinned, no change named

Location: S4 row `round_type_roles` ("Create step 4's card strings Plex Mono 15 px");
Names; S4 row `round_blocks_keep_their_look`.

`create-card` (create.slint L497) is a `SelectableText` with the default `body-min`
(14 px). `round_type_roles` requires 15 px (§5.2 "card strings 15 px", and D24-E33 (3):
"'card strings 15 px' is card strings shown as a value (Create step 4's)"). Names never
says `create-card` changes size, and the existing LOOKS row `create-card` (round_screens.rs
L3152-3161: `Theme.mono`, `Theme.body-min`) is not in the S4 rewrite. At S4 GREEN one of
the two rows fails whichever size is built: a STOP the plan could have decided.

Fix text: Names (`ui/round/create.slint`): "`create-card` sets `font-size:
Theme.body-size` (§5.2, D24-E33 (3))". S4 row `round_blocks_keep_their_look`, Expected
adds: "`create-card` Plex Mono, `body-size`, `text`". Existing-tests table, new line:
"`crates/mr-gui/tests/round_screens.rs` | LOOKS row `create-card` | S4 RED: `Theme.body-size`".
Build mutant (S4): "`create-card` left at `Theme.body-min` (`round_type_roles`)".

### I-4 [78afeff, extended by 65907e5] `round_type_roles`' whitelist fails on text the plan keeps

Location: S4 row `round_type_roles`, "on Create and Restore … every text item's look is
a row of §5.2's table, … or one of: …".

The walk covers every text item (the `fonts.rs` helper it reuses takes `Text` and
`TextInput`) on every tour window. Three items drawn today are in no listed look:
(a) Create step 2's row token, `Text { text: row.token; font-family: Theme.mono; color:
Theme.text-muted; }` (create.slint L332; 15 px from the window's `default-font-size`),
which the plan removes only at S7 (`CrRow` "loses `token`", mutant (token-shown)): the
tour window "Create step 2" fails at S4 GREEN; (b) the tick's check mark, `Text { text:
"✓"; color: Theme.on-frost; font-size: 14px; }` (create.slint L217-223, Plex Sans 400),
drawn on every ticked box of the tour (step 2's letters, the other-cards tick, from S8 the
first-word ticks) and never removed; (c) `PanelRow`'s layout copy, a `TextInput` in Plex
Mono 14 px with `color: transparent` (parts.slint L299-308), on every panel with lines
(Create step 4 Minted). So the row cannot pass at S4, nor after S7 for (b) and (c), without
the implementer widening the whitelist on its own.

Fix text (the row's Expected, after "the header's and the status bar's other texts"):
"; a tick's check mark (Plex Sans 14 px 400 `on-frost`); and no text item whose colour is
fully transparent is checked (`PanelRow`'s layout copy). At S4 the whitelist part skips
the window 'Create step 2' (its row token goes at S7)." S7 RED adds a row
"`round_type_roles` | (rewritten) the whitelist walks 'Create step 2' too | as S4's,
with 'Create step 2' included | (token-shown) the token `Text` kept" to
`crates/mr-gui/tests/round_screens.rs`, and S7's filter gains `test(=round_type_roles)`
(11 rows).

### I-5 [056a278 / 65907e5] Restore step 1's 26 px: the spec says it, the plan builds 20 px

Location: spec §12.1 ("… or, on step 1, the Node form's own title 'Node' … With no intro,
26 px stand under the title [D24-E33 (6)]"); plan R-4 ("on Restore step 1 … only its
title (and the kicker above it) changes there"), Names (restore.slint: `StepHead` for
steps 2 to 6; step 1 through `NodeForm`), row `create_page_heads_on_screen` (Restore steps
2 to 6 only).

`NodeForm`'s column is `NodeColumn` with `spacing: 20px` (node.slint L130-133), so Restore
step 1 shows 20 px under "Node" where §12.1 (as D24-E33 (6) placed it) says 26 px. The
plan both contradicts the spec (the plan is then the defect) and leaves how to build it
(the Node screen shares `NodeForm` and must keep its look, R-4) to the implementer, with
no row.

Fix text: Names (`node.slint`): "`NodeForm` puts 26 px under its title when `kicker` is
not empty (Restore step 1), 20 px otherwise (the Node screen keeps its look)". Row
`create_page_heads_on_screen`, Expected adds: "Restore step 1: the title 'Node''s bottom
to the next element's top 26 px; the Node screen: 20 px". Build mutant (S4): "`NodeForm`
with 20 px whatever `kicker` (`create_page_heads_on_screen`)". If D24-E33 (6) meant steps 2 to 6 only, the
alternative fix is a spec erratum moving §12.1's sentence to say so; the plan must take
one of the two.

## Minor

- M-1 [056a278]: §8.3 step 3 keeps "Each Path line is a selectable block" next to D24-E33 (12)'s "'Path:' … not a block, then … the path alone as the block"; say "each Path line's path".
- M-2 [056a278]: D24-E33 (2) and (17) cite "§5.5 [D24-E30] keeps a block's size", but §5.5 says a block keeps "the font, size, colour", and (17) (like R-4's Sign in with) changes a block's font; say these override §5.5's sentence for those blocks.
- M-3 [65907e5 / 056a278]: plan R-4 ("only the title changes, plus the two texts") and §5.2 ("their texts are otherwise unchanged") predate D24-E33 (15), which also changes "What mr printed" on Balance, Receive and Send; cite (15) in both.
- M-4 [78afeff]: F-1 names "the first `add_participant()`", but `create_round_behaviour.rs` L584, L666, L745 and `create_round.rs` L470 add rows in a loop or `map` closure; say how (e.g. `let r = if i == 0 { participants()[0] } else { add_participant() }`).
- M-5 [78afeff]: `create_rail_on_screen` says "(its typed record cleared)" but its fixture ("`owner_heir` filled through the bridge") types no record; say "with REC0 and REC1 typed at step 3 first".
- M-6 [78afeff]: `create_rail_statuses` "minted → 4 Done" after seat 1 re-chooses P needs REC1 typed again and P's first-word tick again, and "seat 1's key field edited (the card cleared) … Mint again" does not say the edit (e.g. "" then REC1); name them.
- M-7 [78afeff]: `round_type_roles` pins "Export each seat's key at this path", "This Mint was refused", "Kits", "Closing checklist" at 19 px, but Names never says create.slint's 17 px `Heading`s (L430, L436, L521, L533, L536, which also draw "Correct what mr names …") become `SectionTitle`s.
- M-8 [65907e5]: D24-E33 (14) wraps step 1's slot-table pills, and S6 builds them (`create_step1_pills_on_screen`), but Names puts them in `PillRow` only "from S7"; say S6.

Deferred minors in touched text, re-graded: `walk2-pr2-spec-r1-deferred-minors` M-1
(the Executor mode line's "a note naming <that row's title>", next to (8)'s new text)
and M-2 ("409 days" and mr's "about 410 days", now in one spoken description by (7))
stay Minor (text only, no wrong card). r1 M-3 to M-5 and r2 M-3 are closed by D24-E33.

## Nit

- N-1 [78afeff]: Names writes `SEED_PILL` as ("<L> · <…>"); the spec's text is "<L> · <the row titles of the kits that hold L, joined by ', '>", which `create_texts_are_the_specs` needs verbatim.

Design concern (ungraded): with D24-E33 (8), step 2 shows nothing for an orphaned
Executor mode (no pill chosen, no line, the gate passes); the holder meets it only at
step 3 as mr's "`--heir-card` value 1 … helper role" text, in tokens. A step 2 notice
under the heir's mode pills would say it where it can be fixed.
