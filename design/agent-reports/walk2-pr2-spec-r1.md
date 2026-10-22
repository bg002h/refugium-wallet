r1: 0C/4I/7M/2N

# Walk-2 PR 2 spec review r1 (refugium-wallet PR #51)

- Artifact: `design/SPEC_ui_refugium_wallet.md` and `design/FOLLOWUPS.md`, `git diff 2986433..f7af79e`
  (spec commit 6ccbfad, author report f7af79e). `SPEC_framework_slint.md` is unchanged and needs no
  row for PR 2: the Slint properties PR 2 uses (radio role and selection semantics, drop shadow,
  `line-height-factor`, `accessible-expandable`) are covered by its §5.5 row (L530) at 1.18.1.
- Reviewer: Opus, medium effort, independent; worktree `/scratch/code/shibboleth/rw-spec-walk2-pr2-r1`
  (detached at f7af79e).
- Fold tags: every finding is [fold 6ccbfad] unless marked; the author report does not name its model
  or effort.
- The one question: can W-4, W-5, W-7..W-11, W-13, W-15..W-20, W-22, W-23, W-27, W-28 and W-35..W-37 be built
  without a decision, and is every new rule right against the code at 2986433, mr1 and mr at 922027fe?
  **Answer: not yet.** Four Importants: one piece of advice is false in this version, one gate case is
  missing (mr refuses it at step 3, the class W-15/W-16 meant to fix), one journey row contradicts the
  rail rule, and one notice is undecided.

## Checked and right (not re-derived from the author's machine checks)

- The other-cards text and tick against mr1 §7 `create` at 922027fe (spec L27457-27462: "every existing
  `mr1` or md1 card of the owner's **on these origin paths, whatever its keys** (under the path
  convention, every card with a seat of the same number at the same round …)") and §4's harm (L13278-13281).
  `mr create --help`: `--no-other-cards-on-these-paths` "Attest that no other card of yours is on these
  origin paths". The label "No other mr1 or md1 card of mine is on these paths" is faithful. Run here:
  the owner-heir example with no attestation exits with "mr: the sibling question is mandatory: pass every
  existing mr1 or md1 card of yours on these origin paths with --sibling CARD, or attest there is none
  with --no-other-cards-on-these-paths", as the spec quotes.
- `TEMPLATE_PRESETS` at mr-codec 922027fe (`crates/mr-codec/src/app/create.rs` L82-113) matches the Seat
  names and Spends table: owner-heir `pk(@0)` or `pkh(@1)` after 1260000; 2of3 `thresh(2,@0..@2)` or @3
  after 1260000; 3of5 `thresh(3,@0..@4)`, @5 `older(65535)`, @6 after 1260000.
- Code at 2986433: `step_open` (`create/mod.rs` L897-905) opens 3 and 4 together, so step 3's bar needs
  no reason; `CreateModel::new` (L407) starts with `preset: None`, so step 1's reason can show; the model
  is made once in `create_round::install` (L77) and `AppView::back_to_start` (app.rs L112-115) only sets
  the route and closes the profile, so the rail note is true of this build; `inputs` (L833-875) drops a
  helper's letters; `Dating::{Live, Stored, Unknown}` and `format::when`/`wait_text` exist as cited, with
  `Tip` = `mr_codec::eval::Tip`; `Node::session_tip()` returns `refugium_node::node::Tip { blocks,
  mediantime }`; Restore's `STEP_TITLES` (restore/texts.rs L8-15) begin with "Node"; every theme token the
  text names (`panel-raised`, `line-soft`, `control-edge`, `caption`, `on-frost`, `ice-light`, `heir`,
  `button-hover`, `narrow-below`) is in `ui/theme.slint`.
- Consents: "Each consent tick takes Mint's gate" matches `begin_consent` (L1183-1195), which checks
  `mint_gate` first, the D24-E3 re-tick included; the new gate items therefore also hold back a re-tick,
  failing closed with Mint's texts.
- No stale reference left: "No other card of mine uses these keys", "The seed's letter" and "sibling
  answer" no longer occur in §8.3 (grep).

## Create-input table

The new text prints no command for the holder to run (step 3 still "names no `mr` command"; the letter
help and other-cards text name none). The `mr create` and `mr verify` runs the text cites are evidence;
the sibling refusal and the path line of every role case below were re-run here at `mr 0.1.0-dev
(922027fe)`. Nothing to tabulate.

## Case tables (condensed; undecided cells are findings)

Step 2's gate (L3921-3934):

