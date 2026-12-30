# Designing the recovery package and journal together

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

The [five-sheet signet practice kit](practice-kit.html) uses an existing desktop rehearsal with new example names. Alice is the creator. Bob is the heir and receives a kit with a sealed packet. Give Bob only the first sheet. Alice keeps the three journal front pages and the repeatable dated entry with the creator’s notes and card copy, apart from the root plate. An estate letter tells the family where to find the journal.

## What the current software and manual say

The text of both journal procedures matched across the installed `mr`, the wallet’s pinned codec and the toolkit manual. They describe a handwritten journal. The first pages cover a loss or theft, which signer holds each seat, and what retired material survives. Dated entries record actions, evidence and outstanding work. The journal excludes secrets, passphrase hints and the root plate’s location. [Codec procedures](https://github.com/bg002h/mnemonic-refugium/blob/540dbf5d08689db228d33a1a7dc100afe2b5495a/crates/mr-codec/src/fold_j_pages.in) · [Toolkit manual](https://github.com/bg002h/mnemonic-toolkit/blob/b0b99a160f119fac20a0b398d275ef787d0e2140/docs/manual/src/40-cli-reference/45-mr.md#the-journal)

| Moment | What we found | Proposed change to the screen and paper |
|---|---|---|
| Finish the offline sitting | The helper distinguishes making a seed from bringing one. Its closing flow can report a skipped wallet or plate check. | Offer a handwritten entry with holder, action, outcome and outstanding check. Leave unassigned card IDs blank until the card is made. |
| Pack a holder’s kit | The desktop shows the heir’s name. The preset text export identifies that person only as `heir1` and combines both holders’ notes, including a sheet intended to stay inside the bag. Bob holds seat @1 while the bag carries a public key plate for @0. | Produce a named exterior insert from the recipient and role. Keep protected sheets inside. Label who holds a seat separately from whose public key is packed. Preserve the original commands in the notes. |
| Check the wallet card | The journal permits eight-character identifiers. The recovery form requires the full 16-character card digest when a digest is supplied. The engraving plan has a different digest. | On both paper and screen, direct the holder to the **card digest on the original kit notes or bag label**. Keep the short journal reference for looking up events. |
| Record a result | With the practice card, both public key plates and only one seat check, `mr verify` exited successfully and identified the other seat as only filled. Providing both seat checks gave an unqualified pass. The eight-character digest was rejected. | Record what passed and name the outstanding seat. Record engraving, offline confirmation and delivery only when the person who did each reports it. Offer watching as a subsequent choice. |

[Recorded desktop plate plan](http://localhost:27028/journeys/desktop-replay/step-06.html) · [Desktop recovery](http://localhost:27028/journeys/desktop-replay/step-10.html) · [Export implementation](../../crates/refugium-view/src/create/mod.rs) · [Recovery form](../../crates/refugium-view/src/restore/mod.rs)

## First reading with a practice packet

Give a first-time reader Bob’s insert and a closed dummy envelope. Ask them to check the kit today. Observe whether they leave the seal intact, know whose kit they have and can find help. Then tell them the seal appears broken and Alice is unavailable. Can they find the incident route? Finally, present the public verification result with one seat still outstanding. Ask Alice to write what passed and what remains.

The evidence so far covers the public signet export and command-line verification. First-time readers, actual metal, root-based setups and executor-held packets each need their own walk before these sheets become operational instructions.
