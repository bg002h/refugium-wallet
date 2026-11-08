**⚠ 1 Important (I-1): per-kit Save and the closing line drop the extra plates mr mints on a Creator-only set.**

# Whole-diff review rw#88 W14S2 S6 slice 1 (design/threat + executed advice)

Target /scratch/cache/build-w14s2-s6 head 470f5ab, diff a7fbb7ed..470f5ab. Reviewer: Opus, medium.

## Findings (appended as found)

### I-1 (Important) Per-kit Save and the closing line drop mr's extra plates on a set where mr mints them (Creator-only)

Where: crates/refugium-view/src/create/mod.rs:3716-3720 (`kit_save_text` writes `KitCard.notes` only),
kits.rs `read` (the `extra …` lines go to `other_lines`), menu/mod.rs:324 (`KITS_CLOSING_LINE`).

Concrete failure (real signet create run through the public API, Creator-only set: Alice Multisig alone +
Emergency key at 61,215 blocks, letters B and F; probe output /scratch/cache/whole-diff-s6/s1/probe-creator.txt,
whole file whole-creator.txt, kit file kit-creator-0.txt): mr prints `0 kit mk1 plates + 2 extra plates`,
"extra mk1 plate for seat @0 (seed B): store it with the creator's copy of seed F's ms1 plate, …", the two
`extra plate for seat @i: \`mk encode …\`` engrave commands and the two `for seed B|F: run \`mr verify … --keys
"EXTRA_PLATE_1" "EXTRA_PLATE_2"\` before storing them` checks. The page says "Plates to engrave: 5" while
Alice's only card says "3 plates". All six extra-plate lines sit only under "Show mr's other plate lines";
"Save this kit's notes" on Alice's card (the only card) writes none of them, though Alice's own kit notes say
"if an ms1 plate is lost, give the extra plate of every seat its seed fills to `--keys`" and "seed B: @0's
with F". The new closing line then says "engrave each plate, check each kit with `mr verify` … The kit notes
name the exact commands": a holder who follows it with the per-kit file (the offline-computer workflow the
line opens with) has no command to engrave two of the five plates and no check for them. Skipping the extra
plates leaves no way to find the funds if one ms1 plate is lost (mr's own line: "the other seeds find every
address only with this plate"). The whole-file Save still holds them and its to-do stays, so this does not
fail fully closed.

Fix (product point, so STOP to the architect, with this recommendation): spec §S6-6 add "A Creator's kit's
notes (shown and saved) also hold mr's extra-plate lines (`extra plate, set …`, `extra mk1 plate for seat
@<i> …`, `for seed <L>: run \`mr verify …\``, `extra plate for seat @<i>: \`mk encode …\``), which mr says
are stored with the creator's copy of a seed in that kit"; build: in `kits::read`, give each line that starts
with `extra plate`, `extra mk1 plate for seat ` or `for seed ` to the `(creator)` kit (they stay out of
`other_lines`). Alternative if the architect keeps §8.3's ownership: S6-T8 is reworded through
`s6-wording-review` so it does not claim the kit notes hold every command ("…The kit notes and mr's other
plate lines name the exact commands…"). RED row (added in a scratch copy of 470f5ab, run as printed):

    cargo nextest run --locked -p refugium-view --test create_menu -E 'test(s6_creator_only_kit_save_holds_extra_plates)'

with the test (create_menu.rs): Creator-only set as above via `alice_only`, `add_path(Multisig)`,
`add_path(Emergency)` + `set_wait(em, "61215")`, `letters(B, F)`, `minted_cards`, then assert
`m.kit_save_text(0)` contains each of "extra plate for seat @0: `mk encode", "extra plate for seat @1:
`mk encode", "for seed B: run `mr verify", "for seed F: run `mr verify". Observed: FAIL,
`Alice's kit notes lack "extra plate for seat @0: \`mk encode"` (log /scratch/cache/whole-diff-s6/s1/red-i1.txt).

### Minors

- M-1 menu/mod.rs:326 (S6-T2, walk-ruled): "A person's kit lets them recover what their own spending paths reach" is untrue for an Executor-mode heir's kit (probe heir-m15d: Bob's kit (Heir) is "1 plate: seed plate G" and mr's own notes say "this kit alone cannot find this set's funds: the card is with executor helper1") and for the Executor's kit (helper signs nothing). The card's no-card line corrects it on the same page, so it fails closed. Route to FOLLOWUPS `s6-wording-review` as S6-W6 (Brian's ruled words; not changed here).
- M-2 create_round.rs:62-66,473 `SaveTarget::Kit(usize)` binds the open dialog to a card index, resolved again at save time. If the kit list changes while the dialog is open, Save writes another kit's notes to a path named for the first, or (card cleared) returns `NothingToSave` and closes as if saved. Conditions: (1) a Mint started on step 5 is still running when the holder opens a kit's dialog on step 6; (2) it returns another card from the same inputs (the inputs changing clears the card first) whose kits come in a different order. Fix: `SaveTarget::Kit { token: String, role: String }`; `save_kit` finds the card by (token, role) and returns `NothingToSave` when none.

### Nits

- N-1 mod.rs:3698-3725 `kit_card` runs `step5()` (two `kits::read` passes plus the emergency-line pass) for every call; `refresh` calls it three times per card (`kit_save_text`, `kit_save_label`, `kit_saved_to`).
- N-2 The installed `mr` here is `0.1.0-alpha.1 (08b6ccb7)`, not the spec's Pins `93643997`; the s6 gate does not check the version. The GUI's notes come from mr-codec 93643997 (Cargo.lock); every kit's `mr verify MR1_CARD --network signet --digest <d>` still passed on 08b6ccb7 for all 15 kits of the five probe sets.

## What was probed and passed (executed)

Real signet `api::create` runs through `CreateModel` (RealApi) in a scratch copy of 470f5ab
(/scratch/cache/whole-diff-s6/s1/tree, probe tests `zz_probe_*`, outputs probe-*.txt, kit-*.txt, whole-*.txt):
a 2-of-3 Multisig (Alice, Bob and Dan Co-signers, keys 2) with Alice's emergency key; Creator-only
(Multisig + Emergency key); heirs (the spec's example, S4-M15d, S6-M09).
- Titles: one-kit people "<name>'s kit"; Bob (Co-signer + Heir) "Bob's kit (Co-signer)"/"(Heir)"; Carol (Heir + Executor) "Carol's kit (Heir)"/"(Executor)"; roles and `multi` match mr's headers.
- Emergency line: on Alice's card only, letters F/B as minted, in every set where her `ms1 plates:` line is `seed B, seed F`; none in S6-M09 (no emergency key). It agrees with mr's own extra-plate storage line in the Creator-only set (B's extra plate with F, F's with B).
- No-card line: "…in Carol's kit." (M15d, one-kit Executor) and "…in Carol's kit (Executor)." (M09), each naming the card that holds the card and mk1 plates.
- Sealed: example heirs sealed; M15d's Executor-mode heir kit and the Co-signer kits not.
- File names: `kit-notes-<set id>-<token>.txt`, `-<token>-<role>.txt` for two-kit people (`cosigner1-co-signer`, `heir2-helper`); no names.
- Closing line and intro equal the spec blocks (S6-T2, T4 template, T5-T8 grepped against menu/mod.rs); `mr procedure` lists the pages; each kit's own `mr verify MR1_CARD --network signet --digest <d>`, run with the card from the whole-file save, passed for all 15 kits.
- CI fix (check-unwrap-deny.sh plant target): the plant copies the tree fresh (new mtimes), so a reused plant target cannot turn a planted unwrap into a clippy pass; not a gate that cannot fail.
- Preset entry: `kit_card` is Build my own only (no per-kit Save, no closing line, `creator_letters: None`); a preset person has one token and one kit, so the role titles cannot reach it.

Previous-round provenance: first review of this diff (no previous round).

C / I / M / N: 0 / 1 / 2 / 2
