r2: 0C/1I/4M/1N

# Walk-2 PR 3 spec review r2 (refugium-wallet PR #54, head e890539)

- Reviewer: Opus, medium effort, independent of the author and of the r1 fold. Brief: coordinator
  `briefs/walk2-pr3-spec-r2.md` with `briefs/review-brief-template.md`.
- Artifact: `design/SPEC_ui_refugium_wallet.md` and `design/FOLLOWUPS.md`, whole PR text
  `af08994..e890539` (spec commit 23558f0, r1 fold 5a05525). `SPEC_framework_slint.md` is not touched.
- Fold accounting: fold 5a05525 (Opus, high). 0 of this round's findings come from it. I-1, M-2, M-4 and
  N-1 are [pre-existing] from 23558f0 (spec author, Opus); M-1 is [pre-existing] from draft 24 text
  that 23558f0 rewrote; M-3 is r1 deferred M-1 re-graded (unchanged grade).

## What I ran

- `python3 scripts/spec-walk2-pr3-check.py` once (mr `0.1.0-dev (922027fe)` on PATH, = the
  Cargo.lock pin): exit 0, 125 `ok`, 0 `FAIL`.
- Mints at 922027fe: `2of3-heir` (seat map `B,B,G,P`, `--same-seed`), `owner-heir` with
  `creator:B,P` (a letter held by two kits), and the refusals: one record on two seats (both
  directions), an unpathed `[FP]xpub`, an upper-case fingerprint (accepted, mints), a seat letter no
  kit holds (`mr: no kit holds seed P: …`, matches no row: generic reason, as written).
- Printed commands: the MR1_CARD legend's "several strings in one pair of quotes" run on a
  2-chunk card with `mr current … --lead 2y` and `mr verify … --digest a4d14aff5e302465`: both
  accept it (exit 0, set id and digest as minted).
- Read at af08994: `create/keys.rs` `normalise` (record() is always `@<seat>=<body>`, so "the
  text after its `@<j>=`" is well defined), `ui/round/create.slint` `Step4` (the node opener,
  `MrWorking`, job text, consents, Guided consent, then the result: the fold's order sentence
  maps one-to-one), consent label `--same-seed` (`create/mod.rs` L161).
- Read at mr 922027fe: `error.rs` L1808, L2479, L2775; `seating.rs` L5781, L5909; `app/create.rs`
  L1091, L1287-1299; `app/create/kitrun.rs` L273-308, L340, L354, L436-444; `kits.rs`
  L1601-1607, L1708-1714. Each matches the spec's quote.

## r1 Importants: closed?

- r1 I-1 (Key record column): closed. Case table: no record (empty or refused text) → "not yet";
  `[9a6a2580/…]`, `[9A6A2580/…]`, `[9a6a2580]tpub…` → `9a6a2580`; bare xpub or a non-hex origin →
  "entered (mr reads it at Mint)"; `mk1…`/`MK1…` → "mk1 plate". Every cell decided; mr refuses the
  unpathed form at Mint (run), as the column's last sentence says.
