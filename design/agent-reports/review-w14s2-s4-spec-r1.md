**⚠ r1: 0C/6I/9M/7N**

# Review r1: W14S2 S4 spec (design/SPEC_w14s2_s4_create.md @ df80c10a)

Reviewer: independent adversarial, read-only. Findings appended as found.

## Findings

Spec at df80c10a. Gate re-run here: `bash scripts/s4-spec-gate.sh` -> "cites 14, W 16, U 12, mr rows 24,
failures 1" (S4-M16, RED by design). Probes ran through the same gate machinery on probe files
(installed `mr 0.1.0-alpha.1 (34e5a635)`), plus one direct `mr create` for a letter clash. Protocol facts were
checked against the raw BIP-68, BIP-65 and BIP-379 text: type flag `1 << 22`, 512-s units, mask 0xffff,
`1 ≤ n < 2^31` for `older`/`after`, and absolute/relative mixing legal. S4-5's encodings agree: 1/91/180/388 days
give 4194473/4209661/4224679/4259779, and 2038-01-19 gives `after(2147472000)`.

### I-1 [pre-existing efa43c92] Warning A misses a dominated path when the path that dominates it was added later (W75, W82)
- Where: S4-6 Warning A, L440-441: "The warning names the lowest such i < j. A path that only a later path
  dominates gets no warning."
- Failure: W75 (binding) says a path that another path of the same refuge dominates belongs in its own
  refuge. That rule does not depend on the order the paths were added. Two reachable cases get no warning:
  (a) the holder adds "Alice and Dave together" first and then "Alice alone, any time"; (b) the holder adds a
  Secondary heir for Bob first and then a Primary heir for Bob. In (b), S4-6's own example (W82) does not
  fire. U10's text stays true when i > j.
- Fix: replace L440-441 with: "The warning names the lowest i ≠ j such that path i dominates path j; when
  path j also dominates path i (the two are equal), only the later of the two gets the warning (i < j)."
  Add the case "Secondary heir added before Primary heir" to S4-12 `s4_dominated_path_warning`.

### I-2 [pre-existing efa43c92] The M2 and M3 offers are undecided: does the picker open or does the offer add the path, which pill is chosen, does M3's wait apply, and what does Cancel do
- Where: S4-4 L215-223 and S4-5 L278-281, L309-310.
- Failure: L215 says "An offer adds a refuge to its band and fills its first spending path". The table then
  says M2 and M3 are "Multisig, the Creator ticked, and the person picker opens on it", with M3 "wait 13,140
  blocks". The picker's "Add this path" is disabled "until a type pill is chosen", and it adds "the path with
  its type's defaults". Multisig's default wait is "off". So, followed literally, M3 makes the same path as
  M2: its 13,140-block wait (Q11, U12) is lost. Sonnet must also decide:
  - whether the Multisig pill is chosen beforehand;
  - whether the holder may switch to Decaying multisig;
  - whether Cancel leaves an empty refuge, which then trips gate item 3, or removes the refuge.
- Fix (product point, STOP for a ruling on Cancel): "M2 and M3 add the refuge and open the person picker in
  it with the Creator ticked and the Multisig pill chosen. "Add this path" adds a Multisig of the people
  ticked with the majority of them and, for M3, a wait of 13,140 blocks; any other pill adds its type's
  defaults. Cancel on this first picker removes the refuge the offer added."

