R4-B: 3 Critical / 12 Important / 10 Minor / 3 Nit

# R4 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 5

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 5 (084e007, 752 lines). "Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` (14,183 lines). Passages read for this round: the seat check `sc:` (L1110-1140, L11830-11890: what it protects against, and that a compromised host defeats every host-printed comparison), the stress-2 hot-device decisions (L390-420, L505-540), §7a "Hot device lost or stolen" (L13197-13330), the extra-plate rehearsal (L6695-6720), the non-English seed rules (L3625-3650), and the closing checklist (L10990-11025).
- **Previous round:** `UI-R3-B-ux-safety.md` (disposition in Part 1). R3-A was read for context.
- **Owner rulings respected:** desktop first; creator first; Guided/Advanced/Manual; dashboard; heir cards sealed by default; Origin; D13. No finding re-argues a ruling. The two *pending* items (rule 7 heir seeds; a shared hot child) are judged only where the text as written opens a hole.

**Answer:** Draft 5 fixes both R3-B Criticals and every R3-B Important in substance. Three new Criticals remain:

- The closing sitting proves the steel card, but the policy registered on the signer still comes only from the online app, and the comparison the spec asks for ("with the setup's plate data") cannot be done by a person. A forged registration therefore still receives the first deposit.
- An edit after the first address is handed out guides the user to destroy a live card.
- The new "Spending wallet compromised" flow contradicts mr1 §7a: it never stops receiving and sends the sweep to the wrong destination.

The Important findings are about:

- holders' closing checks;
- the closing sitting's policy confirmation, which rests on memory;
- the burden of typing every public plate twice;
- record invalidation that is too broad;
- device count;
- Mac users who cannot boot the live image;
- heir plates needed for a second setup;
- non-English seeds;
- missing prerequisites;
- abandon with a shared hot child;
- the absence of any Send flow for the spending wallet.

---

## Part 1. R3-B disposition

| R3 id | Verdict | Notes |
|---|---|---|
| R3-C1 card vs seeds offline | HELD | §4.6.5 closing sitting: card and mk1 plates typed from steel, seeds from ms1 plates, mr's closing runs, policy shown in words; record digest (§4.6.2); plan shown before any seed (§4.6.2). Residuals: the policy confirmation rests on memory (R4-I3), and the registered policy is still anchored only online (R4-C1). |
| R3-C2 ms1 plates ungated | HELD | Step 4 mint gate with named missing letters (L539, §8.1); record entry only after plate verified (§4.6.3 rule 7); holder attestation names the ms1 plate (step 7). |
| R3-I1 drive channel | HELD | Plan id, revision, network, profile id, canonical strict encoding, read-by-name/write-one-file, delete and reformat, abandon list, QR later (§4.6.2). Residuals: how the sitting mounts the drive (R4-M4); revision binding too broad (R4-I5). |
| R3-I2 crashed sitting | HELD, residual | Resume check, destroy a part-engraved plate, no "written copy", non-secret blank screen. The resume check asks only about plates, not about a seed already on a signer, which is the path rule 7 recommends (R4-I7). |
| R3-I3 seed-dependent checks | HELD, residual | `seat_records` in the sitting; seed items ticked only by the closing record. The non-English signet-rehearsal item cannot be ticked by any record (R4-I10). |
| R3-I4 signer count | HELD, residual | Step 2 shows the count; heir and non-signing seeds are not loaded (rule 4). There is still no path for a user with fewer devices than signing seeds, and §12 still assumes every signing seed is on a signer (R4-I6). |
| R3-I5 refused seed exposed | HELD | 6-word run or `ms1` prefix whatever the checksum; exposure text; clipboard cleared; passphrase fields exempt (§4.6.1). |
| R3-I6 hot seed online | HELD as asked; the flow now conflicts with mr1 | The hot-seat confirmation, ceiling and compromise action were added. The compromise action as written contradicts mr1 §7a (R4-C3). |
| R3-I7 one vs many hot seeds | HELD (*pending*) | Decision card; BIP 86 account 0; step 8's purpose question is gone. See R4-I12 and R4-M8 for consequences of the recommended "shared". |
| R3-I8 restore hot wallet | HELD, residual | §4.6.6 restore sitting. §12 "Open from plates" does not lead to it (R4-M9). |
| R3-I9 hot words across a reboot | HELD | §4.6.4's three routes, paper with its own tick. |
| R3-I10 sitting environment | HELD, residual | Precise "network up", Refugium Sitting image, guides. Apple Silicon Macs cannot boot it, and Bluetooth keyboards trip the check (R4-I8). |
| R3-I11 holders' sittings | HELD in form, residual | Holder plan and record exist. The "6-word digest" is invented where mr1 defines `sc:`, it is compared on the untrusted host, and no holder closing sitting is defined (R4-I2). |
| R3-I12 abandon | HELD, residual | Funds check, shared-letter plates kept, holders, drive, paper. "Discards the hot seed" ignores a shared hot child (R4-I12). There is also no protection once an address has been handed out but nothing has yet arrived (R4-C2). |
| R3-I13 ms1 re-check | HELD | D-4 and §4.6.6. |
| R3-I14 edit after sitting | HELD, overshoots | The seeds needing a new sitting are listed. But "the change bumps the draft revision, so an old record is refused" refuses every record on any change (R4-I5). |
| R3-I15 prerequisites | HELD, residual | Item 7 is in Q5. Q5 still omits item 11 (verify with passphrase) and mr1 §5c heir card modes (R4-I11). |
| R3-M1 | HELD | §14 Q2 closed: child from sitting. |
| R3-M2 | HELD | Step 2 block table and rule 2 mismatch text. |
| R3-M3 | HELD | §4.6.2 "The plan comes first". |
| R3-M4 | HELD | §4.6.3 hot child: record written before words, words re-showable. |
| R3-M5 | HELD | Screen reader on the image; opt-in in the sitting. |
| R3-M6 | HELD | §10.3 text. |
| R3-M7 | HELD, residual | A single-receive warning needs an amount the screen never asks for (R4-M1). |
| R3-M8 | HELD | Passphrase and RPC fields exempt. |
| R3-M9 | HELD | §7 Receive for the spending wallet. |
| R3-N1 | HELD | 4.47:1. |
| R3-N2 | HELD | Header updated for draft 5. |
| R3-N3 | HELD | Sitting procedure moved to §4.6.3. |
| R3-N4 | HELD | Three labels used consistently. |

