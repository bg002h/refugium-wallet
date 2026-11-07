# PLAN: W-14 Stage 2 S5, step 4 "Seeds and keys" for Build my own (slim)

**What this is.** The build plan for `design/SPEC_w14s2_s5_seeds.md` (spec signed off after r3,
fold 07bec64; merged to main as PR 75). It is a **slim plan**: the spec holds every decision, text,
refusal and case; this plan holds order, rows, gates, commit shapes and the names the implementer
would otherwise choose. Where plan and spec disagree the spec wins and the plan is the defect. Any
point neither decides is a STOP (list below). The S5-14 STOPs are closed by the architect rulings
folded into the spec; they are not reopened. Brian's rulings bind: independent seeds only; sort only
a lone multisig with no other paths or locks; two seeds with one letter are REFUSED; the signer line
is his text, exact; a lone seed keeps its letter and key field on a kind change (S5-E8);
`mnemonic` 0.106.0 or later is named on the page.

**Starts from.** refugium-wallet main at 8b0d8d1 (PR 75, the spec, merged). The build branches from
main. S4 is built (Build my own steps 1 to 10 exist).
Slint 1.18.1, Rust 1.92.0. mr-codec's pin does not change. The installed `mr` is
`mr 0.1.0-alpha.1 (93643997)` and `mnemonic` is 0.106.0; `scripts/s5-spec-gate.sh` ran against them:
25 cites, 10 W, 5 U, 6 mr rows, 6 gui-cmds, 11 cmd rows, 0 failures (and its `--self-test` passes).

**Who builds it.** One implementer, one git worktree off `/tmp`, test first: each group's RED commit
(tests seen to fail), then its GREEN commit. Follow `coordinator/RULES.md` and "Implementer protocol"
below. Step M (the toolkit manual) is a separate PR in mnemonic-toolkit by the same or a second
implementer.

**What the build changes** (and nothing else): `crates/refugium-view` (`create/menu/{seeds,derive,
checks,consent,mint}.rs` and `create/mod.rs`'s seed, seat and page items), `crates/mr-gui`
(`src/create_round.rs`'s `seed_blocks()` and the step 4 page in `ui/round/create.slint`), this repo's
`design/` (`SPEC_w14s2_s5_seeds.md` text edits E1 to E6, `SPEC_w14s2_s4_create.md` and
`SPEC_w14s2_s5_seeds.md` cite re-points, `SPEC_ui_refugium_wallet.md` §8.3, `FOLLOWUPS.md`), and in
mnemonic-toolkit `docs/manual/src` (step M). **Not touched:** mnemonic-refugium (mr, mr-codec), the
mr-codec pin, the Preset entry's code, `ci/` and `.github/` (this plan's PR edits neither:
`design/SPEC_w14s2_s5_seeds.md` is already on `CODE_DOCS` in `ci/run-decision.sh` and re-included at
`.github/workflows/ci.yml` lines 89 and 127; this plan's gate names no design file, so it adds nothing
to the list; `bash ci/code-docs-check.sh` passes on this branch).

## STOP and report (do not choose) when

- A test or text the spec does not decide turns up (a name, a wording, an order, an edge case).
- An existing test NOT on the "tests that change" list fails at a GREEN.
- **Q-1, the Copy button: closed by the architect (design/agent-reports/s5-plan-architect-q1-q2.md);
  spec erratum S5-E9 via S0 rows E5 and E6.** Every command line has a "Copy" button to its right,
  copying the line as drawn by a plain copy (`RoundBridge.copy`), with S5-E9's spoken texts.
- **Q-2, the manual's placement: closed by the architect (design/agent-reports/s5-plan-architect-q1-q2.md).**
  Step M adds one chapter, `docs/manual/src/30-workflows/3C-making-a-lettered-seed.md` (see Step M).
- A per-seed disclosure's state when the seed list changes (S5-5 says only that a letter change
  redraws it "open or closed as it was"): the implementer keeps the state of the seed at the same
  seed index; if a row needs more than that, STOP.
- Any parked follow-up (table "Deferred minors") would have to be decided to make a row pass.
- A GREEN moves a cited line (for example `seeds.rs:118`) and the spec gate then fails: that is not a
  STOP; re-point the cite in the same commit (protocol below).

## Phases and step order