### I-3 [fold df80c10a] Token numbers for a person with more than one role are undecided
- Where: S4-8 L627-629 ("today's token … of their first role in that order, with the number the row took
  with that role"). Today a row has one role and one `number` (create/mod.rs:458-460, 903-929: "the lowest
  number from 1 that no row but `except` holds for `role`").
- Failure: with several roles per row, the spec does not say whether a row holds one number per ticked role,
  when the number is taken, or whether "holds" counts a role that is not the row's first.
  - Sequence: Bob ticks Heir and gets heir1. Dave ticks Co-signer and gets cosigner1. Bob then ticks
    Co-signer.
  - With the natural "keep the row's one number" reading, Bob becomes `cosigner1`. Then
    `--role cosigner1=cosigner:G` and `--role cosigner1=cosigner:M` go out together.
  - Run (probe T01, the same clash for heir1): mr exits 1 with "mr: two `--role` values for heir1 as heir:
    list every letter in one value". If anyone acted on that advice, the two people would merge into one
    person holding two seeds, which is a wrong card.
  - The architect's P9 shows mr does not catch a split token either.
- Fix (add to S4-8 after L629): "A row holds one number for each role it has ticked: ticking a role gives the
  row that role's lowest number from 1 that no other row holds for that role, whether or not it is their first
  role, and unticking the role frees the number. The token and the title fallback use the first role's
  number." Add a test row to `s4_request_fields`: Bob Heir, then Dave Co-signer, then Bob Co-signer gives
  `cosigner2`.

### I-4 [pre-existing efa43c92] Today's Mint leads send a Build my own holder to the wrong step
- Where: S4-9 L658-659 ("Mint, its job, its gate and its consents are today's step 4 … with S4-8's request"),
  S4-0 L25-26, and S4-10 ("mr's refusals show verbatim as today").
- Failure: today's lead table (SPEC_ui L4960-4990) prints "Correct it at step <n>, then press Mint again."
  with n = 3 or 2, and leads such as "Export each again … at the path step 3 shows for its seat", "choose it
  for both at step 2 (Advanced)", "Choose another seed for one of them at step 2" and "Choose seed <L> for a
  seat at step 2, or untick it". In Build my own, step 3 is Refuges and step 2 is People and roles, and seeds
  and keys are at step 4. A key record exported at the wrong path, which is the most common Mint refusal,
  would send the holder to Refuges. Seats here are derived and have no seed pickers, so the "choose … at
  step 2" leads cannot be followed at all.
- Fix (wording is a product point): add to S4-9: "Today's Mint leads (SPEC_ui §8.3, the table under "The
  failure line, after `mr: `") apply, with every "step 2" and "step 3" in a lead and its <n> reading "step 4".
  The three leads that say to choose a seed at step 2 read instead: "Check that each of these seats' key
  record comes from its own seed, at step 4." Seat names are S4-7's." Add a test to S4-12:
  `s4_mint_leads_step_four`.

### I-5 [fold df80c10a] The heir pills' reason tells the holder to make the Creator an heir, which step 2 refuses
- Where: S4-5 L292 (Primary heir, and Secondary heir "as Primary heir"): one non-heir ticked gives "<row
  title> is not an heir: tick Heir for them at step 2."
- Failure: when the one person ticked is the Creator, following the reason produces step 2 gate item 5,
  "Alice is the Creator, who holds no other role: untick their other roles." (row S4-M14). Only one condition
  is needed: the holder ticks themself for an heir path. The same dead end appears at S4-6 gate item 5
  ("make them an heir again at step 2") when a former heir has become the Creator.
- Fix: L292 one non-heir: "<row title> is not an heir: tick Heir for them at step 2." when that person is not
  the Creator, and "<row title> is the Creator, who cannot also be an heir: tick an heir instead." when they
  are. Gate item 5: "… Remove this path." when the person is now the Creator.

### I-6 [pre-existing efa43c92] Seed letters: more than 16 seeds is undecided, and a seed whose real letter is taken gets no remedy
- Where: S4-7 L531-545 ("Each seed starts on the first letter, from A, that no earlier seed has … Two seeds
  never share a letter").
- Failure (a): there are 16 letters, A to P, and the spec puts no cap on people or emergency seeds. A 17th
  seed has no free letter, and nothing says what step 3, step 4 or Mint does then.
- Failure (b): two real seeds' first words share a letter often: 1/3 of four-seed setups and 1/2 of five-seed
  setups. The pill for the true letter is then disabled ("B is Alice's seed's letter."), and the help text only
  says a wrong letter mints a wrong card. Followed literally, the holder picks a free letter that is wrong,
  and a card naming the wrong seed is minted. mr's own remedy is new-seed (run: two seeds at letter B, with or
  without `--same-seed`, gives "mr: seat @0 and seat @1 are two different seeds with letter B: make a new seed
  for one of them with a free letter; an heir holding both could not tell them apart", exit 1).
- Fix (wording is a product point):
  - (a) Add a step 3 gate item: "This setup needs <n> seeds, and one card tells at most 16 apart by letter:
    remove a person or an emergency key."
  - (b) Append to the step 4 letter help: "Two seeds cannot share a letter: if this seed's letter is already
    another seed's, make a new seed whose first word falls in a free letter for one of them."

### Minor
- M-1 [pre-existing] L363 "457 days keeps the date 39,321,000 s … past any Mint on the next UTC day" is false
  for a Mint late on the next UTC day: today+457 at 00:00 minus (today+1, 23:59:59) is 455 d + 1 s =
  39,312,001 s, which is under 39,321,000. S4-9's Mint check refuses it (fails closed). The fix is to say "on
  the same UTC day". S4-9's text "at least 455 days" also understates 39,321,000 s (455.1 d); say "455 days and
  2 1/2 hours" or "39,321,000 seconds".
- M-2 [pre-existing] Advanced's Slot table "classic" on a refuge with no lock is refused by mr (probe S02, exit
  1): "mr: preset classic needs a lock: … use preset none". The spec offers the pill anyway, and mr's text
  says "preset", not "Slot table". Fails closed. Disable classic, with a reason, on a refuge with no lock.
- M-3 [pre-existing] S4-3 L185: the removal notice for a person on no path (n = 0, which makes the text
  "removed 0 spending paths, from .") is undecided. Say "shown only when n ≥ 1".
- M-4 [pre-existing] S4-5: what happens to a chosen type pill that a later tick disables (for example
  Primary heir chosen, then a second person ticked) is undecided. Also undecided: whether switching Not
  before between "Blocks after Mint" and "Date (UTC)" keeps or empties the field. Fails closed through the
  refusals.
- M-5 [pre-existing] Not before 1 to about 4,800 blocks after Mint: mr does not hand out epoch 0 (30-day lead).
  The path then opens at block o + 52,560 (probe P02: o = 1 gives "(block 377,261)"), while the summary says
  "from 1 blocks after Mint". mr's Minted line is true. The editor hint could say so.
- M-6 [pre-existing] Reachable editor values put the epoch move at the Mint tip with no step 3 warning: an
  Emergency key or Primary heir wait of 65,535 plus a Secondary heir Not before of 65,535 gives
  "epoch move: from block 324,700 (≈ 2026-10-03, reached by this run's tip)", exit 0 (probes Q01, Q03). W84's
  sentence then says "move … in time" when that time is now. Two unusual inputs are needed, and the order
  still holds through older(65535).
- M-7 [pre-existing] S4-13 item 1 does not update SPEC_ui §8.3's own lists. L4812-4817 list `shapes` and
  `hot_cold_seed` under "Fields left at their default", and L4833 says "This round offers exactly four"
  consents. Both are false for Build my own.
- M-8 [pre-existing] Warning B "has a wait" is unclear for a Decaying multisig with no path wait: the decay
  wait always gives phase 2 a wait. The sub-bullet implies the warning fires. Say so ("the decay wait counts").
- M-9 [fold df80c10a] Gate item 9's "or remove them at step 2", for the Creator, leads to step 2 item 3
  unless another row becomes Creator. The advice works only through a role swap. Drop "or remove them" when
  the row is the Creator.

### Nit
- N-1 "<d> days" and "<o> blocks after Mint" print "1 days" and "1 blocks" (S4-5 summary, Warning B days text).
- N-2 S4-8 L630: "in letter order" contradicts "main seed's letter followed by their emergency seed's" (probe
  T04: mr accepts F,B too). It also does not say that a Creator with only Emergency key paths lists only F.
- N-3 S4-9 item 1's example `refuge 1 "Vault" (shape 1, …)` differs from S4-8's one-refuge Vault, which is
  refuge 0.
- N-4 The "Who is who" join for two or more emergency seats is unstated.
- N-5 The Secondary heir Date range is empty once today + 457 days passes 2038-01-19 (from 2036-10-20).
- N-6 The step 2 intro "Add everyone who will hold a key" ignores executors, who hold none.
- N-7 The decaying summary's "<decay wait>" format is unstated (it presumably follows `<wait>`).

### The author's flagged gaps (author-w14s2-s4-spec.md)
- F1, F2: closed by Q1 and Q2 (one card, `create --shapes`; a one-person Multisig is "alone").
- F5: closed by Q12. The widened S4-8 wording also covers the same-refuge W75 layout: probe P03,
  `or_i(pk(@0),multi(2,@1,@2))` with seats B,B, gives the same hot-cold refusal and mints with
  `--hot-cold-seed` (Q02). A keyless call reaches "needs a key" before the hot-cold check (K01), so step 4's
  path call is not blocked.
- F6, F7, F9: closed (Warning C quotes both forms; "Who is who"; `delta-seconds`). F8: closed (fourth card).
  F3: informational. F4: S4-13 item 2.

### Checks with no finding
- Create input (S4-8): every field exists on `CreateRequest`@34e5a635 (`shapes` L23, `seat_map` L111, `role`
  L145, `heir_card` L149, `hot_cold_seed` L198), and every shapes key exists (`template`, `slots`
  none/classic, `delta-blocks`, `delta-seconds`, `name`; shapes.rs L184-208). The name rule matches
  `name_refusal` (Unicode scalar count, `is_control`, ASCII space, exact-equal duplicate). MAX_SHAPES is 8.
- Template order: the first-use seat numbering keeps each shape typed in order. A later refuge may name an
  earlier seat after a newer one, and mr accepts it (V03, V05). Two seats of one seed in one refuge mint
  (T07).
- Multi-role: Co-signer+Executor or Heir+Executor named by an heir card (`executor:cosigner1`,
  `executor:heir2`) mint, and the executor does not hold the heir's seed, so Warning C's "cannot reach" holds
  (E01-E03).
- The rows in S4-11 all run mr. None is a text pin.

Design concern (ungraded): W84's "can spend alone while you live" sentence goes only with Secondary heir paths.
A Primary heir or a k=1 Multisig with an heir and a Not before has the same property and gets no sentence.

Re-review attribution: not applicable (round r1). Fold-tagged: I-3, I-5, M-9 (df80c10a).

C / I / M / N: 0 / 6 / 9 / 7