No regressions of an R3 fix were found. R3-I6's fix is the closest: it was followed as asked, and it now contradicts mr1 (R4-C3).

---

## Part 2. New findings

### Critical

#### R4-C1. The registered policy is anchored only by the online app; the closing sitting checks the steel, not what the signer registers

- **Where:** §4.3 "Trust on a later host" (L177-179: "compare the fingerprints and keys the device shows with the setup's plate data"), step 4 pre-flight (L539: "an address shown on the device compared with the library's"), step 8, step 9, §7 Receive.
- **Problem:**
  - The descriptor that step 4 and step 8 register on each signer is built by the online app, the computer D13 treats as untrusted. The closing sitting proves that the **steel card** matches the seeds. It never sees the policy string sent to the device.
  - **Attack:** malware leaves the card and plates genuine, so the closing sitting passes. It then registers a policy on the creator's Coldcard that keeps the creator's own key but replaces the other seats (2-of-3: two attacker keys) or the heir lock. Coldcard accepts it, because its own key is present.
    - Step 9's "shown on a signer, then confirm the two match" compares the device's address from the forged policy with the app's address from the same forged policy. Both match.
    - The first deposit goes to the attacker's quorum.
    - Every later Receive repeats the comparison against the same forged registration.
  - The spec's defence asks the user to compare "the keys the device shows with the setup's plate data". mk1 plates hold bech32 mk1 strings, not the xpub text a signer displays. No person can make that comparison.
  - mr1 says so directly (L11866-11873): a compromised host "can put a substituted xpub in the policy, print that xpub text for the device comparison, and print the genuine seat check…; every comparison then passes. Only the signer's own display is independent of the host… run `member --as policy` on a machine the participant trusts." The UI's trusted machine is the sitting, and it is never used for this.