| Input | Decided output |
|---|---|
| no row | "Add a participant first." |
| a row with no role | "Pick a role for <row title>." |
| a Creator, Co-signer or Heir row with no ticked letter, every seat filled | **gate passes; step 3 shows mr's refusal (I-2)** |
| a seat with no seed | "Choose the seed for <seat name>." |
| a ticked letter no seat uses | "Seed <L> in <row title>'s kit fills no seat: …" |
| Guided, two seats share a letter (from Advanced) | kept; Mint's refusal and Guided's consent text |
| all hold | Continue enabled |

Rail status (L3741-3751):

| Step | done | needs attention | not reached (cannot be opened) |
|---|---|---|---|
| 1 | preset chosen | – | – |
| 2 | gate passes | – | while step 1 has no preset |
| 3 | every record + other-cards tick | a Cleared field | **while step 2's gate fails: no status, against journey row L4167 (I-3)** |
| 4 | Minted | from a card-clearing change to the next Minted | as step 3 |
| 5 | none | none | until Minted |

Cleared-keys notice (L3936-3941):

| Input | Decided |
|---|---|
| a step 2 change clears seats @i | step 2 shows the notice naming them |
| a step 1 preset change clears every seat | **names under which preset (old seats may not exist) undecided (I-4)** |
| a step 1 change, then a step 2 change, before step 3 | **one notice or one per step, and where it shows, undecided (I-4)** |

First-word ticks (L4013-4027): a letter starts filling a seat → unticked; stops filling any seat → gone;
other change → kept; Minted card, step 5, keys and Save unaffected. All decided (N-2 for one edge).

Mint's gate (L4113-4119): job line, other cards, first-word, records and Synced, in that order; all decided.

## Important

### I-1 [fold 6ccbfad] Step 1's intro tells the holder to make a second setup that this version cannot mint

- Location: §8.3 "Each step's page", row 1, L3707: "In this version a setup has one shape: to use another
  shape as well, make another setup after this one."
- Failure: "Other Refugium cards" (L3987-3995) says, correctly against mr1 §7 `create`, that every
  Refugium card of this version puts each seat's key at the same paths, and that this version "can mint
  this card only when you have none". After the first setup is minted, a second setup is on the same
  paths whatever its seeds, so the advice cannot be followed truthfully: the holder either gives up at
  step 3, or ticks "No other mr1 or md1 card of mine is on these paths" falsely to follow step 1's advice.
  That false tick is the harm mr1 §4 names (a second set an heir never learns of). The author's own note
  19 records the limit; the intro contradicts it. P-6 is Brian's taste, but this wording is wrong, so it
  is graded.
- Fix text (row 1's intro): "Pick one shape for this setup. In this version a setup has one shape, and
  Refugium can make one setup for you: a second card would put its keys on the same paths as the first
  (step 3, "Other Refugium cards")." Update FOLLOWUPS P-6's summary to match ("step 1's intro says a
  setup has one shape and this version makes one setup").

### I-2 [fold 6ccbfad] Step 2's gate passes a Creator, Co-signer or Heir row with no ticked letter, which mr refuses at step 3

- Location: §8.3 "Step 2's gate", L3921-3934; rail rule "Step 2 is done while step 2's gate passes"
  (L3747).
- Failure: mr requires letters for every role except helper (`mr_codec::kits::parse_role`, 922027fe:
  `RoleLettersMandatory`). `inputs` sends such a row as `heir1=heir:` (empty join). Run here: owner-heir,
  `--role creator=creator:B,P --role heir1=heir --seat-map B,P --no-other-cards-on-these-paths` gives "mr:
  role heir1=heir lists no seed: its letters are mandatory (`heir1=heir:LETTERS`)"; the same for
  `cosigner1=cosigner`. The gate passes (every row has a role, every seat a seed held by another kit,
  every ticked letter fills a seat), the rail ticks step 2 done, and step 3 shows "Correct what mr names
  before the paths can be shown." with mr's token `heir1`, the raw, late refusal W-15, W-16 and W-25 were
  about. One condition only (a person added who keeps no seed yet, or a stray extra row), so the
  likelihood test does not make it Minor.
- Fix text: in "Step 2's gate", after "every row has a role," insert "every row but an Executor's has at
  least one ticked letter,"; after the "Pick a role for <row title>." clause insert ""Tick the seeds
  <row title> keeps, or remove them." (the first row in order, other than an Executor's, with no ticked
  letter);"; change "Each of the last three texts" to "Each of the last four texts" and the notice
  places to "(the row's card, the row's ticks, the seat's block, the row's ticks)". The order of the
  first-of list is then: no row, role, seeds, seat, letter. Add a journey
  row: "| 2 | adds a person and ticks no seed for them | refusal | step 2's gate: "Tick the seeds <row
  title> keeps, or remove them." (mr would refuse the role at step 3) [D24-E23] |". FOLLOWUPS P-8 and
  `walk2-pr2-build-impact` item 5 ("its four texts" → "its five texts").

