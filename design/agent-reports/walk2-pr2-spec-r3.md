r3: 0C/0I/2M/1N

# Walk-2 PR 2 spec review r3, fold-scoped (refugium-wallet PR #51, head 51d693b)

- Artifact: fold 8e87c6c (`git diff a0d8958..8e87c6c`): `design/SPEC_ui_refugium_wallet.md` §8.3
  ("Step 2's page" item 3, "Step 2's gate", "An heir's seeds", three journey rows), D24-E23's summary;
  `design/FOLLOWUPS.md` (P-8, P-8c, build-impact item 5, `walk2-pr2-spec-r2-deferred-minors`). Fold record
  `walk2-pr2-spec-r2-fold.md` (its class-sweep table).
- Reviewer: Opus, medium effort, independent; worktree `/scratch/code/shibboleth/rw-spec-walk2-pr2-r3`
  (detached at 51d693b). mr source read at mnemonic-refugium 922027fe (`git show`); probes with
  `mr 0.1.0-dev (922027fe)`, signet, owner-heir, preset `none`, the example's `REC0`/`REC1`, tip 324700 /
  1790985704, `--no-other-cards-on-these-paths`, seat map `B,P`.
- Fold accounting: fold 8e87c6c (Opus, high). All three findings are [fold 8e87c6c]; none pre-existing.
- **Answer: yes.** r2 I-1 and I-2 are closed exactly; the sweep table has no miss I could find; P-8c is
  right against mr and buildable. No new Critical or Important.

## r2 Importants

- I-1 closed. The gate condition "exactly one row is the Creator", both texts, the first-of order (no row,
  role, no Creator, second Creator, seeds, seat, letter, heir), the notice places, the journey row, D24-E23's
  summary, P-8 and build-impact item 5 ("eight texts": counted, eight) are in as r2's fix text, plus the heir
  rule. Quotes checked against mr-codec 922027fe `error.rs` ("no role is the creator: add `--role
  NAME=creator:LETTERS`") and `kits.rs` `check_roles` (L2287-2293 name duplicate, "two `--role` values for
  {}: one per participant", which is what two Creator rows sharing token `creator` reach; L2295-2304 the
  creator count). Advice lens: "Make one person the Creator" is reached only after every row has a role, so
  the holder changes a row to Creator (keys kept; an ex-Executor row then gets "Tick the seeds …") or adds a
  row ("Pick a role …"); "Only one person …: pick another role" leads to a role the gate accepts. No path
  gives a wrong card or binding.
- I-2 closed. Item 3's sentence names the three ways a letter stops being held (untick, row removed,
  Executor role); a role change between Creator, Co-signer and Heir keeps the ticks, so it rightly is not
  listed. The journey row (L4211) agrees with `remove_participant` clearing every key (r2 fold record).
  `SeatUnlisted` text checked in `error.rs`.

## Class sweep (fold record table)

Spot-checked against mr source, not re-derived: every `Error::` variant `kits.rs` raises at 922027fe maps to
a row (`RoleDuplicate` #16, `NoCreator` #15, `RoleLettersMandatory` #3, `HelperLetters`/`RoleGrammar` #2,
`HeirCard` #4 — `heir_card_modes` is checked with `--role`, pre-key, so #4's "before any record" holds;
`ListedLetterUnused` #17, `SeatUnlisted` #18, `HeirEverySeat`/`HeirSpendsToday` #19, the hot variants #20,
`RoleSharedLetterBare` behind #10 as stated — `shared_letters` needs two different fingerprints on one
letter; `NoReceivableEpoch` #13; `SeatLineMalformed` is internal to `sheet_records`, not a refusal a run's
inputs reach). The fallible calls after `seat_keys` in `create.rs` (L2018-3852: `collision_check`,
`letter_reuse`, `same_seed_guard`, `same_seed_quorum`, `child_on_cold_seat`, `hot_cold_guard*`,
`check_capacity_shapes`, `mint_check`, `set_id_check`, `build_kits`) are each in table A's rows or behind a
part-B default. No miss found.

## P-8c ("An heir's seeds")

Right against mr. `heir_tests` (kits.rs) runs, per heir, `holds_every_seat(covered(r))` then
`spends_today` at slot 0 of the first receivable epoch, per shape, with `Rate::Slow` at the tip;
`covered(r)` is the seats whose seed the role lists, so "the seats filled by the letters it ticks" and
"counts seats, not letters" are what mr does, and the every-seat case is inside the any-time rule on all
three presets. The 580 count checks: (3 + 15 + 127) seat sets × 2 forms × 2 slot tables = 580; refused
(2 + 8 + 64) × 4 = 296 = 284 + 12. Run here: `heir1=heir:B` (Owner) exit 1, "mr: heir heir1's kit spends
today: … (@0): …"; `heir1=heir:P` mints; `cosigner1=cosigner:B,P` mints; an Executor-mode heir on P with
`helper1` mints; two heirs both on P mint. The bound "tips below block 1,260,000": `heir1=heir:P` still
mints at 1,100,000, 1,259,000 and 1,259,999 (`--accept-tip --accept-deadline`). Advice lens: "Untick some
of them" either leaves the seat held by another kit or clears it into "Choose the seed for …"; "pick
another role" gives Co-signer (mints), Creator (the second-Creator text) or Executor (unticks); all fail
closed or mint a card the holder chose. Buildable: the Spends texts are a fixed table.

## Minor (one line each)

- M-1 [fold]: "<seat names> are those seats' names" can read as every seat the heir's letters fill (Owner, Heir) or only the any-time ones (Owner); say "the seats of that list it fills, in seat order".
- M-2 [fold]: with three or more Creator rows, "one notice per item that fails" leaves open whether every Creator row after the first shows the second-Creator notice or only the second row; say "under every Creator row after the first".

## Nit

- N-1 [fold]: two Creator rows with empty names are both titled "Creator", so "pick another role for Creator." names no row by itself; the notice under the second row locates it.

## Deferred minors re-graded

The fold rewrote the gate paragraph (keeping r2 M-2's "or remove them" text) and item 3's seat sentence.
r2 M-2: still Minor (removing a tickless Creator row is now gated by "Make one person the Creator").
r1 M-4 and M-5 sit beside the changed text but their text is unchanged; still Minor. No other open
deferred minor names fold text.

## Machine checks

- `python3 design/agent-reports/ui-spec-create-restore-cite-check.py` at 51d693b: `mr citations: 53,
  misses: 0`, `rpc misses: 0`. The rest of the gate is settled per the brief (code-docs ok, run-decision 69,
  nextest 597).
- Create-input table: the fold prints no command for the holder; nothing to tabulate.