- r1 I-2 (which Mint's tip): closed. Set line and `<D>` come from the Mint that gave the shown card,
  kept with it; the re-Mint list now names the headline, "Who can spend", to-dos, "Keep a copy" and
  "Saved to".
- r1 I-3 (order before Minted; "below"): closed. Both orders put consents above a result; row 4
  says "above"; the order matches `Step4` at af08994. P-24 is buildable (not graded otherwise).
- r1 I-4 (reason line on a re-Mint): closed; agrees with build impact 5.

## Important

### I-1 [pre-existing, 23558f0] Step 5 kit card: "1 plates", and two of the card's texts have no block answer

Location: §8.3 "What step 5 shows", item 2, "A kit card" (spec L4616-4650).

The title's right-end count is "<n> plates" and the count line begins "<n> plates: ", with no
singular. An executor-mode heir's kit holds exactly one plate (mr 922027fe: `card: none (…)`,
`ms1 plates: seed P`, `mk1 plates: none`; the check script's executor run: "card 0, seeds 1, keys
0: 1 plates"), so the card as written reads "1 plates" and "1 plates: seed plate P". The rest of
PR 3 decides the singular every time ("1 kit", "each noun singular when its number is 1"), so an
implementer must choose. Also, the sentence that sets which texts are not selectable blocks lists
"its title, role line, tag, tiles and count line", leaving out the "<n> plates" beside the title
and the no-card line ("The card and this heir's key plates are in <…>'s kit."). Both hold this
setup's result, so §5.5's rule ("a text that is not plainly one of the kinds above is a stop to
Brian") stops the implementer on the executor path.

Fix text:
- Replace `and, at the right end of its line, "<n> plates" (hint role; <n> below);` with `and, at
  the right end of its line, "<n> plates", or "1 plate" when <n> is 1 (hint role; <n> below);`.
- In the count line, replace `"<n> plates: " and then` with `"<n> plates: " ("1 plate: " when <n>
  is 1) and then`, and add after the example: `; with an executor-mode heir, "1 plate: seed plate
  P" (that heir's kit)`.
- Replace `its title, role line, tag, tiles and count line are not selectable blocks` with `its
  title and the plate count beside it, role line, tag, no-card line, tiles and count line are not
  selectable blocks`.

## Minor

- M-1 [pre-existing, draft 24 cites carried into 23558f0's rewritten step 5 and code-1 text]
  `crates/mr-cli/src/create.rs:5017` (and `:1330`, `:1567`) and `crates/mr-cli/src/create/kitrun.rs:441`
  do not resolve at the pin 922027fe (`mr-cli/src/create.rs` has 560 lines; `kitrun.rs` is now
  `mr-codec/src/app/create/kitrun.rs`, L436-444); they are 94757414 cites (§8.4's baseline).
- M-2 [pre-existing, 23558f0] Minted legend line "`--set-id` (in the kit notes): …": at 922027fe
  `--set-id` occurs only in the closing checklist, not in any kit's notes (run: one occurrence, the
  checklist's first item); the value it names is right. Fix: "(in the closing checklist)".
- M-3 (re-grade, r1 M-1, item 3 text touched by the fold): `classic`'s "from block 1,260,000" is
  still right for slot 0, where this version receives; stays Minor.
- M-4 [pre-existing, 23558f0] the P-14 row-3 lead offers only "Choose another
  seed … at step 2", where mr's own remedy is "make a new seed for one of them with a free letter";
  the key field clears on the letter change, so the holder must paste again (fails closed via the
  holders' verify). Conditions: Advanced, two real seeds whose word 1 shares a block, on two seats.
- r1 M-2, M-4, M-5 and `walk2-pr2-spec-r1-deferred-minors` M-6: text not changed by the fold; left
  deferred.

## Nit

- N-1 [pre-existing, 23558f0] Step 1's details line nests double quotes (`"Heir 1's wait is …:
  "<W>" as Refugium writes it, … "about 410 days" as mr writes it; …"`): whether the inner quotes
  are shown is not said; either reading is harmless.

## Checked and clean (no finding)

- No plain summary can say other than what mr printed or minted, on every run: seat names via
  `@<i>`/`seat <j>` (stored = typed on every preset and `-tr` form); "Held by" and the to-do's
  holders from step 2's letters (a seat letter no kit holds is refused by mr at Mint); fingerprints
  only from the field text, lower-cased, mr checking at Mint; set id, digest, card from
  `MintedCard`; block and `<D>` from the request that gave the card; paths from mr's line or "see
  Show details".
- P-14 rows 1 to 5: each pattern matches only its own `mr:` line (warnings with "hold one seed"
  carry no `--same-seed` and are not failure lines); row 1's seat list names only the off-path
  seats in the two-seats-one-record runs.
- "Keep a copy": the file is the panel's lines; no request carries a seed; names never reach mr.
- Legend lines' flags exist in `mr verify --help` / `mr current --help` at 922027fe.
- The placeholder legend's MR1_CARD advice runs as printed on a chunked card (above).
