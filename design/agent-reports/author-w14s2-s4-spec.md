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