### I-3 [fold 6ccbfad] Journey row says the rail flags step 3 after an untick, but the rail rule gives step 3 no status then

- Location: §8.3 journey row L4167 ("unticks a letter that seats use, after pasting their records … the
  rail shows step 3 as needing attention") against "The rail", L3741-3751 ("Each reached step's row
  (steps 1 to 5 that can be opened) shows its status").
- Failure: unticking the last kit's copy of a letter leaves its seats with no seed ("Step 2's page" item
  3), so step 2's gate fails, `step_open(3)` is false, and step 3 has no status. The journey row
  promises a status the rule forbids; an implementer must pick one, and a test written from the row
  fails against a build of the rule.
- Fix text (journey row, last cell): "those seats have no seed, their key fields clear, and step 2 shows
  the cleared-keys notice; step 3 cannot be opened until step 2's gate passes again, and then the rail
  shows it as needing attention while those fields show the Cleared text [D24-E23, D24-E21]".

### I-4 [fold 6ccbfad] The cleared-keys notice is undecided after a step 1 change and across steps 1 and 2

- Location: §8.3 "Cleared keys notice", L3936-3941.
- Failure: (a) a step 1 preset change clears every key field and resizes the seats (`step1_changed`,
  `resize_seats`): from `2of3-heir` with four records to `owner-heir`, the notice must name either the
  old seats ("Key 1 of 3, Key 2 of 3, Key 3 of 3, Heir", two of which no longer exist) or the new ones
  ("Owner, Heir", which never held those records by those names); the text says neither. (b) "that step
  shows at its top … Each later such change adds its seats": after a step 1 change and then a step 2
  change, it is undecided whether one notice shows on both steps or each step shows its own, and "A
  change here" is false on the step where the change was not made.
- Fix text (replace the paragraph's second and third sentences): "From that change until step 3 is next
  opened, steps 1 and 2 both show one notice at their top, under the intro. After a step 1 change it
  reads "A change to the shape cleared every key record at step 3: paste each again there.", and a later
  step 2 change leaves that text. Otherwise it reads "A change cleared the key record of <the seat
  names, by the current preset's names, in seat order, joined by ', '> at step 3: paste each again
  there.", and each later step 2 change adds its seats." Update FOLLOWUPS P-8's quoted text to match.

## Minor (one line each)

- M-1: Executor mode line (L3877-3880) says the heir's kit holds "a note naming <that row's title>", but names never reach mr (§8.3 "Tokens, not names"), so mr's note names the token (`helper1`); say "a note naming the executor by their role in the kit notes (<token>)". Fails closed; text only.
- M-2: the `3of5-2heirs` card shows `wait_text` "409 days" in its lines and heir-1 line and mr's verbatim description "about 410 days" on the same card (create.rs L106); one sentence noting both are the same wait, or W-6's PR, settles it.
- M-3: "Other Refugium cards" stands "Below mr's line" (L3987); whether the title, text and tick show while step 3 waits for the node or shows another result is unsaid; say "Last on step 3, whatever the path line shows".
- M-4: an heir whose card mode is "Executor: X" when X leaves the Executor role or is removed: no pill is then chosen and no mode line is decided (pre-existing in the model; mr refuses `executor:` with no helper at step 3; fails closed; author flagged).
- M-5: Guided's disabled-letter reason shows "under the block": with several disabled letters, one line per letter or one only, and for a letter filling two seats (kept from Advanced) which seat's name, are unsaid.
- M-6: the glance "Copy" puts row titles (names) on the clipboard without saying whether it uses §8 step 9's rule (excluded from history); privacy class, never gating.
- M-7 (re-grade, `ui-spec-d24-r2-node-restore-deferred-minors` M-4): its premise "Only Create step 3's path line uses the session tip" is now false, since step 1's `<D>` reads it; still Minor (the date is a month estimate and any candidate tip gives the same month). `ui-spec-d24-r1-create-balance-send-deferred-minors` M-3 (the path paragraph, touched): still Minor (built). No other open deferred-minor's text was touched.

## Nit (one line each)

- N-1: cards per row use "the width they are given" (L3772); name it as the page's content column inside its padding.
- N-2: a first-word tick is kept when its letter's holders change (B moved from one kit to another), so the tick's text names a holder who did not check; "any other change keeps the ticks" decides it, by choice.

## Design concern (ungraded)

- The other-cards tick, once unticked on a Minted card, leaves Save enabled (P-11, Brian's taste), while an unticked consent holds Save (D24-E3); the holder then saves a card whose attestation they have just withdrawn, which is the mr1 §4 harm case. Brian may want D24-E3's rule for it too.