Each group is a RED commit (stubs of the group's public items, with `unimplemented!()` bodies, plus
the tests, plus the rewrites of existing tests the group changes) and a GREEN commit (bodies, the
Slint or text edits the group needs, the FOLLOWUPS lines it closes). A RED commit must show every
named row failing, and nothing else newly failing, with the printed command, and, from the worktree root inside the devShell, `cargo nextest run --locked -p refugium-view --test create_menu --no-fail-fast -j 8 > red-<id>-all.txt 2>&1` (G6: `-p mr-gui --test create_menu_behaviour`), then `grep -E '^\s+FAIL \[' red-<id>-all.txt`: every line names one of the group's FILTER rows or a CHANGE test this RED commit rewrites; the build report pastes both. Commit shapes: `RED
<id>: <title>` and `GREEN <id>: <title>`.

| Id | Step | Rows built |
|---|---|---|
| S0 | spec text edits E1 to E6 (below) and FOLLOWUPS dispositions | gate part "spec edits" |
| S1 | behaviour-neutral reshape: `SeedId` gets a kind (no RED; the suite keeps its pass count) | none |
| G1 | role seeds: which seed fills a seat, order, titles, identity, request, seed cap | 3 view rows |
| G2 | letters: the shared-letter refusal text and the help | 2 view rows |
| G3 | the sorted shape and the minted template | 2 view rows |
| G4 | step 4 page parts and the explanation | 2 view rows |
| G5 | seed blocks, make commands, record command, no BitBox02 line | 4 view rows |
| G6 | mr-gui: the step 4 page drawn | 2 gui rows |
| G7 | SPEC_ui §8.3 pointer, cite re-points, FOLLOWUPS closure, full CI (the controller then runs `coordinator/scripts/mutation-gate.sh <worktree> origin/main` before review, per RULES-main "Mutation gate and risk class"; not an implementer step) | gate green |
| M | the toolkit manual PR (S5-13 item 2): chapter 3C | gate `manual` mode |

Order is fixed: S0, S1, G1 to G7, then M (M may run beside G1 to G7; it ships
after the GUI PR is reviewed, as the page names `mnemonic` 0.106.0 and the manual has to hold the
page the GUI points to). Each row sits after everything it asserts on: the page rows of G4 and G5
read G1's seeds and G2's letters; `s5_record_command` reads G1's seats; the mr-gui rows of G6 draw
G4 and G5's model.

**S0 text edits (the spec file only; all six are exact):**

| Id | Where | Old | New |
|---|---|---|---|
| E1 (s5-spec-r1-m1) | S5-12 existing table, a new last row | none | "refugium-view create_menu::s4_what_mint_makes" with Why "§S5-3: Bob's Co-signer seed and Heir seed (two letters), 4 seats' seeds, 4 first-word ticks, `mr_full` with four words" |
| E2 (s5-spec-r3-m6) | S5-12 existing table, a new last row | none | "refugium-view create_menu::s4_hot_cold_consent" with Why "§S5-3: seeds carry a kind; the Creator's and a Co-signer's seeds are named as before (rows S4-M03 and S4-M15 keep their values; helper calls rewritten)" |
| E3 (s5-spec-r3-n1) | line 3 | "Status: draft 1 for review (spec round 1)." | "Status: signed off after review r3 (fold 07bec64)." |
| E4 (s5-spec-r3-m2) | S5-8, the sentence "mr stores the `@i` of a `sortedmulti` in card seat order; the GUI's seats are already ascending, so the template mr stores is the one the GUI wrote (row S5-M01)." | that sentence | "mr stores a sorted unit's `@i` as the GUI wrote them; any order gives the same addresses (row S5-M01)." |
| E5 (plan Q-1) | S5-6, line 244, in place | "today's command lines have):" (the text "each with a Copy button as today's command lines have):") | "§S5-11 S5-E9 rules):" (so the text reads "each with a Copy button as §S5-11 S5-E9 rules):") |
| E6 (plan Q-1) | S5-11, a new bullet on its own line, inserted before the line starting "- No spec text affected:" | none | "- **S5-E9 (plan Q-1, architect).** §S5-6's "each with a Copy button as today's command lines have": no command line has one today (the Create round's only Copy buttons are the glance card's and "What Mint makes"'s). Every command line on step 4's page (`mnemonic --version`, each seed's four, each seat's record command; not the `cat > seed-<L>.txt` inside the record's remedy text) is a selectable block in monospace with a secondary button "Copy" to its right. "Copy" puts the line's text as drawn on the clipboard, its values put in and no line break added, as the glance card's Copy does: not excluded from clipboard history and not cleared (no command holds a secret); nothing else shows. Spoken: "Copy the command that checks mnemonic's version"; "Copy the command that makes seed-<L>.txt"; "Copy the command that lists the words that can end seed-<L>.txt"; "Copy the command that adds the last word to seed-<L>.txt"; "Copy the command that counts the words in seed-<L>.txt"; "Copy the key record command for <seat name>" (§S4-7's seat name). Why: the record command is one line of about 250 characters whose `--path` and `awk` label must agree; retyping it can print a record whose origin is not its key's." (the `"` are plain `"` in the spec) |

S0 keeps every line count of the spec up to S5-10: wrap E4's new sentence over the same three lines and change E5 on line 244 alone (the rows of
E1 and E2 and E6's bullet sit after the units the coverage map names, so they move nothing it cites). The checker
(part 1) fails if a unit's line moved. The gate's part "spec edits" accepts the old text before S0 and
only the new after it.

## Implementer protocol

- `$HOME/.cargo/bin` first in PATH outside the devShell (inside it, the gate keeps the devShell's own
  1.92.0 cargo first: mr-gui test binaries linked by `$HOME/.cargo/bin`'s cargo inside the devShell
  cannot load libfontconfig); `cargo --version` is 1.92.0. Always `--locked`; never `--release`.
  Capture the gate once, from the worktree root, to a file, then grep it: see "Gates" for the line.
- A RED commit's proof is its printed command run before the GREEN: the output is pasted in the build
  report. A row is "seen to fail" only for the reason its entry gives.
- Each RED row names the wrong implementation it catches. At each GREEN the implementer plants that
  mutant in a scratch copy, runs the printed command and sees the row fail, then reverts; the report
  lists them. The sorted-shape mutants are also shown by the gate (part "mutants").
- A GREEN that moves a cited line re-points the cite in the same commit and re-runs both
  `scripts/s5-spec-gate.sh` and `scripts/s4-spec-gate.sh`. Cites at `seeds.rs:118`
  (`self.other_with(s, l).is_some()`) and `checks.rs:16` (`MAX_SEEDS`) are the likely ones.
- Test seams. Tests go in `crates/refugium-view/tests/create_menu.rs` (new rows) and
  `crates/mr-gui/tests/create_menu_behaviour.rs`. Rows that read the model use no API. Rows that need
  mr's truth call `mr_codec::api::create` in-process through `RealApi` with in-memory I/O (as S4's
  rows do), never the `mr` binary and never a node or network. Key records come from the existing
  support file `crates/refugium-view/tests/support/menu_records.rs`. Test seeds are signet only.
- Names the plan decides (the spec does not name them; they are code, not holder text):
  `SeedId { person, kind: SeedKind }` with `SeedKind` = `Creator`, `Cosigner`, `Heir`, `Emergency`;
  the test helpers `creator_seed(p)`, `cosigner_seed(p)`, `heir_seed(p)` and `emerg(p)` replace
  `seed(p)` and `emerg(p)` in `create_menu.rs`. `SeatBlock` (`create/mod.rs`) gets one field,
  `pub record: Option<String>`, the seat's S5-7 record command: `seat_blocks` sets it to
  `Some(record_command(s, <the seat's letter>, run::NETWORK))` for a Build-my-own seat whose letter
  is known, at any step (`seat_blocks` reads no step; only step 4 draws it), and to `None` on a
  preset or for a seat with no letter. The G5 RED commit adds the field with `record: None` in
  `seat_blocks` (it never calls the `record_command` stub, so `seat_blocks`' callers keep passing).
  Every other name follows the existing items.
- TRACE rows: the S5-12 table's Asserts cell and the plan legs below are binding. A plan leg is a
  case the spec decides on a sentence a spec row quotes; a case the spec does not decide is a STOP.
- Intermediate commits are not releasable; the PR merges as a whole.

**S1 (behaviour-neutral).** `SeedId` becomes `{ person, kind }`. The kind of a person's one
non-emergency seed is Creator for the Creator, else the kind of the person's first path in step 3's
order (a Multisig or Decaying multisig path: Cosigner; a Primary or Secondary heir path: Heir). The
identity stays person-level in S1: `Letters` and the key fields still key on the person and
emergency-or-not, so no behaviour changes. The helpers above replace the literals in
`create_menu.rs` (about 50 uses) and `s4_hot_cold_consent`'s model. Proof: the `create_menu`
binary and the full suite give the same pass count as before S1 (both counts are printed in the
commit message).

## Spec text edits: S0 (above) and the deferred-minor follow-ups the build applies

Applied by this plan: s5-spec-r1-m1 (E1), s5-spec-r3-m6 (E2), s5-spec-r3-n1 (E3), s5-spec-r3-m2 (E4
and the `s5p_sorted_mint` leg), s5-spec-r3-m4 (the `s5_record_command` testnet and regtest legs),
s5-spec-r1-m5 (the coordinator catalog rows for `s5-spec-gate.sh` and this plan's gate, added by the
plan author), s5-spec-r3-n2 (the n = 16 leg of `s5_sorted_shape`).

## Deferred minors: disposition (every `s5-spec-*` deferred-minor)

Each stays `deferred-minor` unless it says applied. "Parked" means the exact holder-visible text or
the fix is not decided in the spec; the owner is the next S5 spec fold or the stage named.

- `s5-spec-secret-hardening`: parked (S5-13 item 3); a later hardening stage.
- `s5-spec-letter-a`: parked (S5-13 item 4); the stage that ships roots.
- `s5-spec-architect-folds`: parked (S5-13 item 5); staging file and walk ledger live on other branches.
- `s5-spec-r1-m1`: applied by S0 (E1).
- `s5-spec-r1-m2`: parked; the fix names mr's refusal as the reason in S5-3, a spec wording change.
- `s5-spec-r1-m3`: parked; adding an mr-row or retitling S5-C08 is a spec change.
- `s5-spec-r1-m5`: applied; the catalog rows are in the coordinator's `scripts/catalog/refugium-wallet.tsv`.
- `s5-spec-r1-n1`: moot; this plan's PR edits no `.github/` file and the build PR adds none.
- `s5-spec-r2-m1`: parked; the optional sentence is holder-visible text the spec did not decide.
- `s5-spec-r3-m1`: parked; one seat per (seed, refuge) against S4-8, a spec reconciliation.
- `s5-spec-r3-m2`: applied by S0 (E4).
- `s5-spec-r3-m3`: parked; the record remedy text is holder-visible and undecided.
- `s5-spec-r3-m4`: applied; legs of `s5_record_command` (testnet and regtest cards).
- `s5-spec-r3-m5`: parked; step M creates the page (chapter "Making a lettered seed", 3C), but naming the manual in step 1's text is holder-visible wording the spec did not decide.
- `s5-spec-r3-m6`: applied by S0 (E2).
- `s5-spec-r3-m7`: parked; the stderr note text is holder-visible and undecided.
- `s5-spec-r3-n1`: applied by S0 (E3).
- `s5-spec-r3-n2`: applied; the n = 16 leg of `s5_sorted_shape`.

## Rows

TRACE rows: the Rule cell (S5-12's Asserts) and its plan legs are binding. Names starting `s5_` are
S5-12's; names starting `s5p_` are this plan's, for spec sentences no S5-12 row quotes. All view rows
are in `crates/refugium-view/tests/create_menu.rs`, gui rows in
`crates/mr-gui/tests/create_menu_behaviour.rs`. Every row's RED reason: G4 and G5 rows panic "not implemented" from the stubs of the group's new items; `s5p_no_bitbox_line` fails at its first assertion (`assertion failed`), since the RED commit's `seat_blocks` leaves every `record` `None`. G1, G2, G3 and G6 rows fail at their first assertion of S5 behaviour against today's code (`assertion `left == right` failed` or `assertion failed`), and no existing item is stubbed. There are
13 view rows and 2 gui rows.

**Row index** (machine-read by the gate; one line per row: row, crate, group):

| Row | Crate | Group |
|---|---|---|
| `s5_role_seeds` | view | G1 |
| `s5_role_values` | view | G1 |
| `s5p_too_many_seeds` | view | G1 |
| `s5_shared_letter_refused` | view | G2 |
| `s5_letter_help` | view | G2 |
| `s5_sorted_shape` | view | G3 |
| `s5p_sorted_mint` | view | G3 |
| `s5_page_parts_order` | view | G4 |
| `s5_order_explanation` | view | G4 |
| `s5_block_disclosure` | view | G5 |
| `s5_make_commands` | view | G5 |
| `s5_record_command` | view | G5 |
| `s5p_no_bitbox_line` | view | G5 |
| `s5_seeds_page_on_screen` | gui | G6 |
| `s5p_seed_block_on_screen` | gui | G6 |

**Filters** (machine-read: group, crate, test binary, names):

FILTER G1 view create_menu s5_role_seeds s5_role_values s5p_too_many_seeds
FILTER G2 view create_menu s5_shared_letter_refused s5_letter_help
FILTER G3 view create_menu s5_sorted_shape s5p_sorted_mint
FILTER G4 view create_menu s5_page_parts_order s5_order_explanation
FILTER G5 view create_menu s5_block_disclosure s5_make_commands s5_record_command s5p_no_bitbox_line
FILTER G6 gui create_menu_behaviour s5_seeds_page_on_screen s5p_seed_block_on_screen

**Tests that change** (machine-read: the six of S5-12 `CHANGE`, and the two this plan adds with
`CHANGE+`; group = the last group that edits the test; any other existing test failing at a GREEN is
a STOP):

CHANGE view create_menu s4_seed_letters G2
CHANGE view create_menu s4_templates G3
CHANGE view create_menu s4_seat_derivation G1
CHANGE view create_menu s4_request_fields G1
CHANGE view create_menu s4_two_role_kit_lines G1
CHANGE gui create_menu_behaviour s4p_seeds_on_screen G6
CHANGE+ view create_menu s4_what_mint_makes G1
CHANGE+ view create_menu s4_hot_cold_consent S1

Notes on the changes. `s4_seed_letters`: G1 rewrites its order-and-titles part (the other parts pass
unchanged at G1), G2 rewrites the refusal text and the help. `s4_what_mint_makes` (uses `m15d()`: Bob
Co-signer and Heir) changes at G1 to the E1 row's values; `s2_executor_who_is_no_longer_a_helper_names_no_mode`
also uses `m15d()` and asserts no seeds, so it must stay green unchanged. `s4_hot_cold_consent`
changes only its helper calls at S1 (rows S4-M03 and S4-M15 keep their values; E2).

### G1: role seeds (S5-3)

- `s5_role_seeds`. As S5-12: the seat-to-seed table row by row (Emergency key to the Creator's
  emergency key; Primary and Secondary heir to the person's Heir seed; Multisig and Decaying multisig
  to the Creator's seed, the Co-signer seed if Co-signer is a role, else the Heir seed); order (the
  Creator's or Co-signer seed, then Heir seed, per person in row order, then emergency keys in row
  order); titles ("Dave's Co-signer seed" and "Dave's Heir seed" for two seeds, "Dave's seed" for
  one); the Identity cases of S5-E8 with the exact expected values in the S5-12 row (Dave G kept and
  seat 1's field kept; the same after the tick is removed; the two-seed split gives B and G, seat 1
  cleared, seat 2 kept). Plan legs: (a) one seed becomes two and back: the seed whose kind stays keeps
  its letter; (b) an Executor has no seed. Mutant: a seed keyed by person and kind alone (the Identity
  case gives B and a cleared field).
- `s5_role_values`. `cosigner1=cosigner:M` and `cosigner1=heir:G` for Dave's two seeds with the seat
  map `B,M,G` (row S5-M04); a one-seed person lists their one seed in each role's value as today
  (row S4-M15's form). Mutant: both letters in both values (S4-8's old form).
- `s5p_too_many_seeds` (spec S5-3 last paragraph: "S4-6's gate item for too many seeds now counts
  role seeds"). A card with 16 role seeds does not trip S4-6 item 10; 17 does, with S4-6's text
  unchanged; built with people holding both Co-signer and Heir (two role seeds each) so that the
  person count stays below 16 while the seed count crosses it. Mutant: counting people, not seeds.

### G2: letters (S5-4)

- `s5_shared_letter_refused`. The pill of a letter another seed has is disabled with the new reason
  text of S5-4 (verbatim, with `<L>` and the other seed's title put in); `set_seed_letter` returns a
  refusal and leaves the letter; two seeds of one person (Dave's Co-signer and Heir seeds) cannot
  share; S5-M03 is the mr-side reason (gate row). Mutant: the old reason "<L> is <title>'s letter."
  or a warning that lets the letter through.
- `s5_letter_help`. The help under the pills is S5-4's text verbatim. Mutant: S4-7's old help.

### G3: sorted shape (S5-8)

- `s5_sorted_shape`. Sorted only when the refuge has one path, that path is a Multisig of 2 to 15
  people, and there is no wait and no Not before: the template is `wsh(sortedmulti(k,@a,@b,...))`.
  Plan legs: n = 15 sorts, n = 16 stays `multi` (s5-spec-r3-n2); a second path unsorts; a wait alone unsorts; a Not before alone unsorts (two legs); a Decaying multisig never sorts; non-ascending seats keep path order in the `@i` list
  (`sortedmulti(2,@2,@1)` is a legal template; E4). The machine-read models:

CASE sorted 1 multisig 2 free yes
CASE sorted 1 multisig 15 free yes
CASE sorted 1 multisig 16 free no
CASE sorted 1 multisig 3 lock no
CASE sorted 2 multisig 3 free no
CASE sorted 1 decaying 3 free no
CASE sorted 1 primary 1 free no
CASE sorted 1 emergency 1 free no

  Mutants (each differs on some CASE line; the gate shows it): n up to 16; locks ignored; other
  paths ignored; Decaying sorted too; n from 3; n up to 14.
  Also the mutant "Not before ignored (only a wait unsorts)": the CASE lines carry one lock flag, so the gate
  does not show it; the Not before leg above kills it.
- `s5p_sorted_mint`. Row S5-M01's card in the model: seeds with letters B, G and M (test words
  bacon, gas and slice), one refuge "Joint" whose only path is a 2-of-3 Multisig with no lock. It
  mints in-process through the helper `mr_run` (create_menu.rs:1926, `hot` false), which this row's
  RED commit extends to return `(code, stderr, stdout)`, stdout from `o.stdout()` (its three callers
  take `(code, err, _)`): exit 0 and a stdout line equal to
  `template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))` (row S5-M01's `out` line; S5
  prints no address, so the row asserts none). The same refuge with a second Multisig path of two of its seats is the unsorted card: exit
  0, and the stdout line starting `template, in the stored numbering: ` holds `multi(` and no
  `sortedmulti(` (if mr refuses it, STOP). The sole-path refuge given a wait is never requested
  sorted (row S5-M02b: mr refuses a sorted unit with a wait): the model's template holds no
  `sortedmulti(`, and its mint exits 0. Mutant: the sorted template kept after a lock is added.
- Existing `s4_templates` changes at G3 as S5-12 says (`wsh(sortedmulti(2,@0,@1))` for a sole-path
  two-person Multisig; with a wait, `multi` as today).

### G4: page parts and explanation (S5-1, S5-2)

- `s5_page_parts_order`. The four headings in order ("Letters and key order", "Your seeds", "Make
  each seed", "Each seat's key") and the text under step 4's title, verbatim; step 4 still has no
  gate of its own. Mutant: "Your seeds" before the explanation.
- `s5_order_explanation`. The three paragraphs and the closing one, verbatim; per refuge in plane
  order one line by shape (one seat in total; sorted; any other with the order list "@i seat name"
  ascending by `@i`, joined by ", "); the S4 Vault line is "Vault: key order matters. ... Its
  order: @0 Alice's seed, @1 Alice's emergency key, @2 Bob's seed, @3 Carol's seed" (the S5-12 row);
  a refuge with no path has no line; a plane change updates the lines. Mutant: the "any other" line
  for a sorted refuge.

### G5: seed blocks, make and record commands (S5-5, S5-6, S5-7)

- `s5_block_disclosure`. "Show letter B's 128 words" is closed at first; open it shows the 7-flip
  text verbatim and 128 lines "0000000 avoid" ... "1111111 cable" for B (numbers = index - 128 x
  letter number, A = 0, from `block_bounds`); a letter change redraws it. Plan leg: letter A starts
  at "0000000 abandon". The existing "Show the letter table" disclosure appears once, under the first
  seed block. Mutant: numbers from the index, not the block offset.
- `s5_make_commands`. Per seed in order, headed "<seed title> (letter <L>)": the command lines
  `cat > seed-<L>.txt`, `mnemonic final-word --from phrase=- < seed-<L>.txt`, `cat >>
  seed-<L>.txt`, `wc -w < seed-<L>.txt` with the S5-6 texts verbatim; the lead text once above the
  first subsection; the program text with `mnemonic --version` and the "not found" text once, under
  the lead text and above the first seed's commands. Plan leg: an emergency-key seed gets a subsection
  too. Mutant: `<L>` left unreplaced, or the program text repeated per seed. Plan leg (S5-E9): each
  command line's Copy spoken text, with `<L>` put in, and the copied text equal to the line. Mutant: a
  spoken text with `<L>` unreplaced.
- `s5_record_command`. The record command (S5-7's single line, verbatim) with `<i>`, `<L>`, `<c>`,
  `<net>` put in is built by one new pure item in `crates/refugium-view/src/create/mod.rs`,
  `pub fn record_command(seat: usize, letter: char, net: mr_codec::api::Network) -> String`: `<i>` is
  `seat`, `<L>` is `letter`, `<c>` is `net.coin_type()` (0 for `Main`, 1 for the others), `<net>` is
  `mainnet` for `Main`, else `net.as_str()` (`signet`, `testnet`, `regtest`). The card's network is
  the one Create mints on, `run::NETWORK` (`crates/refugium-view/src/create/run.rs:17`, always
  Signet today), so on a real card `<net>` is always `signet` and `<c>` 1; no `Node` or profile is
  read. The row first calls the item directly (write `mr_api::Network::…`: the file already imports
  `refugium_node::node::Network`), so at RED it panics "not implemented" from the item's stub; the
  RED commit stubs the item and `seat_blocks` does not call it before the GREEN. A mainnet card:
  `record_command(0, 'B', mr_api::Network::Main)` equals exactly
  `[ "$(wc -w < seed-B.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/0'/0'" --network mainnet < seed-B.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/0h/0h]" x}'`;
  a signet card: `record_command(2, 'G', mr_api::Network::Signet)` equals exactly
  `[ "$(wc -w < seed-G.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/1'/2'" --network signet < seed-G.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/1h/2h]" x}'`;
  plan legs (s5-spec-r3-m4) a testnet card and a regtest card: `record_command(2, 'G',
  mr_api::Network::Testnet)` and `(…, Regtest)` equal the signet string with `--network signet`
  replaced by `--network testnet` and `--network regtest`. Then on a Build-my-own card at step 4,
  each seat block's `record` (`seat_blocks(&node)[s].record`) equals
  `Some(record_command(<seat>, <its letter>, mr_api::Network::Signet))`; the
  "If it prints nothing ..." remedy text verbatim; the signer line (Brian's text, exact) once, above
  the first seat block and in no seat block. The record text, the 24-word guard and the `awk` tail
  are the gate rows S5-C06, C07, C09, C10, which run on `mnemonic` itself. Plan leg (S5-E9): each
  seat's Copy spoken text "Copy the key record command for <seat name>". Plan leg (S5-9, STOP-3): on a preset card (`choose_preset("2of3-heir")`, step 4) every seat block's `record` is `None` and the page has none of S5's parts (no "Letters and key order", "Your seeds", "Make each seed" or "Each seat's key" heading, no lead, program or signer text). Mutant: coin 0 on every
  network, or the signer line per seat; the record command and signer line on every entry's step 4;
  `main` for `Main` (mr's spelling, which `mnemonic` refuses); the seat blocks built for
  `Network::Main`; `<i>` always 0.
- `s5p_no_bitbox_line`. On `example()`'s Build-my-own card (`connected(324_700)`), `seat_blocks` is
  not empty, and for each block: first `record.is_some()` (at RED every `record` is `None`, so the
  row fails here with `assertion failed`), then the block's `Debug` text (`format!("{b:?}")`, every
  field) holds no `BitBox02` (S5-7: BitBox02's multisig is sorted). Mutant: a per-seat BitBox02
  line (for example appended to `record`).

### G6: mr-gui (S5-1 to S5-7 drawn)

- `s5_seeds_page_on_screen`. The four parts drawn in order; the disclosure opens; Copy legs (S5-E9): with a
  recording clipboard installed by `round_fields::install` (as `create_step2_glance_on_screen` does,
  its recorder noting which method ran), pressing each Copy button on the page (the version line's, each of every seed's four, and every seat's record) puts exactly the drawn line beside it on the clipboard by `set_text`, never
  `set_text_excluded`, and each button's accessible label is its S5-E9 spoken text. Mutant: Copy
  wired to `copy-excluded`, or the template copied with `<L>` unreplaced; the `cat >>` line's Copy copying `cat > seed-<L>.txt`; seat 2's Copy copying seat 1's record. Plan leg (S5-9, STOP-3): on a preset's step 4 none of those texts is drawn. Existing `s4p_seeds_on_screen` changes at G6 (the four parts, not today's two). The
  `seeds_drawn` helper asserts `count(app, m.seed_letter_help()) == seeds.len()` and keeps working
  because the help appears once per seed block. Mutant: the "Make each seed" part not drawn.
- `s5p_seed_block_on_screen`. A seed block draws the title, "Letter", the pills with the help, the
  disclosure "Show letter <L>'s 128 words", and, under the first block only, "Show the letter table".
  Mutant: the letter table under every block.
- The screenshot tests stay at 3 passed, and no golden changes (the Create round has no golden).

## Coverage map

`design/PLAN_w14s2_s5-coverage.tsv`: one line per spec unit of S5-1 to S5-9 (a bullet, numbered
item, table row or paragraph): start line, end line, a quote that occurs on the start line, the row.
The row is an index row, `existing:<name>` (a test of S5-12 or the two this plan adds), `GATE:<id>`
(an S5-10 mr-row or cmd-row the spec gate runs) or `NOT:<owner>`, several joined by commas. The gate
checks every unit has a line, every quote occurs, every row resolves, and every S5-12 test (new and
existing) is used by some line. Not this plan's: S5-1's "Step 4 has no gate of its own" (unchanged
from S4); S5-4's "A grown seed's letter" (the
grown-seed stage).

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| Follow-up | Closed by |
|---|---|
| `s5-spec-ui-pointer` | GREEN G7 (the §8.3 pointer line and the cite re-points) |
| `s5-spec-manual-pages` | step M (the toolkit PR merged); the FOLLOWUPS line is closed in the GREEN G7 commit as "Status: closed (toolkit PR <n>)" only when step M has merged, else it stays owed-to-build |
| `s5-spec-r3-i1-owed-to-build` | GREEN G5 (`s5_record_command`, rows S5-C07 and S5-C10 in the gate) |
| `s5-spec-r3-i2-owed-to-build` | GREEN G5 (`s5_make_commands`, the program text and the "not found" text; row S5-C00 in the gate) |
| `s5-spec-r3-i3-owed-to-build` | GREEN G1 (`s5_role_seeds`, the Identity cases) |
| `s5-plan-r3-i1-owed-to-build` | GREEN G5 (`SeatBlock.record` filled; `s5p_no_bitbox_line` and `s5_record_command` pass) |

Each closing GREEN sets `Status: closed (GREEN <id>)` on its lines. No new `s5-build-*` entries are
planned: S5-13 items 3 to 5 are already `deferred-minor` and stay parked.

## Gates

`scripts/plan-w14s2-s5-gate.sh` (header lists its environment). Run it from the worktree root inside
the devShell (cargo-deny and MinGW-w64 come only from it):
`nix develop .# -c env PLAN=design/PLAN_w14s2_s5.md SPEC=design/SPEC_w14s2_s5_seeds.md COV=design/PLAN_w14s2_s5-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md CARGO_TARGET_DIR=/scratch/cache/w14s2-s5-build-out/target scripts/plan-w14s2-s5-gate.sh <mode>`
(the script names no docs file itself, so `ci/code-docs-check.sh` is not tripped by it). Modes:
`static` (parts 1 to 3), `build` (part 4), `red <group>` (the group's rows exist and ALL fail),
`manual` (step M's greps), `green` (everything except `manual`, which waits on step M). Parts:

1. Plan checks (`scripts/plan-w14s2-s5-check.py`): the row index equals S5-12's new tests plus the
   `s5p_` rows, none twice; the CHANGE lines equal S5-12's existing tests plus the two the plan adds;
   FILTER counts; the coverage map is complete and every row resolves; every `s5-spec-*` follow-up
   has a disposition or closing line here; E1 to E6 (before S0 the old text, after it the new);
   the sorted-shape CASE lines against the model and every mutant.
2. The spec gate: `scripts/s5-spec-gate.sh` and its `--self-test`, against the installed `mr` and
   `mnemonic` (0.106.0 or later).
3. Red proofs: the checker on broken copies (a deleted coverage line, a bad quote, a bad row, a wrong
   row name, a removed disposition, a removed CHANGE line, a removed CASE line) each exits 1 with its
   failure line.
4. Build state: the mr-codec pin is 93643997 or a descendant; `cargo nextest list -T human` for each
   FILTER gives its count (and the count is shown to see 2 of 2 built names and 1 with a name
   missing); every CHANGE test exists.
5. Run (green mode): each group's filter passes (3, 2, 2, 2, 4 and 2 tests); the eight CHANGE tests
   pass; full CI as RULES "Builds and tests" says: `cargo fmt --all --check`; `cargo nextest run
   --locked --workspace --all-targets --no-fail-fast -j 8`; `cargo test --locked --workspace
   --doc`; `cargo clippy --locked --workspace --all-targets -- -D warnings` and with `--target
   x86_64-pc-windows-gnu`; the policy job's `scripts/deny.sh --self-test`, `scripts/codec-check.sh`
   and `--self-test`, `scripts/check-unwrap-deny.sh`, `ci/run-decision-test.sh`,
   `ci/code-docs-check.sh`; the mutation self-tests are those `--self-test` runs plus the spec
   gate's `--self-test`.
6. `manual` mode (step M): the toolkit manual holds the signer line (exact) and a heading "Making a
   lettered seed"; the toolkit's own CI (workflow
   `manual.yml`) is run locally or is green on the PR head (RULES "Builds and tests").

**Step M (toolkit manual PR, S5-13 item 2).** In mnemonic-toolkit, read its `CLAUDE.md` and
`AGENTS.md` and `docs/manual/AUTHORING.md` first. Add: the signer line with its Coldcard EDGE text
(exactly the S5-7 text) and a page "Making a lettered seed" (word 1 by 7 flips from the letter's
block; words 2 to 23 by 22 pill draws, or dice by W60's rule (1 to 4 = 2 bits 00 to 11, 5 = 0,
6 = 1) or coins, 11 bits per word; word 24 by 3 flips among `mnemonic final-word`'s 8). No `mr` or
`md-cli` flag or printed text changes. Where: a new chapter
`docs/manual/src/30-workflows/3C-making-a-lettered-seed.md`, first line `# Making a lettered seed`; its
last section `## The signer` holds the signer line verbatim as one paragraph on one source line (the
gate greps it with `grep -F`). No other manual file changes (not 37's Coldcard section: that format
needs no EDGE; not 45-mr.md: lint step 7, root-shaped). If the chapter shows a 23-word example from
a test seed, it opens with AUTHORING.md's worked-example-seed admonition. The manual CI jobs (guard, markdownlint, cspell,
lychee, flag-coverage, glossary-coverage, index, doc-flag-lint) must pass.

**Does not cover:** whether a row's expected text is what the spec means beyond the quoted texts;
screen layout, wording as drawn, spoken text and styling (only the build's reviewer; no golden draws
the Create round); the xvfb job and the real-window tests (`scripts/xvfb-tests.sh` needs Xvfb; run on
CI), the regtest job and the Windows job (CI on the head); the planted-mutant runs at each GREEN (the
report lists them; the gate shows only the sorted-shape models); the parked follow-ups; the Preset
flow beyond the existing tests; the Copy button's look and position (S5-E9; the reviewer); the toolkit's
CI jobs themselves (they run on the toolkit PR).
