**⚠ 3 Important (F1 one card vs once per refuge, F2 no "alone" type, F5 Everyday + M2 needs mr's `--hot-cold-seed`); 23 questions routed.**

# Author report: W-14 Stage 2 S4 spec (Create wizard, refuges, spending-path menu)

Branch `spec/w14s2-s4` from origin/main b1b2d1c. Brief: coordinator
`briefs/s4-spec-author.md` (f7b52d9e).

## Findings as I go

- F1 (Important). Staging S4 says "mr-gui calls `mr create` once per refuge,
  since each refuge is one shape and one wallet set (W14)". W14 (walk L236)
  is Brian withdrawing W8, not a ruling on cards; the glossary defines a card
  as K shapes over one seat list and a refuge as the holder's word for a
  shape. K separate `create` calls make K cards over the same seeds, and each
  later call then needs `--sibling` lists, which rw does not offer (PMD-2).
  One `create --shapes` call with K blocks makes one card with K refuges
  (run: two-block shapes file, exit 0, "this card holds 1 refuge" per kit
  block, refuge 0 "Everyday" and refuge 1 "Vault"). The spec takes the one-
  card reading, PROVISIONAL, as question Q1.
- F2 (Important). The five binding path types have no "<creator> alone"
  type, yet W75's Everyday refuge and W79's M1 need one. The spec reads a
  one-person Multisig as "<name> alone" (majority of 1 is 1), PROVISIONAL, Q2.
- F3. The new defaults reverse S2's vectors: primary heir 26,280 now opens
  before the emergency key's 61,215. mr checks no role order (mr §16 item 2,
  S8), so nothing refuses; S2's boundary on the default Vault is
  428,120 - 61,215 = 366,905 (run), and S2b replaces it.
- F4. rw pins mr-codec at d954848b (#146, S1). S2's warnings and boundary
  line are at 34e5a635 (#152); the S4 build bumps the pin (and to S2b's merge
  once it lands).
- F5 (Important). The plane's own offers collide with an mr consent. Everyday ("<creator> alone,
  any time") plus M2 ("<creator> in a multisig") on one card is refused by mr: "mr: seat @0's
  seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: … pass
  `--hot-cold-seed` to accept" (row S4-M03, exit 1). Passing the consent mints with mr's warning
  (row S4-M03b). `hot_cold_seed` is not one of SPEC_ui §8.3's four consents. The spec adds it as
  a fifth consent, offered in Guided too, PROVISIONAL, Q12. The alternative is a separate seed
  for the Everyday key.
- F6 (Minor). U19 quotes mr's line without the refuge name. Installed mr prints
  `spending path 1 of refuge 0 "Vault" needs 2 keys, yet creator alone can spend it: creator
  holds seeds B and F` (row S4-M10). The spec quotes both forms. Under S4's derivation (each
  person once per path, one seed) the line cannot arise at the Refuges step, so it shows only
  from Mint's output.
- F7 (Minor). mr's per-path lines name seats by role token (`@2 (heir1)`), never by a person's
  name. Finish built from them would not say "Bob". The spec adds a "Who is who" line under
  item 3, PROVISIONAL, Q23.
- F8 (Minor). The menu's form of the presets question. W40 says people come before shapes for
  Create, and W71 freezes the presets. The spec adds "Build my own" as a fourth step-1 card with
  its own ten-step rail, and leaves the preset entry byte-for-byte as it is, Q3. So only 11
  existing tests change.
- F9 (Minor). A time after() refuge needs its own time delta. mr refuses a Date lock with only
  `--delta-blocks` (row S4-M13). U18 fixes Δ in blocks only, so the spec writes
  `delta-seconds 31536000` for a Date lock, Q5.

## Form chosen

A delta file, design/SPEC_w14s2_s4_create.md, not an edit of SPEC_ui §8. SPEC_ui is 7,439
lines. The change adds a second Create entry and leaves the preset entry's text unchanged. A
separate file keeps the review and the gate to the new text. Build impact item 1 adds a
pointer line in §8.3.

## Questions (each answered PROVISIONALLY in the spec; recommendation = the spec's text)

Q1 one card vs once per refuge; Q2 "alone" as a one-person Multisig; Q3 where the menu enters
(fourth card, 10-step rail); Q4 decaying for n ≠ 3 (equal timers, one step to 1-of-n); Q5 time Δ
31,536,000 s; Q6 the Days encoding (ceil, 512 s units, 1 to 388) and a unit switch emptying the
waits; Q7 no taproot; Q8 letters at step 4, distinct (U2 waits for S5); Q9 names optional but
unique; Q10 the type labels and info texts (W41); Q11 band captions and offers (M1/M3 at 13,140,
U12); Q12 the `hot_cold_seed` consent (F5); Q13 U14 in days (under 91 days); Q14 no delta
without a Not before, and a 9,999,999-block cap; Q15 the emergency key is the Creator's only,
one per person, and must have a lock; Q16 the text refusing an heir-alone path with no lock;
Q17 the shapes file in the OS temp dir per call; Q18 one role per person (vs W2 "role(s)");
Q19 W84's Finish sentence; Q20 editing people (removal removes their paths; a path's people are
not editable); Q21 date limits (after today; secondary heir at least today + 457 days); Q22
default refuge names; Q23 the "Who is who" line for mr's tokens. Full text: spec §S4-14.

## Gate

scripts/s4-spec-gate.sh. It was RED once, on the first draft: row S4-M01 expected the epoch move
at block 371,605, and mr prints 368,605. Fixed. The run now gives: cites 14, W 16, U 12, mr rows
15, failures 0. `--self-test` plants six faults (a cite, a W, a U, a test name, an mr out line,
an mr exit) and catches all six.

It does not cover:
- wording, layout or spoken text;
- whether a rule is wise;
- the domination and U14 logic;
- the derivation code beyond the rows' templates;
- § references without an `at` cite;
- the new tests;
- S2b's future lines.

The gate derives the rows' key records with `mnemonic convert`, so it needs `mr` and `mnemonic` on
PATH.

Counts: Critical 0, Important 3 (F1, F2, F5), Minor 6 (F3, F4, F6, F7, F8, F9), Nit 0; questions 23.
