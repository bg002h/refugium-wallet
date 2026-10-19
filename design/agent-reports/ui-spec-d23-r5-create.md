r5-create: 0C/0I/1M/1N

# UI spec draft 23, review r5, slice create (§4.1.1, §8.3, §8.4, MD23-1..5, MD23-18)

Reviewer: Opus, medium per the brief (the session cannot read its own effort
label; Brian, please check it was not low). Branch `spec/ui-create-restore` at
d374f64 (fold 992f728). mr at 94757414 (`origin/master` is 030b2747; r4 found
`git diff 94757414 030b2747 -- crates design/SPEC_mr_codec_api.md` empty).
`mr` built from `git archive 94757414` with
`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-ui23-r5-create-target`;
source copy, target and outputs removed afterwards. Signet test-wallet records
only (the API spec's REC0/REC1); no seed on any command line.

## Machine checks run

- Cite check at d374f64: `mr citations: 53, misses: 0`, `rpc misses: 0`.
  Spot re-reads at 94757414: `create.rs:458-489` (TEMPLATE_PRESETS), `:1663`,
  `:1669`, `:188-190`, `:1330`, `:1567`, `:5017`; `create/kitrun.rs:441`;
  `create/seedrun.rs:241-244`; `seating.rs:5909`; `common.rs:954`. Each holds
  the text §8.3/§8.4/§4.1.1 says.
- §8.3's example (owner-heir, `none`, B,P, REC0/REC1) mints set id
  `c28a084c0fcb06a1`, digest `7cd98b1f15bf0b1b`, the card string as printed.
- **"Mint twice gives the same card"** with the tip read per call (§4.2.1
  "read when the call starts"): minted at tips 324,700, 324,701, 330,000 and
  400,000, with `none` and with `classic`: set id, digest and card string are
  identical across tips for each slot table (only the kit notes' re-mint
  lines carry the tip). The journey row "presses Mint twice | the same card"
  holds.
- **Fold's path claim** ("every seat's path is `m/270028'/1'/<j>'` by seat
  index, whatever the preset or seat map"): the keys-empty call's line for
  `2of3-heir`/`none` (seats @0..@3 at `/0'`..`/3'`) and `3of5-2heirs`/`classic`
  with seat map `B,B,D,F,G,P,O` (@0..@6 at `/0'`..`/6'`, the same seed at two
  seats still by index). Holds.
- Step 3's keys-empty call with step 2 incomplete: no sibling answer gives
  "mr: the sibling question is mandatory: …" before the key check (step 3
  shows "Correct what mr names…", fails closed); a missing heir role or a
  short seat map still gives `create.rs:1330`'s path line first.
- Key pastes a holder may make: a record with `/<0;1>/*`, `/0/*` or `/0`
  appended is refused ("the xpub is followed by a derivation suffix …: give
  the account key alone"); `'` in place of `h` in the origin mints the same
  card. Two different seeds typed with one letter (seat map `B,B`, bacon @0,
  zebra @1) is refused ("two different seeds with letter B: make a new seed
  for one of them …"). All fail closed.
- Step 5's slice on the example's stdout: first `kit ` line (60) before
  `closing checklist:` (157); `kit mk1 plate for seat @j:` lines carry
  `mk encode`; both `seat N: letter X typed, not checked against a seed`
  lines are on stdout.
- No RNG, salt, nonce or generate control in the slice. No request field
  carries a seed.

## r4 C/I check

- r4 create I-1 (stale step 3 records after a step 1/2 change): fixed as the
  fold record says. §8.3 "Key fields after a change" is the reviewer's text
  verbatim plus a one-sentence reason; the journey row at 3 is present. Its
  cases: preset or slot table -> all clear; a seat's letter -> that seat;
  add/remove participant -> all; name, heir card mode, sibling answer -> kept.
  Each kept case leaves every seat's seed (its letter) unchanged, so a kept
  record is still that seed's record at that seat's path. No undecided cell.

## Re-grade of deferred minors whose text the fold changed

The fold touched §8.3 (new paragraph and journey row) and §4.2.1's
Reconnecting item 1 (create's "wait as for a node that is not Synced"
sentence kept). Re-graded:

- r1 M-4 (Mint waits for Synced incl. states 8 and 9): still M; it waits,
  fails closed.
- r3 M-2 and r4 M-3 (a leading `@<j>=` or surrounding whitespace in a key
  paste): the new paragraph does not change them; still M (mr refuses).
- r4 M-1 (`--keys` legend names a field create lacks): text untouched; still M.

None is now C or I.

Fold record's Not-covered items, from create's side only: the 10-minute
give-up during a long Core start-up only keeps Mint and the path line waiting
(then "Retry"); fails closed, not C/I for this slice. The step 6 input-change
item is restore's.

## Minor

- M-1 [pre-existing] Advanced -> Guided after choosing a `-tr` preset (or
  ticking a consent) is undecided: §8.3 step 1 fixes `preset` = `"none"` in
  Guided but not what Guided shows and sends as `template_preset` for a `-tr`
  choice it does not offer, nor whether kept consents are sent in Guided. The
  card minted is one the holder chose, and mr's panel prints its template;
  say "switching to Guided sets the preset to its `wsh` form and clears
  ticked consents" (or keeps them, stated).

## Nit

- N-1 [fold] "Cleared: the setup changed. …" does not say when it goes (on
  the next paste into that field).