- **Fix:**
  - The closing sitting (§4.6.5), which already holds the steel card and the seeds, shows for the member step 8 registers:
    - the policy in words;
    - each seat's xpub text exactly as the signer will show it (mr's `member --as policy` text);
    - the first receive addresses (indexes 0-4 of the chosen member).
  - It also writes into the closing record, and onto the user's digest paper, a short "address check": the first and last 8 characters of address 0.
  - Step 8 registration and step 9 then require the user to tick that the device screen matches the **sitting's** text or paper. That is a comparison of the signer's own screen with an offline source, not with the online app.
  - Two computers: compare screen to screen. One computer: the paper line.
  - Later members (Receive at a new epoch or slot): a seed-free "address check sitting" that takes the card typed from steel (or the closing record's per-member check, computed for every member in the horizon) gives the same anchor. Until it exists, the Receive screen states that a new member's registration is checked only by this computer.
  - Replace §4.3's "plate data" sentence with this procedure.

#### R4-C2. Editing or abandoning a setup after its first address has been handed out guides the user to destroy a live card

- **Where:** §8.2 "Every step can be revisited… A change after the first plate is engraved shows the plates `plates_to_destroy` names, and the user confirms" (L564-568); abandon's funds check (L578).
- **Problem:**
  - Nothing closes the wizard after step 9. A user who later revisits step 1 or 2 to "fix" a lock, an heir or a slot row is shown the card and every mk1 plate as plates to destroy, and confirms.
  - Coins already sent to the old card's addresses then have no card. On a Manual or edited-slot template, the policy cannot be guessed back, so those coins cannot be recovered.
  - Abandon's guard is "balance or history". An address handed out at step 9 whose payment has not yet arrived, or a payer who reuses that address next year, has neither. Abandon then destroys the plates and wipes signers, and the later payment is lost.
- **Fix:**
  - From the moment step 9 first shows an address (or step 8 registers a member, whichever comes first), the setup is **live**. A live setup's template, seats, locks, rows and network are read-only.
  - The only way to change them is "Move to a new setup" (§7 Move coins, mr1 §7a), which mints a new card and keeps the old one.
  - `plates_to_destroy` is never offered for a live setup's card, mk1 plates or ms1 plates.
  - Abandon on a live setup is refused with text: "Addresses of this setup have been handed out: keep every plate. To retire it, move its coins (Recovery manual) and keep the plates until `mr export` finds nothing." This is mr's own keep-old-card rule.

#### R4-C3. "Spending wallet compromised" contradicts mr1 §7a: it never stops receiving, sends the sweep to the wrong place, and assumes the hot path is still closed

- **Where:** §7 "Spending wallet compromised" (L481-484); D-2 ceiling "Move the excess to cold, with an address from Receive" (L477-480); §7 Receive.
- **Problem:** mr1 §7a "Hot device lost or stolen" (L13197-13330) is the procedure, and it differs from the spec on every step:
  1. **Step (0), stop receiving at once.** Every card on which the hot child fills any seat is COMPROMISED. No address of it may be handed out ever again, and every copy in every kit is labelled. The spec's flow has no stop. §7 Receive, the D-2 "Move the excess to cold" item (which takes "an address from Receive"), and `current` keep offering that setup's addresses, so new deposits go where the thief already holds a key.
  2. **The hot path may already be open.** The spec says to move cold coins "before the hot path opens". In many templates slot 0's hot path is unlocked, so the race is now: mr's step (1) sweeps by any path open now, at a high fee with RBF, and "expect to lose some races".
  3. **Destination.** The spec sweeps the hot wallet "to a fresh child". mr's step (2) says sweep the cheap wallet "to (a) or (c)": a member of another uncompromised card, or a plain cold single-sig waypoint prepared first. A fresh child needs a sitting and, in mr, a new set (`--retire-child` is a `create` input, L401-404, not a card field). That costs days the race does not have, and the new child is not on any card.
  4. **Scope.** mr keys the procedure on the **device**. Here that is this online computer and its profile file. Every child whose words were ever in this app is the thief's. With the recommended shared child (`--hot-on`), that is every setup of the profile at once.
  5. mr's step (3) new set takes `--compromised <id>` for each compromised card and `--retire-child` for each child. The spec names only the retirement.
- **Fix:** Rewrite the action to follow mr1 §7a step by step:
  - (0) Mark every setup on which a child held by this app fills a seat as COMPROMISED. Receive, D-2's move item and every address screen then refuse it with mr's text. Give the user the kit labels to write, including on holders' kits.
  - (1) For each such setup, list the UTXOs whose hot path is open now or opens before a new set can exist. Prepare a destination first: an uncompromised setup's Receive, or a cold single-sig waypoint whose address is shown on a signer.
  - (2) Sweep the spending wallet to that same destination, with a high fee and RBF, and say "count it as lost".
  - (3) "Make the replacement set": Create with `--compromised` and `--retire-child` inputs, then a new hot child.
  - (4) Move the rest by mr's destination rule.
  - The ceiling's "Move the excess to cold" must never pick a compromised setup.
  - Add a §14 note that a shared hot child makes one compromise span every setup.

### Important

#### R4-I1. The spending wallet has Receive but no Send, yet the ceiling, the compromise sweep and abandon all depend on one

- **Where:** §4.6.1 "signs the spending wallet's transactions with it"; §7 ceiling "Move the excess to cold"; §7 compromised sweep; §8.2 abandon "until the user sweeps"; §13 (guided move is later, but Send is not listed anywhere).
- **Problem:**
  - No screen defines how the app spends from the hot wallet: destination entry, fee, change, RBF and bump, confirmation.
  - The hot wallet has no signer screen. A pasted or typed destination on an online computer is exactly what clipboard-swapping malware changes.
  - Three of the spec's own safety flows are therefore unbuildable as written.
- **Fix:** Add §7 "Send from the spending wallet":
  - A destination that is one of the user's own setups is taken from that setup's Receive, shown on its signer, never typed.
  - An external destination is shown in full and checked by the user against the payee's out-of-band copy, with the first and last 8 characters set large.
  - Fee from Core, RBF on, and a bump action (needed for the R4-C3 race).
  - Change to a fresh internal BIP 86 index.
  - No clipboard on the outgoing side.

#### R4-I2. Holders' closing checks: no holder closing sitting, an invented digest where mr1 has `sc:`, and sealed heirs who hold their own seed cannot check without opening the bag

- **Where:** §4.6.6 holder sitting (L388-392, "a 6-word digest of the holder's xpub, read aloud"); step 4 (L539); step 7 holder attestation (L542); §8.1 step 9 gate; §9 sealed mode; kit sheets' seat-check lines (step 6, printed online).
- **Problem:**
  - **Invented check.** mr1 already defines the comparison between participants: the 80-bit seat check `sc:` (L1129-1131, L11841-11862: "between participants, and against a plate, the seat check, never xpub text"). §4.1 forbids re-implementing what mr1 defines. A second, 66-bit "6-word digest" means two different checks on the same key. The holder's kit and mr's runs print `sc:`, not the app's words.
  - **Compared on the untrusted host.** Step 4 compares the holder's spoken digest with a value the online app computes. A compromised app shows the genuine value and mints a substituted key (mr1 L11866-11870).
  - **No holder closing sitting.** Step 7 makes the holder's "own run at their kit" the gate before step 9. But §4.6.5's closing sitting needs a closing plan exported by the creator's app, and §4.6.6 defines only the holder's key sitting. The holder has no defined way to run it.
  - **Sealed heir who made their own seed.** That heir's kit run needs the card and mk1 plates, which are inside the sealed bag (§9). Running it breaks the seal; not running it leaves the heir seat unchecked by anyone offline.
  - **Seat-check lines checked by nothing offline.** The seat-check lines on every sealed kit sheet are printed by the online app (step 6) and never checked against the steel by anything offline. A wrong line makes the heir conclude, decades later, that their own correct seed is wrong.
- **Fix:**
  - Replace the 6-word key digest with mr's `sc:`.
  - The **creator's closing sitting** shows the `sc:` of every seat decoded from the **steel card**. Each holder reads their `sc:` from their own sitting screen, and the two are compared by voice or in person. That gives a host-independent check of every holder seat, sealed heirs included, before step 9, with no bag opened.
  - The closing sitting also shows each sealed kit's seat-check lines. The user ticks that the printed kit sheet matches the sitting screen before sealing.
  - Define a **holder closing sitting** that needs no plan: the card typed from steel, the holder's seed from their ms1 plate, and mr's kit run. Its result is the attestation.
  - For a sealed heir who made their own seed, the `sc:` comparison above replaces the kit run.

#### R4-I3. The closing sitting asks the user to confirm the policy "against what they set up", which is memory

- **Where:** §4.6.5 (L362-365); §4.6.2 "The plan comes first".
- **Problem:** A malware-altered heir height (1,206,000 for 1,260,000), slot row or threshold in the steel card passes a confirmation that relies on the user remembering block heights. The seed sitting showed the policy at plan time, but nothing carries it to the closing sitting except the online app.
- **Fix:** The seed sitting computes a short policy digest of the template, locks, rows, threshold and network it confirmed. It adds that digest to the 6 words the user already writes down. The closing sitting recomputes it from the steel card and refuses on a mismatch, naming what changed. Only if the user edited the plan in between (a new revision) does the closing sitting fall back to the word confirmation, and then it shows the diff in words.

#### R4-I4. The two-sitting flow types every public plate twice and puts hours of typing in a memory-only sitting

- **Where:** step 6 (L541, typed read-back of every public plate online); step 7 and §4.6.5 (the card and every mk1 plate the runs need, typed again from steel); §4.6.2 "Memory only"; §14 Q6 (about 63 plates for 3-of-5).
- **Problem:**
  - For `3of5-2heirs` the creator types about 60 long mk1 strings and the card in step 6, then the same steel again in step 7, plus 7 ms1 strings. That is two to three thousand characters, twice.
  - The closing sitting keeps nothing. A crash, a power cut or a radio coming up at plate 50 discards every typed plate.
  - The user learns the scale only at step 5. A real person will stop, or start ticking without care.
- **Fix:**
  - Type each physical plate **once**: make the closing sitting the read-back of record. Step 6 keeps only engraving and a per-plate checksum check, which is quick, and spoils early. Failures in the sitting map to "re-engrave plate X" and a short follow-up sitting for those plates only.
  - Within a sitting, a plate typed once serves every run that needs it (set, kits, rehearsals).
  - The sitting saves typed **public** plate strings incrementally to the drive (they are no more private than the card already on it), so it can resume.
  - Step 1 shows a "what you will need" card computed from the draft: devices, removable drive, wired keyboard, engraver, number of plates, and an estimated time per sitting.

#### R4-I5. Any edit refuses every sitting record, including holders' records, although the library already says which seeds need redoing

- **Where:** §8.2 (L569-572: "The same call returns which seeds need a new seed sitting… The change bumps the draft revision, so an old record is refused"); §4.6.2 "refuses a record whose id or revision is not the current draft's".
- **Problem:**
  - The two sentences contradict each other. A change that the library says needs no new sitting (an heir height, a slot row, a card mode) still bumps the revision, so the creator's seed record and every holder's record are refused.
  - Every holder must run a sitting again for a change that does not touch their key.
- **Fix:** Bind each record entry to what its keys depend on (seat path, round, letter, passphrase presence, network, hot-child inputs), not to the whole draft revision. After an edit, the app keeps the entries the library does not name, invalidates only the named seeds, and re-binds the rest to the new revision. Holders are told only if their own seats changed.

#### R4-I6. A user with fewer devices than signing seeds has no path, and "plate only" signing seeds are not modelled

- **Where:** step 2 "The number of signers the plan needs" (L537); §4.6.3 rule 4; §12 "When every signing seed is already on a signer…" (L700); D-5.
- **Problem:**
  - Step 2 shows a number (5 for a one-person 3-of-5) and stops. Only a quorum (3) is needed to spend.
  - A seed loaded and later wiped, or never loaded, is a state the spec does not name. §12 and §8.2 still assume signing seeds are on signers, so a second setup or an edit miscounts which seeds need a sitting.
- **Fix:**
  - Step 2 asks how many devices the user has.
  - At least the quorum: the extra signing seeds are marked **plate only**. They are keyed by the record, checked by the closing sitting, loaded onto a device only to spend and wiped after, with mr's warning. D-5 measures the quorum.
  - Fewer than the quorum: refuse, with the text "you need at least N signers".
  - §12 and §8.2 route plate-only seeds to a sitting.

#### R4-I7. The resume check asks only about plates, so the rule 7 path the spec recommends makes a new seed instead of finishing the old one

- **Where:** §4.6.3 rule 1 (L287-290) and rule 7 (*pending* recommendation: "a seed that signs is kept on its signer and finished in a later sitting").
- **Problem:** A seed loaded onto a Coldcard (rule 4) whose plate was not finished leaves no record. Next sitting: "Do you already have a steel ms1 plate for seed <L>?" The answer is no, so the guided default is "Made here", a new seed. The old seed stays on the Coldcard, and step 4 later fails with "not seed <L>; do not continue". The spec gives no way out of that.
- **Fix:** Rule 1 asks a second question: "Is seed <L> already on a signer?" If yes, the method is "Existing, from the signer's view-seed screen" (Coldcard), and the plate is made from it. On a Jade (no view screen), the guide says to wipe it and make a new seed for <L>. This also covers the case where the owner rules against the recommendation.

#### R4-I8. The default sitting route is closed to Apple Silicon Macs, Secure Boot PCs and Bluetooth-keyboard desktops, and the user learns this only at step 3

- **Where:** §4.6.2 "Where" and "Network refusal" (Bluetooth radio not off); D1 (macOS is a first-class platform); step 3.
- **Problem:**
  - Apple Silicon Macs cannot boot a generic Linux live image, and Intel Macs with T2 need External Boot enabled. A Mac-only creator has no default route.
  - Windows PCs with Secure Boot need a signed shim, or the user must turn Secure Boot off; the image spec says neither.
  - An iMac or desktop using a Bluetooth keyboard or mouse cannot turn Bluetooth off and still type, so the check refuses with no override.
- **Fix:**
  - State the image's boot support (x86-64 UEFI with Secure Boot through a signed shim, or instructions to disable it; arm64 where possible).
  - For Apple Silicon, name the routes: a second, dedicated offline computer (any cheap x86 laptop running the image), or the user's own Mac with networking off, under the "check not reliable" guide.
  - Say "a wired keyboard and mouse" in the step 1 "what you will need" card (R4-I4).

#### R4-I9. A second setup needs the heirs' ms1 plates, which are already in the heirs' kits

- **Where:** §12 "New setup" (L700-707).
- **Problem:** Heir seeds are on no signer (rule 4), and a new seat's key is a hardened derivation, so the seed sitting and the closing sitting for setup 2 need each heir's ms1 plate. Under the one kit rule those plates were handed to the heirs, sealed or not. The spec does not say so, and a creator discovers it mid-sitting. The product aim of "the same ms1 plates throughout" depends on getting this right.
- **Fix:**
  - §12 lists, from the library, which plates the new setup's sittings need, and where each is kept by kit.
  - It offers each heir's seat either as a holder sitting run by the heir (keys by `sc:`, R4-I2), or as "retrieve plate <L> from <kit>".
  - Optional: at the first seed sitting, export key records for a few future seat indexes per heir seed, so later setups can mint seed-free. The closing check of a later setup still needs mr's run.

#### R4-I10. Non-English seeds: no supported signer accepts them, and their closing-checklist signet rehearsal cannot be ticked, so step 8 never opens

- **Where:** §4.6.3 rule 2 "Existing… a non-English seed shows mr's consent text"; rule 4; §4.6.5 "Each closing-checklist item that needs seeds is ticked only by this record"; §8.1 step 8 gate; mr1 L3625-3645 and L11008-11010 ("the signet rehearsal per non-English seed").
- **Problem:**
  - mr1 records that Jade validates only the English list (L3632-3635), so a non-English seed cannot be loaded onto Jade. The spec does not establish that Coldcard accepts one, so step 4's USB export may have no device for that seat.
  - The closing checklist includes, before registration, a signet rehearsal for that seed. A rehearsal needs a node, so the offline closing record cannot tick it, and the spec forbids a manual tick. Step 8 is blocked for good.
- **Fix:** In v1, either:
  - refuse non-English seeds for every seat that signs at slot 0 ("no supported signer takes this seed"), and allow them only on heir seats, with a defined rehearsal route (a signet profile run whose result ticks the item); or
  - refuse them entirely and point to the `mr` CLI.
  State which in §4.6.3.

#### R4-I11. The prerequisite list still omits two items without which Create cannot finish

- **Where:** §14 Q5 (L729-733); §4.6.5 last sentence; §14 item 11; §9 ("§5c… being folded by the spec thread").
- **Problem:**
  - Every seed with a passphrase needs `verify_set` with a passphrase in the closing sitting. Item 11 says the build's verify takes none, so Create cannot finish for such seeds.
  - The Sealed and Executor modes (the default heir mode) need mr1 §5c "Heir card modes". A grep of the mr1 spec finds no "sealed" text yet, so `build_kits` cannot produce a sealed kit.
  - Neither item is in Q5.
- **Fix:** Add both to Q5 and M0: "verify with passphrases" (item 11), and "mr1 §5c heir card modes in `build_kits`". Until §5c lands, Guided either offers only Open mode or blocks at step 5 with the reason.

#### R4-I12. Abandon discards the hot seed even when it is the shared child serving other setups

- **Where:** §8.2 abandon "discards the hot seed if one was entered", refused while "the hot wallet has a balance or history"; §4.6.1 *pending* shared child (recommended).
- **Problem:** Under the recommended shared child, abandoning a second draft:
  - would discard the spending wallet that setup 1's card names;
  - would require sweeping a wallet still in use by other setups before abandon is allowed.
- **Fix:** Abandon discards the hot seed and checks its balance only when no other setup of the profile uses that child (`--hot-on`). Otherwise it says "the spending wallet stays: it serves <setup code>".

### Minor

- **R4-M1. The single-receive ceiling warning has no amount.** §7 L478-480: "a single receive into the hot wallet above the ceiling is warned before the address is shown". The app cannot know the amount of a future receive. **Fix:** spending-wallet Receive takes an optional expected amount and warns when amount plus balance exceeds the ceiling; without an amount, it shows the ceiling and current balance beside the address.
- **R4-M2. The footer "Keys stay on your signers" is false under D13.** L465. The hot seed is in this app and heir seeds live on plates. **Fix:** "Cold keys stay on your signers and plates."
- **R4-M3. Rule 4 conflicts with "Made on the signer" on Jade.** A seed made on a Jade is on it before its plate, which rule 4 forbids, and rule 7's recommendation calls unrecoverable. Jade's support for the "enter 23 words, device finishes word 24" flow is also not shown. **Fix:** offer "Made on the signer" on Coldcard only (or wherever a view-seed screen exists), and confirm the per-device guide against the firmware.
- **R4-M4. How the sitting reads the drive.** The image has "no automount", but the sitting must mount the drive. **Fix:**
  - the sitting mounts only the drive the user picks, FAT32 or exFAT only, with `noexec,nodev,nosuid`;
  - it reads the plan by name, writes the record, and unmounts;
  - it writes each verified seed's record entry immediately (it is public data), so a crash does not cost the seeds already finished.
- **R4-M5. Ordering of holder keys.** §4.6.3 Input lists "every seat key already known (co-signers' and holders' records)", but step 3 exports the creator's and holders' plans together. **Fix:** say that holder keys absent at plan time are checked (two-seats-same-key, child detection) at import and again in the closing sitting.
- **R4-M6. Holders need an engraver.** A holder who makes their own seed must also engrave and read back their ms1 plate (step 7's attestation names it). **Fix:** step 2 says so, and offers "engrave at the creator's sitting" as an option.
- **R4-M7. Paste into the hot-seed field.** The other fields clear the clipboard after a paste, but the hot-seed field's own paste is unspecified, and clipboard managers keep history. **Fix:** the hot-seed field refuses paste, or clears the clipboard and warns that history may have kept it.
- **R4-M8. The decision card for a shared child should state the compromise scope.** mr1 §7a keys on the device: with a shared child, one compromise makes every setup with a hot seat compromised and retires the child for all of them. Also, mr's kit notes carry a "device <name>: child …" line; name this computer there.
- **R4-M9. "Open from plates" does not lead to the spending wallet.** §12 L708-711 ends at the watch-only dashboard. **Fix:** end with "Restore your spending wallet" (§4.6.6), and show mr's out-of-app restore line (mr1 L12270-12280).
- **R4-M10. D-2 is silent about two blocking states.** **Fix:** add D-2 items for a holder attestation still outstanding (step 9 is gated on it) and for a COMPROMISED setup (R4-C3).

### Nit

- **R4-N1.** §4.6.2 "Record digest": state that it catches tampering on the drive, not a compromised online app; the closing sitting catches the rest. Otherwise builders over-trust it.
- **R4-N2.** The "Kept at" hint "use a code only you understand" invites word-list codes. Six BIP-39 words trigger the exposure text, which tells the user to treat a seed as exposed. **Fix:** add "not a list of ordinary words" to the hint, and give the filter's text for this field a gentler first line.
- **R4-N3.** §10.3 L664: "heir seeds follow §4.6.3 rule 7" should cite rule 4 (heir seeds live only on their ms1 plate between sittings). Rule 7 covers only a stopped sitting.
