# Walk-2 PR 2 spec, r2 fold

- Input: `design/agent-reports/walk2-pr2-spec-r2.md` (0 C / 2 I / 3 M / 0 N, persisted at a0d8958).
- Fold commit: 8e87c6c (`spec: walk-2 PR 2 r2 fold (0 C / 2 I)`). Author: Opus, high effort.
- Artifact: `design/SPEC_ui_refugium_wallet.md` §8.3 ("Step 2's page" item 3, "Step 2's gate", the new
  "An heir's seeds", three journey rows) and D24-E23's summary; `design/FOLLOWUPS.md`.
  `SPEC_framework_slint.md` unchanged (no finding touches it).

## Findings

- I-1 folded, fact re-verified. Code at 2986433: `CreateModel::token` gives every Creator row the token
  `creator`; `inputs` sends one `--role` per row with a role. mr 922027fe (signet, owner-heir, the
  example's records, tip 324700 / 1790985704, attested): `heir1=heir:P`, `cosigner1=cosigner:B`, no keys:
  exit 1, the path line; with both keys: exit 1, "mr: no role is the creator: add `--role
  NAME=creator:LETTERS`"; `heir1=heir:B,P` alone with keys: the same; `creator=creator:B`,
  `creator=creator:P` with keys: exit 1, "mr: two `--role` values for creator: one per participant"
  (no keys: the path line). Source: `kits.rs` `check_roles` (L2277; the duplicate at L2290, no creator at L2297), run from `build_kits` after the
  card is built. Fix text items 1 to 4 adopted as written (gate condition, the two texts in the order
  no row / role / no Creator / second Creator / seeds / seat / letter, the notice places, the journey
  row, D24-E23's summary, P-8, build-impact item 5). Item 5: the r1 fold record's sentence "removing a
  Creator row is safe, since mr needs no creator role" was wrong; its probe stopped at the path line,
  which hides `check_roles`. The record is left as written; this line is the correction.
- I-2 folded, fact re-verified. mr 922027fe, `creator=creator:B` only, seat map `B,P`, both keys: exit 1,
  "mr: no kit holds seed P: add it to the role that keeps it, as `--role NAME=heir:P` …" (no keys: the
  path line). Code at 2986433: `remove_participant` clears every key and no seat letter. Fix text
  adopted as written: item 3's sentence now names the row's removal and the Executor role; journey
  row added.
- M-1 to M-3: not folded; filed as `walk2-pr2-spec-r2-deferred-minors` (`deferred-minor`, ownerless).
- Design concern (heir rules at Mint only): folded by the class sweep below as a step 2 gate rule
  (P-8c), not left to PR 3: the brief's sweep rule requires a gate for every refusal no gate stops
  before key records are collected, and for this round's presets the rule is exact (580 runs). W-25's
  Mint-refusal texts stay PR 3's.

## New PROVISIONAL items (1)

- P-8c (owed-to-brian, `walk2-fix-provisional`): §8.3 "An heir's seeds", a step 2 gate rule and its
  text "An heir cannot keep seeds that spend at any time: <row title> keeps the seeds of <seat names>.
  Untick some of them, or pick another role for <row title>.", last in the first-of order. Advice
  lens: unticking a letter another kit holds keeps the seat's seed; unticking the only holder's letter
  clears that seat's seed (I-2's rule) and the gate then asks "Choose the seed for <seat name>."; "pick
  another role" gives Co-signer (mr accepts a co-signer holding any seat, run: `cosigner1=cosigner:P`
  on owner-heir and `cosigner1=cosigner:G,P` on 2of3-heir mint), Creator (then "Only one person can be
  the Creator …") or Executor (unticks every letter). No path gives a wrong card or seat binding.

## Class sweep: every refusal `mr create` can give, and what stops it first

mr at 922027fe (`~/.cargo/bin/mr`, `mr 0.1.0-dev (922027fe)`; source `crates/mr-codec/src/app/create.rs`
`run_numbered` L1599-4678 and its callees). Order in mr: everything before `seat_keys` (create.rs
L2018) is refused also with keys empty, so step 3's path call shows it before any key record is
collected ("Any other result is shown as step 4 shows code 1 or 2 …, and step 3's heading then reads
'Correct what mr names before the paths can be shown.'"); everything after it is refused only at Mint.
Keys for probes: each signet test wallet's record at every seat path, derived in Python (BIP-39/32)
and checked equal to `REC0`/`REC1`.

### A. Reachable with the inputs this round sends (§8.3 step table rows 1 to 4)

| # | mr refusal (922027fe) | When mr says it | First stop in Create (spec text) |
|---|---|---|---|
| 1 | "create needs a --role per participant: …" | pre-key | step 2's gate: "Add a participant first." (step 3 does not open) |
| 2 | `--role` grammar ("`--role` value N: …; write `--role NAME=ROLE[:LETTERS]`"), `HelperLetters`, label refusals ("the name …; a name is a free label") | pre-key | unreachable: the GUI writes `<token>=<role>:<L,…>` from ticks A to P, `<token>=helper`, tokens only ("Tokens, not names") |
| 3 | "mr: role heir1=heir lists no seed: its letters are mandatory (`heir1=heir:LETTERS`)" | pre-key | step 2's gate: "Tick the seeds <row title> keeps, or remove them." (r1 I-2) |
| 4 | "mr: `--heir-card` value 1: the executor names no helper role (the run declares no helper role)" (run, keys empty and given) | pre-key | step 3's path call, before any record ("Correct what mr names …"); an Executor row removed clears every key anyway, a role change keeps them and so does choosing a mode. Not gated: r1 M-4, deferred (fails closed before records) |
| 5 | "the sibling question is mandatory: …" | pre-key | unreachable: every call sends `no_other_cards_on_these_paths` = true; Mint waits for the tick ("Mint waits for your answer about other cards (step 3).") |
| 6 | "create needs the tip: --height H --time T …"; `check_tip` refusals | pre-key | Node not Synced: step 3 "The path for each seat's key shows once your node is synced …", Mint's gate; a session tip mr refuses shows at step 3's path call |
| 7 | "create needs a key for every seat: …" | the no-key check | step 3's expected path line ("The path for each seat") |
| 8 | Key-record refusals: parse/checksum ("the xpub does not read as an xpub …"), "seat @<i>: <record> is at <its path>, not at this seat's path …", network, a seed in a key field | post-key (Mint) | caused by the record itself: step 3's field checks (§4.6.1, "A key in another wallet's form") where online-checkable, else Mint's refusal (journey rows "gives a record exported at another seat's path or network") |
| 9 | "mr: seats @0 and @1: equal master fingerprints need one letter, not B and P" (run: bacon's records on both owner-heir seats) | post-key | needs the records' fingerprints: Mint's refusal; nothing at steps 1 and 2 can know it |
| 10 | "mr: seat @0 and seat @1 are two different seeds with letter B: make a new seed for one of them with a free letter; …" (run: seat map `B,B`, bacon and zebra) | post-key | Guided: step 2 (B is disabled for the second seat, "In Guided each seat has its own seed."); Advanced: Mint's refusal, which needs the fingerprints. `RoleSharedLetterBare` (check_roles) is the same case, said later; #10 fires first |
| 11 | "mr: seats @0 and @1 hold one seed (…) inside one `thresh`: …; pass `--same-seed` to accept" (run: 2of3-heir `B,B,G,P`) | post-key | step 4's consent ("Consents at step 4", `same_seed`); ticking it clears no key |
| 12 | Template guardrails asking a consent: "mr: slot 1: the order of paths changes" (run: 3of5-2heirs and its `-tr` form with `classic`) | post-key | step 4's consents (`reorder_slot`, `lockup_slot`, `lockup_no_window`; all three ticked: mints); ticking clears no key |
| 13 | Template guardrails with no consent (`NoReceivableEpoch`, deadline, horizon, delta, capacity, `mint_check`) | post-key | none fires: all 12 preset × slot-table pairs mint at tip 324,700 / 1,790,985,704 and 327,424 / 1,792,634,352 (run); they depend on step 1 and the tip only |
| 14 | `--seat-map` refusals (count, letter) | post-key | step 2's gate: "Choose the seed for <seat name>." (each seat a picked letter A to P; the count is the preset's) |
| 15 | "mr: no role is the creator: add `--role NAME=creator:LETTERS`" | post-key | step 2's gate: "Make one person the Creator: …" (this fold, I-1) |
| 16 | "mr: two `--role` values for creator: one per participant" ("two creators, X and Y" is unreachable: every Creator row's token is `creator`) | post-key | step 2's gate: "Only one person can be the Creator: …" (this fold, I-1) |
| 17 | "role heir1 lists seed P, which no seat of this card uses …" (`ListedLetterUnused`) | post-key | step 2's gate: "Seed <L> in <row title>'s kit fills no seat: …" |
| 18 | "mr: no kit holds seed P: add it to the role that keeps it, …" (`SeatUnlisted`) | post-key | step 2: the seat has no seed again, then "Choose the seed for <seat name>." (this fold, I-2) |
| 19 | "mr: heir heir1's kit would hold every seat: the heir never holds every seed"; "mr: heir heir1's kit spends today: …" | post-key | step 2's gate: "An heir cannot keep seeds that spend at any time: …" (this fold, sweep, P-8c) |
| 20 | `HeirHotPath`, `HotParentHeir`, `HotParentUnlisted`, `RoleChildLetter(Addendum)`, a role listing `hot` | post-key | unreachable: no hot child, no addendum (fields left at default) |

Gate added by the sweep: #19 only. #9 and #10 cannot be stopped before key records are collected (they
need the records' fingerprints); #11 and #12 are mr's consents, routed to step 4 by design and fixed
without clearing a key; #4 fails closed before any record (r1 M-4, kept deferred).

### B. Unreachable: refusals behind fields this round leaves at their default

§8.3 "Fields left at their default this round" keeps each of these unset, so none of their refusals
can fire (read from `run_numbered`'s refusal sites and their callees; not run one by one):
`--root` and `root_*` (root mode: T5, T10, the mask checks, the deferred "has no key", signer check);
`--seeds`, `passphrase`, `word1`, `accept_12_word` (seed reading, plate language, `unnamed_seeds`,
`SeedKeyOtherPath`, `Word1Disagrees`, `SeatMapDisagreesSeed`, `HotRecord`); `hot_child`, `hot`,
`hot_on`, `hot_*`, `compromised`, `first_hot_child`, `retire_child`, `heir_holds_hot_path` (the hot
run, `HotSeatTwoShapes`, history and cross-card guards); `sibling`, `sibling_keys`, `bundle_card`,
`bundle_account`, `card_order`, `key_owner` (collision check, set-id check, kit merge and count);
`supersedes`, `addendum_to`, `replace`, `card`, `no_other_addenda`, `no_other_retired_cards` (chain
runs); `shapes`, `room`, `shape_flag_order`; `slots`, `template`, `epochs`, `delta_*`, `anchor_*`,
`horizon`, `min_deposit`, `min_lead`, `own_wallet` (custom tables and axes: `slots_of`, bare `sh()`,
`--horizon`, the delta refusals); `no_fingerprints` ("a seat has no fingerprint"); `accept_typed_letter`,
`accept_*`, `small_delta`, `far_slot`, `open_slot`, `check_all_epochs`; and `upgrade`'s md1 refusals
(another verb).

## Machine checks (run once on 8e87c6c's tree)

- `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0, `mr citations: 53,
  misses: 0`, `rpc misses: 0`.
- `bash ci/code-docs-check.sh`: `code-docs check: ok (201 code files, 323 docs files, 15 listed as code)`.
- `bash ci/run-decision-test.sh`: `run-decision tests: 69 passed, 0 failed`.
- `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast`: exit 0, `597
  tests run: 597 passed (1 slow), 9 skipped`; `wizard_texts` (`spec_texts_are_verbatim` among them)
  pass. Log: `/scratch/code/shibboleth/rw-spec-walk2-pr2-r2fold-logs/nextest.log`.
- mr probes (922027fe, signet, attested): those quoted above; the heir sweep: 580 runs (every
  non-empty set of seats an Heir row's letters can fill, 6 presets × 2 slot tables, the other seats'
  letters on the Creator row, `3of5-2heirs` classic with its three consents): 284 mint, 284 "spends
  today", 12 "every seat", 0 mismatches against "An heir's seeds". Spot runs: 2of3-heir `B,B,G,P`
  (one seed on two Key seats, `--same-seed`), heir ticking B: "spends today (@0 + @1)" (the rule counts
  seats, not letters); two heirs naming one executor, an unused Executor, an open heir, a co-signer
  holding an heir seat: mint.
- Not run (as the brief says): the frozen D23 and PR 1 plan gates. No Slint probe was needed (the fold
  adds no Slint property).

## Not covered

No gate script: the fold prints no command or code block. Part B of the sweep is read from source,
not probed per refusal. The new texts are not in code yet; the build's RED rows will pin them
(`walk2-pr2-build-impact` item 5).
