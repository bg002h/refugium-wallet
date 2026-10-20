# GUI D23-4 STOP 1: another wallet's plate, and §12.1's JR-7 "without one, amber"

Raised by the D23-4 implementer (Opus). FOLLOWUPS
`gui-plan-d23-r1-deferred-minors` tests M-5 ("`check_plate_of_another_wallet`
needs another wallet's plate the corpus lacks; name the fixture and how it is
made, or STOP"). The row needs a fixture; the spec's journey row and mr at the
pin disagree on what a realistic one gives.

## Question

Which plate is "a plate of another wallet" for `check_plate_of_another_wallet`,
and does §12.1's journey row hold for the restore set's card?

## Where the spec and the build disagree

§12.1 "Journey decisions", step 3: "types a plate of another wallet | refusal |
with a seat check, mr refuses the key; without one, mr's verify last line says
the seat is only filled (amber state)".

The restore set's card declares fingerprints (`mr create` at 922027fe prints
"this card declares fingerprints: mint every mk1 plate with its origin
fingerprint"). Another wallet's plate made the ordinary way carries its own
fingerprint, and mr 922027fe refuses it at seat @1 with **or without** a seat
check, before any seat check is compared:

```
mr: the seating rule fails: plate 2 at seat @1's path m/270028'/1'/1' carries
fingerprint 9a6a2580, but the card declares 5d388376 for seat @1: most likely
another wallet's plate, or the seat's seed exported without its passphrase; …
```

(`mr verify CARD --network signet --keys "@0=PLATE0" "@1=FOREIGN1"`, exit 1;
the same with `SC0` and `SC1`.) The amber "only filled" outcome needs a plate
whose fingerprint equals the card's declared one but whose key differs: only a
card made with `--no-fingerprints`, or a plate minted with another seat's
fingerprint over a foreign key.

## Fixtures (both built with mk 0.13.0, which reproduces `PLATE1` byte for byte)

- `OTHER1`: bacon's key at m/270028'/1'/1' (`m15_offline::record("bacon", 1)`,
  the tpub of `create_round.rs`'s `SS1`) minted with the card's fingerprint for
  seat @1: `mk encode --xpub tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn --origin-fingerprint 5d388376 --origin-path "m/270028'/1'/1'" --policy-id-stub 0aeaa2ea`.
  With `SC0`, `SC1`: mr refuses ("seat @1: plate 2 has sc:2048-…, not
  `--seat-check` value 2: its key half differs …"), exit 1. Without: exit 0,
  last line "verify: passed, but seats @0, @1 are only filled: …"; export exit
  0 with descriptors (S5-2).
- `FOREIGN1`: the same key with its own fingerprint (`--origin-fingerprint
  9a6a2580`): refused as above, with or without seat checks.

## Options

- **A.** The row uses `OTHER1` for the journey row's two outcomes, and adds
  `FOREIGN1` as a third case pinning mr's refusal without a seat check. The
  spec thread corrects JR-7 to say a fingerprint-declaring card refuses another
  wallet's plate at verify either way (the amber outcome only for a
  `--no-fingerprints` card or a plate carrying the declared fingerprint).
- **B.** The row uses `OTHER1` only; the spec stays as written.
- **C.** The row uses `FOREIGN1` only and asserts the refusal both ways; the
  journey row's "without one" half is dropped from the row.

## Recommendation

A: both outcomes the spec names are pinned on a plate that gives them, and the
case a holder actually meets (another wallet's own plate) is pinned too. It
fails closed (mr refuses), so the spec text is a documentation fix, not a
behaviour change: Refugium shows mr's refusal and panel either way.

## Provisional build (replaced by the ruling)

A, in `crates/refugium-view/tests/restore_check.rs` (`OTHER1`, `FOREIGN1`).
No product code depends on this: the model shows whatever mr prints. Every
other row continues.
