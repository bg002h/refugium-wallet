# SPEC — Refugium Wallet desktop UI (`mr-gui`)

> **Status: DRAFT 24 (2026-10-19).** Drafts 23 and 24 are described at the end of
> this block. Draft 1 (9fafadd) came from the UI brainstorm
> with Brian. Draft 2 (2cb9d22) folded review round R1 (`design/agent-reports/UI-R1-*`).
> Draft 3 (921d353) folded round R2 (`UI-R2-A-facts.md`: 0 C / 3 I;
> `UI-R2-B-ux-safety.md`: 1 C / 12 I) and Brian's epoch-numeral ruling. Draft 4 folds
> Brian's seed-handling rulings (D13: the online app holds no cold seed, only the
> hot wallet's; cold-seed steps run in an offline sitting; between sittings seeds live
> only on signers). Draft 4 is eca7151. Draft 5 folds round R3
> (`UI-R3-A-facts.md`: 0 C / 7 I; `UI-R3-B-ux-safety.md`: 2 C / 14 I), cited as
> [A3-I1], [B3-C1] and so on. Draft 5 is 084e007. Draft 6 folds round R4
> (`UI-R4-A-facts.md`: 1 C / 3 I; `UI-R4-B-ux-safety.md`: 3 C / 12 I), cited as [A4-C1]
> and so on, and Brian's rulings of 22:52 to 22:57: the SeedHammer is the seed sitting
> with an offline computer as fallback (D14), random seed letters, and one shared hot
> child. Draft 6 is 4fd0133. Draft 7 folds round R5 (`UI-R5-A-facts.md`: 1 C / 7 I;
> `UI-R5-B-ux-safety.md`: 1 C / 10 I), cited as [A5-C1] and so on. Draft 7 is 64711b7.
> **Draft 8** folds round R6 (`UI-R6-A-facts.md`: 0 C / 5 I; `UI-R6-B-ux-safety.md`:
> 0 C / 9 I), cited as [A6-I1] and so on, and Brian's rulings of 23:21 and 23:22: the
> SeedHammer II takes data over USB in mnemonic-engrave's record format (§4.4), and one
> seed may fill several seats (§4.6.3). Draft 8 is 1d542b4.
> **Draft 9** folds round R7 (`UI-R7-A-facts.md`: 0 C / 4 I; `UI-R7-B-ux-safety.md`:
> 1 C / 4 I), cited as [A7-I1], [B7-C1] and so on, and Brian's rulings of 23:46 to
> 23:48: 24-word cold seeds, 12 only by explicit override; the systemwide payload
> container. Draft 9 is 49d19b5.
> **Draft 10** folds round R8 (`UI-R8-A-facts.md`: 0 C / 3 I; `UI-R8-B-ux-safety.md`:
> 1 C / 2 I), cited as [A8-I1], [B8-C1] and so on. Two questions are *pending* with
> Brian: cleartext public strings in the SeedHammer's flash until overwritten, and
> SeedQR on ms1 plates (§4.4). Draft 10 is 2e8859f.
> **Draft 11** folds round R9 (`UI-R9-A-facts.md`: 0 C / 1 I; `UI-R9-B-ux-safety.md`:
> 0 C / 3 I), cited as [A9-I1], [B9-I1] and so on, and Brian's answers of 00:12 and
> 00:13 (Standard SeedQR on ms1 plates; cleartext payloads overwritten after
> engraving), which close both pending questions. Draft 11 is a3a32f8.
> **Draft 12** folds round R10 (`UI-R10-A-facts.md`: 0 C / 2 I; `UI-R10-B-ux-safety.md`:
> 0 C / 4 I), cited as [A10-I1], [B10-I1] and so on, and Brian's 00:14 note that the
> SeedHammer is read-only, so the user delivers a wipe payload after engraving (§4.4).
> It lightens the engraver checks (one image-check code, demanded by the fork itself;
> `KEY_INVALID` moved to Advanced; one shopping list) and takes the separate offline
> computer as the *pending* default (D17). Draft 12 is f80e718.
> **Draft 13** folds round R11 (`UI-R11-A-facts.md`: 0 C / 0 I; `UI-R11-B-ux-safety.md`:
> 0 C / 1 I), cited as [A11-M1], [B11-I1] and so on, and Brian's rulings of 00:38
> (encourage making seeds on hardware wallets) and 00:39 (a separate offline computer,
> D17). Draft 13 is 22ee0cd.
> **Draft 14** folds round R12 (`UI-R12-A-facts.md`: 0 C / 0 I; `UI-R12-B-ux-safety.md`:
> 0 C / 2 I), cited as [A12-M1], [B12-I1] and so on: a plate spot-check outside the
> Sitting image, and a rogue key that settles exposure by itself. Draft 14 is 294f8f9.
> **Draft 15** folds round R13 (`UI-R13-A-facts.md`: 0 C / 0 I; `UI-R13-B-ux-safety.md`:
> 0 C / 2 I), cited as [A13-N1], [B13-I1] and so on. Draft 15 is 6939050.
> **Draft 16** folds the Minors and Nits of round R14 (`UI-R14-A-facts.md`: 0 C / 0 I;
> `UI-R14-B-ux-safety.md`: 0 C / 0 I), cited as [A14-N1], [B14-M1] and so on. Round R14
> closed the review loop at 0 Critical / 0 Important on draft 15. Draft 16 is 10dec00.
> **Draft 17** folds the fold check R15 (`UI-R15-fold-check.md`: 0 C / 0 I) and the
> wording fixes of R16 (`UI-R16-fold-check.md`: 0 C / 0 I). Draft 17 is d2cd925.
> **Draft 18** folds the errata the build plan's recon found
> (`design/IMPLEMENTATION_PLAN_mr_gui_v1.md` §3, cited as [P-E1] to [P-E12]): mr1
> PR 35's purpose number on the card, Core RPC on `127.0.0.1`, library calls for mk1
> and watch descriptors, the digest from the packed blob, white-label OTP rows, the
> Secure Boot route, the release trailer. Draft 18 is 6be9497.
> **Draft 19** folds the Critical and Important findings of fold check R17
> (`UI-R17-fold-check.md`: 0 C / 4 I; its Minors and Nits go to a separate thread) and
> Brian's rulings of 01:55: T2 Macs are not supported, and network hardware with no
> driver bound counts as off. It also drops the Advanced shim route (*default*, plan
> R1 A-I6) [R18-N1]. Draft 19 is 818a4fe.
> **Draft 20** folds the Important findings of fold check R18 (`UI-R18-fold-check.md`:
> 0 C / 2 I: refusals by kind at Receive; consents restored from the kit notes) and
> one of plan review R2 (`PLAN-R2-A.md` I1: a refused flash range condemns the
> engraver; `FLASH_DEVINFO` in the expected OTP state). Draft 20 is 4dbc7f7.
> **Draft 21** adds one clause from plan review R4 (`PLAN-R4-A.md` I1): consent lines
> read back in §12 never store `--open-slot`. Draft 21 is bafb3eb.
> **Draft 22** folds the Minors and Nits of fold checks R17 (`UI-R17-fold-check.md`: 7 M
> / 5 N), R18 (`UI-R18-fold-check.md`: 8 M / 2 N) and R19 (`UI-R19-fold-check.md`: 7 M /
> 3 N), in a separate thread per Brian (02:01), cited as [R17-M1], [R18-N2], [R19-M3]
> and so on, and the UI brainstorm ruling of 2026-10-05 03:10Z (a board revision with no
> recorded retail values is refused at the precheck, not condemned, §4.4). It also folds
> edits the plan's fold asked for, and the Minors and Nits of the re-check R20
> (`UI-R20-fold-check.md`: 6 M / 3 N), three of them per the UI brainstorm ruling of
> 2026-10-05 03:25Z (board revisions, the "consents entered" mark, step 4's lock-up
> consent), which also confirms the release rollback refusal and "nothing past N", and
> the re-check R21 (`UI-R21-fold-check.md`: 1 I / 4 M / 2 N) with the UI brainstorm
> ruling of 2026-10-05 03:40Z (the engraver's pair on the check sheet and in the image
> check, the precheck order, and the condemned, not-provisioned and retired outcomes),
> which replaces the 03:25Z sentence on provisioned boards, and the re-check R22
> (`UI-R22-fold-check.md`: 7 M / 4 N) with the UI brainstorm ruling of 2026-10-05
> 03:55Z, which replaces 03:40Z where they differ (fixed and revision rows, two agreeing
> reference reads, the pair typed with the CHIPID, the image check's order and failure
> rows, a pair unknown to a release refused, not condemned), Brian's decisions of 03:41Z
> (Coldcard only in v1) and 03:51Z (new SeedHammers for v1; slot 1 holds the fork
> release key hash the Sitting release pins; replaces his 03:40Z fork-key decision), and
> the re-check R23 (`UI-R23-fold-check.md`: 5 M / 5 N) with the UI brainstorm ruling of
> 2026-10-05 04:00Z (fixed and revision bits, interrupted runs, the image check's
> BOOTSEL and mismatch rows, the offline and online halves of a condemned outcome, H0
> per Coldcard model, append-only pair records), and the re-check R24
> (`UI-R24-fold-check.md`: 1 I / 4 M / 6 N) with the UI brainstorm ruling of 2026-10-05
> 04:15Z (the OTP-mismatch row's three sub-ids, the precheck's prefix and resume rule,
> unclassified bits as revision bits, retired fork keys), and the re-check R25
> (`UI-R25-fold-check.md`: 1 I / 5 M / 7 N) with the 04:15Z addendum (a retired key at
> the precheck) and the UI brainstorm ruling of 2026-10-05 04:30Z (retired-key
> precedence, sub-id (ii) in full, the two retired states, precheck faults by sub-id,
> revision-bit variants refused at the precheck). (Since the 04:40Z ruling, "pair" in
> these notes is the revision id, the two retired states are one Retired state, and v1
> has no retired-key outcome [R27-N2].) It also folds the re-check R26
> (`UI-R26-fold-check.md`: 2 I / 3 M / 6 N) with the UI brainstorm ruling of 2026-10-05
> 04:40Z, which removes the retired-key outcome from v1 (the manifest keeps an empty
> retired-key list; rotation is a later item) and replaces the pair and its variants
> with one revision id. It also folds the re-check R27 (`UI-R27-fold-check.md`: 2 M / 5
> N) and plan review R14's N5, with the 04:40Z ruling's refinement (a revision id is
> recorded once two units produce it; a known id with different rows is refused at the
> precheck; the image check's order; the image check's own revision-unknown pick). It
> also folds the re-check R28 (`UI-R28-fold-check.md`: 3 M / 5 N), plan review R15's N1
> and the UI brainstorm ruling of 2026-10-05 04:55Z (the id's encoding and display in
> plan §3b, raw inputs as the primary record, an unreadable revision row condemned as
> (iii)). It also folds the re-check R29 (`UI-R29-fold-check.md`: 1 I / 2 M / 6 N) under
> the 04:55Z ruling and its addendum (the silicon revision as plan §3b's token, Brian's
> typed single-read exception, the precheck's read-then-compute order, every redundant
> copy emitted raw), and, from plan review R16's rulings, the precheck refusal for a
> white-label pointer onto a row with a fixed bit [R30-N4]. It also folds the re-check
> R30 (`UI-R30-fold-check.md`: 4 M / 5 N) with the 04:55Z R30-M2 ruling (a condemned
> board entered by CHIPID alone when it has no revision id) and its R17-M1 and R18
> rulings (the walk read as the boot ROM's ECC read; a non-clean walked row refused; an
> uncorrectable walked row the boot ROM reads condemned, winning over the fixed-row
> refusal (the pointer or any string) [R32-N5]; one it never reads refused) [R31-N3],
> and the re-check R31 (`UI-R31-fold-check.md`: 3 M / 8 N). It also folds the re-check
> R32 (`UI-R32-fold-check.md`: 5 M / 5 N) with the 04:55Z R32 rulings (two precheck
> texts, both *default*; only walked rows the boot ROM reads can condemn at the precheck
> [R33-N5]) and plan review R19's M1, M4 and N4 (the image check's order and its second
> no-id case, the walked-row set). It also folds the re-check R33
> (`UI-R33-fold-check.md`: 4 M / 5 N). It also folds the owner read of 45c3fe4
> (`OWNER-READ-45c3fe4.md`: 6 I / 16 M / 5 N) with the UI brainstorm ruling of
> 2026-10-05 06:30Z, which restructures §4.4's engraver outcomes into one table (the
> revision id typed online after each image check, a registry that never downgrades,
> fixed bits only where provisioning writes or must find empty, one precheck refusal
> with one text for every white-label anomaly, retirement for a seed-taking board
> BOOTSEL never answers). It also folds the review R35 (`UI-R35-review.md`: 5 I / 11 M /
> 6 N) and plan review R22's spec-side items with the UI brainstorm rulings of
> 2026-10-05 06:45Z (secure boot fixed, resume, rogue keys in slots 2 and 3, the silicon
> token, 03:10) and 06:55Z (one severity order at the image check, when a board has
> taken seeds, unreadable rows by page lock, BOOTSEL loss at a payload write, holders'
> and codeless checks' typed ids, no buffer-cap overrun). It also folds the review R36
> (`UI-R36-review.md`: 2 I / 11 M / 6 N) and plan review R23's spec-side items with the
> UI brainstorm rulings of 2026-10-05 07:00Z and 07:10Z (seeds marked when a session
> number is issued, the whole control board destroyed at disposal, the complete sequence
> with `KEY_INVALID` either way, unreadable fixed rows by page lock, C7 and C9 before
> C4, the kept page-lock step), and 07:15Z and 07:20Z (the full dump and its hash, rows
> outside plan §3b's set, `KEY_INVALID` on the check sheet, the unreadable lock row,
> P7's lifting rule). It also folds the review R37 (`UI-R37-review.md`: 4 I / 12 M /
> 7 N) and plan review R24's spec-side items with the UI brainstorm rulings of
> 2026-10-05 07:25Z (page 0's per-chip rows and its write lock, only the dump hash in
> the registry, a lock's retail value per the board's own id, the dump hash's input, an
> unreadable lock row) and 07:40Z (no OTP rollback version and no TBYB in v1 fork
> images, a holder's CHIPID marked at plan issue, the holder's report, provisioning in
> progress until the closing check, sub-id (i)'s reason, no use for a retired board) and
> 07:45Z (sub-id (i)'s reason, page 0's lock as likely unlocked and the fallback's
> revision-bit consequence, the collision guard as permanent, C3's text for a closing
> check outside provisioning). It also folds the review R38 (`UI-R38-review.md`: 3 I /
> 12 M / 8 N) and plan review R25's spec-side items with the UI brainstorm rulings of
> 2026-10-05 07:50Z (a lock's retail value for a board with no revision id) and 08:05Z
> (`ROLLBACK_REQUIRED` a fixed bit found clear, the provisioning number, a seed session
> before the closing check, rows outside plan §3b's set against the record, sub-id
> (i)'s reason), and the UI brainstorm ruling of 2026-10-05 08:10Z (the creator's
> online app issues a holder's provisioning number, its delivery "with the holder's
> plan" superseded by 08:15Z; the readings folded under 08:05Z confirmed; step 4's
> normal power-on boot, the fork image's partition table marked UNVERIFIED and refused
> by the fork's release check; a permanent P7 refusal of a board in progress retired
> with no exposure only when no session number was issued; a re-typed precheck entry).
> It also folds the review R39 (`UI-R39-review.md`: 3 I / 7 M / 9 N) and plan review
> PLAN-R26's spec-side items with the UI brainstorm rulings of 2026-10-05 08:15Z (a
> holder's precheck entry first, the provisioning number back after the holder's
> read-only precheck and before provisioning's first write [R40-M1], the holder's closing report checked against the number, the plan issued after it;
> the window of a board with a session number and no passing check counted from that
> number's issue) and 08:30Z (a closing check that opens a session shows two codes, the
> closing code and the unchanged session code; the holder's closing code; P9's exposure
> after a session issue; Retired by P9 terminal; P7's permanent cause first; the
> `ROLLBACK_REQUIRED` text), the fork thread's 08:19Z report (no partition table in
> the unsealed fork images at c0f9379), and 08:35Z (the lost-sheet closing check and
> every Retired cause terminal as rules; the custody exit scoped to a provisioned board
> with seeds; the holder's number on their own check sheet, asked for after the
> read-only precheck).
> It also folds the review R40 (`UI-R40-review.md`: 0 C / 0 I / 7 M / 7 N) and plan
> review PLAN-R27's spec-side items (`PLAN-R27.md`: M1, M2, M4, M5, N6, N7) with the UI
> brainstorm ruling of 2026-10-05 08:55Z (a condemning result escalates a Retired
> CHIPID to condemned; every window with no passing check counts from the first session
> number issued; C3's lost-sheet reason reworded; the holder writes the CHIPID and
> revision id by hand on blank lines [R41-N4]), and the framework addendum's
> proposals to this spec (`design/SPEC_framework_slint.md` §10, from refugium-wallet
> PR 3, head commit 12d81b1c183006a83c19c19f074600f7adfe088f, merged at a8dd5f2) under
> the UI brainstorm thread's rulings on that addendum, relayed (UI brainstorm ruling 2026-10-05 06:36Z): Slint recorded
> as adopted, the secret widget for the profile passphrase and the RPC password, secret
> fields exposed by role and label, Core discovery, crash and residual-write texts, the
> D1 architectures (*pending* Brian, addendum O-8); the addendum's P-13 residuals were
> held (§15), then accepted by Brian's decision, 2026-10-05 10:35Z (§10.1).
> It also folds the review R41 (`UI-R41-review.md`: 0 C / 0 I / 9 M / 8 N) with the UI
> brainstorm ruling of 2026-10-05 09:20Z (the one-button "only together" reading
> confirmed for a CHIPID in progress; P-14 amended to the label "Passphrase, hidden";
> the owner's word to edit P-16's verbatim copy): secret displays under the
> accessibility rule, the revision id in a holder's closing report, the exposure answer
> at retirement standing on escalation, the testnet profile's chain, the
> Condemned text for a condemned CHIPID's precheck entry, and "During or since" in the
> exposure question (§15, R41) [RC28-M1].
> It also folds the re-check `RECHECK-R28-R41.md` (0 C / 0 I / 9 M / 7 N, cited RC28-*)
> with the UI brainstorm rulings of 2026-10-05 09:25Z (the holder's guide-first flow
> confirmed) and 09:30Z (the P-16 edits beyond R41's proposals confirmed as owner edits,
> the PD-supply claim to be verified in the plan's R2; the secret display's label "Word
> 3, hidden") (§15, Re-check R28/R41).
> It also folds the UI brainstorm ruling of 2026-10-05 09:45Z (§4.2: custom signets on
> Core 26.0 to 28.x are told apart by `getblocktemplate`'s `signet_challenge`; the
> holder's missing line, the check order and the testnet profile with no node are
> rules, no longer *default*) (§15, Re-check R28/R41).
> **Draft 23** (2026-10-19, at Brian's direction of 2026-10-18: "create a wallet" and
> "restore from a backup" made real; not yet reviewed) adds this round's basics on a
> signet profile: the mr library API (§4.1.1), the minimal node connection (§4.2.1),
> the create wizard mapped to `api::create` with every mr text it cites re-baselined
> from the GUI's old pin (mnemonic-refugium a63892c) to mr master 94757414 (§8.3,
> §8.4), restore from plates to a watch-only wallet in Bitcoin Core with its addresses
> and balance (§12.1, §12.2), and an unsigned PSBT saved to a file (§12.3). Its open
> points are in "Must-decide (draft 23)", after §14; each section it adds marks the
> recommendation it was written to as *pending* with that item's id (MD23-n). Fold J
> (successor sets, rotation, addenda, lost or stolen items, retired cards), signing,
> encrypted profiles (plan A5), hardware and mainnet are not part of this round: the
> text about them is unchanged. "This round" below means draft 23's build.
> Draft 23's r1 fold (2026-10-19) folds review r1's 1 Critical and 9 Importants
> (`design/agent-reports/ui-spec-d23-r1-{create,restore,send}.md`; the record is
> `ui-spec-d23-r1-fold.md`) and Brian's rulings MD23-17 and MD23-18; r1's Minors and
> Nit are deferred (`design/FOLLOWUPS.md` `ui-spec-d23-r1-deferred-minors`).
> Draft 23's r2 fold (2026-10-19) folds review r2's 5 Importants
> (`design/agent-reports/ui-spec-d23-r2-{create,restore,send}.md`; the record is
> `ui-spec-d23-r2-fold.md`); r2's Minors and Nits are deferred (`design/FOLLOWUPS.md`
> `ui-spec-d23-r2-deferred-minors`).
> Draft 23's r3 fold (2026-10-19) folds review r3's 6 Importants
> (`design/agent-reports/ui-spec-d23-r3-{create,restore,send}.md`; the record is
> `ui-spec-d23-r3-fold.md`), with Brian's reconnect rule (§4.2.1 "Reconnecting");
> r3's Minors and Nits are deferred (`design/FOLLOWUPS.md`
> `ui-spec-d23-r3-deferred-minors`).
> Draft 23's r4 fold (2026-10-19) folds review r4's 4 Importants
> (`design/agent-reports/ui-spec-d23-r4-{create,restore,send}.md`; the record is
> `ui-spec-d23-r4-fold.md`), with Brian's ruling that §4.2.1's reconnect text is one
> table ("Replies after Connect"); r4's Minors and Nits are deferred
> (`design/FOLLOWUPS.md` `ui-spec-d23-r4-deferred-minors`).
> Draft 23's r5 fold (2026-10-19) folds review r5's 2 Importants
> (`design/agent-reports/ui-spec-d23-r5-{create,restore,send}.md`; the record is
> `ui-spec-d23-r5-fold.md`); r5's Minors and Nits are deferred
> (`design/FOLLOWUPS.md` `ui-spec-d23-r5-deferred-minors`).
> Draft 23's r6 fold (2026-10-19) folds review r6's 2 Importants
> (`design/agent-reports/ui-spec-d23-r6-{restore,send}.md`; the record is
> `ui-spec-d23-r6-fold.md`), with Brian's ruling that §12.1 step 6's run state is one
> table, per wallet N ("Step 6's run state, per wallet N"); r6's Minors are deferred
> (`design/FOLLOWUPS.md` `ui-spec-d23-r6-deferred-minors`).
> Draft 23's r7 fold (2026-10-19) folds review r7's 2 Importants
> (`design/agent-reports/ui-spec-d23-r7-restore.md`; the record is
> `ui-spec-d23-r7-fold.md`): "N import unfinished" replaces "N import failed", and a
> running Rescan disables step 6's starts and inputs as a run does; r7's Minors are
> deferred (`design/FOLLOWUPS.md` `ui-spec-d23-r7-deferred-minors`).
> Draft 23's r8 fold (2026-10-19) folds review r8's 2 Importants
> (`design/agent-reports/ui-spec-d23-r8-restore.md`; the record is
> `ui-spec-d23-r8-fold.md`), with Brian's rulings of 2026-10-19: one Core job at a
> time (§4.2.1), and any doubt means rescan (a Connect or Reconnecting ends whatever
> runs and clears every wallet's session facts and steps 5 and 6's results); r8's
> Minors are deferred (`design/FOLLOWUPS.md` `ui-spec-d23-r8-deferred-minors`).
> **Draft 23's errata D23-E0 to D23-E13** (Brian 2026-10-19, from the build plan's
> D23 rulings and its review folds, each with its justification) were marked in
> draft 23's text by id. Draft 24 folds each into the body text, with its
> justification where the text needs one, and keeps no separate errata; their
> dispositions are in `design/agent-reports/ui-spec-d24-author.md`.
> **Draft 24** (2026-10-19; Brian's rulings S1 to S3 of 2026-10-19, made before any
> build; not yet reviewed) simplifies the node and restore state machines, where
> almost every Important of draft 23's 11 spec rounds and the plan's 3 rounds arose.
> **S1**, no background connection watching: Refugium calls Bitcoin Core only when the
> holder acts; no poll, no Reconnecting state and no give-up clock; a reply that says
> Core is unreachable, restarting or refusing the sign-in, on any call, ends whatever
> runs and gives one state, **Node not reachable**, with Retry, under ruling (B).
> **S2**, automatic rescan on doubt: no Rescan button; a run that cannot be sure its
> wallet was scanned rescans by itself, and an amber text says why while it runs.
> **S3**, one wallet per session: session facts replace per-wallet facts, and another
> setup needs Refugium closed and opened again. Ruling (A), one Core job at a time,
> stays, and every Core call now belongs to a job. Draft 24 rewrites §4.2.1, §12.1 (the
> run state table), §12.2, §12.3 and the parts of §8.3 they touch; its open points are
> "Must-decide (draft 24)", after draft 23's (MD24-n). The record is
> `design/agent-reports/ui-spec-d24-author.md`. Brian ruled MD24-2 to MD24-5 on
> 2026-10-19 (MD24-2 adds step 6's local elapsed-time display; the rest as
> recommended); record `design/agent-reports/ui-spec-d24-rulings.md`.
> Draft 24's r1 fold (2026-10-19) folds review r1's 5 Importants
> (`design/agent-reports/ui-spec-d24-r1-node-restore.md`; the record is
> `ui-spec-d24-r1-fold.md`): each job checks sync and tip age at its first call (row
> R14), a changed cookie shows a Core restart (row R13, reason U7), later jobs use the
> latest Connect's port and cookie path, the signet challenge needs no extra call, and
> the cookie default before Core runs is decided; r1's Minors and Nits are deferred
> (`design/FOLLOWUPS.md` `ui-spec-d24-r1-node-restore-deferred-minors` and
> `ui-spec-d24-r1-create-balance-send-deferred-minors`).
> **Draft 24 erratum D24-E1** (Brian's ruling MR-1, 2026-10-19, from the GUI plan's
> Mint rulings fold; record `design/agent-reports/gui-plan-d24-mint-rulings.md`).
> Draft 24 stays frozen; D24-E1 to D24-E38 are its only changes, each marked in the text
> with its id (D24-E31, reserved for the last signet walk 2 fix PR, is that PR's: W-38):
> D24-E1 (MR-1; §8.3 "Consents at step 4", §4.2.1 "No background watching" and "One
> Core job at a time"): a consent tick at step 4 runs a Mint job, never a bare
> `api::create` call. Why: Brian ruled that the tick that leads to `api::create` runs
> as a Mint job, with its own `getblockchaininfo` tip read and checks 5 to 7, under
> "one Core job at a time".
> **Draft 24 erratum D24-E2** (Brian's ruling MR-3, 2026-10-19, from the GUI plan's
> r1 fold; record `design/agent-reports/gui-plan-d24-r1-fold.md`; §8.3 "What step 4
> shows from the `Outcome`"): a re-Mint on a Minted card that mr refuses keeps the
> earlier card, and §4.1.1's refusal state shows below it as its own panel, not in
> its place. Why: Brian ruled that a refused re-Mint keeps the earlier card, shows the
> refusal below it headed "This Mint was refused", and that "Save as text file…"
> always writes the kept card's panel lines, never the refusal's.
> **Draft 24 erratum D24-E3** (Brian 2026-10-20, ruling on the GUI build's D23-3
> STOP 2; records `design/agent-reports/gui-d23-3-stops-decided.md` and FOLLOWUPS
> `gui-d23-3-provisional-stops`; §8.3 "Gating this round" and "Consents at step 4"):
> unticking a ticked consent on a Minted card, or Advanced to Guided dropping one, is
> not a change after Minted: the card, step 5 and the key fields stay, and "Save as
> text file…" is disabled with "Tick the consent again to save this Refugium." while any
> consent the card was minted under is unticked; ticking it again enables Save and
> runs no Mint job. Why: Brian 2026-10-20 (A′): minimise the holder's effort, since
> stray clicks happen; Save's gate keeps the saved kit notes matching the inputs.
> **Draft 24 erratum D24-E4** (Brian 2026-10-20, ruling on the GUI build's D23-3
> STOP 6; same records; §8.3 "Tokens, not names"): a row's token number is fixed when
> the row takes its role; removing a row renumbers no other (gaps are allowed), and a
> row that takes a role gets the lowest number no other row of that role holds (so
> removing `heir2` and adding an heir gives `heir2` again). Why: Brian 2026-10-20 (B,
> lowest free number reused); "numbered in the order the rows were added" no longer
> holds once a number is reused.
> **Draft 24 erratum D24-E5** (PROVISIONAL: written by the GUI build that fixes the
> signet walk's M-2, not yet ruled by Brian; record
> `design/agent-reports/walk1-im-build.md`, FOLLOWUPS `walk1-provisional-wordings`;
> §4.2.1 "One Core job at a time", jobs table, row Run, and §12.1 row E2): while a run
> waits at §12.1 step 6 item 3's screen for the holder's answer (rows E7 and E8), the
> Run's line is "Refugium is waiting for your answer about Bitcoin Core's wallet
> file: open Restore, step 6, and press 'Create the wallet' or 'Back'. The card,
> plates and seat checks can change after that." in place of "Bitcoin Core is
> setting up this setup's wallet. The card, plates and seat checks can change when it
> ends." The state is unchanged: the run is still in progress (§12.1 "waiting at item
> 3's screen is part of it"), so every input that starts a job and Restore steps 2 to
> 4's fields stay disabled (row E2). Why: nothing runs while the run waits, so the
> Run's line told a holder who left step 6 that Bitcoin Core was at work, and did not
> say that their answer on step 6 was what the screen waited for (the signet walk of
> 2026-10-21, M-2); every place that shows the running job's line (row E2's steps 1 to
> 4, Check, Create's Mint and consent ticks, Balance's and Receive's Refresh, Build
> PSBT, §12.2 item 4) now says what the holder does next. It names Restore and its
> step, as the check-again text names "(Restore, step 5)", because Create, which shows
> it beside Mint, has a step 6 of its own.
> **Draft 24 erratum D24-E6** (Brian 2026-10-21, the rescan ruling, from the signet
> walk after D23-8; FOLLOWUPS `rescan-offer-provisional`; STOPs
> `design/agent-reports/rescan-offer-stop-1.md` and `-stop-2.md`; §4.2.1 "Any doubt
> means rescan" and rows R1 to R4, R12 and R13; §12.1 item 5, items 7 and the
> elapsed-time display, "The session facts", rows E6, E11 to E13, E18, E25 and E35 to
> E39 and the journey rows; §12.2 item 3 and "The offer note"; §12.3's journey rows). Brian's rulings,
> verbatim: "Reconnecting should not force a rescan but if scan not completed
> recently it should offer one." and "Recently means during that session or within
> 24 hours". The second is binding. A Connect, a Core restart and a reply of row R1
> to R4, R12 or R13 no longer clear the session fact "scanned", and no run rescans by
> itself: when nothing is missing and "scanned" does not hold, the run reaches
> Watching and step 6 offers a rescan ("Rescan the chain"), which runs only when the
> holder presses it; Balance, Receive and Send show a note meanwhile. "Scanned" now
> means: this wallet's import or rescan ended without an error in this session
> (row E13, item 7's cookie read included), under a Connect with the same port and
> cookie file. A scan cut off by a Core restart or an abort never sets it, since an
> import or rescan clears it when it starts. Core's RPCs report no scan's end
> (`getwalletinfo` has only `scanning`, "current scanning details, or false if no scan
> is in progress", `lastprocessedblock` and, on Core 31.1 but not 26.0, `birthtime`,
> "The start time for blocks scanning"). Brian ruled STOP 1 (2026-10-21, verbatim):
> "Look in debug.log; time is usually recorded there. But also store time manually as
> in A". So at item 5 the run also takes the end of the wallet's last scan from
> Refugium's **scan record** (a file in Refugium's config folder, written at row E13:
> the time, the port, the wallet's name and the cookie file; no secret); an end
> within the last 24 hours sets "scanned" (§12.1 "The scan's end from earlier
> sessions"). The ruling's `debug.log` half was built and then ruled out (Brian
> 2026-10-21, "Never counts", below). MD23-5's "stores nothing" (§4.2.1, §10.3,
> §12.1) now excepts the scan record. The config folder and the record's form are
> ratified (Brian 2026-10-21 ratification batch, items 1 and 2). A Connect to another port or cookie
> file does not keep "scanned" (STOP 2, ratified: Brian 2026-10-21 ratification batch item 7). The offer's and the note's
> wording are ratified (Brian 2026-10-21 ratification batch item 8). Why: the forced rescan after every Connect took 74 to 76 s
> on signet in the walk and takes hours on mainnet, for a wallet whose scan had
> already ended; ruling (B)'s doubt rule and ruling S2's "automatic rescan on doubt"
> (no Rescan button) are replaced for "scanned" and step 6; the rest of ruling (B)
> (a Connect or such a reply ends whatever runs and clears steps 5 and 6's results)
> stands.
> Whole-diff r1 fold (C1 and I1, `design/agent-reports/whole-diff-rescan-offer.md`;
> Brian 2026-10-21, verbatim: "Bitcoin address/wallet scans have an opening and a
> closing line in debug.log", "Multiple users may scan simultaneously, so knowing when
> your scan starts and ended matters" and "Debug log may not be enough"): the scan's
> end comes from a hierarchy (§12.1 item 7, rows E13 and E37, "The scan's end from
> earlier sessions"). (1) Refugium's own scan: when an import or item 5c's rescan
> starts, the scan record's line for N becomes a *pending* line; only row E13 replaces
> it with the end, and row E13 now needs Core's RPC evidence: the calls returned
> without an error, each `rescanblockchain` pass's `stop_height` is a number at or past
> the `lastprocessedblock` height of the `getwalletinfo` after it, item 7's rule
> finished with its cookie read, and item 7's last `getwalletinfo` shows `scanning`
> false. Without that evidence the run gives Watching with the offer (row E37) and the
> pending line stays. While a pending line stands no end counts. Core refuses a second
> scan of one wallet ("Wallet is currently rescanning. Abort existing rescan or
> wait.", RPC_WALLET_ERROR, from `rescanblockchain` and `importdescriptors`, v26.0 and
> v31.1): row R8, never a finished scan. (2) A recorded end decides alone. (3) A
> wallet with no line in the scan record gets the offer. **Bitcoin Core's `debug.log`
> is never read.** Brian ruled the fold's provisional `debug.log` rule (2026-10-21,
> verbatim): "Never counts". It supersedes the `debug.log` half of his STOP 1 ruling
> ("Look in debug.log; time is usually recorded there. But also store time manually
> as in A"). Why: one completed pass in `debug.log` is Core's statement that the pass
> ended, not that the wallet is complete (Core widens a descriptor's range during a
> scan and does not scan again the blocks behind it: `MarkUnusedAddresses`, then
> `TopUp`, v26.0 and v31.1, which is mr's reason for item 7), and a rule that infers
> "found nothing" from log lines Core does not promise could fail open. The cost is
> an extra offer after a scan Refugium did not run, which is the safe direction.
> Whole-diff r2 fold (I1, `design/agent-reports/whole-diff-rescan-offer-r2.md`): N's
> pending line fails closed. Before an import or item 5c's rescan starts, and before
> "scanned" is cleared, Refugium writes the pending line and reads the file back. When
> the write fails, or the file read back does not hold N's pending line with no end of
> N, no scan starts and nothing changes: after "Rescan the chain", Watching with the
> offer and the refusal under it (row E38); before an import, **Scan record
> unwritable** with "Retry" (row E39). The refusal names the record file, the error
> and what to fix (wording ratified, Brian 2026-10-21 ratification batch item 3). Every write of the record holds an
> exclusive lock on `scan-records.lock` beside it, from its read to its read-back, so
> two Refugium processes cannot bring an old end back over a pending line
> (ratified, Brian 2026-10-21 ratification batch item 4). Why: a pending line that was never written left an earlier end
> live, so a scan cut off within 24 hours of that end read as recent, and amounts that
> can miss payments showed as complete (ruling 1 unmet).
> **Draft 24 erratum D24-E7** (written by the GUI build that fixes the signet walk's
> Nits; record `design/agent-reports/walk1-nits-build.md`; D24-E6 is the reconnect
> rescan erratum of the parallel branch `fix/rescan-offer`, PR 39; §6 "This round"): this
> round has no sidebar. Balance opens from Restore step 6's "Continue" at Watching,
> and Receive and Send open from Balance. Why: the plan's row `round_entry_points`
> built the round's screens with no sidebar (the stand-in sidebar is reached only by
> the test hooks), and the signet walk of 2026-10-21 (N-5) found §6's "The sidebar
> shows only the screens this round builds" describing a sidebar that does not exist.
> No behaviour changes.
> **Draft 24 erratum D24-E8** (ratified, Brian 2026-10-21: "N6,7 ratified"; written by the
> same build; FOLLOWUPS `walk1-nits-provisional`; §12.1 "Step 5, Check", the state
> "Checked, not every seat tied"): its text says "the last line of the first panel
> below says which and why" in place of "its last line above says which and why".
> Why: the state's text sits above the panels "What mr printed", and verify's panel,
> whose last line is the `verify: passed, but …` line meant, is the first of them; so
> "above" pointed the holder away from the line (the signet walk of 2026-10-21, N-6),
> and "its" named nothing on screen.
> D24-E8 amended (Brian 2026-10-21 ratification batch item 36; FOLLOWUPS
> `gui-d23-6-whole-diff-deferred-minors` M5 and `gui-d23-6-stop-1-spec-text`): the
> state's text is now "mr checked the card and the plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this setup, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks from your kit notes (step 4) and check again."
> It warns at step 5, before "Watch this setup", that Receive can refuse. Why: at mr
> 922027fe `api::address` refuses every seat that verify calls only filled, so a
> holder in this state could watch (a run that can take hours) and only then find
> that Receive gives no address, with nothing on step 5 saying so; adding the seat
> checks then means Check and "Watch this setup" again.
> **Draft 24 erratum D24-E9** (ratified, Brian 2026-10-21: "N6,7 ratified"; written by the
> same build; FOLLOWUPS `walk1-nits-provisional`; §4.2.1 jobs table, rows Check and Run):
> the Check's and the Run's lines, and the Run's waiting line of D24-E5, say
> "Restore's card, plates and seat checks" in place of "The card, plates and seat
> checks"; nothing else in them changes. Why: these lines are also shown beside
> Create's Mint and its consent ticks while the job runs (§8.3 journey row "presses
> Mint while a Restore run … is in progress"), where "the card" read as the card the
> holder is minting or has minted on that screen (the signet walk of 2026-10-21, N-7).
> Naming Restore is the style of the check-again text's "(Restore, step 5)" and of
> D24-E5's "open Restore, step 6". The Check's line is changed with the Run's because
> it holds the same words and is shown in the same places.
> **Draft 24 erratum D24-E10** (ratified, Brian 2026-10-21 ratification batch, items 10 to 26,
> with item 15's text changed (below); written by the GUI build "PR D: lock
> diagnostics" from Brian's words on PR 39's review Minors M1 and M4; FOLLOWUPS
> `pr-d-lock-diag-provisional`; record
> `design/agent-reports/pr-d-lock-diag-build.md`; §10.3 "This round", §12.1 "The
> pending line fails closed", "Two Refugium processes" and rows E38 and E39). Brian
> 2026-10-21, verbatim: "make error also state something like: note, network mounted
> folder doesn't support file lock (if we can tell that statement is true)" (M1) and
> "display lock status with the id of what instance owns the lock? can we tell if
> that instance is running?" (M4). (1) The lock file is no longer empty while a
> process holds the lock: that process writes `refugium lock holder 1` and the line
> `<pid>\t<start>\t<host>` (its process id, its start time as the OS gives it, or `-`
> when unknown, and this computer's name) and empties the file before it lets the
> lock go. On Windows the lock covers one byte at offset 2^62, past that text, not
> the whole file, so another process can read it. (2) A write that cannot take the
> lock tries again every 100 ms; once it has waited 3 seconds, step 6 shows under the
> run's own line who holds the lock and a **Cancel** button. On this computer it says
> whether that process still runs, by its process id and its start time together, so
> a process that reused the id does not count; on another computer it shows the name
> only and says Refugium cannot check; an empty or malformed lock file shows "unknown
> holder". Cancel ends the wait: before an import or item 5c's rescan, no scan starts
> and nothing changes, as rows E38 and E39 with their own text (below); at row E13's
> end, the end is not written, silently, as any end that cannot be written. (3) When
> taking the lock fails with an error, the refusal of rows E38 and E39 ends with a
> note, only when Refugium can tell it is true: the folder is on a network file
> system (Linux `statfs` NFS, SMB, CIFS, SMB2, AFS, Coda, NCP or Ceph; macOS `nfs`,
> `smbfs`, `afpfs` or `webdav`; Windows a network drive), or the lock error says the
> file system gives no lock (Unix `ENOLCK`, `EOPNOTSUPP` or `ENOTSUP`, Windows
> `ERROR_INVALID_FUNCTION` or `ERROR_NOT_SUPPORTED`, or any error of kind
> Unsupported). FUSE and 9p are never claimed. Every new text is ratified (Brian 2026-10-21 ratification batch;
> FOLLOWUPS `pr-d-lock-diag-provisional`). Why: PR 39's whole-diff r3 review found
> that a config folder on a file system that refuses the lock refuses every import
> and rescan with advice that cannot fix it (M1), and that a write waited for the
> lock with no limit, so a hung second Refugium hung this one's run with nothing on
> screen (M4); Brian asked for the note and the holder's identity and liveness.
> D24-E10 amended (Brian 2026-10-21 ratification batch item 15; PR 42's whole-diff r1 M1, FOLLOWUPS
> `pr-d-lock-diag-r1-deferred-minors`): when the lock file names a process on this
> computer that is no longer running, step 6 says "The lock file names Refugium
> process <pid> on this computer (<host>), which is no longer running, so another
> process holds the lock now." in place of "The lock is held by Refugium process
> <pid> on this computer (<host>), which is no longer running." Why: while the wait
> goes on the lock IS held, so the old text described a stale lock that is not
> there, and a holder could delete the lock file.
> **Draft 24 erratum D24-E11** (Brian 2026-10-21 ratification batch item 29; FOLLOWUPS
> `gui-d23-4-provisional-stops` STOP 3(ii), option B; §12.1 "Step 5, Check" and its
> journey rows): while Card strings holds no card line (it is empty or holds only
> blank lines) and no value of steps 2 to 4 is refused, Check is disabled with
> "Check waits for the card: type or paste its strings at step 2." in place of no
> text; nothing is sent. A refused value still disables Check with the first
> refusal's text (D23-4 STOP 3(ii), ratified in the same batch). Why: every other
> disabled Check says why ("Check waits for a synced node (Node: <state>).", whose
> style this text takes), and with no card the holder met a silent disabled button.
> **Draft 24 erratum D24-E12** (Brian 2026-10-21 ratification batch item 34; FOLLOWUPS
> `fix-d23-rulings-whole-diff-deferred-minors` M-1; §8.3 "Gating this round";
> amends D24-E3): in Guided, "Save as text file…" waits with "Switch to Advanced and
> tick the consent again to save this card." in place of "Tick the consent again to
> save this card.", which Advanced keeps. Why: Guided shows no consent tick, so after
> Advanced to Guided dropped a consent the card was minted under, D24-E3's text gave
> advice that could not be followed where it was shown (PR 30's whole-diff M-1).
> **Signet walk 2, PR 1 (Node, selectable text): errata D24-E13 to D24-E17 and
> D24-E30** (Brian 2026-10-21: the walk's 42 findings are all Important, fixed in three
> PRs in series; this is the first; record
> `design/agent-reports/walk2-pr1-spec-author.md`, brief
> `design/agent-reports/walk2-fix-spec-brief.md`; findings W-1, W-2, W-3, W-33, W-34
> and W-42 of `rw-d23-8-logs/signet-walk-live/findings.md`). Texts marked
> PROVISIONAL owed-to-brian are the author's recommendation, not yet ruled (FOLLOWUPS
> `walk2-fix-provisional`, items P-1 to P-5, P-18 and P-18b). W-12 (its overflow part) and
> W-32 were found fixed on bb763198 and need no erratum.
> D24-E13 (W-2, W-33; §4.2.1 "Screen 'Node'", its "Layout" and the signet challenge's
> paragraph): the Node screen's column has a set width, the same before and after a
> Connect, and every text wraps inside it; the signet challenge moves under "Show
> details". Why: the column took its width from its content, about 190 px in a
> 1890 px window before a Connect and the whole width after it (W-2, W-33).
> D24-E14 (W-33; §4.2.1 "Node not reachable" and the status bar's sentences after the
> node states table; §12.1 row E18): while the Node
> screen or Restore step 1 is shown the status bar shows the state's name only (both
> show the Node form; walk2 r1 I-2); on every other screen,
> every state that shows "Retry" shows its text and "Retry" there (Brian's ruling B of
> 2026-10-21 on the D23-8 fold's STOP 1, FOLLOWUPS `gui-d23-8-fold-stop-1-spec-text`,
> now written). Why: the Node screen (and Restore step 1, with the same form) shows the
> text and Retry itself, and the status bar repeated it at full width (W-33).
> D24-E15 (W-1; §4.2.1 checks table row 1, "Node not reachable" and its reasons, row
> R12): reason U1 splits into U1 (no cookie file) and U1a (a cookie file that cannot
> be read), each with its whole text and its own actions. Why: U1 named one cause,
> Bitcoin Core not running, and one action, Retry, which can never succeed while Core
> runs with another data directory (W-1).
> D24-E16 (W-3; §4.2.1 "Screen 'Node'", "Connected"): a Synced Connect on the Node
> screen says so and offers "Continue to <place>", focused. Why: a Connect that
> succeeded showed nothing new but the status bar's "Synced", and kept the focus on
> Connect (W-3).
> D24-E17 (W-34; §4.2.1 first paragraph, the Cookie file row, "Remembered cookie
> files", "Where this differs from plan A1"; §10.3 "This round"; §12.1 first paragraph): Refugium remembers every
> cookie-file path that gave Synced and tries them first. Why: Brian 2026-10-21, "We
> should remember all previously successful cookie paths"; each session began with a
> failed Connect at the default path (W-34).
> D24-E30 (W-42; §5.5 "Selectable text"; framework addendum §3, row "§5.5 keyboard
> operation"): values, state texts, notices, refusals and mr's panel text are
> selectable, one Tab stop per block, each keeping its value through a middle-click
> (walk2 r1 C-1), with pages still panning on a drag (walk2 r1 I-1, PROVISIONAL P-18b). Why: Brian 2026-10-21, "text on screen must be
> selectable for copy and paste" (W-42), with walk 1 I-1's limit of one Tab stop per
> block.
> **Walk-2 PR 1's open points: erratum D24-E32** (PROVISIONAL owed-to-brian, every
> item: decided by an Opus agent under Brian's autonomy grant through walk-2 PR 3,
> 2026-10-21, and not yet ruled by Brian; FOLLOWUPS `walk2-fix-provisional`, OP-1 to
> OP-20; record `design/agent-reports/walk2-pr1-plan-decide.md`; the points are the
> plan's, `design/PLAN_walk2_pr1.md` "Open points"). Each item takes, in this order,
> what the app's screens already do, what fails closed, and the smaller build. §4.2.1
> and §5.5 carry each item where it applies, marked [D24-E32 (n)].
> D24-E32 (1) (OP-1; review r1 M-2): when the start-up try ends while the Node screen
> is shown, the place "Continue to <place>" opens stays the one recorded when the Node
> screen opened. Why: the Node screen did not open again, and a reset would send a
> holder who came from Create or Restore to the start screen.
> (2) (OP-2; review r2 M-3): the focus moves to "Continue to <place>" only when the
> Node screen is shown as the Connect gives Synced; after the holder has left it, no
> focus moves, then or later. Why: a move on the screen the holder went to takes the
> focus from under them, and while Synced no screen offers the Node screen's opener,
> so a deferred move would rarely land.
> (3) (OP-3; review r1 M-3): `cookie-paths`' lines. Refugium ends each line it writes,
> the last included, with `\n`. Reading, a line ends at `\n` and a `\r` just before it
> is dropped; the last line counts with or without `\n`; a blank line, a line holding
> a `\r` and a line equal to an earlier one are skipped; a file that is not valid
> UTF-8 is a file that cannot be read. A line break in a path is `\n` or `\r`. Why:
> Rust's `str::lines` reads so (the smaller build), a file saved from a Windows editor
> still reads, and a skipped line costs at most a remembered path.
> (4) (OP-4; review r2 M-4): the Connected line's check mark is the app's own,
> `M5 12l5 5 9-10` (`WizIcons.check`, drawn by the Create rail's done steps), 14 px,
> stroke `ice`, placed as an amber notice's icon (`ActionNotice`: 2 px down, the text
> 20 px to its right); the text is Plex Sans, `body-size`, `text`. Why: the app
> already draws its check mark with that path (r2's `M5 12.5 L10 17.5 L19 7` would be
> a second one), and the line takes the place of the state's text, which every other
> state shows as an amber notice of `body-size`.
> (5) (OP-5; review r2 M-1, its fix text): the status bar's block is outside the page:
> focusing it does not scroll the page. Why: the page would scroll toward a block
> that is not in it.
> (6) (OP-6; review r1 N-3): a focused block shows the text cursor as Slint draws it;
> nothing hides it (no code). Why: the cursor marks where Shift and the arrow keys
> start a selection, which a read-only `TextInput` still makes (`i-slint-core` 1.18.1
> `items/text.rs` L1033-1043 move the cursor with no read-only check).
> (7) to (18) (OP-7 to OP-18; the round screens' texts §5.5 left to Brian): one rule,
> written in §5.5. A text is a block when it holds this setup's, this node's or this
> session's own value or result; a text of a fixed kind (§5.5 lists them) is not, nor
> is a line redrawn from the clock; consecutive lines of one list that share one look
> are one block, and each amber notice is its own block with its icon. Why: the holder
> copies values and results, not the screen's own wording; a reason under a disabled
> control is already that control's spoken description; a line redrawn every second
> loses a selection at each redraw; a list joined into one block is one Tab stop
> (walk 1 I-1, review r1's design concern), and an amber notice keeps its icon by
> staying whole. Each text's answer:
> (7) a list of amber notices (refusals, leads, a panel's top lines, Receive's amber
> block, Send's result lines): one block per notice.
> (8) a reason under a disabled button or choice: not a block.
> (9) the running job's or an mr call's line, wherever it shows: not a block (a hint,
> as on the Node form).
> (10) legend lines (under each panel; Create step 3's path legend): not blocks.
> (11) preset descriptions, the letter hint, Create step 5's mk1 note and Receive's
> "Shown until …": not blocks.
> (12) Balance's read line and Core line, and Send's saved lines (one block): blocks;
> the elapsed-time lines (Balance, Restore step 6, Send): not blocks.
> (13) Restore step 6's state name: not a block (a state's name, as the status bar's).
> (14) Create step 5's plate-plan tokens, kit lines and checklist lines: one block per
> list; Create step 2's participant token (its row's label, beside the role choices)
> and letter table (the same for every setup): not blocks.
> (15) Balance: each label under a title line is one block (the title line is not a block), and its "Confirmed: <amount>" and
> "Unconfirmed: <amount>" are one block, on one line as today, three spaces between
> them; Send's From list (tick boxes labelled "<title line>: <sum>", mr's label beneath) holds control labels,
> not blocks. That is one Tab stop per label and one per row's sums; rows with no funds stay
> under their fold.
> (16) the save dialog's replace question and the close question: not blocks (the
> path the replace question names is in the dialog's own field).
> (17) the status bar's network band and its tagline: not blocks.
> (18) Create step 3's waiting path line and Send's "No refuge has confirmed funds
> yet.": not blocks (waiting texts).
> (19) (OP-19): the line "Network: signet" has a note's look (Plex Sans, `body-min`,
> `text-muted`); the first-run line is body text (Plex Sans, `body-size`, `text`),
> with no icon and not amber; the heading "Cookie files that worked before:" has a
> field label's look (Plex Sans, `body-min`, `text-muted`) and is not a block. Why:
> amber is only for what needs the holder to act, and the state's text under Connect,
> amber, carries U1's actions; the other two take the form's notes' and labels' looks.
> (20) (OP-20; review r1 N-4): a remembered path's row is the path on its own line, as
> wide as the column, then "Use this file" and "Forget" under it, from the column's
> left edge. Why: beside the path, a wrapping path is measured at the row's width
> (`shell.slint`'s `Footer` comment), and §4.2.1 "Layout" wraps every text inside the
> column.
> **Build impact (walk-2 PR 1)**, one FOLLOWUPS line each (`walk2-pr1-build-impact`,
> status `owed-to-build`):
> 1. D24-E13: the Node form's column width, wrapping and order (`ui/round/node.slint`
>    `NodeForm`, `NodeScreen`; Restore step 1 embeds the same form).
> 2. D24-E13: the "Network: signet" line and the signet challenge under the Node
>    screen's "Show details".
> 3. D24-E14: the status bar shows only the state's name while the Node screen or
>    Restore step 1 is shown (`ui/shell.slint` `Footer`) [walk2 r1 I-2].
> 4. D24-E15: reasons U1 and U1a, their whole texts, at check 1 and row R12
>    (`refugium-node`: `Failure::CookieUnreadable`, `Reason`, `checks.rs`, `http.rs`,
>    `job.rs`, `fake.rs`), with the existing U1 text pins updated.
> 5. D24-E16: the Connected line, "Continue to <place>" and its focus, and Restore
>    step 1's Connected line without the button.
> 6. D24-E17: the `cookie-paths` file (read, remember on Synced, forget), the Cookie
>    file default's new order, the Node screen's list and the first-run line; tests
>    point the config folder away from the real one, as the scan record's tests do.
> 7. D24-E30: selectable values, state texts, notices and refusals on every round
>    screen, one Tab stop per block, the page keeping a focused block in view, and the
>    wheel and Tab unchanged over a block (framework addendum §3 row "§5.5 keyboard
>    operation"); each block keeping its text's font, size, colour and icon; a table in
>    the build's test of every round screen's selectable blocks by name, with the
>    keyboard-traversal test counting them as Tab stops [walk2 r1 I-3]; pages keep
>    `mouse-drag-pan-enabled` at its default, with test rows
>    `selectable_text_quick_drag_pans` (on a page that scrolls, a quick press-and-drag
>    over a block moves `content-y` and leaves anchor equal to cursor) and
>    `selectable_text_held_drag_selects` (a press held 600 ms, then dragged, leaves
>    `content-y` unchanged and anchor different from cursor) [walk2 r1 I-1].
> 8. D24-E30: every selectable block, `SelectableText` and `PanelLines` included, keeps
>    its value through a middle-click and shows each new value [walk2 r1 C-1].
>    Test row `selectable_text_middle_click_keeps_value`: the testing backend ignores
>    the selection clipboard (`i-slint-backend-testing` `testing_backend.rs` L238-250),
>    so the test installs its own platform, whose selection clipboard holds `EVIL`, in
>    its own binary. It runs once for each component in `ui/` that holds a selectable
>    block's read-only `TextInput` (`SelectableText`, `PanelLines`, and each component
>    the look rule adds, such as the amber notice). For each one, it middle-clicks an
>    instance showing `bc1qREALADDRESS` and expects `bc1qREALADDRESS`. It then sets the
>    value to `bc1qNEWVALUE` and expects `bc1qNEWVALUE`. The test lists those
>    components by name. A second assertion fails when any `.slint` file under `ui/` (`widgets.slint`,
>    `shell.slint`, `round/`, `wizard/`, `dashboard/` and the rest) holds a `read-only: true` `TextInput` outside the listed
>    components, other than `PanelRow`'s disabled band.
> **Signet walk 2, PR 2 (Create look and flow): errata D24-E18, D24-E19, D24-E21 to
> D24-E24 and D24-E25's first-word checks** (the second of the three PRs in series,
> Brian 2026-10-21; record `design/agent-reports/walk2-pr2-spec-author.md`, brief
> `design/agent-reports/walk2-fix-spec-brief.md`; findings W-4, W-5, W-7 to W-11, W-13,
> W-15 to W-20, W-22, W-23, W-27, W-28 and W-35 to W-37). Texts marked PROVISIONAL
> owed-to-brian are the author's recommendation, not yet ruled (FOLLOWUPS
> `walk2-fix-provisional`, items P-6 to P-13, P-8b, P-18c, P-19 and P-21). W-14 and the choice
> of the heir's deadline (W-31) are design questions and are not written. The look is the
> approved concept's (Brian 2026-10-04; canvas
> https://claude.ai/artifact/QxUR3e8JftLsjoyyL2pE74, `project/Create.dc.html` and
> `People.dc.html`), departing from it only where §5.1, §5.2 and §5.5 set a floor.
> D24-E18 (W-37; §8.3 "Numerals", §12.1): the rail discs and a new step kicker show Roman
> numerals, as D12 has said since 2026-10-06. Why: the round's Create and Restore drew
> Arabic numbers in the discs and no kicker, contrary to D12 (W-37).
> D24-E19 (W-36, W-11, W-18; §5.1 `text-muted`, §5.2 "Type roles"): one type scale for
> every round screen, from the concept; Plex Mono only for values. Why: the round screens
> used 20 px headings, no kicker or intro, and Plex Mono for names, roles and states
> (`rw-d23-8-logs/signet-walk-live/font-history-recon.md`; W-36).
> D24-E21 (W-19, W-23, W-28; §8.3 "Each step's page", "The action bar", "The rail"):
> each step page has a kicker, a title and an intro; a bar outside the page's scroll
> always shows Back and Continue (or Mint) with Continue's reason; the rail says that steps
> can be revisited and shows each step's status. Why: Continue sat below the fold with no
> scroll bar (W-19), there was no Back (W-23), and a change that cleared step 3's keys
> showed nowhere but step 3 (W-28).
> D24-E22 (W-4, W-5, W-35; §8.3 "Step 1's cards"): the presets are the concept's cards,
> radio buttons with a frame at rest, under an intro that says one setup has one shape.
> Why: the presets read as plain text until clicked (W-4, W-35), and nothing said how many
> to pick (W-5).
> D24-E23 (W-7 to W-11, W-13, W-15 to W-18, W-28; §8.3 "Step 2's page", the step table's
> row 2, "Key fields after a change", the journey rows): step 2 opens with the setup at a
> glance and one Creator row; seats are named by role; each seat picks its seed among the
> letters the kits hold, so no letter is typed; Continue waits until one row is the
> Creator, every row but an Executor's ticks a seed, every kit letter fills a seat and no
> heir keeps seeds that spend at any time. Why: walk 2 found every one
> of these missing or confusing (W-7 to W-18), and a typed letter that disagreed with the
> ticks was refused only at Mint (W-16, W-25).
> D24-E24 (W-10, W-20, W-22; §8.3 "The path for each seat", "Other Refugium cards", the
> step table's rows 2 and 3, "Gating this round"): step 3 names each seat, shows its path
> and how a key record looks, and holds the other-cards tick, explained and moved from
> step 2. Why: the tick came before any key existed and never said what it meant (W-10,
> W-20); step 3 never said what a key record is (W-22).
> D24-E25, first-word checks only (W-27; §8.3 "First-word checks", "Gating this round"):
> Mint waits for one tick per seat letter, "its first word is between … and …". Why: a
> letter that is not the seed's mints a card nothing online can catch (W-27); the summary
> before Mint (W-24) and the heir's opening in it (W-31) are the next PR's.
> **Walk-2 PR 2's open points: erratum D24-E33** (PROVISIONAL owed-to-brian, every
> item: decided by an Opus agent under Brian's autonomy grant through walk-2 PR 3,
> 2026-10-21, and not yet ruled by Brian; FOLLOWUPS `walk2-fix-provisional`, PR 2's
> OP-1 to OP-17; record `design/agent-reports/walk2-pr2-plan-decide.md`; the points are
> the plan's, `design/PLAN_walk2_pr2.md` "Open points"; item (18) is the plan review r1
> fold's, FOLLOWUPS line R1-1 [PR 2], record `design/agent-reports/walk2-pr2-plan-r1-fold.md`;
> item (19) is build STOP 2's, FOLLOWUPS line STOP2-1 [PR 2], record
> `design/agent-reports/walk2-pr2-stop-2-ruling.md`). Each item takes, in this order,
> what the approved concept canvas or the app's screens already do, what fails closed,
> and the smaller build. §5.2, §8.3 and §12.1 carry each item where it applies, marked
> [D24-E33 (n)].
> D24-E33 (1) (OP-1): the status bar's state name is Plex Sans 14 px, weight 500, `text`
> on this round's screens; the stand-in shell's status bar (the dashboard and the
> stand-in wizard, whose label is the profile's, not a node state) keeps its look. Why:
> §5.2 binds this round's screens, and the stand-in's eight golden sets stay as they are.
> (2) (OP-2): an amber notice keeps the size it has: a state's or a result's text (the
> running job's text, the Minted text, an interrupted result, an amber result line) at
> `body-size` (15 px); every other amber notice (a refusal, a lead line, a panel's top
> line, Minted's seat lines, a key field's Cleared text) at `body-min` (14 px). Step 2's
> gate notices and the cleared-keys notice are 14 px. "Notices" in §5.2's body row are notices that are not amber (the Connected
> line, §4.2.1). Why: the concept's one amber notice (`Seeds.dc.html`) is 13 px, which
> §5.2's minimum makes 14; the app's screens already size them so; §5.5 [D24-E30] keeps
> a block's size; no component changes.
> (3) (OP-3): Restore step 2's "Card strings" field is a field that takes a value: its
> text is Plex Mono 14 px, as every round field's; "card strings 15 px" is card strings
> shown as a value (Create step 4's). Why: the field is the app's one field component
> (`GuardedField`, 14 px today), and the concept's template field is 14 px Plex Mono.
> (4) (OP-4): the rail's step titles (Plex Sans 14 px, weight 600 on the current step and
> 400 otherwise, `text`, `text-muted` when locked) and disc numerals (Cinzel 700, 12 px)
> keep their look. Why: the concept's rail has the same sizes and faces (14 px titles,
> Cinzel 700 12 px discs), and the rail's parts are shared with the stand-in wizard,
> whose goldens stay.
> (5) (OP-5): "line height ×1.55" (the intro) and "×1.5" (a card's blurb) are CSS's,
> relative to the font size: lines 23.25 px apart at 15 px and 21 px apart at 14 px,
> which is Slint's `line-height-factor` 1.55 / 1.3 and 1.5 / 1.3 for Plex Sans (whose
> natural line height is 1.3 em; Slint's factor multiplies it, `i-slint-compiler` 1.18.1
> `builtin_elements.rs` L1100-1117). Why: the concept is an HTML canvas.
> (6) (OP-6): on Restore's step pages, which have no intro, 26 px stand under the page
> title. Why: the concept puts its 26 px after the head (its `main`'s `gap`), whatever
> the head's last line.
> (7) (OP-7): a preset card's spoken description is its blurb, each path line, the heir-1
> line where the card shows it and mr's description, in that order, joined by line
> breaks (`\n`). Why: the order the card shows them; the app already joins a gate's lines
> with `\n` for a control's description.
> (8) (OP-8; review r1 M-4): an heir whose mode names a row that is no longer an Executor
> (it took another role, or was removed) keeps that mode: no mode pill is chosen and no
> mode line shows; if that row takes the Executor role again, its pill is chosen again.
> Step 2's gate does not wait for it: step 3's path call sends `executor:` naming no
> helper, which mr refuses ("mr: `--heir-card` value 1: the executor names no helper
> role and no executor role without letters (the run declares no helper role and no executor role without letters)", run at mr 93643997), so step 3 shows "Correct
> what mr names before the paths can be shown." until a mode is picked. Why: the app
> already keeps the mode and chooses no pill; it fails closed; falling back to Sealed
> would pick a mode the holder did not choose.
> (9) (OP-9; review r1 M-5): Guided's disabled-letter reasons stand under the seat block
> one line per disabled letter, in letter order; a letter that several seats chose (kept
> from Advanced) names the first of them in seat order. Why: each line answers one pill,
> which speaks the same line; the first seat is the one the holder meets first.
> (10) (OP-10; review r2 M-3): only a step 1 change that clears a key field holding text
> replaces a step 2 cleared-keys notice with the step 1 text; a step 1 change that clears
> none leaves the notice as it is. Why: the step 1 text says step 1 cleared every key
> record, which a change that cleared none did not; the notice's own first sentence
> starts it only on such a change.
> (11) (OP-11; review r1 M-3, its fix text): "Other Refugium cards" (title, text, tick)
> stands last on step 3 whatever the path line shows: the paths, the wait for the node,
> or another result. Why: Mint waits for the tick, so it is answerable in every state,
> as it was at step 2.
> (12) (OP-12): a seat block's Path line is "Path:" in the field label role, not a
> block, then, 8 px to its right on the same line, the path alone as the selectable
> block, Plex Mono 14 px `text`. Why: a block is one read-only text input with one face
> (§5.5), §5.2 keeps Plex Mono for values, and a label is not a block.
> (13) (OP-13): the glance card's columns are the concept's seat table's: "Seed" 64 px
> wide; "Seat", "Spends" and "Held by" share the rest of the card's inside, less 16 px
> between each two columns, as 2 : 1.4 : 2; each cell wraps in its column. Why: §8.3
> takes the headers "as the concept's seat table" (`People.dc.html`: `64px
> minmax(0, 2fr) minmax(0, 1.4fr) minmax(0, 2fr)`, gap 16 px), whose letter column is
> the seed's.
> (14) (OP-14): pills that do not fit one line (step 2's role pills, an heir's mode pills,
> a seat block's seed pills, step 1's slot-table pills) wrap onto further lines,
> left-aligned, 8 px apart along a line and between lines. Why: the letter ticks already
> wrap (walk 1 N-8), every screen fits the minimum window, and Slint 1.18.1's
> `FlexboxLayout` wraps (it builds in `mr-gui`, checked).
> (15) (OP-15): "What mr printed" (the panel's title) is a section title, Cinzel 19 px,
> on every screen that shows the panel, Balance, Receive and Send included. Why: §5.2's
> table names it, and one component (`MrPanel`) draws it everywhere.
> (16) (OP-16): pressing a seat's chosen seed pill again does nothing: the seat keeps its
> seed, and it is no change (no key field clears, a Minted card stays). Why: the pills
> are one-of-N choices (framework addendum §3), where the chosen one stays chosen; an
> unchoose would clear a key record without asking.
> (17) (OP-17): Create step 5's "<token>: <name>" block is Plex Sans 14 px, 400, `text`.
> Why: §5.2 keeps Plex Mono off names and roles, and Refugium writes these lines (a
> role's token and a typed name), not mr; the block keeps its size (§5.5 [D24-E30]).
> (18) (R1-1): a tick's check mark (the "✓" a ticked box draws) keeps its look, Plex Sans
> 14 px, 400, `on-frost` on the `ice` box. Why: it is the box's mark, not a text of §5.2's
> table, and the smaller build keeps it.
> (19) (STOP2-1): in mr's text shown in Plex Mono (the panel "What mr printed", its
> selectable block and its "Copy all", §4.1.1), "Δ" (U+0394) is shown, and copied, as
> "∆" (U+2206), which IBM Plex Mono draws with the same glyph; no other character
> changes. mr 922027fe prints it in Create's preset line "Δ = 65,536 blocks ≈ 409.6 days
> at 9 minutes per block, from the preset". Why: no IBM Plex Mono release maps U+0394
> (the shipped 2.3, and 2.005 of `@ibm/plex-mono` 2.5.0, checked 2026-10-22), so the
> line needs a face the app does not ship, which G-18 forbids and a host without one
> draws as a missing glyph; a Plex Mono with U+0394 added is a modified font, which
> the OFL's reserved name "Plex" makes rename (a G-3 change); drawing mr's text in
> Plex Sans breaks §5.2's Plex Mono for it.
> **Build impact (walk-2 PR 2)**, one FOLLOWUPS line each (`walk2-pr2-build-impact`,
> status `owed-to-build`):
> 1. D24-E18: Roman numerals in Create's and Restore's rail discs, and each step page's
>    kicker with its spoken form.
> 2. D24-E19: the type roles on every round screen and the status bar; `#8FA8C8` for the
>    kicker on the page's ground; the Name field and Sign in with's value in Plex Sans.
> 3. D24-E21: Create's step titles and intros, the action bar (Back, Continue or Mint, the
>    reason), the old in-page Continue buttons gone, the rail's note and step statuses.
> 4. D24-E22: step 1's preset cards, their grid, the detail switch's pill group, framed
>    slot-table pills.
> 5. D24-E23: step 2's glance card and its Copy, the first Creator row, row titles, framed
>    role and mode pills, the quiet Remove, the letter help and "Show the letter table",
>    Executor rows without ticks, the heir card mode lines, the seat pickers (the letter
>    field and its refusal gone), seat names, step 2's gate and its texts, the cleared-keys
>    notice.
> 6. D24-E24: step 3's seat blocks with their paths, the key-record text, "Other Refugium
>    cards" and its tick, the path call always attesting, Mint's other-cards wait.
> 7. D24-E25: step 4's first-word ticks, kept per letter, and Mint's wait for them.
> **Signet walk 2, PR 3 (plain summaries): errata D24-E20, D24-E25's summary and D24-E26 to
> D24-E29** (the third of the PRs in series, Brian 2026-10-21; W-38's D24-E31 is the last,
> separate PR; record `design/agent-reports/walk2-pr3-spec-author.md`, brief
> `design/agent-reports/walk2-fix-spec-brief.md`; findings W-6, W-21, W-24 to W-26, W-29,
> W-30, the showing part of W-31, and W-39 to W-41). Texts marked PROVISIONAL owed-to-brian
> are the author's recommendation, not yet ruled (FOLLOWUPS `walk2-fix-provisional`, items
> P-7b, P-14 to P-17, P-18d, P-20 and P-22 to P-24; P-24 from review r1's fold,
> `design/agent-reports/walk2-pr3-spec-r1-fold.md`). W-14 and the choice of the heir's deadline
> (W-31) are design questions and are not written. The look is the approved concept's
> (canvas `project/Plates.dc.html` for step 5), departing from it only where §5.1, §5.2 and
> §5.5 set a floor or Slint 1.18.1 has no means.
> D24-E20 (W-6, W-21, W-26, W-41; §8's first paragraph, §4.1.1 "Showing an `Outcome`", §8.3
> "Step 1's cards", "The path for each seat", "What step 4 shows from the `Outcome`"):
> Create's screens may add a plain summary built from the holder's inputs, the minted card's
> fields, the library's wording and mr's lines of the fixed forms §8.3 names, never in place of
> mr's text, which stays complete one press away under "Show details". Why: steps 1, 3 and 4
> showed mr's text as their main content, which the holder could not read as an answer (W-6,
> W-21, W-26).
> D24-E25, the summary before Mint (W-24 and the showing part of W-31; §8.3 "The summary
> before Mint", "First-word checks"): step 4 shows "What Mint makes" before Mint. Why: Mint
> was pressed with nothing on step 4 saying what it would make (W-24), and the heir's opening
> showed nowhere after step 1 (W-31).
> D24-E26 (W-25; §8.3 "What step 4 shows from the `Outcome`", code 1): a refused Mint leads
> with a plain line naming the step to correct. Why: a refusal showed only mr's line, with role
> tokens and seat numbers the holder never typed (W-25).
> D24-E27 (W-26, W-29, W-30, W-39, W-40 and the showing part of W-31; §8.3 "What step 4 shows
> from the `Outcome`", Minted; "Minted's seat lines"): Minted shows "Card minted", who can
> spend when, a to-do list in place of the amber seat lines, "Keep a copy", and mr's text under
> "Show details" with a placeholder legend; the save dialog starts at
> `kit-notes-<set id>.txt`. Why: Minted showed mr's whole printout, with every seat's line in
> amber as if something had failed (W-26, W-29, W-30); what the saved file holds and where to
> keep it went unsaid (W-39); every save proposed the same name (W-40).
> D24-E28 (W-41; §8.3 "What step 5 shows", "The action bar", "Tokens, not names"; §5.2): step 5
> shows one card per kit with its plates as tiles and a count, its notes behind a disclosure,
> and "Save as text file…" in the bar. Why: step 5 was mr's kit lines verbatim, about a hundred
> lines with no answer to "what does each person get" (W-41).
> D24-E29 (W-21, W-39; §4.1.1 "Where mr names a flag"): on Create the legend lines name the
> fields and kit notes that exist there. Why: "`--keys` is the field Plates and key records."
> named a field Create does not have (W-21, W-39).
> **Walk-2 PR 3's open points: erratum D24-E34** (PROVISIONAL owed-to-brian, every
> item: decided by an Opus agent under Brian's autonomy grant through walk-2 PR 3,
> 2026-10-21, and not yet ruled by Brian; FOLLOWUPS `walk2-fix-provisional`, PR 3's
> OP-1 to OP-9; record `design/agent-reports/walk2-pr3-plan-decide.md`; the points are
> the plan's, `design/PLAN_walk2_pr3.md` "Open points"). Each item takes, in this order,
> what the approved concept canvas (`project/Plates.dc.html` for step 5) or the app's
> screens already do, what fails closed, and the smaller build. §8.3 carries each item
> where it applies, marked [D24-E34 (n)].
> D24-E34 (1) (OP-1; spec review r2 N-1, closed by it): step 1's heir-1 wait line is shown
> as written between its outer quotes, `<W>` filled, with its inner double quotes and its
> backticks; "(§5.4)", this spec's cross-reference, leaves the shown text and stands after
> it. With `<W>` "409 days" it reads: Heir 1's wait is 65,535 blocks (`older(65535)`):
> "409 days" as Refugium writes it, rounded down, and "about 410 days" as mr writes it; at 9
> minutes per block it is 409.6 days. Why: the app shows the backticks of every text this
> spec quotes with them (Create's legend lines, the refusal lead of row 4); the inner
> quotes set apart the two ways one wait is written; the holder has no §5.4.
> (2) (OP-2): the card tile's mark is "◊" (U+25CA, LOZENGE), Cinzel 700, 20 px. Why: the
> concept's mark, U+25C8 (white diamond containing black small diamond), is in no shipped
> face (both Cinzel and all five IBM Plex files lack it, measured), and G-18 forbids a
> fallback face; "◊" is the concept's diamond in the face §8.3 gives (Cinzel 700 maps it, as
> every shipped face does, measured).
> (3) (OP-3): in a sealed kit the bag (the card tile, then the key tiles, in mr's order,
> under "SEALED") stands first in the row of tiles, and the kit's seed tiles follow it, in
> mr's order, their tops level with the tops of the tiles in the bag. Why: the concept
> draws a sealed heir kit's card first and its seed after it (`heirKit`: the sealed mr1
> plate, then the ms1 plate) with every tile on one line; the bag is one outline, so the
> card and key tiles stand together, and the card leads as in mr's order.
> (4) (OP-4): a kit card is a group (accessible role `groupbox`) with its title as its
> label and its description the role line, the bag's tag ("SEALED") or the no-card line,
> and the count line, in that order, joined by line breaks (`\n`); it is no Tab stop (its
> Tab stops are its "Show this kit's notes" and, open, its notes block); a plain "Kit"
> card is labelled "Kit" with no description. Why: [D24-E33 (7)] joins a preset card's
> description by line breaks; the card holds a button and a block, so it is a group, not a
> text leaf; a summary that is no control takes no Tab stop (§5.5).
> (5) (OP-5): in "What Mint makes", the Seat, Seed and Held by cells (with "not chosen" and
> "nobody yet") and the Key record cells "not yet" and "mk1 plate" have the glance card's
> cell look: Plex Sans 14 px, 400, `text`. Why: §8.3 gives the card the glance card's look,
> and the app draws every glance cell so (`GlanceCard`); only the fingerprint (a value) and
> "entered (mr reads it at Mint)" (a hint) have a role of their own.
> (6) (OP-6): an heir whose mode is Executor naming no row at all (`HeirCard::Executor(None)`)
> shows "<row title>'s Refugium plate: no way of keeping it is chosen (step 2)", as a mode naming a
> row that is no longer an Executor. Why: both send `executor:` naming no helper, which mr
> refuses at step 3 [D24-E33 (8)], so no way of keeping the card is chosen; any other
> line would name a mode mr will not mint.
> (7) (OP-7): a Minted seat line beginning `seat <j>: letter <L> typed, not checked against
> a seed` whose <j> is no seat of this setup, or whose <L> no kit of step 2 holds, is shown
> as the line itself, verbatim. Why: it fails closed: the to-do then says exactly what mr
> printed, where a check line would name no seat or no holder.
> (8) (OP-8): the "SEALED" tag is Plex Sans (`body`), 12 px, weight 600, letter spacing
> 0.72 px, `heir`. Why: §5.2 keeps Plex Mono for values and mr's verbatim text, never a
> label; §8.3 gives the tag the values of step 1's "Selected" chip, which the app draws in
> Plex Sans; the concept's Plex Mono tag (8 px) is already departed from in size and
> weight.
> (9) (OP-9): "the page is shown from its top" is where a step opens: the step's first
> line at the top of the page's view (the page's own top on a wide window; on a narrow one
> the stacked rail above it is scrolled out of view). Why: the app opens every step so
> (`CreateScreen`'s `to-step-top()`, walk 1 N-1), and on a narrow window the page's own
> top would put the rail, not the Minted section, in view.
> **Build impact (walk-2 PR 3)**, one FOLLOWUPS line each (`walk2-pr3-build-impact`,
> status `owed-to-build`):
> 1. D24-E20: the "Show details" disclosures of Create steps 1, 3, 4 and 5, each closed when
>    Refugium starts and keeping its state for the session; every panel "What mr printed" of
>    steps 3 and 4 inside one, with its legend lines.
> 2. D24-E20 (W-6): step 1's cards without mr's description (their spoken description too);
>    step 1's "Show details" with mr's names and descriptions and the heir-1 wait sentence.
> 3. D24-E20 (W-21): step 3's path call panel, every line it printed, under "Show details" in
>    place of mr's line under its heading; "Path: see Show details" for a seat mr's line gives
>    no path for; step 3's other results without step 4's lead.
> 4. D24-E25: step 4's "What Mint makes" with its Copy, before Mint and not while a card is
>    Minted; the first-word checks under it (after the Minted section once a card is Minted).
> 5. D24-E26: a refused Mint's lead, "mr refused to mint this Refugium." and the five rows'
>    texts, and "Correct it at step <n>, then press Mint again.", on a first Mint and on a
>    re-Mint.
> 6. D24-E27: the Minted section in its order (headline, set line, values, "Who can spend,
>    and when", the to-do list in place of the amber seat lines and the Minted text,
>    warnings without the set-end line, "Keep a copy", "Show details" with the placeholder
>    legend), shown from the page's top when a Mint gives Minted.
> 7. D24-E27: the save dialog's `kit-notes-<set id>.txt` and the "Saved to <path>." line.
> 8. D24-E28: step 5's kit cards (title, role and token, tiles, the bag's outline and tag,
>    the executor line, the count line, "Show this kit's notes"), the plate total, the mk1
>    note, the closing checklist and mr's other lines behind disclosures, the end note, Save
>    in step 5's bar; the "<token>: <name>" lines gone.
> 9. D24-E29: Create's legend lines, before Minted and on Minted.
> 10. D24-E25, D24-E27 (review r1 I-1, I-3): "What Mint makes"'s Key record column read from
>     `KeyField::record()` (fingerprint, "mk1 plate", "entered (mr reads it at Mint)" or "not
>     yet"); step 4's order before Minted (intro, "What Mint makes", first-word checks, node,
>     working and job lines, consents and Guided consent text, then a code 1 or 2 result) and
>     on Minted (the Minted section first, then the same parts, then "This Mint was refused").
> 11. D24-E27 (review r1 I-2): the Mint request's tip (`height`, `time`) kept with the
>     Minted card, read by the set line and "Who can spend, and when"; a refused re-Mint
>     changes neither, nor the to-do list, "Keep a copy" or "Saved to".
> 12. D24-E28 (review r2 I-1): a kit card's plate count beside its title and its count line
>     in the singular when the kit holds one plate ("1 plate", "1 plate: "); the no-card line
>     and that plate count not selectable blocks.
> **Plane wordings: erratum D24-E37** (Brian 2026-11-17, plane-vocabulary walk; coordinator
> `status/plane-vocabulary-walk.md` L95-108). D24-E37: (1) holder texts say refuge where they said
> shape (§8.3 steps 1 and 2, the glance card, step 1's bar reason; §12.2 the Receive trailer); (2) holder
> texts no longer say member: a Balance or Send row is an epoch of a refuge, and mr's member (0, 0)
> is "this refuge's Origin epoch" (§12.2, §12.3); (3) restarting a wait is "refresh", never "move" (§8.3
> heir 1's note; S4 §S4-5 and the short-wait warning); (4) D12's visual exception is withdrawn: the
> rail disc and the step kicker show Arabic numerals ("CREATE A REFUGIUM · STEP 2 OF 9", "OPEN A REFUGIUM FROM ITS PLATES · STEP 2 OF 6", "CREATE A REFUGIUM · STEP 2 OF 10"), and
> Roman numerals mean epochs only (D9); this replaces D24-E18's Roman discs and kickers. Why: one word
> for each thing a holder sees, and a step number that never reads as an epoch.
> **GUI title line: erratum D24-E38** (Brian 2026-11-17, S-B; `agent-reports/architect-title-line-texts.md`). Balance rows and Send's From items show a title line, "<REFUGE> · <epoch>": <REFUGE> the refuge's name from the setup's kit notes, else its shape in words (lead path "Owner" or "<m>-of-<n>", its longest wait ", wait <N days>"; then each "<m>-of-<n>", each "a path with no key", and last its one-key paths, "heir or emergency key" / "<two> heirs or emergency keys" ("heir" / "<two> heirs" for a preset-made setup, whose one-key paths are heirs', PM-1)), a later equal one numbered " 2", " 3"; in capitals; <epoch> as §5.4 writes it. Spoken "<Refuge>, <epoch's accessible name>". mr's label stays beneath, smaller.
> **GUI holder words: erratum D24-E36** (Brian 2026-11-16, items 11 to 13; the GUI
> rename, `design/agent-reports/build-fix-gui-rename.md`). D24-E36: GUI holder texts follow
> Brian 2026-11-16 items 11-13: the text blocks that `create_texts_are_the_specs`,
> `create_pr3_texts_are_the_specs` and `pmp_texts_in_spec_ui` read now say Refugium,
> Refugium Wallet and plate where they said setup, card and Refugium (the app); prose quoting
> the old words (e.g. L1310 window title, L4867-4873, L5577-5646) is updated in the docs pass.
> Why: the spec stays the authority, with no silent disagreement between a GUI text and
> its spec block.

> **Warnings above the "Show details" fold: erratum D24-E35** (Brian 2026-10-25, ruling on
> the walk-2 PR 3 whole-diff review's design concern, `design/agent-reports/whole-diff-walk2-pr3.md`
> § Design concern, FOLLOWUPS `whole-diff-walk2-pr3-deferred-minors`; and Brian 2026-10-23,
> ruling on the PR 3 plan's review r1 M-4, FOLLOWUPS `walk2-pr3-build-deferred-minors` M-7;
> record `design/agent-reports/warnings-above-fold-spec-author.md`). Texts marked
> PROVISIONAL owed-to-brian are the author's recommendation, not yet ruled (FOLLOWUPS
> `walk2-fix-provisional`, items P-25 to P-27; P-28 is ratified). §4.1.1 and §8.3 carry each part where it
> applies, marked [D24-E35 (a)], [D24-E35 (b)] or [D24-E35 (c)].
> D24-E35 (a) (§4.1.1 "\"Show details\"" and "Warnings above the fold"; §8.3 "The path for
> each seat", "What step 4 shows from the `Outcome`", codes 1 and 2 and "This Mint was
> refused"): on Create, each `warning: ` line of a result whose panel stands inside a "Show
> details" is also shown outside it, directly above the disclosure's button. At 5699e02 five
> places showed such lines only inside a disclosure: (1) step 3, mr's path line (the
> expected code 1): the seat blocks, then "Show details"; (2) step 3, any other result: its
> heading and its failure lines (or the usage text), then "Show details"; (3) step 4 before
> Minted, a code 1 result: the lead, the failure lines and the reason line, then "Show
> details"; (4) step 4 before Minted, a code 2 result (or one shown as code 2): the usage
> text, then "Show details"; (5) step 4 on a Minted card, "This Mint was refused" (code 1,
> code 2, or shown as code 2): its heading, lead, failure lines and reason line, then its
> own "Show details". The Minted section already shows its lines but the set-end line (item 5;
> P-15, P-27), and (a) leaves it unchanged ((c) adds a note under its tip warnings). The path
> call's warning lines are those of the call as made, at the tip its panel's `tip =` line
> names (the call is not made again when the session tip moves; §8.3 "The path for each
> seat").
> No other disclosure holds one: step 1's details hold Refugium's copy of mr's preset names
> and descriptions (no call); the letter table's disclosure (`LetterTableDisclosure`) holds
> Refugium's fixed `letter_table()` (no call); step 5's three named disclosures hold lines of the Minted
> card's stdout, and mr prints every `warning: ` line on stderr (mr-codec 922027fe
> `crates/mr-codec/src/app/common.rs`, `Report::warn` L712-718, printed as `Stream::Stderr`
> by `Report::printed` L836-842); the Node screen's holds the signet challenge (no mr call);
> Restore, Balance, Receive and Send show their panels with no disclosure (§4.1.1). Why:
> Brian ruled that these lines show above the fold, not only inside it; a warning inside a
> closed disclosure is not shown to the holder. For example, at a tip of height 100 and
> time 1,790,985,704, mr's path call and a refused Mint each print two tip warnings (that the
> tip's height and time disagree with mr's anchor), which Minted showed and step 3 and a
> refusal hid (run at mr 922027fe, 2026-10-25).
> D24-E35 (b) (§8.3 "What step 4 shows from the `Outcome`", codes 1 and 2): a change to step
> 1 (its preset or its slot table, Advanced to Guided changing either included) clears a
> code 1 or code 2 result shown before Minted, as every change to steps 1 to 3 clears a
> Minted card and "This Mint was refused". Why: Brian ruled so (2026-10-23, on plan r1 M-4):
> the lead is read from the setup as it is when shown, so after a preset change it named the
> new preset's seats for mr's line about the old setup. Built in walk-2 PR 3 (S3, row
> `create_step1_change_clears_shown`); D24-E35 (b) records it.
> D24-E35 (c) (§4.1.1 "The note under a tip warning"; §8.3 Minted item 5) (Brian
> 2026-10-25, ruling on spec review r1 M-4, `design/agent-reports/warnings-above-fold-spec-r1.md`;
> its text is Brian's, P-28, ratified 2026-10-25, one note per place, Brian
> 2026-10-25: "One note under last tip warning in each block"): on Create, at each place
> that shows mr's tip warning lines outside a disclosure (places 1 to 5 above, and the
> Minted section's item 5), Refugium shows one fixed note, once, directly under the last
> tip warning line at that place: "In Refugium Wallet the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this warning is unexpected, let the node finish syncing and check that it is on the right network, then press Connect again." mr's line stays
> verbatim (P-26). Why: mr's tip warning tells the holder to check `--height` and `--time`
> or to give `--accept-tip` (mr-codec 922027fe `tip.rs` L259-271), flags Create does not
> have and §4.1.1's legend list does not name; above the fold no legend stands beside the
> line, and Refugium reads the tip from the node (`getblockchaininfo`'s `blocks` and
> `mediantime`, read by Connect's checks 5 to 7 and by a job that sets the session tip,
> `refugium-node` `checks.rs` `tip_checks`, `job.rs`), so the
> holder's remedy is the node and the Node screen's "Connect" button.
> **Build impact (D24-E35)**, one FOLLOWUPS line each (`d24-e35-build-impact`, status
> `owed-to-build`); D24-E35 (b) has none (built in walk-2 PR 3):
> 1. D24-E35 (a), places 1 and 2: step 3's warning lines (§4.1.1 "Warnings above the
>    fold") directly above step 3's "Show details" button, under the seat blocks for mr's
>    path line and under the heading and failure lines (or usage text) for any other
>    result. Rows to add: `create_step3_warnings_above_details` (refugium-view
>    `tests/create_round.rs`: with `connected(100)` the example's path line result gives
>    exactly mr's two tip warning lines, in the panel's order, the first beginning
>    "warning: tip height 100 and time 1,790,985,704 disagree by 2,222 days"; at the
>    example's tip, 324,700, none; a constructed code 1 panel holding a set-end line and
>    one other `warning: ` line gives the other line only: its failure line is not mr's
>    path line, so the result is `PathLine::Other`, place 2) and
>    `create_step3_warnings_on_screen` (mr-gui `tests/round_screens.rs`: Synced at a tip of
>    height 100, step 3 open: the two lines are `SelectableNotice` blocks, amber, 14 px,
>    each with the warning icon at its height, their tops under the last seat block and
>    above the closed "Show details" button).
> 2. D24-E35 (a), places 3 and 4: step 4's warning lines before Minted, between the reason
>    line and "Show details" (code 1) and between the usage text and "Show details" (code
>    2). Rows to add: `create_refused_warnings_above_details` (refugium-view: the example's
>    records swapped, a Mint at a tip of height 100: code 1 with row 1's lead and the two tip
>    warning lines; a code 2 result whose panel also holds a `warning: ` line gives that
>    line, for which the test's `Fake::Usage` gains a `warning: ` line: today it prints only
>    its failure line) and `create_refused_warnings_on_screen` (mr-gui: the records swapped
>    at a tip of height 100: in order the lead, the failure line, "Correct it at step 3,
>    then press Mint again.", the two warning blocks, the closed "Show details").
> 3. D24-E35 (a), place 5: "This Mint was refused"'s warning lines between its reason line
>    and its own "Show details"; the Minted section's item 5 lines stay where they are. Row
>    to add: `create_remint_refused_warnings_on_screen` (mr-gui: `refused_remint()`'s steps
>    with every tip (start-up and each Mint's) at height 100: the Minted section's two tip
>    warning blocks still between the
>    last to-do and "Keep a copy", without the set-end line; under "This Mint was refused",
>    in order its lead, failure line, reason line, the two tip warning blocks, its closed
>    "Show details").
> 4. D24-E35 (a), existing tests extended (mr-gui's fixtures are at 324,700;
>    refugium-view's `connected(100)` path calls print the two tip warnings, and no existing
>    assertion reads them):
>    `round_screens_selectable_blocks`'s `expected_blocks` (mr-gui `tests/round_screens.rs`)
>    lists the new blocks on step 3 (path states 1 and 2) and step 4 (`has-shown`,
>    `has-refused`), whether their "Show details" is open or not; `round_blocks_keep_their_look`'s
>    `LOOKS_S5B` gains one row per new element id, with `create-warning`'s look
>    (`SelectableNotice`, `Theme.body`, `Theme.body-min`, `Theme.amber`, the warning icon,
>    `Theme.amber`); `step3_path_line_panel` (refugium-view) names every field of
>    `PathLine::Paths`, so a field the build adds to that variant goes into its pattern.
> 5. D24-E35 (a), place 2 on screen: row `create_step3_other_warnings_on_screen` (mr-gui
>    `tests/round_screens.rs`: Synced at a tip of height 100, step 3 open with a path call
>    result that is not mr's path line (`PathLine::Other`, path state 2) whose panel holds a
>    failure line and the two tip warning lines: in order the heading "Correct what mr names
>    before the paths can be shown.", the failure line, the two warning blocks
>    (`SelectableNotice`, amber, 14 px, the warning icon), the closed "Show details"). mr-gui
>    calls mr through `RealApi` only (`crates/mr-gui/src/create_round.rs` L81), so this row
>    needs a way to give the round a scripted path call result; the plan names it.
> 6. D24-E35 (a), place 4 on screen: row `create_usage_warnings_on_screen` (mr-gui: Synced at
>    a tip of height 100, a Mint whose result is code 2 (or shown as code 2) and whose panel
>    holds the two tip warning lines: in order the usage text, the two warning blocks, the
>    closed "Show details"; the same scripted result as item 5 gives it).
> 7. D24-E35 (c): row `create_tip_note_under_last_tip_warning` (refugium-view
>    `tests/create_round.rs`): at each of places 1 to 5 and on the Minted section's item 5,
>    with the two tip warning lines, one note stands directly under the second of them and
>    none under the first (one note at each place); with a set-end line or another
>    `warning: ` line that is not a tip warning, no note under it; with no tip warning, no
>    note; the panel's lines are unchanged (no note in the panel or its "Copy all"). The mr-gui rows of items 1, 2, 3, 5 and 6 each also
>    check that one note stands directly under the last tip warning block in the hint role
>    (IBM Plex Sans 14 px, 400, `text-muted`, no icon) and is not in `expected_blocks`.
> 8. D24-E35 (a), mr's tip warning text: the build sets `Cargo.toml`'s mr-codec `rev` to
>    the merge commit of mnemonic-refugium PR #108 on master (`fix/tip-warning-days`: "…,
>    more than 180" becomes "…, more than 180 days"; mr-codec 922027fe `tip.rs` L236-238)
>    and the two comments in `Cargo.toml` (L44 and L47) that name 922027fe, runs `cargo update -p mr-codec` (in
>    `Cargo.lock` only mr-codec's `source` line changes), checks `git merge-base
>    --is-ancestor <rev> origin/master` in mnemonic-refugium, and updates any
>    refugium-wallet test that quotes the line (none does at 87a53ac). The builder resolves
>    that commit with `gh pr view 108 -R bg002h/mnemonic-refugium --json mergeCommit`; if
>    #108 is not merged when the build starts, the build STOPs. refugium-wallet has no
>    `vendor/`; nothing is vendored (Brian 2026-10-25).
> **Signet walk 2, PR 4 (stuck Shift): erratum D24-E31** (the last of the walk-2 fix PRs,
> Brian 2026-10-21 and 2026-10-25; finding W-38 of
> `rw-d23-8-logs/signet-walk-live/findings.md`; diagnosis
> `design/agent-reports/walk2-pr4-w38-diagnose.md` on branch `reports/walk2-pr4-w38-diagnose`,
> 3f9f9a6; record `design/agent-reports/walk2-pr4-spec-author.md`). No text in it is
> PROVISIONAL.
> D24-E31 (W-38; §5.5 "Modifier keys"; framework addendum G-1, G-4 and §3, row "§5.5
> keyboard operation"): Refugium's modifier state follows the modifiers the platform reports.
> Each time the platform reports which of Shift, Ctrl, Alt and Super are held, Refugium counts
> every one reported up as released, on both sides, whether or not that key's release reached
> it; it releases none reported held, and a report never presses a key. Why: on Omarchy's
> default keymap (`kb_options` `compose:caps,shift:both_capslock_cancel`, read on Brian's
> desktop 2026-10-25) under Wayland, winit 0.30.13 names each Shift release `Caps_Lock`;
> Slint 1.18.1's winit backend maps `Caps_Lock` to no key and drops the release
> (`i-slint-common` `key_codes.rs` L44, `i-slint-backend-winit` `winitwindowadapter.rs` L1395),
> and it builds its modifier state from key events alone (`i-slint-core` `input.rs` L415-428,
> `window.rs` L1268), never from winit's `ModifiersChanged`, clearing it only when the window
> loses focus (`window.rs` L1697). So after the first Shift press Slint held Shift: every Tab
> went backward, a click extended the selection and the wheel scrolled sideways, and pressing
> Shift again did not help, since that release was dropped too (W-38). The Mint page's Tab
> order is forward and Backtab is its mirror (row `w38_minted_tab_order_forward_and_mirrors_backtab`,
> 3f9f9a6). Omarchy's `grp:alts_toggle` option, for non-Latin layouts, sticks Alt the same
> way (its Alt releases are named `ISO_Prev_Group` and `ISO_Next_Group`).
> **Build impact (walk-2 PR 4)**, one FOLLOWUPS line each (`walk2-pr4-build-impact`, status
> `owed-to-build`). `ModifiersState` is `slint::winit_030::winit::keyboard::ModifiersState`;
> `Key` is `slint::platform::Key`; "pressed" and "released" for a key `K` mean
> `WindowEvent::KeyPressed { text: K.into() }` and `WindowEvent::KeyReleased { text: K.into() }`
> dispatched to the window:
> 1. D24-E31: a new module `crates/mr-gui/src/modifiers.rs` (`pub mod modifiers;` in
>    `crates/mr-gui/src/lib.rs`) with three functions.
>    `pub fn releases_for(state: ModifiersState, apple: bool) -> Vec<Key>` returns, in the
>    fixed order `Shift`, `ShiftR`, `Control`, `ControlR`, `Alt`, `Meta`, `MetaR`, each key
>    whose modifier `state` reports up: `Shift` and `ShiftR` when `!state.shift_key()`; `Alt`
>    when `!state.alt_key()`; with `apple` false, `Control` and `ControlR` when
>    `!state.control_key()` and `Meta` and `MetaR` when `!state.super_key()`; with `apple`
>    true, `Control` and `ControlR` when `!state.super_key()` and `Meta` and `MetaR` when
>    `!state.control_key()`. It never returns `AltGr` or any other key.
>    `pub fn resync(window: &slint::Window, state: ModifiersState)` releases each key of
>    `releases_for(state, cfg!(target_os = "macos"))`, in that order, through
>    `window.dispatch_event`, and dispatches nothing else (never a key press). In a build with
>    debug assertions it first appends `state` to a thread-local list that
>    `pub fn resync_record() -> Vec<ModifiersState>` returns a copy of (the list, the append and
>    `resync_record` all `#[cfg(debug_assertions)]`, as `test_hooks` is debug-only).
>    Row `modifiers_releases_for_each_state` (new file `crates/mr-gui/tests/modifiers.rs`), each
>    `assert_eq!` on the whole `Vec`, `S`, `C`, `A`, `U` standing for `ModifiersState::SHIFT`,
>    `CONTROL`, `ALT`, `SUPER`: `(empty, false)` gives all seven keys in the order above;
>    `(S, false)` gives `Control, ControlR, Alt, Meta, MetaR`; `(C, false)` gives
>    `Shift, ShiftR, Alt, Meta, MetaR`; `(A, false)` gives `Shift, ShiftR, Control, ControlR,
>    Meta, MetaR`; `(U, false)` gives `Shift, ShiftR, Control, ControlR, Alt`; `(S | C | A | U,
>    false)` gives none; `(empty, true)` gives all seven; `(C, true)` gives
>    `Shift, ShiftR, Control, ControlR, Alt`; `(U, true)` gives `Shift, ShiftR, Alt, Meta,
>    MetaR`; `(S | C | A | U, true)` gives none. It fails an implementation that releases
>    whatever the state reports, one that releases only the left keys, one without the macOS
>    swap, and one that adds `AltGr`.
> 2. D24-E31: `child::arm_first_frame_signal` installs one winit event filter
>    (`on_winit_window_event`) on every window it arms (the UI child's `AppWindow`, the
>    message-only child's `MessageWindow`), whatever the renderer. On
>    `WindowEvent::ModifiersChanged(m)` the filter calls `modifiers::resync(window, m.state())`.
>    When the rendering notifier is unsupported (the software renderer) the same filter also
>    runs today's first-frame branch on `RedrawRequested`, unchanged. It returns
>    `EventResult::Propagate` for every event. The function's doc comment says that this one
>    filter does both jobs, and that any later filter must be chained into it. Every row of
>    `crates/mr-gui/tests/xvfb.rs` pins the first-frame branch and stays unchanged and green.
> 3. D24-E31: `crates/mr-gui/tests/round_screens.rs` takes the three `w38_*` rows and their
>    helpers from 3f9f9a6, with the RED row's `#[ignore]` removed, and two new helpers:
>    `w38_mods(app, state)` calls `mr_gui::modifiers::resync(app.window(), state)`, then
>    `pump_once()` twice; `w38_backtab(app)` presses and releases `Key::Backtab` through
>    `w38_key` and returns `w38_focus(app)`. `w38_shift_tab(app, release_arrives)` becomes:
>    `Shift` pressed, `w38_mods(S)`, `Tab` pressed, `Tab` released, `Shift` released only when
>    `release_arrives`, then `w38_mods(empty)`. (These are the reports Wayland delivers: one
>    `wl_keyboard.modifiers` after the Shift press and one after its release, dropped or not.)
>    In `w38_event_stream_shift_release_dropped_tab_forward` the second Shift press is followed
>    by `w38_mods(S)`, then `w38_mods(empty)` (its release is dropped). The three rows'
>    assertions are unchanged. The RED row fails without `resync` (its output on 5699e02 is in
>    the diagnosis) and with a `resync` that releases only `ShiftR`.
> 4. D24-E31: four rows in `round_screens.rs`, each from `w38_minted_at_stop_8()`, giving
>    `(app, fwd)`, where `fwd[i]` is stop `i + 1`:
>    `w38_event_stream_shift_r_release_dropped_tab_forward`: `ShiftR` pressed, `w38_mods(S)`,
>    `Tab` pressed and released (`w38_tabs(&app, 1)`): the stop is `fwd[6]`; `w38_mods(empty)`
>    (the release dropped); one Tab: `fwd[7]`.
>    `w38_event_stream_ctrl_release_dropped_tab_forward`: `w38_backtab`: `fwd[6]`; `Control`
>    pressed, `w38_mods(C)`, `w38_mods(empty)` (the release dropped); one Tab: `fwd[7]`; then
>    the same with `ControlR`: `w38_backtab`: `fwd[6]`; `ControlR` pressed, `w38_mods(C)`,
>    `w38_mods(empty)`; one Tab: `fwd[7]`.
>    `w38_event_stream_alt_release_dropped_tab_forward`: as the Ctrl row with `Alt` and `A`, once
>    (Slint has one Alt key).
>    `w38_event_stream_super_release_dropped_tab_forward`: as the Ctrl row with `Meta` and
>    `MetaR`, and `U`.
>    Each assertion names its key, e.g. "the first Tab after Ctrl's dropped release goes
>    forward". Without `resync` each fails at its first Tab after the dropped release (a held
>    Ctrl, Alt or Meta stops Tab moving focus, `i-slint-core` `window.rs` L1351-1369; a held
>    `ShiftR` sends it backward).
> 5. D24-E31: row `w38_event_stream_held_modifier_kept` in `round_screens.rs`, from
>    `w38_minted_at_stop_8()`, in this order: (a) `w38_backtab`: `fwd[6]`; `w38_mods(S)` with no
>    Shift press; one Tab: `fwd[7]` ("a report of Shift held presses nothing"); (b) `Shift`
>    pressed, `w38_mods(S)`; one Tab: `fwd[6]` ("Shift held: Tab goes backward"); (c) `Control`
>    pressed, `w38_mods(S | C)`; one Tab: `fwd[6]` ("Ctrl held: Tab moves nothing"); (d)
>    `Control` released, `w38_mods(S)`; one Tab: `fwd[5]` ("Shift still held after Ctrl's
>    release"); (e) `w38_mods(S)` again; one Tab: `fwd[4]` ("a second report of Shift held
>    releases nothing"); (f) `w38_mods(empty)` (Shift's release dropped); one Tab: `fwd[5]`.
>    It fails an implementation that presses the keys a report gives as held (a), one that
>    releases every modifier at every report (b), and one that releases Shift when another
>    modifier is reported with it (d).
> 6. D24-E31: rows `w38_real_x11_filter_wired_femtovg` and `w38_real_x11_filter_wired_software`
>    in `crates/mr-gui/tests/w38_xvfb.rs`, taken from 3f9f9a6 with its row
>    `w38_real_x11_shift_tab_on_minted` and runner `scripts/w38-xvfb-diag.sh`. Each is
>    `#[ignore]`d like that row, selects the winit backend with renderer `femtovg` or `software`,
>    opens `AppWindow` at 1440 x 700 with `shell::install` as that row does, calls
>    `mr_gui::child::arm_first_frame_signal(&app, false)`, registers no filter of its own,
>    shows the window and runs the event loop until its driver thread quits it, as that row
>    does. The driver thread waits 800 ms, runs `xdotool search --sync --onlyvisible --name .
>    windowfocus --sync %1`, then five keys, each `xdotool key --delay 80 <key>`: `Tab`,
>    `Tab`, `Tab`, `shift+Tab`, `Tab`. After each key it waits 250 ms and reads the focused
>    stop on the UI thread (`slint::invoke_from_event_loop`) with 3f9f9a6's helper
>    `focused(&app)`; after the `shift+Tab`'s read it also reads
>    `mr_gui::modifiers::resync_record()` there. Then it quits the event loop. The rows open
>    on Start, which has 3 focus stops, so they run Brian's Tab form (Brian 2026-10-25, OP-1
>    (B): assert the focused stop after every key; a screen with 3 stops runs the form's
>    4-key prefix). The first Tab takes focus from no stop to stop 1 ("Create a setup"),
>    then, one key per line, each an assertion that names its key (e.g. "Start: 3.
>    Shift+Tab -> stop 2"):
>    1. Tab -> stop 2 ("Open a setup from its plates")
>    2. Tab -> stop 3 ("Connect to your node")
>    3. Shift+Tab -> stop 2
>    4. Tab -> stop 3
>    The row asserts that the record holds `ModifiersState::SHIFT` and, after it,
>    `ModifiersState::empty()` (under Xvfb winit reports those two around a real Shift+Tab:
>    `rw-d23-8-logs/w38-diag/w38-run/x11.log` lines 42-46); that every stop it reads is not
>    empty and does not begin with `<`; and the stops above, with the product filter armed.
>    It fails an implementation that installs the filter only when the rendering notifier is
>    unsupported, as today's filter is (the femtovg row: its record is empty), one whose
>    filter does not call `resync` (both rows: the record is empty), and a platform report
>    that gives Shift up before Tab (both rows: key 3 then moves forward, to stop 1, not
>    stop 2). To
>    run them in CI: `scripts/w38-xvfb-diag.sh` takes `xdotool` from `$W38_XDOTOOL` when no
>    argument is given (when neither is given it exits 1 with "w38: no xdotool (pass its
>    path, or set W38_XDOTOOL)"), and its `cargo nextest run` gains `--no-fail-fast
>    --no-tests=fail` (its `--no-capture` already runs one test, so one window on the
>    display, at a time); the flake's `xvfb` shell adds
>    `pkgs.xdotool` and sets `W38_XDOTOOL = "${pkgs.xdotool}/bin/xdotool"`; CI's `xvfb` job
>    runs `scripts/w38-xvfb-diag.sh` in that shell after `scripts/xvfb-tests.sh`. (A CI and
>    flake change: the build PR says so.)
> The fold table is §15 [R20-M6].
> Decisions are Brian's unless marked *default* (chosen by the author, open to change)
> or *pending* (a question is with Brian).
> UI brainstorm rulings are cited by their time; the 04:40Z and 04:55Z texts, 12
> messages with their send times, are verbatim in
> `design/agent-reports/RULINGS-0440Z-0455Z-verbatim.md` (UI brainstorm ruling
> 2026-10-05 07:00Z).
> The format spec is `bg002h/mnemonic-refugium` `design/SPEC_refugium_mr1.md`
> ("mr1 spec"). Wherever this spec and the mr1 spec disagree, the mr1 spec wins and
> this spec is wrong.
> Mockups: https://claude.ai/artifact/QxUR3e8JftLsjoyyL2pE74 (sample data; drawn
> before R1, so their kits, step order and seed screens are out of date).
> Process: this spec, review to 0 Critical / 0 Important, then a plan, then code.

## 1. Goal

A desktop wallet that turns the `mr1` wallet-set format into something a person can
set up once and trust for decades. Users transact maybe once a decade, so the app has
two faces:

- a **dashboard** that shows where every coin rests (cold setups and a cheap spending
  wallet), which epochs inside the horizon are funded, and what must happen before
  which deadline; and
- a **recovery manual that happens to be software** (§11): every screen says what you
  hold, what it unlocks and when, and what to do next.

A **setup** is one `mr1` card: one template on one key set [A-I13]. Setups share seeds
through seed letters, so one person's ms1 plates serve all their setups; each setup adds
its own card and mk1 plates. The product aim is a bundle that changes rarely across
decades (one card per setup, the same ms1 plates throughout). The app must be
beautiful.

The online app never holds a cold seed (D13, §4.6): it works from public keys, and
cold signing happens on hardware signers. Its one seed is the cheap spending wallet's.
The few steps that need a cold seed run in **sittings**: on the SeedHammer, or on an
offline computer as the fallback (D14).

The app's own file is a convenience, never a backup: losing it, or its passphrase,
loses names, places and records, never funds, and a setup can be reopened from its
plates (§12) [B2-I9].

## 2. Product decisions

| # | Decision |
|---|---|
| D1 | Desktop first. One codebase for Linux, macOS and Windows. Linux and Windows on x86_64; macOS universal (x86_64 and arm64) (*pending* Brian, framework addendum O-8; the addendum's proposed default, P-18) [C2-M15]. |
| D2 | Deterministic (reproducible) builds on all three platforms. |
| D3 | Linux ships distro-independent binaries. Packaging (framework addendum O-6, decided by Brian 2026-10-05): tarball and AppImage (11:00Z) and a .deb that installs the udev rules (11:07Z); Flathub later, no Snap, as the framework thread recommends [R41-N7]. |
| D4 | Mobile later, as a separate app. |
| D5 | The creator is the first user, and Create is the first journey. No users exist until v1.0.1 is published. |
| D6 | Every flow has a guided wizard, with Advanced and Manual options. |
| D7 | A dashboard is required (§7). |
| D8 | Binary and crate **`mr-gui`**, matching the `m*-cli` pattern. Display name **Refugium**. |
| D9 | Epochs are Roman numerals. Epoch 0 is **Origin**, drawn with the shield glyph; numeral n is mr epoch n (Brian, 2026-10-04 22:12) (§5.4). |
| D10 | Dark theme first; a light theme later. |
| D11 | Heir cards are **sealed** by default (§9). |
| D12 | Wizard steps are numbered in Arabic numerals (1 to 9 since draft 5), so they never read as epochs: the rail disc, the step kicker and all spoken text alike. Roman numerals mean epochs only (D9) [D24-E37]. |
| D13 | **No cold seed on the online computer; offline sitting for cold seeds** (Brian, 2026-10-04 22:31). The online app never accepts a cold seed, BIP-39 passphrase or ms1 string. Its **one exception is the hot wallet's seed** (Brian, 22:32): the app holds that one seed and signs the spending wallet with it (§4.6). Engraving and checking ms1 plates and mr's checks of seeds against the card run in **sittings** (§4.6, D14). Not chosen: running the whole app offline (it loses the node and dashboard), or typing seeds on the online computer. |
| D14 | **The SeedHammer is the sitting** (Brian, 2026-10-04 22:52, 22:56 "SeedHammer + fallback"). Refugium says how many seeds the set needs; the creator makes them on a hardware wallet (Brian, 2026-10-05 00:38: "Users should be encouraged to make seeds on hardware wallets"; dice entered on a Coldcard is the alternative), with word 1 random (the seat map places each letter); the SeedHammer checks the set (count, distinct letters) before engraving any ms1 plate, and runs the closing check once the fork has it, with `mr-codec`'s test vectors (§4.6) [A6-M11]. An offline computer runs whatever the fork cannot do yet, the closing sitting included. The hot seed is one **shared** BIP-85 child (22:57), made on the parent's signer. Amended 2026-11-22 (Q2): the seed sitting runs in `mr-sitting` on the offline computer; the SeedHammer engraves its ms1 plates from the Sealed Payload the sitting writes, and typing the words on its touchscreen stays as the fallback and as a preset holder's way (Q15). |
| D15 | **Cold seeds are 24 words** (Brian, 2026-10-04 23:46; 23:48: 12-word seeds allowed only via an explicit override). A 12-word cold seed only through an explicit Advanced override with mr's `--accept-12-word <n>` text; Guided never offers it. Steel plates carry QR codes against damage; on ms1 plates a Standard SeedQR of the words (2026-10-05 00:12) (§4.4). |
| D16 | **The SeedHammer's USB data comes from the offline Sitting computer, in mnemonic-engrave's systemwide container** (Brian, 23:21 USB and the record format; 23:47 "Systemwide container"; the offline host is the author's *default* after review R7, §4.4). The public strings travel in cleartext and are overwritten right after engraving (2026-10-05 00:13, "Cleartext, then wipe"). Amended 2026-11-22 (Q4, the architect's §2): public strings travel in the systemwide container, unsealed; seed plates travel in the Sealed Payload, sealed. |
| D17 | **The offline computer is a separate computer** (Brian, 2026-10-05 00:39: "Yes, sh2 requires offline computer", answering the card "Require a separate offline computer for every sitting"). Never the online computer rebooted into the Sitting image: on the same hardware a bad image can leave data where the online system finds it, which removing or encrypting the disk does not fully stop (§4.6.2) [A10-I2, B10-I2]. |

## 3. Naming and repository

- Binary and crate: `mr-gui`. Window and menu title: "Refugium". Tagline: "Timelocked
  cold storage".
- Repository: `bg002h/refugium-wallet`, private.

## 4. Architecture

### 4.1 Library boundary [A-I1, B-I15, A2-M1, A2-M10]

`mr-gui` links `md-codec`, `mr-codec`, `mk-codec` and `ms-codec`. It never shells out
to a CLI and never re-implements anything the mr1 spec defines: template walking,
presets, admission, roles and kits, seat maps and letters, guardrails, member
derivation, plate encoding, verify, the closing checklist, `current` and every text
the mr1 spec fixes. If the GUI needs something no library has, a library grows it
first, so `mr` and `mr-gui` cannot disagree. The one exception is the SeedHammer fork,
a second implementation in Go of the letter and set check, held to `mr-codec`'s test
vectors (§4.6) [A6-N4].

**Prerequisite milestone (M0).** Much of the logic the GUI needs lives in the `mr-cli`
binary today: about 6.5k lines of `create` orchestration (`create.rs` and `create/*`:
presets, role table, seat-map parsing, the same-seed quorum guardrail, unnamed-seed
refusals, the cross-card hot/cold check, the hot-child run) and the set-level verify
(`verify.rs`), out of about 16k lines in `mr-cli`. M0 moves what the table below needs
into `mr-codec` (or a new library crate), with `mr-cli` rebuilt on top, before GUI work
starts.

| Format library function | Purpose |
|---|---|
| `create_plan` | Validate a draft setup; return refusals, warnings, notes and per-member signer warnings (key caps) with mr's texts |
| `build_kits` | Kit contents per role and heir card mode, extra-plate placement and labels |
| `closing_checklist` | The ordered checklist and kit notes, seat-check lines included |
| `verify_set`, `verify_plate` | Set-level `mr verify` and per-plate checks, returning the failing seats and plates |
| `plates_to_destroy` | Given a change to a draft, which engraved plates it invalidates |
| `current` | Absolute-lock epoch choice, plus per-path relative-lock waits and warnings |
| `index_check` | mr's scan-range check and warnings for a hand-out index |
| `hand_out` | The member and index for a setup at a tip, with every guard `member` and `address` apply (the open-member guardrail, the reorder and lock-up window re-tests), taking the setup's recorded consents; returns mr's refusal text and its kind (§7) [R18-M5] |
| `plates_to_destroy` also returns | Which seeds need a new export or sitting after a change (§8.2) |
| `letter_check` | A seed's letter (word 1's block) and fingerprint |
| `seat_records` | Sitting only. From a seed, passphrase and seed plan: each seat's key record (`[fp/path]xpub`), master fingerprint, letter and seat-check line; and the checks a seed-free mint can only print: letter against seed, the 12-word refusal, the language consent, "a seed that derives no seat's key", a seed with a seat's fingerprint but another key, and BIP-85 child detection on cold seats (a `create` check reused here, not part of `mr verify`) [A3-I3, A4-M3] |
| `hot_child` | Sittings only. The closing sitting's parentage check (§4.6.5); on the fallback, deriving the child (normally the signer's BIP-85 menu, §4.6.4). Also the preconditions of mr's `--hot-on` forms, which the online record mint checks (`create` from public records, below) and the parentage form reruns with the parent: with `--hot`, a hot seat on the named card; in the sharing form (`--hot-on` without `--hot`), none, a named card with no hot seat being admitted by its child entry and made history by the owner's answer; in both, the named card given as `--sibling` or `--bundle-card`, the child's letter free on this card, that card not compromised, the child at the parent's history floor, and every given card whose hot seat holds the same child named with `--hot-on` too (mr1 §5c) [A5-C1, A5-M9, A6-M7]. The BIP-85 hot child under mr's history rules, with the checks that need the parent: the sibling card's child entry is this seed's, `--first-hot-child` disproof, the no-seat parent's passphrase typed twice, the parent is not a detected child. Returns the words and the public record (index, letter, fingerprint, BIP 86, 84, 49 and 44 account xpubs, hot seat key, four first addresses). The closing sitting's check is mr's whole `verify` parentage form, with seed P and its passphrase (§4.6.4; mr1 §5c, §9 Q43) |
| `verify_set` with seeds | Sitting only. mr's closing runs (set, per kit with its device records, `--seat-lines` for sealed and executor-mode heirs, per-seed extra-plate rehearsal), plus seat-map letters and Fingerprints TLV against the seeds, the hot seat against the seeds, the hot child's parentage through `hot_child` (§4.6.4), typed seat-key lines against the card, and the child-detection re-check from `seat_records`; per-copy `--digest`; takes passphrases (§14 item 11). Each run returns its result code (§4.6.2) [A6-M16, B6-I3, B6-I4, B6-I8] |
| `mint_mk1` | Online. The set's mk1 strings, minted by the library (mr prints `mk encode` commands today) [P-E5] |
| `export_descriptors` | Online. Each member's watch descriptors for the watch wallet, split by chain (§4.2) [P-E5] |
| `create` from public records | Online. Mint from key records and the hot child's public record, with no seed in the call. Everything but the hot child already mints seed-free today, as prints; the hot child's record (`--hot-record`, `--hot-key`, `--hot-parent-passphrase`, and `--hot-parent-fp` from mr1 PR 47) and the sharing form are specified in mr1 §5c (§9 Q43, spec PR 45, af81664; §14 item 7), and wait for the build [A3-I3, A4-I2] |

**App crates** (GUI-free crates in this repo, testable without a window): Core RPC and
the watch wallet; PSBTs; signer transport; `registration_name` and the **load
schedule** (device rules are signer facts, not format) [A6-N2]; the **payload
manifest** and its digests, through mnemonic-engrave's container code and
`sysw::pubhash` (pack, open and digest, held to the container's vectors) [A10-I1,
R17-M3]; the SeedHammer payload writer, which
runs only in the offline sitting (§4.4); the used-address-index store; encrypted local state;
calendar and print export. The app never generates a seed: seeds come from signers or
dice, as in mr1 [A3-I6].

#### 4.1.1 The mr library API (draft 23)

The source is mnemonic-refugium `design/SPEC_mr_codec_api.md` at master 94757414 ("the
API spec"). It moves `mr create`, `verify`, `export` and `address` into `mr-codec` and
puts four calls over them, `mr_codec::api::{create, verify, export, address}` (API
spec §3.1), each taking a request by value, the network and an `Io`, and returning an
`Outcome` that holds exactly what `mr` prints (API spec §3.2). The GUI calls these;
it never shells out to `mr`. At 94757414 the API is specified, not built: the
crates there are byte-identical to f8f8b786, the GUI's current `mr-codec` pin, and
`crates/mr-codec/src/api.rs` does not exist yet. Building it is the API spec's
P0 to P6 (§14 item 14). Every mr text this spec quotes is cited at 94757414.

**How the four calls map onto the table above** (this round):

| Table row (§4.1) | This round |
|---|---|
| `create_plan` | No separate call (API spec MD-5 (a)): step 4 calls `api::create`, which mints in the same run (§8.3) |
| `build_kits`, `closing_checklist` | No separate call: step 5 shows the kit and checklist lines `api::create` prints (§8.3) |
| `verify_set` (online, public inputs) | `api::verify` with the card, mk1 plates and seat checks; no seed (§12.1) |
| `export_descriptors` | `api::export`; its value is `Vec<WatchDescriptor>` (API spec §3.4) |
| `hand_out` | Not this round (API spec §1.2 OUT). Receive uses `api::address` at epoch 0, slot 0 (§12.2, *pending* MD23-7) |
| `mint_mk1` | Not this round (API spec §1.2 OUT): the `mk encode` lines `api::create` prints are shown as printed (§8.3, *pending* MD23-4) |
| `current`, `index_check`, `plates_to_destroy`, `letter_check`, `seat_records`, `hot_child`, `verify_set` with seeds, `create` from public records with a hot child | Not this round |

**Calling convention.** Every `api` call runs on a worker thread the GUI starts with
`mr_codec::par::STACK_BYTES` of stack (API spec §2.5), never on the UI thread. While
it runs, the screen shows "mr is working. This can take a minute." and no Cancel
(API spec MD-11 (a): a call runs to its end). The network argument is
`Network::Signet` this round. Every request field holds what `mr`'s parser would hand
over (API spec §3.6 "What a field holds"); the screens below say, field by field,
what the GUI puts there. A request the GUI cannot fill that way is not sent.

**The `Io`.** The GUI passes `mr_codec::api::ScriptedIo::new("")` to every call: no
request this round sets a field that makes mr prompt (`root`, `hot_child`,
`hot_record`, the parentage form), so no prompt is expected; if one happens, the
empty input is the end of input, and mr does what it does when its standard input is
closed. `ScriptedIo`'s `terminal_out` stays `false`, and its heir-file methods refuse
(no request sets `heir_file`).

**Showing an `Outcome`** (every call, the same way). Below the screen's own result,
a panel titled "What mr printed" (on Create's steps 3 and 4 and on Restore's step 5, inside
a "Show details" disclosure, below, with its legend lines [D24-E20, W3a-E2]) holds, in order and verbatim, one line
per line:
each line of `outcome.stdout()`, then each line of `io.stderr()`, then each line of
`outcome.stderr()`. A line that begins `warning: ` (mr's prefix, `crates/mr-cli/src/common.rs:954`)
gets the amber icon; a line that begins `mr: ` (the failure line, API spec §3.2) is
shown in amber at the top of the panel as well. Nothing in the panel is reworded,
merged or dropped (one character is drawn under another code point: §5.2's "Δ"
[D24-E33 (19)]), and it is selectable text with a "Copy all" button (it holds no
secret this round: no request carries a seed). By `outcome.code()`, decoded under the
constellation exit codes (mnemonic-engrave `design/SPEC_constellation_exit_codes.md` §3,
R12; mr-codec 9131377b, errata E105) [EXIT-1]:

- **0**: the call's own success state (each screen names it).
- **1 to 63** (a sum of bits: 1 a check said no, 2 an input is invalid, 4 unverified,
  8 refused, 16 a correction was applied, 32 a file or helper failed; never keyed on as
  a whole number): the call's refusal state: the screen shows the failure line(s) first,
  then the panel. Its "Continue" stays disabled with the reason "mr refused: correct what
  its text names, then try again."
- **64** (usage): "Refugium built a request that mr refuses as a usage error. This is
  a bug in Refugium; nothing was saved." Then the panel. The screen's inputs stay as
  typed.
- **101** (internal), and any other code (ended abnormally): "mr stopped on an internal
  error. This is a bug in mr, not in what you gave it; nothing was saved." Then the
  panel. The screen's inputs stay as typed; "Continue" stays disabled with no reason.

> [EXIT-1] (2026-11-26, the constellation exit-code spec §7k, pin 9131377b): before
> it, mr's codes were 0, 1 (any refusal) and 2 (usage), and "any other code" was shown
> as 2. mr-codec now returns the class codes: what was 1 is 1, 2, 8 or 32 by the
> exit-code spec's §3 tests, usage is 64, and a self-check failure is 101. Where this
> spec elsewhere says "code 1" of a result it means the refusal state (1 to 63), "code
> 2" the usage state (64). Create's path call (§8.3 "The path for each seat") is
> mr's "create needs a key for every seat" refusal, which mr classes as an invalid
> input: the GUI takes it by the INVALID bit (2) and the line, no longer by code 1.
> No call the wallet makes can return 16 (only `mr_codec::repair` sets it, and the
> wallet never calls repair); a 16 would fail closed as a refusal, never as success, so
> the exit-code spec's "16 alone is amber" (R12) has no place here. The sitting's early
> status (§W2-6's W2-SI-03 `exit status <n>`) stays the bare number: mr-gui watches
> `x-terminal-emulator`, and the status is the terminal's, not `mr-sitting`'s, so the
> exit-code spec's §7j decoding (whose probe must run the file whose status is read)
> does not apply. This is an erratum to the exit-code spec's §7k ("`sitting_spawn.rs`
> shows the decoded names of `mr-sitting`'s status"), owed to the spec thread. §8.3's
> runs "at mr 922027fe" in "Gating this round" (the sibling-question refusal and the
> "create needs a key for every seat" refusal, each quoted there as "exit 1") are dated
> and not run again: at 9131377b mr-codec builds the first as a usage failure (64,
> `Failure::usage`) and the second as an invalid input (2, `Failure::invalid`), read in
> its `app/create.rs`. The path call always attests, so it meets only the second.

**"Show details"** [D24-E20] (signet walk 2, W-6, W-21, W-26; PROVISIONAL owed-to-brian,
P-23). On Create's steps and Restore's step 5, mr's text that a plain summary stands for is behind a disclosure
built as the Node form's "Show details" (§4.2.1 "Layout"): a button labelled "Show details",
spoken as a button that can expand and is collapsed, which reads "Hide details" (expanded)
while open and shows its content under it; pressed again, it hides the content and reads
"Show details". Step 5's disclosures name what they show ("Show this kit's notes", §8.3) and
read "Hide" in place of "Show" while open, as "Show the letter table" does (step 2). Each
disclosure is closed when Refugium starts, keeps its own state for the
session (also while its content changes, and when its step is left and opened again) and
makes no call. The button is not a selectable block (a control's label); what it shows keeps
the look and block rule it has without it (§5.5). §8.3 says where each disclosure stands and
what it holds (steps 1, 3, 4 and 5); §12.1 step 5 says Restore's [W3a-E2]. A `warning: ` line of a panel inside a disclosure is also
shown above the disclosure's button ("Warnings above the fold", below) [D24-E35 (a)].

**Warnings above the fold** [D24-E35 (a)] (Brian 2026-10-25: mr's `warning: ` lines show
above the "Show details" fold, not only inside it; PROVISIONAL owed-to-brian, P-25 to P-27).
On Create's step 3 (the path call, whatever its result) and step 4 (a code 1 or code 2 Mint
result before Minted, and "This Mint was refused"), "the warning lines" of a result are the
lines of its panel that begin `warning: `, in the panel's order, except mr's set-end line
(the pattern of §8.3's Minted item 5, `mr_codec::guard::set_end_warning`), which shows only
in the panel there too (P-27). They stand outside the result's "Show details", directly above
its button, after the result's other parts (P-25); §8.3 names each place. Each is mr's
whole line, verbatim, its `warning: ` included, and its own selectable block (§5.5
[D24-E30]: each amber notice is its own block, with its icon), spoken as its text (P-26).
Each has the look of Minted's item 5 lines and of a refusal's failure lines: an amber
notice at `body-min` [D24-E33 (2)], IBM Plex Sans 14 px, weight 400, `amber`, with the
warning icon (14 px, `amber`) (P-26). The panel keeps every line (nothing in it is dropped),
so with the disclosure open each such line shows twice: above the button and in the panel. A
result whose panel holds no `warning: ` line but the set-end line has none. Why the prefix
stays: §4.1.1 shows mr's text unreworded, as the failure lines keep `mr: ` and Minted's item
5 lines keep `warning: `; the icon has no accessible text (`Icon` is `accessible-role: none`),
so the prefix is what tells a screen reader the line is mr's warning; and the line reads as
it does in the panel and in its "Copy all". Why Plex Sans and not Plex Mono: §5.2's
verbatim-text row lists the texts it covers (the panel, the letter table, step 3's path
line, step 5's kit and checklist lines), and an amber notice holding one of mr's lines (a
failure line, a Minted warning line) is drawn as a notice. The Minted section's own warning
lines stay as §8.3's item 5 places them.
On Restore's step 5 [W3a-E2] the warning lines of verify's panel, export's panel and an
interrupted Check's verify panel stand outside its "Show details", after the step's state
and lead lines and before Set id (§12.1 step 5), the same way (each mr's whole line, its own
amber selectable notice); no tip note follows them (Restore's tip is the node's).

**The note under a tip warning** [D24-E35 (c)] (Brian 2026-10-25; ratified 2026-10-25,
Brian: "One note under last tip warning in each block", P-28). mr's tip warning lines are the
`warning: ` lines of mr's tip check (not mr's test-chain line, which names no flag): a warning line
that begins `warning: tip height `, `warning: the tip's time is ` or `warning: this release's
anchor is ` (mr-codec 922027fe `tip.rs` L236-269 and `TipBelowAnchor`, `error.rs`
L4218-4222; `create` prints them with `Report::warn`, `app/create.rs` L1928-1929). On Create,
at each place that shows tip warning lines outside a disclosure (the warning lines of step 3
and step 4 above, and the Minted section's item 5, §8.3), Refugium shows this fixed note
once, directly under the last tip warning line at that place:
"In Refugium Wallet the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this warning is unexpected, let the node finish syncing and check that it is on the right network, then press Connect again." One note stands at each place however many tip warning lines it shows
(Brian 2026-10-25): with two tip warning lines, the note stands directly under the second and
none under the first; no note stands under any other line, in the panel or anywhere else, and the
panel and its "Copy all" do not hold it. mr's line above it stays verbatim (P-26). The note
has the hint role (§5.2 "Type roles" [D24-E19]: IBM Plex Sans 14 px, weight 400,
`text-muted`), the look of the legend lines, with no icon and not amber, and it is not a
selectable block (a legend, §5.5 [D24-E30], [D24-E32 (10)]). Restore, Balance, Receive and
Send are unchanged (their panels stand in no disclosure), except Restore's step 5, whose
panels stand in one "Show details" (§12.1 step 5) [W3a-E2].

**Where mr names a flag.** mr's texts name its command-line flags. Every screen that
shows a panel also shows, under it, the legend line for each flag the panel's text
contains, from this fixed list (only the lines whose flag occurs):
"`--keys` is the field Plates and key records."; "`--seat-check` is the field Seat
checks."; "`--digest` is the field Card digest."; "`--set-id`: this version does not
ask for it."; "`--seeds`: Refugium never takes a seed on this computer (D13); give
the seat's mk1 plate or key record instead."; "`mr repair`: not part of this version:
re-read the string from the steel and type it again.". A command mr prints in full
(for example `mr verify MR1_CARD …`) is shown as printed: it is the command-line form
of the check this screen runs (except on create's Minted state, below).

On create's Minted state (§8.3 step 4) the legend line for `--seeds` reads instead:
"`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline
computer, typing their own seed at its seeds prompt (`--seeds -`), never on the
command line. Refugium Wallet does not run it and cannot (D13). It must pass before
the first deposit." There, and only there, the commands mr prints are
checks the holders run themselves, not the check this screen ran.

**Create's legend lines** [D24-E29] (signet walk 2, W-21, W-39; PROVISIONAL owed-to-brian,
P-20). Create has no field "Plates and key records", "Seat checks" or "Card digest", so on
Create's steps 3 and 4 these lines read instead. Before Minted (step 3's path call, a refused
or usage Mint, and "This Mint was refused"): "`--keys` is the Key record field of each seat
at step 3."; "`--seat-check`: Create does not ask for it."; "`--digest`: Create does not ask
for it."; the `--set-id`, `--seeds` and "`mr repair`" lines as above. On the Minted state:
"`--keys` (in the kit notes): the
mk1 plates or key records each holder gives `mr` at their own kit."; "`--seat-check` (in the
kit notes): the seat-check values each holder's kit notes give."; "`--digest` (in the kit
notes): this card's digest, shown above as Card digest."; "`--set-id` (in the kit notes):
this card's set id, shown above as Set id."; `--seeds` as in the paragraph above; "`mr
repair`" as above. Restore, Balance, Receive and Send keep their lines. (At mr 922027fe,
step 3's path call prints `--keys` only, and the example's Minted text names `--keys`,
`--seat-check`, `--digest`, `--set-id` and `--seeds`; run 2026-10-22.)

### 4.2 Networks, profiles and the node [B-I7, A-I2, B2-I1, B2-I12]

- **One network per profile.** A profile is one Bitcoin network with its own encrypted
  file, node connection and setups. The start screen picks the profile; totals, setups
  and exports never cross profiles. Create offers mainnet, signet and (Advanced)
  testnet and regtest. The Refugium purpose number 270028 is on the card (mr1 PR 35),
  so mainnet mints like any other network. A library run with no network is a mainnet
  run, so the app passes the profile's network on every library call [P-E1].
- **Network band.** A non-mainnet profile shows a persistent band in the `network`
  token (§5.1) naming the network. Units: mainnet BTC, signet sBTC, testnet tBTC,
  regtest rBTC.
- **One node.** The only network peer is the user's own Bitcoin Core node over RPC: a
  `127.0.0.1` (Core has no JSON-RPC over a local socket), or a remote node only over
  Tor or an SSH tunnel after the
  user acknowledges that its operator learns every address of the setup. Cookie
  authentication by default; a stored password lives in the encrypted file (§10.3). No
  other server, no telemetry, no auto-update. Core 26.0 or newer (miniscript in
  taproot leaves); an older node is refused by name. Descriptors are imported split
  by chain, since Core before 29.0 refuses the `<M;N>` form (bitcoin/bitcoin PR
  22838, milestone 29.0) [P-E3, R20-N3].
- **Finding the node** (framework addendum P-15) [C2-I11]. The cookie is in the
  network-specific data directory (Core resolves a relative `-rpccookiefile`, default
  `.cookie`, against it), or wherever `-rpccookiefile` names. On Windows, Core 28.0
  moved the default data directory from `AppData\Roaming\Bitcoin` to
  `%LOCALAPPDATA%\Bitcoin` (`AppData\Local\Bitcoin`) and keeps using the old one when it
  exists, so the app checks both. An unreadable cookie gives a clear error and offers
  the `rpcauth` path. The chain map keeps `test` (testnet3) and `testnet4` apart, as
  Core's `getblockchaininfo` names them, and custom signets are told apart (Core 29.0
  and later report `signet_challenge` there; on Core 26.0 to 28.x it comes from
  `getblocktemplate` with rules `["segwit","signet"]`, which on any non-main chain
  skips the not-connected and initial-sync checks, so it works on a freshly started
  private signet: `src/rpc/mining.cpp` at v26.0 L704, L706-710, L768-769 and L944, at
  v28.2 L726-733 and L968, and `src/kernel/chainparams.h` L101, verified by reading the
  source, not by running a node) [UI brainstorm ruling 2026-10-05 09:45Z].
- **Which chain "Testnet" is** [R41-M4; UI brainstorm ruling 2026-10-05 09:20Z]. A
  testnet profile is bound to one chain when it is created and never switches:
  `testnet4` when the node it is created against is Core 28.0 or newer, otherwise
  `test` (testnet3); the chain is shown with the profile, and a node later found on the
  other one is "wrong network for this profile" (node states below). A testnet profile
  created with no node reachable is bound at its first successful connection, before
  any address is shown [RC28-M2; UI brainstorm ruling 2026-10-05 09:45Z, item 2]. A user whose node
  is Core 26 or 27 sees, in the profile's text: "Your node is Core <v>: this profile
  uses testnet3, which Bitcoin Core 28.0 deprecated; testnet4 needs Core 28.0 or
  newer." The consequence for the node floor: `testnet4` exists only from Core 28.0
  (`src/util/chaintype.cpp`: absent at v27.0, present at v28.0, checked), so a Core
  26.0 or 27.x node can serve only a testnet3 profile, and Core 28.0 already marks
  testnet3 deprecated ("Support for testnet3 is deprecated and will be removed in an
  upcoming release", `src/chainparamsbase.cpp` at v28.0, checked), so a testnet3
  profile may lose its node with a later Core release. Mainnet, signet and regtest keep
  the 26.0 floor.
- **Watch wallet** (*default*). A watch-only descriptor wallet in Core holds every
  member of each setup inside its horizon, each descriptor ranged at least over the
  heir's default scan range (0..999), so the dashboard and an heir's scan agree. The
  wallet gets a neutral name (never "Refugium" or the setup name). The app checks at
  connect that Core supports miniscript descriptor wallets and refuses older versions
  with the version it needs. Shown once, in words: Core's wallet file then holds every
  xpub, balance and transaction of the setup, unencrypted [B2-M4]. Import and rescan
  show progress.
- **Node states**, each with its own text and no balances: not reachable; wrong
  credentials; wrong network for this profile; initial block download or headers ahead
  of blocks; tip older than 2 hours; pruned below the setup's birth height; wallets
  disabled; rescan in progress (with progress); **this app's tip anchor is old** (mr's
  tip check refuses an honest tip on an old release: mr's texts, advice to install a
  current release, and in Advanced mr's override with its scan warning). "Synced"
  means none of these.
- **The tip** for minting comes from the node (`getblockchaininfo` blocks and
  mediantime), read once at step 4 from a synced node. Without one, minting waits.
- **No node at all.** The dashboard still shows every stored deadline height with its
  estimated date, labelled "estimated, no node", and never an amount.

#### 4.2.1 Connecting to the node, this round (draft 24)

This round has one profile, **Signet**, and stores nothing (no plan A5 profile file):
every value below lives in memory until Refugium closes (MD23-5). The exceptions are
§12.1's scan record (the time a wallet's scan ended, no secret) [D24-E6] and the
remembered cookie files ("Remembered cookie files", below) [D24-E17]. [NT-E1, NT-E6]

**No background watching** (Brian's ruling S1, 2026-10-19). Refugium calls Bitcoin
Core only when the holder acts, and each such action is one **job** ("One Core job at
a time", below): the start-up try of the defaults, the Node screen's Connect and every
node state's Retry, Restore's Check, "Watch this setup" and step 6's Try again, Retry
and Check again, Create's Mint and its consent ticks [D24-E1], opening Balance or Receive and their Refresh, and
Send's "Build PSBT". No call is made on a timer: nothing polls, re-reads or retries by
itself, and an amount or address on screen changes only when the holder opens its
screen or presses Refresh (§12.2). Step 6's elapsed-time display (§12.1, after item 8)
is redrawn from this computer's clock and makes no call (Why: Brian's ruling MD24-2,
2026-10-19, asks for a local display only).

**Screen "Node".** Opened from the start screen's "Connect to your node" and from
any screen that needs the node while it is not Synced. Fields:

| Field | Value |
|---|---|
| Address | `127.0.0.1`, shown, not editable |
| Port | number, default `38332` (Core's signet RPC port, `src/chainparamsbase.cpp` at v31.1 L50). In a mainnet window `8332`, and the default cookie file is `.cookie` in Core's data folder itself |
| Sign in with | "Cookie file", shown, not editable: user name and password sign-in is not in this round (Brian 2026-10-19, replacing PMD-5's recommendation: "we probably need to support RPC user and RPC password as well as cookie... eventually"; it waits for U1's secret handling, FOLLOWUPS `gui-rpc-user-password-signin`) |
| Cookie file | a path, default the most recent remembered cookie file ("Remembered cookie files", below) whose file exists now [D24-E17]; else the first that exists of: Linux `~/.bitcoin/signet/.cookie`; macOS `~/Library/Application Support/Bitcoin/signet/.cookie`; Windows `%APPDATA%\Bitcoin\signet\.cookie`, then `%LOCALAPPDATA%\Bitcoin\signet\.cookie` (Core 28.0 keeps the old `%APPDATA%` directory when it exists, so on an upgraded node that path is the live one; §4.2 "Finding the node"). When none of this system's paths exists (Bitcoin Core has not started yet), the default is this system's first path, except on Windows, where it is the `%APPDATA%` path when the directory `%APPDATA%\Bitcoin` exists and otherwise the `%LOCALAPPDATA%` path (Core 28.0 and later choose their data directory so: `src/common/args.cpp` at v28.0 L705-712, at v31.1 L764-771; Core 26.0 and 27.x always use `%APPDATA%\Bitcoin`, `src/common/args.cpp` at v26.0 L693, at v27.0 L692, and their cookie is found at the next Connect once they run); except that when none of this system's paths exists and a cookie file is remembered, the default is the most recent remembered cookie file [D24-E17]. Until the holder edits the field, every Connect resolves the default again when it starts, and the field shows the path it resolved |

**Layout** [D24-E13]. The form is one column, centred in the width it is given: on the
Node screen the window's width less 32 px on each side; on Restore step 1, which shows
the same form (§12.1), the step's own width. The column is 720 px wide, or that whole
width when it is less than 720 px. Its width is set, never taken from its content, so it
is the same before and after a Connect, whatever text the state shows. Each field, text
and button row fills the column's width; every text wraps inside it, and a long word (a
path, a hex string) breaks anywhere rather than widen the column. Top to bottom: the
page title "Node"; the first-run line, when it shows ("Remembered cookie files", below);
the line "Network: signet"; the fields of the table above, each with its notes under it
("Which values a job uses", below); the list "Cookie files that worked before:", when it
shows (below); Connect, with the running job's line beside it; while the node is Synced,
the Connected line and, on the Node screen, "Continue to <place>" ("Connected", below),
and in every other state the state's text and "Retry" (Not connected has neither);
last, "Show details", while the latest Connect has given a signet challenge line (the paragraph "The node's signet
challenge", below). "Show details" is a button, spoken as a button that can expand and
is collapsed, which becomes "Hide details" (expanded) when pressed and shows the signet
challenge line under it; pressed again, it hides the line and reads "Show details". It is
closed when Refugium starts, keeps its state for the session and makes no call. ("Network:
signet" and the challenge under "Show details" are PROVISIONAL owed-to-brian, P-4.) The
line "Network: signet" has a note's look (Plex Sans, `body-min`, `text-muted`) [D24-E32 (19)].

**Connected** [D24-E16]. While the node state is Synced, the form shows under Connect,
after a check-mark icon in `ice`: "Connected to Bitcoin Core <major>.<minor> on signet,
synced to block <blocks>.", where `<major>.<minor>` is the latest Connect's
`getnetworkinfo` `version` as check 4's text writes it (310100 is 31.1) and `<blocks>`
the latest Connect's tip height (`getblockchaininfo` `blocks`) with thousands separators
(327,410). The check mark is the app's own (`M5 12l5 5 9-10`), 14 px, stroke `ice`, placed
as an amber notice's icon, and the text is Plex Sans, `body-size`, `text` [D24-E32 (4)].
On the Node screen, but not on Restore step 1 (Restore's own Continue goes on
from there), a primary button follows it: "Continue to <place>", which opens the screen
that was shown when the Node screen opened. It makes no call itself; the screen it opens
does what opening it does (opening Balance or Receive reads, §12.2). The Node screen opens
from the start screen ("Connect to your node"), from the "Connect to your node" of Create
steps 3 and 4, Balance, Receive and Send, and after the start-up try (rows N3 to N5) from
whichever screen is shown when that try ends; when that try ends while the Node screen is
shown, the place stays the one recorded when it opened [D24-E32 (1)]. The labels: the start screen, "Continue to
the start screen"; Create (§8.3), "Continue to Create a setup"; Restore (§12.1), "Continue
to Open a setup from its plates"; Balance, "Continue to Balance"; Receive, "Continue to
Receive"; Send, "Continue to Send"; any other screen, "Continue to the start screen", and
the button opens the start screen. Create and Restore keep their step and every entry
through the round trip. When a Connect started on the Node screen (its Connect or its
Retry) gives Synced, the keyboard focus moves to "Continue to <place>"; while the node is
Synced, Connect is drawn as a secondary button. The focus moves only when the Node screen
is shown as that Connect gives Synced; after the holder has left it, no focus moves, then
or later [D24-E32 (2)]. (The Connected line and the labels are PROVISIONAL owed-to-brian,
P-2.)

**Remembered cookie files** [D24-E17] (Brian 2026-10-21: "We should remember all
previously successful cookie paths"). The file `cookie-paths` in Refugium's config folder
(the scan record's folder, §12.1 "The scan record") holds every cookie-file path a
Connect used when it gave Synced, most recent first. Its first line is `refugium cookie
paths 1`; then one path per line, as the Connect used it, no two equal. Each line, the
last included, ends in `\n` when Refugium writes it. Reading, a line ends at `\n` and a `\r`
just before it is dropped; the last line counts with or without `\n`; a blank line, a line
holding a `\r` and a line equal to an earlier one are skipped; a file that is not valid
UTF-8 is a file that cannot be read. A line break in a path is `\n` or `\r` [D24-E32 (3)].
When a Connect
gives Synced (row N2; the start-up try too), its path moves to the top of the list,
added if absent; Refugium creates the config folder when it is missing, writes
`cookie-paths.tmp` beside the file, then renames it over `cookie-paths`. It takes no lock:
two Refugium processes can only lose a remembered path, and the file decides no scan and
no amount. A path that is not valid UTF-8, or that holds a line break, is not remembered.
Refugium reads the file once, when it starts, before the start-up try; after that the list
is the one Refugium last wrote. A file that cannot be read, or whose first line is not
`refugium cookie paths 1`, counts as holding no path, and the next write replaces it with
the first line and that one path. When the file cannot be written Refugium says nothing
and keeps the list in memory for the session. It holds no secret. Nothing else writes it,
but "Forget".
Under Cookie file, while the list holds a path other than the field's text, the form shows
"Cookie files that worked before:", then one row per such path, most recent first: the
path (selectable, §5.5 [D24-E30]; Plex Mono, breaking anywhere), a button "Use this file"
(spoken "Use <path>") and a button "Forget" (spoken "Forget <path>"). The path is on its
own line, as wide as the column, and the two buttons are under it, from the column's left
edge [D24-E32 (20)]. The heading has a field label's look (Plex Sans, `body-min`,
`text-muted`) and is not selectable [D24-E32 (19)]. "Use this file" puts
the path in Cookie file as an edit, as if the holder had typed it: it makes no call (the
holder presses Connect; while Synced, the field's note "Not used until you press
Connect." shows when the path differs from the latest Connect's). "Forget" removes the path from the list and the file, and makes no call. Both are
disabled while a job runs, as the fields are ("One Core job at a time", below). (The list,
"Use this file" and "Forget" are PROVISIONAL owed-to-brian, P-3.)
**The first-run line.** When no cookie file was remembered when Refugium started and the
start-up try gave Node not reachable with reason U1, the form shows above "Network:
signet": "Refugium needs your Bitcoin Core node, running on signet on this computer. It did
not find the node's cookie file where Bitcoin Core keeps it by default." It is body text
(Plex Sans, `body-size`, `text`), with no icon and not amber [D24-E32 (19)]. It goes when the
next Connect starts. (PROVISIONAL owed-to-brian, P-5.)

**Which values a job uses** (review r1 I-3). A Connect uses the Node screen's Port and
Cookie file as they are when it starts. Every other job uses the port and the
cookie-file path of the latest Connect, which gave Synced (a job other than a Connect
runs only while the node is Synced: §12.1 rows E4, E5 and E6, §8.3's Mint gating, §12.2's
reads and §12.3's Send). Editing a field changes nothing until a Connect runs (the Node
screen's Connect or any Retry, §12.1 row E25). While the node is Synced and Port or
Cookie file differs from the value the latest Connect used, the Node screen shows under
that field: "Not used until you press Connect."

**Connect.** A Connect is a job that runs the checks below in this order, stopping at
the first that fails, and gives that check's state (table "Node states", below);
"Synced" means checks 1 to 9 passed. At start, Refugium runs one Connect with the
defaults without asking; the Node screen opens only when it does not give Synced. The
Node screen's "Connect", and the "Retry" of every node state, run a Connect with the
Node screen's values. Refugium sends JSON-RPC 1.0 requests (no `jsonrpc` member).
Core then answers an RPC error with HTTP 500, or 404 for -32601 (`src/httprpc.cpp` at
v31.1 L41-58; run on Core 31.1 regtest: an unknown method gives HTTP 404 and a
not-loaded wallet HTTP 500, each with the JSON-RPC error in the body). Refugium reads
every reply's body first: a body that is a JSON-RPC reply with a non-null `error` is
classified by that error's `code` and `message` (checks 2a and 8, and "Replies after
Connect" below), whatever the HTTP status.

| # | Check | State when it fails | Text |
|---|---|---|---|
| 1 | The cookie file is a readable regular file of at most 4096 bytes | Node not reachable | reason U1 or U1a (below) [D24-E15] |
| 2 | An HTTP connection to 127.0.0.1:<port> answers: not no reply (the connection is refused, its 10-second connect timeout passes, or it closes before a reply), and not an HTTP 503 reply whose body is not a JSON-RPC reply | Node not reachable | reason U2 (no reply) or U3 (HTTP 503) |
| 2a | `getnetworkinfo` does not return JSON-RPC error -28 (`RPC_IN_WARMUP`, `src/rpc/protocol.h` at v31.1 L50) | Node not reachable | reason U4 |
| 3 | `getnetworkinfo` is not refused for credentials (HTTP 401) | Node not reachable | reason U5 |
| 4 | `getnetworkinfo` `version` is 260000 or more | Node too old | "Your node is Core <major>.<minor>. Refugium needs Core 26.0 or newer." |
| 5 | `getblockchaininfo` `chain` is `signet` | Wrong network | "This node is on <chain>, not signet. Start it with `-signet`, then press Retry." |
| 6 | `initialblockdownload` is false and `headers` equals `blocks` | Syncing | "Your node is still syncing (block <blocks> of <headers>). Press Retry when it has caught up." |
| 7 | the tip's `time` is at most 2 hours before this computer's clock | Tip old | "Your node's newest block is more than 2 hours old. Check its connection to peers, then press Retry." |
| 8 | `listwallets` is not refused as an unknown method (JSON-RPC error -32601) | Wallets disabled | "Your node runs with wallets disabled. Restart it without `-disablewallet`, then press Retry." |
| 9 | `getblockchaininfo` `pruned` is false | Pruned | mr's line, verbatim: "an unpruned node (a timestamp-0 rescan over pruned blocks fails, \"Rescan failed for descriptor with timestamp 0 … could be caused by pruning\", and a pruned node cannot see funds confirmed before its prune height)" (`crates/mr-codec/src/export.rs:1181`), then "Refugium needs an unpruned node." |

At Connect, any other failure of a call in checks 2a to 9 (an HTTP reply whose body
is not a JSON-RPC reply, or an RPC error other than those above) gives the state
**Node error**: "The node at 127.0.0.1:<port> answered with an error: <the HTTP
status, or the RPC error's code and message, verbatim>." Every state but Synced
shows "Retry", which runs a Connect; none re-runs by itself.

**Node not reachable** (one state, ruling S1). It is given by checks 1, 2, 2a and 3 at a
Connect and by rows R1 to R4, R12 and R13 of "Replies after Connect" on any later call.
On the Node screen, on the status bar's state (on every screen but the Node screen and
Restore step 1, which show the text and Retry themselves: there the status bar shows the
state's name only) [D24-E14, walk2 r1 I-2], and in place of every amount and address on every screen that shows
node data, its text is "Refugium cannot reach Bitcoin Core: <reason>. Press Retry when
Bitcoin Core is running.", with "Retry"; reasons U1 and U1a give the whole text instead,
which carries its own actions [D24-E15]. The reason is the one the check or row names:

| Reason | When | Reason text |
|---|---|---|
| U1 | the cookie file does not exist (check 1, or before a later request: row R12): reading it fails with error kind `NotFound` [D24-E15] | the whole state text is: "Refugium cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin Core is not running on signet, start it with `-signet` and `-server`, then press Retry. If it is running on signet but was started without `-server` (the Bitcoin Core app needs `-server`, `server=1` in its `bitcoin.conf`, or its option "Enable RPC server"), restart it with that, then press Retry. If it is running on signet with `-server`, it keeps its files in another folder: on the Node screen, put in Cookie file the file `signet/.cookie` inside the folder it was started with (its `-datadir`), or the file its `-rpccookiefile` names, then press Connect. A Bitcoin Core started with `-rpcpassword` writes no cookie file, and Refugium signs in with the cookie file only in this version." |
| U1a | the cookie file exists but cannot be read (check 1, or row R12): reading it fails with any other error, or the path is not a regular file, or the file holds more than 4096 bytes [D24-E15] | the whole state text is "Refugium cannot reach Bitcoin Core: it cannot read the cookie file <path> (<the error's text, as the system gives it; Refugium's own texts are `expected a regular cookie file` for a path that opens successfully but is neither a regular file nor a folder (an open failure keeps the OS error), and `cookie file exceeds 4096 bytes` for a file of more than 4096 bytes>)." and then, when <path> is a folder (whatever the error): " This is a folder: Cookie file needs the file `.cookie` in the `signet` folder inside the folder Bitcoin Core was started with (its `-datadir`). Put that file in Cookie file, then press Connect."; else, when the error is a permission refusal (error kind `PermissionDenied`): " Run Refugium as the user that runs Bitcoin Core, then press Retry."; else: " Put in Cookie file the cookie file Bitcoin Core wrote, then press Connect." |
| U2 | no HTTP reply (check 2, row R4) | "no node answers at 127.0.0.1:<port>. Start Bitcoin Core with `-signet` and `-server`, or correct the port" (the shown text has no backticks: SPEC_screens_plan E23) |
| U3 | an HTTP 503 reply whose body is not a JSON-RPC reply (check 2, row R4; Core shutting down: `src/httpserver.cpp` at v31.1 L283, L295) | "Bitcoin Core is shutting down" |
| U4 | JSON-RPC error -28 (check 2a, row R2) | "Bitcoin Core is starting: <its error message, verbatim>" |
| U5 | HTTP 401 (check 3, row R1) | "Bitcoin Core at 127.0.0.1:<port> refused the sign-in from the cookie file <path>: check that the port belongs to the node that wrote this cookie file, then press Connect." |
| U6 | JSON-RPC error -18 (row R3; after a Connect only) | "Bitcoin Core has not loaded this setup's wallet: it has restarted" |
| U7 | before a request, the cookie file holds a cookie other than the one the latest Connect read (row R13; after a Connect only) | "Bitcoin Core has restarted since Refugium connected" |

Why U1 and U1a [D24-E15]: draft 24's one U1 text named one cause, Bitcoin Core not
running, and one action, Retry, which can never succeed while Core runs with another
data directory (signet walk 2, W-1). Bitcoin Core writes `.cookie` in the network folder
of its data directory (`signet` on signet), or where `-rpccookiefile` says, a relative
name joining that network folder (`src/rpc/request.cpp` at v31.1 L83-96,
`src/common/config.cpp` L226-232, `src/chainparamsbase.cpp` L50); it writes none under
`-rpcpassword` (`src/httprpc.cpp` L245-269), and only with `-server`, which `bitcoind`
sets by itself and the `bitcoin-qt` app does not (`src/bitcoind.cpp` L184, `src/init.cpp`
L1558); the app's option "Enable RPC server" sets `server`
(`src/qt/forms/optionsdialog.ui` at v31.1 L190-195, `src/qt/optionsmodel.cpp` L45).
So with `-datadir=X -signet` the cookie is `X/signet/.cookie`. A folder in
Cookie file is told apart from a permission refusal by the path, since on Windows
opening a folder can fail as "access denied" too. (The texts of U1 and U1a are PROVISIONAL
owed-to-brian, P-1.)

**Replies after Connect.** Once a Connect has given Synced, every reply to every call
of every other job is classified by this table: the first row that matches decides,
and no other text of this spec classifies such a reply. (A Connect's own calls are
classified by the checks table above.) With cookie sign-in, Refugium reads the cookie
file again before every request and sends the request only when the file holds the
cookie the latest Connect read (rows R12 and R13; "The node at each job's start",
below). "Step 6's kept results" are step 5's results (the set id that names N
and the export's `WatchDescriptor`s) that the latest run of §12.1 step 6 started in
this session used, while no later change to an input of §12.1's steps 2 to 4, Connect
or row R1 to R4, R12 or R13 has cleared them and that run did not end at item 3's "Back"
(§12.1 table "Step 6's run state", rows E1, E5, E8, E18 and E25).

| Row | Reply | Calls it applies to | Action | Screen and text | Step 5 and 6 results |
|---|---|---|---|---|---|
| R12 | none: the cookie file cannot be read before a request, so no request is sent | every call | the job ends with no result, and the node state is **Node not reachable** (§12.1 row E18) | Node not reachable, reason U1 or U1a [D24-E15] | cleared (ruling (B), §12.1 row E18); the session fact "scanned" stays [D24-E6] |
| R13 | none: before a request, the cookie file holds a cookie other than the one the latest Connect read, so Bitcoin Core has restarted since that Connect ("The node at each job's start", below), and no request is sent | every call | as R12 | Node not reachable, reason U7 | as R12 |
| R1 | HTTP 401 (a request with an old cookie, or with credentials the node no longer takes, is refused before any RPC runs: `src/httprpc.cpp` at v31.1 L115, L131) | every call | as R12 | Node not reachable, reason U5 | as R12 |
| R2 | JSON-RPC error -28 (`RPC_IN_WARMUP`: Core restarted and is still starting; it answers every method so until its start ends, `src/rpc/server.cpp` at v31.1 L485-489) | every call | as R12 | Node not reachable, reason U4 | as R12 |
| R3 | JSON-RPC error -18 ("Requested wallet does not exist or is not loaded", `RPC_WALLET_NOT_FOUND`, `src/rpc/protocol.h` at v31.1 L80: N is created with `load_on_startup` false, so a restarted Core has not loaded it) | every call except a run's `loadwallet` (row R8) | as R12 | Node not reachable, reason U6 | as R12 |
| R4 | no HTTP reply (the connection is refused, its 10-second connect timeout passes, or it closes before a reply), or an HTTP 503 reply whose body is not a JSON-RPC reply (Core shutting down: `src/httpserver.cpp` at v31.1 L283, L295; a restart in progress, not a refusal) | every call | as R12 | Node not reachable, reason U2 (no reply) or U3 (HTTP 503) | as R12 |
| R6 | JSON-RPC error -35 (`RPC_WALLET_ALREADY_LOADED`, "Wallet \"<N>\" is already loaded.", `src/wallet/rpc/wallet.cpp` at v31.1 L261) | `loadwallet` (§12.1 step 6 item 3) | the run goes on at item 4 (row E20) | step 6's own | the run keeps its inputs |
| R8 | any other JSON-RPC error, among them -18 from `loadwallet` (a failure to load N), -4 "Wallet already loading." from `loadwallet` (another client is loading N: `src/wallet/wallet.cpp` at v31.1 L368, `RPC_WALLET_ERROR`), -4 "Wallet is currently rescanning. Abort existing rescan or wait." from `importdescriptors` and `rescanblockchain` (`src/wallet/rpc/backup.cpp` at v31.1 L368, `src/wallet/rpc/transactions.cpp` L856), -1 "Rescan aborted by user." from `importdescriptors` (`src/wallet/rpc/backup.cpp` L413) and -1 "Rescan aborted." from `rescanblockchain` (`src/wallet/rpc/transactions.cpp` L907), after `abortrescan` or a node shutdown, and -4 with any other message; or an HTTP reply whose body is not a JSON-RPC reply | a run's calls (§12.1 step 6, items 2 to 7) | the run ends in the state **Core refused**, with "Retry", which runs step 6 again from item 2 (rows E22 and E6) | "Bitcoin Core refused <method>: <error.message>" verbatim (for a body that is not a JSON-RPC reply: the HTTP status) | kept; Retry uses them |
| R9 | as R8 | `walletcreatefundedpsbt` (§12.3) | Build ends in the state **Not built** (§12.3; §12.1 row E33) | "Bitcoin Core refused: " and its error message verbatim (the HTTP status for a body that is not a JSON-RPC reply) | unchanged |
| R10 | as R8 | every other call of a job that is not a run (Restore's Check's and Create's Mint's tip reads, the calls of §12.2's Balance and Receive reads, §12.3's calls other than `walletcreatefundedpsbt`) | the job ends with no result (§12.1 row E24); the node state stays Synced | "Bitcoin Core answered <method> with an error: <the RPC error's code and message, verbatim>." (for a body that is not a JSON-RPC reply: the HTTP status) in place of that job's result, with the job's own button (Check, Mint, Refresh, Build PSBT) enabled again | unchanged |
| R14 | a `getblockchaininfo` result (its `error` null) on which check 5, 6 or 7 of the checks table fails | the first call of a Check, a Mint, a Balance read, a Receive read and a Build ("The node at each job's start", below) | the job ends with no result (§12.1 row E34); the node state stays Synced | that check's text with "press <button>" for "press Retry", `<button>` being the job's own button (Check, Mint, Refresh, Build PSBT): "This node is on <chain>, not signet. Start it with `-signet`, then press <button>.", "Your node is still syncing (block <blocks> of <headers>). Press <button> when it has caught up." or "Your node's newest block is more than 2 hours old. Check its connection to peers, then press <button>.", in place of that job's result, with the job's own button enabled again | unchanged |
| R11 | a JSON-RPC reply whose `error` is null | every call | its result is used | the call's own | unchanged |

In none of the states of rows R1 to R4, R8 to R10 and R12 to R14 is step 6's Watching
reached or any amount shown.

**One Core job at a time** (Brian's ruling (A), 2026-10-19). Every call Refugium
makes to Bitcoin Core belongs to exactly one job, and at most one job runs:

| Job | Started by | Its Core calls, one after another | Its line |
|---|---|---|---|
| Connect | the start-up try; the Node screen's Connect; a node state's Retry | checks 1 to 9 | "Refugium is connecting to Bitcoin Core." |
| Check | Restore step 5's Check (§12.1) | `getblockchaininfo` (the tip; checks 5 to 7, row R14), between `api::verify` and `api::export` | "mr is checking this setup. Restore's card, plates and seat checks can change when it ends." [D24-E9] |
| Run | "Watch this setup", Try again, Retry and Check again (§12.1 step 6) | step 6's items 2 to 7 | "Bitcoin Core is setting up this setup's wallet. Restore's card, plates and seat checks can change when it ends." [D24-E9] While the run waits at item 3's screen for the holder's answer (§12.1 rows E7 and E8): "Refugium is waiting for your answer about Bitcoin Core's wallet file: open Restore, step 6, and press 'Create the wallet' or 'Back'. Restore's card, plates and seat checks can change after that." [D24-E5, D24-E9] |
| Mint | Create step 4's Mint, and a consent tick at step 4 (§8.3 "Consents at step 4") [D24-E1] | `getblockchaininfo` (the tip; checks 5 to 7, row R14), then `api::create` | "Refugium is minting the card." |
| Balance read | opening Balance; its Refresh (§12.2) | `getblockchaininfo` (checks 5 to 7, row R14), `getwalletinfo`, `listunspent`, `getbalances` | "Refugium is reading this setup's amounts from Bitcoin Core." |
| Receive read | opening Receive; its Refresh (§12.2) | `getblockchaininfo` (the tip; checks 5 to 7, row R14), `deriveaddresses` and `getreceivedbyaddress`, then `api::address` | "Refugium is finding an unused address." |
| Build | Send's "Build PSBT" (§12.3) | `getblockchaininfo` (the tip; checks 5 to 7, row R14), `validateaddress`, `getaddressinfo`, the change address's calls (as a Receive read's after its tip read, at Build's tip), `listunspent`, `walletcreatefundedpsbt`, `decodepsbt` | "Refugium is building the PSBT." |

While a job runs, every input that starts a job is disabled, with the running job's
line beside it: the Node screen's Connect, every Retry, Restore's Check, "Watch this
setup", Try again and Check again, Create's Mint and step 4's consent ticks [D24-E1], Balance's and Receive's Refresh, and
"Build PSBT"; so are the Node screen's fields and Restore steps 2 to 4's fields (§12.1
row E2). Opening Balance or Receive while a job runs reads nothing (§12.2). A job
ends when its last call has returned, or when a row of "Replies after Connect" ends
it on the reply to one of its calls. So no call is ever in flight outside the job
that made it, and no reply ever arrives for a job that has ended.

**The node at each job's start** (review r1 I-1 and I-2). Two rules keep a job from
acting on a node that has changed since the latest Connect. Both run inside the job the
holder started, never on a clock:

- *A restart.* A Connect reads the cookie file once, at check 1, and signs each of its
  requests with that cookie. Before every request of every other job, Refugium reads
  the cookie file again (at the latest Connect's path, "Which values a job uses") and
  sends the request, signed with that cookie, only when the file holds exactly the
  cookie the latest Connect read. When the file cannot be read, row R12 decides; when
  it holds another cookie, Bitcoin Core has restarted since that Connect, and row R13
  decides. Either way no request is sent. Bitcoin Core writes a new random cookie each
  time it starts (`GenerateAuthCookie`, `src/rpc/request.cpp` at v26.0 L83-87 and at
  v31.1 L104-107) and removes the file when it stops (`DeleteAuthCookie` from
  `StopRPC`, `src/rpc/server.cpp` at v26.0 L316 and at v31.1 L297). Run on regtest with
  Core 26.0, 28.4, 29.4 and 31.1: after `stop` the cookie file is gone; after the
  restart it holds another cookie, and the old cookie gets HTTP 401.
- *Sync and tip age.* The first Core call of a Check, a Mint, a Balance read, a
  Receive read and a Build is `getblockchaininfo` (jobs table), and checks 5, 6 and 7
  of the checks table apply to its reply: when one fails, row R14 decides (the job
  ends with no result, the node state stays Synced, and the check's text shows in
  place of the job's result). A Connect runs those checks itself. A run (§12.1 step 6)
  does not: it shows no amount, and every Balance read, Receive read and Build after it
  applies them.

Why: ruling S1 removed every re-check between jobs, so draft 24 let a job read a tip
hours old after the computer slept or the node lost its peers and show its amounts as
current (review r1 I-1), and let a Core restart that no reply showed keep "scanned", so
a wallet whose scan the shutdown cut short could reach Watching and show amounts (I-2;
at v31.1 a shutdown ends `importdescriptors`' scan as `USER_ABORT`, which
`RescanFromTime` ignores, so the call returns `success` true: `src/wallet/wallet.cpp`
L1823-1824 and L1999-2001, `src/wallet/rpc/backup.cpp` L409-413). Both rules run at the
start of the holder's own job and add no timer or poll, so S1 and ruling (A) hold; the
restart rule compares the cookie, which needs no Core call and no clock (Core's
`uptime` follows the system clock up to Core 30.x, `src/rpc/server.cpp` at v26.0 L205,
and a steady clock from 31.0, at v31.1 L187 and `src/common/system.cpp` L131-134; run
on regtest: `setmocktime` one day ahead moves `uptime` by 86,400 seconds on Core 26.0,
28.4 and 29.4 and leaves it on 31.1).

**A Connect clears the results, not the scan** (Brian's ruling (B), 2026-10-19, as
the rescan ruling of 2026-10-21 changes it [D24-E6]). A Connect (§12.1 row E25) and a
reply of rows R1 to R4, R12 or R13 (§12.1 row E18) clear steps 5 and 6's results,
kept results included, so the holder presses Check and "Watch this setup" again. They
leave the session fact "scanned": a scan that ended stays ended through a Core restart
or a Connect, and a scan a restart cut off never set it. No run rescans by itself:
when "scanned" does not hold, the run offers a rescan (§12.1 item 5a). §12.1's table
"Step 6's run state" is the one place that decides what each event does to a run, a
Check and those facts.

**Node states** (one table; each row one outcome):

| Row | Before | Event | After |
|---|---|---|---|
| N1 | Refugium starts | none | a Connect with the defaults runs (the start-up try) |
| N2 | a Connect runs | checks 1 to 9 pass | **Synced**; the session tip is that Connect's tip (below) |
| N3 | a Connect runs | check 1, 2, 2a or 3 fails | **Node not reachable**, with that check's reason; after the start-up try, the Node screen opens |
| N4 | a Connect runs | check 4, 5, 6, 7, 8 or 9 fails | that check's state, with its text and "Retry"; after the start-up try, the Node screen opens |
| N5 | a Connect runs | a call of checks 2a to 9 fails otherwise | **Node error**, with "Retry"; after the start-up try, the Node screen opens |
| N6 | Synced, a job other than a Connect runs | a reply of row R1 to R4, or row R12 or R13 | **Node not reachable**, with the row's reason (§12.1 row E18) |
| N7 | any state, no job runs | the Node screen's Connect, or "Retry" | a Connect runs (§12.1 row E25) |

Before the first Connect has ended, the state is **Not connected**. No other event
changes the node state: a reply of row R6, R8 to R11 or R14 leaves it as it is,
editing a Node screen field leaves it as it is ("Which values a job uses"), and nothing
changes it between jobs.

Run on Core 31.1 regtest (draft 23's fold r3, and again at fold r4): after `stop`, a
request gets no reply (connection refused) and the cookie file is gone; right after
the restart, `getwalletinfo` on N gave -28 "Loading banlist…" (HTTP 500), then -18;
the old cookie gets HTTP 401 and the new cookie differs; with a 36-descriptor watch
wallet created with `load_on_startup` false, a second `loadwallet` while the first ran
gave -4 "Wallet already loading." (row R8) and `getwalletinfo` on it -18, and after
the first ended (1,376 ms) `loadwallet` gave -35 "Wallet \"w\" is already loaded."; a
`rescanblockchain` while `importdescriptors` scanned gave -4 "Wallet is currently
rescanning. Abort existing rescan or wait." (row R8); `getreceivedbyaddress` on a bad
address gave -5 "Invalid Bitcoin address" (row R10). The -1 abort texts are from the
v31.1 source only (the abort did not land in a regtest scan short enough to run).

Every connection to the node has a 10-second connect timeout and **no read
timeout**: Refugium waits as long as a call runs (an `importdescriptors` with
timestamp 0 "can take over an hour to complete", Bitcoin Core 31.1's own help
text), so no call is ever abandoned and retried on the client's own clock.

States 6, 7 and 9 let the holder reach every screen that needs no node data; Create's
Mint, Restore's Check and everything after it wait (§4.2 "Amounts and dates are
never invented"). The status bar shows the node state's name. On every screen but the
Node screen and Restore step 1, a state that shows "Retry" (every state but Synced and Not
connected) also shows its text and "Retry" on the status bar, under the name (Brian's
ruling B of 2026-10-21 on the D23-8 fold's STOP 1); while the Node screen or Restore step 1
is shown, the status bar shows the name only, since the screen shows the text and "Retry"
itself (both show the Node form, §4.2.1 "Layout", with the state's text and "Retry")
[D24-E14, walk2 r1 I-2]. The
tip a Check, a
Mint, a Receive read or a Build uses is `getblockchaininfo`'s `blocks` (height) and
`mediantime` (time), read by that job as its first call, which passed checks 5 to 7
("The node at each job's start"; §4.2 "The tip"). The **session tip** is the
latest tip a job read; only Create step 3's path line uses it, and makes no call (§8.3, MD24-8).
The node's signet challenge is shown under the Node screen's "Show details" [D24-E13], not compared (this round has
no stored profile to compare it with), from the latest Connect's `getblockchaininfo`
reply once that Connect has passed check 5: on Core 29.0 and later (check 4's
`version` 290000 or more), "Signet challenge: <its `signet_challenge`, verbatim>"; on
Core 26.0 to 28.x, whose reply has no `signet_challenge`, "Signet challenge: not shown
for Core before 29.0". No call is made for it. The field is new in 29.0
(`src/rpc/blockchain.cpp` at v29.0 L1315, absent at v28.4); run on signet with
`-connect=0`: Core 26.0 and 28.4 give no `signet_challenge`, Core 29.4 and 31.1 give
the default signet's `512103ad…52ae`. Why: review r1 I-4: on Core 26.0 to 28.x the
value needs `getblocktemplate` (§4.2), a call that belongs to no job ("One Core job at
a time"); this round only shows the value, so it leaves it out there rather than add a
call, and §4.2's `getblocktemplate` read (UI brainstorm ruling 2026-10-05 09:45Z) stays
plan A1's, for its per-profile compare.

**Where this differs from plan A1** (`design/IMPLEMENTATION_PLAN_mr_gui_v1.md`
"A1. Node"): A1 covers every chain; this round, signet only. A1 reaches a remote node
over a SOCKS5 proxy or an SSH tunnel with the user's acknowledgement; this round
offers 127.0.0.1 only (a tunnel ending at 127.0.0.1 works but gets no
acknowledgement text). A1 stores the RPC password in the encrypted profile file;
this round stores no password and no profile (it remembers cookie-file paths only,
"Remembered cookie files" [D24-E17]). A1 records the signet challenge per profile and compares
it on every connection; this round shows it only, and only from Core 29.0 on. A1 watches the node, its tip and
its scans in the background; this round calls Core only when the holder acts
(ruling S1). A1's tip-anchor state (mr's tip check) and its refresh tooling are not
this round's: mr's own tip line and warnings reach the holder through the "What mr
printed" panel. The Core 26.0 floor, the cookie locations, the chain names and the
node states 4 to 9 are A1's.
**Where it differs from plan A4** ("A4. PSBTs"): A4 covers the spending wallet, cold
spends per member and path, fee bumps, `sendall` and the pending-broadcast record;
this round builds one unsigned PSBT per member for the paths §12.3 names and never
signs or broadcasts, so it writes no pending-broadcast record (§12.3).

### 4.3 Signers [A-I10, B-I5, A2-M5, A2-M6, A2-M11]

- **Coldcard** (Mk4, Mk5, Q) needs an **EDGE** build (X, or QX on the Q) for miniscript;
  release firmware refuses. On signet or testnet it must be in Danger Zone > Testnet
  Mode (Testnet4 on signet or testnet, Regtest on regtest), or it fails "wrong chain".
  Coldcard is the only signer in v1 (Brian, decision card 2026-10-05 03:41Z); Jade and
  other devices are later (§13). Each listed model, on the EDGE firmware floor this spec
  states (§4.6.3), is confirmed by the plan's H0; a model H0 cannot confirm is removed
  from the v1 list (UI brainstorm ruling 2026-10-05 04:00Z).
- **Signing by name.** Coldcard picks the first registered wallet whose key origins
  match on every route. So the app signs each PSBT over USB with `stxn` carrying the
  member's wallet name, or tells the user to start from that member's wallet menu.
  One PSBT per member, never one spanning members.
- **Wallet names** from `registration_name`: letters, digits, `-` and `_` only, at
  most 30 characters on Coldcard, unique per member (for example
  `FamVault-e3s0`). On Coldcard, register by USB, microSD or Virtual Disk file (the
  name is the file name up to its first dot). A Coldcard QR import names the wallet by
  checksum, so the app records the name the device shows.
- **Channels.** Coldcard: USB, microSD, Virtual Disk and NFC; the Q adds QR. Keys at
  the Refugium path `m/270028'/coin'/(32r+i)'` come over USB only.
- **Address view at an index** [A6-M12, B6-N3]. Steps 8 and 9 tick a registered wallet's
  address computed by the device itself. Coldcard: the wallet's address explorer, with
  the "AE Start Index" setting turned on when the index is not 0, or the USB
  show-address command. The plan confirms the Edge miniscript explorer's route.
- **Trust on a later host.** Every registration screen tells the user to compare the
  fingerprints and keys the device shows with the setup's plate data before
  approving. After a file registration, the app tells the user to delete the file.

### 4.4 SeedHammer [B-I3, A-I14, A2-I3]

- The SeedHammer II has a touchscreen, a display and an NFC reader, and no camera
  (firmware ea4b65b) [A5-I1]. ms1 plates made at a sitting reach the SeedHammer in the
  Sealed Payload the sitting writes, unlocked on the SeedHammer with the plates password; a preset holder's plate, and
  any plate whose payload cannot be used, is made from the words typed on its touchscreen (§4.6.3). Either way no cold
  seed reaches the online computer [B7-M11]. The upstream firmware has no BIP-39 passphrase entry; the seed sitting does
  not need one (§4.6.3) [A5-M7].
- **Never connected to the online computer** [B7-C1]. In BOOTSEL a USB host can read
  and write the SeedHammer's flash and, on a unit whose spare boot-key slots are still
  open, burn its own boot key and install firmware that secure boot will run; the
  running firmware cannot prove which image it is. That firmware would then see every
  cold seed typed into it later. So only the offline Sitting computer ever connects to
  the SeedHammer over USB, under standing rules the guide and kit notes repeat [B8-I2]:
  - fork firmware is installed and updated only through the offline computer, and a
    fork update ships as a new Sitting image release, since that release pins the
    image's hash; upstream's and mnemonic-engrave's runbook route, run from a daily
    computer, is never used for a Refugium engraver [B9-I3, A10-N8];
  - the SeedHammer is powered from its own USB-PD wall supply, except while connected
    to the offline Sitting computer for provisioning, an image check or a payload
    write; never from any other computer's port (on non-PD power it drops into
    BOOTSEL by itself) [A9-M4, B9-M1];
  - the online app watches for a USB device in BOOTSEL (the RP2350 boot ROM's USB id
    `2e8a:000f`, per mnemonic-engrave's runbook) and, if one appears, says: "Unplug the
    SeedHammer, or any other RP2350 board in BOOTSEL, now. A SeedHammer must never be
    connected to this computer; run an image check before it next takes a seed." This
    guards against mistakes, not attackers [B10-I2, A11-N1, B11-N3];
  - a holder who engraves on their own SeedHammer runs the same provisioning and image
    check on their own offline computer, and joins that holder's step-9 gate (§8.1).
    The order is fixed (UI brainstorm ruling 2026-10-05 08:15Z, items 1 and 2) [R39-I1,
    PLAN-R26-I1, PLAN-R26-I2]. First the holder reports their precheck's CHIPID and
    revision id with their check characters (public); the creator types them into the
    online app, which verifies them (UI brainstorm ruling 2026-10-05 03:55Z) [R22-M3],
    records the CHIPID as provisioning in progress, held as the holder's, and returns the
    holder's provisioning number (registry below), which goes on the holder's own check
    sheet (UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 1), printed there
    with its check characters (the R40-M2 fold, plan A11) [R41-N4]; the creator sends
    that sheet to the holder once the precheck entry is typed [RC28-N5]. The holder's
    guide reaches them earlier, before their precheck, since its first instruction is
    to run it, and carries no number (UI brainstorm ruling 2026-10-05 09:25Z, item 2)
    [R40-M1]. The holder's Sitting asks for the
    number after the read-only precheck and before provisioning's first write, as a
    creator's does (UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 2)
    [R40-M1]; a holder who stopped after the precheck to wait for the number runs the
    precheck again and then types it [R40-M2]. The holder then provisions and reports
    the revision id their closing check showed, with its check characters (the closing
    check shows it first and the holder compares it with the id written by hand on their
    sheet) [R41-M2], and the closing check's `KEY_INVALID` value and dump hash (UI
    brainstorm ruling 2026-10-05 07:40Z, item 3) [R37-M4], with its closing code. The
    holder's check sheet carries only the printed provisioning number and blank lines:
    the holder writes the CHIPID and revision id on it by hand from their Sitting's
    precheck screen (the precheck run again if the Sitting was stopped) [R41-N5] (UI
    brainstorm ruling 2026-10-05 08:55Z, item 4) [R41-N4], and the two closing values
    from the closing check,
    so the sheet stays the holder's own copy of what the board showed; nothing goes on a
    plan page, which does not exist yet [R40-M2, PLAN-R27-M4]. The
    creator types the report in, and the online app accepts it only with a closing code
    that matches that CHIPID's number: a mismatch is refused and typed again (a wrong
    number held in the holder's Sitting: registry below). The report is that
    entry's closing check, under the same rules as the creator's own (registry below):
    the online app compares its revision id with the registered one, as at the
    creator's closing check, and one that differs is row C3 [R41-M2]; a report missing
    the revision id, the `KEY_INVALID` value or the dump hash is refused and typed
    again, recording nothing [RC28-M6; 09:45Z item 2]; accepted, it makes
    the CHIPID provisioned. Only then does the online app issue the
    holder's plan, and it marks the CHIPID as having taken seeds at that issue, the
    holder's analogue of a session number (UI brainstorm ruling 2026-10-05 07:40Z, item
    2) [R37-I3]. The holder's plan is
    a printed page (public), listing what the holder types on their fork at plan entry:
    the holder id, their seat number (the lowest, when one seed fills several seats) and
    the code their own image check shows (never printed). Beside that code, in the
    report the creator types into the online app, the holder gives the revision id the
    check showed, with its check characters, and the `KEY_INVALID` value and dump hash
    it took from their check sheet; the creator's online app compares them with the
    reported ones (rows C3 and C4) (UI brainstorm ruling 2026-10-05 06:55Z) [R35-I5,
    R38-M4]. The provisioning number a holder's own provisioning needs before its first
    write (below) is issued by the creator's online app, which holds the holder's
    precheck entry (UI brainstorm ruling 2026-10-05 08:10Z, item 1), and reaches the
    holder after their read-only precheck and before provisioning's first write, not with
    the plan (UI brainstorm rulings 2026-10-05 08:15Z, item 1, which replaces 08:10Z's
    "with the holder's plan", and 08:35Z, holder-flow item 2) [R38 fold, 08:05Z item 2,
    R39-I1, R40-M1]. The holder's guide gives the order: run the precheck and report its
    CHIPID and revision id; receive the provisioning number, printed on their check
    sheet; run the precheck again if the Sitting was stopped, write its CHIPID and
    revision id on the sheet's blank lines, and type the number into the Sitting after
    the precheck, before the first write (UI brainstorm rulings 2026-10-05 08:35Z,
    holder-flow items 1 and 2, and 08:55Z, item 4) [R40-M2, R41-N4]; provision; report the
    closing check's revision id with its check characters, `KEY_INVALID` value, dump
    hash and closing code [R23-M2, R37-M4, R41-M2];
    receive the printed plan; run the image check; then the seed session [B12-M4]
    (UI brainstorm ruling 2026-10-05 08:15Z, item 1). Guided defaults holders to
    "engrave at the creator's sitting" (§4.6.3 item 2) and shows the cost of each: their
    own engraver and offline computer, or their presence at the creator's step 3 (words
    and export) and step 7 [B8-M8, B9-M9, B10-M5, A11-M6, B11-M5, B12-M5];
  - **an engraver that has taken seeds is kept at least as carefully as an ms1 plate,
    and never where one of the set's ms1 plates is kept** [B11-I1, B12-N6]: a bad
    Sitting image could have re-keyed it so that it kept every seed (below). It is never
    given away, sold or lent until an image check from a later, independently obtained
    Sitting release passes on it; an erase alone is not an exit (UI brainstorm ruling
    2026-10-05 07:10Z) [R36-I2]. "Independently obtained" means obtained and checked as
    the first stick was (§4.6.2), never only by the installed image's own check
    [B12-M3]. The exit is text only, in the kit notes and the engraver's registry view, with no
    online action, since nothing typed online names the release that ran a check
    [PLAN-R27-M7]. That exit applies to exactly one registry state: a CHIPID **provisioned**
    that has taken seeds, the creator's or a holder's; the online app accepts the
    passing result only for a CHIPID it holds as provisioned (registry below). A check
    on such a board that gives no verdict or does not pass (rows C1, C4 with its state
    unchanged, C7, C9 and C10) leaves it provisioned and in custody, the exit still
    ahead. A CHIPID in progress that has taken seeds (a session number issued before
    the closing check, step 6), a P7 cause that may lift included, reaches the exit
    only once its closing check is accepted, which makes it provisioned, and a later
    image check then passes. A condemned CHIPID and a Retired one, whatever the cause
    (P7, P9 or C11), are never offered the exit: both are terminal, and the online app
    refuses a passing result for either (UI brainstorm ruling 2026-10-05 08:35Z). An
    unprovisioned CHIPID, or one with no entry, never takes seeds, so the rule does not
    reach it. A condemned engraver, one retired by row C11 (below), or one retired by
    row P9 or P7 while the registry shows it has taken seeds (no later release can pass
    an image check on it and Retired is terminal (UI brainstorm ruling 2026-10-05
    08:35Z, item 2), so it has no exit) is disposed of by destroying its whole
    control board, the RP2350 (whose OTP its firmware can write) and the flash chip
    together [R15-M1, R36-I2, R38-M12] (UI brainstorm rulings 2026-10-05 07:10Z and, for a
    board retired by P9 or P7, 08:10Z). For a provisioned board, a
    passing image check suffices as the exit because it compares every OTP row, the rows
    outside plan §3b's set against the signed release's reference (page 0's per-chip
    rows, which page 0's factory write lock, if plan H0 confirms it, keeps from any
    write, excepted) and the full dump against the check sheet's hash (UI brainstorm
    rulings 2026-10-05 07:20Z and 07:25Z, item 1): seed data written to OTP would show
    as a change and condemn (UI brainstorm ruling 2026-10-05 07:15Z). The kit notes of
    a provisioned engraver that has taken seeds say so; the Condemned and Retired texts
    (below) give the disposal instead and never offer the exit (UI brainstorm ruling
    2026-10-05 08:35Z). This adds no step to Create.
- **What the checks below can and cannot catch** [B11-I1]. Each engraver check is made
  by the Sitting image, which holds the engraver in BOOTSEL at provisioning, at every
  image check, every payload write and every wipe. An honest image catches a unit that
  someone else changed. A **bad** image can do what any BOOTSEL host can: burn its own
  key into a free slot, install its own firmware and report the expected state. That
  firmware then shows whatever digest the check sheet carries while it engraves a
  swapped string, and can keep every seed typed into it in its flash. `KEY_INVALID`
  does not stop a bad image that does the provisioning itself; after an honest
  provisioning with it set, a bad image that comes later finds no free slot to burn
  into [A12-M1]. The closing sitting runs in the same image, so it does not catch a
  bad one. Against a bad image the defences are how the image is obtained (§4.6.2),
  the custody rule above, and the checks made outside the image in step 7: the plate
  spot-check typed into the online app and, in Advanced, the fingerprint of an ms1
  plate's SeedQR read on a signer (§8, step 7) [B12-I1, B13-M3]. Their limits: the
  spot-check catches a substituted string, which differs almost everywhere, but only
  rarely a few altered characters, and it does not check a plate's QR; the ms1 check
  reads the QR, not the engraved string, and Guided has no ms1 check outside the
  image at all [B13-M3, B13-M4]. §10.1 states the residual.
- **The CHIPID names an engraver** [B10-M1, A10-M5, B10-M6, B11-M1, A11-M5]. The offline
  computer reads it in BOOTSEL and shows it in picotool's spelling: 16 hex characters,
  uppercase, without `0x` (the form `--ser` takes; the word-reversed OTP-row form is
  never shown), together with the engraver's revision id (below) and 4 check characters
  from a hash of both (UI brainstorm ruling 2026-10-05 04:40Z). The user writes both on
  the check sheet at provisioning and types both, with the check characters, into the
  online app, which verifies them and stores them in its engraver registry (below); the
  check sheet is then compared with the online app's copy (UI brainstorm ruling
  2026-10-05 03:55Z) [R22-M3]. When no revision id exists, the offline computer shows
  the **CHIPID-only form** instead: the CHIPID, check characters over the CHIPID, an
  explicit "no revision id" mark and, for a condemned outcome, the sub-id. Rows P4 and
  P6 at the precheck (found before the id is computed), P7 on a board with no id, and C2,
  or any image-check outcome where C2 also applies, produce it [R37-N5]; P4 at a re-read
  shows the precheck's id [R35-M4, plan R22-M6]. The form
  records only a condemned outcome or the precheck's Refused: revision unknown; the
  online app refuses it for provisioning (UI brainstorm ruling 2026-10-05 04:55Z)
  [R30-M2, R33-M2]. Every OTP write is bound to the CHIPID [R31-N8], and every code
  below hashes all 16 characters in that spelling; the fork, which will read its CHIPID
  from OTP rows (*inferred*: the fork carries no board-unique field today), converts it
  to the same spelling, with a shared test vector [A12-N1]. The fork shows its own
  CHIPID at plan entry; if it differs from the check sheet, the user stops and types no
  seed: the Sitting image may be bad, so it is obtained again by another route (§4.6.2)
  [B12-M1]. The CHIPID lives in the online app and on the check sheet; a lost sitting
  drive costs only its resume strings and payload files [A11-N3, B11-N1, B11-N2].
- **The engraver registry** (online app) holds each engraver's CHIPID, revision id,
  state (unprovisioned, provisioning in progress, provisioned, retired or condemned)
  and whether it has taken seeds in a Refugium session [A10-M5, B10-N1, A11-M4, R20-M3,
  R21-I1, R22-M2, plan R9-N5]. It never downgrades (UI brainstorm ruling 2026-10-05
  06:30Z) [owner I2]: condemned is terminal, and a CHIPID recorded as in progress,
  provisioned or retired, or as having taken seeds, is never overwritten by an
  unprovisioned or refused record, the CHIPID-only form included; the online app
  rejects such an entry and points the user to an image check, or, for a Retired or
  condemned CHIPID, shows the Retired text for its cause or the Condemned text instead,
  since no image check lifts either [R40-M5, R41-M7]. Retired is terminal for
  every cause, P7, P9 and C11 (UI brainstorm rulings 2026-10-05 08:30Z, item 4, for P9,
  and 08:35Z, item 2, for every cause) [PLAN-R26-M10]: no later release, image check or
  entry lifts it, and a precheck entry (row P1) typed for a Retired CHIPID is refused with
  "This SeedHammer was retired" and the Retired text (below), and no provisioning
  number is issued. Terminal means no exit, not no escalation: a condemning result on a
  Retired CHIPID (any condemned row, C3 included) records it condemned, with that row's
  sub-id, condemned text and exposure, and a condemned CHIPID never goes back (UI
  brainstorm ruling 2026-10-05 08:55Z, item 1) [PLAN-R27-M5]; an exposure question
  already answered at its retirement stands and is not asked again, and sub-ids (i) and
  (ii) expose by themselves, as for any CHIPID (plan A9) [R41-M3]. A precheck entry (row P1)
  typed for a CHIPID held as provisioned or condemned is refused too, and issues no
  number, since that would be a downgrade: an honestly provisioned board cannot pass the
  precheck again (it is a complete sequence, row P2), so the board is not the one
  Refugium holds under that CHIPID, or the CHIPID was mistyped, and the online app
  points the user to the guide; for a CHIPID held as condemned, which may be the very
  board Refugium holds, the online app shows the Condemned text instead (condemned is
  terminal) [R41-M7]; a precheck entry for a CHIPID recorded unprovisioned
  (row P7), or with no entry, is recorded as provisioning in progress like any new entry
  (*default*) [R40-M4]. The one exception to the no-downgrade rule is a
  row-P7 refusal for a CHIPID in progress (a resumed run refused, for example by an
  older Sitting release or a row changed while the run was interrupted): the online
  app records it by its cause instead of rejecting it, so the user is not sent round
  the image check (row C12) and back; for a cause that may lift, the state stays in
  progress and the user is told to resume with the release the run started with, or a
  later one; for a permanent cause, the CHIPID is Retired (row P7) (UI brainstorm
  ruling 2026-10-05 08:10Z) [R38-M2, plan R25-M3]. When a permanent cause and one that
  may lift both apply, the permanent cause wins, so a CHIPID in progress is Retired, and
  the screen shows both causes, the permanent one first (UI brainstorm ruling 2026-10-05
  08:30Z, item 5) [R39-M3, PLAN-R26-M5]. That Retired record carries no
  exposure only when no session number has been issued for the CHIPID, since the fork
  takes no seed before a passing check's code; if one has been issued, the CHIPID was
  marked as having taken seeds at its issue (UI brainstorm ruling 2026-10-05 07:10Z),
  and the online app asks the exposure question as for any retired board that has
  taken seeds, its window counted from the issue of the first session number issued
  for it (UI brainstorm ruling 2026-10-05 08:55Z, item 2) [R40-M3], which gets the
  condemned custody and disposal (custody bullet above) (UI brainstorm rulings
  2026-10-05 08:10Z and 08:15Z, item 3) [R39-M1]; a P9 retirement after a session number
  was issued is treated the same way (UI brainstorm ruling 2026-10-05 08:30Z, item 3)
  [R39-M2, PLAN-R26-M3]. A CHIPID becomes **provisioning in progress** when its entry is
  typed from a precheck that passes (row P1), a holder's included (holder bullet above),
  and **provisioned** only when the result of provisioning's closing image check (step
  6), with its `KEY_INVALID` value and dump hash, is typed and accepted, a holder's
  closing report included; never at P1 (UI brainstorm rulings 2026-10-05 07:40Z, item 5,
  and 08:15Z, items 1 and 2) [R37-M9, R39-I1]; a P5
  or P9 during provisioning changes the in-progress state to condemned or Retired
  [R36-M7, R38-N4]. **The precheck entry is required before provisioning writes anything**
  [R40-M1] (UI brainstorm ruling 2026-10-05 08:05Z, item 2) [R38-I2, R39-N8]: when the
  user types the CHIPID and revision id from a passing precheck, the online app returns
  a short **provisioning number** for that CHIPID, with check characters, checked when
  it is typed into the Sitting image [R39-N7]; the user types it into the Sitting image
  at provisioning step 1, after the read-only precheck and before the first write, a
  holder as a creator (UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 2),
  which writes nothing until it has one, and the Sitting image
  folds it into the closing check's **closing code** (step 6), never into a session's
  code (UI brainstorm ruling 2026-10-05 08:30Z, item 1); the online app accepts the
  closing check's `KEY_INVALID` value and dump hash only with a closing code that
  matches that CHIPID's number. The online app tests the state first: closing values for
  a CHIPID in any state but in progress (unprovisioned, provisioned, Retired, condemned
  or with no entry) are row C3
  whatever their code [R39-N4, PLAN-R26-M9, R40-N4]; for a CHIPID in progress, a closing code
  that does not match is refused and typed again, never accepted, and is not row C3 (UI
  brainstorm ruling 2026-10-05 08:10Z; for a holder's report, 08:15Z, item 2). Refused
  again, the online app shows this CHIPID's provisioning number and says: "Run the
  closing check again and type this number into it", since a wrong number held in the
  Sitting (for example another CHIPID's) puts a wrong code on every run [R39-M7]. A
  resumed run takes the same number, which the online app shows again for a CHIPID in
  progress: the precheck entry typed again for a CHIPID in progress returns the same
  number, and a re-typed revision id that differs from the entry's is row C3, condemned
  (iii) (UI brainstorm ruling 2026-10-05 08:10Z). A closing check that ends in row C4
  records no state change (the id is noted, as at row C4): the entry stays in progress
  and its provisioning number is not used up [plan R25-M4, R39-N2]. The number crosses
  as a typed code: at provisioning only typed codes cross between the two computers, in
  both directions, and no stick or cable carries anything between them (UI brainstorm
  ruling 2026-10-05 08:05Z, item 2). This guards against mistakes, such as a closing
  check typed for a board that was never prechecked here; it does not guard against a
  user who lies, who can type any precheck entry for any board. The online app refuses a
  passing or C4 image-check result for a CHIPID it holds neither as provisioned nor, for
  the closing check alone, as in progress, and points the user to the guide: buy the
  SeedHammer new and sealed [R35-M7]; a board met with a complete sequence (row P2) and
  no dump hash on its check sheet is accepted as the closing check only while the
  registry shows its provisioning in progress, and is otherwise row C3 (UI brainstorm
  ruling 2026-10-05 07:40Z, item 4); a holder's closing report is the closing check of
  its in-progress, holder-held entry, under the same rules (it replaces the exemption
  R38-M6 gave a holder's verified report) (UI brainstorm ruling 2026-10-05 08:15Z, items
  1 and 2) [R39-I1, PLAN-R26-I2], and a condemned outcome for any CHIPID is recorded
  condemned (UI brainstorm ruling 2026-10-05 07:10Z) [R36-M7]. The registry also
  records, for each board, whether provisioning left `KEY_INVALID` clear or wrote 0xC
  (UI brainstorm ruling 2026-10-05 07:10Z) [R36-M8], and the dump hash of provisioning's
  full dump, typed from the check sheet beside the revision id. It never keeps the dump
  itself: no record anywhere holds a unit's own OTP row values; the revision rows'
  recorded values are shared reference data, and the unit's own revision id,
  `KEY_INVALID` value and dump hash are on the check sheet and in the registry (UI
  brainstorm ruling 2026-10-05 07:25Z, item 2, which corrects 07:20Z's "full dump kept
  online, in the registry") [plan R23 fold, R37 fold]. Only typed codes cross from the
  offline computer to the online app; that rule is unchanged (UI brainstorm ruling
  2026-10-05 07:25Z, item 2), and at provisioning the provisioning number crosses the
  other way, typed too (UI brainstorm ruling 2026-10-05 08:05Z, item 2).
- **Expected OTP state.** The precheck and the image check each read every OTP row (the
  full dump) (UI brainstorm ruling 2026-10-05 07:15Z). Every bit of every OTP row in
  plan §3b's set is **fixed** or **revision**; a row outside that set must hold the
  value recorded for the revision id at the precheck (row P7), and must equal the
  signed release's reference for the revision id at the image check (row C5), so the
  precheck and the image check make the same comparison; a row the record holds no
  value for must be erased, since erased means "no record" (UI brainstorm rulings
  2026-10-05 07:20Z and 08:05Z, item 4) [R38-M8, plan R25-M6]. **Page 0's per-chip
  rows** are excluded from that per-revision comparison, in P7 and in C5: the rows the
  factory writes per chip, such as `CHIPID0` to `CHIPID3` (0x000 to 0x003), `RANDID0` to
  `RANDID7` (0x004 to 0x00b), `ROSC_CALIB` (0x010), `LPOSC_CALIB` (0x011), `NUM_GPIOS`
  (0x018) and `INFO_CRC0` and `INFO_CRC1` (0x036, 0x037) (row addresses from pico-sdk
  `otp_data.h`); plan H0 lists the exact rows, taken from the RP2350 datasheet. They
  stay in the dump hash, and the CHIPID rows stay in the CHIPID comparison (row C1). The
  guard: page 0's write lock, as the factory sets it, is a fixed bit that must be found
  set (below), so firmware cannot write those rows and seed data cannot hide there. That
  lock is `LOCK_S` at read-only or stricter, which stops Secure software, firmware and
  the boot ROM alike; `LOCK_BL` alone does not count, since pico-sdk `otp_data.h` gives
  it "No hardware effect" (dummy bits a bootloader reads for its own permissions), and
  `LOCK_NS` binds only Non-secure code; the three copies are combined by per-bit
  majority (`otp_data.h`: "Locks are stored with 3-way majority vote encoding"), which
  plan H0 confirms against the datasheet [R38-M1, R39-N6]. If plan H0 finds page
  0 not write-locked at retail, a spec change is filed before S4 ships: the check sheet
  then adds a separate hash over the per-chip rows, and a difference in it is sub-id (i)
  (UI brainstorm ruling 2026-10-05 07:25Z, item 1) [plan R23 pending]; the same change
  makes page 0's write lock a revision bit instead of a fixed bit, since otherwise every
  honest board would fail it. H0 decides; the inferred retail `LOCK1` value 0x040404
  (below) would leave page 0 not write-locked (UI brainstorm ruling 2026-10-05 07:45Z,
  item 2). Provisioning's
  closing image check (step 6) takes the board's full dump and shows its **dump hash**:
  the first 64 bits of SHA-256 over the domain tag `refugium-otp-dump-v1` followed by
  every OTP row, 4096 rows (64 pages of 64 rows, rows 0x000 to 0xfff, each its 24 raw
  bits), framed and written as plan §3b says, with check characters; plan H0 checks the
  row count and width against the datasheet (UI brainstorm ruling 2026-10-05 07:25Z,
  item (b)). The dump itself is kept nowhere: the check sheet carries its hash, which
  the user also types into the online app beside the revision id, and the registry keeps
  that hash (UI brainstorm ruling 2026-10-05 07:25Z, item 2, correcting 07:20Z's "kept
  online, in the registry"). The fork image, and every earlier fork release a Sitting
  release lists, carries no OTP rollback version and no TBYB flag in v1; with no
  partition table (no A/B slots) and booted by a normal power-on on the PD supply,
  never a flash-update boot (UI brainstorm ruling 2026-10-05 08:10Z, item 4), booting it writes neither OTP nor flash: the boot ROM
  writes an OTP rollback row and sets `ROLLBACK_REQUIRED` when it secure-boots an image
  with a rollback version, clears a TBYB image's flag in flash on its buy, and, on the
  buy of an image booted as a flash update, erases the sector its A/B version logic
  marked (pico-bootrom-rp2350 `varm_launch_image.c` and `varm_flash_boot.c`: the erase
  address is set only for the flash-update boot's block and cleared otherwise;
  picotool 2.3.1's `load -x` of a flash image asks for a flash-update boot, `main.cpp`,
  so step 4 never boots that way, and plan S4 never runs `load -x` or a flash-update
  reboot and tests its command log for neither [R39-N1]; `otp_data.h`:
  `ROLLBACK_REQUIRED` is "Set automatically the first time a binary with a rollback
  version is booted"). The fork's unsealed images carry no partition table: at fork
  main c0f9379, the default and `-tags refugium` builds (TinyGo 0.41.1, the flake's
  flags) hold exactly one picobin block, with only an `IMAGE_TYPE` item and the last
  item, from TinyGo's `targets/rp2350_embedded_block.s` (the fork thread's report,
  mnemonic-engrave F-707, extended at 3098076 in PR 10; this round checked the TinyGo
  file at tag v0.41.1 and the item codes in pico-sdk `picobin.h`: `0x42` is
  `IMAGE_TYPE`, a partition table would be item `0x0a` and a rollback version would
  sit in a `VERSION` item `0x48`, and the image-type flags
  `0x1021` leave the TBYB bit `0x8000` clear). Whether the **sealed** image, after
  `picotool seal --sign --clear`, carries one is still UNVERIFIED (the flake's seal call
  passes no partition table) (UI brainstorm ruling 2026-10-05 08:10Z, item 4); plan
  F9a's and F9b's release check refuses an image with a partition table, found by the
  pinned picotool's `info -a`, and so proves the sealed image (this repo's FOLLOWUPS
  `mr-gui-f9-no-otp-rollback`, updated at 1ed0eae; mnemonic-engrave F-707); plan S4's
  before-and-after test also compares the flash outside the image and the payload region
  [R38-N8]. The release check enforces this with the pinned picotool's `info` (plan F9a
  and F9b), plan S4 tests that the full dump is byte-identical before and after step 4's
  boot, and plan H0 reads rows 0x04e to 0x053 (`DEFAULT_BOOT_VERSION0` and `1`) and
  `ROLLBACK_REQUIRED` on retail units; anti-rollback is a later item (§13) (UI
  brainstorm ruling 2026-10-05 07:40Z, item 1) [R37-I4]. The bit table is plan §3b's
  [R24-M1], with bit positions from pico-sdk `otp_data.h` (master 079c6f3), checked by
  plan H0 against the RP2350 datasheet's OTP section before S4 ships, any difference
  filed as a spec change (UI brainstorm ruling 2026-10-05 04:00Z, sourcing note)
  [R23-M3, R24-M2]. A bit not classified is a revision bit (UI brainstorm rulings
  2026-10-05 04:15Z and 04:40Z). Every comparison of revision data is byte equality of
  plan §3b's encoding (the revision id's preimage), so fixed bits in rows they share
  never take part [plan R16-M1, R30-M1]:
  - **Fixed bits** are only the bits provisioning writes or must find empty or set (UI
    brainstorm rulings 2026-10-05 06:30Z and 06:45Z) [owner I4, R35-M1]: the key rows of
    slots 1 to 3, `KEY_VALID` and `KEY_INVALID`, the OTP-boot flags (`DISABLE_OTP_BOOT`,
    which provisioning sets in all three `BOOT_FLAGS0` copies and which takes precedence
    over `ENABLE_OTP_BOOT`, so OTP-booted code cannot answer in the boot ROM's place;
    `ENABLE_OTP_BOOT`, which provisioning must find empty, so it must be found clear (UI
    brainstorm ruling 2026-10-05 06:30Z) [R35-N4]; `SECURE_BOOT_ENABLE`, which must be
    found set (UI brainstorm ruling 2026-10-05 06:45Z) [R35-M1, plan R22-M1]), the
    page locks of pages 1 and 2, which provisioning writes and which stay fixed (UI
    brainstorm ruling 2026-10-05 06:45Z) [plan R22-M2], page 0's write lock, as the
    factory sets it, which must be found set (the `LOCK_S` bits of page 0's lock rows,
    at read-only or stricter, above; plan H0 confirms them from the datasheet; the rest
    of those rows stays revision bits) (UI brainstorm ruling 2026-10-05 07:25Z, item 1)
    [R38-M1], and `ROLLBACK_REQUIRED` (`BOOT_FLAGS0` bit 11, in its three copies), which
    must be found clear: v1 fork images carry no rollback version, and the boot ROM
    refuses to secure-boot an image without one once the bit is set
    (pico-bootrom-rp2350 `varm_launch_image.c`), so provisioning would burn a key on a
    board that can never boot the fork (UI brainstorm ruling 2026-10-05 08:05Z, item 1)
    [plan R25-I2]; set in any of its three copies at the precheck, it is a permanent
    row-P7 refusal before any write, not P6 (UI brainstorm ruling 2026-10-05 08:10Z), and plan H0's Done-when requires retail units to read it clear (if
    they do not, 07:40Z item 1 is reconsidered). Each has a retail value, which
    the precheck checks, and a provisioned value, which the image check checks. Retail:
    slot 1 empty (slot 1 holding the pinned hash or a prefix of it is a prefix of
    provisioning's writes, step 1) [R24-N3], slots 2 and 3 empty and not valid,
    `KEY_VALID` with slot 0 set, `KEY_INVALID` clear, `ENABLE_OTP_BOOT` and
    `DISABLE_OTP_BOOT` clear, `SECURE_BOOT_ENABLE` set, page 0's write lock set
    [A12-N3], `ROLLBACK_REQUIRED` clear (08:05Z, item 1). Page locks are compared
    by exact equality with plan §3b's values, which replaces the earlier property test
    (`LOCK_S`, `LOCK_BL`, `KEY_R`, `KEY_W`) (retail `LOCK1` 0x040404 and `LOCK0` 0,
    likely, pending plan H0's reads (UI brainstorm ruling 2026-10-05 07:45Z, item 2);
    provisioned, the values the plan fixes from the runbook) [owner I4]. Provisioned:
    slot 1 holds the one fork release key hash the Sitting release pins (recorded in
    mnemonic-engrave's hardware inventory; no release
    accepts two keys) (Brian, decision card 2026-10-05 03:51Z); `KEY_VALID` has slots 0
    and 1 set; slots 2 and 3 are empty and not valid; `KEY_INVALID` is clear, or 0xC
    with the Advanced hardening below; the value set at provisioning (clear or 0xC) is
    recorded in the registry (UI brainstorm ruling 2026-10-05 07:10Z) [R36-M8] and on
    the check sheet; the offline image check compares the board with the value the user
    types from the check sheet, and the online app compares the value typed beside the
    id with the registered one (UI brainstorm ruling 2026-10-05 07:15Z) [R37-M3,
    R37-M4]; page 0's write lock is still set; `ROLLBACK_REQUIRED` is still clear (found set
    in any copy at an image check, it is row C8, condemned (iii)) (UI brainstorm rulings
    2026-10-05 08:05Z, item 1, and 08:10Z).
  - **Revision bits**, recorded per revision id and never written by provisioning: slot
    0's key hash (SeedHammer's production key; it stays valid, so official releases
    still boot, and the image check refuses them), the locks of pages provisioning never
    writes (UI brainstorm ruling 2026-10-05 06:30Z) [owner I4], `USB_BOOT_FLAGS`,
    `USB_WHITE_LABEL_ADDR` and the white-label structure it points to (a host that sets
    them can change the USB id BOOTSEL shows) [P-E7], `FLASH_DEVINFO_ENABLE` in all
    three `BOOT_FLAGS0` copies and the `FLASH_DEVINFO` row (a smaller flash size there
    puts the payload region out of the boot ROM's reach) [R18-M8, R19-M6, R19-M7], the
    `CRIT1` bits provisioning leaves alone, and every unclassified bit. The retail value
    of a lock on a page provisioning never writes is the value H0 records on retail
    units under the two-unit rule; the vectors' 0 is a placeholder pending H0 (UI
    brainstorm ruling 2026-10-05 07:00Z) [R36-M4]. A lock holds its retail value when it
    equals the value recorded for that board's own revision id, not that of any other
    recorded revision; a board whose id has no record is already refused (row P7) (UI
    brainstorm ruling 2026-10-05 07:25Z, item (a)), and its refusal shows the unknown-id
    cause: an unreadable row under a lock with a per-revision retail value is not judged
    until a later release records the id, which then judges it by that id's lock record
    (row P6 or P7) [R38-M3]. **When the board has no revision id** (a row of the id's
    row set cannot be read), a lock holds its retail value when it equals that lock
    row's value in any recorded revision; this applies only to the no-id case, so an
    unreadable row of the id's row set under such a lock stays row P6, condemned (iii)
    (UI brainstorm ruling 2026-10-05 07:50Z) [R38-I1]. A rotated SeedHammer key or a
    different lock on a page provisioning never writes is therefore a new revision,
    refused at the precheck, not condemned: an honest unit whose fixed bits match the
    retail values above, and whose rows under their pages' retail locks all read, is
    never condemned at the precheck [owner I4, R35-I3]. A known limitation: an upstream
    key SeedHammer adds in slot 2 or 3 is a rogue key, condemned as (i) by rule (UI
    brainstorm ruling 2026-10-05 06:45Z) [R35-N6].

  A board's **revision id** is the first 64 bits of SHA-256 over plan §3b's canonical
  revision encoding of its silicon revision (§3b's token from the boot ROM's version
  byte at 0x13, never picotool's printed text and never the white label; this is the
  defined token 04:55Z asked for and supersedes 03:25Z's `picotool info -a` (UI
  brainstorm ruling 2026-10-05 06:45Z) [owner M7]), its board version (from the white
  label) and its full revision-bit set, every redundant copy emitted raw as its own row;
  its byte-exact encoding, vectors and display form are plan §3b's (UI brainstorm ruling
  2026-10-05 04:55Z) [R27-M2, R28-N1, R29-I1]. Plan H0's raw reads, every row and every
  copy, are the primary record and ship in the reference record, with each id's preimage
  derived from them; plan S3 re-derives the preimage at build and at load and refuses a
  record whose preimage or id differs; nothing freezes until plan S7 signs (UI
  brainstorm ruling 2026-10-05 04:55Z) [R31-M1]. A revision id is recorded once two
  qualifying units, read independently, produce that exact id; two units that give
  different ids are two different revisions, each needing its own second read; recording
  refuses an id already recorded with a different preimage (UI brainstorm ruling
  2026-10-05 04:40Z) [R29-N1, R30-M1]. A unit may be one of the two reads for its own id
  (the UI brainstorm ruling 2026-10-05 03:55Z supersedes 03:40Z's "a board is never its
  own reference", as 06:45Z confirms) [owner M6]; each unit's OTP writes since retail
  must be in mnemonic-engrave's hardware inventory, and none may touch a revision bit;
  where no second unit with an id exists, a new sealed retail unit is read for it, as
  plan H0 records (UI brainstorm ruling 2026-10-05 03:55Z) [R22-N3, R29-N2]. SeedHammer
  #1 to #3 qualify as reads, since their inventory writes touch only fixed bits. Plan S4
  needs a recorded id for the development board it runs on: normally from the two-unit
  rule among #1 to #3; if no two match, a sealed unit is bought as the second read, or
  Brian rules by typed message naming the CHIPID and the id (UI brainstorm ruling
  2026-10-05 06:30Z) [owner I5]; its real-board run uses #2, then #3, then the bought
  sealed unit, and never #1 (UI brainstorm ruling 2026-10-05 07:00Z). For #4 (plan S7)
  the same applies: a single-read record happens only on Brian's typed ruling naming
  #4's CHIPID and its id, recorded as a named exception in the reference record; without
  it the phase waits [R29-M1, R30-M3]. Recorded ids ship inside the signed Sitting
  release; one recorded later reaches users only through a later signed release (§4.6.2
  "Later releases"). The **walked rows** are the white-label rows plan §3b item 5
  defines (the address row, the structure rows and the string rows of all 11
  definitions); the walk decodes them as the boot ROM's ECC read does, while the id
  hashes each one's raw 24 bits [R31-N5, R32-M3].
- **Engraver provisioning sitting** (once per engraver, on the offline computer, before
  it takes its first seed) [B8-I2, A8-M4, A8-M6, B9-I3, A9-M5 to M7, A9-M10, B9-M3,
  A10-M2, A10-M4, B10-M2, B10-M3, B10-I4, A11-M1 to M3]. Guided tells the user to buy
  the SeedHammer new and sealed, since a used unit may fail the precheck [B11-N4].
  Provisioning trusts the unit's state as received. It first shows what cannot be
  undone: the burned key and `DISABLE_OTP_BOOT`. Then, with the unit entered into
  BOOTSEL by its button (below), in this order; every outcome is a row of the outcome
  table below:
  1. **Precheck, before any write**, run only on a retail board or an interrupted run; a
     board on which every mandatory write is set (slot 1's 16 key rows and its
     `KEY_VALID` bit, `DISABLE_OTP_BOOT` in its three copies, and the page locks of
     pages 1 and 2) [R37-N3], with `KEY_INVALID` either clear or 0xC (the complete
     sequence) (UI brainstorm ruling 2026-10-05 07:10Z) [R35-N5, plan
     R22-I1, R36-M8, plan R23-I1] skips it and goes to the image check (step 6) (UI
     brainstorm ruling 2026-10-05 06:30Z) [owner I2]; the precheck never treats a
     complete sequence as a prefix. It reads every row, shows the CHIPID, checks the
     fixed bits against their retail values or a prefix of provisioning's writes (rows
     P4 and P6) [R35-N1], then computes the revision id and shows it beside the CHIPID
     with their check characters (row P7) [R29-M2]. On a pass (row P1) it writes nothing
     until the user has typed the CHIPID and revision id into the online app and typed
     back the provisioning number the online app returns (registry above); Guided waits
     for it (UI brainstorm ruling 2026-10-05 08:05Z, item 2) [R38-I2]. The Sitting asks
     for the number after this read-only precheck and before provisioning's first
     write, for a holder as for a creator (UI brainstorm ruling 2026-10-05 08:35Z,
     holder-flow item 2). The fixed order
     of provisioning's writes is: slot 1's 16 key rows; slot 1's `KEY_VALID` bit; the
     image install (no OTP write); `DISABLE_OTP_BOOT` in its three copies; the Advanced
     `KEY_INVALID` (only if chosen); the page locks (step 5) (UI brainstorm ruling
     2026-10-05 04:15Z) [R24-M3]. A prefix is counted per OTP row write, partly written
     redundant copies included. A step is resumable when every fixed bit already set in
     the rows it writes is also set in its target value; writing the remaining bits
     completes it, since OTP bits only go from 0 to 1 [R25-M1]. The boot-key rows are
     ECC rows (pico-sdk `otp_data.h`: "Bits 15:0 of SHA-256 hash of boot key 0 (ECC)"),
     so a partly written key row is compared and completed as the raw row, ECC bits
     included (*inferred* until plan S4 confirms; picotool 2.3.1's `otp set` refuses an
     ECC write to a partly written row, "Cannot modify OTP ECC row(s)") [R25-N1,
     R26-N6]. A resumed run repeats steps 2 and 4, which write no OTP, and skips OTP
     writes already complete (UI brainstorm ruling 2026-10-05 06:45Z) [owner M11,
     R35-M9]. Nothing is burned on a condemned or refused board.
  2. Erase all of flash (the plan confirms the tool support, and whether the top sector
     stays: plan §3a) [A10-M7, B10-M2, plan R1-B M-11].
  3. Re-read the CHIPID and the OTP state (rows P3 and P4: any change other than this
     run's own writes [owner N5]). If slot 1's key rows are empty or partly written
     (every set bit of each raw row also set in the pinned hash's raw row): write the
     remaining bits, read back all 16 rows, and only then set slot 1's `KEY_VALID` bit
     and read back the three `BOOT_FLAGS1` copies. If slot 1 holds the pinned hash with
     its valid bit clear: read back the rows, then set the bit [A12-M2]. If slot 1 holds
     the pinned hash with its valid bit already set: this step is done (UI brainstorm
     ruling 2026-10-05 04:15Z) [R24-M3]. (SeedHammer #1 to #3, keyed earlier, stay
     development boards; v1 uses new SeedHammers (Brian, decision card 2026-10-05
     03:51Z).)
  4. Install the fork's signed image, carried by the Sitting image, and confirm it boots
     on the PD supply, by a normal power-on, never a flash-update boot (UI brainstorm
     ruling 2026-10-05 08:10Z, item 4). Its boot writes
     no OTP and no flash, since the image carries no OTP rollback version and no TBYB
     flag (expected state above) (UI brainstorm ruling 2026-10-05 07:40Z, item 1)
     [R37-I4, R38-N8].
  5. Re-read the CHIPID and the OTP state again (rows P3 and P4, as step 3). Only then
     set `DISABLE_OTP_BOOT`, writing and reading back all three copies, and, with the
     Advanced hardening, `KEY_INVALID` on slots 2 and 3 [A10-M2, A11-M1]. Last, write
     the page locks of pages 1 and 2 to their provisioned values and read them back.
     This step is kept: the UI brainstorm ruling 2026-10-05 06:45Z replaces 04:15Z's
     removal of it when retail equals provisioned [plan R22-M2, R36-M3, plan R23-M7]. If
     H0 finds the sequence has no lock step where one is needed, that is not a
     reclassification: a spec change adding the step is filed before S4 ships.
  6. Run the image check below as provisioning's **closing check**; its pass ends
     provisioning. It is the one image check that takes no `KEY_INVALID` value or dump
     hash from the check sheet and compares neither: on a pass, as any image check shows
     its code only on a pass, it shows the dump hash of its full dump, the `KEY_INVALID`
     value it read and its closing code (below); a closing check that does not pass
     (a condemning row, C4, C7 or C9) shows its row and pick and no closing code, dump
     hash or `KEY_INVALID` value, so no failed check can be typed in as provisioning's
     result [PLAN-R27-M1]. The user writes the two closing values on the check sheet
     and types them into the online app beside the revision id; that typed result, accepted,
     makes the CHIPID provisioned (registry above) [R37-M3, R37-M4]. The online app
     accepts it as the closing check only while the registry shows that CHIPID's
     provisioning in progress; otherwise an image check on a board with no dump hash on
     its check sheet is row C3 (UI brainstorm ruling 2026-10-05 07:40Z, items 4 and 5).
     Its **closing code** hashes the provisioning number from provisioning step 1 (typed
     again at the check when the run skipped the precheck, row P2, or the sitting drive
     lost it) and the CHIPID it read, and the online app accepts the `KEY_INVALID` value
     and dump hash only with that code (registry above) (UI brainstorm ruling 2026-10-05
     08:05Z, item 2) [R38-I2]. A user with no number to type (a board found complete,
     row P2, whose entry is not in progress, so the online app shows none) runs the
     check with "no number" marked; its closing code then carries that mark, and the
     online app records the result as row C3, the state being tested first (registry
     above), a rule, not a default (UI brainstorm ruling 2026-10-05 08:35Z, item 1)
     [PLAN-R26-M9]. The mark is its own input to the closing code, never a number such
     as zero, so a no-number input never equals a numbered one, though two short codes of
     different inputs may coincide: the "no number" form is recognised by its typed mark,
     not by the code's value, and the Sitting shows the mark beside the code; plan A7
     defines the encoding (presence byte 0x00 alone, or 0x01 followed by the number) and
     vectors
     [PLAN-R27-M2]. While the registry shows the entry in progress, the closing check may
     be run again whatever the check sheet already holds, marking that the sheet has no
     values yet: on a pass it shows the same codes again, and this is the way back when they were
     lost or refused ("Its code" below) [R40-M6]. The user may open step 3 once the precheck's
     entry is in [R23-M2]: the check then also takes that session's plan id and number
     and, this once in a board's life, shows **two codes**: the closing code, typed into
     the online app with the closing values, and the session's ordinary image-check
     code, unchanged, which the fork demands and checks at plan entry as at any other
     session [B11-N8, B12-N1]. The provisioning number is folded into the closing code
     only, never into the session's code, so the fork's plan entry and code are the
     same at every session (UI brainstorm ruling 2026-10-05 08:30Z, item 1, which
     narrows 08:05Z item 2's single folded code) [R39-I3, PLAN-R26-I3]. While the
     CHIPID is in progress, the closing values, the closing code and that session's code
     are one entry, accepted or refused together (refused, they are typed again): the checks run in this order [RC28-M7, RC2-M1]: (1) a closing code that does not match the provisioning number is refused and typed again, never row C3; (2) only once it matches, a revision id differing from the registered one is row C3, whether or not the session's code is there; (3) an entry with that session's code missing or mistyped is then refused and typed again before any verdict [09:45Z item 2]; so
     the online app accepts that session's code only together with the matching closing
     code and the closing values; once the CHIPID is provisioned, that session's code is
     accepted from an ordinary image check of session N like any session's (UI
     brainstorm ruling 2026-10-05 09:20Z, item 3, confirming this reading of 08:30Z
     item 1's "only together") [R41-M8]; a closing check that fails is recorded by its row as usual,
     condemned included, and the CHIPID counts as having taken seeds from the issue of
     the first session number issued for it, which also starts its exposure window (UI
     brainstorm rulings 2026-10-05 07:10Z, 08:05Z, item 3, 08:15Z, item 3, 08:30Z, item
     1, and 08:55Z, item 2) [R38-I3, plan R25-I1, R39-M1, R40-M3]. A holder's closing check opens no session: the holder's plan does not
     yet exist (holder bullet above). There is no separate
     provisioning gate before a seed session: the image check that opens each seed
     session reads the same OTP state [B10-I4, B10-N2].

  **Advanced hardening: `KEY_INVALID`** (*default* off) [B10-I4]. Without it, a key
  burned later into a free slot by someone else is detected by the next image check from
  an honest Sitting image, and the engraver is condemned before it takes a seed
  [R16-M1]; with it, prevented. Neither setting stops a bad Sitting image, which does
  the provisioning itself (above). Its cost: the unit can never take a replacement fork
  key. Untested: `DISABLE_OTP_BOOT` and `KEY_INVALID` are in no runbook yet, so they are
  rehearsed on a Pico 2 and then run on one SeedHammer before this sitting ships (§14
  item 5).
- **Image check before any session in which the SeedHammer takes a secret** [B8-M7,
  A8-I2, A8-M2, A9-M8, B9-M4, B9-M5, B9-M10, A9-N3]. It is valid for one session in the
  user's custody; a resume, or any time the unit was out of sight or connected to
  anything else, needs a new one. A check without a code also comes before a payload
  cycle when the unit left the user's custody since its last passing check [B11-M11]. It
  makes no registry lookup on the offline computer. Every engraver goes through
  Refugium's provisioning (SeedHammer #1 to #3 stay development boards (Brian, decision
  card 2026-10-05 03:51Z)), so every board that reaches an image check has its revision
  id on its check sheet (UI brainstorm ruling 2026-10-05 03:55Z) [R21-I1, R21-M1,
  R22-M5]. Its outcomes are rows C1 to C12 of the outcome table below.
  - From a powered-off machine, the user holds the button on the control board (labelled
    **reset** on the unit mnemonic-engrave used; the code calls it the BOOTSEL button)
    while connecting it to the offline computer, then releases it, so the boot ROM, not
    the firmware, answers. A firmware-initiated reboot into BOOTSEL never counts, and
    the two look alike (dark screen, `RP2350 Boot`), so the plan confirms the button's
    wiring with a one-time test: hold it while connecting the PD supply, then release; a
    BOOTSEL button leaves the screen dark until power is removed, while a reset button
    lets the app start on release (*inferred*) [A10-M1, A10-N6]. The plan states before
    Create ships whether the case must be opened to reach the button; if so, the
    shopping list says so and the guide shows how to leave it reachable, done once at
    provisioning [B11-M10].
  - **No plan stick is needed** [B11-M7]. The user types the plan id (4 words from the
    check-sheet list, shown by the online app) and the session number into the check (a
    holder: the holder id and seat number from their printed plan) [B11-N5], and the
    check sheet's `KEY_INVALID` value and dump hash, or marks that the sheet has none
    yet (provisioning not finished: provisioning's closing check, step 6, or row C12)
    [R37-M3]; at provisioning's closing check, the provisioning number too (step 6)
    [R38-I2], and a holder's closing check takes the provisioning number alone, with
    neither a holder id nor a seat number, since the holder's plan does not exist yet
    (UI brainstorm rulings 2026-10-05 08:15Z, item 1, and 08:30Z, item 2) [R39-I2]. The
    check first shows the CHIPID, and the revision id it computes from what it reads
    when there is one, with their check characters (the CHIPID-only form when there is
    none, row C2), and the user compares them with the check sheet before any automatic
    verdict [R21-I1, R22-M5, R33-M3]. It then verifies flash (`picotool verify`) against
    the fork image whose hash the Sitting image release **pins**, refusing any image
    signed by SeedHammer's own key. Its reference is the reproducible fork build plus
    the fork owner's signature. `picotool verify` covers only the image's ranges, so the
    check reads the rest of flash against an expected map: erased outside the image and
    the payload region (the top sector as the plan confirms, plan §3a); no Sealed
    Payload at `0x10E00000`; and, before a secret session, no `MNEMSYSW` container in
    the payload region, so a region a wipe payload overwrote passes [A10-M7, B10-M2].
    Every erase, read and verify of the flash uses the explicit 16 MB range; this
    assumes a retail unit's flash reads and erases over that range in BOOTSEL without
    refusal (*inferred*, the plan confirms on a retail unit) [P-R2-A-I1, R19-M7]. Since
    the fork never writes flash, a flash mismatch outside the payload region means some
    host had the unit in BOOTSEL (rows C6 and C7) [B13-I1].
  - After the user has compared the CHIPID and, when there is one, the revision id
    [R33-M3], it reads every OTP row and compares the fixed bits with their provisioned
    values, the revision bits with the reference for that revision id, and every row
    outside plan §3b's set (page 0's per-chip rows excepted) with the signed release's
    reference for that revision id; as a cross-check it recomputes the hash of its full
    dump and compares it with the dump hash typed from the check sheet (expected state
    above) [R19-M6, R22-M5, R37-M3] (UI brainstorm rulings 2026-10-05 07:15Z, 07:20Z and
    07:25Z); a hash that differs is row C3 even when every row comparison passes, since a
    wrong sheet cannot be told from a tampered board [R37-N1]. Provisioning's closing
    check (step 6) compares neither value; it produces both. Any OTP row it cannot read
    condemns (rows C2 and C8), since a host can lock page 2 against reading; at the
    image check every walked-row
    fault condemns, (iii) (UI brainstorm ruling 2026-10-05 06:30Z) [R32-M5].
    `DEBUG_DISABLE` stays clear by mnemonic-engrave's recorded decision, so SWD can
    still read SRAM while a seed is held: physical custody (§4.6.2's power-off rule) is
    the control.
  - **Its code** hashes the plan id (for a holder, the holder id and seat number), the
    CHIPID it read and the **session number** [A10-M6, B10-M4], never the provisioning
    number. Provisioning's closing check shows a separate **closing code** over the
    provisioning number and the CHIPID it read (step 6) [R38-I2], and, when it also
    opens a session, the session's code beside it, two codes (UI brainstorm ruling
    2026-10-05 08:30Z, item 1) [R39-I3]. A holder's closing check, which runs before the
    holder's plan exists, shows only the closing code with no session, over the
    provisioning number and the CHIPID it read (UI brainstorm ruling 2026-10-05 08:30Z,
    item 2) [R39-I2, PLAN-R26-I2]. The online app shows a
    new session number each time the user chooses "Start" or "Resume the seed sitting"
    in step 3; reopening the app or waking the computer is not a resume [B11-M2]. **The
    fork demands that code** at plan entry before it takes a seed word, recomputing it
    from its own CHIPID and the plan typed on it [B10-I4]; it never sees a closing
    code. The online app collects it
    with the plate codes, and mint waits for it (§8.1). Like every code, it guards
    against a skipped step, not an attacker. A holder's code carries no session number;
    the holder's guide states the one-session rule. **A lost or refused code**: the
    disabled mint reason offers "Lost or refused the code for session N? Run an image
    check on the offline computer and type session N; it shows that session's code" (no
    seed is involved). For a session opened at provisioning's closing check, while the
    CHIPID is still in progress in Refugium, an ordinary image check cannot help (its
    result is refused for a CHIPID in progress, and the session's code is accepted only
    with the closing code), so the reason offers instead: "Lost or refused the codes for
    session N? Run the closing check again on the offline computer, typing the
    provisioning number and session N; it shows both codes again" (step 6) [R40-M6].
    Refused twice, it adds: "Compare the CHIPID in Refugium with the
    one the SeedHammer shows at plan entry; if they differ and the check sheet agrees
    with the SeedHammer, correct it in Refugium; if the check sheet agrees with
    Refugium, the Sitting image may be bad: do not mint; get the Sitting image again by
    another route (§4.6.2) and remake this session's seeds. The set is not yet funded"
    [B11-M1, B11-M2, B12-M1].
  - **The revision id goes online too** (UI brainstorm rulings 2026-10-05 06:30Z and
    06:55Z) [owner I1, R35-I2, R35-I5, R35-M8]. With the session's code, the user types
    into the online app the revision id the check showed, with its check characters; a
    holder types it beside their own code (§8.1); an image check with no code (before a
    payload cycle, or for the custody rule) has the id typed alone. Beside the id the
    user also types the `KEY_INVALID` value and the dump hash the check took from the
    check sheet (at provisioning's closing check, the values it showed), never values an
    ordinary check read from the board [R37-M4, R38-M7]. A check
    that ends in row C2 is entered by its pick with the CHIPID-only form [R35-N2]. The
    online app marks the CHIPID as having taken seeds as soon as it issues a session
    number for it (Start or Resume), which replaces 06:55Z's trigger (UI brainstorm ruling
    2026-10-05 07:10Z) [R36-I1], and a holder's CHIPID when it issues that holder's plan
    (UI brainstorm ruling 2026-10-05 07:40Z, item 2) [R37-I3]. The online app compares
    the typed id, `KEY_INVALID` value and dump hash with those its registry holds for the
    CHIPID (at provisioning's closing check it compares the id and records the two values):
    any that differs is row C3, condemned (iii), whatever the user saw; Image check:
    revision unknown (row C4) is accepted only when the typed id
    equals the registered one. So check (b) does not rest on the user's eyes alone.
    Online, a **passing check** is one whose code and typed id were both accepted; a
    check with no code never resets a window (UI brainstorm ruling 2026-10-05 07:00Z).
    Sub-id (i) counts from provisioning, which as a window's start means the CHIPID's
    P1 (precheck) entry, so every session number issued for it, the one-button session's
    included, falls inside (i)'s window [PLAN-R27-M8]; every other exposure window (rows P5, C6, C7,
    C11 and the exposure question) starts at the last passing check, or at provisioning
    if there is none [R36-M2]. For a CHIPID with a session number issued and no passing
    check (provisioning in progress: a closing check that fails, or a P7 or P9
    retirement after the issue), every window but (i)'s starts at the issue of the first
    session number issued for it ((i)'s start, the P1 entry, precedes that issue and
    exposes the same seeds, since none is taken before it) [R41-N2], since every Start or Resume issues a new
    one, and the question names that session, "session N, issued <date>" (UI brainstorm
    rulings 2026-10-05 08:15Z, item 3, and 08:55Z, item 2, which reads "that session
    number" as the first issued) [R39-M1, PLAN-R26-M2, R40-M3, PLAN-R27-N7].
- **Engraver outcomes** (UI brainstorm ruling 2026-10-05 06:30Z) [owner I6]. Every
  outcome of the precheck, provisioning and the image check is one row below, stated
  once; each row that ends a check without a pass is a pick in the check's fixed menu
  (§4.6.2), except P3, P8, C10 and C12, which record nothing [R37-N4], and plan S4's
  outcome table and A7's menu ids use these row ids. The
  precheck, after P2, evaluates P4, P6 and P7 in that order, so a rogue key on an
  unknown revision is still condemned; P3 and P4 apply again at each re-read [R29-M2,
  R35-N1, plan R22-M7]. The image check takes C10 first, since nothing is read without
  BOOTSEL, then C1 [R27-M1, plan R14-N5, plan R22-M7], then C12, which decides alone (UI
  brainstorm ruling 2026-10-05 07:40Z, item 5) [R37-M9]. **Severity order** (UI brainstorm
  ruling 2026-10-05 06:55Z), which replaces 06:45Z's order over C5 to C8 [R35-I1, plan
  R22-I1]: among C2 to C9 every row that applies is found, and the most severe outcome
  decides: condemned (i), then (ii), then (iii), then retired (only C11, which is
  decided before C2) [R36-N1], then revision unknown (C4). C7 and C9, which condemn
  nothing, decide only when no condemning row applies, and before C4; when both apply
  both are shown: install the pinned image, write the wipe payload, then check again (UI
  brainstorm ruling 2026-10-05 07:00Z) [R36-M1, plan R23-N4]. A board none of whose C
  rows applies passes the image check: seeds may be typed and the code is shown
  [R36-N3]. Exposure uses the widest window among the rows that apply, and every
  matching sub-id is recorded on the entry. Exposure applies only when the registry
  shows the CHIPID has taken seeds; otherwise the outcome is recorded without asking
  [R22-M1]. Each condemned row has a sub-id (UI brainstorm ruling 2026-10-05 04:15Z)
  [R24-I1], and its Exposure cell is the sub-id's rule: **(i) rogue key** decides
  exposure by itself, since a BOOTSEL host is the cause of an added or changed boot key
  slot, a rehearsal key, a written row outside §3b's set, or an OTP change between the
  provisioning reads, and the check cannot tell a third party from the Sitting image;
  the table decides the outcome, and this reason only describes it (UI brainstorm
  rulings 2026-10-05 07:40Z, item 6, 07:45Z, item 1, and 08:05Z, item 5; one list,
  plan A7's shown string, merging 07:45Z item 1's list and 08:05Z item 5's clause
  without changing either) [B12-I2, B13-M2, R27-N5, R37-M8, R38-M9, R38-N5, R40-N7];
  **(ii) unknown image or refused flash range** decides it by itself (UI brainstorm
  ruling 2026-10-05 04:30Z) [R25-M2]; **(iii) any other difference** asks the **exposure
  question**, "During or since <the last passing check>, did the SeedHammer
  leave your sight, or was it connected to anything other than its own USB-PD supply and
  the offline Sitting computer (for example this online computer, or any other
  computer)?" [R37-I2], where "Yes" or "I don't know" exposes every seed from the last
  passing
  check (as defined above) on and "No" exposes none [B11-M4]. The online app fills in
  that check by session number and date, or "provisioning, <date>" (UI brainstorm ruling
  2026-10-05 07:10Z) [R36-M10], or, with no passing check and a session issued,
  "session N, issued <date>" for the first session number issued (UI brainstorm rulings
  2026-10-05 08:15Z, item 3, and 08:55Z, item 2) [R39-M1, R40-M3]. "During or since"
  keeps the named session inside the window: "During or since session 4, issued 12
  Oct, …" asks about session 4 itself too, which "since" alone would seem to exclude
  (window unchanged) [R41-M9].
  For a holder's engraver the creator answers it, and its text first says "Ask <holder>
  before you answer: only they know where their SeedHammer has been" (UI brainstorm
  ruling 2026-10-05 07:40Z, item 2) [R37-I3]; the question then names "their own offline
  Sitting computer" in place of "the offline Sitting computer (for example this online
  computer, or any other computer)" [R38-N7]. A holder's code carries no session number
  and the holder takes no seed before their plan is issued (holder bullet above), so for
  a holder's engraver the window starts at the issue of that holder's plan, when the online app
  marked the CHIPID as having taken seeds (UI brainstorm ruling 2026-10-05 07:40Z, item
  2), and the app fills in "<holder>'s plan, issued <date>" [R38-M5, R40-N1,
  PLAN-R27-N6]. For (i) and (ii)
  both the offline row and the online app
  show the image-suspect follow-up, "Get the Sitting image again by another route
  (§4.6.2) and report the release to the security contact its release notes name"
  [B13-N3, R23-M4]. The offline row names the sub-id of every matching row, most severe
  first; the online menu takes one sub-id input per matching row (UI brainstorm ruling
  2026-10-05 07:10Z) [R36-M6], and "Not sure" counts as (i). Exposed seeds are remade if
  unfunded and moved if funded.

  | Row | Check | Condition | Outcome | Sub-id | Exposure | What the user sees and does |
  |---|---|---|---|---|---|---|
  | P1 | Precheck | Retail fixed bits, or a prefix of provisioning's writes in their fixed order; revision id recorded and its preimage equal to the reference; none of P4, P6 and P7 applies [R37-N2] | Provisioning runs (a resumed run repeats steps 2 and 4 and resumes the OTP writes at the first incomplete one) (UI brainstorm ruling 2026-10-05 06:45Z) [R35-M9, R37-N2]; typed into the online app, the CHIPID becomes provisioning in progress, and becomes provisioned only when the closing check's result is accepted (UI brainstorm ruling 2026-10-05 07:40Z, item 5) [R37-M9]; a precheck entry for a Retired CHIPID is refused (registry above) (UI brainstorm ruling 2026-10-05 08:30Z, item 4), and so is one for a CHIPID held as provisioned or condemned, with no number issued (for a condemned CHIPID, with the Condemned text) [R41-M7]; one for a CHIPID recorded unprovisioned, or with no entry, is recorded in progress (registry above) (*default*) [R40-M4] | — | None | Type the CHIPID and revision id into Refugium, then type the provisioning number it shows into the Sitting; steps 2 to 6 follow (a holder reports the CHIPID and revision id to the creator, who sends the number back on the holder's own check sheet, UI brainstorm rulings 2026-10-05 08:15Z, item 1, and 08:35Z, holder-flow item 1, printed there by the R40-M2 fold [RC28-N7]; a holder who stopped after the precheck runs it again, writes the CHIPID and revision id on the sheet's blank lines and types the number) [R39-M6, R40-M1, R40-M2] |
  | P2 | Precheck | Every mandatory write is set, with `KEY_INVALID` clear or 0xC (the complete sequence) (UI brainstorm ruling 2026-10-05 07:10Z) [R35-N5, R36-M8] | Precheck skipped | — | None | Goes to the image check (step 6). With no values on the check sheet it runs as provisioning's closing check (type the provisioning number Refugium shows for this CHIPID (a holder: the number on their own check sheet) [R40-N5], or mark "no number" when it shows none, which the online app then records as row C3, UI brainstorm ruling 2026-10-05 08:35Z, item 1) [R39-M6, PLAN-R26-M9], which the online app accepts only while the registry shows that CHIPID's provisioning in progress; otherwise the result is row C3 (UI brainstorm ruling 2026-10-05 07:40Z, item 4). A result with the sheet's values for a CHIPID the online app does not hold as provisioned is refused [owner I2, R35-M7] |
  | P3 | Re-reads, steps 3 and 5 | A different CHIPID between reads | Provisioning stops, no verdict | — | None | Provisioning stops; nothing recorded (UI brainstorm ruling 2026-10-05 04:40Z, part D) [R28-M2] |
  | P4 | Precheck; re-reads, steps 3 and 5 | A key fault: a slot-1 key other than the pinned hash or a prefix of it (with or without its valid bit), a valid bit without a matching hash, any key in slot 2 or 3 (UI brainstorm ruling 2026-10-05 06:45Z); the rehearsal key hash in any key slot of a CHIPID not on the rehearsal-board list (plan trigger p2) [R37-M7]; or an OTP change on the same CHIPID between reads other than this run's own writes | Condemned | (i) | Every seed since provisioning | "Someone has changed this SeedHammer" and the condemned text (UI brainstorm ruling 2026-10-05 04:40Z, part D, confirmed by 04:55Z) [R22-M7, R26-N5, R27-N4, R29-N4, R29-N6]. The image-suspect follow-up [R35-M5]; at the precheck, the CHIPID-only form (no id yet) [R35-M4] |
  | P5 | Provisioning, steps 2 and 4 | An erase, read or verify the boot ROM refuses (not permitted, or out of bounds over the explicit 16 MB range) | Condemned | (ii) | Every seed since the last passing image check | The condemned text and the image-suspect follow-up [R19-M5, P-R2-A-I1, R35-M5] |
  | P6 | Precheck | Any other fixed bit not at its retail value or a prefix (`ROLLBACK_REQUIRED` set excepted: row P7) (UI brainstorm ruling 2026-10-05 08:05Z, item 1), or a row outside the walk (a fixed-bit row, a plan §3b revision row, or a row outside plan §3b's set) that cannot be read under its page's retail lock (UI brainstorm rulings 2026-10-05 06:45Z, 06:55Z and 07:15Z) [R37-M1]; for a board with no revision id, a lock is at its retail value when it equals that lock row's value in any recorded revision, so an unreadable row of the id's row set under such a lock is here (UI brainstorm ruling 2026-10-05 07:50Z) [R38-I1]; a fixed row unreadable under a lock that differs from retail is P7 (UI brainstorm ruling 2026-10-05 07:10Z) [R36-M4]; a page-lock row it cannot read is (iii) here, whatever its page's lock (UI brainstorm rulings 2026-10-05 07:15Z and 07:25Z, item (c)) | Condemned | (iii) | The exposure question | The condemned text; the CHIPID-only form [R35-M4]. Plan H0 confirms a retail unit reads every compared row, else a spec change before S4 ships [R31-M3, R35-I3] |
  | P7 | Precheck | Any white-label anomaly (a walked row that is not a clean ECC encoding, unreadable or uncorrectable; a pointer or string landing on a row with a fixed bit) (UI brainstorm ruling 2026-10-05 06:45Z, point 3); a row that cannot be read on a page whose lock differs from the retail value recorded for the board's own revision id, or, for a board with no revision id, from that lock row's value in every recorded revision (UI brainstorm ruling 2026-10-05 07:50Z) [R38-I1], fixed rows included and lock rows excepted (row P6) (UI brainstorm rulings 2026-10-05 06:55Z, 07:10Z and 07:25Z, items (a) and (c)) [R36-M4]; a row outside plan §3b's set whose value differs from the value recorded for the revision id, erased where the record holds none, page 0's per-chip rows excepted (plan H0 records each revision's non-empty rows outside §3b's set from retail units) [R39-M4] (UI brainstorm rulings 2026-10-05 07:15Z, 07:25Z, item 1, and 08:05Z, item 4) [R38-M8]; `ROLLBACK_REQUIRED` set in any of its three copies (UI brainstorm rulings 2026-10-05 08:05Z, item 1, and 08:10Z) [plan R25-I2]; or a revision id this release has no record of (a known id whose preimage differs is such an id; an unreadable row on such a board is not judged, and the refusal shows this cause, §4.4 revision bits) [R38-M3] | Refused: revision unknown, not provisioned; permanent for a white-label anomaly, an unreadable row [R36-M5], `ROLLBACK_REQUIRED` set (UI brainstorm ruling 2026-10-05 08:05Z, item 1) or a known id whose preimage differs (the collision guard: no release records an id twice) (UI brainstorm ruling 2026-10-05 07:45Z, item 3) [plan R24-N3]; for any other id with no record, until a later release records it; for a row outside plan §3b's set that differs from the record, only when a later release records those exact values for that id under the two-unit rule (UI brainstorm ruling 2026-10-05 07:20Z). For a CHIPID in progress (a resumed run), the online app records the refusal by its cause: one that may lift keeps it in progress, a permanent one retires it (registry above) (UI brainstorm ruling 2026-10-05 08:10Z) [R38-M2, plan R25-M3]. When several causes apply, the refusal is permanent if any permanent cause applies (an unreadable row not judged, under the unknown-id cause, does not count as permanent [R38-M3]), so a CHIPID in progress is Retired (UI brainstorm ruling 2026-10-05 08:30Z, item 5) [R39-M3, PLAN-R26-M5] | — | None (no seeds); a CHIPID in progress retired here after a session number was issued for it: the exposure question, as for any retired board that has taken seeds, counted from the first session number's issue (registry above) (UI brainstorm rulings 2026-10-05 08:10Z, 08:15Z, item 3, and 08:55Z, item 2) [R39-M1, R40-M3] | "This SeedHammer's revision can't be checked by this Sitting release." For an id with no record (other than the collision guard), or a row outside plan §3b's set whose values no release records, the guide adds that a later release may know the revision, except when a permanent cause also applies (the Sitting leaves the line out) or the CHIPID is Retired (the online app leaves it out; the offline Sitting makes no registry lookup), which no later release lifts [PLAN-R27-M9] (UI brainstorm ruling 2026-10-05 08:35Z, item 2). For `ROLLBACK_REQUIRED` set, under that headline, the cause reads "This SeedHammer's OTP carries a rollback flag; it can't be used with Refugium" (UI brainstorm ruling 2026-10-05 08:30Z, item 6, which rewords 08:05Z item 1's text; routing unchanged) [R39-M5]. When several causes apply, the screen shows every cause, the permanent one first (UI brainstorm ruling 2026-10-05 08:30Z, item 5) [R39-M3]. For a white-label anomaly, an unreadable row, `ROLLBACK_REQUIRED` set or a known id whose preimage differs, the refusal is permanent (UI brainstorm rulings 2026-10-05 07:45Z, item 3, and 08:05Z, item 1), and the guide says to use another SeedHammer, bought new and sealed (UI brainstorm ruling 2026-10-05 07:20Z) [R35-M10, R37-I1]. On a resumed run whose cause may lift, the text says to resume with the release the run started with, or a later one [R38-M2]. For a CHIPID not in progress, recorded unprovisioned, with the id or by the CHIPID-only form [R40-N3]. A white label claiming an unrecorded board version gives such an id [R21-M2]; plan H0 confirms retail units show no white-label anomaly, else a spec change before S4 ships [R30-M4] (UI brainstorm ruling 2026-10-05 06:30Z) [owner M13, M14, M15] |
  | P8 | Provisioning | BOOTSEL not seen, after the button route and cable steps | Stays unprovisioned, engraves nothing | — | None (no seeds); a board that has taken seeds goes to C10 and C11 | "Use another SeedHammer, or a helper who can reach the button" [B11-M10, R22-M6]. Nothing is recorded online as P8, since no CHIPID was read; if this SeedHammer has already taken seeds, it is reported online as row C11, identified by the CHIPID and revision id from the check sheet with their check characters, and the guide says so [R36-M11, R37-M6] |
  | P9 | Provisioning | A key row, `KEY_VALID` bit or lock row that reads back wrong; an unintended bit set in a flag row; an install whose verify keeps failing by a mismatch, or whose PD boot keeps failing [R35-M3, R35-N3] | Retired, terminal (UI brainstorm rulings 2026-10-05 08:30Z, item 4, and 08:35Z, item 2) [PLAN-R26-M10] | — | None (no seeds); after a session number was issued for the CHIPID: the exposure question, as for any retired board that has taken seeds, counted from the first session number's issue (UI brainstorm rulings 2026-10-05 08:30Z, item 3, 08:15Z, item 3, and 08:55Z, item 2) [R39-M2, PLAN-R26-M3, R40-M3] | The Retired text; a key row that reads wrong leaves its valid bit unset (slot 1 is required, so retiring is the *default* cost) [A11-M2, A11-N5]. An intended flag bit missing in one copy is written again and re-read, not an outcome [A10-M3] |
  | C1 | Image check | The CHIPID differs from the check sheet | No verdict | — | None | "If this is another engraver, connect the provisioned one, or provision this one, which adds its CHIPID in Refugium" [B11-M1, B12-M1, R22-M5] |
  | C2 | Image check | No revision id: a row of the id's row set it cannot read, the lock rows of pages other than 1 and 2 included [R37-M2], or a walked-row fault (not a clean ECC encoding, unreadable or uncorrectable) | Condemned | (iii) | The exposure question | The condemned text, CHIPID-only form [R32-M1, R33-N2] |
  | C3 | Image check, then online; or the online precheck entry [R39-N3] | (b): the revision id differs from the check sheet, the recomputed dump hash differs from the one typed from the sheet (07:20Z), or the id, `KEY_INVALID` value or dump hash typed online differs from the registered one [R37-M4]; or a closing check (no values on the check sheet) for a CHIPID whose provisioning the registry does not show in progress (UI brainstorm ruling 2026-10-05 07:40Z, item 4); or, online, a precheck entry typed again for a CHIPID in progress with a revision id that differs from the entry's (UI brainstorm ruling 2026-10-05 08:10Z); for a CHIPID in progress, a closing code that does not match the provisioning number is not C3: it is refused and typed again (UI brainstorm ruling 2026-10-05 08:10Z); closing values for a CHIPID not in progress are C3 whatever their code [R39-N4]; a holder's closing report is a closing check here, under the same rules (UI brainstorm ruling 2026-10-05 08:15Z, items 1 and 2) [R39-I1] | Condemned | (iii) | The exposure question | The condemned text; for a dump-hash difference it adds that the check sheet, or the copy typed into Refugium, may be wrong [R37-M4]; for a closing check outside provisioning, it explains the closing check's rules (step 6): a board found complete with no `KEY_INVALID` value or dump hash on its sheet is accepted only while Refugium shows its provisioning in progress; for a CHIPID Refugium holds as provisioned, the reason given is "Without its check sheet, this board can't be checked against what it held at provisioning: a closing check compares nothing, so it would accept any change made since", for a CHIPID with no entry, that a lost sheet cannot be told from a board provisioned elsewhere, and for any other state (unprovisioned, Retired or condemned), "Refugium shows no provisioning in progress for this SeedHammer" (UI brainstorm rulings 2026-10-05 07:45Z, item 4, and 08:55Z, item 3, a wording fix; 08:35Z item 1's routing unchanged) [R40-M7, R41-N3]; for a re-typed precheck entry, it says the revision id now differs from the one this board's provisioning started with [R39-N3]; the online app runs the condemned flow [owner I1] |
  | C4 | Image check, then online | The id matches the check sheet but this release has no record of it | Image check: revision unknown; registry state unchanged, id noted | — | None | "This Sitting release does not know this board's revision; use the release this SeedHammer was provisioned with, or a later one"; no seed, no plates. Accepted online only when the typed id equals the registered one, else C3 [R27-N3, owner I1] |
  | C5 | Image check | (a): any key in slot 2 or 3, a slot-1 key other than the pinned one, a valid bit outside the expected state; the rehearsal key hash in any key slot of a CHIPID not on the rehearsal-board list (plan trigger p2) [R37-M7]; or any row outside plan §3b's set, page 0's per-chip rows excepted, that differs from the signed release's reference for the revision id (UI brainstorm rulings 2026-10-05 07:20Z and 07:25Z, item 1), an OTP change since provisioning in which seed data could be (UI brainstorm ruling 2026-10-05 07:15Z) | Condemned | (i) | Every seed since provisioning | The condemned text and the image-suspect follow-up |
  | C6 | Image check | An unknown image in flash (none of C7's benign cases), or a flash range the boot ROM refuses | Condemned | (ii) | Every seed since the last passing image check (none if the registry shows none) | The condemned text and the image-suspect follow-up [R19-M5, R25-M2] |
  | C7 | Image check | A flash mismatch outside the payload region with a benign image: an official SeedHammer release (by its signature; benign only while it carries no OTP rollback version and no TBYB flag, since booting one that does writes OTP, which C3, C5 and C8 then find (C8 through `ROLLBACK_REQUIRED`, UI brainstorm ruling 2026-10-05 08:05Z, item 1); upstream main seals without `--rollback`, published releases UNVERIFIED) (UI brainstorm ruling 2026-10-05 07:40Z, item 1) [R37-I4], an earlier fork release the running release lists (in its signed trailer, §4.6.2), or an interrupted install (every sector the pinned image, a listed release, an official release or erased) | No verdict on the board | — | The exposure question, for the sessions since the last passing check | The check names what it found; then install the pinned image and check again [B13-I1, B14-M1, B14-N1, B10-M11] |
  | C8 | Image check | (a): any other fixed bit not at its provisioned value (`KEY_INVALID` against the value typed from the check sheet [R37-M3]; `ROLLBACK_REQUIRED` set in any copy (UI brainstorm rulings 2026-10-05 08:05Z, item 1, and 08:10Z)), or revision rows not equal to the reference for the id, or any other OTP row it cannot read (a row with only fixed bits, or a row outside plan §3b's set; C2 takes every row of the id's row set, the lock rows of pages other than 1 and 2 included) [R35-M3, plan R22-N6, R37-M2]; a page-lock row it cannot read is (iii), here for pages 1 and 2 and in C2 for the others, unless a more severe row also applies (UI brainstorm ruling 2026-10-05 07:15Z) | Condemned | (iii) | The exposure question | The condemned text [R27-M2] |
  | C9 | Image check | A payload still loaded (a `MNEMSYSW` container in the region before a secret session) | Not passed | — | None | "Write the wipe payload (§4.4), then check again" [B11-M3]; when C7 also applies, both are shown: install the pinned image, write the wipe payload, then check again (UI brainstorm ruling 2026-10-05 07:00Z) [plan R24-M13] |
  | C10 | Image check, or a payload write or wipe (§8 step 6) | BOOTSEL not seen | Not passed; nothing is recorded online, and C11 is its own pick [R35-M11] | — | None | "Check the button route and cable, then try again"; no seed, no plates (UI brainstorm ruling 2026-10-05 04:00Z) [R23-M5] |
  | C11 | Image check, or a payload write or wipe (§8 step 6), then online (UI brainstorm ruling 2026-10-05 06:55Z) [R35-I4] | BOOTSEL still not seen after the button route and cable steps | If the registry shows the CHIPID has taken seeds: Retired, terminal (UI brainstorm ruling 2026-10-05 08:35Z, item 2), no seeds and no plates; otherwise not passed, state unchanged | — | When retired: the exposure question, counted from its last passing check, or, with none, from its first session number's issue (UI brainstorm rulings 2026-10-05 08:15Z, item 3, and 08:55Z, item 2) [R40-M3] | "Use another provisioned SeedHammer"; the online app identifies the engraver by the CHIPID and revision id from the check sheet, with their check characters [R36-N4]; when retired, the C11 text below (UI brainstorm ruling 2026-10-05 07:00Z) [R23-M5, owner I3, R35-M6] |
  | C12 | Image check | No `KEY_INVALID` value or dump hash on the check sheet yet, and the fixed bits a prefix of provisioning's writes short of the complete sequence, the empty prefix of a board never provisioned included (provisioning still in progress, or not yet started) (UI brainstorm ruling 2026-10-05 07:40Z, item 5) [R37-M9, plan R25-N9] | Not passed, nothing condemned; decided alone, after C10 and C1 | — | None | "Finish provisioning" (on the empty prefix, "Provision this SeedHammer"): run provisioning, whose precheck resumes it, or starts it on a board never provisioned (row P1); no seed, no plates, no code; nothing is recorded online and the registry entry, if any, is unchanged [R38-N3, plan R25-N9] |

  **Condemned**: "Never use this SeedHammer again for any plate; destroy its whole
  control board (the main chip and the flash chip) when you dispose of it" (UI
  brainstorm ruling 2026-10-05 07:10Z) [R36-I2], with where to buy a new one, and, until
  disposal, keep it at least as carefully as an ms1 plate, never where one is kept
  [R37-M5]; ms1 plates wait for a newly provisioned
  SeedHammer [B14-M3, R15-M1, R23-M4]. **Retired**: v1 has one retired state and no
  retired-key outcome (UI brainstorm ruling 2026-10-05 04:40Z); the registry records it
  with its row, P7 (a resumed run's permanent refusal, registry above) [R38-M2], P9 or
  C11, and its plate rule is stated here once [R35-M6]. A retired
  board does nothing in Refugium, public plates included (UI brainstorm ruling
  2026-10-05 07:40Z, item 7, which drops "Retired by P9 may still engrave public
  plates") [R37-M10]. Retired by P9: "This SeedHammer cannot be used in Refugium. Every
  plate needs another provisioned SeedHammer", with where to buy one; retired by P7,
  the P7 text and the same sentence. Every Retired cause, P7, P9 and C11, is terminal,
  and a later precheck entry for a Retired CHIPID is refused with "This SeedHammer was
  retired" (UI brainstorm rulings 2026-10-05 08:30Z, item 4, and 08:35Z, item 2)
  [PLAN-R26-M10]; no Retired text offers any exit, neither the custody exit
  (custody bullet above) nor a later release (UI brainstorm ruling 2026-10-05 08:35Z).
  Terminal is not final against a worse verdict: a condemning result recorded for a
  Retired CHIPID makes it condemned, with the Condemned text, and it never returns to
  Retired (registry above) (UI brainstorm ruling 2026-10-05 08:55Z, item 1)
  [PLAN-R27-M5]; an exposure question answered at its retirement stands and is not
  asked again (registry above) [R41-M3]. If the registry
  shows it has taken seeds (a session issued before the closing check, step 6), no later
  release can pass an image check on it, so the text adds the condemned custody and
  disposal: "Never use it again for any plate; destroy its whole control board (the main
  chip and the flash chip) when you dispose of it", and until disposal it is kept at
  least as carefully as an ms1 plate, never where one is kept [R38-M12] (UI brainstorm
  ruling 2026-10-05 08:10Z), and the exposure question is asked, counted from the
  first session number's issue (UI brainstorm rulings 2026-10-05 08:10Z for P7, 08:30Z,
  item 3, for P9, 08:15Z, item 3, and 08:55Z, item 2) [R39-M2, R40-M3]. Retired by P7 or P9 for a board in progress
  with no session number issued carries no exposure (registry above) (UI brainstorm
  ruling 2026-10-05 08:10Z). Retired by C11, which has its own text and is terminal (UI
  brainstorm rulings 2026-10-05 07:00Z and 08:35Z, item 2) [plan R23-N5]: "This SeedHammer can no longer be
  checked. Never use it again for any plate; destroy its whole control board (the main
  chip and the flash chip) when you dispose of it" (UI brainstorm ruling 2026-10-05
  07:10Z), with where to buy one; no later check can reach it in BOOTSEL, and until
  disposal it is kept at least as carefully as an ms1 plate, never where one is kept
  [R36-M9]. A substituted plate (§8 step 7) also condemns. The offline row shows the
  verdict and the custody instruction; the online app records the outcome, under the
  registry's no-downgrade rule (above).
- **USB channel** (Brian, 2026-10-04 23:21). The card and the mk1 strings reach the
  SeedHammer II over USB in mnemonic-engrave's record format, **packed and written by
  the offline Sitting computer** [B7-C1]: the online app puts them on the plan stick
  (they are public), and the sitting packs them (mnemonic-engrave's library, linked,
  never shelled out) exactly as the plan's payload manifest says, writes the payload in
  BOOTSEL and afterwards writes a wipe payload over the region. Details:
  - **Container: mnemonic-engrave's systemwide container** (Brian, 2026-10-04 23:47;
    `SPEC_systemwide_payloads.md`, `MNEMSYSW`, its own flash region at `0x10D00000`),
    as mt1 records did. It is reviewed and shipped; admitting mr1 needs a new record
    class under its Rust-first rule, with vectors, which also adopts the container's
    false-flag rule for card sets (§14 item 4) [A7-I3, A8-M1, A9-N1]. The Sealed Payload carries only seed plates, in
    its version 2 (mnemonic-engrave's SPEC_encrypted_payload_delivery amendment).
  - **Cleartext, checked by digest** [A8-I1, A10-I1, B10-I1]. The systemwide container
    encrypts only secret records; the mk1 records, and the mr1 card as long as its new
    class is not secret, travel in cleartext, so there is no unlock code. A payload's
    digest (8 groups of 4 hex, 128 bits) covers its exact record list: the order, the
    count and each record's packed form. So **the online app fixes the payload plan**:
    each payload's ordered records (canonical lowercase strings in the packed form of
    their class) and where the queue is cut, written to the plan stick as a **payload
    manifest**. The sitting packs exactly the manifest and refuses to reorder or re-cut
    it. The online app computes each payload's digest with mnemonic-engrave's
    `sysw::pubhash` (§4.1) from the packed blob itself (pack, open, hash), never from
    its own input list, and refuses a payload whose blob, once opened, does not hold
    exactly the manifest's records in order [P-E6, R17-M3]; and the user writes **all 8
    groups** on the check sheet: a 32-bit prefix can be ground in seconds by the image
    it checks, and mnemonic-engrave's digest spec rejects even 64 bits on cost [A11-N2].
    At load the user compares the **SeedHammer's** screen with the check sheet, never
    only with the sitting's screen. At v1 the check sheet is the Payload Digest step 6 shows on the offline computer
    where the card was minted (design/SPEC_create_6_engrave.md STOP-1). That catches a wrong or swapped string, unless the
    Sitting image is itself bad: it holds the engraver in BOOTSEL, so it can also
    replace the firmware whose screen is compared (§4.4, "What the checks below can and
    cannot catch") [B9-M12, B11-I1]. The strings reveal every coin of the set, so they
    sit in the SeedHammer's flash only while it is engraved, in the creator's custody;
    between engraving days the SeedHammer stays unplugged in custody, and if it will
    leave custody the payload is overwritten first. Brian accepted this (2026-10-05
    00:13, "Cleartext, then wipe").
  - **Overwriting is a delivered payload** (Brian, 2026-10-05 00:14: "Sh2 is read only;
    the user will have to deliver a payload to over write after engraving"). The
    SeedHammer never writes or erases its own flash. After the last plate, the user
    reconnects it to the offline computer, which writes a **wipe payload** over the
    region in BOOTSEL (`me sysw wipe`, a random fill with no container magic) [A8-N4,
    B8-N4, B9-M6].
  - **One set per payload where it fits; never split a card** [A8-M5, B8-M2, A9-N2].
    The systemwide section cap is 32,734 bytes with no record-count cap, so a
    `3of5-2heirs` set's public strings most likely fit one payload (*inferred*). The
    online app may cut the queue at card boundaries (for example per engraving day,
    chosen in step 5 before the plan crosses), never splits one card's chunks across
    payloads (a split set loads with a false "secret unencrypted" flag), keeps each
    payload to 255 records or fewer (the digest's record count is one byte, and the
    container code does not enforce the cap, so the online app does) [A10-N7, P-E6],
    and counts cycles from the real cap for step 1's card.
  - **Each cycle**: the SeedHammer starts powered off; if it left the user's custody
    since its last passing image check, run one (no code needed) [B11-M11]; connect it
    to the offline computer, which writes in BOOTSEL on bus power; move the cable to its
    USB-PD supply; compare the digest with the check sheet; engrave; reconnect to the
    offline computer to write the wipe payload [A7-M2]. BOOTSEL not seen at the payload
    write or the wipe is rows C10 and C11 (UI brainstorm ruling 2026-10-05 06:55Z)
    [R35-I4].
  - **Records** are canonical lowercase strings without display groups [A7-I2].
  - **Writer.** The Sitting image needs a PICOBOOT writer: a bundled `picotool` built
    by the D2 pipeline, or a Rust implementation (§14 item 5) [A7-M3, B8-N3].
  - Seeds and ms1 strings never take this channel: a seed plate made at a sitting reaches the SeedHammer only
    sealed, in the Sealed Payload's own region [A7-M1].
- **Read-back is typed** [A6-I5]. The SeedHammer cannot read a plate: its inputs are
  touch and NFC, and upstream has no verify flow. Checking an engraved plate means the
  user types the string from the steel on the touchscreen and the fork compares it
  with what it held (§4.6.3); until the fork has that, the plate is typed into an
  offline sitting. For public plates, step 6 records only "engraving completed" and the
  closing sitting does the typed check [A6-M6].
- **QR codes on plates** (Brian, 2026-10-04 23:46). Steel plates carry a QR code beside
  the string, so a plate with damaged characters can still be read [A8-I3, B8-M1,
  A8-M7].
  - **ms1 plates carry a Standard SeedQR** (the BIP-39 words as 4-digit indices, as
    upstream SeedHammer engraves on its seed plates; the Coldcard Q cannot read Compact
    SeedQR) (Brian, 2026-10-05 00:12, "SeedQR (the words)"), never a QR of the `ms1` string. The
    ms1-plus-SeedQR plate is a new fork layout (§14 item 8): the fork encodes the QR
    from the same held words that passed the typed read-back, with test vectors, since
    the read-back checks only the string [A9-M1].
  - **Readers in v1**: the Coldcard Q, the one v1 signer with a camera, reads a Standard
    SeedQR as words, and reads a public plate's QR, showing it as text to type [A9-M2]
    (Brian, decision card 2026-10-05 03:41Z). Camera read-back on the
    offline computer is later (§13). Never a phone, since even public plates reveal the
    set.
  - **An ms1 plate's QR is the seed** in one photo. The "where secrets are shown" rule
    (§4.6.2) and the kit notes say: never photograph it; store the plate covered. The
    kit-note line beside each ms1 plate says what the QR holds: a Standard SeedQR of the
    seed's words, no passphrase, four digits per word, readable by a signer's camera or
    any offline QR decoder (§4.6.3) [B9-M8, A10-N4, B10-M10].
- **Blocker:** engraving the `mr1` card needs the `mr1` port in the SeedHammer fork,
  which does not exist yet, and mr1 documents no other route. Until the port ships,
  step 6 cannot finish for the card, so Create cannot reach registration. The port is
  a prerequisite milestone alongside M0 [R17-M1].

### 4.5 Framework

The thread "App framework and reproducible builds" owns the framework and the build
pipeline (`desktop-app/RECOMMENDATION.md`). Brian adopted Slint (pure Rust) on
2026-10-05 at 03:41 UTC, after the spike. One Nix flake builds it: Linux and Windows
builds are proven, and macOS, cross-built on Linux (addendum O-1, decided by Brian
2026-10-05 11:00Z) and a tier 2 build (Brian, 13:51Z), has not been attempted yet
(addendum G-14; UI brainstorm ruling
2026-10-05 09:50Z, item 1). How this spec's rules are met in Slint,
and how builds are made reproducible, is in `design/SPEC_framework_slint.md`, which
this spec governs. The rest of this spec stays framework-neutral (framework addendum
P-1, from refugium-wallet PR 3, head commit 12d81b1c183006a83c19c19f074600f7adfe088f) [C2-I1].

### 4.6 Online app, seed sitting and closing sitting (D13, D14) [R3, R4, R5]

**Why this works.** Daily use and every future epoch need only public keys: members
differ only in the unhardened branch (`/<M;N>/*`), so each seat's one account xpub
covers every epoch and slot (mr1 spec §2). A new key round (a move, or a seed reused at
the same seat) is a fresh USB export for a seed on a signer, and needs the seed loaded
from its plate (§4.6.6) for a seed on no signer. Signing happens on the signer. A cold
seed is needed only to engrave and check its ms1 plate and for mr's checks that compare
seeds with the card. Those run in **sittings** (D14).

**Who does what** (D14, with [A5-I2]). The **SeedHammer** fork takes the seed words on
its touchscreen, shows each seed's letter, checks the set, engraves the plates and
checks each plate the user types back. Everything that is mr's own logic (seat records, child detection, the
closing runs, address checks) runs in `mr-codec` on the **offline computer** (the
Refugium Sitting image, §4.6.2), and moves to the SeedHammer only feature by feature,
each one passing `mr-codec`'s test vectors, since the fork is a second implementation
in Go (§4.1, §14 item 8). The SeedHammer II has no camera: it has a touchscreen, a
display and an NFC reader [A5-I1].

#### 4.6.1 The online app

- **Its one seed is the shared hot child** (Brian, 2026-10-04: 22:32 one hot seed;
  22:34 "Child from sitting"; 22:57 "One shared child"): the BIP-85 child mr1 makes for
  the cheap spending wallet. **Every card names it** (Brian, decision card 2026-10-05
  13:43, "Every card"; mr1 §5c *Sharing the cheap wallet*, §9 Q43, spec PR 45,
  af81664) [A5-C1]: the first setup with the spending wallet mints the child with
  `--hot-child` from its public record (§4.6.4), and every later setup names the same
  child with mr's **sharing form**, `--hot-on <set>` without `--hot`, which writes the
  named card's child entry on the later card (23 bits, one of the card's 16 entries;
  no wire change). So moving any setup to a new set keeps the spending wallet, with no
  new hot words, and each kit shows it. The online app holds no cold seed, so a later
  setup is a record run too: `--hot-child <P>:<len>`, the child's `--hot-record` at
  its index i, taken from the named cards' child entry (mr's history floor, never
  `hot_floor`, which is for a new child), its `--hot-key` records from
  `hot_public_record` called again at i on the profile's hot seed (a later card may
  need a key at a hot seat path the first record lacks), `--hot-parent-passphrase`,
  and `--hot-parent-fp` where the card needs it.
  It gives every card in the bundle as `--sibling` or `--bundle-card` and names with
  `--hot-on` **every given card whose hot seat holds the child**, as mr requires, with
  that card's `--sibling-keys` where it has neither a fingerprint nor a Pubkeys TLV
  key at its hot seat; when no card has a hot seat, it names one card whose entry
  names the child (any one: they share index i), and the other cards naming it are
  only given, so an answer about them refuses nothing. A named card with no hot seat
  (the cheap-wallet-only default) mr admits by its entry alone, printing that it is
  unconfirmed and that the closing sitting checks it; mr also asks, for each card it
  cannot confirm, whether it is the user's own card with this child. The app shows
  mr's prints and questions verbatim and the user answers each; the app never answers
  for them. A "no" on a named card is refused by mr; when the profile's records show the
  app made that card, it then says "Refugium made set <id> on this profile, naming this
  spending wallet" and asks once more (a profile restored from plates shows the card's
  set id and child entry instead of that line), and on a second "no" offers another card whose
  entry names the child; when the user disowns every such card, it mints the setup
  without the sharing form, as below. The closing sitting asks
  again, in mr's parent-run wording, about each card seed P cannot confirm or
  disprove; the user answers as before unless the card is not theirs (mr1 §5c).
  **When the child's letter, or seed P's letter, is taken on the later card by
  another seed** (a different fingerprint: a holder's, a reused or an existing heir's
  seed, or a lettered bundle entry; seed P itself on a seat, with the child's parent export's fingerprint, is no clash; a seed the
  creator makes is remade instead, §4.6.3), mr refuses the sharing form (the child's
  letter, with no override), or, for P's letter, the card holds two seeds of one
  letter. mr now refuses that before engraving (mr1 PR 47, 0cf68d8, §5c *The
  parent's fingerprint*): a record run whose card has a non-hot seat of P's letter
  must be given `--hot-parent-fp`, seed P's master fingerprint with the passphrase the
  child was made with. The app takes it from **the child's parent export**: the export
  made on seed P's own signer (§4.6.3) that the profile stores with the child's
  record. On the setup whose hot-seed field took the child, that is P's seat export at
  its step 3, made with the passphrase P is seated with; the hot-seed field refuses a
  passphrase answer that contradicts it (§4.6.4). On a profile restored from plates,
  it is the export made on P's signer at "Restore the spending wallet" (§4.6.6), with
  the passphrase that derives the child; a later setup naming the child on a restored
  profile needs that restore first, since without it the profile has neither the
  hot seed nor this export (*default*). A profile restored after a device loss skips
  that restore (§12) and makes a new child instead (§7), whose hot-seed field stores
  its own parent export as above. It is never a later setup's own export of P, a
  fingerprint looked up by letter, a holder's record or a card's Fingerprints TLV. A
  later setup that seats P again compares that seat's step-3 export with the child's
  parent export at step 4 (this setup's exports arrive at step 3): another
  fingerprint is seed P with another passphrase. The app first says "Seed <P> was
  exported with another fingerprint than when the spending wallet was made: export it
  again with the passphrase the spending wallet was made with, or keep this one".
  Until a pass given `--hot-parent-fp` proves the stored export, it may be the wrong
  one, so the app also offers "the earlier export was wrong": this setup's step-3
  export then replaces the child's parent export, the minting setup is listed as
  needing to mint again with it and engrave again before any deposit (its closing
  sitting's step (1) would refuse it anyway), and this setup mints with the new
  export; kept, it is a clash of P's letter,
  which mints without the sharing form like any other. The first setup
  always passes it, since P fills a seat there; a later setup passes it whenever P or
  any seed of P's letter fills a non-hot seat. Each such seat with another known
  fingerprint is refused; one whose fingerprint is unknown (`00000000`) only warns,
  and the app shows mr's warning without its last clause (the online app cannot mint
  with seed P), for the closing sitting to check by key. The app's own step 2 or 4
  check stays as a backup: it compares the fingerprints of every seat of P's letter,
  from its exports and holder records, with the child's parent export (FOLLOWUPS
  `mr-gui-q43-parent-letter-clash`, resolved). So the app finds both clashes at step 2
  or 4, and at step 7 only for a seat of unknown fingerprint (the setup is then minted
  again and engraved again before any deposit, the plates Refugium lists destroyed),
  and mints that setup without the sharing form (Brian, decision card 2026-10-05
  14:20, "Mint without", for the child's letter; seed P's letter follows the same rule,
  *default*, §14 item 7): the card names no hot child, its closing sitting needs neither seed P nor the
  parentage check, and its kit notes say "this card does not name the spending
  wallet: set <id> does, so keep a card that names it" (when the user disowned every
  card naming the child, it says only "this card does not name the spending
  wallet"). **A hot seat shares the child
  only when the named card has a hot seat** (mr's `--hot-on` with `--hot`, §4.1). So
  a hot seat (Advanced or Manual) is offered only on the first setup with the
  spending wallet, or on a later setup when an earlier card with a hot seat carries
  the child; otherwise mr would need a second child (a record run refuses the shared
  one at or below its floor), which mr puts on a device of its own, and this app
  holds only one. Refugium refuses that case and says why [A6-I2]. The seed
  arrives once, through the **hot-seed
  field** (§4.6.4), lives in the encrypted profile file (§10.3), and signs the spending
  wallet (BIP 86 account 0, the purpose mr writes). A compromise of this computer
  touches every setup that names the child (§7).
- **No other field takes a seed.** Every field except the hot-seed field and the two
  passphrase fields (profile passphrase, RPC password; masked, kept out of history)
  refuses and clears text holding a run of 6 or more BIP-39 words or a word beginning
  with `ms1`, whatever the checksum, and clears the clipboard after a paste.
  Split words at whitespace and then at `,` `;` `:` `=` `|`. Skip list numbers at the start
  of each word, including `1.`, `2)`, `3:`, `(4)`, `[5]`, `#6`, `7-` and `8 -`. Ignore punctuation
  around a word. Words joined by `|` `/` `.` `+` `_` `-`, an en or em dash or brackets count as
  separate words, and so do words with ` | ` or ` / ` between them. Only in a field that asks
  for a file ("Save to", "Open from", "Cookie file", "New public kit file"), and only for a path that
  starts at a root, a home, a drive or a share, count each folder and file name alone, and names
  of one word each in a row; 12 words in a row over any names still are a phrase. In every other
  field a path is ordinary text. Standalone punctuation outside these markers breaks a run. Its text says what
  already happened: "This looks like seed words. Refugium never takes cold seeds here.
  If these are the words of one of your cold seeds, treat that seed as exposed: before
  any deposit, make a new seed for its seat; if the setup holds coins, plan a move
  (Recovery manual)." In "Kept at" the first line is gentler ("Use a code, not a list of
  ordinary words") [B3-I5, B4-N2].
- **No field takes a private key.** Every field of the rule above (every field except the
  hot-seed field and the two passphrase fields) also refuses and empties itself on a private
  key, after the seed rule (which wins on a text both refuse). A text holds a private key when
  one of these is true. (1) A longest run of ASCII letters and digits has 20 characters or more
  and begins, in upper or lower case, with `xprv`, `tprv`, `yprv`, `zprv`, `uprv` or `vprv` (a
  shorter piece holds nothing of the key, so a name such as "xprv notes" stays). (2) With
  everything but ASCII letters and digits taken out of the text, some characters in a row check
  as base58check and are a private key: 51 or 52 characters that are a WIF key (first byte 0x80
  or 0xEF; 33 bytes, or 34 bytes that end in 1), or 111 characters that are an extended key
  whose 46th byte is 0, whatever its first four bytes. The text (RS-04): "This is a private key.
  Refugium Wallet never takes one, and nothing was kept. If it comes from one of your seeds,
  treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium
  holds coins, plan a move (Recovery manual)." The field then drops further typing and a pasted
  clipboard is emptied, as after the seed rule. Fields for public records, the scan window,
  Paste and Import show RS-04 alone; for a seed they keep their texts.
  These checks cannot reliably recognize incomplete, mistyped or case-changed WIF keys,
  numbered WIF lines, a key with its beginning cut off, or a damaged extended key whose
  prefix is split into groups or joined to other letters or digits. They do not normalize
  full-width letters or interpret literal escape sequences. They do not check for encrypted
  6P keys. A 64-digit hexadecimal value can be a transaction ID, so only the public record
  fields apply the additional hexadecimal rule. A partial key may already be in a saved
  draft. Never enter private material to test the guard.
- **A save file with a private key.** A file that holds a whole private key is not opened, and no
  save writes one: `SPEC_gui_save_load_v0.md` SL-2 "A private key in a file". There is no text
  RS-05.
- **No field takes an over-long value.** Every field the seed rule guards also refuses and
  clears a text longer than its class takes, after the seed rule (which wins on a text both
  refuse), and leaves the clipboard alone. The classes: a participant's or a refuge's name,
  at most 200 characters; any other one-line field, a file path among them, at most 4,096 (Linux's
  PATH_MAX); a multi-line field (Card strings, a plate, a key record), at most 16,384 (over
  twice the longest card, 64 strings of 96 characters in groups of 4 with line breaks,
  7,679). Characters are Unicode scalar values. Its text: "This is longer than this field
  takes: at most <n> characters. The field was cleared; nothing of it was kept." with <n>
  written with commas (200, 4,096, 16,384). A value already in a saved file opens as saved
  (FOLLOWUPS `monkey-f2-open-over-long`). [monkey F2]
- **A password field takes at most 100 characters.** The Save and Open dialogs' password field
  and the Sitting window's passphrase fields refuse and clear a longer text with the same text
  (<n> = 100) and leave the clipboard alone; 100 is a SeedHammer passphrase's cap (BIP-39 sets
  none). [monkey F2, FOLLOWUPS `monkey-f2-secret-field-length`]
- **Keys come from signers** over USB at each seat's Refugium path, during the seed
  sitting (§4.6.3), for every cold seed, including seeds that will not stay on a
  signer. Holder seeds come as key records (`[fp/path]xpub`) from the holder's own
  export [A3-I2]. After minting, the library mints the set's mk1 strings
  (mr master prints one `mk encode … --policy-id-stub <stub>` line per seat,
  `crates/mr-cli/src/create/kitrun.rs:441`, the stub on its `(0, 0) stub:` line,
  `crates/mr-codec/src/plates.rs:1073`; draft 23 re-baseline of "`--from-md1`"),
  which step 6 engraves and the app keeps as the set's public keys.
- **Letters.** The user types each seed's letter, as the SeedHammer shows it, against
  the key the app just exported. A seed reused from another setup is not made or typed
  again: the plan lists it as a letter in use, marked "reused", and the online app
  matches the new export with it by fingerprint [A6-M4]. A signer reports no letter, and the binding of letter
  to seat is checked by the closing sitting [A3-M1, B5-I7]. mr's fixed texts for
  letters it cannot check are shown verbatim, with the app's note beside them: "the
  closing sitting checks this (step 7)" [A4-M9].

#### 4.6.2 Sitting rules

- **The offline computer is a separate computer** (Brian, 2026-10-05 00:39, D17)
  [A10-I2, B10-I2]. It is a
  computer that never goes online again once the Sitting stick is written, for example
  a cheap used x86 laptop, and it is never the online computer rebooted: on the same
  hardware a bad image can leave data where the online system will find it: on the
  disk and its boot partition, and in the firmware's variables, which no disk removal
  reaches (*inferred*, general platform facts) [A11-M7]. Its internal disk is never mounted, and its
  camera and microphone are covered during sittings. *Default*: the project ships a
  reproducible minimal live image, **Refugium Sitting**, with `mr-gui`, its fonts and a
  screen reader, built by the D2 pipeline. It boots on x86-64 PCs and on Intel Macs
  without a T2 chip. Intel Macs with a T2 chip (2018 to 2020) are not supported as the
  offline computer in v1 (Brian, 2026-10-05 01:55; their external boot needs the
  Startup Security Utility's "No Security") [P-E10]. They would also need external
  boot allowed in that utility, and their keyboard and trackpad need a driver outside
  the mainline kernel (t2linux's `apple-bce`, *inferred*) [R17-N2]. Apple Silicon Macs
  cannot boot it.
  Secure Boot is turned off on this computer (*default*). A Secure Boot route
  (Debian's signed shim with an enrolled Refugium key, MOK) is not in v1: its signed
  boot loader and kernel would sit inside the reproducible image, and the MOK key
  would be a new long-lived root (*default*). Refugium never ships its own shim: a
  shim signed by Microsoft needs a legal entity and an EV certificate [A6-M14, P-E9].
- **The Sitting image is the root of trust** [B8-C1]. Every sitting runs inside it,
  and it alone touches the SeedHammer over USB, so a tampered image defeats every later
  check. Hence:
  - **Getting it, and what checking it means** [B9-I1, A9-M9]. The check is only as
    good as the machine that hashes the **written stick** and checks the release
    signature: a second device can confirm the published number, not the bytes. So
    Guided asks at step 1 how the stick will be written:
    - **on another computer** (recommended): any computer the online one has never
      touched, for example the used laptop before it becomes the offline computer; it
      downloads, verifies and writes;
    - **a stick from a trusted person** who verified it;
    - **on this computer**: allowed as an accepted risk the user ticks, recorded in
      the profile and named in the kit notes, with the offer to hash the written stick
      on a second machine before first boot.
    The hash covers the stick's first N bytes, N being the image length the release
    states (a live image is written to the whole device, partition table included). A
    release is one file: the image, then a trailer at byte offset N holding the signed
    manifest (a release version, N, the image hash, the pinned fork image hash, the
    pinned fork key hash, the accepted earlier fork releases, a retired fork key hash
    list (empty in v1, kept for later releases), the reference data keyed by revision
    id) and its minisign signature; the trailer is written to the stick with the image,
    outside the hashed bytes [P-E12]. A verifier finds the trailer by its fixed magic
    and refuses it unless it starts at exactly the N its signed manifest names; N, the
    hashes, the accepted list, the retired-key list and the reference data are read only
    from the signed manifest [R25-N3, plan R13-N7]. The manifest and its signature are
    also published as separate files beside the release (*default*), so the guide can
    give the command per operating system (`minisign -V` on them, then a hash of the
    first N bytes); the release also ships a small verifier. The booted image reads
    nothing on its own stick past N: no persistence and no scan of other partitions on
    it (*default*) [R17-M4]. On a mismatch: do not boot the stick; write it again on
    another computer, or get one from a trusted person [B10-M9, A10-N5]. Once written,
    the stick never goes back into the online computer. **Later releases** (fork
    updates, fixes, recorded retail row sets for new board revisions (§4.4) [R22-N4], an
    heir's recovery decades on) are checked on the offline computer itself: the
    installed Sitting image verifies the new release's signature against the release key
    it pins, and the hash of the new stick's first N bytes, mounting the new stick
    read-only, before it boots; it refuses a release whose version is older than its own
    [R17-M4]. The retired-key list stays empty in v1; a later release may use it
    (rotation, §13) (UI brainstorm ruling 2026-10-05 04:40Z). Revision-id records are
    append-only, so each release carries every earlier release's records (UI brainstorm
    ruling 2026-10-05 04:00Z) [R23-N3, R24-N2]. So a later stick may be written on any
    computer. This guards against a corrupted download only, since a bad installed image
    would pass anything; a release used for the custody rule (§4.4), or after any
    mismatch, is obtained and checked as the first stick was [B11-M8, B12-M3]. The
    signing key's fingerprint, the image hash and N are shown on step 1's card and
    confirmed on a second device (a phone, or a previous verified release's printed
    Recovery manual) [B9-N2, R17-N3].
  - **The kit notes name the image's hash and where a copy of the image is kept**, so
    an heir boots the same image or one checked the same way, and say the plates do not
    depend on it: any codex32 decoder and the md and mk tools suffice [B9-N4]. §10.1
    states this residual trust, largest when the stick is written on the online
    computer.
- **"What you will need" card** (step 1): **one shopping list**, each item once with
  why it is needed, so the burden shows up front rather than one gate at a time [B4-I8,
  B5-M10, B6-I7, B10-I4, B10-M7]:
  - the **offline computer**: a second x86 computer that will never go online again
    (§4.6.2): not a 2018 to 2020 Intel Mac (T2) or an Apple Silicon Mac, and one whose
    firmware lets you turn Secure Boot off [R17-M2];
  - a USB stick for the **Refugium Sitting** image, and a **sitting drive** that stays
    with the offline computer;
  - **plan sticks**: one new USB stick per crossing, never brought back (the card says
    how many), or, in Advanced, one write-protect stick of a tested model (§4.6.2
    "Channels") [B11-N4];
  - the **SeedHammer II**, bought new and sealed, with its own USB-PD wall supply, and
    a small screwdriver if the plan finds that the button route needs the case opened
    [B11-N4];
  - a wired keyboard, and camera covers for both computers (§4.6.3);
  - the **signers**: how many Coldcards, and the Coldcard firmware floor (§4.3);
  - how many **seeds, plates and sittings**, and the expected remakes (on a later
    setup whose card names the hot child, seed P too, for the parentage check, §12);
  - **time**, from the library's plan: how much typing each sitting needs and about how
    long ("about N characters, about H hours; you can stop after any run, except in the
    seed sitting's final words phase") [B9-N3], the touchscreen read-back of each ms1
    plate included [A6-I5]; **engraving hours** per sitting from the plate count (about
    21 minutes for one cut in mnemonic-engrave's measure, so a `3of5-2heirs` set is a
    day or more of engraver time, *inferred* for public plates) and the number of
    payload cycles (§4.4) [B7-M4]; the seed sitting's **final words phase** as one
    unbroken block of about H hours (every ms1 plate cut and typed back), with the user
    present throughout and the cost of stopping (every unengraved seed made again)
    [B8-M6];
  - the one-time **engraver provisioning** (§4.4), which burns a key into the
    SeedHammer and cannot be undone, and must pass before the SeedHammer takes a seed
    [B9-M11].
- **Accessibility, said plainly** [B6-M8]. The SeedHammer has no screen reader, and
  ms1 plates are unlocked or typed on its touchscreen. A user who needs a
  screen reader runs every other sitting on the offline computer, whose image carries
  one, and needs a sighted helper they trust with the seed for ms1 engraving. The card
  says so.
- **Network refusal** (offline computer). "Network up" means any non-loopback
  interface with carrier or association, any non-link-local address on a non-loopback
  interface, any default route, or a Wi-Fi or Bluetooth radio that is not blocked or
  off. The Sitting image carries no network, Wi-Fi, Bluetooth or cellular-modem
  drivers, built into the kernel or as modules: the USB-net (`cdc_ether`,
  `rndis_host`, `cdc_ncm`), `thunderbolt_net` and `firewire-net` drivers, the WWAN
  core and its drivers (`mtk_t7xx`, `iosm`, `mhi_wwan_ctrl`, `mhi_wwan_mbim`,
  `mhi_net`), the USB modem drivers (`option`, `qcserial`, `sierra`, the USB serial
  core `usbserial` with its generic driver, `cdc_acm`, `cdc_wdm`, `qmi_wwan`,
  `cdc_mbim`) and `ppp`; none is needed by a sitting [R17-M6, R18-M6]. So network
  hardware with no driver bound is inert and counts as off (Brian, 2026-10-05 01:55)
  [P-E11]; any bound network or modem driver, any `wwan` class device, or any network
  interface other than loopback counts as up (*default*, R17-I4) [R18-M7]. The image
  carries no tunnel driver, built in or as a module (`ipip`, `sit`, `ip6_tunnel`,
  `ip_gre`, `ip6_gre`, `ip_vti`, `ip6_vti`), since each adds a fallback interface
  (`tunl0`, `sit0`, `ip6tnl0`, `gre0`, `gretap0`, `erspan0`, `ip6gre0`, `ip_vti0`,
  `ip6_vti0`) when it is built in or loaded, so a booted image shows only `lo` (the plan
  tests this) [R17-M6, R20-M4]. The guide asks for no network cable in the offline
  computer, since out-of-band management firmware on some laptops (Intel AMT) can use a
  wired port without the operating system, and for its Thunderbolt and FireWire ports to
  stay empty [R17-M6]. The sitting refuses to start while any holds, names what it saw
  and how to turn it off, and re-checks while it runs; if one comes up, it blanks every
  secret, shows one non-secret screen (the plate in progress, if any) and
  stops. No override. A
  Bluetooth keyboard cannot be used. On the SeedHammer, the fork keeps the NFC radio
  off while any secret is held [A5-M7].
- **Where secrets are shown** [B7-I2]. Whenever seed words, an ms1 string or an ms1
  plate is visible or being typed, on a signer, the SeedHammer or the offline
  computer: the online computer is closed, or its camera covered and turned away;
  phones are out of the room or face down; an engraved ms1 plate is turned face down
  once its read-back is done, and its SeedQR is never photographed. Every step that
  shows or takes a secret names this rule: the seed sitting's words phase and
  engraving, Resume's View Secret, the closing sitting, and every sitting in §4.6.6.
  One carve-out: the hot child's own words may be shown with the online computer's
  camera uncovered, since that computer holds them anyway; the parent's words never
  [B8-N1].
- **Secrets in memory only, and the power-off rule** [B5-M3, B7-I3, A7-M2]. No sitting
  writes a secret. The honest fork firmware never writes flash (a bad Sitting image
  could change that, §4.4), so what it holds is in
  RAM until power-off; its own spec says a wipe is not a control. So the seed sitting
  carries mnemonic-engrave's operating rule: "Do not leave the SeedHammer while it
  holds a seed or cuts an ms1 plate", and "Power it off (unplug its supply) when the
  last ms1 plate is checked". The plate result codes are accepted only after the user
  ticks "SeedHammer powered off", and any later USB connection starts from a
  powered-off machine. Public results are kept on the sitting drive (below); on the
  SeedHammer they are gone at that power-off, and a payload region is overwritten by
  a wipe payload the offline computer writes (§4.4).
- **The plan comes first.** A sitting opens by showing its plan in the library's step
  1 words and asks the user to confirm it before any seed is typed. The SeedHammer's
  plan is small: the plan id (4 words from the check-sheet list), the session number,
  the number of seeds, the letters already in use and the session's image-check code
  (§4.4), typed on its touchscreen; it then shows its own CHIPID for comparison with
  the check sheet [A5-I1, A7-M1, B8-N2, B10-I4, B11-M1, B11-N5].
- **Result codes, not free text** [B6-I3]. What a sitting hands back can be typed
  without running anything, so every result carries a short code the sitting shows and
  the online app recomputes. They guard against a skipped step, not against an
  attacker.
  - **A verified ms1 plate** [A7-M5, B7-M5, A8-M3, B8-I1]: the letter plus 4 words
    from the check-sheet word list, from a hash of the plan id, the letter and the
    seed's no-passphrase master fingerprint (8 hex). The SeedHammer computes it from
    the words (upstream already computes that fingerprint) and shows it **only after
    that plate's typed read-back passes**; before the power-off prompt it shows one
    summary screen of every letter's code. The user writes each code on the check
    sheet, in a row the sheet reserves per letter, and types them into the online app
    once it is open. The online app recomputes the words from the exported key's
    fingerprint when the seed has no passphrase, and never shows that fingerprint
    before the code is in. For a passphrase seed the export cannot give the
    no-passphrase fingerprint, so the app checks the letter only and says so; the
    closing sitting checks the rest. **A lost code** comes back from a plate re-check
    in a sitting (§4.6.6), which recomputes the same code from the plan id and the
    plate; the disabled mint reason offers it ("Lost the code for <L>? Re-check plate
    <L> in a sitting"). The codes have no use after mint.
  - **A closing run:** 4 words from the check-sheet word list, taken from a hash of the
    plan id, the run's name, the card digest and "pass". A wrong code is refused with
    "type the code your sitting showed for <run>". Only pass codes open gates. A failed
    run's detail is entered by picking from the plan's own seats and plates and the
    parentage outcomes wizard step 7 lists (plan A7's ids PA1 to PA14; a fixed menu the online app builds), never free text, which could carry data out; a pick
    still carries a few bits per failed run, which is accepted; unknown detail maps to
    "run the sitting again" [B7-M6, B9-I2, A9-I1, A10-M9].
  - **A holder's run** uses the kit-sheet digest and the seat number in place of the
    plan id and card digest, since a holder has the kit sheet but not the plan; each
    kit sheet prints its digest [A7-M6]. A holder's image check after the holder's plan is
    issued, which runs before mint and so before any kit sheet exists, uses the holder
    id from the holder's plan instead (§4.4) [B10-M5]; a holder's provisioning closing
    check, which runs before that plan exists, takes neither and shows only the closing
    code, over the provisioning number and the CHIPID (§4.4, "Its code") (UI brainstorm
    ruling 2026-10-05 08:30Z, item 2) [R39-I2].
- **The paper.** The user keeps a short **check sheet**, written by hand (a holder's
  arrives with one printed line, below), headed "Check sheet: not a seed", in words from
  a list disjoint from BIP-39 [B5-N2]. It gets:
  - the **policy check** (6 words from the template and its settings), written at the
    step-4 pre-flight when the plan is final, since step 2 can still change the
    template [B6-M6];
  - from the closing sitting: the policy check recomputed from the steel card (it must
    match), the address step 9 will hand out, and, on each setup whose card names the
    hot child (the sharing form's included), the spending wallet's first address [A6-N6];
  - an open holder's seat check (`sc:`) from the closing sitting, for the holder's
    own run (§4.6.5) [A6-I3];
  - each creator-made seed's plate code, one row per letter, from the SeedHammer's
    summary screen, crossed out after mint [B9-M2];
  - at the precheck, the engraver's CHIPID (all 16 characters) and its revision id (16
    characters, written like the CHIPID, plan §3b) [R29-N5], with their check characters,
    compared with the online app's copy [R21-I1]; at provisioning's closing image check,
    the `KEY_INVALID` value set at provisioning (clear or 0xC) and the dump hash of its
    full OTP dump (UI brainstorm rulings 2026-10-05 07:15Z and 07:25Z) [R37-N6]; and,
    from the online app, all 8 groups of each payload's digest (§4.4) [B9-M3, B9-M12,
    B10-I1, B10-M1, B11-N2];
  - for a holder who engraves on their own SeedHammer, their own check sheet: printed
    by the creator's online app with the holder's provisioning number, which goes on
    this sheet (UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 1), and its
    check characters (the R40-M2 fold), and blank lines on which the holder writes the
    CHIPID and revision id by hand at the precheck (UI brainstorm ruling 2026-10-05
    08:55Z, item 4) and the two closing values at the closing check; nothing else on it
    is printed (§4.4 holder bullet) [R40-M2, R41-N4].
  An address is written as the 10 characters after its prefix (the human-readable
  part, the `1` and the witness-version character, such as `bc1q`, `tb1p` or
  `bcrt1q`) and its last 10, about 100 bits [A6-N3, B6-N2, B7-N2]. Steps 8 and 9 tick the
  signers against this paper [B5-C1]. After step 9 the sheet is kept with the
  creator's own kit, which names it in the kit notes, and the abandon list includes it:
  it identifies a funded address [B6-M12].
- **Replacing the sheet** [B5-I2, B6-M5]. A legitimate edit after it was written, or a
  lost sheet, is handled by a seed-free **policy sitting** that confirms the plan in
  words, shows what changed and re-issues the policy and address lines. The spending
  line needs the parent seed, so it comes from a **spending-line sitting** with that
  seed. The closing sitting's mismatch text names the policy sitting.
- **Channels: one way only** [B8-C1, B9-I2, A9-I1, B10-I3, A10-M8, A10-M9, B10-M12]. A
  read-only mount stops an honest image writing by accident; only hardware stops a bad
  one. So each plan crosses on a **new USB stick, never brought back** (Guided
  *default*). Advanced may instead use one **write-protect stick** whose switch the
  stick's own controller enforces, from the models the plan has tested with a raw write
  as root (`blockdev --setrw`, then `dd`); whether a given model's controller enforces
  it is *inferred* until tested. Never an SD card's lock tab, which only the card reader
  and host honour (*inferred*) [A11-N4]. The user sets the switch on the online computer
  after the plan is written, and the honest sitting refuses that stick while it reports
  writable: "Turn the stick's write-protect switch on, on the other computer, then
  insert it again." The sitting mounts every plan stick read-only
  (`noexec,nodev,nosuid`), reads by name and unmounts. The sitting keeps what it saves
  (typed public strings for resume, payload files) on a separate **sitting drive** that
  stays with the offline computer and is wiped only there. Nothing returns to the online
  app but what the user types: pass codes it recomputes and picks from fixed menus (a
  few bits per failed run). Four typed returns are not recomputed on entry, so they
  remain a channel that §10.1 names: a holder's key record from a sitting (§12), which
  can carry about 256 bits; a passphrase seed's plate code; the engraver's CHIPID
  and revision id, whose check characters come from the same image, the CHIPID checked
  at plan entry against the SeedHammer's own display and at mint by the image-check code
  [B11-M1, B12-M1, R23-M2], and the revision id typed after each image check compared
  with the registered one (§4.4, row C3) [owner I1]; and the engraver's `KEY_INVALID`
  value and dump hash (about 65 bits: the 64-bit dump hash and one bit of `KEY_INVALID`,
  never recomputed online), entered at provisioning's closing check, a holder's closing
  report included, and afterwards only compared with the registered ones (§4.4, row
  C3) [R37-M4, R38-N1]. The provisioning number crosses the other way, online to
  offline, and the closing check's closing code that carries it back is recomputed
  online, so it adds no return; at the one closing check that opens a session, the
  session's code is shown beside it, as a second code, and is recomputed too (UI
  brainstorm ruling 2026-10-05 08:30Z, item 1)
  (§4.4, step 6) (UI brainstorm ruling 2026-10-05 08:05Z, item 2) [R38-I2]. Where the
  holder's signer is at hand, step 3 exports from it over USB and no key record is
  needed; a record typed from a sitting stays the channel §10.1 names [B11-M6, B12-N7].
  The plan carries a random plan id and the draft revision; the online app refuses
  results for another plan. The plan also carries the engraver's CHIPID, the payload
  manifest (§4.4) and the seats' device records from the step-3 exports, which the
  closing runs need [A6-M16]; no plan stick crosses before step 3 (§4.4). The abandon
  list names the plan sticks and the sitting drive's files for the plan (§8.2). For a
  live setup, used plan sticks hold every public string of the set: they are wiped on
  the offline computer after the closing sitting, or kept with the sitting drive
  [B11-N7].

#### 4.6.3 Seed sitting (wizard step 3) [D14]

Brian's flow (2026-10-04 22:52): Refugium says how many seeds the set needs; the creator
makes them on a hardware wallet (dice entered on a Coldcard as the alternative); the
SeedHammer checks the set before it
engraves anything. The online app never receives a word, but the online computer is the
machine D13 distrusts, so **no seed's words are shown near it**: each seed has a words
phase and an export phase [B6-I1].

1. **Before any seed is made** (step 1's card and step 3's opening): the Coldcard
   entropy advisory [A4-C1, B5-I4, A5-M2]. Coldcard's own changelog ("July 2026
   Security Advisory") says firmware from 2021 to July 2026 produced poor entropy and
   that master seeds can be trusted only from releases after 5.6.0 (Mk4, Mk5), 1.5.0Q
   (Q), 4.2.0 (Mk3) and 6.6.0 (Edge). A Coldcard that makes a seed must run at least
   5.6.1, 1.5.1Q, 6.6.1X or 6.6.1QX (*default*: the release after each listed level);
   a signing Coldcard runs Edge, so 6.6.1X or 6.6.1QX. From those releases, a new seed
   requires the user's own entropy (key presses, dice or coins), and the guide says so.
   An existing seed is asked "Was this seed generated on a Coldcard before those
   versions?" with three answers; "yes" and "I don't know" are both refused [B6-M10].
   Step 3 reads each Coldcard's firmware version over USB before it makes a seed; that
   is a backstop, since today's version does not show the version that made an older
   seed.
2. **Holders first** [B6-I9]. Step 3 stays disabled until every holder-made seed's
   letter is entered (with its fingerprint, for a seed reused from another setup), or
   the holder is marked "will make a new seed after the creator". Such a holder's plan
   lists every taken letter and their own sitting runs the check. When two holders'
   existing seeds share a letter, the one whose seed serves no other setup makes a new
   seed (*default*), and the text says what that costs: a new plate and a new key
   record. When both serve other setups, cheaper choices come first: a different
   holder for this setup's seat, or a creator-made seed for it. Only if the user
   declines both does the seed with fewer funded setups make way (on a tie, the one
   with fewer seats), with a move plan whose cost (fees, sittings, plates) is shown
   before the user chooses [B7-M9, B8-M9].
   An existing holder seed always wins against a creator seed not yet engraved.
   **Engraving at the creator's sitting** is a third state of this gate [B10-M5]: the
   holder's seed is made and lettered in the creator's seed sitting, so its letter
   comes from there; the holder types their own words with the creator out of view
   (§4.6.2 "Where secrets are shown"), and is told first how the creator's Sitting
   stick was written (§4.6.2), since they rely on it too. Such a seed counts as
   creator-made for step 4 (its plate code and its export), and its closing run is in
   the creator's closing sitting with the holder present (*default*) [B11-M5].
3. **Seeds, not seats** (Brian, 2026-10-04 23:22). In step 2 each seat picks a seed,
   and one seed per (person, role); it fills every seat of that role (E-W2-2); path = seat, so each seat gets its own key, and
   the seat map lists the seed's letter at each. mr's same-seed guardrail applies with
   mr's text: within one threshold, multi or and unit it is refused, in Guided always,
   and in Advanced unless the user takes mr's override (`--same-seed`). A seed is made,
   lettered and engraved once, and exports one key per seat it fills. Counts, remakes
   and the letter check are per seed. Step 2 shows, per seed, "This seed signs for:
   <paths, with dates>; whoever holds plate <L> holds all of these", and Guided refuses
   one seed across two holders' roles (for example a quorum seat and an heir's seat)
   unless mr's own kit checks already refuse it [B7-M8].
4. **Per seed, in turn, the words phase** (§4.6.2 "Where secrets are shown"). The
   screen opens with "Close this computer's lid or cover its camera and turn it away
   now; open it again when the signer has left its words screen and the SeedHammer
   shows the letter" [B7-N3]. **The signer stays on its cable** [A7-I1, B7-I1]: a
   Coldcard Mk4 or Mk5 has no battery, so unplugging it ends a temporary seed, and the
   guide says "do not unplug a Coldcard Mk4 or Mk5 while a temporary seed is active".
   *Default*: the Coldcard's USB data is turned off during the words phase (Settings >
   Hardware On/Off > USB Port) and on again for the export; Coldcard's source applies
   it at once without a reboot, so RAM and the temporary seed stay, and the plan
   confirms it on hardware [A8-N1]. A Coldcard Q on
   its batteries, or a powered hub with a data switch, also works.
   - **Make it on the hardware wallet** (Brian, 2026-10-05 00:38: "Users should be
     encouraged to make seeds on hardware wallets"). Guided recommends the signer's
     own generate flow, with the user's own entropy where the firmware asks for it
     (item 1), and says why: the seed never touches a computer, and the device that
     keeps it made it. Dice entered on a Coldcard, which hashes the rolls into the whole
     seed, is the alternative [A6-M5]. A seed is never made on a computer. Word 1 is random:
     the letter is whatever word 1 gives, and the seat map places it. Cold seeds are
     **24 words** (Brian, 2026-10-04 23:46: "little point to working this hard to give
     up security for a little less work"). A 12-word seed is accepted only by an
     explicit override in Advanced, with mr's own text and `--accept-12-word <n>` for
     that seed (Brian,
     23:48); Guided never offers it [A5-I4].
     Non-English seeds are refused in v1 Create (*default*) [B4-I10].
   - **Type it into the SeedHammer** from the signer's screen, while the device shows
     it, never via paper [B5-I3,
     A5-M8]. The SeedHammer shows its letter.
   - **Check the letter** against the set so far and the letters already in use: every
     lettered bundle entry's, the hot child's and seed P's (for any seed but P itself)
     on any setup whose card will name the hot child (§4.6.1; on the first, the hot-seed field moves to the next
     index until the child's letter is free, §4.6.4), letters an heir holds across cards, and
     holders' letters [A5-M1, B5-I8, A6-N5]. A reused seed is not typed here; the plan
     lists its letter as in use [A6-M4]. On a clash, the newest seed is dropped from the
     SeedHammer and wiped from its device, and a new one is made [B5-M1]. Step 2 shows
     "letters free: N of 16" and the expected remakes (3 seeds: 18 % chance of a
     clash; 4: 33 %; 5: 50 %; 7: 78 %, about 8.8 seeds made on average) [A5-M1].
5. **Then the export phase.** Once the signer has left its words screen, the user
   turns its USB data back on (or plugs in a signer that has a battery), and the online
   computer exports the key at each seat's Refugium
   path the seed fills, and types the letter there. A passphrase, if any, is set on the
   signer first; the SeedHammer never needs it, since a letter does not depend on it
   [B5-I7]. The export also records the seed's device record for the closing runs.
6. **Device slots** [B5-I5, A5-I7, A6-I1, B6-I2, B6-M13]. The library's load schedule
   (an app crate, §4.1) says which device makes which seed:
   - A signing seed is made on the device that will keep it. Every master seed is made
     before any temporary seed: replacing a Coldcard master after a clash (Destroy
     Seed) also erases Seed Vault, which matters only when Advanced allows Seed Vault
     [A7-N2].
   - Any other seed (an heir's, or a plate-only signing seed) is made as a Coldcard
     **temporary seed**, or on a spare device. A Coldcard temporary seed lives in RAM
     and is gone at the next power-off, and only one is active at a time, so each is
     made, typed, letter-checked and exported in one go, then discarded before the
     next. **Seed Vault stays off** (*default*): it would keep heir seeds on the
     creator's signer, outside its secure element. Advanced may allow it, with
     Coldcard's own warning, and then step 7 requires a tick per seed ("seed <L>
     deleted from Seed Vault on <device>") before step 8 opens, and D-2 shows any left.
   - The guide never wipes a device's funded or engraved master seed.
7. **The set check, then engraving, as one last words phase** [B7-I2]. No export
   phase is interleaved: the online computer stays closed until the last ms1 plate is
   checked and the SeedHammer is powered off (§4.6.2). When the count matches the plan
   and every letter is distinct, the SeedHammer engraves each ms1 plate. The user then types the plate's
   string from the steel on the touchscreen, and the fork checks its checksum and
   letter and that it equals the seed it holds [A6-I5]. A spoiled plate is destroyed
   before a retry ("deform or grind it; it holds seed <L>"). Nothing is engraved before
   the whole set passes [Brian 22:52]. The SeedHammer holds the words in memory until
   every plate is checked, so an interruption before then loses only unengraved,
   unfunded seeds, which are made again. The user never leaves it while it holds a
   seed or cuts a plate, and powers it off at the end (§4.6.2) [B7-I3].
8. **Seeds that do not stay on a signer** (heirs', plate-only) were discarded from
   their device at export, so from engraving on they live only on their plate. The
   closing sitting reads them from their plates, and a mint or closing failure that
   needs one reloads it from its plate (§4.6.6) [A6-I1, A6-M10].
9. **Result, typed into the online app:** the session's image-check code and the
   revision id the check showed, with its check characters, and beside it the
   `KEY_INVALID` value and dump hash the check showed or took (§4.4, row C3)
   (UI brainstorm ruling 2026-10-05 06:30Z) [owner I1, R37-M4, R38-N2], and, for a
   session opened at provisioning's closing check, its closing code with the closing
   values (§4.4 step 6) [R40-N2], and, per seed, the plate's result code
   (§4.6.2), accepted after the "SeedHammer powered off" tick. Mint waits for all of
   them.

**Resume.** A sitting that stopped asks per seed: "Is seed <L> already engraved?" (read
it from the plate, §4.6.6, and keep the plate) and "Is it on a signer?" (Coldcard's View
Secret, opened before any passphrase is applied, since with one active it shows an
xprv). A seed that is on neither, such as a temporary seed lost at power-off, is made
again, losing nothing because nothing is funded. **The online app voids a remade seed's
exported keys and letter** ("seed <old
L> was made again: export the new seed's keys") [B6-I3]. A plate cut off mid-engrave
is destroyed first ("it holds part of seed <L>") [B4-I7, A4-M7].

**Never "Import Codex32"** [A4-I3, A9-M3]. Any codex32 import reads an `ms1` string as
a raw BIP-32 master secret, while a Refugium ms1 plate holds BIP-39 entropy behind a
0x00 byte. Coldcard 5.6.3 and 1.5.3Q refuse such a plate today ("Failed to import", by menu or by
the Q's QR scan); a firmware that accepted it would make a different wallet. Every guide and the Recovery manual say:
load a seed by typing its words (§4.6.6). So an heir decades later can read a plate
without these tools, the kit notes carry one line beside each ms1 plate: "This plate is
BIP-93 codex32 whose payload is one byte 00 followed by the BIP-39 entropy (33 bytes
for a 24-word seed, 17 for 12; a holder's own seed of another length differs): any
codex32 decoder gives the payload; drop the leading 00 byte and BIP-39 gives the words;
never import it as a codex32 master secret. Its QR is a Standard SeedQR of the same
words, with no passphrase: four digits per word (96 digits for 24 words), each the
word's position, 0 to 2047, in the English BIP-39 list; a signer's camera or any
offline QR decoder reads it, never a phone". The mr1 spec thread owns that wording
(§14 item 13) [B6-M15, A7-I4, A8-N5, A9-N4, B9-M8, A10-N1, B10-M10].

#### 4.6.4 The hot seed

- **Parent.** Step 2 picks the parent among the creator's own seeds, under mr's rules
  and texts: refused if an heir lists it or no role lists it; warned if it alone
  satisfies a cold single-key path or a co-signer lists it. The guide asks whether the
  parent's BIP-85 menu was used before; a BIP-85 wallet the user already keeps at index
  0 to 15 is backed up by its own letter or swept, since mr reserves those indexes
  [A5-M5].
- **Making it.** On the parent's signer, by its own BIP-85 menu (Coldcard Mk:
  Advanced/Tools > Derive Seed B85; Coldcard Q: Advanced/Tools > Derive Seeds (BIP-85))
  [R23-N5], with the parent's passphrase active, 24 words (*default*, to match the cold
  seeds; 12 in Advanced, which mr allows for a derived child; Coldcard's 18-word option
  is outside mr's convention) [A5-N2]. The words are shown on the
  parent's signer, so §4.6.2's "where secrets are shown" rule applies, and the child
  is typed into the hot-seed field once the camera is uncovered.
- **The hot-seed field** [A5-I6, A6-I4] refuses paste and is typed word by word, with
  the length the user chose. It names the index to use, as mr's search would take it:
  "use index <i>", the first index in 0 to 15 above mr's **floor**, which the app
  computes from every card in the bundle (confirmed or not) and every child the kit
  notes list as retired (`--retire-child`). For a first child, the setup is minted
  with mr's `--first-hot-child` attestation and its prints. When the typed child's
  letter is not free, the field says so and names the next index; it refuses any other
  index, and every index from 16 on, with mr's text. **Tried children** (mr1 §5c,
  §9 Q43): a signer's BIP-85 menu takes any typed index and the words do not carry
  it, so the app keeps the public record of every child typed into the field and not
  used, never its words, and gives each to `create` as a tried `--hot-record` value;
  mr checks them and writes them onto the hot device's kit line, so a lost device
  retires them too. The field also asks whether the parent had a passphrase when the
  child was made (mr's `--hot-parent-passphrase`, for the kit notes' texts). An
  answer that contradicts the export `--hot-parent-fp` comes from (§4.6.1) is
  refused: "seed <P> was exported <with|without> a passphrase: make the child from
  seed <P> as it was exported, or export seed <P> again with the passphrase the child
  was made with".
- **A cold seed typed as the child** (words typed into the hot-seed field only: the
  first setup with the spending wallet, or a new child after a device loss, §7). When
  the words are typed, before the letter test and before anything is stored:
  - **A known fingerprint first.** `hot_public_record`'s fingerprint is compared with
    the master fingerprints the app holds: the seats' exports, holder records and the
    bundle cards' Fingerprints TLVs. A match at a hot seat of a card whose child entry
    is not this record's parent letter, length and index is an earlier child's words,
    shown with mr's check (g) text ("these are that child's words, not child
    <len>/<i>"), or its compromised text for a compromised card. Since the app builds
    the record from the typed words, a match on any cold seat means those words are
    that seat's seed K: the exposure text, then the field names index i + 1 with mr's
    guardrail note, "if seat @<j>'s seed was made from seed <P>'s BIP-85 menu, the hot
    child cannot be that seed: use index <i+1>" (at i = 15, mr's "give another cold
    seed as parent"). A holder record's match is the
    holder's seed: it goes into the exposure ledger like any K, with the holder's
    text, "These words are <holder>'s seed's: tell them it was typed into this online
    computer and is exposed; their seat needs a new seed, and a setup holding coins
    on it a move (Recovery manual). Then make the hot child on seed <P>'s signer and
    type its words."
  - **P's own letter, only where the fingerprint cannot decide** (seed P with a
    passphrase, since `hot_public_record` takes none, or a P that fills no seat whose
    fingerprint the app holds). mr refuses a child whose letter is its parent's (its
    check (h)), so such words are either a child the letter test will pass over (about
    1 time in 16) or seed P's own. The field asks "Are these the words your signer's
    BIP-85 menu showed for child <len>/<i>, or seed <P>'s own words?": "the child's"
    takes mr's letter refusal and the next index (the record kept as a tried child);
    "seed <P>'s own" takes the exposure text with K = P; "not sure" keeps the first
    words' public record in memory (never the words) and says "Open seed <P>'s own words on its signer and
    compare its words 1 to 3 with the first three words you typed, without typing
    them again: if they match, the words typed were seed <P>'s own." (§4.6.2's rule on
    where secrets are shown applies to that screen.) It then asks again with three
    answers, "the child's", "seed <P>'s own" and "cannot tell", the last taken as
    "seed <P>'s own"; if the field is left, seed P goes into the exposure ledger as exposed,
    as for K = P.
  - **The exposure text**: the field clears the words, nothing is stored, seed K
    goes into the exposure ledger (A9's remake-if-unfunded, move-if-funded rule), and
    the app says "These words are seed <K>'s, not a hot child: they were typed into
    this online computer, so treat seed <K> as exposed: before any deposit, make a
    new seed for each of its seats; if a setup holds coins on it, plan a move
    (Recovery manual)." It then says, for K other than P, "Then make the hot child on
    seed <P>'s signer and type its words.", and, when K is seed P, step 2 picks
    another parent, one not in the exposure ledger: a child of an exposed seed is
    exposed too.
  - **Again at that setup's mint** (step 4), and only for the setup whose hot-seed
    field took the words at its step 3, the fingerprint compare reruns against
    exports that arrived since (the P-letter question is not asked again); a cold-seat
    match wipes the profile's hot seed and says "These words are seed <K>'s, not a hot
    child: they were typed into and stored on this online computer, so treat seed <K>
    as exposed: …", then the next index and the guardrail note as at entry.
  - **On a later setup**, which reuses the profile's hot seed, the hot seed is never
    wiped by a fingerprint match. A new cold seat whose export matches it is the
    shared child loaded on a signer and used as a cold seed: mr's check (f) refuses
    it, its guardrail text is shown without its remedy ("make a new child above the
    floor"), and the app says instead "that seat needs a new seed: the spending
    wallet keeps its child", since every card names that child. A match at an earlier
    card's hot seat naming the same child is the required `--hot-on` case (§4.6.1),
    not a refusal.
  - **At the sitting**, mr's "the record's keys are seed <L>'s own" print cannot be
    reached through the app (its check (h) refuses that record first) and is kept as
    a backstop with the same text, its result code telling the online app to wipe the
    profile's hot seed. mr's "load the child on the signer before exporting its keys"
    is never shown, since the app exports no record from a signer.
- **Parentage is checked before the setup goes live** [B6-I4]. The online app mints
  from the child's public record (mr1 §5c *Minting from the hot child's public
  record*: parent letter, length and index, the child's word 1, its key records at
  the BIP 86, 84, 49 and 44 accounts and at the hot seat paths mr requires, and the
  passphrase answer), made by the library's `hot_public_record` from the typed words,
  and mr prints that the child is "not checked against seed <P>". Every setup whose
  card names the hot child, the sharing form's included, therefore has mr's
  parentage check in its closing checklist. The closing sitting runs **mr's whole
  `verify` parentage form** through `hot_child`, with seed P and its passphrase,
  never the child's own words, which mr refuses there since they prove no parentage:
  the record against the card's child entry; the derived child's letter, master
  fingerprint, key at the hot seat's path (and the hot seat's Pubkeys TLV key or mk1
  plate, where either exists) and four accounts against the card and the record; the
  rerun of the floor and history plan with seed P (own-card questions, the `--hot-on`
  checks, a sharing-form named card checked by the derived child's letter against its
  entry), the setup's `--sibling`, `--bundle-card`, `--retire-child`,
  `--compromised`, `--first-hot-child` and `--hot-on` values given as at the mint; and
  the checks only seed P allows [B7-M1]. A refusal fails a run, so step 8 stays
  closed, and mr's text and remedy are shown verbatim: a missing seed P or a
  contradicted passphrase answer, a history-rerun refusal ("mint again … with the
  inputs it names") and an index at or below the floor ("mint again with a child above
  index <f>") each take mr's own remedy. Step (1)'s seed-P checks (mr1 PR 47) come
  first on any card with a non-hot seat of P's letter, every first setup included.
  They have their own outcomes, never step (2)'s branches below, since the child is
  not derived until step (2):
  - **A fingerprint refusal**, "seed <L> as given here has master fingerprint <fp′>,
    not <fp>, which seat @<j> carries" or, with no seat carrying it, "… not
    `--hot-parent-fp <fp>`: first check seed <L> and its passphrase …". The field and
    every known seat of P's letter were matched online to the export made on seed P's
    own signer, so seed P or its passphrase was mistyped here. The app says "Seed
    <P>'s signer showed master fingerprint <fp> when it was exported for the spending
    wallet: type seed <P> and its passphrase again until the sitting shows <fp>", and
    offers neither a rerun without the field nor mr's "choose a parent". (The
    hot-seed field checks only whether the child was made with a passphrase, so a
    child made with another passphrase than that export's surfaces here.) After two
    retypes that still fail and the user's confirmation that seed P and its
    passphrase are typed as made, the outcome is keyed on passes, as step (2)'s texts
    below are, counting here only a pass whose run was given `--hot-parent-fp` (the
    plan stick and the sitting drive record whether it was; a run without the field
    does not prove <fp>):
    - **A pass exists** for this record: setup <n>'s check proved that seed P with
      its passphrase shows <fp>, so only the typing here differs: "Setup <n>'s check
      proved seed <P> shows <fp>: read seed <P> from its plate, type its passphrase as
      you enter it on its signer, and type them again. If the passphrase is lost,
      seed <P>'s own seats need it too: plan a move (Recovery manual)." Nothing is
      remade.
    - **No pass yet, on the setup that minted the child**: the export itself is in
      doubt (a passphrase mistyped on the signer at export). The app says "Export seed
      <P> again on its signer with the passphrase the spending wallet was made with".
      If that export shows <fp>, the export was right and only the typing here differs:
      "Seed <P>'s signer shows <fp> again: read seed <P> from its plate, type its
      passphrase as you enter it on its signer, and type them again"; nothing is
      remade, and the run stays failed (step 8 closed) until it passes. If it shows
      another fingerprint, the new export replaces P's seat export and the child's
      parent export, and the app says "mint again with seed <P>'s new export and
      engrave again the plates Refugium lists" (`plates_to_destroy` names them); the
      child is kept, and only if the next sitting's step (2) then refuses it does
      step (2)'s step-3 remake follow, never §7's device-loss path.
    - **No pass yet, on a later setup**: "Run the parentage check of set <id>, the
      setup that minted the child", as step (2)'s branch of that name does.
  - **"`--hot-parent-fp <fp>` was mistyped here"** (a seat carries the typed seed's
    fingerprint): the plan stick's field is not the one the mint used, the app's own
    fault. It writes the plan stick again with P's fingerprint from the child's parent
    export.
  - **A key refusal at a seat of unknown fingerprint**, "seat @<j> has letter <L>,
    but seed <L>'s key … is not its key": seed P has passed the fingerprint checks
    before it, so this is a real clash and no retype is offered. On a later setup the
    setup is minted again without the sharing form ("Mint without", §4.6.1) and
    engraved again before any deposit; on the first setup, step 2 picks another
    parent, the child is made again, and the setup is minted and engraved again.
    `plates_to_destroy` names the plates in both cases.
  - **"seat @<j> has letter <L> and no fingerprint: give its plate or record in
    `--keys`"**: the plan stick carries the key record of every seat of P's letter
    whose fingerprint is unknown (A10), so this means a plan stick without it, the
    app's own fault. It writes the plan stick again with the record.

  A mismatch of the
  derived child (mr's "its <part> differs") depends first on the part. When it is the "key at the hot seat's
  path" or a "BIP <p> account" while the letter and master fingerprint matched, seed P
  and its passphrase are confirmed by the child's fingerprint, so the app says "Seed
  <P> is confirmed by the child's fingerprint: the hot seat's mk1 plate or the card
  differs from it" and sends the user to re-check that plate (§4.6.6), or, where the
  record itself differs, to the app-fault branch below. When the part is the letter
  or the master fingerprint, the text is keyed on whether **any setup naming this
  record** (the same parent letter, length, index and child fingerprint) has passed
  this check, counting passes on the plan stick and every pass recorded on the
  sitting drive for this record, in any session ("setup <n>" below is such a
  setup), whichever setup is checked now:
  - **A pass exists**: these words are proved to be child <len>/<i> of seed P, so the
    app says "Setup <n>'s check proved the spending wallet's words are child
    <len>/<i> of seed <P>: seed <P> or its passphrase as typed now differs from then.
    Type them again.", naming the part.
  - **No pass yet, on the setup that minted the child**: once the user confirms that
    seed P and its passphrase were typed as made, "The words in Refugium are not child
    <len>/<i> of seed <P>: type the child again (step 3), mint again, and engrave
    again the plates Refugium lists." (`plates_to_destroy` names them), and every
    later setup naming the record is listed as needing the same.
  - **No pass yet, on a later setup**: "Run the parentage check of set <id>, the setup
    that minted the child, or type seed <P> and its passphrase again: only if that
    fails too are the spending wallet's words wrong", and only then the minting
    setup's line above, covering every setup that names the spending wallet.
  A record that is not this card's child entry (mr's "the record names child …") is
  the app's own fault: the app says so, rebuilds the record from the profile's hot
  seed with `hot_public_record`, and writes the plan stick again, rather than showing
  mr's remedy.
  The match also gives the check sheet its spending line (mr's "hot device check"),
  and the spending wallet's Receive waits for step 9's spending tick [A5-M6].
- On the fallback, the offline computer can derive the child instead (`hot_child`);
  the words then cross by typing from a second computer, or by paper destroyed after
  use [B3-I9].

#### 4.6.5 Closing sitting (wizard step 7) [B3-C1, A3-I1, B4-C1, B5-C1]

The only check of the minted card against the seeds off the online computer, and mr's
closing checklist requires it. It runs on the offline computer (§4.6, "Who does what").

- **Input:** each kit's own copy of the `mr1` card, typed from the steel and checked
  with mr's `--digest` (the card digest is printed on each kit sheet); the mk1 plates
  the runs need, typed from the steel once here (the only full typed read-back of a
  public plate; step 7's spot-check reads a few characters again, outside the image)
  [B13-N1]; the seats' device records, from the plan stick [A6-M16]; each seed read from
  its plate (§4.6.6) or typed from its signer, with its passphrase, which also
  rehearses recovery. Typed public strings are saved to the sitting drive as they are
  entered [B4-I4, B8-C1].
- **Resumable, in sessions** [B6-I7]. The sitting can stop after any run. Saved public
  strings (keyed by plan id and card digest) carry over; seeds are typed again only for
  the runs still open, and runs are grouped so each seed is typed once per session.
  Each kit's run can be its own session, since it needs only that kit's seeds. Step 7
  shows what is left and about how much typing.
- **Policy:** shown in the library's step 1 words for the user to confirm, and its
  policy check recomputed from the steel card must match the check sheet's [B4-I3].
- **Runs**, exactly as mr's closing checklist prints them, through `verify_set` with
  seeds: the set-level run; each co-signer's and each open heir's kit run, with its
  device record; for each sealed or executor-mode heir, `--seat-lines` with their own
  seed against their kit's "seat key:" lines, without opening the bag [A5-I3, B5-I1];
  each per-seed extra-plate rehearsal; the re-checks of child detection and of the hot
  seat; and the hot child's parentage (§4.6.4) [B6-I4]. Until the library's verify
  takes a passphrase (§14 item 11), a passphrase seed uses mr's fallback: left out of
  `--seeds` and its seats confirmed by device record [A6-M16]. The hot child's
  parentage is never checked from the child's own words: it needs seed P with its
  passphrase (mr1 §5c, §9 Q43); until the library's verify takes passphrases (§14
  item 11), mr refuses to mint a passphrased parent's child from its record at all
  (step 4), so step 2 warns when such a parent is picked. In a
  `--seat-lines` run, a passphrase seed is left out and its holder compares the xpub
  their signer shows at the line's origin path with the line, as mr says [A6-M3].
- **Seat-key lines bound by machine** [B6-I8]. For every sealed or executor-mode heir
  whose seed the holder made, the user types that seat's "seat key:" xpub from the
  printed kit sheet, and the sitting compares it with that seat's key as the set-level
  run seats it: its mk1 plate, typed from the steel and verified against the card,
  and the card's fingerprint for the seat [A7-M7]. It is a run with a result code, not
  a visual check, since no other run ties that seat to the sheet. For heir seeds the
  creator made, the `--seat-lines` run above does it, and **every `--seat-lines` run
  in the closing sitting takes its lines typed from that kit's printed sheet**, never
  from the plan stick [B7-M7].
- **Check sheet** (§4.6.2): the policy check, the step-9 address, the spending line
  on each setup whose card names the hot child, as mr's checklist prints it, and each
  open holder's seat check. The
  step-9 member and index are fixed in the plan at step 4 [B5-M5]; step 9 re-checks
  them (§8). A member registered later gets its line from a short **address-check
  sitting**.
- **Kit sheets:** the sitting shows each kit's "seat key:" lines, which the user
  compares with the printed kit sheets before sealing any bag.
- **Output:** pass, or the failing seats and plates mapped to an action, typed back as
  each run's result code (§4.6.2). Each closing-checklist item that needs seeds is
  ticked only by this; the online app offers no manual tick.

**Holders** [A6-I3, B6-M1, B6-M11]. A holder who made their own seed runs their own
sitting, with the seed read from its plate (§4.6.6), so their plate is checked too:
- A **sealed or executor-mode heir** runs `--seat-lines` with their kit sheet, never
  opening the bag, and reports the run's pass line and seat number; the creator types
  its result code. There is nothing to read back.
- An **open heir or co-signer** runs mr's kit command with their kit's card copy, mk1
  plates and device record, then their own seat's seat check (`sc:`, from mr's
  `member --as policy`). They read the `sc:` to the creator, who compares it with the
  `sc:` the closing sitting printed for that seat's mk1 plate, which is on the check
  sheet.
These gate step 9.

#### 4.6.6 Other sittings

- **Load a seed from its plate** [B5-I6, A5-I7]: the offline computer (or the
  SeedHammer fork, once it has the feature) reads an ms1 plate and shows its BIP-39
  words for typing into a signer. This is the route for plate-only signing seeds, a
  later setup that reuses an heir's seed, a replacement signer, and the heir's
  recovery. The kit notes name it, and `ms-cli` as the command-line route.
- **Plate-only signing seeds** [B6-M2]: loaded as a Coldcard temporary seed for one
  signing session, then gone at power-off; the guide and kit notes say "power the
  signer off after signing". A temporary seed keeps no registration, so each signing
  registers the member again and ticks its address against a check-sheet line; a
  member with no line yet gets one from an address-check sitting first, and the move
  and spend guides plan both [B7-M10].
- **Plate re-check** (D-4): an ms1 plate is re-checked only in a sitting, whose result
  code returns "verified <date>". Before mint, the same sitting recomputes a lost plate
  result code from the plan id and the plate (§4.6.2) [B8-I1].
- **Policy sitting** and **spending-line sitting** (§4.6.2): replace a lost or stale
  check sheet.
- **Address-check sitting**: the check-sheet line for a member registered after
  Create; seed-free, from the card and mk1 strings.
- **Restore the spending wallet** after "Open a setup from its plates" (§12), only when
  the user says the old computer was not lost or compromised: the parent's signer
  derives the child again, and the field checks the card's child entry (parent letter,
  length, index and child letter), then the first BIP 86 address against the check
  sheet's spending line [B5-I10, B5-M7, A6-M8]. The parent's signer also exports
  seed P's public record there, with the passphrase that derives the child, straight
  to the online app as a step-3 export does (§4.6.3; public, never through the
  sitting's result channel); the restored profile keeps it as the child's parent
  export, the source of later setups' `--hot-parent-fp` (§4.6.1).

## 5. Visual language

Approved by Brian on the first mockup ("perfect", 2026-10-04). Measured to WCAG 2.2 AA.

### 5.1 Colour (dark theme)

| Token | Value | Use |
|---|---|---|
| `ground` | `#050B17` | Window background, soft radial glow `#0F2A4D` at the top |
| `panel` | `#0B1628` | Cards and sections |
| `panel-raised` | `#12284A` | Selected card, current step |
| `line` | `#16294A` / `#1C3354` | Decorative dividers only |
| `control-edge` | `#5F80AE` | Borders of inputs, toggles and empty cells: 4.47:1 on `panel`, 3.6:1 on `panel-raised` (controls need 3:1) and the glow [B2-M1] |
| `text` | `#E8F3FF` | Body text (17.5:1 on `ground`) |
| `text-muted` | `#B7CBE4` | Secondary text (10.9:1 on `panel`); `#8FA8C8` only for captions of 12 px or more on `panel` (7.4:1), and for the step kicker on the page's ground (8.1:1 on `ground`, 5.9:1 on the glow's `#0F2A4D`) [D24-E19] |
| `frost` | `#CFE9FF` | Primary buttons, dark text `#05213F` |
| `ice` | `#7CC4FF` / `#9DD3FF` | Accents, links, focus ring on dark grounds, "funded" |
| `amber` | `#F2B35B` | **Only** for things that need the user to act |
| `heir` | *default* `#C9B6F2` | Heir role tiles and the sealed-card outline (not an action) |
| `network` | *default* text `#9FF0CF` on `#0E3A31` | The non-mainnet band (9.5:1) |

Several of these colours share a luminance (amber, ice and heir are within 1.02:1), so
colour never carries meaning alone [A-M7, B-I13, B2-M2]: every amber state also has an
icon and, on bars, a hatched fill; every role tile carries a text tag ("Heir",
"Co-signer", "You", "Executor"). The focus ring on a `frost` button is a 2 px `ground`
ring inside a 2 px `ice` ring.

### 5.2 Type

Cinzel (display headings and every epoch numeral), IBM Plex Sans (body), IBM Plex Mono
(amounts, heights, addresses, plate strings). All three are OFL fonts, bundled in the
binary so builds stay reproducible and offline. Cinzel has no lowercase: headings render
as small caps by design. Minimum sizes: 14 px body, 12 px tags.

**Type roles** [D24-E19] (signet walk 2, W-36), from the approved concept (Brian
2026-10-04: canvas `project/Create.dc.html` and `People.dc.html`), binding on every round
screen (§4.2.1, §8.3, §12) and the status bar. Where the concept is below §5.2's minimum
sizes (13 px labels and path lines, an 11 px chip) the minimum is used.

| Role | Face | Size | Weight | Letter spacing | Colour |
|---|---|---|---|---|---|
| Step kicker (§8.3, §12.1 [D24-E18]) | IBM Plex Sans | 12 px | 400 | 2.16 px (0.18 em) | `#8FA8C8` |
| Page title | Cinzel | 34 px | 600 | 1.36 px (0.04 em) | `text` |
| Page intro | IBM Plex Sans | 15 px, line height ×1.55, at most 680 px wide | 400 | 0 | `text-muted` |
| Section and card title (a heading inside a page: a preset card, "Your Refugium at a glance", "Other Refugium cards", "What mr printed", "What Mint makes", "Card minted", "Keep a copy", a kit card's title [D24-E25, D24-E27, D24-E28]) | Cinzel | 19 px | 600 | 0.57 px (0.03 em) | `text` |
| Body, notices, row titles | IBM Plex Sans | 15 px | 400 (row titles 600) | 0 | `text` |
| Field label, hint, note | IBM Plex Sans | 14 px | 400 | 0 | `text-muted` |
| Button, choice pill | IBM Plex Sans | 15 px (pill 14 px) | 600 primary, 500 other | 0 | per button |
| Value (a set id, digest, card string, key record, path, height, amount, address, the signet challenge, the text of a field that takes a value), and mr's text shown verbatim (the panel "What mr printed", the letter table, step 3's path line, step 5's kit and checklist lines) | IBM Plex Mono | 14 px (card strings 15 px) | 400 | 0 | `text` |
| Status bar state name | IBM Plex Sans | 14 px | 500 | 0 | `text` |

The kicker, the page title and the intro stand in that order at the top of a step page,
8 px apart, with 26 px under the intro. Plex Mono is used for values and mr's verbatim
text only: never for a label, a name, a role, a choice, a state or prose. So Create step
2's Name field (§8.3) is Plex Sans, the Node form's Sign in with value ("Cookie file", the
name of a choice, §4.2.1) is Plex Sans, and the status bar's state name ("Synced", "Node
not reachable") is Plex Sans. Balance, Receive, Send and the Node screen take the page
title role for their titles and have no kicker; their texts are otherwise unchanged.
The status bar's state name is Plex Sans 14 px, weight 500, on this round's screens; the
stand-in shell's status bar (the dashboard, the stand-in wizard) keeps its look
[D24-E33 (1)]. "Notices" in the body row are notices that are not amber; an amber notice
keeps the size it has: a state's or a result's text at `body-size` (15 px), every other
amber notice at `body-min` (14 px), step 2's gate notices and the cleared-keys notice
(§8.3) included [D24-E33 (2)]. Restore step 2's "Card strings" field is a field that
takes a value, 14 px; "card strings 15 px" is card strings shown as a value [D24-E33 (3)].
The rail's step titles and disc numerals keep their look (Plex Sans 14 px; Cinzel 700,
12 px) [D24-E33 (4)]. "Line height ×1.55" (and a card blurb's ×1.5, §8.3) is CSS's,
relative to the font size: Slint's `line-height-factor` 1.55 / 1.3 (1.5 / 1.3), since
Plex Sans's natural line height is 1.3 em [D24-E33 (5)]. On a step page with no intro
(Restore, §12.1), 26 px stand under the page title [D24-E33 (6)]. "What mr printed" is a
section title on every screen that shows the panel, Balance, Receive and Send included
[D24-E33 (15)]. Create step 5's "<token>: <name>" lines are gone; each kit card names its
token (§8.3 "What step 5 shows") [D24-E28]. A tick's check mark keeps its look (Plex Sans
14 px, 400, `on-frost`) [D24-E33 (18)]. In mr's text shown in Plex Mono, "Δ" (U+0394),
which Plex Mono does not map, is shown and copied as "∆" (U+2206), Plex Mono's same
glyph [D24-E33 (19)]. No
text of this table is a selectable block by its role (§5.5's rule decides that by what a
text holds).

### 5.3 Motifs

- **Grid cells:** a numeral on a calendar page (date wallets) or in a stopwatch whose ring
  drains with the time left on the first coins (wait wallets), a reading line, a bar for funds
  held, the amount and a status tag (§7; design/SPEC_grid.md).
- **Seed letters:** a square tile with the letter in Cinzel, its role tag, and the
  first and last words of its BIP-39 block; the letter is never derived from word 1's
  initial [A-M1].
- **Plates:** steel tiles in three tints: `mr1` silver, `ms1` warm brass (a secret),
  `mk1` cool blue (public). A sealed bag gets a dashed `heir` outline and a SEALED tag.

### 5.4 Numbers, dates and epochs [A-I9, A-M4, B-I14, B2-M12]

- Every date, duration and block-to-time figure the holder reads comes from the library, verbatim,
  with mr's rules (durations rounded down in the "after N days" family). A wait of N blocks always
  shows the block count and a range at 9 and 11 minutes a block, mr's `hot::blocks_wait_text`
  verbatim: "52,560 blocks (328 to 402 days)" (low end rounded down, high end rounded up; hours,
  then minutes, when the low end is under a day, then under an hour). The height is shown beside
  every date, except a calendar lock's date, which has no height. The UI may convert between dates
  and heights only to place something on an axis (a position, never printed text), using mr's own
  block-rate constants. The grid's time line places cells by block height at one scale per Refugium
  (131 px per epoch of its shortest delta), marks a tick every 52,560 blocks (mr's 10-minute
  anchor), labels the ticks "+1 yr", "+2 yr", and from fewer than 68 px apart only every k-th
  ("+5 yr", "+10 yr"), and says so in a key line. This rule governs text estimates, not graphic
  labels (design/SPEC_grid.md GR-3).
- A block height's date is mr's, verbatim (`mr_codec::tip::height_when`): 'estimated
  between YYYY-MM-DD and YYYY-MM-DD' (UTC), 'estimated after the year 9999', 'reached',
  or 'any time, an open row'. A record's date stays 'D Mon YYYY' (`record_date`).
- Amounts always show 8 decimals with "." as separator, whatever the locale.
- **Epochs:** epoch 0 is **Origin**, drawn with the shield glyph; numeral n is mr
  epoch n, so the app always agrees with plates, kit notes and heir commands. On-screen
  text writes "Epoch III"; wherever a command or kit note is shown it adds "(mr epoch
  3)". Numerals above XXXIX switch to Arabic numbers.
- Every numeral has an accessible name ("Epoch 3", "Origin epoch").

### 5.5 Accessibility

Text at 4.5:1 or better and controls at 3:1; targets of at least 44 px; full keyboard
operation with a visible focus ring; real buttons, inputs and labels; screen-reader
names for every icon-only control. The values of secret fields and secret displays are
the one exception (§10.1) [R41-M1].

**Selectable text** [D24-E30] (Brian 2026-10-21: "text on screen must be selectable for
copy and paste"; signet walk 2, W-42). On this round's screens (§4.2.1, §8.3, §12), every
value (a set id, a card digest, card strings, key records, paths, heights, amounts,
addresses, the signet challenge, the Node screen's Address), every state text and notice,
amber or done (a node state's text, a step's state, the Connected line of §4.2.1, a job's
text in place of its result), every refusal, and mr's panel text ("What mr printed",
§4.1.1) can be selected and copied, with the mouse (see "Mouse selection on a page that
scrolls", below) and with the keyboard
(Tab to the block, then the system's select-all and copy keys: Ctrl+A and Ctrl+C on Linux
and Windows, Cmd+A and Cmd+C on macOS). Titles, intros, field labels, hints and button
texts are not selectable. On the Node form (§4.2.1) the selectable blocks are exactly:
Address's value, Sign in with's value, the line "Network: signet", the first-run line,
Port's refusal, each remembered cookie-file path, the state's text, the Connected line and
the signet challenge line; the field notes "Not used until you press Connect." and the
running job's line are hints, not selectable. The status bar's state text is one
selectable block; its state name is not. The status bar's block is outside the page:
focusing it does not scroll the page [D24-E32 (5)]. On every other round screen, a text that is not
plainly one of the kinds above is a stop to Brian, not the implementer's choice [walk2 r1 I-3].
The texts that stop named are decided by one rule [D24-E32 (7) to (18)]: a text is a block
when it holds this setup's, this node's or this session's own value or result (a value, a
state text, a notice, a refusal, a result line holding a value, a kit or checklist line mr
printed). It is not a block when it is a title, an intro, a description, a legend, a note, a
hint, a reason under a disabled control (the control speaks it as its description), the
running job's or an mr call's line, a waiting text, a dialog's question, a state's name, the
network band, the tagline, a control's label, a row's label beside its controls or a table
that is the same for every setup, or a line redrawn from the clock (an elapsed-time
display). Consecutive lines of one list that share one look are one block; each amber
notice is its own block, with its icon. D24-E32 lists each text's answer.
A block keeps the font, size, colour and icon the text has today (an amber notice stays
amber, with its icon; a body-font text stays body font); only the element under it
changes [walk2 r1 I-3]. A field the holder types in is selectable already and stays as
it is. Secret fields and secret displays (§10.1) are never selectable. A selectable block
is one read-only text input holding all its lines: one Tab stop per block, never one per
line (walk 1 I-1), with the focus ring while it is focused. A focused block also shows the
text cursor, where Shift and the arrow keys start a selection; nothing hides it
[D24-E32 (6)]. A block always shows its
value: nothing the holder does changes its text [walk2 r1 C-1]. Slint 1.18.1's read-only
`TextInput` still pastes on a middle-button click (Linux's primary selection:
`i-slint-core` `items/text.rs` L954-968, `paste_clipboard` then `insert`, L1943-1987, with
no read-only check), and that paste also cuts the text's binding, so a later value would
never show. So every selectable block, the panel's text included, sets its text back to
its value in its `edited` callback, and sets it again in a `changed` callback on its
value; a plain `text:` binding alone is not enough. The page scrolls to keep a
focused block in view, as the panel does; Tab and Shift+Tab leave a focused block like any
control; the mouse wheel over a block scrolls the page as it does anywhere else.
**Mouse selection on a page that scrolls** [walk2 r1 I-1]. Pages keep panning on a mouse drag
(they have no scroll bars, and the holder scrolls by dragging: walk 2 W-12, W-32): on a
page that can scroll, a press on a block that moves more than 8 px, in a direction the
page scrolls, within half a second of the press pans the page and selects nothing, as on
any other part of the page (Slint 1.18.1 `Flickable`, `i-slint-core` `items/flickable.rs`
L382-386, L739-750, L797-816). A press held still for half a second and then dragged
selects; a double-click selects a word and a triple-click a paragraph (`items/text.rs`
L928-938); Tab to the block and the select-all key select all of it. On a page that cannot
scroll, press and drag selects at once (`items/flickable.rs` L710-714). No page sets
`mouse-drag-pan-enabled`. (PROVISIONAL owed-to-brian, P-18b: the alternative is that every
round page sets `mouse-drag-pan-enabled: false`, so a drag always selects at once and the
page scrolls only with the wheel and by Tab keeping a focused block in view.) A summary
that a later erratum lays out in rows says itself how it is copied. (The scope, which
texts are selectable, is PROVISIONAL owed-to-brian, P-18.)

**Paging keys** [W3a-E1] (Brian 2026-11-17, walk W3: "We need page up/down, home/end to
work."). On every screen whose page scrolls (start, Node, Create, Restore, Balance, Receive,
Send, the dashboard and the stand-in wizard), while the keyboard focus is on that screen (on
the round's screens its header and status bar included; never in a dialog over it, SL-E36):
Page Down scrolls the page down by its visible height less 40 px (at least half of it), Page
Up up by as much, Home to its top and End to its end, never past either end; with Ctrl, Alt
or Super, Page Up and Page Down do nothing. Page Up and Page Down page whatever has the
focus, a text field or a selectable block included. Home and End (and Ctrl+Home, Ctrl+End)
page only when the focus is not in a text field or a selectable block; there they move the
text cursor as before (line start or end; with Ctrl, the text's; with Shift, extending the
selection). On macOS, where Home and End move no text cursor, they page. A key that pages
gives the keyboard focus to the page itself: no control shows the focus ring and the next
Tab starts again from the screen's first control. After a step change on Restore (not step
1) and on Create, the keyboard focus is on the page itself, with no ring, so the paging keys
work at once [W3a Q3]. A step rail beside the page and the narrow window's stacked sidebar
page the step page or nothing; they do not scroll on their own. The W2 sitting screens that
replace `ui/sitting.slint` sit in one `PageKeys` each (FOLLOWUPS
`mrgui-w2-screens-page-keys`).

**Modifier keys** [D24-E31] (signet walk 2, W-38). Shift, Ctrl, Alt and Super count as held
exactly while the platform says they are held. Each time the platform reports which of them
are held (winit's `ModifiersChanged`: on Wayland it comes right after each key event that
changes them, a dropped release included), Refugium counts every one the report gives as up
as released, whether or not that key's own release reached it:
- Shift: both Shift keys;
- Ctrl: both Ctrl keys;
- Alt: both Alt keys (one key to Slint); AltGr is not Alt and is left as it is;
- Super (the Windows key; Cmd on macOS): both Super keys.
What must not happen:
- no report presses a key: a key counts as held only once its own press arrives;
- no report releases a key it gives as held; both sides share one report, so with left
  Shift still held, a dropped release of right Shift lasts until a report gives Shift as up;
- a report that agrees with Refugium's state changes nothing the holder sees: no focus
  moves, no text changes, no control acts.
So once a release is dropped, Tab goes forward again, a click no longer extends a
selection, and the wheel scrolls the page down again at the platform's next report, which on
Wayland comes with that release; the holder need not leave the window, as before (Slint
clears its state when the window loses focus). This holds in every window Refugium opens
(the app's window and the start-failure message window), whatever the renderer. AltGr is
not covered: no report says whether it is held, so a dropped AltGr release still lasts until
the window loses focus. How Slint is made to do this is the framework addendum's (§3, row
"§5.5 keyboard operation" [D24-E31]).

The
SeedHammer has no screen reader: a user who needs one runs every other sitting on the
offline computer, whose image carries one, and needs a trusted sighted helper for ms1
engraving (§4.6.2); step 1's card says so [B5-M8, B6-M8].

## 6. Navigation

Start screen: pick a profile (§4.2), open a setup from its plates (§12), or report a
lost or compromised Refugium computer (§7). Then a left
sidebar: Overview, Receive, Epochs, Setups, Plates & kits, Signers, Recovery manual.
The footer (removed this round: SPEC_screens_plan E21) showed the node state, the network band when not mainnet, and "Cold keys stay on
your signers and plates". On a narrow window the sidebar and the wizard's step rail stack above
the content.

**This round (draft 23).** The start screen offers four buttons: "Create a setup" (§8.3), "Open a setup from its plates" (§12.1), "Open saved work" and "Connect to your node" (§4.2.1).
There is no profile picker (one Signet profile) and no lost-computer report (it
belongs to the spending wallet, which this round does not have). The network band
is gone with the footer (SPEC_screens_plan E21; v1 is signet only). This round has no sidebar: Balance opens from Restore
step 6's "Continue" at Watching, and Receive and Send open from Balance [D24-E7].

## 7. Dashboard

- **Terms.** A setup's **quorum path** is the path or paths the library marks as the
  signer quorum at slot 0 (the owner in `owner-heir`; 2 of 3 or 3 of 5 in the others),
  worded by mr. Every other path is a **non-quorum path** [B2-I11, A2-N3].
- **D-1 Balances:** total; each setup with its shape and funded-member count; the
  spending wallet (BIP 86 account 0 of the hot seed), with the note "kept on this
  online computer: hold small amounts only".
- **Hot-balance ceiling** (*default* 0.01 BTC, editable, set at step 9): above it, D-2
  shows "Move the excess to cold", with an address from Receive on a setup that is not
  compromised. Spending-wallet Receive takes an optional expected amount and warns when
  amount plus balance passes the ceiling; without one, it shows the ceiling and balance
  beside the address [B3-I6, B4-M1].
- **Send from the spending wallet** [B4-I1]: the hot wallet signs here, with no signer
  screen to catch a swapped destination. A destination in one of the user's own setups
  comes only from that setup's Receive (shown on its signer). A typed or pasted
  destination is shown in full, grouped, with "check it on the receiver's own screen",
  with the limit stated plainly: "this computer cannot protect a payment from itself;
  keep only small amounts here". Change goes to a fresh internal BIP 86 index. Every
  send signals RBF and offers a fee bump [B5-M4].
- **"This computer was lost or compromised"**, on the spending wallet and on the start
  screen of a fresh install (where a lost computer is reported), renders mr1 §7a "Hot
  device lost or stolen" in mr's own order and scope [B4-C3, A4-I1, A5-I5, B5-I9]. This
  computer is "the device": every hot child whose words were ever on it, or on any
  backup synced with it, is the thief's (X). Nothing is signed with X on this computer:
  each signing step loads X, re-derived from its parent, onto a clean signer.
  - **On the suspect computer, only step (0)** [B6-I5]. Then the flow stops: "Continue
    on a clean computer: a fresh install, then 'Open a setup from its plates'". It
    offers (0)'s labels for printing. Every later step runs on the clean computer,
    which also gets the new set's hot child in step (3). A fresh install needs a synced
    node; for the race in (1) an existing node, or a temporary remote one with §4.2's
    privacy warning, will do [B6-N4].
  - **Scope.** A setup where X fills **any seat** is COMPROMISED. A cheap-wallet-only
    setup (the default) keeps its members, which X cannot spend; only steps (2) and
    (3) apply to it, and it stays a valid destination.
  - **(0) Stop receiving** on every compromised setup at once, and on the spending
    wallet: Receive and "Move the excess" refuse their addresses from then on, and D-2
    shows it [B4-M10, B6-M3]. The app shows mr's label for every copy of its card (on
    the outside of a sealed bag) and the kit notes, with the device name and loss date
    the user gives, and mr's line: tell every payer not to reuse an address it already
    has.
  - **Destinations are read from their own signer** [B6-I5]: for (a), that setup's
    Receive shown on its registered signer; for (c), the waypoint signer's own
    single-signature address view. The user ticks the sweeping signer's output screen
    against that signer's screen, in full, never against Refugium's.
  - **(1) Race the hot path first.** For each compromised setup, every UTXO whose hot
    path is open now, or opens before a new set can be in every kit, at any epoch and
    row: sweep it by any path open now, a path of the user's cold keys where one is
    open, else the hot path with X on a clean signer; high fee, RBF, ready to bump.
    Destination in mr's order: (a) a member of another setup that is already in every
    kit, where no lost child fills a seat and a path of the user's own cold keys is open
    from the moment the funds arrive, never a member whose remaining paths are only an
    heir's or a co-signer quorum the user cannot assemble now (the library filters
    these) [A6-M7, B6-M4]; or (c) a cold single-signature waypoint whose address is
    prepared before anything else; never (b) in a race. mr forbids the ordinary move
    procedure on a compromised card.
  - **The waypoint is watched** [B6-I6]. When (c) is used, the app records the
    waypoint's public descriptor, read from its signer, and watches it. D-1 shows
    "Waypoint: heirs cannot find this"; D-2 shows in amber "Move <amount> from the
    waypoint into <new setup>", with a date the user sets, until it is empty. The
    creator's kit notes get a line, printed then, naming the waypoint's signer.
  - **(2) Sweep the cheap wallet**, if the user can race the thief, to (a) or (c), and
    count it as lost.
  - **(3) A new set** (a new setup, through Create, on the clean computer) given every
    compromised card as `--compromised` and `--sibling`, `--retire-child` for every
    child that was ever on this computer, and the newest card with a child of X's
    parent. No `--hot-on` for a card whose child was on the lost device. Its new hot
    child goes on a new device, which mr names in the kit notes. When several new sets
    are made, the first takes the new child; a later one with a hot seat uses
    `--hot-on` with the first new set only when that set has a hot seat, a
    cheap-wallet-only one names the first new set's child by mr's sharing form
    (§4.6.1), and where mr's fallback would mint
    a second child, Refugium refuses and says why [A6-M7, A7-M8].
  - **(4) Sweep the rest** of each compromised setup into the new set, taking each
    destination from the new card on its own signer, and keep the old card, labelled.
- **Epoch status tags** [B2-I11], each with icon and colour:

  | Tag | Trigger | Style |
  |---|---|---|
  | Empty | No coins | Neutral, `control-edge` outline |
  | Funded | Coins, and no non-quorum path opens inside the lead | `ice` |
  | Refresh soon | A coin's relative-lock path opens inside the lead (within mr's lead in blocks, `Lead::from_days(180).blocks`) | `amber` outlined, clock icon, hatched bar |
  | Move soon | The epoch's absolute lock opens inside the lead | `amber` outlined, arrow icon, hatched bar |
  | Open to heir | A non-quorum path can spend some coins now | solid `amber`, warning icon, solid bar |

  Every epoch takes the tag its state gives, whatever its lock format (a block height or a calendar date, an after() or an older() lock).

- **D-2 Next action banner** (amber): the earliest Refresh soon, Move soon or Open coin
  among **funded** epochs; a deposit whose deadline is not yet on the user's calendar
  (§11); a signer gap (D-5); a plate re-check the user scheduled. With none of these,
  no banner. Example: "Heir 1 can spend 0.30000000 sBTC in Epoch III from block H,
  estimated between <e> and <l>: refresh these coins before then."
- **D-3 The grid**: one row per refuge, its cells on one time line (design/SPEC_grid.md).
  An epoch's column or cell shows the epoch's own absolute lock (block and estimated date), funded
  or not, and epochs stay in epoch order (Brian 2026-12-04, option 1). When the coins of a funded
  epoch have an earlier spend path (a relative lock that opens before the epoch's own lock), that
  path's deadline is a separate line ("Heir 1 alone can spend from block 270,000, estimated between
  <e> and <l>"), never the column's date. The tag, D-2's banner and the calendar deadline keep
  the earliest deadline.
  **Edge indicators** (Brian 2026-12-04, option 1): because epochs stay in time order, an epoch whose
  coins carry an earlier heir deadline in the warning window (tagged Refresh soon, Move soon or
  Open to heir) can lie off screen in a presentation that scrolls, pages or clips epochs (the
  Overview horizon, the Grid track, the Map and the epoch pages of Register, Cards and Guided, in
  any window width). An amber button on the side where it lies names the soonest such epoch and
  what its coins' earliest heir path says, in mr's own wait words: "Epoch VIII → Heir 1 alone
  can spend in 23,655 blocks (147 to 181 days)" on the right, "← Epoch I: Heir 2 alone can spend
  in 22,655 blocks (141 to 174 days)" on the left, "... can spend now" once the deadline has passed,
  and " (and N more)" at the end when N further warned epochs are hidden on that side. The Grid
  family names its cell "Epoch XII of <refuge>" and says "your heirs". Pressing it, by mouse or by
  Enter or Space, brings that epoch into view (scrolls, or pages to it), selects it and gives it
  the keyboard focus. A side with no hidden warned epoch has no button, and nothing is shown when
  every epoch fits. The row of buttons keeps its height while a warned epoch exists and the
  presentation can hide epochs, so the page does not jump as it scrolls; in a narrow window
  (under 560 px) the two buttons stack.
- **D-4 Plates:** plates the user holds show "verified <date>" from step 7 or a later
  re-check. The card and mk1 plates may be re-checked here by typing them (public);
  an ms1 plate only in a sitting ("Check plate <L> in a sitting"), whose
  record returns "verified <date>" [B3-I13, A3-I5]. Optional re-check interval
  (*default*: none, so no nag) [B2-M9]. Plates in other kits show "verified at
  creation, held by <kit>" in a neutral style. Nobody is asked to open a sealed bag.
- **D-5 Signers:** registrations as recorded by this app (devices do not report them).
  A gap is when the member `current` would hand out next is registered on fewer
  signers than its quorum needs [B2-I4].
- **Lead time** (*default*): 180 days, editable per setup, never below mr's
  `--min-lead` floor and always below the shortest relative wait of the setup (the
  editor shows mr's warning otherwise) [B2-M5].
- **Move coins.** "Plan the move" opens the Recovery manual page for that setup's move
  procedure (mr1 §7a) with the library's commands filled in, the destination
  `address` carrying the setup's recorded consents (§11) [R18-M4]. A guided move flow
  is later.
- **Receive** (sidebar, per setup) [B2-I4, B7-I4]: opens only after the setup's
  step 9 has passed; while a holder's sitting is outstanding it shows step 9's
  disabled reason, naming the holder and the way out: "If <holder> cannot run their
  sitting: retire this setup and create it again (Recovery manual)" [B8-M5]. The same
  holds for "Move the excess" and for any destination §7 offers. Then it runs
  `current` at the lead, the index store and `index_check`, and the open-member
  guardrail (§10.2), through the library's hand-out call (`hand_out`, §4.1), passing
  the setup's recorded hand-out consents. Every hand-out re-tests the order of paths
  and, on a lock-up row, the window at the current tip; an epoch past `create`'s
  two-horizon sweep is first tested here, possibly years later [R18-M1]. Every line
  mr's hand-out prints is shown with the address (§10.2) [R19-N2]. A refusal is
  handled by its kind, as mr1 §7a step (2) says [P-E4, R18-I1]:
  - **reorder**, for a later deposit or at the current tip (row made without
    `--reorder-slot`) [R18-M1]: mr's text, then an Advanced "consent now" that re-runs
    the hand-out with `--reorder-slot`, or a move to a new setup. A consent given now
    is recorded in the setup, and the app prints a replacement for that row's line in
    the creator's kit notes, as for the waypoint: "slot s: a hand-out needs
    `--reorder-slot`, consented <date>", keeping any consent the row already holds
    (such as `--lockup-slot`) and mr's checked-to suffix [R19-M1, plan R5 m2];
  - **short lock-up window** (row made without `--lockup-no-window`): the app runs
    `current` for the longest lead mr allows (from the refusal, the cap line or the
    horizon) and offers the address at that lead when it is longer than the lead
    used; if that is refused too, or no longer lead exists, it offers only the move
    to a new setup. There is no "consent now" for a window;
  - **a missing `--lockup-slot`** (a lock-up row handed out without it, as after a
    restore whose lines were lost): mr's text, then an Advanced "consent now" that
    re-runs the hand-out with `--lockup-slot`, recorded as a kit-note line as above,
    or a move to a new setup (UI brainstorm ruling 2026-10-05 03:25Z) [R20-M1];
  - **any other refusal** (for example a row that has ended): mr's text and only the
    move to a new setup [R19-M3].
  So "consent now" is offered only for `--reorder-slot` and `--lockup-slot`. It is
  never offered for `--lockup-no-window`: a window refusal follows the short lock-up
  window row above (`current` at the longest lead, or the move) [R18-I1]. Nor for
  `--open-slot`, which is never stored: §10.2's confirmation is asked at each hand-out.
  In every case, re-entering the creator kit notes' consent lines is a further way
  back (UI brainstorm ruling 2026-10-05 03:25Z) [R20-M1].
  A move to a new setup is §8.2's "Move to a new setup" (mr1 §7a "Moving to a new
  set"); at Receive it covers future deposits and any coins the setup already holds
  [R18-M4]. Every setup has a "consents entered" mark: a setup created in the app has
  it set at create; a setup opened from its plates (§12) gets it when the user
  confirms the creator kit notes' consent lines (lines that need no consent included)
  or answers "lines lost" or "none", the last two storing no consent. Receive asks for
  the lines before the first hand-out after a restore. The mark is not a gate beyond
  that question: wherever mr needs a consent that was not stored, mr refuses, and the
  refusal is handled as above (UI brainstorm ruling 2026-10-05 03:25Z) [R19-M2,
  R20-M1]. If the chosen member is not registered on a quorum of signers, it
  offers "Register this member" (the step 8 flow) first. Then "Show on signer" before
  any copy (as step 9).
- **Receive for the spending wallet** [B3-M9]: a fresh BIP 86 index, shown on screen
  (there is no signer), the ceiling warning above, and the clipboard rule. It opens only
  after step 9's spending tick [B6-I4].

## 8. Create wizard

A header switch picks the detail level: **Guided** (default), **Advanced** (adds the
numbers and the slot table) and **Manual** (write your own template; the library checks
admission). Every plate list, count, kit, refusal, warning and note comes from the
library (§4.1). This round's Create screens (§8.3) may add a **plain summary** above
it, built only from the holder's own inputs, from `MintedCard`'s fields and the Mint
request's tip, from the library's own wording (`refugium_view::dashboard::format`,
`mr_codec::seeds::block_table()`, `TEMPLATE_PRESETS`) and from mr's lines of the fixed
forms §8.3 names, each with a verbatim fallback when a line does not read so; a summary
never replaces mr's text, which stays verbatim and complete one press away under "Show
details" (§4.1.1) [D24-E20]. Why: signet walk 2 found mr's text, shown as the screens'
main content, unreadable as an answer (W-6, W-21, W-26, W-41).

| Step | Screen | Must |
|---|---|---|
| 1 | Setup | Profile network (§4.2). A preset (`owner-heir`, `2of3-heir`, `3of5-2heirs`, each `wsh` by default or `-tr` in Advanced) or Manual. Every preset's heir deadline is `after(1,260,000)` at Origin, moving by Δ (default 52,560 blocks, its duration worded by the library) each epoch [A4-N2]; `3of5-2heirs` adds heir 1's `older(65535)` (the library's duration after each deposit), and shows mr's alternative (a to-deadline row) worded by the library [B2-C1]. The slot table: Guided uses `none`; Advanced offers `classic` (with `--reorder-slot` where mr requires it) or edited rows. mr's preset privacy note. No plate count yet. |
| 2 | People and roles | One participant per row: role (creator, co-signer, heir, or helper shown as "Executor"), which seeds their kit holds, a name kept only in the encrypted file. **Seats pick seeds**: each seat names its seed, and one seed may fill several seats, with mr's same-seed guardrail (§4.6.3 item 3). Per seed: made **by the creator** (step 3) or **by its holder** (their own device and their own sitting; they need an engraver, or engrave at the creator's sitting) [B4-M6]. Letters are not chosen here: they come from the seeds (§4.6.3); holders' letters are entered first (§4.6.3 item 2), and the step shows "letters free: N of 16" with the expected remakes. The hot child's parent among the creator's own seeds (§4.6.4). The load schedule (§4.6.3 item 6): how many devices, which seeds stay on which signer, which are made one at a time as a Coldcard temporary seed or on a spare device, and the plate-only rule (with fewer devices than the creator's signing seeds but at least a quorum, the extra signing seeds become plate-only, loaded from their plate to sign; with fewer than a quorum, counting the creator's devices and the devices holders declare, Create refuses and says whose are missing) [B4-I6, B5-I5, B6-M14]. Each heir's card mode (mr1 §5c *Heir card modes*, §9). The spending wallet is a toggle, not a seat: the shared hot child (§4.6.1). A hot seat in the template only in Advanced or Manual, only where the hot-seat test passes and the child can be shared (§4.6.1), and only after the confirmation "This seat's seed lives in Refugium on this online computer. Whoever steals it can spend these coins by this path from <date>". The sibling question: list every other mr1 or md1 card on these paths, or attest there are none. A conservative round pre-check runs here (a letter-and-path match on a known card counts as a collision and bumps the round; an md1 sibling needs its keys); the mint's own sibling check must still pass, and a refusal there sends a signing seat back to a USB export and a seed on no signer back to a sitting [A4-M2]. |
| 3 | Seeds and keys | The seed sitting (§4.6.3), opened once holders' letters and the engraver's CHIPID and revision id are in [R23-M2]; the SeedHammer takes no seed until the session's image check has passed and its code is typed on it (§4.4): per seed, a words phase with this computer closed or its camera covered (make the seed, type it into the SeedHammer, check its letter) and then an export phase (keys over USB for every seat the seed fills, its letter typed here); then, as one last words phase, the set is engraved and each ms1 plate is typed back on the SeedHammer, which is then powered off, and the user types the session's image-check code and each plate's result code here, and, for a session opened at provisioning's closing check, its closing code with the closing values (§4.4 step 6) [R40-N2]. Coldcard firmware is read before any seed is made. The hot seed goes into the hot-seed field at the index it names (§4.6.4). Failure table for the export, each row with the device's or library's text and a next action [B2-I5]: device not found; locked; Coldcard not on EDGE; Coldcard below the entropy floor; Coldcard not in Testnet Mode (Testnet4 on signet or testnet, Regtest on regtest); two seats return the same key. For a seed held by its holder: the holder brings the device, or the app imports the holder's key record; the holder's own sitting confirms it (§4.6.5). A holder's seed engraved at the creator's sitting counts as creator-made: its export here with the holder present, and its closing run in step 7 [B12-M5]. |
| 4 | Check and mint | Read the tip from the synced node (§4.2). Pre-flight [A2-I2, B2-I3]: the library's per-member signer warnings (`create_plan`), then one draft registration on each chosen device of the member step 9 will hand out, computed now with `current`; that member and its index are fixed in the plan [B5-M5]. Registrations are named by `registration_name`. A refusal returns to step 1 or 2 with the device's reason. The plan is now final, so the user writes its **policy check** on the check sheet [B6-M6]. **Mint** is disabled until every creator-made seed has its plate's result code; the disabled reason names the letters still missing [B3-C2, B6-I3]. The online mint uses the Fingerprints TLV (*default*). The library then mints the card and the set's mk1 strings and shows the set id. mr's guard sweep checks each row's epochs up to two horizons; when the cap stops a row, the step shows mr's line naming the epoch it checked to, and the kit notes carry it ("checked to epoch c"); Advanced offers `--check-all-epochs` for the full sweep (mr1 PR 32) [R18-M3]. A `create` refusal for a lock-up row or its window shows mr's text, with the opening dates and safe gap mr prints per row, and offers that consent in Advanced (UI brainstorm ruling 2026-10-05 03:25Z) [R18-M3, R20-M5]. The hand-out consents chosen at steps 1 and 4 (`--reorder-slot`, `--lockup-slot`, `--lockup-no-window`) are stored in the setup, since the card does not record them [P-E4, R18-M3]. `--open-slot` is never stored: on an unmarked row that the open test finds open, the app passes it only after §10.2's confirmation at that hand-out, and never on a §7a destination run (mr1 §7a step (2)) [R18-M2]. |
| 5 | Plate plan | The kits from `build_kits` (one kit rule, mr1 §1a; heir card modes, mr1 §5c). The extra mk1 plates (mandatory when the creator lists every seed; none for seats the card keys) appear attached to the ms1 plate the library names, or, on a one-seed card, as a place of their own with mr's label; never as a separate kit [A2-M3]. Each ms1 plate carries its letter label (Q33) and shows "engraved in the seed sitting" or "engraved by <holder>". "Kept at" is optional free text with the hint "use a code only you understand, not a list of ordinary words". A running total. |
| 6 | Engrave | design/SPEC_create_6_engrave.md (the kit payload plan, its digest and ticks; seed plates as letter-only rows). Failure table, each row with a next action: engraver disconnect, jam or power loss (the plate is spoiled, as the resume rule treats an interrupted engraving: destroy it and engrave it again; if custody was broken, run an image check, rows C6 and C7, before the cycle is run again) [R37-M12]; SeedHammer not seen in BOOTSEL (no payload is written: "Check the button route and cable; if it keeps failing, use another provisioned SeedHammer", as at the image check, §4.4 rows C10 and C11) [R24-N6]; `picotool load --verify` mismatch (write again once; if it repeats, run an image check, rows C6 and C7, before any further write) (*default*) [R37-M12]; digest mismatch at load (do not engrave; first compare the check sheet with the online app's screen for that payload; then run an image check and write the payload again; if it mismatches again, the Sitting image or its release is suspect: get the Sitting stick again by another route, §4.6.2, and repeat) [B11-M9]; region overwrite failed (keep the SeedHammer in your custody and try again; if it keeps failing, keep it at least as carefully as an ms1 plate, never where one is kept, as §4.4's custody rule requires of an engraver that has taken seeds; its flash also reveals the set) [B14-M4, R38-M11] [B8-M4, B11-M3]. Step 6 ends with one of two ticks: "wipe payload written; SeedHammer unplugged and in your custody", or "overwrite failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one is kept" (the kit notes then name it, under §4.4's custody rule) [B11-M3, B12-M2, B12-N3]. Kit sheets: the library's closing checklist and kit notes, with the card digest, printable per kit (§10.4). |
| 7 | Closing sitting | The closing sitting runs on the offline computer as §4.6.5 says, and the user completes the check sheet. It can run in several sessions (one per kit if wanted). Back online, the user types each run's result code; a failure maps to "re-engrave plate X (destroy the old one)", "type the hot child again", "back to the sitting: type seed P and its passphrase again" (a parentage mismatch after a pass), "back to the sitting: run the minting setup's parentage check" (a later setup with no pass), "re-check the hot seat's mk1 plate" (a key or account mismatch with seed P confirmed), "mint again with the inputs mr names (step 4)" (a history-rerun or floor refusal), "back to the sitting: type seed P and its passphrase again until it shows <fp>" (step (1)'s fingerprint refusals), "export seed P again; if its fingerprint differs, mint again with it and engrave again" (those refusals after two confirmed retypes, on the minting setup with no pass; with a pass, or when the re-export shows <fp>, the retype from the plate with the passphrase as entered on the signer; on a later setup with no pass, the minting setup's check), "write the plan stick again" (a plan-stick field that is not the mint's, or a missing key record, the app's fault), "mint again without the sharing form and engrave again before any deposit, destroying the plates Refugium lists" (step (1)'s key refusal on a later setup), "back to step 2: pick another parent; the child is made again and the setup minted and engraved again" (step (1)'s key refusal on the first setup, `plates_to_destroy` listed), "mint again and engrave again every setup that names the spending wallet", "wipe the hot seed: these were a cold seed's words" (with the exposure ledger entry), "rebuild the hot child's record and write the plan stick again" or "back to step 4: the card is wrong" (§4.6.4) [B2-I6]. A sealed kit is sealed only after its runs and the plate spot-check below pass, the holder-made seat-key lines included [A2-M12, B6-I8, B13-M1]. With Seed Vault allowed (Advanced), a "deleted from Seed Vault" tick per seed [B6-I2]. **Checks outside the Sitting image** [B12-I1]: after the closing sitting, the online app asks for a few characters from each public plate, at positions it picks at random and names as they appear on the steel (for example "group 7, characters 1 to 4", in the plate's printed grouping; two groups of 4 from the data part; *default* in Guided) [B13-N2]. It minted those strings, so this reveals nothing new, and it is the one check of a public plate that a bad Sitting image cannot answer. **On a mismatch** [B13-I2]: re-read that group from the steel; if it still differs, the app asks for further groups of that plate. If a mismatch survives the re-read, the user types the whole plate (it is public, and the app minted it), and the app counts the differing characters [B14-M2]. Exactly one differing character, confirmed by re-reading that character on the steel, is treated once as a misengraving: re-engrave plate X (destroy the old one) and run that plate's closing run and its spot-check again, since the closing sitting passed it [R15-M2, R16-M2]. More than one, or a second misengraving on the same engraver, means [R15-N1] the engraver or the Sitting image is bad, and that firmware saw every seed: the engraver is condemned (§4.4), the Sitting image is obtained again by another route (§4.6.2), and every seed of the set is remade, which is not yet funded, including holders' seeds engraved or checked under the same Sitting release [B14-N4]. In Advanced, an ms1 plate's SeedQR may be scanned on a Coldcard Q as a temporary seed and its fingerprint compared with the step-3 export (*inferred*, the plan confirms), under §4.6.2's secret rules. |
| 8 | Register signers | A grid of signer × member. Guided registers the member step 9 will hand out (the step 4 draft registration, adopted here); Advanced may add members and slots [A-M5, B2-I3]. Names from `registration_name`. For each registration, adopted ones included, the user has the device show that registered wallet's address at the planned index (§4.3 "Address view") and ticks it against the check sheet's line, never against the online app's screen [B4-C1, B5-C1]; then file deletion (§4.3). A refusal shows the device's text, offers another of the v1 Coldcard models H0 confirmed (§4.3), never the model that refused [R23-N5, R24-N5, R25-N4], and states that no address is offered until a quorum is registered. Step 8 makes the setup **live** (§8.2). |
| 9 | First address | The member and index fixed at step 4. Step 9 runs `current` at the setup's lead again; if the tip has since moved it to another member, step 9 refuses the fixed one, says why, and routes to registering the new member and an address-check sitting [A6-M13, B6-M7]. Step 9 passes the setup's recorded hand-out consents and handles a refusal as Receive does (§7) [P-E4, R18-M1]. The address is shown on a signer and ticked against the check sheet; the on-screen text and Copy unlock only then [B5-C1, B2-M6]. Both limits in words, every duration from the library: "No non-quorum path can spend before block H (about Mon YYYY); heir 1 can spend this deposit <library duration> after it confirms: write that date on your deadline sheet" [B2-C1]. A copied address is excluded from clipboard history and cleared after 60 seconds. The calendar export (§11). On the setup that carries the hot child [A6-N6]: the kit notes' device line names this computer as the hot child's device (mr1 §7a) [A4-M10], and a spending-wallet tab shows its first BIP 86 address, ticked against the check sheet's spending line (mr's hot device check), which opens the spending wallet's Receive, and the hot-balance ceiling (§7). |

### 8.1 Gating [B-C4, B3-C2]

- Wizard step 1 names the engraver provisioning (§4.4) on its shopping list; nothing
  about it is needed at wizard step 1 (provisioning step 1, the precheck, is another
  step) [B8-M10, A8-M6, B9-M11, R39-N8].
- Step 3 opens only when every holder-made seed's letter is in, or its holder is marked
  to make a new seed after the creator, or to engrave at the creator's sitting [B6-I9,
  B10-M5], and the engraver's CHIPID and revision id are in, from the precheck entry
  that also returns the provisioning number (§4.4) [R23-M2, R38-I2]; a session opened
  at provisioning's closing check gets two codes there, the session's own code (typed
  on the fork, and online with the closing code) and the closing code (§4.4 step 6)
  [R40-N2] (UI brainstorm ruling 2026-10-05
  08:30Z, item 1) [R39-I3]. Each Start or
  Resume of the seed sitting shows a new session number [B12-N4], issued only for a
  CHIPID in progress or provisioned: Start or Resume is refused for any other state
  (unprovisioned, no entry, condemned or Retired), pointing to "ms1 plates wait for a
  newly provisioned SeedHammer" [PLAN-R27-M6]. The SeedHammer itself
  takes no seed word until that session's image-check code is typed on it (§4.4)
  [B10-I4, A10-M6, B10-M4].
- Step 4 mints only when every creator-made seed has its plate's result code and a key
  exported for every seat it fills, none of them voided by a resume [B6-I3], and the
  image-check code of every step-3 session, with the revision id, `KEY_INVALID` value
  and dump hash the check showed or took, is in [R37-M4], with the matching closing
  code for a session opened at the closing check (UI brainstorm ruling 2026-10-05
  08:30Z, item 1) (a session that never reached
  the SeedHammer is marked "not run") [B10-I4, owner I1].
- Step 5 opens only after step 4 has minted the card.
- Step 7 opens when step 6 has engraved every public plate and one of its two ending
  ticks is in [B11-M3, B12-M2].
- Step 8 opens only when every closing-sitting run passes, the hot child's parentage
  included, each with its result code, the plate spot-check passes [B12-I1], and every closing-checklist item before
  registration is ticked (items needing seeds by the closing sitting only), and, where
  Advanced allowed Seed Vault, every "deleted from Seed Vault" tick [B6-I4, B8-M10].
- Holder-made seeds (other than those engraved at the creator's sitting, which count as
  creator-made [B12-M5]) do not block step 8; their holder closing sitting gates step 9,
  following mr's checklist ("before the first deposit"), together with the holder's
  image-check code, with the revision id, `KEY_INVALID` value and dump hash beside it,
  when they engraved on their own SeedHammer (§4.4) [R35-I5, R37-M4]. D-2 shows an
  outstanding one [B4-M10, B10-M5].
- Step 9 offers an address only for a member registered on a quorum of signers, each
  ticked against the check sheet, and only when `current` still picks it.
- The spending wallet's Receive opens only after step 9's spending tick.
- **Every address of a setup** (sidebar Receive, "Move the excess", any §7
  destination) waits for that setup's step 9, so the holders' sittings mr requires
  before the first deposit cannot be skipped [B7-I4].
- A disabled "Continue" always shows its reason in text. There is no "continue
  without verifying".

### 8.2 Edit, resume, abandon and live setups [B-I16, B2-I6, A2-M8, B3-I12, B4-C2]

- **Draft setups** (before step 8). Every step can be revisited. A change after the
  first plate is engraved shows the plates `plates_to_destroy` names, and the user
  confirms before going on: an ms1 plate depends only on its seed; mk1 plates on their
  seat's key (seed, passphrase, seat, round) and on the card's (0, 0) stub, so a change
  of preset, template, epoch-0 lock or slot-0 row invalidates every mk1 plate; the card
  depends on everything. The same call names which seeds need a new export or sitting,
  and whether the check sheet needs a policy sitting; only those results are refused,
  so a holder's untouched key stays valid [B4-I5, B5-I2]. A draft registration the
  change invalidates is listed for deletion on its device.
- **Live setups.** A setup becomes live at its first registration in step 8 or later;
  step 4's registrations are draft ones [A5-M4]. A live setup
  is read-only: no step can be revisited and no plate of it is ever on a destroy list.
  Changing it means "Move to a new setup": a new setup, then mr1 §7a's move [B4-C2].
  A live setup that never received anything can be **retired**: it keeps every plate
  and its watch, and leaves Receive [B5-M11].
- **Resume.** The online app holds no cold secret, so it resumes at its last step,
  treating an interrupted engraving as spoiled. A stopped seed sitting follows §4.6.3's
  resume, which voids a remade seed's keys; a stopped closing sitting resumes at its
  next open run (§4.6.5).
- **Abandon** (draft setups only). It lists every copy outside the app, each with a
  guide: plates engraved for this draft (`plates_to_destroy` over "this draft to
  nothing"), never an ms1 plate whose letter another setup, bundle entry or profile uses
  ("keep plate <L>: it serves <setup code>"); seeds on signers (wipe unless another
  setup uses them); kits, cards and mk1 plates handed to holders, and holders'
  registrations; the plan sticks; the sitting drive's files for this draft (wiped in a
  sitting on the offline computer; the engraver's CHIPID and revision id stay in
  Refugium) [B10-M6, R23-M2]; device registrations; printed kit sheets; calendar events;
  the Core watch wallet; the SeedHammer's payload region (§4.4); the check sheet; any
  seed left in Coldcard Seed Vault. The shared hot seed is kept, and its wallet not
  swept, while any other setup uses it [B4-I12].

### 8.3 Create this round (draft 23, signet; node rules as draft 24)

**Current refuge setup wording.** The seed page is titled "How each seed is made".
The first page introduces the choice with "Pick a ready-made refuge, or build your own. One Refugium can hold several, mixed: each refuge has its own addresses and its own rules for who can spend. Up to 8 refuges in one Refugium."

The other-card question explains "Every Refugium card puts each seat's key at the same path in its seed, so mr asks whether you already have another mr1 or md1 card on these paths, from any seeds. A second card on keys that are already backed up can be lost: whoever holds the plates may recover one card's funds and never learn of the other. This version cannot take a list of your other cards, so it can make this card only when you have none."

While the answer is outstanding, show "The sitting waits for your answer about other cards (step 4)."


The Build my own entry (step 1's fourth card) is specified in design/SPEC_w14s2_s4_create.md.

Step 4 of the Build my own entry is specified in design/SPEC_w14s2_s5_seeds.md.

Step 6 of the Build my own entry is specified in design/SPEC_w14s2_s6_kits.md.

This round has no SeedHammer fork, Sitting image or signer transport,
so the create wizard runs steps 1 to 5 and stops after step 5 with the card minted
(*pending* MD23-2). Every seed is made by its holder, the creator's own included, in a
`mr-sitting` session from the plan of step 4, or outside Refugium and brought as a key record
(design/SPEC_w2_mr_gui_sitting.md) (E-W2-3) (step 2's existing "by its holder" route): its holder makes it on
their own signer from words or dice they type (the entropy rule: Refugium generates
nothing, has no "generate" or dice button, and asks for no random value), and brings
its public **key record**. The online app takes no seed (D13), so `api::create`'s
seed, root and passphrase fields stay empty (*pending* MD23-1). Steps 6 to 9 are design/SPEC_create_6_9.md's.

The tests and examples use only the signet test wallets bacon, flag, gas, slice,
summer, they and zebra. Example (the API spec's restore keys, minted with preset
`none`): seat @0's record from bacon and seat @1's from zebra (the API spec §8.2's
`REC0` and `REC1`), roles `creator=creator:B` and `heir1=heir:P`, seat map `B,P`, tip
324,700 / 1,790,985,704: set id `c28a084c0fcb06a1`, card digest `7cd98b1f15bf0b1b`,
card `mr1q2qyytesqqsgqprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwcfk6qa6dkvly3f`
(printed by `mr` built from 94757414's crates, 2026-10-19).

**Step by step** (each step's screen is §8's; only what differs this round is here):

| Step | What the holder gives | Request fields it sets |
|---|---|---|
| 1 Setup | A preset card (Guided: `owner-heir`, `2of3-heir`, `3of5-2heirs`; Advanced shows the disabled `-tr` forms); Advanced picks the slot table `none` or `classic`. Manual is not offered this round (MD23-18): the header switch shows it disabled, with the reason "Manual (your own template) is not part of this version." | `template_preset` = the preset's mr name; `preset` = `"none"` (Guided) or the Advanced choice. Edited rows (`slots`, a file) are not offered this round |
| 2 People and roles | One row per participant: role, name, the letters of the seeds their kit holds; per seat, the seed (letter) that fills it, chosen among the kits' letters; each heir's card mode [D24-E23] | `role` = one value per participant: `<token>=creator:<L,…>`, `<token>=cosigner:<L,…>`, `<token>=heir:<L,…>` or `<token>=helper` (mr's grammar, `crates/mr-codec/src/kits.rs:225`); `seat_map` = the seats' letters in seat order, comma-separated (for every preset mr's stored seat order is the typed order: each preset's stored template prints identical to its typed one, r1 create I-1, so the letters bind to the seats the keys of step 3 fill); `heir_card` = `<token>=sealed`, `<token>=executor:<helper token>` or `<token>=open` |
| 3 Seeds and keys | Per seat, the seat's key record `[fingerprint/path]xpub`, typed or pasted from its holder's export at the seat's path, which step 3 shows ("The path for each seat", below); the answer about other cards ("Other Refugium cards", below) [D24-E24] | `keys.keys` = one value per seat, `@<j>=<record>` (`j` the seat in the template's typed numbering); `no_other_cards_on_these_paths` = true in every call: step 3's path line call always sends it, and a Mint runs only while the holder has ticked "No other mr1 or md1 card of mine is on these paths" [D24-E24]; no sibling list is offered this round, so `sibling`, `sibling_keys`, `card_order` and `key_owner` stay at their defaults (a list needs field texts and an md1 keyless case this spec does not give: PMD-2) |
| 4 Check and mint | Nothing new: Mint is a job (§4.2.1) that reads the tip from the node, then makes the call | `height`, `time`; consents (below); then the call |
| 5 Plate plan | Nothing: it shows the minted card's kits | none |

**Numerals** [D24-E18, D24-E37] (signet walk 2, W-37). As D12 says, the rail disc and the step
kicker are Arabic: the rail disc of step n shows 1 to 9 (Create; steps 6 to 9 too, in
their disabled rows) or 1 to 6 (Restore, §12.1), and each step page starts with the
kicker "CREATE A REFUGIUM · STEP <n> OF 9" (Create; "CREATE A REFUGIUM · STEP <n> OF 10" on Build my own) or "OPEN A REFUGIUM FROM ITS PLATES · STEP <n> OF 6" (Restore), in
capitals, spoken "Step <n> of 9" or "Step <n> of 6". Every spoken text and every other
text uses Arabic numbers; a rail step is still spoken "Step <n>, <its title>, <its
state>" (for example "Step 2, People and roles, current step"). The kicker is not a selectable
block (§5.5: a title's part).

**Each step's page** [D24-E21] (signet walk 2, W-5, W-19, W-23, W-36). Each Create step
page starts with the kicker, the page title and the intro, in §5.2's type roles, as this
table gives (wording PROVISIONAL owed-to-brian, P-6). The rail keeps §8's step titles
("Setup", "People and roles", "Seeds and keys", "Check and mint", "Plate plan"); the page
title is the step's question.

| Step | Page title | Intro |
|---|---|---|
| 1 | Who can spend, and when? | Pick a ready-made refuge, or build your own from the people who will hold keys. Refugium can make a setup only while you have no other Refugium card: another card puts its keys on the same paths ("Other Refugium cards", at Seeds and keys). |
| 2 | Who holds each seat? | Each seat of this refuge is filled by a seed phrase. Each holder makes their seed phrase on their own hardware wallet, outside Refugium Wallet. Add the people who keep the seeds, then choose which seed fills each seat. Names stay on this computer and never go on a plate. |
| 3 | Bring each seat's public key | Each holder exports a key record from the hardware wallet that holds their seed, at the path shown for their seat, and gives it to you. A key record holds no secret and cannot spend: Refugium Wallet builds the wallet from it. |
| 4 | Check, then mint the Refugium | Mint reads the current block from your node, then makes the Refugium (mr1) and every kit's notes on this computer from what you entered at steps 1 to 3. Nothing is engraved, and nothing is sent to anyone. |
| 5 | What each kit gets | Each person gets a kit. These are the plates to engrave for each kit, and its notes. Refugium Wallet does not engrave in this version. |

Titles and intros are not selectable blocks (§5.5).

**The action bar** [D24-E21] (W-19, W-23; PROVISIONAL owed-to-brian, P-21). Below the
step page, outside its scroll and always in view, Create shows a bar across the page's
column (in the narrow layout, across the window), above the status bar: `panel` ground, a
1 px `line` border on its top, 20 px padding at its sides, at least 72 px high. Left: "Back
to <the previous step's rail title>" (steps 2 to 5: "Back to Setup", "Back to People and
roles", "Back to Seeds and keys", "Back to Check and mint"), a secondary button that opens
that step. Right: the primary button, which is, on steps 1 to 3, "Continue to <the next
step's rail title>" ("Continue to People and roles", "Continue to Seeds and keys",
"Continue to Check and mint"), opening that step; on step 4 before Minted, Mint; on step 4
once Minted, "Continue to Plate plan", with a disabled "Minted" button to its left until
a change clears the card, a consent is unticked or a repeat Mint is refused. On step 5, "Save as text file…", the same save as step 4's
"Keep a copy" (its dialog, replace question and gate) [D24-E28]. When the primary button or
Mint is disabled, its reason is shown in the bar to its left, in the hint role (§5.2), wrapping in
the room between the two buttons; when that room is narrower than 160 px, the reason
takes its own line across the bar above the buttons, and the bar grows to hold it. The
reasons: step 1, "Pick a refuge for this Refugium first." while no preset is chosen; step 2,
step 2's gate ("Step 2's gate", below); step 3, none (step 4 opens with step 3); step 4,
Mint's gate ("Gating this round", below); step 5, Save's ("Gating this round") [D24-E28].
The bar's reason is not a selectable block
(§5.5: a reason under or beside a disabled control; the button speaks it as its
description). Keyboard order: the page's controls first, then Back, then the bar's right
buttons from left to right. The in-page "Continue" buttons and step 4's in-page Mint are
gone. "Back to start" stays in the header and keeps every entry.

**The rail** [D24-E21] (W-23, W-28; P-19 closed 2026-11-24: the rail draws no note, as the board D7 frame 3 draws none; erratum, G5-N4). Each reached step's row
(steps 1 to 5 that can be opened) shows its status after its title, also while it is the
current step: **done**, a 16 px check mark in `ice` (`M5 12l5 5 9-10`), spoken ", done"
after the row's state; or **needs attention**, a 16 px warning icon in `amber`, spoken ",
needs attention". The disc keeps its numeral and its current, reached or locked look, except that a done step's disc draws a tick in place of the numeral, the current step excepted (it keeps its numeral, done or not: G5-N2, board D7 frames 1 and 3), and the 16 px check after the title is dropped (SPEC_screens_plan E24). The
rules: step 1 is done while a preset is chosen. Step 2 is done while step 2's gate passes.
Step 3 needs attention while any of its key fields shows the Cleared text ("Key fields
after a change"); otherwise it is done while every seat has an accepted key record and the
other-cards tick is ticked (the tick counts only while it is shown: shown only while the other-cards question is asked (DS-14: a seed is Brought or the phone wallet is brought) and no offline approval or Minted card holds its answer (the tick is ticked) (walk-create F13, Brian 2026-12-11)). Step 4 is done while a card is Minted; it needs attention from
a change that clears a Minted card ("Gating this round") until the next Mint gives
Minted. Step 5 is done once a later step is reached (architect Q21, G5-5). A step with none of these has no status.

**Step 1's cards** [D24-E22] (signet walk 2, W-4, W-35). Under the intro, the detail
switch: a pill group (`panel` ground, 1 px `line` border, radius 12 px, 4 px padding, 4 px
between pills) holding Guided, Advanced and Manual, each a pill (14 px, weight 500, radius
9 px, 44 px high; the chosen one `frost` with `on-frost` text); Manual is disabled, at half
opacity, with its reason (§8.3 "Step by step") under the group in the hint role. Then one
card per offered preset, in mr's order (Guided: `owner-heir`, `2of3-heir`,
`3of5-2heirs`; Advanced: each followed by its `-tr` form). **Taproot presets are not yet
offered** (Brian 2026-12-24, "Grey out taproot presets for now"): the three `-tr` cards show
in their places, greyed, each with "Not in this version: no signing device has been tried with a
taproot wallet yet.", and none can be chosen, by card, "Add another preset", the add
dialog, a copy of a refuge or a model call; a saved draft or setup that names one opens,
says the same reason and cannot go on to a mint (the refuge can be removed and another
preset chosen; a setup already minted still continues). "Build my own" and existing taproot
wallets are unchanged. One constant, `TAPROOT_PRESETS_OFFERED`, must stay false until
section 7 of `SPEC_taproot_send` is met. Cards per row: the width they
are given, plus 16 px, divided by 276 px and rounded down, at least 1 and at most 3; the
cards of a row share that width equally with 16 px between them and are as tall as the
tallest of that row; rows are 16 px apart. A card is a radio button (one of the offered
presets): padding 22 px, radius 16 px, 14 px between its parts; at rest a `panel` ground
and a 1 px `control-edge` border (the concept's `#1C3354` border is a decorative line, and
§5.1 needs 3:1 for a control's edge: W-4); selected, a `panel-raised` ground, a 1 px
`ice` border, a glow (shadow, no offset, 28 px blur, `ice` at 22 % opacity) and a
"Selected" chip after the title (12 px, weight 600, letter spacing 0.72 px, `on-frost`
text on `ice-light`, fully rounded, 3 px by 8 px padding), so the choice never shows by
colour alone (§5.1). A card holds, top to bottom: the title (card title role) and the
chip; the blurb (hint role, line height ×1.5); a 1 px `line-soft` divider with 12 px above
the lines; one line per spending path, each an 8 px dot (`ice` for the owner or the
quorum, `heir` for an heir; decorative, the text carries the meaning) and the line's text
(body role, 14 px); for `3of5-2heirs`, last, its heir-1 line. mr's description of the
preset is no longer on the card: it is under step 1's "Show details" ("Step 1's details",
below) [D24-E20]. The card is spoken as its title, with the blurb and the lines as its
description: the blurb, each path line and the heir-1 line where the card shows it, in that
order, joined by line breaks [D24-E33 (7), D24-E20].
Titles, blurbs and lines (PROVISIONAL owed-to-brian, P-7):

| mr preset | Title | Blurb | Lines |
|---|---|---|---|
| `owner-heir` | Owner and heir | One seed for you, one for your heir. Simple, and a good first Refugium. | "You: any time" (`ice`); "Your heir: from <D>" (`heir`) |
| `2of3-heir` | 2-of-3 and heir | Any two of three keys spend. An heir steps in if the keys are lost. | "Any 2 of 3 keys: any time" (`ice`); "Your heir: from <D>" (`heir`) |
| `3of5-2heirs` | 3-of-5 and two heirs | Five key holders, and two heirs with different waits. | "Any 3 of 5 keys: any time" (`ice`); "Heir 1 alone: <W> after each deposit" (`heir`); "Heir 2 alone: from <D>" (`heir`) |

A `-tr` card has its preset's blurb and lines and its title followed by " (taproot)". `<D>`
is `refugium_view::dashboard::format::when(1_260_000, dating)`, the heir's deadline at
Origin, which this round's addresses use (§12.2), where `dating` is
`Dating::Live(Tip { height, time })` from the session tip (§4.2.1; its `blocks` and
`mediantime`), or `Dating::Unknown` when there is none: "block 1,260,000, estimated between 2043-08-26 and 2045-06-04"
at tip 327,424 / 1,792,634,352, "block 1,260,000" with no tip (run at refugium-view
2986433). `<W>` is `format::wait_text(65_535)`, "409 days". The heir-1 line of the
`3of5-2heirs` cards (hint role): "Heir 1's wait starts again with each deposit: the key
holders must refresh each deposit within <W> (send it to a new address of this Refugium), or heir 1 can spend it." No plate count is
shown (§8 step 1). Under the cards, in Advanced, the slot table's pills (14 px, framed as
step 2's role pills, below). No text of step 1 is a selectable block (§5.5: the cards'
texts are a control's label and description, the rest titles, notes and hints).

**A far heir date** (FIX_pq_protect_v0_1, 2026-12-21). With a live tip, no Minted card and no offline approval
written, Start shows a note under its list while a preset's heir date is 239,073 blocks or more above the tip and
nobody has answered. The note holds the text PN-1, the text PN-2 and two buttons of equal weight, "Use block <n>" and
"Keep block <h>". <n> is 1,260,000 less the largest whole number of 52,560 blocks that leaves <n> at least 105,120
blocks above the tip; without such an <n> there is no note. "Use" writes <n> to every preset's heir date in the round
and to each preset added later; "Keep" changes nothing. The answer is for the round and is saved in the draft. The answers to the far-date notes ("heir_date",
"dates_answered") and the ticks of SPEC_w14s2_s4_create S4-6 Warning F ("needs_ticked") are saved in the draft only. They are never in an offline approval, and an import keeps the desktop's own answers. Each of
these is also the answer "Keep": Continue, or leaving Start by the rail, while the note shows; editing a preset's date.
If Start had no live tip, the same note stands at the top of the Seeds step, with the same rules. The note never
blocks Continue. Once a preset's date is not 1,260,000, its row in Start's list has the line "Heir from <D>".
The cards' own "from <D>" lines keep the preset's date.

**Step 1's details** [D24-E20] (signet walk 2, W-6; PROVISIONAL owed-to-brian, P-7b). Last
on step 1, under the cards (and, in Advanced, the slot table's pills), "Show details"
(§4.1.1). Open, it shows, per offered preset in the cards' order, the line "<mr's name>:
<mr's description>" (the first and third fields of `TEMPLATE_PRESETS`, verbatim), and, while
a `3of5-2heirs` card is offered, under them the line "Heir 1's wait is 65,535 blocks (`older(65535)`): "<W>" as Refugium Wallet writes it, rounded down, and "about 410 days" as mr writes it; at 9 minutes per block it is 409.6 days." (hint role, all of them; `<W>` as
above, rounded down as §5.4 says). That line is shown as written between its outer quotes,
its inner double quotes and its backticks included [D24-E34 (1)]. That settles the two numbers a `3of5-2heirs` card and mr's description used to show
side by side (walk-2 PR 2 review r1 M-2). mr's preset privacy note and its `3of5-2heirs`
heir-1 note are not public in `mr-codec` at 922027fe (`PRESET_PRIVACY` and `preset_notes`
are private to `app/create.rs`, L1287-1299), so step 1 does not show them: step 3's path call
prints both, and step 3's "Show details" holds them ("The path for each seat", below). None
of these lines is a selectable block (§5.5: preset descriptions and hints, [D24-E32 (11)]).

**A key in another wallet's form** (step 3). Before any call, step 3 checks each key
field: when the text after an optional `[…]` origin begins `Vpub`, `Upub`, `vpub`,
`upub`, `Zpub`, `Ypub`, `zpub` or `ypub`, the field is refused with "This key is in a
wallet-specific form (<the four letters>…). Export it from your signer as a plain
tpub key record, `[fingerprint/path]tpub…`, at this seat's path." and no call is
made; the seat then has no key record (Mint waits). mr itself would refuse such a
key with a checksum text, "the xpub does not read as an xpub (a character is
mistyped, so its checksum fails): copy it again from the signer"
(`crates/mr-codec/src/plates.rs:773`), whose advice gives the same key again; mr
knows these prefixes only for a bare key (`crates/mr-codec/src/plates.rs:529-530`).
(Follow-up for mnemonic-refugium: `mr-slip132-key-text`.)

**Step 2's page** [D24-E23] (signet walk 2, W-7 to W-11, W-13, W-15 to W-18), after the
kicker, title and intro, in this order (wording PROVISIONAL owed-to-brian, P-8 to P-10):

1. **Your Refugium at a glance**, a card (`panel` ground, 1 px `line` border, radius 16 px,
   padding 20 px) with that title (card title role). One row per seat, in seat order, in
   four columns headed "Seat", "Spends", "Seed" and "Held by" (12 px, letter spacing
   1.44 px, `#8FA8C8`, capitals, as the concept's seat table): the seat's name ("Seat
   names", below); its Spends text ("Seat names"); its seed's letter, or "not chosen";
   and the row titles of the people whose kits hold that letter, joined by ", ", or
   "nobody yet" (also while no seed is chosen). The columns are the concept's seat
   table's: "Seed" 64 px wide; "Seat", "Spends" and "Held by" share the rest of the
   card's inside, less 16 px between each two columns, as 2 : 1.4 : 2; each cell wraps in
   its column [D24-E33 (13)]. Under the rows: "This refuge has <n>
   seats. In Guided each seat needs its own seed phrase." (Advanced: "This refuge has <n>
   seats. One seed may fill several seats, with mr's consent at step 4."). The card
   updates at every change of step 2. Last in the card, a secondary button "Copy"
   (spoken "Copy Your Refugium at a glance") that puts the card's plain text on the
   clipboard: the title, then one line per seat, "<seat name>: spends <its Spends text>;
   seed <letter, or not chosen>; held by <holders, or nobody yet>", then the sentence
   under the rows, joined by line breaks (plain copy, as Copy all; only an address uses §8 step 9's rule) (PROVISIONAL owed-to-brian, P-18c). The card's
   texts are not selectable blocks: it is a summary laid out in rows, copied by its
   button (§5.5).
2. **People.** The instruction "Add each person who keeps a seed, starting with yourself.
   Pick their role and type their name." Then, once for all rows, the letter help (hint
   role): "Tick the letter of each seed phrase this person keeps in their kit. A seed's letter is the block of the word list its first word falls in: B for a seed whose first word is between avoid and cable. Refugium Wallet cannot see your seed, so it cannot check the letter. Not made the seed yet? Make it on the hardware wallet first, then come back: what you entered here is kept. A wrong letter mints a Refugium that names the wrong seed: the check each holder runs with their own seed before the first deposit refuses it, and the Refugium must be minted again." (Run at mr 922027fe with the example's
   records: seat map `C,P` mints; then `mr verify` with bacon's words, seat @1's record
   and that kit's `--seat-check` exits 1 with "mr: card letter C for seat 0 is wrong:
   seed 1, letter B, has its fingerprint; re-engrave the card before any deposit"; and
   seat map `B,O` mints, then the sealed heir's `mr verify --seeds <zebra's words>
   --seat-lines "<the kit's seat key line>"` exits 1 with "mr: seat @1, letter O: no
   given seed has this letter; …".) Under the help, a disclosure "Show the letter table":
   a button, spoken as a button that can expand and is collapsed, which reads "Hide the
   letter table" (expanded) when open and shows under it mr's seed-letter table verbatim,
   as a fixture: the line `seed letters (a seed's letter is its word 1's block of 128 in
   the English list):` (`crates/mr-cli/src/create/seedrun.rs:241`) and its 16 lines
   `  A: abandon … avocado` to `  P: useless … zoo` (`mr_codec::seeds::block_table()`,
   `crates/mr-codec/src/seeds.rs:1426`, each indented two spaces as
   `crates/mr-cli/src/create/seedrun.rs:244` prints them). It is closed when Refugium
   starts, keeps its state for the session and makes no call. The help and the table are
   not selectable blocks (§5.5 [D24-E32 (11), (14)]).
   A new Create starts with one row whose role is Creator (as if the holder had added a
   row and picked Creator; nothing is cleared, since there is no key yet). Each row is a
   card (`panel` ground, 1 px `line` border, radius 12 px, padding 16 px), top to bottom:
   the row title (body role, weight 600) and, at the right end of its line, a quiet
   "Remove" (spoken "Remove <row title>": 14 px `text-muted` text with no border and no
   ground at rest, `button-hover` ground on hover, 44 px target, the focus ring); "Role"
   (field label role) and the role pills Creator, Co-signer, Heir and Executor; "Name"
   and the name field (Plex Sans, §5.2); "Seeds this person keeps" and the A to P ticks
   (not on an Executor row: mr's helper keeps no seed, `<token>=helper`). The row title
   is the name as typed; while the name is empty, the role's label with the row's token
   number ([D24-E4]): "Creator", "Co-signer <n>", "Heir <n>", "Executor <n>", or "New
   participant" while the row has no role. The token itself is not shown (mr's
   `creator`, `heir1` … appear only in mr's own text). A role pill, and every other pill
   of step 2 and step 1's slot table, is framed at rest (`panel` ground, 1 px
   `control-edge` border, radius 9 px, 44 px high, 14 px weight 500 text) and `frost`
   with `on-frost` text when chosen, so a pill reads as a choice before it is picked
   (W-11). Pills that do not fit one line wrap onto further lines, left-aligned, 8 px
   apart along a line and between lines, as the letter ticks wrap [D24-E33 (14)]. A row
   that takes the Executor role loses its ticks: each is unticked, with an
   untick's effects (below). An heir's row adds, after its ticks, "How this heir's Refugium plate is kept" (field label role) and the pills Sealed, Open and one "Executor: <that row's
   title>" per Executor row, then, under them, the chosen pill's line (body role;
   PROVISIONAL owed-to-brian, P-9): Sealed, "The heir's kit keeps the Refugium plate and its key plates in a sealed, tamper-evident bag until they are needed. The heir checks their own seed without opening the bag, and a broken seal shows that someone looked.";
   Open, "The heir's kit holds the Refugium plate unsealed. The heir can check it at any time, and can see every address and balance of this Refugium."; Executor, "<that row's title> keeps the heir's Refugium plate in their kit and gives it to the heir when it is needed. Until then the heir's kit holds their seed's plates and a note naming <that row's title>, and the heir cannot see this Refugium's balances." (mr1 §5c *Heir card modes*: a sealed
   kit keeps the card and its mk1 plates in a tamper-evident bag, checked with `mr verify
   --seat-lines` without opening it; an executor-mode kit holds the heir's ms1 plates and
   a note naming the helper whose kit holds the card; `open` is the plain kit.) The mode
   lines are not selectable blocks (descriptions). An heir whose mode names a row that
   is no longer an Executor (it took another role, or was removed) keeps that mode: no
   mode pill is chosen and no mode line shows, and the pill is chosen again if that row
   takes the Executor role again; step 2's gate does not wait for it, and step 3's path
   call then shows mr's refusal, "mr: `--heir-card` value 1: the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" (run at mr 93643997) [D24-E33 (8)]. Under the
   rows, "Add a participant", which adds a row with no role.
3. **Seats.** The instruction "Choose the seed that fills each seat." One block per seat,
   in seat order: the seat's name (body role, weight 600) and its Spends text (hint
   role), then one pill per letter ticked in any kit, in letter order, labelled "<L> ·
   <the row titles of the kits that hold L, joined by ', '>" and spoken "Seed <L>, kept
   by <those row titles>". While no kit has a ticked letter, the block shows, in the hint
   role, "Tick a seed letter for a person above first." In Guided, a letter that another
   seat has chosen is disabled for every seat that has not chosen it, with the reason
   "Seed <L> already fills <that seat's name>. In Guided each seat has its own seed." (as
   its spoken description, and in the hint role under the block; not a selectable
   block); in Advanced it can be chosen, and mr's same-seed consent is asked at step 4
   (§8.3 "Consents at step 4"). Under the block stands one such line per disabled
   letter, in letter order; a letter that several seats chose names the first of them
   in seat order [D24-E33 (9)]. Seats that already share a letter (chosen in Advanced
   before a switch to Guided) keep it; Mint's refusal and Guided's consent text then
   apply as before. Choosing a seat's seed is a step 2 change ("Key fields after a
   change"). Pressing a seat's chosen pill again does nothing: the seat keeps its seed,
   and it is no change [D24-E33 (16)]. When a letter stops being held by any kit (unticked in the last kit that
   held it, that kit's row removed, or its row given the Executor role), every seat that
   had chosen it has no seed again.

**Seat names** [D24-E23] (W-8), by preset (each `-tr` form as its `wsh` form), with each
seat's Spends text (used by the glance, the seat blocks and step 3; `<D>` and `<W>` as in
"Step 1's cards"; PROVISIONAL owed-to-brian, P-8):

| Preset | Seat | Name | Spends |
|---|---|---|---|
| `owner-heir` | @0 | Owner | Alone, any time |
| `owner-heir` | @1 | Heir | Alone, from <D> |
| `2of3-heir` | @0, @1, @2 | Key 1 of 3, Key 2 of 3, Key 3 of 3 | With any 1 other key, any time |
| `2of3-heir` | @3 | Heir | Alone, from <D> |
| `3of5-2heirs` | @0 to @4 | Key 1 of 5 to Key 5 of 5 | With any 2 other keys, any time |
| `3of5-2heirs` | @5 | Heir 1 | Alone, <W> after each deposit |
| `3of5-2heirs` | @6 | Heir 2 | Alone, from <D> |

(From `TEMPLATE_PRESETS` at mr-codec 922027fe: `owner-heir` is `or_d(pk(@0),
and_v(v:pkh(@1),after(1260000)))`; `2of3-heir` `thresh(2,…@0,@1,@2)` or @3 after
1,260,000; `3of5-2heirs` `thresh(3,…@0 to @4)`, or @5 after `older(65535)`, or @6 after
1,260,000. A quorum key never spends alone, so its text says with how many others.) No
screen of Create shows "Seat @<j>" except mr's own text.

**Step 2's gate** [D24-E23] (W-15, W-16). Step 3 (and so step 4) opens, and step 2's
"Continue to Seeds and keys" is enabled, when step 2 has at least one row, every row has a
role, exactly one row is the Creator, every row but an Executor's has at least one ticked
letter, every seat has a seed, every letter ticked in a kit fills a seat, and no Heir
row keeps seeds that spend at any time ("An heir's seeds", below). Otherwise the button
is disabled with the first of: "Add a participant first." (no row); "Pick a role for
<row title>." (the first row in order with no role); "Make one person the Creator: the one making this Refugium, who keeps a seed of it." (no row is the Creator; mr refuses a
setup with none, "mr: no role is the creator: add `--role NAME=creator:LETTERS`", run at
922027fe); "Only one person can be the Creator: pick another role for <row title>." (the
second row in order whose role is Creator; mr refuses two, "mr: two `--role` values for
creator: one per participant", run at 922027fe); "Tick the seeds <row title> keeps, or
remove them." (the first row in order, other than an Executor's, with no ticked letter;
mr refuses a Creator, Co-signer or Heir role that lists no seed, "mr: role heir1=heir
lists no seed: its letters are mandatory (`heir1=heir:LETTERS`)", run at 922027fe);
"Choose the seed for <seat name>." (the first seat in order with none); "Seed <L> in
<row title>'s kit fills no seat: choose it for a seat, or untick it." (the first such
letter, by row then letter); "An heir cannot keep seeds that spend at any time: <row
title> keeps the seeds of <seat names>. Untick some of them, or pick another role for
<row title>." (the first Heir row in order that "An heir's seeds" refuses). The
first-of order is: no row, role, no Creator, second Creator, seeds, seat, letter, heir.
Each of these texts but "Add a participant first." and "Make one person the Creator: …"
also shows, in amber with the warning icon, under the item it names (a role text or the
second-Creator text under the row's card, the seeds text, the letter text and the heir
text under the row's ticks, the seat text under the seat's block), one notice per item
that fails, each its own selectable block (§5.5 [D24-E32 (7)]).

**An heir's seeds** [D24-E23] (PROVISIONAL owed-to-brian, P-8c). An Heir row fails when
the seats filled by the letters it ticks include, among the seats whose Spends text says
"any time" ("Seat names"): the Owner seat (`owner-heir`); two or more of the Key seats
(`2of3-heir`); three or more of the Key seats (`3of5-2heirs`); each `-tr` form as its
`wsh` form, with either slot table. Such a kit could spend without the other holders; a
kit that holds every seat is one case. In its text, <seat names> are those seats' names,
in seat order, joined by ", ". mr refuses both only at Mint, after every key record is
collected, for example on `owner-heir`: "mr: heir heir1's kit spends today: its seeds satisfy a path of slot 0 that is
open for a deposit at the tip at epoch 0 (@0): the heir never holds a path that spends
today (…)" and "mr: heir heir1's kit would hold every seat: the heir never holds every
seed" (run at mr 922027fe, tip 324,700 / 1,790,985,704: every set of seats an Heir row
can fill, on every preset, `-tr` forms included, and both slot tables, 580 runs with the
other seats' letters on the Creator row; mr refused exactly the sets this rule names). An
heir whose letters fill only heir seats (Heir, Heir 1, Heir 2) passes: those paths wait
for a deadline or for a deposit's age. The rule is this round's presets' at tips below
block 1,260,000, their heir deadline.
This replaces the free-text seat-letter field and its refusal "A seed's letter is one
letter, A to P.": a seat's letter is chosen, never typed, so case and a typed-vs-ticked mismatch cannot arise (mr refused that mismatch
only at Mint: "role heir1 lists seed P, which no seat of this card uses …", walk 2 W-16,
W-25).

**Cleared keys notice** [D24-E23] (W-28; PROVISIONAL owed-to-brian, P-8). When a change
at step 1 or step 2 clears a key field that held text ("Key fields after a change"), then
from that change until step 3 is next opened, steps 1 and 2 both show one notice at their
top, under the intro. After a step 1 change it reads "A change at step 1 cleared every
key record at step 3: paste each again there.", and a later step 2 change leaves that
text. Otherwise it reads "A change cleared the key record of <the seat names, by the
current preset's names, in seat order, joined by ', '> at step 3: paste each again
there.", and each later step 2 change adds its seats; a later step 1 change replaces it
with the step 1 text (PROVISIONAL owed-to-brian, P-8b). Only a step 1 change that clears
a key field holding text replaces it; a step 1 change that clears none leaves the notice
as it is [D24-E33 (10)]. The notice is amber, with the
warning icon, and is a selectable block (§5.5 [D24-E32 (7)]).

**Minted's seat lines** (step 4). mr prints, on Minted, one stdout line per seat that
begins `seat ` and contains `typed, not checked against a seed`
(`crates/mr-codec/src/seating.rs:5909`; run on `mr` f8f8b786 with the example's records and
seat map `C,P`: exit 0, a different card, digest `5a2cfb48107bda91`, and the lines "seat 0:
letter C typed, not checked against a seed (block \`cactus\` … \`copper\`): …" and "seat 1:
letter P typed, …"). Step 4 no longer repeats them in amber: each becomes a line of Minted's
"To do before the first deposit" ("What step 4 shows from the `Outcome`", below) [D24-E27].

**The path for each seat** (step 3). When step 3 opens, and again after any change to
steps 1 or 2, Refugium calls `api::create` with `keys.keys` empty and every other
field as steps 1 and 2 set it, at the session tip (§4.2.1; this makes no Core call,
MD24-8). The expected result is
a refusal whose code holds the INVALID bit (2; code 1 before the exit-code renumber
[EXIT-1]) with the line beginning `mr: create needs a key for every seat:`
(`crates/mr-cli/src/create.rs:1330`), which names each seat's path, for example
"… typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a
seed". Step 3 shows, after its intro [D24-E24] (W-8, W-22): the key-record text, then
one block per seat, in seat order: "<seat name> · seed <L> · <the row titles of the kits
that hold L, joined by ', '>" (body role, weight 600), then, when mr's line gives the
seat's path, "Path: <that path>" (the path in Plex Mono), then the seat's key field
labelled "Key record" (spoken "Key record for <seat name>"), with its refusal or Cleared
text under it as before. A seat's path is read from mr's line: for seat j, the text after
"typed @<j> at " up to, not including, the next ", " or ";" (at mr 922027fe the line names
every seat so for each preset, `-tr` forms included: "typed @0 at m/270028'/1'/0', typed
@1 at m/270028'/1'/1'; …"); while step 3 waits for the node, or shows another result, the
block has no Path line; while mr's line is shown but does not hold "typed @<j> at ", the
block shows "Path: see Show details" (hint role, not a selectable block) [D24-E20]. The
key-record text
(hint role; PROVISIONAL owed-to-brian, P-12): "A key record looks like `[9a6a2580/270028h/1h/0h]tpubDCCa6we…`: the seed's master fingerprint, the path (`h` or `'` marks each hardened step), then the extended public key (tpub on signet). Export it from the hardware wallet that holds the seat's seed, at the seat's path. Refugium Wallet cannot talk to a hardware wallet in this version." (Its example is the example's seat @0
record, `REC0`; mr reads the record with `'` in place of `h` to the same card, set id
`c28a084c0fcb06a1`, run at 922027fe.) Under the seat blocks, "Show details" (§4.1.1)
[D24-E20] (signet walk 2, W-21; PROVISIONAL owed-to-brian, P-23), shown while the path call
has a result: open, it holds the call's panel "What mr printed" (§4.1.1: every line the call
printed, in order, mr's line among them; at mr 922027fe also the preset's template line,
mr's privacy note, for `3of5-2heirs` its heir-1 note, and the tip line, run 2026-10-22),
then the panel's legend lines (§4.1.1 "Create's legend lines" [D24-E29]). Between the last
seat block and that button stand the call's warning lines (§4.1.1 "Warnings above the
fold"), open or closed [D24-E35 (a)] (PROVISIONAL owed-to-brian, P-25 to P-27): with mr's
line at a tip of height 100 and time 1,790,985,704, two lines beginning "warning: tip height
100 and time 1,790,985,704 disagree by 2,222 days with this release's anchor" and "warning:
this release's anchor is 2,223 days old at this tip"; at the example's tip, 324,700, none
(run at mr 922027fe, 2026-10-25). The heading
"Export each seat's key at this path" is gone, and step 3 shows no refusal state for mr's
line. Each Path line is a selectable block (it holds this setup's value, §5.5), and so is
the panel's text (§4.1.1); the seat block's first line (a label above its field), the
field's label, the key-record text, the "Show details" button and the legend are not. The
Path line is "Path:" in the field label role, not a block, then,
8 px to its right on the same line, the path alone as the block, Plex Mono 14 px `text`
[D24-E33 (12)]. Any other result is shown as §4.1.1 shows code 1 or 2 (its failure lines,
or the usage text, then the panel, here under step 3's "Show details"), under the heading
"Correct what mr names before the paths can be shown."; step 4's lead (D24-E26) is not shown
at step 3, since no Mint ran [D24-E20]. Its warning lines stand between its failure lines (or
the usage text) and step 3's "Show details" button [D24-E35 (a)] (P-25). While the
node is not Synced (`api::create` needs the tip: without `height` and `time` mr
refuses "create needs the tip: --height H --time T …", run at f8f8b786), step 3 shows
"The path for each seat's key shows once your node is synced (Node: <state>)." Step 3
names no `mr` command for making a record.

**Other Refugium cards** [D24-E24] (signet walk 2, W-10, W-20; moved from step 2). Below
step 3's "Show details" (mr's line, before D24-E20), step 3 shows the title "Other
Refugium cards" (section title role), the text
(hint role; PROVISIONAL owed-to-brian, P-11) "Every Refugium card puts each seat's key at
the same path in its seed, so mr asks whether you already have another
mr1 or md1 card on these paths, from any seeds. A second card on keys that are already
backed up can be lost: whoever holds the plates may recover one card's funds and never
learn of the other. This version cannot take a list of your other cards, so it can mint
this card only when you have none." and the tick "No other mr1 or md1 card of mine is on
these paths" (it sets `no_other_cards_on_these_paths` for a Mint). They stand last on
step 3 whatever the path line shows: the paths, the wait for the node, or another result
[D24-E33 (11)]. Shown only while the other-cards question is asked (DS-14: a seed is Brought or the phone wallet is brought) and no offline approval or Minted card holds its answer (the tick is ticked) (walk-create F13, Brian 2026-12-11). (mr1 spec §7
`create`: "The sibling question is mandatory … pass every existing `mr1` or md1 card of
the owner's **on these origin paths, whatever its keys** …, or attest there are none
(`--no-other-cards-on-these-paths`)"; §4's harm: "funds nobody can recover: a second set
on keys already backed up tempts the user to skip engraving its card, and an heir holding
the plates then never learns that set exists".) None of these is a selectable block.
Mint waits for the tick ("Gating this round"). Ticking or unticking it runs no call and is
not a change after Minted: a Minted card, step 5, the key fields and Save stay as they are
(the kit notes do not record the answer: at mr 922027fe they list "`--sibling` with the
cards on these paths …, or `--no-other-cards-on-these-paths`" among a re-mint's inputs
whatever was given). Step 3's path line call ("The path for each seat") always sends
`no_other_cards_on_these_paths` = true, whatever the tick: without it mr refuses before it
prints the paths (run at mr 922027fe with the example's roles and seat map, keys empty:
exit 1 with "mr: the sibling question is mandatory: pass every existing mr1 or md1 card of
yours on these origin paths with --sibling CARD, or attest there is none with
--no-other-cards-on-these-paths"; with the attestation: exit 1 with "mr: create needs a
key for every seat: …"). The path call mints nothing (API spec MD-5), so it attests
nothing.

**The summary before Mint** [D24-E25] (signet walk 2, W-24, and the showing part of W-31;
PROVISIONAL owed-to-brian, P-22). While no card is Minted, step 4 shows, after its intro, the
card "What Mint makes", built only from the holder's inputs and the library's wording
[D24-E20], with the glance card's look (`panel` ground, 1 px `line` border, radius 16 px,
padding 20 px; its title in the card title role). In order:

1. The preset's card title (step 1's, " (taproot)" included; body role, weight 600), then
   its spending lines (step 1's "Lines", each with its dot; body role, 14 px), with `<D>` and
   `<W>` as on step 1's cards, at the session tip.
2. One row per seat, in seat order, in four columns headed "Seat", "Seed", "Held by" and
   "Key record" (the glance card's header look): the seat's name ("Seat names"); its seed's
   letter, or "not chosen"; the row titles of the kits that hold that letter, joined by ", ",
   or "nobody yet"; and, from the seat's key field (`KeyField::record()`, the text after its
   `@<j>=`): when the field gives no record, "not yet"; when the record begins `[` and the
   text from after the `[` up to, not including, the first `/` or `]` is 8 hexadecimal
   digits, those 8 digits in lower case (value role, Plex Mono 14 px); when it begins `mk1`
   in any case, "mk1 plate"; otherwise "entered (mr reads it at Mint)" (hint role). mr checks
   every record at Mint; this column reads only the text [D24-E25] (walk-2 PR 3 review r1
   I-1).
   "Seed" is 64 px wide; "Seat", "Held by" and "Key record" share the rest of the card's
   inside, less 16 px between each two columns, as 2 : 2 : 1.4; each cell wraps in its
   column. The Seat, Seed and Held by cells and the Key record cells "not yet" and "mk1
   plate" have the glance card's cell look (Plex Sans 14 px, 400, `text`) [D24-E34 (5)].
3. One line per Heir row, in row order (body role): "<row title>'s Refugium plate: sealed in a bag in their kit", "<row title>'s Refugium plate: open in their kit", "<row title>'s Refugium plate: kept by <that Executor row's title>", or, while the mode names a row that is no longer an Executor
   ([D24-E33 (8)]), "<row title>'s Refugium plate: no way of keeping it is chosen (step 2)". A mode
   naming no row at all (`HeirCard::Executor(None)`) shows that same line [D24-E34 (6)].
4. "Mint makes one card (mr1) and the kit notes of each person at step 2: <k> kits." (<k>
   the number of step 2's rows; "1 kit" when it is one; body role).
5. A secondary button "Copy" (spoken "Copy What Mint makes") that puts the card's plain text
   on the clipboard: the title, the preset's title, each spending line, one line per seat
   "<seat name>: seed <letter, or not chosen>; held by <holders, or nobody yet>; key record
   <the fourth column's text>", each Heir line, then item 4's sentence, joined by line breaks
   (PROVISIONAL owed-to-brian, P-18d).

The card's texts are not selectable blocks: it is a summary laid out in rows, copied by its
button (§5.5), as "Your Refugium at a glance" is. It updates at every change to steps 1 to 3 and
needs no call, no Mint and no node (with no session tip, `<D>` is "block 1,260,000"). Once a
card is Minted, step 4 shows Minted's own summary in its place ("What step 4 shows from the
`Outcome`", below).

Before Minted, step 4 shows, in order: the intro, "What Mint makes", the first-word checks,
the node line, the working line and the job line (as today), the consents and the Guided
consent text, then a Mint's code 1 or 2 result (its lead, failure lines, reason line and
"Show details") [D24-E25] (walk-2 PR 3 review r1 I-3).

**First-word checks** [D24-E25] (signet walk 2, W-27; PROVISIONAL owed-to-brian, P-13, a
new gate). Step 4 shows, after "What Mint makes" (while a card is Minted, after the Minted
section, "What step 4 shows from the `Outcome`") [D24-E25], the text (hint role) "Refugium Wallet cannot see your seeds, so it cannot check their letters. Tick each line once that seed's holder has checked that its first word falls between the two words shown:" and one tick per distinct
seat letter, in the order the seats first use them: "Seed <L> (<the row titles of the
kits that hold L, joined by ', '>): its first word is between <first> and <last>", with
`<first>` and `<last>` the two words of `mr_codec::seeds::block_table()`'s line for L
(at 922027fe B is `avoid … cable`, P is `useless … zoo`). Each tick belongs to its letter:
when a letter stops filling any seat its tick goes, and a letter that starts filling a
seat comes unticked; any other change keeps the ticks. Mint waits until every one is
ticked ("Gating this round"). Ticking or unticking one runs no call and is not a change
after Minted: a Minted card, step 5, the key fields and Save stay as they are (mr never
sees these ticks). None of these texts is a selectable block (a hint and control labels,
§5.5).

In Build my own, a seed the sitting makes (drawn, grown or brought) has no tick: the sitting sets or reads its letter
from its own words and checks its plate against them. The text above the ticks shows only while at least one tick
is shown. (architect first-word-checks, walk 2026-11-20 H-7)

**Tokens, not names.** mr prints each role's name in the kit notes, and printed pages
carry no names (§10.4), so the name the holder types stays on screen and in memory
only, and mr gets a token: `creator`; `cosigner1`, `cosigner2`, …; `heir1`, `heir2`,
…; `helper1`, … (a row's number is fixed when it takes its role; removing a row
renumbers no other, and a row that takes a role gets the lowest number no other row
of that role holds [D24-E4]). Each kit card of step 5 names its row and its token
("What step 5 shows"); the "<token>: <name>" lines above the kits are gone [D24-E28].

**Fields left at their default this round** (the API spec §3.6: `CreateRequest`'s
`Default` is by hand, `min_lead` 30, every other field its type's default):
`shapes`, `room`, `addendum_to`, `supersedes`, `replace`, `card`,
`no_other_addenda`, `no_other_retired_cards`, `shape_flag_order` (fold J); `root`,
`root_label_set_id`, `root_first_card`, `accept_grown_cosigner`, `root_letters`, `seeds`, `passphrase`,
`accept_12_word`, `word1` (no seed on this computer); `hot_child`, `hot`, `hot_on`,
`hot_record`, `hot_key`, `hot_parent_passphrase`, `hot_parent_fp`, `retire_child`,
`first_hot_child`, `compromised`, `hot_cold_seed`, `heir_holds_hot_path`,
`bundle_card`, `bundle_account` (no spending wallet this round: step 2's toggle is not
shown); `epochs`, `delta_blocks`, `delta_seconds`, `anchor_height`, `anchor_time`,
`round`, `own_wallet`, `slots`, `template` (Manual is not offered, MD23-18), `horizon`, `min_deposit`, `min_lead`, `no_fingerprints` (the
Fingerprints TLV stays on, §8 step 4), `accept_typed_letter` (needed only on a card
without fingerprints), `check_all_epochs`, `accept_deadline`, `small_delta`,
`accept_stub_mismatch`, `accept_tip`, `far_slot`, `open_slot`, `accept_set_end`,
`accept_anchor`, `grown`, `accept_late_unlock`, `accept_disproved_card` (empty: a Mint beside a card that disproves the chosen parent is refused, mr E113). With the fields the steps set and the four consents below, this
names all 76 of `CreateRequest`'s fields. Build my own sets `shapes` and offers `hot_cold_seed` as a fifth consent (design/SPEC_w14s2_s4_create.md S4-8).

**Consents at step 4.** A consent field is set only after mr refuses for want of it
and the holder, in Advanced, ticks the box that names it; the tick runs a Mint
(§4.2.1 jobs table: its own `getblockchaininfo` tip read and checks 5 to 7, row R14,
then `api::create`) with the field set, never a bare `api::create` call [D24-E1]; on a
Minted card, re-ticking a consent the card was minted under runs no job (Gating
below) [D24-E3]. This round offers exactly four (Build my own five, with `hot_cold_seed`): `same_seed` (one
seed on two seats, §4.6.3 item 3), `reorder_slot`, `lockup_slot` and
`lockup_no_window` (§8 step 4). A refusal names a consent when its `mr: ` line or its `override: ` line holds the consent's flag (mr prints a guardrail's flag, such as `--reorder-slot`, only on `override: `). In Guided, a refusal naming one of them shows mr's
text and "Switch to Advanced to consent, or change the Refugium." Ticked consents are
kept with the draft for this session (§7's "recorded consents").

**What step 4 shows from the `Outcome`.**

- Code 0 with a card (`Some(MintedCard)`): the state **Minted** [D24-E27] (signet walk 2,
  W-26, W-29, W-30, W-39, W-40 and the showing part of W-31; PROVISIONAL owed-to-brian, P-15
  and P-16). The Minted section stands first on step 4, under the intro, in place of "What
  Mint makes"; when a Mint gives Minted, the page is shown from its top, where a step opens (the
  step's first line at the top of the view; a narrow window's stacked rail above it is
  out of view) [D24-E34 (9)]. The kit notes in
  the panel are the only record of the setup this round. In order:
  1. The headline: a 16 px check mark in `ice` (`M5 12l5 5 9-10`, the rail's done mark)
     and "Refugium minted" (section title role; a title, not a selectable block); under it the
     line "Set <set id>, minted at block <h>." (body role; a selectable block), <h> the
     `height` of the Mint request that gave the shown card (the latest Mint that mr answered
     with a card, whose panel step 4 shows), kept with the card (a later Mint that mr refuses
     changes neither it nor `<D>` in item 3) [D24-E27] (walk-2 PR 3 review r1 I-2), with a
     comma every three digits (`mr_codec::tip::fmt_int`, as the Connected line's height).
  2. "Set id" `set_id`, "Card digest" `digest`, and "Card" with each of `strings` on its
     own line in IBM Plex Mono, as before (each value one selectable block, §5.5).
  3. "Who can spend, and when" (section title role), then step 1's lines for the preset
     ("Step 1's cards"), in their order, each followed by " (<the names of the seats it
     covers, joined by ', '>)", with `<D>` dated at the Mint's tip (`Dating::Live(Tip {
     height, time })` from that same request, item 1's) and `<W>` as on step 1:
     for `owner-heir` at tip 327,424 / 1,792,634,352, "You: any time (Owner)" and "Your
     heir: from block 1,260,000, estimated between 2043-08-26 and 2045-06-04 (Heir)". The lines cover, on `owner-heir`,
     @0 and then @1; on `2of3-heir`, @0 to @2 and then @3; on `3of5-2heirs`, @0 to @4, then
     @5, then @6 (each `-tr` form as its `wsh` form; the seat names of "Seat names"). The
     lines are one selectable block (body role; one list of one look, §5.5).
  4. "To do before the first deposit" (section title role), then one line per to-do, each
     its own selectable block with the outstanding mark (`M12 5a7 7 0 1 1 0 14a7 7 0 1 1
     0-14z`, 14 px, stroke `control-edge`, placed as an amber notice's icon) and its text in
     the body role, `text`, never amber, spoken with "To do: " before it. In order:
     - while the kept card is not saved: "Save the Refugium and its kit notes (Keep a copy, below): until you do, they exist only on this screen.";
     - for each of "Minted's seat lines", in mr's order: when it begins `seat <j>: letter
       <L> typed, not checked against a seed`, "<the row titles of the kits that hold <L>,
       joined by ', '>: check <seat j's name> (seed <L>) with your own seed, on your own
       offline computer. The command is in mr's text (Show details,
       below)." (but the line itself, verbatim, when this setup has no seat
       <j> or no kit of step 2 holds <L> [D24-E34 (7)]); otherwise the line itself, verbatim;
     - "Engrave the Refugium plate and each kit's plates (mr's text, under Show details below, lists them), and do every item under "closing checklist:" in that text."
     These replace the amber repeat of mr's seat lines and the text "This card and its kit
     notes exist only on this screen. Save them, print them or write them down before you
     close Refugium." (both draft 24's).
  5. Each panel line that begins `warning: `, in the panel's order, in amber with the warning
     icon, each its own selectable block (14 px, [D24-E33 (2)]), except mr's set-end line,
     a line that matches `^warning: (slot [0-9]+ ends|slots [0-9, -]+ end) at epoch [0-9,]+
     \(height [0-9,]+, estimated after the year 9999\)$` (`mr_codec::guard::set_end_warning`,
     `guard.rs` L2495-2560 at 922027fe: "warning: slot 0 ends at epoch 7,610 (height
     499,988,960, estimated after the year 9999)" with the example, "warning: slots 0-16 end at
     epoch 7,610 (…)" with the slot table `classic`, run 2026-10-22), which shows only in
     the panel. Directly under the last tip warning line, once, stands §4.1.1's note "The note
     under a tip warning" [D24-E35 (c)] (P-28).
  6. "Keep a copy" (section title role) and the text (body role; a note, not a selectable
     block): "The file holds the Refugium, every kit's notes and the public keys: no seed, no passphrase and no names (people appear as creator, heir1 …). A thief who also holds a seed can test passphrase guesses offline against its public keys: use a strong passphrase and never store it with this file. Whoever reads it can see every address and balance of this Refugium, so keep it as carefully as the kits. Each holder needs their own kit's part: in the file it starts at a line such as "kit heir1 (heir):", and lines further down that begin "kit heir1," are theirs too." Then two buttons: "Save as
     text file…" (writes the panel's lines, in the panel's order, as UTF-8, to a path the
     holder picks; the save dialog starts at `kit-notes-<set id>.txt` in the home
     directory, for example `kit-notes-c28a084c0fcb06a1.txt`, and asks before replacing a
     file) and "Print…", shown disabled this round with "Printing is not part of this
     version: save the text file and print it." (Slint has no print API and plan A11's
     print export is not built: PMD-3). After a save that wrote its file, the line "Saved
     to <path>." (the path written, as the dialog gave it) with the check mark in `ice`, a
     done notice (body role, `text`) and a selectable block; a later save replaces its
     path; it goes when the kept card leaves the screen or a Mint gives another card (a
     Mint that gives the same card keeps it, as it keeps the card's saved state).
  7. "Show details" (§4.1.1): open, the panel "What mr printed" (§4.1.1), its legend lines
     (§4.1.1 "Create's legend lines" [D24-E29]), then the placeholder legend (below).

  After the Minted section come, in order, the first-word checks, the node line, the
  working line and the job line, the consents and the Guided consent text, and "This Mint
  was refused" (below) [D24-E27] (walk-2 PR 3 review r1 I-3; PROVISIONAL owed-to-brian,
  P-24: the review fixed only the order before Minted; this keeps the same order under the
  Minted section). The close question counts a save, or a Minted card whose kit notes the open save file holds ([SL-E11], design/SPEC_gui_save_load_v0.md §SL-11), and also asks for unsaved Create work (T15, T16 of design/SPEC_gui_save_load_v0.md): closing Refugium with a Minted
  card not saved asks "Close Refugium Wallet? The Refugium is not saved anywhere." with "Close" and
  "Go back" (*default*).

  **Placeholder legend** [D24-E27] (W-30; PROVISIONAL owed-to-brian, P-15). Lines in the
  hint role, not selectable blocks (legend lines, §5.5). While the panel's text holds one of
  the words below as a whole word (not inside a longer run of capitals, digits and `_`),
  first "A word in capitals in mr's commands is a placeholder: put its value in its place
  before running the command." and then, in this order, each line one of whose words it
  holds:
  - "MR1_CARD: this Refugium plate's strings, as Refugium plate shows them (a plate of several strings in one pair of quotes)."
  - "NEW_CARD: a newer Refugium plate of this Refugium, once one reaches a holder."
  - "SEEDS, SEEDS_YOU_HOLD, THEIR_SEED, THEIR_OWN_SEED, THEIR_SEEDS: the seed words (or ms1
    plates) of whoever runs the command, typed only on their own offline computer, never on
    this one."
  - "THEIR_KIT_PLATES, THEIR_KIT_MK1_PLATES: the mk1 plates in their kit (its notes list
    them), or, before those plates are made, the key records of those seats, one quoted
    value each."
  - "EXECUTOR_KIT_PLATES, EXECUTOR_KIT_SEAT_CHECKS: the same, from the executor's kit, which
    keeps them for the heir."
  - "KEY_1, KEY_2 …: each seat's key record or mk1 plate, in seat order, one quoted value
    each."
  - "THEIR_KIT_SEAT_CHECKS: the `--seat-check` values their kit notes give, each with its
    flag."
  - "THEIR_KIT_SEAT_LINES: the lines of their kit notes that begin `seat key:`, or a file
    that holds just those lines."
  - "XPUB, FP, PATH: the extended public key, master fingerprint and path of a seat's key
    record, as mr's line around them says."
  - "LANGUAGE: the word list a kit's notes give for that plate's letter."
  - "HEIGHT, TIME: the chain tip's height and time when the command is run."
  - "LEAD: how far from the tip every lock must be when you receive, as `mr current` takes
    it (for example 2y or 30d)."
  (These are the capitalised placeholders of mr 922027fe's Minted text for every preset,
  heir card mode and slot table this round offers, run 2026-10-22; mr's text around each
  says the same. A word not listed has no line.)
- Code 0 with no card: cannot happen (`create` returns `None` only when the run fails
  before the mint, API spec §3.1); if it does, it is shown as code 2.
- Code 1: the refusal state of §4.1.1, led by a plain lead [D24-E26] (signet walk 2, W-25;
  PROVISIONAL owed-to-brian, P-14). The holder edits any step and mints again. Step 4
  shows, in order: one amber notice (warning icon, 14 px, a selectable block, [D24-E32
  (7)]) holding "mr refused to mint this Refugium." and, when one of mr's failure lines (§4.1.1,
  `mr: `) matches a row below (the first such line in the panel's order; each row reads the
  line after its `mr: `), a space and that row's lead; then the failure lines, verbatim, in
  amber (§4.1.1); then the code-1 reason line (hint role, under the failure lines, as
  today: Mint itself stays enabled, since the holder may press it again); then the
  result's warning lines (§4.1.1 "Warnings above the fold") [D24-E35 (a)] (PROVISIONAL
  owed-to-brian, P-25 to P-27); then "Show details" with the panel (§4.1.1). With a
  matching row, that reason line reads "Correct it
  at step <n>, then press Mint again." with that row's <n>, in place of §4.1.1's "mr
  refused: correct what its text names, then try again.", which stays otherwise. In a lead, <seat
  names> are "Seat names"' names of the seats the line numbers (`@<i>`, the typed
  numbering, which is the stored one for every preset this round) and <row title> is the
  row whose token the line names; a line naming a seat or token this setup does not have
  matches no row. Example: a record exported at another seat's path (run at mr 922027fe
  with the example's records swapped): "mr: seat @0: record 1 is at m/270028'/1'/1', not at
  this seat's path m/270028'/1'/0'; seat @1: record 2 is at m/270028'/1'/0', not at this
  seat's path m/270028'/1'/1'; see "If a seat's key is in doubt" in `mr --help`" gives the
  lead "mr refused to mint this Refugium. Owner, Heir: the key record is not at the seat's path.
  Export each again from its seed's hardware wallet, at the path step 3 shows for its seat,
  and paste it there." and "Correct it at step 3, then press Mint again."; at a tip of
  height 100 and time 1,790,985,704 the same Mint also prints mr's two tip warnings (step
  3's, "The path for each seat"), shown between that reason line and "Show details" (run
  at mr 922027fe, 2026-10-25) [D24-E35 (a)]. (The
  no-key refusal, `crates/mr-cli/src/create.rs:1330`, is step 3's path line, not a Mint
  error: Mint is disabled until every seat has a record. mr's sibling refusal cannot come
  from a Mint, which waits for the other-cards tick and sends it, D24-E24.)

  | The failure line, after `mr: ` (mr-codec 922027fe) | Lead | n |
  |---|---|---|
  | begins `seat @` and contains `, not at this seat's path ` (`app/create.rs` L1091: one clause "seat @<i>: <record or plate> is at <path>, not at this seat's path <path>" per seat, joined by "; "; run: also when one record is given for two seats, "… it is the same key as typed @0's: one key fills one seat …") | "<the seats of every clause that begins `seat @<i>: `, in mr's order, joined by ', '>: the key record is not at the seat's path. Export each again from its seed's hardware wallet, at the path step 3 shows for its seat, and paste it there." | 3 |
  | begins `seats @<a> and @<b>: equal master fingerprints need one letter, not <L1> and <L2>` (`seating.rs` L5781) | "The key records for <seat a> and <seat b> come from one seed (they have the same master fingerprint), but step 2 gives the two seats different seeds, <L1> and <L2>. Paste each seat's key record from the hardware wallet that holds that seat's own seed. If one seed is meant to fill both seats, choose it for both at step 2 (Advanced)." | 3 |
  | begins `seat @<a> and seat @<b> are two different seeds with letter <L>` (`error.rs` L2479) | "<seat a> and <seat b> both have seed <L> at step 2, but their key records come from two different seeds. Choose another seed for one of them at step 2." | 2 |
  | begins `seats @<a> and @<b> hold one seed` and contains `--same-seed` (`error.rs` L1808) | "One seed fills <seat a> and <seat b>, which sign together, so the quorum is weaker than it looks. Choose another seed for one of them at step 2, or, in Advanced, tick `--same-seed` above to accept it." | 2 |
  | begins `role <token> lists seed <L>, which no seat of this card uses` (`error.rs` L2775; step 2's gate stops it before a Mint, D24-E23, so this row is a fallback) | "<row title> (<token>)'s kit lists seed <L>, but no seat uses seed <L>. Choose seed <L> for a seat at step 2, or untick it." | 2 |

  (Each row's line was run at mr 922027fe with the example's or the `2of3-heir` test
  records, 2026-10-22: rows 1 to 4 are reachable from a Mint, rows 2 and 4 with one seed's
  records on two seats, row 3 in Advanced with one letter on two seats.)
- Code 2: §4.1.1 (the usage text, then the result's warning lines [D24-E35 (a)], then
  "Show details" with the panel).
- A change to step 1 (its preset or its slot table, Advanced to Guided changing either
  included) clears a code 1 or code 2 result shown before Minted: its lead, failure lines
  (or usage text), reason line, warning lines and "Show details" go, as every change to
  steps 1 to 3 clears a Minted card and "This Mint was refused" [D24-E35 (b)] (Brian
  2026-10-23). A change to step 2 or step 3 keeps it (the holder corrects there what it
  names); the next Mint replaces it with its own result or job text.
- On a Minted card, a Mint pressed again that mr refuses (code 1, code 2, or a
  result shown as code 2) keeps the earlier card: its "Set id", "Card digest",
  "Card", panel, step 5 and "Save as text file…" stay as they were, as do the headline
  and set line, "Who can spend, and when", the to-do list, "Keep a copy" and "Saved to"
  (walk-2 PR 3 review r1 I-2), and §4.1.1's
  refusal state shows below the Minted section, after the first-word checks and the
  consents, as its own part headed "This Mint was refused" (its lead [D24-E26], failure
  lines and code-1 reason line first, then its warning lines [D24-E35 (a)], then its own
  "Show details" with that `Outcome`'s panel, §4.1.1) (walk-2 PR 3 review r1 I-4),
  not in the card's place. "Save as text file…" writes the kept card's panel lines,
  never the refusal's, and closing asks the close question unless the kept card was
  saved [D24-E2].

`create` has no side effect (API spec MD-5), so Mint can be pressed again: the same
inputs give the same card (mr's kit notes say "`mr create` is deterministic").

**What step 5 shows** [D24-E28] (signet walk 2, W-41; PROVISIONAL owed-to-brian, P-17).
Step 5 reads the Minted card's stdout: "the plate lines" are its lines from the first line
that begins `kit ` up to, not including, the line `closing checklist:`
(`crates/mr-cli/src/create.rs:5017`); "the checklist" is the `closing checklist:` line and
the indented lines after it. After its intro, in order (and, under the kit cards, mr's card
check with its tick, design/SPEC_create_6_9.md C9-3 item 7):

1. "Plates to engrave: <total>" (body role; a selectable block, it holds this setup's
   result), <total> the sum of the kit cards' plate counts (item 2) and <e> of mr's plate
   line `<k> kit mk1 plates + <e> extra plates` (each noun singular when its number is 1:
   `Kits::total_line` and `n_of`, `crates/mr-codec/src/kits.rs` L1601-1607, L1708-1714).
   Not shown when any kit is drawn as a plain "Kit" card or that line is missing.
2. One card per kit, in mr's order. **Reading a kit**: a kit starts at a plate line `kit
   <token> (<role>):`, `<role>` one of `creator`, `co-signer`, `heir` or `helper`
   (`crates/mr-codec/src/app/create/kitrun.rs` L273), and holds that line and every plate
   line after it that begins with two spaces, up to the first that does not. Of its lines,
   step 5 reads `  ms1 plates: none` or `  ms1 plates: seed <L>[, seed <L>…]` (L275-282),
   `  mk1 plates: none`, `  mk1 plates: seat @<j>` or `  mk1 plates: seats @<j>[, @<j>…]`
   (L296-308), `  sealed in a tamper-evident bag: …` (the kit is sealed, L340) and `  card:
   none (the card and the mk1 plates are with executor <token>)` (the kit holds no card,
   L354). A later plate line also belongs to a kit when it begins `kit <token>, ` or `kit
   <token>: ` (`kits.rs` L2051-2150, for example "kit creator, ms1 plate of seed B: engrave
   letter B as a plain label next to this ms1 plate"), or begins `kit mk1 plate for seat `
   and ends with `(kit <token>)` or `(kits <token>, <token>…: one plate each)` naming the
   kit's token (`kitrun.rs` L436-444; such a line belongs to every kit it names).
   **A kit card** (the concept's: `panel` ground, 1 px `line` border, radius 16 px, padding
   20 px, 14 px between its parts) holds, top to bottom:
   - the title "<row title>'s kit" (card title role), for the row whose token is the kit's,
     and, at the right end of its line, "<n> plates", or "1 plate" when <n> is 1 (hint role;
     <n> below);
   - the role line (hint role): "<role> · <token> in mr's text", <role> Creator, Co-signer,
     Heir or Executor (mr's `helper`);
   - the plate tiles, in a row that wraps, 8 px apart: a card tile unless the kit holds no
     card, one seed tile per seed in mr's order, one key tile per seat in mr's order. A tile
     is 58 × 72 px, radius 6 px, its ground a gradient at 135° (card `#E3EEF8` to `#9FB3C8`,
     seed `#F3E2C6` to `#C9A46A`, key `#D4E9F7` to `#7FA9C9`, §5.3's silver, brass and
     blue), with its kind at its top, "MR1", "MS1" or "MK1" (Plex Mono 12 px, letter
     spacing 0.96 px), and its mark at its bottom (Cinzel 700, 20 px): "◊" (U+25CA) on the card [D24-E34 (2)],
     the seed's letter on a seed tile, and on a key tile the letter of the seed step 2 chose
     for that seat; both texts `#1D2A3C` (5.8:1 or more on every gradient's darker end;
     the concept's `#3A4A60` kind text is 3.6:1 there). Tiles are not focusable;
   - in a sealed kit, the card tile and the key tiles stand together inside a 2 px `heir`
     outline (radius 10 px, 6 px from the tiles: the bag), under the tag "SEALED" (Plex Sans [D24-E34 (8)], 12 px,
     weight 600, letter spacing 0.72 px, `heir`). The outline is solid: Slint 1.18.1
     draws no dashed stroke (neither `Rectangle`'s border nor `Path`'s stroke takes a dash,
     `i-slint-compiler` 1.18.1 `builtin_elements.rs` L515-572, L3039-3057), so §5.3's dashed
     outline is drawn solid and the tag carries the meaning (§5.1). The bag stands first in
     the row of tiles and the kit's seed tiles after it, in mr's order, their tops level
     with the tops of the tiles in the bag [D24-E34 (3)];
   - in a kit that holds no card, the line (hint role) "The Refugium plate and this heir's key plates are in <the Executor row's title>'s kit." (the row whose token mr's `card:
     none` line names);
   - in a kit that holds no card, on Build my own, when the row whose token mr's `card: none`
     line names has more than one kit, the line (hint role) "The Refugium plate and this heir's key plates are in <the Executor row's title>'s kit (Executor)." in its place;
   - the count line (hint role): "<n> plates: " ("1 plate: " when <n> is 1) and then,
     joined by "; ", "the card" (when the kit holds it), "seed plate <L>" or "seed plates
     <L>, <L>…", and "key plate for <seat name>" or "key plates for <seat name>, <seat
     name>…" (leaving out a kind it has none of), <n> the number of its tiles: with the
     example, "3 plates: the card; seed plate B; key plate for Heir" (`creator`'s kit) and
     "3 plates: the card; seed plate P; key plate for Owner" (`heir1`'s, sealed); with an
     executor-mode heir, "1 plate: seed plate P" (that heir's kit);
   - "Show this kit's notes" (§4.1.1's disclosure): open, the kit's lines, verbatim, then
     the later plate lines that belong to it, in mr's order, as one selectable block (value
     role, Plex Mono 14 px, [D24-E32 (14)]).
   The card is spoken as its title, with the role line, the bag's tag or the no-card line
   and the count line as its description; its title and the plate count beside it, role
   line, tag, no-card line, tiles and count line are not selectable blocks (a summary
   drawn from mr's lines, which its notes hold one press away). The card is a group
   (accessible role `groupbox`), no Tab stop itself; its description joins its parts by
   line breaks (`\n`), and a plain "Kit" card (below) has none [D24-E34 (4)]. A kit whose lines do not read so (the header's token is no row's, or it lacks an
   `ms1 plates:` or `mk1 plates:` line of these forms) is drawn as a plain card titled "Kit"
   holding its lines and the later lines that name its token, verbatim, as one block, with
   no tiles. Cards per row: the width they are given, plus 16 px, divided by 266 px and
   rounded down, at least 1 and at most 3 (the concept's `minmax(250px, 1fr)` and 16 px
   gap); the cards of a row share that width with 16 px between them; rows are 16 px apart.
   (With the example, mr's plate lines give 2 cards and "2 kit mk1 plates + 0 extra plates":
   "Plates to engrave: 6". Run at mr 922027fe, 2026-10-22, every heir card mode and the
   `2of3-heir` preset read so: an executor-mode heir's kit has `card: none (…)` and `mk1
   plates: none`, its executor's kit `ms1 plates: none` and `mk1 plates: seats @0, @1`.)
3. Each `kit mk1 plate for seat @j: …` line carries the `mk encode` command that makes that
   plate (`crates/mr-cli/src/create/kitrun.rs:441`), now in the notes of each kit it names;
   this round Refugium does not make mk1 strings, and the step says, under the cards, "Make
   each mk1 plate's strings with the `mk encode` command shown, on the offline computer."
   (*pending* MD23-4; not a selectable block, [D24-E32 (11)]).
4. "Before the first deposit, every item of the closing checklist must be done." (body
   role; not a selectable block) and "Show the closing checklist" (§4.1.1's disclosure):
   open, the checklist, verbatim, as one selectable block (value role).
5. While some plate line belongs to no kit card, "Show mr's other plate lines" (§4.1.1's
   disclosure): open, those lines, verbatim, in mr's order, as one selectable block (value
   role); with the example they are "2 kit mk1 plates + 0 extra plates", "never store an mk1
   plate with its own seed's ms1 plate …", "if this set replaces another …", the spending
   costs and "the policy has 2 keys".
6. Last, the note (hint role; not a selectable block) "Create ends here in this version:
   engraving, the closing sitting, signer registration and the first address are not part of
   it.", then, after a save, "Saved to <path>." as on step 4.

No line mr printed is reworded; "Kept at" of §8 step 5 is not shown this round.

**Gating this round.** Step 2 opens after step 1, step 3 after step 2 (step 2's gate
[D24-E23]); step 4's Mint is enabled when no job runs (§4.2.1), the other-cards tick is
ticked [D24-E24] (the tick is shown only while the other-cards question is asked (DS-14: a seed is Brought or the phone wallet is brought) and no offline approval or Minted card holds its answer (the tick is ticked) (walk-create F13, Brian 2026-12-11)), every first-word check is ticked [D24-E25], every seat has a key record
and the node is Synced; otherwise it is disabled with the first that applies of: while a
job runs, that job's line; "Mint waits for your answer about other cards (step 3)."
[D24-E24]; "Mint waits until you tick each seed's first-word check." [D24-E25]; "Mint
waits for a key record for every seat and a synced node (Node: <state>)." (Each consent
tick takes Mint's gate, so it waits likewise.) Step 3's path line ("The path for each seat") also waits for
a Synced node; step 5 opens when step 4 is Minted. Engrave (step 6) opens once step 5's
card check is ticked: mr's card-check line (errata E101) says "before engraving", so step 5
shows it with mr's role table and a tick (design/SPEC_create_6_9.md C9-3 item 7; the
recommended option of re-review 2026-11-26 I1, owed to Brian's ruling). Step 3 needs no engraver
CHIPID or revision id and opens no seed sitting, since no seed is made by the creator
in Refugium (§8.1's step 3 and step 4 gates speak of creator-made seeds, of which
there are none) (*pending* MD23-3). Any change after Minted returns the wizard to step
4 and clears the card from the screen (Refugium engraved no plate, so
`plates_to_destroy` has nothing to list). Unticking a consent, or Advanced to Guided
dropping a ticked one, is not such a change: the card, step 5 and the key fields
stay, and "Save as text file…" (step 4's and step 5's [D24-E28]) is disabled with "Tick the consent again to save this Refugium." (in Guided, which shows no consent tick: "Switch to Advanced and tick the consent again to save this Refugium." [D24-E12]) while any consent the card was minted
under is unticked; ticking it again enables Save and runs no Mint job [D24-E3]. The
other-cards tick and the first-word checks are not such a change either, and leave Save
as it is [D24-E24, D24-E25]. A Minted card stays on screen through every
node state change (a Connect, or Node not reachable, §12.1 row E18): only a change to
steps 1 to 3 clears it.

**Key fields after a change.** A change to step 1 (preset or slot table) clears every
key field of step 3. A change to step 2 that changes a seat's letter clears that
seat's key field: choosing another seed for it, or unticking its letter in the last kit
that held it, an Executor role's untick included (it then has none) [D24-E23]. A change
to step 2 that adds or removes a participant clears every key field. Any other step 2
change (a name, a role, an heir's card mode, a tick that changes no seat's letter) keeps
them; so does the other-cards answer, now at step 3 [D24-E24]. Each cleared field shows "Cleared: the Refugium changed. Paste this seat's key record again, exported at the path shown." Mint then waits, as for any seat
without a record. (Every seat's path is `m/270028'/1'/<j>'` by seat index, whatever
the preset or seat map, so mr cannot tell a record left from another setup: run in
review r4, a `2of3-heir` record at @1 kept after a switch to `owner-heir` minted an
heir seat holding the creator's key.)

**Journey decisions** (a divergence a holder may reasonably take, its class, and what
happens):

| At | The holder… | Class | What happens |
|---|---|---|---|
| 3 | pastes seed words or an ms1 string into a key field | refusal | §4.6.1 "No other field takes a seed": the field refuses and clears, with that rule's text |
| 3 | pastes an mk1 plate instead of a record | default | Accepted: `--keys` takes "mk1 plates (in groups or not, as `mk encode` prints them …) or `[fingerprint/path]xpub` records" (`crates/mr-cli/src/seat.rs:77-80`) |
| 3 | gives a record exported at another seat's path or network | refusal | mr's refusal (code 1) with the `--keys` legend |
| 3 | changes the preset or a seat's letter after pasting records | default | the affected key fields clear with the text of "Key fields after a change"; mr cannot tell a stale record at the same path |
| 3 | pastes a `Vpub`/`zpub`-form key (a wallet's default multisig export) | refusal | "A key in another wallet's form", above; no call is made |
| 4 | reads the `--seeds` lines of the Minted kit notes | documentation | the Minted `--seeds` legend (§4.1.1): each holder runs that check with their own seed, offline, before the first deposit; Refugium did not run it |
| 4 | presses Mint while the node is not Synced | refusal | Mint is disabled with the text above |
| 4 | presses Mint while a Restore run (hours, §12.1 step 6) is in progress | refusal | Mint is disabled with the run's line (§4.2.1 "One Core job at a time") until it ends |
| 4 | presses Mint twice | not our concern | the same card again |
| 4 | closes Refugium after Minted, nothing saved | warning | the close question above |
| 2 | types a name with a comma, colon, `#`, `=` or space | not our concern | the name never reaches mr (tokens) |
| 2 | ticks a letter that is not their seed's block (their initial, or "A") | warning | mr cannot check it and mints a card whose seat map and kit notes name the wrong letter; step 2's letter help and table, step 4's first-word checks (D24-E25) and Minted's to-do for each seat, made from mr's "typed, not checked against a seed" lines (D24-E27); the check each holder runs with their own seed before the first deposit refuses the card (run, "Step 2's page") [D24-E23] |
| 2 | ticks a letter in a kit that no seat uses (a seed meant for another setup) | refusal | step 2's gate: "Seed <L> in <row title>'s kit fills no seat: choose it for a seat, or untick it." (mr would refuse it at Mint) [D24-E23] |
| 2 | adds a person and ticks no seed for them | refusal | step 2's gate: "Tick the seeds <row title> keeps, or remove them." (mr would refuse the role at step 3) [D24-E23] |
| 2 | unticks a letter that seats use, after pasting their records | default | those seats have no seed, their key fields clear, and step 2 shows the cleared-keys notice; step 3 cannot be opened until step 2's gate passes again, and then the rail shows it as needing attention while those fields show the Cleared text [D24-E23, D24-E21] |
| 2 | removes the first row (Creator) and adds no other | refusal | step 2's gate: "Add a participant first." [D24-E23] |
| 2 | removes the Creator row and adds others, or gives a second row the Creator role | refusal | step 2's gate: "Make one person the Creator: the one making this Refugium, who keeps a seed of it." or "Only one person can be the Creator: pick another role for <row title>." (mr would refuse either at Mint, after every key is collected) [D24-E23] |
| 2 | removes a person whose kit alone held a seat's seed | default | that seat has no seed again and every key field clears (a removal); step 2's gate: "Choose the seed for <seat name>." [D24-E23] |
| 2 | ticks, for an heir, the owner's seed beside their own, or enough key holders' seeds to spend together | refusal | step 2's gate: "An heir cannot keep seeds that spend at any time: …" (mr would refuse it at Mint, after every key is collected) [D24-E23] |
| 2 to 5 | presses "Back to …" or a rail step | default | that step opens; every entry is kept, as the rail's note says [D24-E21] |
| 3 | has an earlier Refugium card on these paths | documentation | "Other Refugium cards" says this version cannot mint this card then; the holder decides the tick, mr cannot check it [D24-E24] |
| 4 | ticks a first-word check without asking the seed's holder | not our concern | Refugium cannot see seeds; the holder's own check before the first deposit still refuses a wrong letter [D24-E25] |
| 4 | runs a command from the Minted text as printed, placeholders and all | refusal | mr refuses it and names the placeholder (`mr verify MR1_CARD --network signet --digest 7cd98b1f15bf0b1b`: exit 1, "mr: `MR1_CARD` is a placeholder from `mr`'s printed text: put the card's mr1 strings (a chunked card's strings in one pair of quotes) there", run at 922027fe); the placeholder legend under "Show details" says what each stands for [D24-E27] |
| 4 | saves the file to a synced or shared folder | documentation | "Keep a copy" says the file shows every address and balance of the setup and is kept as carefully as the kits [D24-E27] |
| 4 | presses Mint again after a refusal, changing nothing | not our concern | mr refuses again with the same lines (`create` is deterministic); the lead still names the step to correct [D24-E26] |
| 4 | sees "Card minted" and stops there | warning | the to-do list names saving, each holder's check and engraving; the close question asks while the card is not saved [D24-E27] |
| 5 | asks what one person gets | default | that person's kit card: its plates as tiles and a count line, its notes one press away [D24-E28] |

**Preset multi-role rows**

These supersede the sentences they name.

Multi-role rows of the Preset entry are specified in design/SPEC_preset_multi_role.md.
That file wins where it differs from this section; its rules and texts are carried here
so that every Create text is read from this spec.

- **PE-1** The step table's "`role` = one value per participant" becomes one `role` value
  per ticked role, in row order (Creator, Co-signer, Heir, Executor within a row), every
  value under the row's one token; an Executor value is `<token>=helper`.
- **PE-2** A Preset row shows "Roles" and four checkboxes, Creator, Co-signer, Heir and
  Executor, for "Role" and the role pills; one tick set per ticked seat-holding role
  (Creator, Co-signer, Heir), in that order, for the one "Seeds this person keeps" set; and
  the instruction reads PT-6 for "Pick their role and type their name."
- **PE-3** Unticking any role unticks every letter of its set, one by one, each with an
  untick's effects; this replaces "A row that takes the Executor role loses its ticks" and
  "an Executor role's untick included".
- **PE-4** D24-E33 (8) reads "a row with Executor no longer ticked (it unticked it, or was
  removed)" and "if that row ticks Executor again".
- **PE-5** Step 2's gate has nine items in the order: no row, no role, no Creator, a second
  Creator, the Creator's other role, seeds, seat, letter, heir. Items 6 and 8 are per role,
  and the heir item judges the letters of all of a row's sets.
- **PE-6** Item 4 of "What Mint makes" reads AT-ITEM4, `<k>` the number of `role` values
  (for "the number of step 2's rows").
- **PE-7** A row holds one number per ticked role, and its token is its first role's (for
  "a row's number is fixed when it takes its role").

```text PT-1
This Refugium has no keys for co-signers.
```

```text PT-2
Seed <L> is already in <row title>'s kit (<Role>): each role keeps its own seed.
```

```text PT-3
Seeds this person keeps as <Role>
```

```text PT-4
Tick the seeds <row title> keeps as <Role>, or untick <Role>.
```

```text PT-5
Seed <L> in <row title>'s kit (<Role>) fills no seat: choose it for a seat, or untick it.
```

```text PT-6
Add each person who keeps a seed, starting with yourself. Tick their roles and type their name.
```

```text AT-ITEM4
Mint makes one Refugium (mr1) and the kit notes of each person at step 2, one kit per role: <k> kits.
```

```text PM13-A16
Only one person can be the Creator: untick Creator for <row title>.
```

### 8.4 mr's texts and rules the wizard cites, re-baselined to mr master 94757414

The GUI's fixtures and this spec cited mr at a63892c. At 94757414 (crates identical to
f8f8b786), each of the following was found again; "unchanged" means the text is
byte-identical to the one the GUI's fixtures hold (`crates/refugium-view/src/fixtures/wizard.rs`).

| Item | At 94757414 | Result |
|---|---|---|
| The six template presets, their templates and descriptions | `crates/mr-cli/src/create.rs:458-489` (`TEMPLATE_PRESETS`) | unchanged |
| The preset privacy note | `crates/mr-cli/src/create.rs:1663` (`PRESET_PRIVACY`) | unchanged |
| The `3of5-2heirs` heir-1 note | `crates/mr-cli/src/create.rs:1669` | unchanged |
| The to-deadline alternative ("use a to-deadline row") | `crates/mr-codec/src/current.rs:536-538` | unchanged |
| The slot-table presets `none` and `classic` | `crates/mr-cli/src/create.rs:188-190` | unchanged |
| The 12-word rule (D15's override; mr's flag is `--accept-12-word N`) | `crates/mr-cli/src/create/seedrun.rs:22` | unchanged |
| The kit notes' consent lines ("slot s: a hand-out needs …") | `crates/mr-codec/src/kits.rs:4519`, `4521`, `4524` | unchanged |
| The guard sweep's "checked to epoch c" | `crates/mr-codec/src/kits.rs:4548`, `crates/mr-codec/src/guard.rs:1068` | unchanged |
| The seat-check line of the kit notes | `crates/mr-codec/src/kits.rs:3874` | in use (restore reads it, §12.1) |
| mk1 plates: `mk encode … --policy-id-stub <stub>` lines, not `--from-md1` | `crates/mr-cli/src/create/kitrun.rs:441`, `crates/mr-codec/src/plates.rs:1073` | **changed**: §4.6.1 updated |
| The flags §8 names: `--reorder-slot`, `--lockup-slot`, `--lockup-no-window`, `--open-slot`, `--check-all-epochs`, `--same-seed`, `--accept-12-word`, `--min-lead`, `--sibling`, `--sibling-keys`, `--bundle-card`, `--seat-lines`, `--digest` | `CreateArgs`, `VerifyArgs`, `GuardArgs` at 94757414 | each present |
| The card digest line of the kit notes | `crates/mr-codec/src/kits.rs:3806` | in use (restore reads it, §12.1) |

## 9. Heir privacy (ruling 2026-10-04) [A2-I1]

Anyone who can recover alone can see every coin, since each address commits to every
key, and loose mk1 plates plus a guessable preset template would let an heir find every
address. So the choice is when an heir gets what reveals the set. Per heir:

- **Sealed** (default): a tamper-evident bag in the heir's kit holds what reveals the
  set (the card, the kit's mk1 plates and the re-mint sheet); the heir's ms1 plate and
  notes stay outside. The heir can recover alone; opening the bag early leaves a
  trace. The heir checks their seed against the "seat key:" lines on their kit
  sheet (for a passphrase seed, by comparing the xpub their signer shows at the line's
  origin path) [A6-M3, B6-N1]. A bag does not stop an offline passphrase test, so for a
  passphrase seed the bag and the seat-key lines are stored apart from that ms1 plate.
- **Executor holds:** the heir's kit holds their ms1 plate and a note naming the
  executor. The executor is mr1's **helper** role: the card and one mk1 plate per
  seat, no seed. The executor can see every coin.
- **Open:** the kit as mr1's one kit rule makes it.

Exact kit contents are the mr1 spec's (§5c "Heir card modes", being folded by the spec
thread) and come from `build_kits`; this section only names the modes. A cryptographic
split of the card (K-of-N shares) is a possible v0.2 item.

## 10. Secrets and safety

### 10.1 Secret handling [B-C3, B2-I7]

Secrets are seeds, BIP-39 passphrases, the hot child's words and ms1 plate strings.
Cold ones exist only on signers, plates and in sittings; the online app holds only
the hot seed (§4.6). The rules below apply to both, except where a rule names the sitting.

- Secrets live in zeroizing, memory-locked buffers. Core dumps and crash reporting are
  disabled while any secret is held.
- Secret screens exclude the window from capture (Windows display affinity; on macOS
  the app asks the OS to exclude it, sharing type none, which some capture tools
  ignore). Linux cannot. The screen says what holds on this system [P-E8].
- Secret text fields are a custom widget that keeps its text in a zeroizing,
  memory-locked buffer, since stock text inputs do not wipe [P-E8]. The widget itself
  implements the rules below: the opt-in accessibility exposure, masking, and no
  spellcheck, autocomplete or IME learning [R17-M7]. The profile passphrase and the RPC
  password (§4.2, §10.3) use the same widget, though they are not secrets in the sense
  above (framework addendum P-12, O-11) [C2-I7]. This holds from A5b; until then v0's password fields are masked stock fields (design/SPEC_gui_save_load_v0.md §SL-2).
- Residual: the framework's key events and the words a screen displays pass through
  strings the app cannot wipe. Single keystrokes and single displayed words may survive
  in freed memory until it is reused. No full secret is ever assembled outside the
  locked buffer. Core dumps stay off while a secret is held (framework addendum P-13,
  accepted by Brian's decision, 2026-10-05 10:35Z; O-11 closed).
- Freed heap: mr-gui's global allocator zeroes every block it frees and moves every
  reallocation, so a copy that Rust code in mr-gui makes and frees (the app, zxcvbn,
  serde_json, Slint's Rust side) does not stay in freed memory. It does not wipe live
  buffers, the stack, or memory that C or C++ libraries, the graphics driver or the OS
  allocate outside it.
- By default a secret field is exposed without its value (its role and a label such as
  "Passphrase, hidden"), so a screen-reader user can find it. Its value, and its length,
  are exposed only after the user turns that on for the screen, with a warning that
  other programs can read it (framework addendum P-14, O-11, as amended by UI brainstorm
  ruling 2026-10-05 09:20Z, item 4: no length in the default label) [F2-I3, R41-N8]. A
  secret display (words or an ms1 string shown, not typed: the hot child's words, a seed
  loaded from its plate, §4.6.6) follows the same rule: its role and a label such as "Word 3,
  hidden" by default, and the word count and the words only after the opt-in (UI
  brainstorm ruling 2026-10-05 09:30Z, item 2) [R41-M1, RC28-M5].
- Secret fields disable spellcheck, autocomplete and IME learning; passphrase fields
  are masked.
- Camera frames (when camera read-back arrives) are never written to disk and are
  dropped after decoding.
- **Network check, not a claim**: a sitting refuses to run while the network is up, as
  §4.6.2 defines it. The online app shows the hot seed's words only on an
  explicit "show my spending wallet's words" screen, which warns that this computer
  is online.
- **Residual trust** [B8-C1, B9-I1, B9-I2, A10-I2, A10-M9]: every sitting trusts the
  Refugium Sitting image, which is why §4.6.2 says how to obtain and check it, why it
  runs on a separate computer (D17), why plans cross on new or controller-protected
  sticks, and why mostly recomputed codes and fixed picks come back. Four typed returns
  are not recomputed on entry and remain a channel out of a bad image: a holder's key
  record from a sitting (about 256 bits), a passphrase seed's plate code, the
  engraver's CHIPID and revision id, the CHIPID checked at plan entry against the
  SeedHammer's own display and at mint by the image-check code (§4.6.2) [B11-M1, B12-M1,
  R23-M2], and the revision id typed after each image check compared with the registered
  one (§4.4, row C3) [owner I1], and the engraver's `KEY_INVALID` value and dump hash
  (about 65 bits: the 64-bit dump hash and one bit of `KEY_INVALID`, entered at
  provisioning's closing check, a holder's closing report included, and afterwards
  only compared with the registered ones) [R37-M4, R38-N1]. **A bad image can also
  re-key the engraver** (§4.4): that firmware then sees every seed typed into it, can
  keep them in its flash or its OTP and can show a matching digest while engraving a
  swapped string. So an engraver that has taken seeds is kept at least as carefully as
  an ms1 plate; a provisioned one is kept so until an image check from a later,
  independently obtained release passes on it, while a condemned or Retired one has no
  such exit and is kept so until its whole control board is destroyed (§4.4) (UI
  brainstorm rulings 2026-10-05 07:10Z and 08:35Z) [R36-I2]. The closing sitting
  runs in the same image and does not catch a bad one; step 7's plate spot-check, typed
  into the online app, is what catches a swapped public plate [B11-I1, B12-I1]. It reads
  a few random characters per plate, so it catches a substituted string but only rarely
  a few altered characters, and it does not read a plate's QR; a mismatch that survives
  a full typed plate condemns the engraver (step 7) [B14-N2]. An ms1 plate is checked
  outside the image only by the Advanced SeedQR check, which reads its QR, not its
  string; in Guided, an ms1 plate rests on the image and the engraver [B13-M3].

  A rogue key found by a later release on an engraver that never left custody
  implicates the earlier release (§4.4) [B12-I2]. The engraver is never kept where
  one of the set's ms1 plates is kept [B13-N4]. The residual is largest when the
  stick is written on the online computer.
- A secret leaves a sitting only by: the engraver, and the user loading a seed onto a
  signer. On the fallback computer the hot words may also cross by typing from a second
  computer, or by paper destroyed after use (§4.6.4) [B3-I9]. The hot seed leaves the
  online app only by that words screen. Never the clipboard, a file, a print or a
  screenshot; what a sitting gives back is public and typed by the user (§4.6.2).

### 10.2 Guardrails [A-I8]

- Every mr guardrail is shown with mr's text. A member is **open** when one of its
  paths opens within the short-delay threshold of the tip while slot 0's does not, or
  earlier than slot 0's by more than the threshold. Handing out its address needs an
  explicit confirmation in Advanced, showing which keys can spend and when. A clamped
  lock needs its own confirmation.
- Refusals with no override in mr have none here: an heir kit that spends today, a hot
  letter on a cold seat, a repeated placeholder, among others.
- Amounts and dates are never invented: without a usable node the app shows §4.2's
  states instead.
- Far dates (§8.3 "A far heir date"; SPEC_w14s2_s4_create S4-5, S4-6 Warning E): the app suggests and warns, it never
  refuses. No text says that a new kind of address will come, or when.
- Keys and addresses (FIX_pq_protect_v0_1): the `-tr` presets stay in Advanced only and no text recommends one; a
  Receive page never offers an address that already received; a key record is asked for only at the seat's own path.
  A kit and a public key are private: no text asks the holder to show or send one to anybody outside the wallet.

### 10.3 Local state [B-C3, B-I12, B2-I8, B2-M11]

- Everything the app stores (draft setups, names, "Kept at", RPC credentials, node,
  registration and index records) is kept in save files the holder names, each encrypted under a password the holder types (Argon2id, then an AEAD). The save dialog starts in the application-data folder and the holder may choose another; a folder that looks synced is warned (§SL-12). On macOS each save marks the save file excluded from Time Machine (Apple's `kCFURLIsExcludedFromBackupKey`, set on every save; a failure is ignored). Windows and Linux have no per-file mark: a backup tool there may keep old copies of the save file, which hold only what the password protects. (§SL-18 item 8) Each format version fixes its KDF parameters; a weak password is warned, never refused; the plan sets the auto-lock timeout (A5b).
- Save files (v0) are specified in design/SPEC_gui_save_load_v0.md.
- The password screen says (v0's dialog shows T3 of design/SPEC_gui_save_load_v0.md §SL-4): "Forgetting this password loses names, places and
  records here, never funds: your plates restore every setup. Your spending wallet comes
  back from seed <L>, unless this computer was lost or compromised, in which case
  Refugium helps you sweep it instead." [B3-M6, B5-I10]
- **Cold seeds are never stored** by the app or a sitting. Between sittings a signing
  seed lives on its signer and its plate; any other seed (an heir's) only on its plate
  (§4.6.3 items 6 and 8; Seed Vault off by default) [B4-N3, A6-I1]. The hot seed is the one secret in the profile file. Because
  that file sits on an online computer, the hot wallet holds small amounts only (§7's
  ceiling).
- **Crashes and logging** (framework addendum P-16, the owner's copy, with the owner's
  edits of UI brainstorm rulings 2026-10-05 09:20Z, item 5, and 09:30Z, item 1) [C2-I10, R3-I3, R4-M6, R5-M1,
  R6-M3, R7-N3, R41-M5, R41-N1]. No log file is written. Diagnostics go to the terminal
  only, on request, with wallet data redacted. A crash shows: "Refugium stopped
  unexpectedly." with the version and the source location, and nothing else but the
  documented hints: it never says what did or did not happen. If Refugium fails to start, it says: "Refugium could
  not start on this computer." with the same details, and on Linux points to running
  `mr-gui --diagnostic` from a terminal (and to the missing-library guidance when that
  was the cause). On Linux and Windows, a crash within a few seconds of the first
  frame, when hardware graphics were in use, adds: "Try starting it with
  --software-render." It is never added to a start failure, since simple graphics were
  already tried. On the next start, when the profile or the sitting drive shows work in
  progress, Refugium says what to check: after a send, look up the transaction on the
  node before sending again; in a sitting, follow the resume rules (§4.6.3, §4.6.5) and
  the wipe rule (§4.4), and treat a plate not shown as "engraving completed" as §8 step
  6, §8.2 and §4.6.3 "Resume" direct. The SeedHammer engraves on its own USB-PD supply,
  disconnected from both computers (§4.4 "Each cycle"), so a crash can interrupt a
  payload write, never an engraving (a claim about the device, to be verified in the
  plan's R2 rehearsal; if R2 finds otherwise, "or an engraving" goes back into the
  closing sentence below; UI brainstorm ruling 2026-10-05 09:30Z, item 1) [RC28-M3].
  The next-start
  guidance after a send depends on the plan's pending-broadcast record (framework
  addendum P-21, plan lane A and U2): without it, the app cannot know a send was in
  flight [R4-M6]. No crash text claims "nothing was sent" or "plates are unaffected":
  both are false after a broadcast, or during a payload write [R41-M5].
- **Residual writes** (framework addendum P-16, the owner's copy, with the owner's edit
  of UI brainstorm ruling 2026-10-05 09:20Z, item 5) [R4-M4, R4-M5, R41-M6].
  Outside the profile file, the only things written on an online computer are the
  host's shared, non-secret caches, as measured on each platform in the addendum's
  G-17: today expected to be the fontconfig user cache on Linux, the GPU driver's shader
  cache on Windows and macOS, and, unless the app turns it off, macOS's saved window
  state. A sitting writes no file outside the sitting drive, tmpfs included; the writes
  its steps name (provisioning's writes, payloads and wipe payloads to the SeedHammer, a
  plan stick's wipe) are not residual writes. On the Linux missing-library path only
  [R5-N3], the launcher may run a desktop helper (`zenity`, `kdialog`, `xmessage`,
  `notify-send`), and such a helper may write its own toolkit state (for example KDE's
  KConfig). The addendum's G-4 no-write test covers the helpers, and whatever it finds is
  added to this list (owner edit of the verbatim copy, UI brainstorm ruling 2026-10-05 09:20Z) [R41-N6]. Save files, `<name>.lock`, `<name>.tmp` (until renamed) and `last-save-path` are writes the holder's save names; the G-4 no-write test is unchanged because the launcher never saves.

- **This round (draft 23).** [NT-E6] Refugium stores nothing between sessions but the save files the holder names (v0, design/SPEC_gui_save_load_v0.md), the scan record [D24-E6], the remembered cookie files [D24-E17] and the last save file's path. It writes exactly seven kinds of file: save files at the paths the holder names, with `<name>.lock` and, while one is replaced, `<name>.tmp` beside each; three only to a path the holder
  picks in a save dialog, a minted card's "Save as text file…" (§8.3), a Build my own
  kit card's "Save this kit's notes" (design/SPEC_w14s2_s6_kits.md §S6-6) and "Save
  unsigned PSBT…" (§12.3); and the scan record, `scan-records` in Refugium's config
  folder (§12.1 "The scan's end from earlier sessions"), which holds, per watch
  wallet, the time its last scan ended, the port and the cookie file's path, with
  its lock file `scan-records.lock` (empty, except that while a process holds the
  lock it names that process: its id, start time and computer [D24-E10]) and, while
  it is replaced, `scan-records.tmp` beside it [D24-E6, whole-diff r2 I1]; the
  remembered cookie files, `cookie-paths` in the same folder, with `cookie-paths.tmp`
  beside it while it is replaced (§4.2.1 "Remembered cookie files"), which holds
  cookie-file paths only [D24-E17]; and the last save file's path, `last-save-path` in
  the same folder, with `last-save-path.tmp` beside it while it is replaced
  (design/SPEC_gui_save_load_v0.md §SL-8), which holds that one path. None holds a secret (no seed reaches this computer this round), and the text files hold
  role tokens, never names. Bitcoin Core's watch wallet (§12.1 step 6) is written by Core,
  in Core's data directory. The Sitting build (mr-gui's `sitting` feature, run only on the
  offline computer, design/SPEC_w14s4_root.md) writes none of these: it writes only the four
  files of its sitting directory (§S4-12 there), which hold the root's draws, passphrase and
  words, and removes that directory when it exits.

### 10.4 Printed and exported pages [B2-M10, B2-I10]

Every printed or exported page (kit sheets, Recovery manual pages, deadline sheets,
calendar files) carries no names, no "Kept at" and no secret values: a passphrase or
PIN is named as existing, never written. Print preview warns that print spools may keep
copies.

## 11. Recovery manual and reminders [B-I11, B-I8, B2-C1, B2-I10]

- **Recovery manual** (sidebar), per setup: what each kit holds and can or cannot
  restore (mr1 §1a); which secrets are on no plate; every deadline; the mr1 §7a spend,
  sweep and move commands filled in for this setup, with mr epoch numbers, the
  destination `address` carrying the setup's recorded consents and never
  `--open-slot`, `--accept-clamped`, `--accept-deadline` or `--beyond-horizon` (mr1
  §7a step (2)) [R18-M4].
- **Reminders.** The app cannot remind anyone while closed, so it exports reminders:
  - At step 9, a calendar file (`.ics`) with an event at each epoch deadline minus the
    lead and another at the deadline itself, plus, for setups with a relative-lock
    path, a **recurring check-in** every (shortest relative wait minus the lead):
    "If you deposited to <code> since your last check, open Refugium or refresh those
    coins."
  - When the app first sees a deposit confirm on a member with a relative-lock path,
    D-2 shows "Add this deposit's deadline to your calendar", offering a fresh `.ics`
    and a printable line. It stays until the user does one or dismisses it with a
    typed confirmation.
  - A printed deadline sheet with the same dates.
  - Event fields: a neutral title the user chooses (*default* "Refugium check" may be
    renamed to anything), the date, and in the description only the height and the
    action, with a setup code the user chose. Never amounts, names, addresses, txids,
    the word "bitcoin" or "Kept at". The export screen warns that calendar services
    read event text.
  - No screen promises "Refugium will remind you" unless the user made one of these.

## 12. Several setups, and reopening a setup [B-I10, B2-I9]

- "New setup" starts from the existing bundle [A6-M9, B6-M2]. Keys for seeds on
  signers come from their signers at the new seats' paths. A plate-only signing seed is
  loaded from its plate (§4.6.6) for the export. A seed on no signer (an heir's) needs
  its ms1 plate at a sitting; in sealed mode that plate is outside the bag, in the
  heir's kit. The plan says so and offers the heir's own sitting, which returns the
  seed's key record (`[fp/path]xpub`) at the new seat's path, typed into the online
  app, or a new heir seed instead [B4-I9, A6-I3]. A later cheap-wallet-only setup makes
  no new hot child: it names the shared one by mr's sharing form (§4.6.1; not a setup
  minted without it), so its closing sitting also takes seed P, the hot child's parent, with its passphrase, for
  mr's parentage check, even where P fills no seat on the new card (a plate-only P
  means its ms1 plate at that sitting); the plan, the seed list and "What you will
  need" count it. A later setup may have a hot seat only when an earlier card
  with a hot seat carries the child (§4.6.1) [A6-I2]. The closing sitting (step 7) is
  always needed: it is mr's check of the new card against the seeds. Step 5 shows only
  the new plates needed (the new card and its mk1 plates). The bundle list on the card
  names sibling cards.
- **Open a setup from its plates** (v1, watch-only; this round's build is §12.1 to
  §12.3, which say where it differs from this bullet): the `mr1` card strings plus the
  seats' keys from mk1 plates or the card (public data only, no seed). It rebuilds the
  deadlines, the watch wallet and the dashboard; D-5 reads "unknown, re-check your
  signers". The card records no hand-out consent, so it then asks for the creator kit
  notes' per-row consent lines ("slot s: a hand-out needs …"; public, typed or picked)
  and stores them as the setup's recorded consents (`--reorder-slot`, `--lockup-slot`,
  `--lockup-no-window` only: a line naming `--open-slot` stores nothing for
  `--open-slot`, and its other consents are kept, since the open-member confirmation
  is asked at every hand-out, §10.2) [PLAN-R4-A-I1, plan R5 m1]. The setup's
  "consents entered" mark is set when the user confirms the lines, lines that need no
  consent included, or answers "lines lost" or "none", which store no consent; until
  then, Receive on that setup asks for them before its first hand-out. A consent mr
  later needs is handled at its refusal as §7 says: "consent now" (Advanced) or the
  move for `--reorder-slot` and `--lockup-slot`; for `--lockup-no-window` the
  short-window handling or the move; for `--open-slot` §10.2's confirmation at each
  hand-out; and in every case the lines may be entered again (UI brainstorm ruling
  2026-10-05 03:25Z) [R18-I2, R19-M2, R20-M1]. This is how a user returns after losing
  the computer or the app passphrase. It first asks why: if the old computer was lost,
  stolen or may be compromised, it opens "This computer was lost or compromised" (§7)
  and does **not** restore the spending wallet, whose child the thief may hold;
  otherwise it ends with "Restore your spending wallet" (§4.6.6) [B4-M9, B5-I10].
- Moving a set to new keys (successor sets) follows mr1's rotation draft and is later.

### 12.1 Restore this round: open a setup from its plates (draft 24, signet)

This round builds "Open a setup from its plates" for watching: the holder types what
their kit holds (public data only, no seed), mr checks it, and Bitcoin Core watches
the setup in a watch-only descriptor wallet, which then gives addresses (§12.2),
balances (§12.2) and unsigned PSBTs (§12.3). It does not ask why (that question only
decides the spending wallet, which this round does not have; MD23-16), does not restore the
spending wallet, does not ask for the consent lines (no hand-out this round, §12.2)
and stores only the scan record (MD23-5, [D24-E6]), a Restore draft in the open save file when
the holder saves ([SL-E14], design/SPEC_gui_save_load_v0.md §SL-10) and the remembered cookie
files (§4.2.1, [D24-E17]): the next session types
the same inputs again and reuses the wallet in Core (step 6). [NT-E2, NT-E3]

**One setup per session** (Brian's ruling S3, 2026-10-19). A session watches at most
one setup, in one watch wallet. **The session's setup** is the set id of the first run
of the session that passes step 6's item 4 (its wallet N is loaded and usable); it does
not change until Refugium closes, and no Connect or node state clears it. A run that
ends before that (at item 3's "Back", for example) fixes nothing. The holder may change steps 2 to 4 and Check again at any
time (to add seat checks, for example); a run starts only for the session's setup.
When a Check ends with another set id, "Watch this setup" is disabled with: "Refugium
watches one setup per session, and this session watches setup <the first 8
characters of the session's setup>. To open another setup, close Refugium and open
it again." (row E29; MD24-4). S3 binds only the watch wallet: Create may mint, and
mint again after any change, as often as the holder likes, and a Minted card neither
sets nor changes the session's setup (MD24-3). Why: Brian 2026-10-19 accepted MD24-3
(a): minting touches no Core state (Mint reads only the tip, §4.2.1 jobs table, and
makes no wallet), so it cannot bring back the per-wallet facts S3 removes.

The flow has a step rail of six steps, each a screen; every step can be revisited.
The rail discs show 1 to 6, and each step page starts with the kicker "OPEN A REFUGIUM FROM ITS PLATES · STEP <n>
OF 6", spoken "Step <n> of 6", then its title in the page title role: the step's rail
title ("Card", "Key plates", "Seat checks", "Check", "Watch wallet"), or, on step 1, the Node
form's own title "Node" (§8.3 "Numerals", §5.2 "Type roles") [D24-E18, D24-E19]. With
no intro, 26 px stand under the title [D24-E33 (6)]. Restore
gets no action bar (Create's, §8.3), and no intro except step 4's (below). What each event does to step 6's run, to steps 5 and 6's results and to the session
facts (an input change, Check, "Watch this setup", Back, a failed import, Connect,
Core's replies) is decided by one table, "Step 6's run state", after step 6 below; no
other text of §12.1, §12.2 or §12.3 decides it.

| Step | Screen | The holder gives | Request fields |
|---|---|---|---|
| 1 | Node | §4.2.1 (skipped when the node is Synced) | none |
| 2 | Card | "Card strings": one line per string (one line for a one-string card, one per chunk for a chunked card). "Card digest (from your kit notes)", optional | `card` = one value per line; `digest` = the digest, if given (`api::verify` only) |
| 3 | Key plates | "Key plate": one entry per mk1 plate, "Add another" for more; a plate's strings may be on one line or several | `keys.keys` = one value per entry |
| 4 | Seat checks | the intro (below); "Seat check": one entry per value the kit notes give, "Add another"; none is allowed | `seat_checks.seat_check` = one parsed value per entry |
| 5 | Check | nothing: Refugium runs `api::verify`, then `api::export` | `height`, `time` (`api::export` only, from the node, §4.2.1) |
| 6 | Watch wallet | nothing: Refugium sets up the wallet in Core | none |

Every other `VerifyRequest` and `ExportRequest` field keeps its default (API spec
§3.6): `seat_lines`, `set_id`, `against`, the seed fields, the parentage form's
fields, `chain`, `more`, `horizon`, `epochs`, `exhaustive`, `next`, `history`,
`child`, `try_seatings`, `heir_file`, `no_child_discovery`.

**What each field accepts.** Before anything reaches mr, each typed value has every
run of spaces, tabs and line breaks replaced by one space, and is trimmed at both
ends; §4.6.1's "No other field takes a seed" rule then runs on it (it refuses and
clears seed words or an `ms1` string, with that rule's text), then its length rule
(a value over its class's limit is refused and cleared). A value left empty (a
blank Card-strings line, or an empty plate or seat-check entry) is dropped, not
refused: it carries no data, and refusing it would block a correct card for nothing.
Then:

- A card line must begin `mr1` in either case; otherwise: "Line <n> is not a card
  string: a card string begins with mr1." The line is not echoed or kept.
- A card digest must be 16 hex digits once its spaces are removed; otherwise: "A
  card digest is 16 characters, 0 to 9 and a to f, as your kit notes print it after
  'card digest'." (mr's kit-note line, `crates/mr-codec/src/kits.rs:3806`). Either
  case is fine: `api::verify` lower-cases it (API spec MD-13 (a)).
- A plate must begin `mk1` (either case), or `@`, a seat number, `=` and `mk1`, or
  be a key from a signing device: `[fingerprint/path]` and then the key, with or
  without `@`, a seat number and `=` in front (kits slice 1, spec §11). Such a
  value is accepted when `mr_codec::plates::parse_record` reads it; the key is
  kept as typed, upper and lower case, and a hardened step is written `'` or `h`
  (the parser refuses `H`). `mr_codec::api::record_plates` turns it into the `mk1`
  codes of its seat for this card, and refuses at Check a record that fits no
  seat, in its own words. `mr address`, `member --for-spend` and `export` still
  take `mk1` codes only, which is why Restore converts. Any other entry: "Entry
  <n> is not a key: a key plate begins with mk1, the line from the kit notes with
  seat key:, and a key from a signing device with [." A plate is passed as typed;
  mr seats unbound plates itself and prints which plate fills which seat ("plate 1
  → seat @0").
- A key from a signing device that does not read gets RS-02: "<Entry <n> / One
  line> is a key from a signing device, but it does not read: <reason>. Enter it as
  [fingerprint/path] and then the key, with nothing after it." It is for a value
  that, after an optional `@<i>=`, begins with `[`, or with `xpub`, `tpub` or one
  of the forms Create refuses (`SLIP132`, for example `Vpub`): a device that shows
  the key alone gives the second kind. "Entry <n>" is a field of step 3; "One
  line" is the scan window, Paste and Import, where nothing of the batch is then
  kept. `<reason>` is, first match first: a key that starts like one of `SLIP132`:
  "it is in a wallet-specific form (<four letters>...); export it from your signer
  as a plain `xpub` or `tpub` key record"; no `[`: "the fingerprint and path in
  front of the key are missing"; the parser's reason begins `the record's xpub is
  at depth`: "the path in front of the key is missing or is not this key's path:
  compare it with the signing device"; `the record's path has no hardened step`:
  "the `'` signs in the path in front of the key are missing: write them as the
  signing device shows them"; `the brackets begin with an origin path`: "the
  fingerprint in front of the path is missing: write the 8 characters the signing
  device shows, then `/`, then the path"; ``the path begins with `m/` ``: "the path
  begins with `m`: leave out the `m` and the `/` after it"; any other: the
  parser's own, without `key <n>: ` and without "not a `[fingerprint/path]xpub`
  record: ".
- The scan window, Paste and Import take the same line by the same rule. It counts
  as a `seat key:` line of its seat does: for "Still needed", for the automatic
  Check and for the wallet restore page. Its label is `Public key`, and ` · seat
  @<i>` follows when the `@<i>=` in front or the card names the seat. Before the
  card is read it is kept without a seat. A record that fits no seat gets RS-06:
  "A key from a signing device fits no seat of this Refugium plate: it comes from
  another seed, passphrase, path or Refugium. Nothing was added. If step 3 already
  holds it, empty that field before you scan again."; one that does not fit the
  seat marked in front of it: "A key from a signing device does not fit seat @<j>,
  the seat marked in front of it: enter it without @<j>=." with the same two
  sentences after it. The same record again is already entered, and so is a record
  after the `seat key:` line, or a complete `mk1` plate, of its key; a `seat key:`
  line or an `mk1` plate of the same key takes the record's place; another key for
  the same seat gets the conflicting-keys text. On the wallet restore page such a
  seat has one code, `Key plate <letter>`, holding `@<i>=` and the record; for a
  `seat key:` line it holds the line.
- An unknown line in the scan window: "Unrecognized public record. Scan an mr1,
  mk1, card digest, public seat-key line, mint-issued seat check or a key from a
  signing device."
- RS-01 stands in the scan panel, under its button and outside the part the button
  opens, on steps 2 to 5. It shows only when the card is read, no entry of steps 2
  to 4 is refused, and exactly one needed seat (used by a wallet of the card, its
  key not on the card) has no key: no plate (one read in part counts), no `seat
  key:` line and no key from a signing device. "The key for seat @<i> is still
  missing. If its key plate is here, scan it or type it in step 3. If it is the key
  of the person whose kit this is, it is not on the kit's plates: it is in the
  “seat key:” line of that person's page or kit notes. Without that line, get the
  key from that person's signing device: choose export, public key, at the path
  <path of the missing seat, as mr prints it>, and enter it as [fingerprint/path]
  and then the key; in the brackets leave out the m/. Never type a seed plate here:
  its title begins with SEED." Before the last sentence, only while the card
  declares no fingerprint (or `00000000`) for that seat and step 4 holds no seat
  check: "This Refugium plate holds no fingerprint for that seat, so first enter a
  seat check in step 4, from the kit notes or from another member of this
  Refugium: without one, a wrong seed or passphrase would go unnoticed."
- On Restore's screens, §4.1.1's legend lines for `--keys` and `--seeds` read
  instead: "`--keys` is the field Key plate." and "`--seeds`: Refugium never takes a
  seed on this computer (D13); give the seat's mk1 plate instead."
- Step 4's intro reads: "A seat check is a value mr printed in the kit notes when this Refugium was minted. Given here, it lets mr confirm that the key plates you typed carry the keys this Refugium was minted with. Seat checks are optional: without them Check still runs, and if nothing ties every seat's key to this wallet it says so in amber, and Receive can refuse to give an address until you add them. Your kit notes print one line for each seat check, with a value such as `--seat-check 2137a84b:@0=sc:c400-…`. Paste that line, or only its value, into its own entry; use Add another for the next one." (walk item 27, Brian 2026-11-17). An entry that
  contains "`--seat-check " once (a kit-note line pasted whole,
  `crates/mr-codec/src/kits.rs:3874`) is first cut to the text after it, up to the next
  backtick or, when none follows, to the end of the entry; one that contains it more than
  once, or that contains "=sc:" (either case) more than once, is refused with "This entry
  holds more than one seat check: give one per entry,
  with Add another." Then a seat check is stripped of surrounding backticks and of a
  leading `--seat-check ` (the kit notes print it as "`--seat-check <value>`",
  `crates/mr-codec/src/kits.rs:3874`), then given to `mr_codec::seatcheck::parse`
  (`crates/mr-codec/src/seatcheck.rs:62`); on `Err(text)` the field shows `text`
  verbatim and Continue is disabled; on `Ok(v)`, `v` is the request value.

**Step 5, Check.** Check is a job (§4.2.1 "One Core job at a time"). Refugium runs
`api::verify`; only when its code is 0 does it read the tip and run `api::export` with
the same card, keys and seat checks and that tip. Each call's panel is shown (§4.1.1),
verify's first, both under one "Show details" after the step's buttons [W3a-E2]. In order
the step shows: Check and its reason; the running text or the state's text; a refusal's
lead lines; in Checked, not every seat tied, verify's last stdout line that begins
`verify: passed, but ` (mr's line, verbatim: an amber notice, its own selectable block); the
panels' warning lines (§4.1.1 "Warnings above the fold"); Set id; Card digest; row E24's
text; "Watch this setup" and its reason; Back; then "Show details", holding verify's panel,
export's panel and an interrupted Check's verify panel, in that order. The disclosure shows
only when there is a panel; it is closed when Refugium starts and keeps its state for the
session. Why: for the signet restore set export's panel is 94 lines and 46,559 characters
(its two scan calls are one line each, about 12,500 characters), 10,194 px tall at 1440 px
wide, and the holder scrolled past it to reach "Watch this setup" (walk W3). The step's
state:

| `api::verify` | `api::export` | State | Text above the panels | Continue |
|---|---|---|---|---|
| code 0, stdout's last line is exactly `verify: passed` (`crates/mr-cli/src/verify.rs:985`) | code 0, at least one descriptor | **Checked** | "mr checked the card, the plates and every seat." | enabled: "Watch this setup" (row E5), unless the set id is not the session's setup (row E29) |
| code 0, stdout's last line begins `verify: passed, but ` (`crates/mr-cli/src/verify.rs:982`, `1215`, `1219`) | code 0, at least one descriptor | **Checked, not every seat tied** (amber) | "mr checked the card and the plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this setup, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again." [D24-E8] | enabled: "Watch this setup" (MD23-10; row E5), unless the set id is not the session's setup (row E29) |
| code 0 | code 0 and no descriptor | **Nothing to watch** | "mr found nothing to watch for this card and these keys." | disabled |
| code 0 | code 1 or 2 | §4.1.1's refusal or usage state, for export | as §4.1.1 | disabled |
| code 1 or 2 | not run | §4.1.1's refusal or usage state, for verify | as §4.1.1 | disabled |

The screen also shows "Set id" and "Card digest", taken from verify's stdout lines
that begin `set id: ` and `card digest: ` (`crates/mr-cli/src/verify.rs:630-631`;
the first of each), and, for a Card digest the holder typed, mr's own line
`card digest: matches` (`crates/mr-cli/src/verify.rs:713`) in the panel. Examples of
refusals the holder meets (each with its legend lines, §4.1.1): a mistyped card
string, "the mr1 checksum does not verify (mr repair corrects up to 4 substituted
characters)" (`crates/mr-codec/src/error.rs:2932`) and the `mr repair` legend; a
missing plate, refused by verify (code 1), so export does not run: "seat @<i>, letter
<L>: no seed and no plate given: give seat @<i>'s seed with `--seeds` or its mk1
plate with `--keys`; …" (`crates/mr-cli/src/seat.rs:911`; run at mnemonic-refugium
922027fe) and the `--keys` and `--seeds` legends; another engraving's digest, "the
card digest is <d>, not <given>: this is not that engraving"
(`crates/mr-cli/src/verify.rs:707-711`).

**Step 6, Watch wallet.** A run is a job (§4.2.1). In this order, each Core call on
the wallet named N (`-rpcwallet` / the wallet endpoint):

1. N is `watch-` followed by the first 8 characters of the set id (MD23-6).
   It never contains "Refugium" or a name (§4.2 "Watch wallet").
2. `listwallets`: if N is listed, it is loaded: go to 4.
3. `listwalletdir`: if a wallet N is listed, `loadwallet` N; otherwise `createwallet`
   with the named arguments `wallet_name` N, `disable_private_keys` true, `blank`
   true, `descriptors` true and `load_on_startup` false (the first three as mr's own
   prerequisite line gives them, `crates/mr-codec/src/export.rs:1180`). Before the
   first creation in a session the screen shows once, in words (§4.2): "Bitcoin
   Core's wallet file will hold every public key, address, balance and transaction of
   this setup, unencrypted." with "Create the wallet" and "Back" (rows E7 and E8). Under the
   first line: "Press 'Create the wallet' to create it in Bitcoin Core and start watching
   this Refugium. 'Back' creates nothing." [W3b]
4. `getwalletinfo`: `private_keys_enabled` must be false and `descriptors` true;
   otherwise the run ends in the state **Wallet unusable**: "Your node has a wallet
   named <N> that is not a watch-only descriptor wallet. Refugium will not use it;
   rename or unload it in Bitcoin Core." (row E9). When it passes and the session has
   no setup yet, this set id becomes the session's setup ("One setup per session").
5. `getwalletinfo`: when its `scanning` is not `false` (Core 31.1's help: "current
   scanning details, or false if no scan is in progress"), the run ends in the state
   **Scanning**: "Bitcoin Core is already scanning the chain for this setup's wallet
   (not started by this run): <p> %. Press Check again when it has finished.", `p` its
   `scanning.progress` times 100, rounded down, with "Check again" (rows E30 and E6;
   nothing re-reads it by itself). When it reads `false`, `listdescriptors`: each
   `WatchDescriptor`'s `descriptor` (with its `#` checksum) that is not among the
   wallet's `desc` values is missing. Descriptors the wallet holds beyond these are
   left as they are. (`importdescriptors` adds the descriptors first and scans
   after, so "present" does not mean "scanned".) When nothing is missing, exactly one
   of 5a, 5b and 5c applies, by how the run started and the session fact "scanned"
   (defined with the table "Step 6's run state") [D24-E6]:
   - 5a. The run did not start from "Rescan the chain", "scanned" does not hold
     (Refugium has no record that this wallet's import or rescan ended in this
     session under a Connect to this node: the wallet was set up in an earlier
     session or through another port or cookie file, or its latest import or rescan
     did not end without an error), and the scan record shows no end of its scan in
     the last 24 hours ("The scan's end from earlier sessions", below). No further call: the state is Watching (item 8;
     row E11) with the **rescan offer**: under "Watching", in amber, "Refugium has no
     record that Bitcoin Core finished a scan of the chain for this setup's wallet in
     this session or the last 24 hours. If a scan was cut short, amounts and
     addresses can miss payments. A rescan scans the whole chain again: hours without
     `-blockfilterindex=1`, and amounts and addresses wait until it ends. You can go
     on watching without one." and the button "Rescan the chain" (row E35), with
     Continue enabled. The offer stays on step 6 while the state is Watching and
     "scanned" does not hold; declining it is pressing Continue or nothing: Watching,
     Balance's reads and the kept results go on as after row E12. Wording
     ratified (Brian 2026-10-21 ratification batch; FOLLOWUPS `rescan-offer-provisional`).
   - 5b. The run did not start from "Rescan the chain", and "scanned" holds, or the
     scan record shows an end of N's scan in the last 24 hours, which sets
     "scanned": the state is Watching (item 8; row E12), with no
     offer.
   - 5c. The run started from "Rescan the chain" (row E35): Refugium writes N's
     pending line ("The scan record", below; row E38 when it cannot), clears
     "scanned", then `rescanblockchain` with no arguments (it starts at height 0:
     Core 31.1's help, "start_height … default=0"), then item 7's rule (row E36).
     While it runs, step 6 shows, in amber, the **rescan text**: "Bitcoin Core is
     scanning the whole chain for this setup's wallet again, as you asked (hours
     without `-blockfilterindex=1`). Amounts and addresses show when it ends." Under
     it, the elapsed-time display (after item 8). Continue is disabled until it
     ends; §12.2 and §12.3 show the rescan text in place of every amount and address
     meanwhile.
6. If any is missing: `importdescriptors` with one object per missing descriptor, in
   the export's order, exactly mr's import object
   `{"desc": <descriptor>, "range": [0, 999], "active": false, "timestamp": 0}`
   (`crates/mr-codec/src/export.rs:93-100`, the range `CORE_RANGE`, `crates/mr-codec/src/export.rs:31`), except Create's finish for a card whose every seed was born in its sitting: `"timestamp"` is the approval's node median time less 86,400 (walk-create F10). With no node value in the approval, no session tip, or a reference past the session tip, use 0. At most 1,000
   objects per call. Before its first call, Refugium writes N's pending line ("The
   scan record", below; row E39 when it cannot), then clears "scanned". Before the
   first call the screen shows mr's line "a node with `-blockfilterindex=1` (Core v25
   or later) makes the repeated passes cheap; building that index on an existing node
   itself takes hours, and each rescan takes hours without it"
   (`crates/mr-codec/src/export.rs:1203`). While a call runs, the screen shows
   "Bitcoin Core is importing this setup's descriptors and scanning the chain for
   them." and under it the elapsed-time display (after item 8), and no percentage (no
   call is made while another runs). Why: Brian's ruling MD24-2 (2026-10-19) gives
   the wait its own text and a local elapsed time, in place of draft 24's "This can
   take hours; Refugium waits until it ends." Any result entry with `success` false ends
   the run in the state **Import failed**, its text "Bitcoin Core could not import a
   descriptor:" and each failed entry's `error.message` verbatim, with "Try again"
   (rows E14 and E6).
7. After an import, or item 5c's first `rescanblockchain`, mr's rescan rule
   (`crates/mr-codec/src/export.rs:1202`: rerun `rescanblockchain` "while …
   `getwalletinfo`'s `txcount` rose during the last pass: any pass that finds
   something needs another, the first included"): read `txcount` before the import's
   first call (for 5c: before its first `rescanblockchain`) and after the last; while
   the last read is greater than the read before it, run `rescanblockchain` with no
   arguments (after such an import: `start_height` is the approval's node height less 144, when `lastprocessedblock` is at or past it) and read `txcount` again. The screen shows "Bitcoin Core is scanning
   again: it found transactions." for each such pass (under the rescan text, in 5c).
   After item 7's last reply, and before row E13 sets "scanned", Refugium reads the
   cookie file once more, as before a request, and sends nothing: when it cannot be
   read or holds another cookie than the latest Connect read, row R12 or R13 decides
   (row E18). Why: review r1 I-2: a shutdown during the scan can let the import return
   `success` true and item 7's read be served (§4.2.1 "The node at each job's start").
   **Core's RPC evidence** [D24-E6, whole-diff r1 C1]: the scan ended, for row E13,
   only when each `rescanblockchain` pass (item 5c's and item 7's) returned a
   `stop_height` that is a number ("May be null in rare cases if there was a reorg",
   Core 26.0 and 31.1 help) at or past the `lastprocessedblock` `height` of the
   `getwalletinfo` read after it, and item 7's last `getwalletinfo` shows `scanning`
   false. Otherwise row E37. No call is added: these are the replies item 7 reads.
8. The state **Watching**; under its name, "When this run ended, this Refugium's watch wallet in Bitcoin Core
   held <n> transactions." (<n> the run's last `getwalletinfo` `txcount`, with thousands
   separators: "held no transactions." for 0 and "held 1 transaction." for 1; its own
   selectable block; dated "When this run ended" because the line stays on screen while the
   wallet goes on changing, walk fix W-A2-4 (a)) [W3d]; step 6's Continue opens §12.2. While Continue is disabled,
   under it: "Continue opens Balance once Bitcoin Core is watching this Refugium." [W3b]

**Elapsed-time display** (Brian's ruling MD24-2, 2026-10-19). It starts when the run
sends its first `importdescriptors` call (item 6) or, in item 5c, its first
`rescanblockchain` call, and it stops when the run ends, by whichever row of "Step 6's
run state" ends it (E13, E14, E18 or E22); item 7's passes are inside it. While it
runs, step 6 shows, under the item's text (item 6's line, or item 5c's rescan text, and
item 7's line when a pass runs), these two lines:

- "Core is scanning; this can take hours; keep Refugium open."
- "Elapsed: <h> h <mm> min", the time since that first call, by this computer's
  monotonic clock: `h` the whole hours, `mm` the minutes past them with two digits
  (from "Elapsed: 0 h 00 min"), redrawn once a minute.

§12.2 and §12.3 show the same two lines under their text (§12.2 items 3 and 4) while
it runs. It is local: it makes no Core call, reads nothing from Bitcoin Core and is not
a job, so it is not a poll (§4.2.1 "No background watching"). When the run ends both
lines go, and the run's end state shows (Watching, Import failed, Node not reachable or
Core refused). Why: Brian's ruling MD24-2 replaces draft 24's recommendation (a), no
display at all, so an import or rescan that takes hours does not look like a hang.

**The scan's end from earlier sessions** [D24-E6] (Brian's ruling of STOP 1, 2026-10-21,
verbatim: "Look in debug.log; time is usually recorded there. But also store time
manually as in A"; its `debug.log` half superseded by his ruling of the same day,
"Never counts"). At item 5, when nothing is missing, the run did not start from
"Rescan the chain" and "scanned" does not hold, the run reads the scan record before
it picks 5a or 5b. It is not a Core call. Bitcoin Core's `debug.log` is never read.

- **The scan record.** The file `scan-records` in Refugium's config folder
  (ratified, Brian 2026-10-21 ratification batch: Linux and other Unix `$XDG_CONFIG_HOME/refugium/`, or
  `~/.config/refugium/` when that is unset; macOS `~/Library/Application
  Support/Refugium/`; Windows `%APPDATA%\Refugium\`). Its first line is
  `refugium scan records 1`; then one line per wallet N, port and cookie file: the
  time in seconds since 1970 by this computer's clock, the port, N and the cookie
  file's path, separated by tabs (form ratified, Brian 2026-10-21 ratification batch); a **pending** line has the
  word `pending` in place of the time. When an import or item 5c's rescan is about
  to start (before "scanned" is cleared), Refugium writes N's line as a pending line,
  replacing any end; only row E13 (Core's RPC evidence, item 7) replaces it with the end, and
  nothing else writes the file [D24-E6, whole-diff r1 C1]. A scan that a restart, an
  abort, a closed or crashed Refugium or a Core refusal cut off, or one without that
  evidence (row E37), leaves the pending line, so no earlier end counts for N until
  a later run of Refugium's reaches row E13. It holds no secret and no name (N is
  `watch-` and 8 characters of the set id, item 1). When it cannot be read, Refugium
  goes on as if it held no line for N (item 5a). When row E13's end cannot be
  written, Refugium says nothing: the pending line stays, which gives the offer.
- **The pending line fails closed** [D24-E6, whole-diff r2 I1]. Refugium writes it,
  then reads the file back, and starts the scan only when the file holds N's pending
  line and no end of N. When the folder cannot be made, the lock file cannot be opened
  or locked, the new file cannot be written, flushed to disk or renamed into place,
  or the file read back does not hold that line, no scan starts and nothing changes
  (no Core call, "scanned" and the record as they were): row E38 after "Rescan the
  chain", row E39 before an import. Its text (wording ratified, Brian 2026-10-21 ratification batch; FOLLOWUPS
  `rescan-offer-provisional`), with `<path>` the record file's path and `<reason>` the
  OS error's text or "reading it back did not show the new pending line": "Refugium
  could not write its scan record, <path>: <reason>. It did not start the scan:
  without that record, a scan cut short could later count as finished. Free space on
  that disk, or make that folder writable for your user account, then try again."
  When the lock could not be taken because of an error, the text ends with a note
  only when Refugium can tell it is true [D24-E10] (wording ratified): "Note: that
  folder is on a network file system (<fs>), and network-mounted folders often do not
  support file locks." when the folder is on one, otherwise "Note: the file system
  that folder is on could not provide a file lock, which is common for
  network-mounted folders." when the lock error says the file system gives no lock.
  After Cancel ("Two Refugium processes") the text is instead [D24-E10]
  (wording ratified): "Refugium did not write its scan record, <path>: you
  cancelled the wait for its lock file. It did not start the scan: without that
  record, a scan cut short could later count as finished. Try again when the other
  Refugium has let go of the lock." A
  key the file cannot hold (a cookie file path that is not UTF-8 or has a line break)
  needs no pending line and is not refused: no line can match it, so no end of it
  ever counts and it always gets the offer.
- **Two Refugium processes** [D24-E6, whole-diff r2 I1] (ratified, Brian 2026-10-21 ratification batch). Every write
  takes an exclusive lock on `scan-records.lock` in the same folder, reads the file,
  writes `scan-records.tmp`, flushes it to disk, renames it over `scan-records`, reads
  a pending line back, and only then lets the lock go. A second process's write waits
  for the lock and then reads the first one's file, so it cannot write back an end
  the first one replaced by a pending line. While it waits [D24-E10] (ratified):
  after 3 seconds step 6 adds, under the run's line, "Another Refugium is writing its
  scan record, so this one is waiting for its lock file, <lock file>.", then who holds
  it, then "Cancel stops waiting and leaves the scan record as it is.", with a button
  "Cancel". Who holds it, from the lock file: "The lock is held by Refugium process
  <pid> on this computer (<host>), which is still running." or "The lock file names
  Refugium process <pid> on this computer (<host>), which is no longer running, so
  another process holds the lock now." [D24-E10, amended] (by its process id and
  start time together), "The lock is held by
  Refugium process <pid> on this computer (<host>); Refugium cannot tell whether it is
  still running." (no start time, or the OS does not say), "The lock is held by
  Refugium process <pid> on another computer, <host>; Refugium cannot check from here
  whether it is still running.", or "The lock file does not say which process holds
  it (unknown holder)." (empty or malformed). The lines follow the lock file while
  the wait lasts and go when it ends. Cancel ends the wait: before a scan, the
  refusal of row E38 or E39 with Cancel's text ("The pending line fails closed"); at
  row E13's end, the end is not written and nothing is said.
- **Which counts** [whole-diff r1 C1]. A pending line for N, or no line: no end
  (item 5a). A pending line of N at another port or cookie file counts too, unless an
  end of N at this port and cookie file was written after it. An end: it is the
  scan's end. The end is **recent** when it is not after
  now and at most 24 hours (86,400 seconds) before now, by this computer's clock when
  item 5 runs (Brian's "within 24 hours", binding). A recent end gives item 5b and
  sets "scanned" with the run's port and cookie file (no record is written);
  otherwise item 5a.

**Core errors in step 6.** Every Core call of items 2 to 7 has no read timeout
(§4.2.1): Refugium waits as long as the call runs. Its replies, and the states they
give (Node not reachable, Core refused), are §4.2.1's table "Replies after Connect",
rows R1 to R4, R6, R8, R11, R12 and R13.

**Step 6's run state.** This table is the one place that decides what each event
does to step 6's run, to a Check, to steps 5 and 6's results and to the session
facts; §4.2.1's table "Replies after Connect" stays the one place that decides each
Core reply (its action and text), and rows E18, E20, E22 to E26, E33 and E34 below only
say what that reply does to a run, a Check and the facts. Each row has one outcome.
Terms:

- A **job** is §4.2.1's (Connect, Check, Run, Mint, Balance read, Receive read,
  Build). At most one runs; while one runs, every input that starts a job is
  disabled (§4.2.1 "One Core job at a time").
- A **run** is one pass of step 6 from item 2. It is **in progress** from its first
  call until a row below ends it (rows E8, E9, E11, E12, E13, E14, E18, E22, E30 and E37 to E39); waiting
  at item 3's screen is part of it.
- A **Check** is **running** from its press (row E4) until its `api::verify` and,
  when verify's code is 0, its tip read and its `api::export` have ended, or until row
  E18, E24 or E34 ends it at its tip read. A Check ended by row E18, E24 or E34 gives
  no result.
- **The session facts** (in memory, one set for the session, ruling S3):
  - **the session's setup**: set when the session's first run passes item 4 (its N
    is loaded and usable); never cleared;
  - **scanned** [D24-E6]: set by row E13, with the port and cookie file of the Connect
    the run used; it holds only while the latest Connect used the same port and cookie
    file (STOP 2, ratified); cleared when an import starts (item 6) or a rescan
    starts (item 5c); rows E18 and E25 leave it. It does not hold when the session
    starts; item 5 also sets it, with the run's port and cookie file, when the scan
    record shows an end of N's scan in the last 24 hours (STOP 1, ruled; "The scan's
    end from earlier sessions").
- **Kept results**: §4.2.1's "step 6's kept results".

| Row | Before | Event | After | Screen and text | Session facts | Step 5 and 6 results |
|---|---|---|---|---|---|---|
| E1 | no job runs | an input of steps 2 to 4 changes | no run; no step 5 or step 6 results | step 5 shows its state before Check; step 6's "Watch this setup" is disabled; §12.2 and §12.3 show the check-again text (§12.2) | unchanged | steps 5 and 6's results cleared; no kept results |
| E2 | a job runs | the holder opens step 1, 2, 3 or 4 (the step rail or the flow's own Back; item 3's screen's "Back" is row E8) | the job runs on, unchanged (at item 3's screen the run waits for that screen's answer; step 6 shows the screen again when opened) | that step, with its fields and every job's input disabled (step 1: Port, Sign in with, Cookie file, Connect and Retry), and the running job's line (§4.2.1 jobs table; at item 3's screen, the Run's waiting line [D24-E5]) | unchanged | unchanged |
| E3 | no job runs | the holder opens any step (the step rail or the flow's own Back) | unchanged | that step, its fields enabled; step 6 shows the latest run's state, or "Watch this setup" when no run has started since step 5's results | unchanged | unchanged |
| E4 | no job runs, node Synced | Check | a Check running (row E2 disables the inputs meanwhile) | step 5 shows "mr is working. This can take a minute." (§4.1.1), then step 5's state (step 5's table) when it ends | unchanged | step 5's results replaced by this Check's when it ends; kept results unchanged until row E5 |
| E5 | no job runs, node Synced, step 5 Checked or "Checked, not every seat tied", and no session's setup yet or step 5's set id is the session's setup | "Watch this setup" | run in progress at item 2, on the N step 5's set id names | step 6's item texts | unchanged (the run sets the session's setup when it passes item 4, if none is set; item 5 reads "scanned") | step 5's results become the kept results, replacing any earlier ones |
| E29 | a Check running, a session's setup set | the Check ends Checked or "Checked, not every seat tied" with a set id other than the session's setup | no run; "Watch this setup" disabled | step 5's state, and on step 6 the one-setup text ("One setup per session", above) | unchanged | step 5's results are this Check's; they cannot become kept results |
| E6 | the latest run ended Import failed, Core refused, Scan record unwritable or Scanning; kept results exist; no job runs; node Synced | "Try again" (Import failed), "Retry" (Core refused, Scan record unwritable [D24-E6]) or "Check again" (Scanning) | run in progress at item 2 with the kept results | step 6's item texts | unchanged | unchanged |
| E7 | run at item 3's screen | "Create the wallet" | run in progress: `createwallet`, then item 4; the screen is not shown again this session | step 6's item texts | unchanged | unchanged |
| E8 | run at item 3's screen | "Back" | no run: the run ends with no further call and no wallet is created | step 6 shows "Watch this setup" again, enabled; step 5's state stays | unchanged | step 5's results stay; they are no longer kept results until row E5 starts a run again |
| E9 | run at item 4 | `getwalletinfo` shows a wallet that can hold keys or is not a descriptor wallet | no run | **Wallet unusable** (item 4) | unchanged | unchanged |
| E30 | run at item 5 | `getwalletinfo`'s `scanning` is not `false` | no run | **Scanning** (item 5), with "Check again" (row E6) | unchanged | unchanged |
| E11 | run at item 5, nothing missing, not started from "Rescan the chain" | "scanned" does not hold, and no end in the last 24 hours is found (item 5a) [D24-E6] | no run; no further call | **Watching** (item 8) with the rescan offer and "Rescan the chain" (row E35); Continue enabled; §12.2 and §12.3 show amounts and addresses with the offer note (§12.2 "The offer note") | unchanged | unchanged |
| E12 | run at item 5, nothing missing, not started from "Rescan the chain" | "scanned" holds, or an end in the last 24 hours is found (item 5b) [D24-E6] | no run | **Watching** (item 8), no offer | "scanned" set when an end was found | unchanged |
| E36 | run at item 5, nothing missing, started from "Rescan the chain" | item 5c [D24-E6] | run in progress: `rescanblockchain` with no arguments, then item 7's rule | the rescan text, in amber, with the elapsed-time display under it (after item 8), on step 6 and in place of every amount and address of §12.2 and §12.3; item 7's texts; Continue disabled | "scanned" cleared before the first `rescanblockchain` | unchanged |
| E13 | a run's import (items 6 and 7), or item 5c's pass (items 5c and 7) | it ends without an error, with Core's RPC evidence (item 7) [D24-E6] | no run; Watching | **Watching** (item 8), no offer | "scanned" set, with the run's port and cookie file; the scan record's line for N holds the end [D24-E6] | unchanged |
| E37 | a run's import (items 6 and 7), or item 5c's pass (items 5c and 7) | it ends without an error, without Core's RPC evidence (item 7) [D24-E6, whole-diff r1 C1] | no run; Watching | **Watching** (item 8) with the rescan offer and "Rescan the chain" (as row E11) | "scanned" not set (cleared when the scan started); the scan record's pending line for N stays | unchanged |
| E38 | run at item 5, nothing missing, started from "Rescan the chain" | N's pending line cannot be written, or the file read back does not hold it alone (item 5c; "The pending line fails closed") [D24-E6, whole-diff r2 I1] | no run; no `rescanblockchain` | **Watching** (item 8) with the rescan offer and "Rescan the chain" (as row E11), and under the offer the refusal ("The pending line fails closed"); Continue enabled; §12.2 and §12.3 show amounts and addresses with the offer note | unchanged ("scanned" was not cleared) | unchanged; the scan record unchanged |
| E39 | run at item 5, a descriptor missing | N's pending line cannot be written, or the file read back does not hold it alone (item 6; "The pending line fails closed") [D24-E6, whole-diff r2 I1] | no run; no `importdescriptors` | **Scan record unwritable**: the refusal ("The pending line fails closed"), with "Retry" (row E6); Continue disabled | unchanged ("scanned" was not cleared) | unchanged; the scan record unchanged |
| E14 | run at item 6 | a result entry has `success` false | no run | **Import failed** (item 6), with "Try again" (row E6) | "scanned" stays cleared | unchanged |
| E18 | a job other than a Connect runs | a reply of row R1, R2, R3 or R4, or row R12 or R13 (§4.2.1), to one of its calls (for R12 and R13, the cookie read before a call, or after item 7) | the job ends with no result (a run in progress ends; a Check gives none); the node state is Node not reachable (§4.2.1 row N6) | Node not reachable's text, in place of every amount and address, on the Node screen and on the status bar (while the Node screen or Restore step 1 is shown, the status bar shows the state's name only, §4.2.1 [D24-E14, walk2 r1 I-2]); the open Restore step shows its state with no step 5 or 6 results; a Minted card (§8.3) stays on screen; Send's fields stay as typed and a PSBT not yet saved is dropped | unchanged [D24-E6] (a run's import or rescan had already cleared "scanned" when it started) | steps 5 and 6's results cleared, as row E1: no kept results |
| E20 | run at item 3's `loadwallet` | a reply of row R6 | run in progress at item 4 | step 6's item texts | unchanged | unchanged |
| E22 | run in progress | a reply of row R8 to one of its calls | no run | **Core refused**, with "Retry" (row E6) | unchanged | unchanged |
| E23 | run in progress | a reply of row R11 to one of its calls | unchanged: the result is used and the next item runs | the item's own | unchanged | unchanged |
| E24 | a Check, a Mint, a Balance read, a Receive read or a Build runs | a reply of row R10 to one of its calls | that job ends with no result; the node state stays Synced | row R10's text in place of the job's result, its button enabled again; for a Check, step 5 shows row R10's text above "Watch this setup" and this Check's verify panel last, under "Show details", and step 5's state and results from before this Check was pressed | unchanged | unchanged |
| E34 | a Check, a Mint, a Balance read, a Receive read or a Build runs | its first call's `getblockchaininfo` reply fails check 5, 6 or 7 (row R14) | that job ends with no result; the node state stays Synced | as row E24, with row R14's text in place of row R10's | unchanged | unchanged |
| E33 | a Build runs | a reply of row R9 to its `walletcreatefundedpsbt` | the Build ends | **Not built** (§12.3), "Build PSBT" enabled again | unchanged | unchanged |
| E25 | no job runs | the Node screen's Connect, or the Retry of any node state (§4.2.1 row N7) | a Connect runs; its result is §4.2.1's node states table (rows N2 to N5) | the Node screen's states; once Synced, the open Restore step's own state (step 5 waits for Check), and §12.2's and §12.3's screens show §12.2's check-again text | unchanged [D24-E6] ("scanned" holds after it only when this Connect's port and cookie file are those it was set with) | steps 5 and 6's results cleared, as row E1: no kept results |
| E35 | no job runs, node Synced, the latest run ended at Watching, kept results exist, "scanned" does not hold (the offer, item 5a) | "Rescan the chain" [D24-E6] | run in progress at item 2 with the kept results, started from "Rescan the chain" (item 5c when nothing is missing) | step 6's item texts | unchanged (item 5c clears "scanned") | unchanged |
| E26 | a Check, a Mint, a Balance read, a Receive read or a Build runs | a reply of row R11 to one of its calls | unchanged: the result is used and the job goes on or ends | the job's own (§8.3, §12.2, §12.3) | unchanged | unchanged |

Each session runs steps 5 and 6 again at the node's current tip, so a member that
the default scan reaches only at a later tip is imported then (`api::export`'s
default scan reaches "e_hi at this tip and horizon", as its `epochs` line says).

**Journey decisions**:

| At | The holder… | Class | What happens |
|---|---|---|---|
| 2 | types the card in capitals, or with the plate's group spaces | default | accepted: mr reads either case (the test set's card in capitals passes `mr verify`), and spaces are passed as typed |
| 2 | pastes an mk1 plate or a seat check into Card strings | refusal | "Line <n> is not a card string …" |
| 2 | leaves Card digest empty | default | allowed: `digest` unset; mr then does not prove the engraving |
| 2 | types the set id into Card digest | refusal | mr's "<d> is this card's set id, not its digest: give it with `--set-id`" (`crates/mr-cli/src/verify.rs:705`) and the `--set-id` legend |
| 3 | has only their own kit, which holds no mk1 plate for their own seat | refusal | verify refuses the missing seat, and export does not run (mr's text names where that plate is: another kit, or the extra plate); the holder enters the key of their signing device as `[fingerprint/path]` and the key, or the kit notes' `seat key:` line (RS-01, "What each field accepts") |
| 3 | types the plates in another order, unbound | default | mr seats them by path ("plate 2 → seat @0") |
| 3 | types a plate of another wallet | refusal | with a seat check, mr refuses the key; without one, mr's verify last line says the seat is only filled (amber state) |
| 4 | gives no seat check | warning | "Checked, not every seat tied" |
| 4 | copies the seat check with "`--seat-check`" and backticks | default | stripped before parsing |
| 5 | runs Check with the node not Synced | refusal | Check is disabled: "Check waits for a synced node (Node: <state>)." |
| 5 | runs Check with no card string at step 2 (node Synced, no job, no refused value) | refusal | Check is disabled: "Check waits for the card: type or paste its strings at step 2." [D24-E11] |
| 6 | already restored this setup in an earlier session | default | wallet N is loaded and nothing is imported again; when the scan record shows an end of N's scan in the last 24 hours, Watching with no offer (item 5b); otherwise Watching with the rescan offer (item 5a, row E11), and nothing rescans unless the holder presses "Rescan the chain" (rows E35, E36 and E13) [D24-E6] |
| 6 | declines the offer: presses Continue, or leaves it | default | Watching goes on; Balance reads and shows amounts with the offer note (§12.2 "The offer note"); the offer stays on step 6 until a scan ends in this session [D24-E6] |
| 6 | presses "Rescan the chain" | default | one run: items 2 to 5, then exactly one `rescanblockchain` with no arguments and item 7's passes, with the rescan text and the elapsed-time display (rows E35, E36); Watching with no offer when it ends without an error (row E13) [D24-E6] |
| 6 | reopens Refugium while Core still scans from an earlier session | default | the run ends in Scanning (item 5, row E30); "Check again" after the scan ends gives Watching with the rescan offer (item 5a) [D24-E6] |
| 6 | has a wallet N on the node made by something else | refusal | "Wallet unusable" if it can hold keys; if it is watch-only, its extra descriptors are left and ignored by §12.2 (its amounts count only this export's descriptors; the `getbalances` check line names the rest) |
| 6 | closes Refugium during the import or the rescan | warning | Core finishes or stops the scan; the next session's run ends in Scanning while Core still scans (row E30), and otherwise gives Watching with the rescan offer (item 5a), even when Core finished the scan (its `debug.log` is never read): the scan record's pending line stands until a run of Refugium's reaches row E13 (whole-diff r1 C1); the offer's text says a cut-short scan can miss payments [D24-E6] |
| 6 | the config folder is read-only, or its disk is full, when an import or "Rescan the chain" would start | refusal | no scan starts and nothing changes; the refusal names the scan record's file and the error and says to free space or make the folder writable, then try again: after "Rescan the chain" the offer stays with the refusal under it (row E38), before an import "Scan record unwritable" with "Retry" (row E39) [D24-E6, whole-diff r2 I1] |
| 6 | goes back to steps 1 to 4 while step 6 runs (for example, to add seat checks after "Checked, not every seat tied") | refusal | the inputs, Check and "Watch this setup" are disabled with the run's line until the run ends (row E2) |
| 6 | reads the wallet-file screen (item 3) and presses "Back" | default | the run ends with no call and no wallet; step 6 offers "Watch this setup" again (row E8) |
| 5 | after watching one setup, types another card and presses Check | refusal | the Check runs; "Watch this setup" is disabled with the one-setup text (row E29); the first setup's Balance shows the check-again text (row E1) until its own inputs are typed and checked again |
| after 6 | adds seat checks to the watched setup, presses Check and "Watch this setup" | default | the same set id: the run finds nothing missing and "scanned" holds, so it gives Watching with no rescan (rows E5 and E12) |
| 6 | presses Retry or Check again while Core scans | default | item 5 reads `scanning` and the run ends in Scanning, with "Check again" (row E30); a scan that starts after item 5 makes Core answer -4 "Wallet is currently rescanning. Abort existing rescan or wait." to the import or rescan: Core refused, with Retry (rows R8 and E22) |
| after 6 | restarts Bitcoin Core while Balance, Receive or Send is open | default | nothing happens until the holder acts: Balance keeps its amounts with their read time (§12.2). Before the next job's first request the cookie file holds Core's new cookie (row R13) or cannot be read (R12), or that request gets no reply, HTTP 401, -28 or -18 (rows R1 to R4): Node not reachable, and steps 5 and 6's results are cleared (row E18). After Retry, Check and "Watch this setup", the run finds nothing missing: Watching with no rescan and no offer when this session's scan had ended (item 5b), otherwise with the offer (item 5a) [D24-E6] |
| after 6 | after "Checked, not every seat tied", goes back to step 4 and adds seat checks; Bitcoin Core restarts before they press Check | default | the change cleared steps 5 and 6's results (row E1); Check's tip read meets row R12 or R13, or gets row R1 to R4 (Node not reachable, row E18); after Retry, Check and "Watch this setup", Watching with no rescan (item 5b; "scanned" stays, [D24-E6]) |
| 1 | edits Port or Cookie file mid-session and does not press Connect | default | nothing changes: every later job still uses the latest Connect's port and cookie path, and the field shows "Not used until you press Connect." (§4.2.1 "Which values a job uses") |
| 1 | opens step 1 mid-session and connects to another node (another port, or a second datadir) | default | disabled while a job runs (row E2); otherwise Connect clears steps 5 and 6's results (row E25): the holder presses Check and "Watch this setup" again, for the session's setup only; on another port or cookie file "scanned" does not hold, so a wallet already present on that node gets the rescan offer (item 5a) and nothing rescans by itself [D24-E6] |
| 1 | presses Connect again on the same node (or Retry after a Core restart) | default | steps 5 and 6's results are cleared (row E25); after Check and "Watch this setup", Watching with no rescan and no offer when this session's scan had ended (item 5b) [D24-E6] |
| after 6 | leaves Refugium open while the computer sleeps, or while the node loses its peers, then presses Refresh (or Check, Mint, Build PSBT) before Core has caught up | refusal | the job's first call, `getblockchaininfo`, fails check 6 or 7 (rows R14 and E34): that check's text in place of the job's result, for example "Your node is still syncing (block <blocks> of <headers>). Press Refresh when it has caught up.", and no amount or address; Refresh again once caught up |
| after 6 | stops Bitcoin Core and does not start it again | default | the next job gets no reply (row R4) or no cookie (row R12): Node not reachable, reason U2 or U1, with Retry; nothing retries by itself |
| after 6 | wants to watch a second setup in the same session | documentation | the one-setup text: close Refugium and open it again (MD24-4) |

### 12.2 Balance and addresses (draft 24)

**What Balance shows.** Balance shows amounts only while all of these hold: the node
is Synced; step 6's kept results exist; the latest run ended at Watching; and
Balance's latest read was made after that run reached Watching, passed checks 5 to 7
(§4.2.1 row R14), found `scanning` `false` and ended with no error [NT-E4]. Otherwise, in place of every amount, it shows the
first of these that applies:

1. the node state's text (Node not reachable's, or a check's, §4.2.1);
2. without kept results (after an input change, Back at the wallet-file screen, a
   Connect or Node not reachable, §12.1 rows E1, E8, E18 and E25), the
   **check-again text**: "Refugium needs this setup checked and watched again: press
   Check (Restore, step 5), then 'Watch this setup'.";
3. while item 5c's rescan runs (§12.1 row E36), the rescan text (§12.1 item 5c) [D24-E6], in
   amber, with the elapsed-time display under it (§12.1, after item 8);
4. while any other part of a run is in progress, the run's line (§4.2.1 jobs table)
   and "Amounts show when it ends.", with the elapsed-time display under them while it
   runs (an import and item 7's passes after it, §12.1 after item 8);
5. when the latest run ended in Wallet unusable, Import failed, Core refused, Scan
   record unwritable [D24-E6] or Scanning, that state's text (§12.1 step 6) and "Open step 6 to go on.";
6. when Balance's latest read found `scanning` not `false`: "Bitcoin Core is
   scanning this setup's wallet: <p> %. Press Refresh when it has finished." (`p` its
   `scanning.progress` times 100, rounded down);
7. when Balance's latest read ended with a reply of row R10 (§12.1 row E24) or row
   R14 (§12.1 row E34): that row's text;
8. otherwise (no read since the run reached Watching): "Press Refresh to read this
   setup's amounts."

**The offer note** [D24-E6]. While step 6 shows the rescan offer (§12.1 item 5a: the
latest run ended at Watching and "scanned" does not hold), Balance (above its amounts
or its text), Receive (above its address or its text) and Send (above its fields or
its text) show, in amber: "Refugium has no record that Bitcoin Core finished a scan of
the chain for this setup's wallet in this session or the last 24 hours, so these
amounts and addresses can miss payments. Restore, step 6, offers a rescan." When the
offer stands because Bitcoin Core's own scan of the wallet began later than this restore's
start, the note names that cause: "Bitcoin Core may have looked only from <month> on. These
amounts and addresses can miss payments. Restore, step 6, offers a rescan." It makes
no call and changes no read, gate or field. Wording ratified (Brian 2026-10-21 ratification batch;
FOLLOWUPS `rescan-offer-provisional`).

**The policy card.** `SPEC_heir_send_restore.md` section 4.

**Reads.** A Balance read is a job (§4.2.1): `getblockchaininfo`, whose reply must
pass checks 5 to 7 (§4.2.1 row R14), then `getwalletinfo` on N (its `scanning`), then,
only when that is `false`, `listunspent` and `getbalances`. It runs when the
Balance screen opens and when the holder presses "Refresh", and only while the node is
Synced, kept results exist and the latest run ended at Watching; otherwise opening
reads nothing and Refresh is disabled with the text above (MD24-5). While another job
runs, opening reads nothing and Refresh is disabled with that job's line. Nothing
reads by itself (ruling S1): under the amounts, "Read from Bitcoin Core at <hh:mm>,
block <blocks>. Press Refresh to read again.", `<blocks>` the read's `getblockchaininfo`
`blocks`. From the watch wallet, with the kept results' export:

- **Amounts are whole satoshis.** Every amount Core returns is read from the JSON
  number's decimal text as an integer number of satoshis, never through a
  floating-point number, and shown with 8 decimals and the unit "sBTC" (§5.4).
- From `listunspent` with `minconf` 0, only the outputs whose `parent_descs` include
  the `descriptor` (with its checksum) of one of the export's `WatchDescriptor`s
  count: **Confirmed** is the sum of those with `confirmations` 1 or more,
  **Unconfirmed** the sum of those with `confirmations` 0. An output of any other
  descriptor in wallet N is in no amount on this screen; the `getbalances` check
  below counts it.
  (`getbalances`' `mine.trusted` is not shown as Confirmed: it counts the wallet's
  own unconfirmed change, measured on Core 31.1 in review r1.)
- One row per refuge and epoch (D24-E38), in the export's order of its first member: its title line, then the member's spending conditions in plain words (below, "Plain words" [W3e], Brian 2026-11-17 "Plain words + details"), then its amounts, then "Show details" holding mr's label; a label the rule does not read shows unfolded, with no plain line. The label text is, smaller, the label of each of its members with funds (the `label` of its receive `WatchDescriptor`, verbatim, e.g. "member (0, 0) [card 7cd98b1f]: chain 0,
  change chain 1; @0 any time; @1 from height 1,260,000 (≈ 2042-10-04); shape 0 (id
  4452bccb)"), and its Confirmed and Unconfirmed sums, its members' added, by the same split, each output
  counted for the member whose receive or change descriptor is among its
  `parent_descs` (a `WatchDescriptor` with an empty label is the change chain of the
  labelled one before it, API spec §3.4). Rows with nothing are folded under
  "Show epochs with no funds (<n>)", each with its first member's label. A member whose label names no epoch or shape keeps a row of its own, its label as its only line.
- `getbalances` is read only as a check: when `mine.trusted` plus
  `mine.untrusted_pending`, in satoshis, differs from the members' Confirmed plus
  Unconfirmed total, the line "Bitcoin Core counts <difference> sBTC in this wallet
  outside the epochs listed above." (difference = the first minus the second; never shown when
  0).

No amount read before the latest run reached Watching is ever shown: a read counts
only when it was made after it (an import or rescan that ended moments before may
have found more than an earlier read saw).

**Receive** (button on the Balance screen). It shows an address only while Balance
shows amounts, and Balance's text in its place otherwise. A Receive read is a job
(§4.2.1), run when the Receive screen opens and when the holder presses its
"Refresh", under the same conditions as Balance's read (Balance showing amounts) and
never by itself. This round hands out member (0, 0) only: epoch 0, slot 0 (MD23-7).
Refugium:

1. takes member (0, 0)'s receive descriptor R (the `WatchDescriptor` of the kept
   results' export whose label begins `member (0, 0) ` and whose `change` is false);
2. finds the index `i`: the smallest `i` from 0 to 999 for which `getreceivedbyaddress`
   with `minconf` 0, on the address `deriveaddresses` gives for R at `[i, i]`, is 0
   (MD23-8); if none, the state **No unused address**: "Every address 0 to
   999 of this refuge's Origin epoch has received a payment. This version cannot hand out
   another.";
3. runs `api::address` with the card, keys and seat checks of §12.1, `epoch` 0,
   `slot` 0, `index` `i`, `change` false and the tip this read read (§4.2.1); every other
   `AddressRequest` field at its default;
4. compares the call's value with the address from step 2: equal, the state
   **Address ready**; different, or no value with code 0, the state **Addresses
   disagree**: "Refugium Wallet (mr) and Bitcoin Core derived different addresses for this
   refuge's Origin epoch, address <i>. Do not deposit to either. This is a bug in Refugium Wallet." and no
   address is shown; code 1 or 2, §4.1.1's states and no address.

**Address ready** shows the address in full in IBM Plex Mono, then the panel (it
holds mr's lines, among them the `address (receive, index <i>, …): <address>` line,
`crates/mr-cli/src/address.rs:324`, the deposit minimum and mr's warnings, such as
"warning: key @0 alone spends now"), then, in amber, mr's trailer line:
"before the first deposit to this refuge, check this address on a signer's screen"
(mr-codec `handout::CHECK_ON_SIGNER`; Refugium Wallet's own copy until the mr fix lands), followed by "This version cannot show
it on a signer. On signet you may use it without that check." (MD23-9).
"Copy" copies it with the clipboard rule of §8 step 9 (excluded from clipboard
history, cleared after 60 seconds). After a step 5 state of "Checked, not every seat
tied", the amber block also repeats verify's last line. The address stays on screen
until the next Receive read; the screen says "Shown until a payment to it arrives.
Before you give it to a second payer, press Refresh: once Bitcoin Core sees the first
payment, Refresh gives a new address." The open rows a `classic` slot table marks
"open: not for receiving" are watched and counted, never handed out (they are never
slot 0).

**Plain words** [W3e] (Brian 2026-11-17, "Plain words + details"; the words need Brian's approval, F2). A member's label is `member (E, S) TAG: chain C, change chain D; P1; ...; Pn; shape K (id X)` (mr-codec `export.rs:927-974`). The plain line is read only when the label begins `member (`, its head holds `: chain `, its last part begins `shape `, and there is at least one path part; a slot note (a `row: ` part, ` (lock-up)`, ` (open: not for receiving)`) makes it unread. Each path part is keys then when, cut at the first space after which the rest is `any time` or begins `from ` or `each UTXO's confirmation + `.
- Who (by path order, as the title line): no key, "No key"; one key, first path, "Owner"; one key, a later path, "Heir" when the roles are known, else "Heir or emergency key"; `@a, @b` (all n), "<n>-of-<n>"; `m of @a, ...`, "<m>-of-<n>"; any other quorum form (`@a + m of ...`, `one of ... or ...`) is unread. A who-word that occurs more than once is numbered in order: "Heir 1", "Heir 2".
- When (each lock; locks split at " and " outside parentheses, then joined with " and "): `any time`, `from height H (reached)` and `from height H (any time, an open row)`, "any time"; `from height H (estimated between A and B)`, "from about <year A>-<year B>" ("from about <year>" when equal); `(estimated after the year 9999)`, "after the year 9999"; `from height H` with no band, "from block H"; `from YYYY-MM-DD`, "from YYYY-MM-DD"; `each UTXO's confirmation + N blocks`, "about <days> after each deposit" (N x 540 s, days as the title line's waits) when at least a day, else "N blocks after each deposit"; `+ N seconds` likewise with "seconds"; anything else is unread.
- The line is "<who>: <when>" joined by " · ", for example "Owner: any time · Heir or emergency key: from about 2043-2045" (roles unknown, Restore) and "Owner: any time · Heir: from about 2043-2045" (roles known). A form the rule does not read gives no plain line and mr's label shows unfolded.

### 12.3 Send: an unsigned PSBT (draft 24)

"Send" (button on the Balance screen) builds one unsigned PSBT from one member and
saves it to a file. Signing and broadcasting are not part of this round.

Send is enabled only while Balance shows amounts (§12.2 "What Balance shows");
otherwise it is disabled with Balance's text [NT-E5]. From lists the members and their
confirmed sums from Balance's latest read (Send itself reads nothing until Build,
MD24-10).

**Fields.**

| Field | Accepts | Refusal text |
|---|---|---|
| From | a member with at least one output of 1 or more confirmations, whose receive `WatchDescriptor`'s `descriptor` begins `wsh(` or `tr(` (MD23-17), and whose label has at least one part that ends ` any time` (the label's paths are separated by `; `, `crates/mr-codec/src/export.rs:963-975`), listed with its title line (D24-E38), under it, as its own selectable block (§5.5), "Confirmed: <sum> sBTC" [W4a] (the tick box's label is the title line alone), then the plain line (§12.2 "Plain words" [W3e]) and "Show details" holding its label, or the label itself when the rule reads none; members of one refuge and epoch are listed apart, their labels telling them apart | (none listed) "No refuge has confirmed funds yet." A member with confirmed funds that fails the other two tests is listed greyed, not selectable, with the following reason for a label with no ` any time` part, "No spending path of these coins spends at any time; this version builds PSBTs for that path only." |
| Who will sign? | shown when the wallet has a rest path (`SPEC_heir_send_restore.md` 3.1); the choices and lines of 3.2 there | (none) |
| Pay to | an address `validateaddress` calls valid (checked by Build, below) | "Bitcoin Core does not accept this as a signet address." |
| Amount | sBTC, typed as digits with an optional "." and 1 to 8 digits after it (the text, with leading and trailing spaces removed, matches `^[0-9]+(\.[0-9]{1,8})?$`; no sign, exponent, `,` or other separator), more than 0, at most From's confirmed sum, or under a rest choice its rested sum; or "Send everything from this epoch" | "Amount: digits with "." as the decimal point, more than 0, at most <sum> sBTC, with at most 8 decimals." |
| Fee rate | sat/vB, the text (spaces removed at both ends) matching `^[0-9]+(\.[0-9]{1,3})?$`, from 1 to 1000 (*pending* MD23-12) | "Fee rate: from 1 to 1000 sat/vB, digits with "." as the decimal point, at most 3 decimals." |

**Amounts.** Refugium holds every amount as whole satoshis (an unsigned 64-bit
integer). It parses typed amounts and Core's `amount` fields as decimal text, never
through a floating-point number, and sends each amount to Core as a JSON string with
its whole part without leading zeros and exactly 8 decimals (for example
`"0.00150000"`). With "Send everything", Amount is the sum in satoshis of the inputs'
amounts. The fee rate is held as an integer number of thousandths of a sat/vB, read
from the matched text, and sent as a JSON string: its whole part without leading
zeros, ".", and exactly 3 decimals (typed "007" or "7" sends `"7.000"`; typed "1.5"
sends `"1.500"`). Core 31.1 parses both with
`AmountFromValue` (`src/rpc/util.cpp` L98-107; the fee rate with 3 decimals,
`src/wallet/rpc/spend.cpp` L224) and answers "Invalid amount" to an output amount of
`0.30000000000000004`, `"0.001500001"` or `"00.00150000"` and to a fee rate of
`"1.2345"`, `"007"`, `"1,5"` or `" 1.5"`, while `"0.00150000"` with `"1.5"`,
`"1.234"`, `"1.500"` or `"1000.000"` builds (run on Core 31.1 regtest).

Every field takes §4.6.1's seed rule. A Pay to address that `getaddressinfo` calls
`ismine` gets the warning "This address belongs to this setup." and may be used.

**Build.** A button "Build PSBT", enabled when From is chosen, Pay to is not empty,
Amount (or "Send everything") and Fee rate are each accepted, and no job runs
(otherwise disabled with the running job's line, §4.2.1; under a rest choice with no rested coin it is off with
T-RP-06 as its reason). Build is a job (§4.2.1),
the only time Send calls Bitcoin Core (ruling S1): Pay to is not checked when the
field loses focus. Build runs, in this order, stopping at the first refusal or error:
`getblockchaininfo` (the tip; its reply must pass checks 5 to 7, §4.2.1 row R14);
`validateaddress` on Pay to's text; only when it returns `isvalid` true,
`getaddressinfo` on wallet N (for the own-address warning); the change address
(below); `listunspent`; `walletcreatefundedpsbt`; `decodepsbt`. With `isvalid` false,
Build ends there: Pay to shows its refusal text until it changes, and no
`getaddressinfo` call is made. (`getaddressinfo` answers an address that does not
decode on the node's chain with error -5, `src/wallet/rpc/addresses.cpp` at v31.1
L430-438, which row R10 would show as an error; run on Core 31.1 regtest and signet:
a mainnet `bc1q…` address gives `validateaddress` `isvalid` false and
`getaddressinfo` -5 "Invalid or unsupported Segwit (Bech32) or Base58 encoding.")
When the From member's outputs with 1 or more confirmations in Build's `listunspent`
sum to less than Amount (the member's funds changed since Balance's latest read),
Build ends before `walletcreatefundedpsbt` and Amount shows its refusal text with
that sum. Under a rest choice W only the outputs with W or more confirmations count. When
there is none, Build ends before `walletcreatefundedpsbt` with T-RP-06, or with T-RP-13 when
`listunspent` holds no output of the From member with 1 or more confirmations. The screen shows "Building…" and the fields are read-only meanwhile. On
success the Review block and "Save unsigned PSBT…" appear under the fields. Any later
change to From, Who will sign?, Pay to, Amount, "Send everything" or Fee rate removes the Review block
and the PSBT (a PSBT not yet saved is dropped) and enables Build again; Save is never
shown without the Review of the PSBT it writes.
A Balance Refresh drops nothing: while Send is disabled the Review and Save are not shown,
and after a good Refresh they are shown again, unless a Balance read that ended after the
Build does not list, with 1 or more confirmations, every output the PSBT spends; then, until
a good Refresh lists them all again, the Review, Save and "Saved to" lines are not shown and
Build's result reads "Balance's latest read no longer shows every coin this PSBT spends as
confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, may not be accepted; build a new one."
Under a rest choice, a later read that lists an input with fewer than W confirmations: T-RP-14, the Review stays.
A payment signed at a reached height that a later read finds ahead again (blocks undone): the Review stays, and above it
"Bitcoin Core undid blocks after this PSBT was built: block <H> is not reached any more. Bitcoin Core refuses this payment before <when H>. After that the same PSBT works."
The addresses in the Review are written by the wallet from the PSBT's scripts for the network in use, not copied from `decodepsbt`.
A Core reply to any of these calls is
classified by §4.2.1's table "Replies after Connect" (rows R9 to R11 and R14, and R1
to R4, R12 and R13; §12.1 rows E18, E24, E26, E33 and E34); after a refusal or error the fields are
editable again and Build stays enabled.

**Change address.** Apply SP-10 using Build's first tip. For a spend from wallet (k, e),
use the change descriptor of wallet (k, max(e, d(k))) when d(k) is an epoch.
If mr refuses d(k), stop before handing out an address. When there is no d(k),
use (k, e) only after the matching fallback acknowledgement under SP-10.
Check the first unused change address with both mr and Core. A refusal or an
"Addresses disagree" result stops Send.
Change never leaves the From member's shape (its refuge).

**The call** (named arguments, as Bitcoin Core 31.1's `walletcreatefundedpsbt` help
gives them), on wallet N:

- `inputs`: every output of the From member with 1 or more confirmations
  (`listunspent` with `minconf` 1, matched by `parent_descs`), each as `{"txid",
  "vout"}` (*pending* MD23-11); under a rest choice W only those with W or more confirmations, each with
  `"sequence": W`; for `tr(` include the maximum eligible whole-input `weight`
  (MD23-17). For `wsh(` omit it and use Core's descriptor estimate.
- `outputs`: `[{<Pay to>: <Amount>}]`; with "Send everything", Amount is the inputs'
  sum;
- `locktime`: the height <h> of the heir's path, when every From member's descriptor has an heir's path with the same
  <h> and <h> is at most the tip's height; otherwise, and under every rest choice, 0 (MD23-14, amended 2026-12-14 by D9 and 2026-12-21 by
  FIX_heir_payment_1221). A descriptor has an **heir's path** when all of this holds: it has a path that spends at any
  time; every absolute lock it holds is the same one height, below 500000000; and one key alone spends once that height is
  reached, a key that signs in no path that spends at any time. In particular, repeating the owner key for the heir does not qualify. The wallets of the presets owner-heir, 2of3-heir and
  3of5-2heirs have one. A card with two dates, with a group of heirs, with a wait on the heir's path, or with a
  co-signer's own key after the date has none;
- `options`: `{"add_inputs": false, "changeAddress": <change address>, "fee_rate":
  <Fee rate>, "replaceable": true}`, plus `"subtractFeeFromOutputs": [0]` with "Send
  everything";
- `bip32derivs`: true.

`walletcreatefundedpsbt` refusing (§4.2.1's table "Replies after Connect", row R9)
gives the state **Not built**: "Bitcoin Core refused: " and its error message verbatim (for example "The preselected coins total amount does not cover
the transaction target. Please allow other inputs to be automatically selected or
include more coins manually").

**The bytes check.** Before the Review shows, the result's `psbt` bytes (what is kept, saved and handed to the
signer) must be the transaction Build asked for and `decodepsbt` described; Refugium does not read them only through
the node's account. The bytes parse as a BIP 174 PSBT whose unsigned transaction has the `locktime` above and spends
`decodepsbt`'s `tx.vin` in order; every input's sequence is exactly the one asked for: W under a
rest choice W, else 0xfffffffd (`replaceable` true); under a rest choice the transaction's version is 2; every
input carries a `witness_utxo` whose amount is `decodepsbt`'s and `listunspent`'s for that output and whose script is
`listunspent`'s `scriptPubKey` for that output; an input that carries `non_witness_utxo` has it be the transaction it
spends, whose output at the input's `vout` is exactly the `witness_utxo`; an input's sighash type, when given, is
SIGHASH_ALL (1) or, on taproot only, SIGHASH_DEFAULT (0). For taproot the retained scripts and control blocks must match the open leaves of the input descriptor exactly. The outputs are
`decodepsbt`'s, in order, by script and exact satoshis. When any of these fails, Build stops, no PSBT is kept, and
the screen shows T-VM-35 (`SPEC_variants_move_in.md` VM-11). A `listunspent` entry with no `scriptPubKey`, or whose
`scriptPubKey` is not hex, makes `listunspent`'s result unreadable (the Balance read's text: "Bitcoin Core answered
listunspent with an error: HTTP 200."). (Codex audit 2026-12-05 rwb-2.)

**Review.** From the result and `decodepsbt`: each output's address and amount, the
change output (at `changepos`; none when it is -1) marked "Change, back to this
setup", the fee (the result's `fee`) and the fee rate it pays: the fee divided by the virtual size of the transaction signed
by its smallest path that can sign at the `locktime`: one that spends at any time or, when the `locktime` is a lock height, the heir's path. For taproot, use the smallest eligible whole-input weight less 164 WU per input (MD23-17).
For WSH, use each input's `listunspent` `desc`, planned by the miniscript library
with every key and, when the `locktime` is a lock height, that height, under a rest choice the age W, no other timelock, 72-byte signatures, the witness script counted. For both, virtual size = weight ÷ 4 rounded
up, the weight being the unsigned transaction's weight read from the result's `psbt` bytes (not `decodepsbt`'s
`tx.weight`) + 2 + each input's witness, in thousandths of a sat/vB rounded
down: "Fee: <fee> sBTC (<rate> sat/vB)". When the From member's label has more than one part that ends ` any time`,
or the `locktime` is a lock height, or a rest choice is made, and that rate is above the typed Fee rate: "Fee: <fee> sBTC (<typed> to <rate> sat/vB, by the path that signs)".
For WSH, when an input has no `desc`, an input's `desc` is not a native `wsh(` descriptor or does not produce that input's
script, the From member's label has no part that ends ` any time`, or no such path can be planned: "Fee: <fee> sBTC".
(Brian 2026-11-20, "show actual fee
rate too"; architect-send-actual-fee-rate.) The Review also shows the inputs' count and sum. When the fee is
more than a tenth of the amount paid: the warning "The fee is more than a tenth of
the amount." The screen states: "Not signed. This PSBT can be signed only by a path
that spends at any time: <each part of the From member's label that ends ` any
time`, verbatim, joined by " or ">. Refugium Wallet cannot sign or broadcast in this
version." When the `locktime` is a lock height <h>: "Not signed. This PSBT can be signed by a path that spends at any
time: <each part of the From member's label that ends ` any time`, verbatim, joined by " or ">, or by the heir's path,
whose lock at block <h> is reached. Refugium Wallet cannot sign or broadcast in this version." (<h> with thousands
separators: "block 33,000"). The slot is filled exactly as the locktime-0 text's slot is (SPEC_screens_plan.md E17: the
role words, "Owner").

When the `locktime` is a lock height, the PSBT has a change output, and the wallet the change goes to has an heir's path
whose height <H> is above the tip, the Review shows one more line, after the fee line and its warning and before "Not
signed": "If you are the heir whose lock at block <h> is reached: you cannot spend the change, <amount> sBTC, alone before block <H>, estimated between <date> and <date>. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick "Send everything from this wallet" and build again." <h> is the `locktime`: it names the heir, since a 3of5-2heirs wallet has a second heir, with a waiting time, for whom neither <H> nor the remedy is true. <amount> is the change output's, <h> and <H> have thousands separators, and the dates are those every height ahead of the tip has. Refugium
Wallet cannot know who will sign, so the line begins "If you are the heir whose lock". It adds no button: Pay to may be a payee's
address. When <H> is reached (the change goes back to the From wallet), when there is no change, and at `locktime` 0
there is no line. "Send everything" covers the From wallet only: coins in other wallets and epochs are not moved.

Under a rest choice, and under choice 1 in a wallet with a rest path: `SPEC_heir_send_restore.md` 3.5 and 3.6.

**Save.** "Save unsigned PSBT…" opens a save dialog, default name `unsigned.psbt`, under a rest
choice `unsigned-rested-<W>-blocks.psbt`,
asks before replacing a file, and writes the PSBT's bytes (the result's base64
`psbt`, decoded: the BIP 174 binary form) (*pending* MD23-13). Then: "Saved to <path>." Refugium keeps no
copy and locks no coin (`lockUnspents` is not set), so the screen also says "Building
another PSBT may spend the same coins; only one of them can confirm."

**Journey decisions**:

| At | The holder… | Class | What happens |
|---|---|---|---|
| Pay to | pastes a mainnet address, or mistypes one | refusal | at "Build PSBT", `validateaddress` on the signet node calls it invalid (run: `bc1q…` gives `isvalid` false on a Core 31.1 signet node); Pay to shows its refusal text and no `getaddressinfo` call is made ("Build") |
| Pay to | pastes a testnet address | not our concern | signet and testnet share address prefixes (bech32 `tb`, base58 111 and 196, `src/kernel/chainparams.cpp` at v31.1 L274-280, L387-393, L536-542), so it is a valid signet address and the payment goes to that script on signet (run: `tb1q…`, `n…` and `2…` addresses give `isvalid` true on a Core 31.1 signet node) |
| From | has funds only on a taproot (`-tr` preset) member | allowed | selectable with an any-time path (MD23-17) |
| From | has funds only on a member whose every path is locked (a `classic` lockup slot) | refusal | greyed with the "No spending path of these coins spends at any time" text |
| Pay to | pays to this setup's own address | warning | "This address belongs to this setup." |
| Amount | asks for more than the member holds | refusal | the Amount text (against Balance's latest read when typed, and against Build's `listunspent` at Build); Core's refusal if fees push it over |
| Fee rate | types 0.5 or 5000 | refusal | the Fee rate text (Core itself builds a PSBT at 0.05 sat/vB, which nodes would not relay) |
| From | wants coins of two members in one PSBT | not our concern | one PSBT per member (§4.3) |
| Send | opens Send while Core scans, or while the rescan the holder asked for runs (§12.1 item 5c) | refusal | disabled with Balance's text (its scanning text, or the rescan text), since Balance shows no amounts then [D24-E6] |
| Save | saves twice, or builds again before signing | documentation | the "same coins" line |
| Review | sees a typo in Pay to (or a wrong Amount) on Review, corrects the field | default | the change removes the Review block and the built PSBT ("Build"); Save is gone until "Build PSBT" runs again with the corrected fields |
| Send | restarts Bitcoin Core while Send is open | default | nothing happens until the holder acts; "Build PSBT" then gets no reply, HTTP 401, -28 or -18, or finds the cookie file gone or holding Core's new cookie (§4.2.1 rows R1 to R4, R12 and R13): Node not reachable, Send disabled, its fields kept, a PSBT not yet saved dropped (§12.1 row E18); after Retry it shows §12.2's check-again text until Check and "Watch this setup" reach Watching again, with no rescan when this session's scan had ended (§12.1 item 5b) and otherwise with the rescan offer (item 5a) [D24-E6] |
| Amount, Fee rate | types a decimal comma ("0,001"), a thousands separator ("1,000"), a sign or an exponent | refusal | the field's text (`,` is never read as a decimal point or ignored) |
| after | expects Refugium to sign or broadcast | documentation | the "Not signed" text |

## 13. Later (not in this spec)

Recovery journey for heirs (spending from plates, using a sitting to read ms1 plates);
QR transfer from the sitting back to the online app; non-English seeds in Create; a
guided move-coins flow; the travel presign flow; upgrading an existing md1 wallet;
camera read-back of plates; light theme; Jade and its PIN-server question (Brian,
decision card 2026-10-05 03:41Z); fork key rotation, one design item for Brian: a
retired-key outcome with its precedence and flash rules, and moving existing engravers
to a new key in slot 2 (UI brainstorm rulings 2026-10-05 04:15Z and 04:40Z); fork
anti-rollback (an OTP rollback version in fork images, which makes the boot ROM's OTP
writes a legitimate change between reads), beside key rotation (UI brainstorm ruling
2026-10-05 07:40Z, item 1); mobile app.

## 14. Open questions and prerequisites

1. (closed by Brian, 2026-10-05 03:41) GUI framework: Slint
   (`SPEC_framework_slint.md`). Gate G's questions decided by Brian, 2026-10-05
   11:00Z: macOS cross-built on Linux (addendum O-1) and the Slint royalty-free licence
   2.0 with the badge (addendum O-5). macOS is a tier 2 build (Brian, 13:51Z;
   addendum draft 30), so gate G is met on Linux and Windows, and macOS builds
   (addendum G-14) gate only the first release that carries macOS; v1.0 ships without
   macOS (Brian, decision card 13:52Z, addendum O-13) (framework addendum P-2) [C2-I1].
2. (closed) Hot seed: one BIP-85 child, shared by every setup (Brian, 22:34 and 22:57).
3. (settled: Jade deferred past v1) (Brian, decision card 2026-10-05 03:41Z).
4. (closed by Brian, 23:21 and 23:47) SeedHammer channel: USB, mnemonic-engrave's
   systemwide container, packed and written by the offline Sitting computer (§4.4).
   Cross-repo ask for mnemonic-engrave (to mirror in its FOLLOWUPS, as for mt1): a new
   record class admitting mr1 records under its Rust-first rule, with vectors, and the
   fork's mr1 port [A8-M1], including the mr1 record's packed string form, which the
   online app's payload manifest and digest depend on (§4.4) [A10-I1, A10-N2].
5. **Prerequisites before Create can finish** [B3-I15, B4-I11, A4-M4] (and before the
   Advanced `KEY_INVALID` hardening is offered: mnemonic-engrave's boot-key tooling, the
   Pico 2 rehearsal script including its `--sh2-verify-valid` mode, must accept
   `KEY_INVALID` 0xC as the expected state [A13-N1]): M0 (§4.1); the
   SeedHammer fork's `mr1` port and its seed-sitting features (item 8); the Refugium
   Sitting image (§4.6.2), which the closing sitting needs in any case; item 7 for any
   setup with a spending wallet; item 11, or mr's interim device-record fallback, for
   any passphrase seed;
   `--seat-lines` and the "seat key:" prefix (built [P-E2]) [A6-M2, R17-N1]; the
   engraver provisioning sitting, whose `DISABLE_OTP_BOOT` step (and the Advanced
   `KEY_INVALID`) is rehearsed on a Pico 2 and then run on one SeedHammer, with the
   whole-flash erase and the button test confirmed [A9-M5, A9-M7, A10-M2, A10-M7,
   A10-M1], and the button-entered image check (§4.4) [B7-C1, B8-I2, A8-I2]; a
   PICOBOOT payload writer on the Sitting image (bundled `picotool` or a Rust
   implementation) [A7-M3]; a signed release process for the Sitting image, each release
   carrying in its signed trailer (§4.6.2) the list of earlier fork release hashes it
   accepts (§4.4) [R15-N2, R17-N3] [B8-C1]; mnemonic-engrave's systemwide container with
   mr1 records (item 4). The Refugium purpose number is settled: 270028 on the card,
   mainnet gate retired (mr1 PR 35, master 1f53d2e) [P-E1]; mr1 PRs 32 to 35 must be in
   the build (the plan's M-1). mr1's heir card modes are merged (master
   384a9a1, §5c *Heir card modes*), so `build_kits` can make sealed kits.
6. Whether a keyed card (Pubkeys TLV) could replace most mk1 plates in kits, to cut
   the plate count (about 63 for the 3-of-5 preset). A format question for the spec
   thread.
7. (closed by mr1 spec PR 45, af81664, §9 Q43; the sharing form by Brian's decision
   card 2026-10-05 13:43, "Every card") Minting from public records. mr1 §5c *Minting
   from the hot child's public record* lets `create` take the hot child's public record
   in place of its parent seed, with tried children and the passphrase answer, and the
   closing sitting runs `verify`'s parentage form with the parent seed. Its sharing
   form, `--hot-on` without `--hot`, puts the shared child on every later card
   (§4.6.1). The build mirrors it (plan M0e); until then the plan's §9 item 6 applies
   [A3-M8, A4-I2, A5-C1, A6-N1]. When the child's letter is taken on a later card by a
   seed that cannot be remade, the app mints that setup naming no child, with a kit
   note (Brian, decision card 2026-10-05 14:20, "Mint without"; §4.6.1); seed P's
   letter taken the same way follows the same rule (*default*).
8. **SeedHammer fork seed-sitting features** (D14): the plan (plan id as 4 words,
   session number, seed count, letters in use), typed on the touchscreen [A7-M1,
   B12-N5]; typed seed words on the touchscreen; each
   seed's letter and the set check (count, distinct letters, letters in use) before
   engraving; words held in memory until every plate is checked; ms1 plates with the
   BIP-39 meaning (`entr`), never Coldcard's raw-master Codex32 form [A4-I3]; the typed
   read-back of each engraved plate on the touchscreen, compared with the held seed
   [A6-I5]; each plate's result code, shown only after its read-back passes, from the
   check-sheet word list the fork carries, and a summary screen of every code before
   the power-off prompt (§4.6.2); public plates printed in numbered, countable
   groups, so the step-7 spot-check can name "group 7" on the steel [B14-N3]; the
   ms1-plus-Standard-SeedQR plate layout, the QR
   encoded from the same held words that passed the read-back, with test vectors
   [A9-M1]; the session's image-check code demanded at plan entry and recomputed from
   the plan and its own CHIPID, read from OTP and converted to picotool's spelling with
   a shared test vector, and shown at plan entry (§4.4) [B10-I4, A11-M5, B11-M1]; NFC
   off while a secret is held; the NFC `lock-boot` OTP writer and the QA command
   removed from the Refugium build [P-E7]; every fork image sealed with no OTP rollback
   version and no TBYB flag (§4.4) (UI brainstorm ruling 2026-10-05 07:40Z, item 1)
   [R37-I4]; mr1 records in the systemwide container
   (§4.4). The honest fork firmware never writes flash, so nothing is erased by it:
   the user powers it off [A7-M2, B7-I3]. Later, feature by feature and only against `mr-codec`'s
   test vectors: loading a seed from its plate, `seat_records`' checks and the closing
   runs [A5-I2]. The SeedHammer has no camera [A5-I1].
9. (closed by D14, corrected in draft 8) Heir seeds between sittings: made as a
   Coldcard temporary seed (Seed Vault off) or on a spare device, exported and
   discarded in one go, so from engraving on they live only on their plate [A6-I1,
   A6-M10].
10. (closed) The app never generates seeds; seeds come from signers or dice, as mr1
    says [A3-I6].
11. (mr1 spec thread) `verify` with passphrases: the closing sitting needs the
    library's verify to take a passphrase, which the build's `mr verify` does not yet;
    mr's device-record fallback works meanwhile for seating, but not for a passphrased
    hot child's parent, whose record mint mr refuses until then (§4.6.5).
12. Other signer vendors' entropy advisories (Jade and any later device, after v1) are
    not yet checked; the Coldcard floor (§4.6.3) is set from Coldcard's own changelog
    [A4-C1].
13. (mr1 and ms1 spec threads, told 2026-10-04) Coldcard's "Import Codex32" reads an
    ms1 string as a raw master secret; recovery texts should say "type the words"
    [A4-I3]. Also the kit-note line on decoding an ms1 plate by hand (payload = 00 then
    the entropy: 33 bytes for a 24-word seed, 17 for 12, and mr1's 0x02 language form
    for other seeds) and on reading its Standard SeedQR (four digits per word, each the
    word's BIP-39 index), §4.6.3; the mr1 thread owns that wording, and mr1 has no QR
    text yet [A7-I4, A10-N3, B10-M10].
14. **Prerequisite for draft 23's build** (§4.1.1): mnemonic-refugium's API build
    (`design/SPEC_mr_codec_api.md` §5, P0 to P6), merged to master, and the GUI's
    `mr-codec` pin moved to that commit. At master 94757414 the API is specified, not
    built. Until then no draft 23 screen can call mr.

## Must-decide (draft 23)

Each item has more than one reasonable answer that the sources do not settle. The
sections above are written to each recommendation and mark the text *pending* with
the item's id (MD23-n); Brian rules, and a ruling other than the recommendation
changes only the sections that cite the item.

**Ruled 2026-10-19 (Brian: "All approved as recommended"): MD23-1 to
MD23-16 are each decided as (a); the *pending* marks elsewhere in this
draft now read as decided. Entropy correction (Brian 2026-10-19): the user
supplies entropy from a FILE, never on the command line; for `mr` that is
stdin redirected from the file (for example `mr create … < bacon.txt`),
since `mr` reads its secret lines from stdin.**

- **MD23-1 Where create's entropy enters.** (a) Nowhere in Refugium: each holder makes
  their seed on their own signer from typed words or dice, and Refugium takes only the
  public key record (D13 kept; `seeds`, `root`, `passphrase` empty) [§8.3]; (b) on a
  signet profile only, a seed field takes typed words (the API's `seeds`, in the secret
  widget), a D13 exception for signet, mainnet keeping D13; (c) typed seeds on every
  network (D13 reversed). **Recommend (a)**: it needs no exception to D13 or to
  §4.6.1's seed rule, and the entropy rule (typed, never generated) holds outside
  Refugium. Its cost: this round the records come from outside Refugium (a signer's
  export at the seat's path, which step 3 shows), since signer transport is not this
  round's; (b) would let the signet test wallets' words be typed straight
  in.
- **MD23-2 How create ends this round.** (a) Steps 1 to 5 only, every seed made by its
  holder, the card minted and shown, steps 6 to 9 disabled [§8.3]; (b) keep every §8.1
  gate, so no card can be minted until the SeedHammer fork and the Sitting image exist;
  (c) a signet-only shortcut that also marks the setup live without steps 6 to 8.
  **Recommend (a)**.
- **MD23-3 Step 3's engraver gate with no creator-made seed.** (a) Not asked: no seed
  sitting opens [§8.3]; (b) asked anyway. **Recommend (a)**: the CHIPID and revision
  id serve only the seed sitting.
- **MD23-4 mk1 strings.** (a) Show mr's `mk encode` lines; the holder makes the
  strings offline [§8.3]; (b) Refugium encodes them with `mk-codec` from those lines.
  **Recommend (a)**: `mint_mk1` is a library call that is not built (API spec §1.2
  OUT), and (b) would compose what the library should.
- **MD23-5 Storage without plan A5.** (a) Nothing stored; each session types its
  inputs again, and Core keeps the watch wallet [§4.2.1, §10.3, §12.1]; (b) an
  unencrypted file of the public inputs (card, plates, seat checks), which reveals
  every address of the setup to whoever reads it; (c) wait for A5. **Recommend (a)**. Superseded by design/SPEC_gui_save_load_v0.md: (c) "wait for A5" is what happened, with A5a's v0 file.
- **MD23-6 The watch wallet's name.** (a) `watch-` and the set id's first 8
  characters, so a later session finds it [§12.1]; (b) a name the holder types each
  time; (c) a name derived from the card digest. **Recommend (a)**: neutral (§4.2), and
  the same for a re-minted card, whose set id is the same.
- **MD23-7 Which member Receive hands out.** (a) Member (0, 0) only (epoch 0, slot 0),
  mr's own refusal standing when epoch 0 is not right [§12.2]; (b) the epoch
  `mr current` would pick, which needs an `api::current` call the API does not have (a
  cross-repo ask for mnemonic-refugium); (c) the holder picks epoch and slot.
  **Recommend (a)** this round and (b) as the next library ask: at today's signet tip,
  every preset's epoch 0 deadline is about 2042.
- **MD23-8 The receive index.** (a) The smallest index 0 to 999 whose address has
  received nothing, asked of Core [§12.2]; (b) plan A2's used-index store (not this
  round's). **Recommend (a)**.
- **MD23-9 An address with no signer check.** (a) On signet, show it and allow Copy,
  with mr's "check this address on a signer's screen" line and "This version cannot
  show it on a signer" in amber [§12.2]; (b) show no address until signer transport
  exists. **Recommend (a)**: Receive is this round's goal, and the address is derived
  twice (mr and Core) and compared.
- **MD23-10 "verify: passed, but" (seats not tied).** (a) Allow watching, amber, and
  repeat the line beside Receive [§12.1, §12.2]; (b) refuse to continue until every
  seat is tied. **Recommend (a)**: watching is harmless, and mr itself exits 0 there.
- **MD23-11 Send's inputs.** (a) Every confirmed output of one member, `add_inputs`
  false [§12.3]; (b) Core's coin selection over the whole wallet, which can mix members
  in one PSBT against §4.3. **Recommend (a)**.
- **MD23-12 The fee rate.** (a) Typed, 1 to 1,000 sat/vB, no default [§12.3]; (b) a
  default from `estimatesmartfee` (often empty on signet). **Recommend (a)**.
- **MD23-13 The PSBT file's form.** (a) BIP 174's binary file form, `.psbt` [§12.3];
  (b) base64 text. **Recommend (a)**.
- **MD23-14 Which spending path a PSBT is for.** (a) Only the path that spends at any
  time (`locktime` 0, Core's default sequence) [§12.3]; (b) also `after()` and
  `older()` paths, which need the locktime or sequence set per path. **Recommend (a)**
  this round. Amended 2026-12-14 (D9, Brian 2026-12-13: heir restore is GUI and signing device only): (b) for the owner-heir template
  once its lock is reached; other `after()` and `older()` paths stay (a). Amended 2026-12-21
  (FIX_heir_payment_1221): (b) for every heir's path as §12.3's `locktime` defines it; every `older()` path stays (a)
  (`rw-send-rest-path`). Amended 2026-12-24: (b) for a rest path as `SPEC_heir_send_restore.md` 3.1 defines it;
  every other `older()` path stays (a).
- **MD23-15 Where change goes.** Resolved by SP-10. Follow §12.3 for the
  destination epoch, fallback acknowledgement and address checks.
- **MD23-16 Restore's "why" question.** (a) Not asked this round [§12.1]: it decides
  only the spending wallet, which this round does not have; (b) asked, with only the
  "lost or compromised" path. **Recommend (a)**.

**Ruled 2026-10-19 (Brian), on the two decisions review r1 raised:**

- **MD23-17 Fee sizing for taproot members.** Send and sweeps ask `mr` for input weights
  at the source label's shape, epoch and slot before asking for an address. Without a usable
  answer they stop. Each input gets the largest weight eligible at the payment's height
  and block wait. The smallest eligible weight determines the upper end of the displayed rate.
  Keep one PSBT for all eligible signers. Strip only proven closed leaves before decoding it
  and check the remaining proofs against each coin. See `SPEC_taproot_send` R1–R7.
- **MD23-18 Manual mode** (r1 create I-1). **Decided: dropped this round.** Create
  offers Guided and Advanced only; the header switch shows Manual disabled with the
  reason "Manual (your own template) is not part of this version." (*default*: shown
  disabled rather than hidden, so the holder who read §8 learns it is deliberate)
  [§8.3 step 1]. `template` stays at its default. The review's reasons stand for a
  later round: a typed template needs `preset` decided, a timelocked one needs Δ and
  the anchor (`--delta-blocks`), and its seat map is in mr's stored order, which can
  differ from the typed one.

## Must-decide (draft 24)

Points Brian's rulings S1 to S3 (2026-10-19) left open. Each has more than one
reasonable answer; the sections above are written to the recommendation, which is
the text until Brian rules otherwise, and a ruling other than the recommendation
changes only the sections that cite the item.

- **MD24-1 Node not reachable at a Connect.** (a) Checks 1, 2, 2a and 3 give the one
  state Node not reachable, each with its own reason line (U1 to U5), as rows R1 to
  R4 and R12 do after a Connect [§4.2.1]; (b) a Connect keeps draft 23's separate
  states (Cookie unreadable, Not reachable, Starting, Wrong credentials), and only
  replies after a Connect give Node not reachable. **Recommend (a)**: S1 says "on ANY
  call", a Connect's calls included; one state means one effect and one Retry, while
  the reason line keeps each check's advice (and replaces draft 23's give-up text,
  which told a node that was only starting to "Start it").
- **MD24-2 Progress during a long import or rescan.** (a) None: every 2-second read
  goes (check 10's poll, item 5's Scanning re-read, item 6's progress poll on a
  second connection, and the retry after "Wallet already loading."); while an import
  or Refugium's own rescan runs, step 6 shows a fixed text and waits [§12.1 items 5
  and 6]; (b) keep item 6's progress poll on a second connection as part of the run.
  **Recommend (a)**: S1 says "No 2-second poll", and (b) brings back replies that
  arrive while a run's call is in flight (draft 23's D23-E6 class). Its cost: hours
  with no percentage. **Ruled (Brian 2026-10-19): (a), with a local elapsed-time
  display** (no Core call) and the text "Core is scanning; this can take hours; keep
  Refugium open." [§12.1 "Elapsed-time display", items 5a and 6, row E11; §12.2 items 3
  and 4; §4.2.1 "No background watching"].
- **MD24-3 One setup per session, and Create.** (a) S3 binds the watch wallet only:
  Create mints, and mints again after a change, as often as the holder likes, and a
  Minted card does not fix the session's setup [§8.3, §12.1]; (b) Create and Restore
  share the session's setup, so after a Mint Restore watches only that set id, and
  after a run Create may mint only the same set id; (c) a session does Create or
  Restore, not both. **Recommend (a)**: Create makes no watch wallet, keeps no
  session fact and has no side effect (API spec MD-5), so the classes S3 removes
  (per-wallet facts) never come from it; (b) and (c) would refuse a holder who fixes a
  typo after minting, or who checks a just-minted card in Restore. **Ruled (Brian
  2026-10-19): (a)**, with its justification in §12.1 "One setup per session".
- **MD24-4 Opening another setup.** (a) Close Refugium and open it again; no new
  control [§12.1 "One setup per session"]; (b) a "Start over" button that clears
  every value in memory and runs the start-up Connect again. **Recommend (a)**: the
  smallest that is safe: closing the process is the one reset that cannot leave a
  value behind, the close question (§8.3) already protects an unsaved Minted card,
  and the next session's run rescans by itself (ruling (B), S2); (b) needs its own
  question for an unsaved card and a list of every value it clears, which a later
  draft would have to keep complete. **Ruled (Brian 2026-10-19): (a)**, as decided.
- **MD24-5 When Balance and Receive read.** (a) When the screen opens and on
  Refresh, and never by itself, and only when a read can show something [§12.2];
  (b) only on Refresh: an opened screen says "Press Refresh". **Recommend (a)**:
  opening the screen is the holder's act, so it is within S1, and it shows fresh
  amounts at once; the "Read from Bitcoin Core at <hh:mm>" line says how old they
  are afterwards. **Ruled (Brian 2026-10-19): (a)**; §12.2 already says so.
- **MD24-6 When the session's setup is fixed.** (a) When the session's first run
  passes step 6's item 4 (its wallet is loaded and usable), so the holder may Check
  other cards before it, may press "Back" at the wallet-file screen without fixing
  anything, and may later change steps 2 to 4 and Check the same setup again (for
  example to add seat checks) [§12.1]; (b) at the first Check; (c) as (a), with steps
  2 to 4 locked from then on. **Recommend (a)**: (b) refuses a holder who checked the
  wrong card first, and (c) makes adding seat checks after "Checked, not every seat
  tied" need a new session, whose run then rescans the whole chain.
- **MD24-7 Core's "busy" replies.** (a) -4 "Wallet already loading." and -4 "Wallet
  is currently rescanning…" join row R8 (Core refused, with Retry), and item 5's
  `scanning` ends the run in Scanning, with "Check again"; draft 23's rows R5 and R7
  and item 5's 2-second wait go [§4.2.1, §12.1]; (b) keep R5's retry after 2 seconds
  and R7's wait for `scanning` to read false. **Recommend (a)**: (b) is a poll, which
  S1 removes, and Core's own message tells the holder to wait.
- **MD24-8 The tip for Create.** (a) Step 3's path line calls `api::create` at the
  session tip (the latest tip any job read) and makes no Core call; Mint is a job that
  reads the tip [§4.2.1, §8.3]; (b) the path line reads the tip, a job each time step
  3 opens and after each change to steps 1 and 2. **Recommend (a)**: every seat's path
  is `m/270028'/1'/<j>'` whatever the tip, so the path line needs a tip only because
  mr's create asks for one, and (b) adds a Core job to navigation; Mint keeps a fresh
  tip ("The tip", §4.2). Mint as a job is disabled while a Restore run is in progress.
- **MD24-9 Other error replies after a Connect** (row R10). (a) The job that got the
  reply ends with no result, its screen shows the error in place of its result, and
  its own button (Check, Mint, Refresh, Build PSBT) is enabled again; the node state
  stays Synced [§4.2.1, §12.1 row E24]; (b) draft 23's Node error state, whose Retry
  runs the checks. **Recommend (a)**: S1 keeps these replies to their own single row;
  draft 23's Retry ran check 10, which S1 removes, and (a) needs no node state of its
  own.
- **MD24-10 Send's sums.** (a) From lists the members' confirmed sums from Balance's
  latest read, Send reads nothing until "Build PSBT", Pay to is checked by Build only,
  and Build's own `listunspent` re-checks Amount [§12.3]; (b) Send reads `listunspent`
  when it opens, and checks Pay to when the field loses focus. **Recommend (a)**: S1
  names "Send's build" as Send's only call, and Send is shown only while Balance
  shows amounts, so its sums are Balance's.

Brian ruled MD24-2 to MD24-5 on 2026-10-19: MD24-2 as (a) with a local elapsed-time
display, MD24-3, MD24-4 and MD24-5 as recommended. The others follow from the rulings
and draft 23's text.

## 15. Fold table (draft 22)

Draft 22 folds the Minor and Nit findings of fold checks R17 (on draft 18), R18 (on
draft 19) and R19 (on draft 20). A finding that a later draft had already settled is
marked so. R19's ids are cited with an `R19-` prefix. It also carries the UI brainstorm
ruling of 2026-10-05 03:10Z on R18-M8(b), the plan cross-file edits and the re-checks
R20 to R33, the owner read of 45c3fe4, the reviews R35, R36, R37, R38, R39, R40 and R41 and
plan reviews R22's, R23's, R24's, R25's, PLAN-R26's and PLAN-R27's spec-side items with
the UI brainstorm rulings of 03:25Z, 03:40Z, 03:55Z, 04:00Z, 04:15Z (and its addendum),
04:30Z, 04:40Z, 04:55Z, 06:30Z, 06:45Z, 06:55Z, 07:00Z, 07:10Z, 07:15Z, 07:20Z, 07:25Z,
07:40Z, 07:45Z, 07:50Z, 08:05Z, 08:10Z, 08:15Z, 08:30Z, 08:35Z, 08:55Z and 09:20Z, Brian's
decisions, and the framework addendum's proposals to this spec under the UI brainstorm
thread's rulings relayed (UI brainstorm ruling 2026-10-05 06:36Z) [R40-N6] (sub-tables below; the
04:40Z and 04:55Z texts are verbatim in
`design/agent-reports/RULINGS-0440Z-0455Z-verbatim.md`). Some folds add rules the plan
already holds: the later-release check refuses an older release, and the image reads
nothing on its own stick past N (R17-M4) [R20-M6].

| Finding | Fold |
|---|---|
| R17-M1 stale Q35 gate | §4.4 "Blocker": sentence deleted |
| R17-M2 shopping list (T2, Apple Silicon, Secure Boot) | §4.6.2 "What you will need": the offline computer's line; the shim alternative is gone (draft 19) |
| R17-M3 erratum 6 leftovers | (a) §4.1 app crates: pack, open and digest; (b) §4.4 "Cleartext, checked by digest": refuses a blob that does not hold exactly the manifest's records in order |
| R17-M4 trailer mechanics | §4.6.2 "Getting it": (a) trailer found by its magic, must start at the signed N; (b) manifest and signature also published as separate files, per-OS commands, plus the verifier; (c) the image reads nothing past N on its stick; (d) a release version in the manifest, and the later-release check refuses an older one (as plan S3); (c) and (d) confirmed by UI brainstorm ruling 2026-10-05 03:25Z |
| R17-M5 precheck lacks white-label rows | §4.4 provisioning step 1 lists them (with R19-M6) |
| R17-M6 erratum 11 and 9 points | (a) §4.6.2 network refusal: no tunnel driver, built in or module (R20-M4), only `lo`, the plan tests it; (b) the guide asks for no network cable (out-of-band firmware); (c) USB-net, `thunderbolt_net` and `firewire-net` named, built-in drivers covered, ports left empty; (d) no longer applies: the shim route was dropped in draft 19, so the image carries no Secure Boot signatures (shim, GRUB, kernel) [R20-N2] |
| R17-M7 secret widget and accessibility | §10.1: the widget implements the opt-in exposure, masking and IME rules |
| R17-N1 "fixed in draft 18" marker | §14 item 5: "(built [P-E2])" |
| R17-N2 T2 reason incomplete | §4.6.2: external boot setting and the out-of-tree keyboard and trackpad driver (*inferred*) |
| R17-N3 trailer in §14; "the release hash" | §14 item 5 names the signed trailer; step 1's card shows the image hash and N (§4.6.2) |
| R17-N4 unverified facts | No text change. Core: `importdescriptors` handles multipath descriptors from v29.0 (absent in v28.0; bitcoin/bitcoin PR 22838, milestone 29.0, now cited in §4.2 [R20-N3]), so §4.2 stands. P-E2 (`--seat-lines` built) rests on the plan's recon |
| R17-N5 long lines | Rewrapped in §4.4 and §14 items 5 and 8; step 4's line is a table row and stays one line |
| R18-M1 Receive framing; step 9 refusal | §7 Receive: every hand-out re-tests at the current tip; reorder kind covers a later deposit or the current tip; step 9 handles a refusal as Receive does |
| R18-M2 `--open-slot` | Step 4: never stored; passed only after §10.2's confirmation at that hand-out, never on a §7a destination run. §12's read-back already stores none (draft 21) |
| R18-M3 step 4 overstatements | Step 4: the cap line shown only when the cap stops a row; a `create` lock-up refusal offers its consent in Advanced; consents from steps 1 and 4; "also on any upgrade" dropped |
| R18-M4 moves carry the consents; "new set" pointer | §11 and §7 "Move coins": destination `address` carries the recorded consents, never the four flags mr1 §7a step (2) excludes; §7 Receive points to §8.2 "Move to a new setup" |
| R18-M5 no hand-out call in §4.1 | §4.1 table: `hand_out` row |
| R18-M6 modem driver list | §4.6.2 network refusal: WWAN core and PCIe drivers, `sierra`, `usbserial`, `cdc_acm`, `cdc_wdm` named; "on a modem interface" dropped; none needed by a sitting |
| R18-M7 01:55 attribution | §4.6.2: Brian's ruling covers only "no driver bound counts as off"; the modem and `wwan` rule is *default* (R17-I4) |
| R18-M8 white-label placement; unrecorded revisions | (a) §4.4 expected OTP state: white-label rows before the Advanced clause. (b) Escalated to the brainstorm thread (with plan R2-B M-4), then folded per the UI brainstorm ruling 2026-10-05 03:10Z: §4.4 expected OTP state and provisioning step 1: an unrecorded board revision is refused ("cannot check this board revision yet"), not condemned, with no OTP write, key burn or seed; kept unprovisioned in the registry until its values are recorded |
| R18-N1 header omits the shim drop | Header, draft 19 note |
| R18-N2 long line | §4.6.2 network refusal rewrapped |
| R19-M1 replacement kit-note line | §7 Receive: mr's line with `--reorder-slot` added, other consents and the checked-to suffix kept |
| R19-M2 "not entered" vs "none needed"; one trigger | §7 Receive and §12: a "consents entered" mark; Receive asks before the first hand-out after a restore |
| R19-M3 other refusal kinds | §7 Receive: any other refusal shows mr's text and only the move (or re-entering the consent lines after a restore) |
| R19-M4 `--open-slot` read back at §12 | Already fixed in draft 21 (§12, [PLAN-R4-A-I1]); step 4 now says the same (R18-M2) |
| R19-M5 refused-range failure rows | §4.4 provisioning failures: refused erase, read or verify condemns; install row narrowed to a mismatch; image-check failures: refused range row |
| R19-M6 precheck lacks `FLASH_DEVINFO`; three copies | §4.4 provisioning step 1 and expected OTP state: all three `BOOT_FLAGS0` copies; image-check read list |
| R19-M7 Advanced-only ambiguity; retail precondition | §4.4 expected OTP state: `FLASH_DEVINFO` before the Advanced clause; a retail unit reads and erases the range without refusal (*inferred*, the plan confirms) |
| R19-N1 header order and hashes | Header: drafts 19 to 21 in order, each with its hash |
| R19-N2 hand-out prints | §7 Receive: every line mr's hand-out prints is shown with the address |
| R19-N3 long lines | §4.4 expected OTP state and §12 rewrapped; step 4's line is a table row |

Plan cross-file edits, asked by the plan's fold of the same round:

| Plan finding | Fold |
|---|---|
| plan R1-B M-11 stale Q35 gate | §4.4 "Blocker": sentence deleted (with R17-M1) |
| plan R1-B M-11 (b) top sector | §4.4 provisioning step 2 and the image check's expected map cite plan §3a |
| plan R5 m1 `--open-slot` line | §12: a line naming `--open-slot` stores nothing for that flag and keeps its other consents |
| plan R5 m2 replacement line | §7 Receive: the replacement line keeps any consent the row already holds (with R19-M1) |

Re-check R20 (`UI-R20-fold-check.md`: 0 C / 0 I / 6 M / 3 N) on draft 22:

| Finding | Fold |
|---|---|
| R20-M1 "consents entered" gate with lost kit notes | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:25Z: §7 Receive and §12: the mark is set at create for setups made in the app; after a restore Receive asks for the lines once, and "lines lost" or "none" sets the mark with no stored consent; at mr's refusal, "consent now" (Advanced) or the move only for `--reorder-slot` and `--lockup-slot`; never for `--lockup-no-window` (window guard CONFIRMED by the 03:25Z ruling: short-window handling or the move, per R18-I1) or `--open-slot` (§10.2 at each hand-out); re-entering the kit-note lines is always a further way back |
| R20-M2 source of the board revision; image-check case | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:25Z: §4.4 expected OTP state: a revision is (silicon revision from `picotool info -a`, board version from the white label); the whole recorded row set is compared; an unrecorded board version is refused, later decided by a genuine retail read; a provisioned board is checked against the revision recorded for its CHIPID (different: condemned; CHIPID not in the registry: unknown engraver); this sentence is replaced by the 03:40Z ruling (R21-I1 row). The rehearsal-profile clause is not added, since the spec does not discuss that profile |
| R20-M3 "the registry" undefined | §4.4: the online app's engraver registry (CHIPID and state, plan A9); "no record needs keeping" now reads as no record of a unit's own values, the per-revision values being shared reference data. No outcome changed |
| R20-M4 tunnel modules | §4.6.2 network refusal: no tunnel driver, built in or as a module, with the fallback interfaces each creates (kernel source: `ipip.c`, `sit.c`, `ip6_tunnel.c`, `ip_gre.c`, `ip6_gre.c`, `ip_vti.c`, `ip6_vti.c`). What is refused is unchanged |
| R20-M5 step 4 lock-up consent offer | Sent to the UI brainstorm thread; confirmed by UI brainstorm ruling 2026-10-05 03:25Z: step 4 keeps the Advanced offer and restores R18-M3(b)'s opening dates and safe gap |
| R20-M6 header and §15 intro | Header's Draft 22 note names the 03:10Z ruling, the plan cross-file edits and R20; §15 intro names them and the new rollback and past-N rules |
| R20-N1 long lines | Rewrapped in §4.4 (image check, digest) and §14 item 5 |
| R20-N2 "no signatures" | §15 R17-M6 row: no Secure Boot signatures (shim, GRUB, kernel) |
| R20-N3 Core 29.0 citation | §4.2 cites bitcoin/bitcoin PR 22838, milestone 29.0 |

Re-check R21 (`UI-R21-fold-check.md`: 0 C / 1 I / 4 M / 2 N) on draft 22, with plan
review R8 (`PLAN-R8.md`):

| Finding | Fold |
|---|---|
| R21-I1 provisioned-board revision has no data path; registry contents | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:40Z, replacing the 03:25Z sentence on provisioned boards: §4.4 expected OTP state: the image check compares the whole row set for the pair it reads with the recorded retail row sets shipped in the signed Sitting release (no registry lookup offline), and a fork-keyed board with an unrecorded pair is condemned; the pair goes on the check sheet beside the CHIPID and is shown by the image check (a different pair for the same CHIPID: condemned); the registry holds each engraver's CHIPID, pair and state; reference units and later releases carrying new pairs; precheck order (revision-independent rows, then the pair, then per-revision rows); exposure question at the precheck only for a CHIPID that has taken seeds |
| R21-M1 "unknown engraver" points at a row that does not say it | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:40Z: the term is dropped; a CHIPID that is not the check sheet's follows the image check's CHIPID row |
| R21-M2 "handled the same way" ambiguous | §4.4 expected OTP state: a white label claiming an unrecorded board version is such a pair, refused at the precheck, not condemned; the ambiguous sentence is removed |
| R21-M3 plan S1 tunnel modules | Plan-side: plan R8 table |
| R21-M4 plan half of R20-M5 | Plan-side: plan R8 table |
| R21-N1 rewrap leftovers | §4.4 expected OTP state, the digest bullet, §4.6.2 "Later releases" and §12 rewrapped |
| R21-N2 plan erratum 7 "board revision" | Plan-side: plan R8 table |
| plan R8-M4 provisioning step 1 "may still engrave public plates" | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:40Z: the clause is removed; condemned (precheck fault, state change between reads), not provisioned (unrecorded pair, engraves nothing) and retired (key row or flag bit failing, install that keeps failing; may still engrave public plates) in step 1, the failure rows and "Retired" |

Re-check R22 (`UI-R22-fold-check.md`: 0 C / 0 I / 7 M / 4 N) on draft 22, with plan
review R9 (`PLAN-R9.md`):

| Finding | Fold |
|---|---|
| R22-M1 precheck exposure question needs online registry data | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:55Z: §4.4 "Retired": whenever the user records a condemned outcome for a CHIPID, the online app asks the exposure question if its registry shows the CHIPID has taken seeds, else records it condemned without asking; step 1 points there |
| R22-M2 / plan R9-N5 "no record" and registry "only" | §4.4 expected OTP state: no record of a unit's OTP row values needs keeping; its pair is on the check sheet; the registry holds CHIPID, pair, state and whether it has taken seeds in a Refugium session. No outcome changed |
| R22-M3 no step enters the pair into the online app | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:55Z: §4.4 CHIPID paragraph: the offline computer shows CHIPID and pair with check characters over both; the user writes both on the check sheet and types both into the online app, which stores the pair; a holder's CHIPID report carries the pair; §4.6.2 check sheet |
| R22-M4 image-check failure rows for the pair outcomes | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:55Z: §4.4 image-check Failures, each a fixed-menu pick: (a) a fixed or revision row differs, folded into the OTP-mismatch row; (b) a different pair for the same CHIPID: condemned, exposure as for any OTP mismatch; a pair unknown to the running release: refused, not condemned |
| R22-M5 CHIPID comparison vs the automatic OTP verdict | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:55Z: §4.4 expected OTP state and image check: CHIPID and pair shown first, compared by the user before any verdict; a different CHIPID gives no verdict; every engraver, boards keyed before Refugium included, goes through Refugium's provisioning; rows split into fixed rows (retail and provisioned values) and revision rows (reference data per pair) |
| R22-M6 "BOOTSEL not seen" allows public plates | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:55Z: §4.4 provisioning failures: the unit stays unprovisioned and engraves nothing, "Use another SeedHammer, or a helper who can reach the button" |
| R22-M7 precheck message | §4.4 provisioning step 1: "Someone has changed this SeedHammer" with the condemned text |
| R22-N1 rewrap leftovers | §4.4 expected OTP state, §4.6.2 "Later releases" and step 1 rewrapped |
| R22-N2 plan §0 baseline row | Plan-side: plan R9 table |
| R22-N3 reference-unit wording; "never its own reference" | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 03:55Z: §4.4: a pair is recorded only when two independent reads agree on every revision row; no write since retail may touch a revision row; a unit may be one of the two reads; a new sealed unit makes up the second read; this replaces the 03:40Z reference rule |
| R22-N4 later releases omit new pair records | §4.6.2 "Later releases" lists recorded retail row sets for new board revisions |
| E4 fork key (Brian 2026-10-05 03:40Z, card plus message) | Superseded by the 03:51Z row below |
| New SeedHammers for v1 (Brian, decision card 2026-10-05 03:51Z) | §4.4 expected OTP state: slot 1 holds the fork release key hash the Sitting release pins (recorded in the hardware inventory); one pinned key per release, no release accepts two; the `846aa289…` fingerprint and the "if the Refugium fork keeps that key" conditional dropped. Provisioning step 1: slot 1 empty, or the pinned hash with its valid bit clear (an interrupted run). Step 3: #1 to #3 stay development boards. Image check paragraph: the clause on boards keyed before Refugium replaced |
| Coldcard only in v1 (Brian, decision card 2026-10-05 03:41Z) | Scope cut; every place touched: §4.1 table `create_plan` ("Jade" dropped from the signer warnings); §4.3 Coldcard bullet (Jade's limits, testnet mode and BIP 388 registration removed; "Coldcard is the only signer in v1; Jade and other devices are later (§13)"); §4.3 "Jade PIN server" bullet removed; §4.3 wallet names (Jade's 15-character limit); §4.3 channels (Jade's); §4.3 address view (Jade's route); §4.4 QR "Readers in v1" (Coldcard Q only); §4.6.2 shopping list (signers line); §4.6.3 item 4 "Type it into the SeedHammer" (Jade's words note); §4.6.3 item 6 (Jade device-slot bullet removed); §4.6.3 "Resume" (Jade's View Secret and Jade seed); §4.6.4 "Making it" (Jade's BIP-85 menu); §8 step 1 (`-tr` note); §8 step 3 (Jade failure row); §8 step 4 (Jade registration count); §13 (Jade and its PIN-server question after v1); §14 item 3 (settled: Jade deferred past v1); §14 item 5 (Jade prerequisite removed); §14 item 12 (Jade's advisory after v1). Historical §15 rows unchanged |

Re-check R23 (`UI-R23-fold-check.md`: 0 C / 0 I / 5 M / 5 N) on draft 22, with plan
review R10 (`PLAN-R10.md`) and the UI brainstorm ruling of 2026-10-05 04:00Z:

| Finding | Fold |
|---|---|
| R23-M1 / plan R10-M8 slot 1 conditional and fingerprint | Already fixed by the 03:51Z fold (row above): slot 1 holds the pinned fork release key hash; no conditional, no fingerprint |
| R23-M2 "CHIPID" where the pair goes with it | "CHIPID and pair" wherever the user types, reports or returns it: §4.4 holder guide order and provisioning step 6; §4.6.2 Channels typed returns; §8 step 3 row; §8.1 step 3 gate; §8.2 abandon list; §10.1 residual trust |
| R23-M3 fixed and revision rows split per bit | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:00Z: §4.4 expected OTP state: the split is per bit; an unclassified bit is fail-closed at its retail value; the bit table is plan §3b [R24-M1], sourced as R24-M2's row states; the fail-closed rule is replaced by 04:15Z item 4 below |
| R23-M4 condemned outcome offline vs online | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:00Z: §4.4 "Retired" and the OTP-mismatch row: the offline row shows the verdict and the custody instruction; the online app records the outcome and asks the exposure question only if the CHIPID took seeds; for a rogue key the image-suspect follow-up ("get the Sitting image again by another route, and report the release") appears in both, whatever the registry says |
| R23-M5 image-check failure rows | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:00Z: §4.4 image-check Failures: (a) and (b) in the one OTP-mismatch row with its exposure rule and menu pick; the separate (b) row removed; "pair unknown to this release" (refused) keeps its own pick; new row "BOOTSEL not seen": no seed and no plates, "Check the button route and cable; if it keeps failing, use another provisioned SeedHammer" |
| R23-N1 step 1 double citation | §4.4 provisioning step 1 cites "UI brainstorm rulings 2026-10-05 03:40Z and 03:55Z" once; CHIPID paragraph, check-sheet item, holder guide, step 6, "Retired", "Making it", Channels and §10.1 rewrapped |
| R23-N2 "Retired" list of condemned causes | §4.4 "Retired" adds a pair that differs from the check sheet for the same CHIPID and a flash range the boot ROM refuses |
| R23-N3 later releases drop pair records | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:00Z: §4.6.2 "Later releases": pair records are append-only; each release carries every earlier release's records |
| R23-N4 plan-side | Plan-side: plan R10 table |
| R23-N5 Q's BIP-85 path; "another signer model" | §4.6.4 "Making it": Coldcard Q path Advanced/Tools > Derive Seeds (BIP-85) (verified, Coldcard firmware `shared/flow.py`); §8 step 8 offers another Coldcard model (Mk4, Mk5, Q) |
| 04:00Z item 3 interrupted run | §4.4 provisioning step 1: the precheck accepts exactly the retail state or any prefix of provisioning's writes in their fixed order; anything else condemns |
| 04:00Z item 7 Coldcard models | §4.3 Coldcard bullet: each listed model on the stated EDGE floor (§4.6.3) is confirmed by plan H0; a model H0 cannot confirm is removed from the v1 list |

Re-check R24 (`UI-R24-fold-check.md`: 0 C / 1 I / 4 M / 6 N) on draft 22, with plan
review R11 (`PLAN-R11.md`) and the UI brainstorm ruling of 2026-10-05 04:15Z:

| Finding | Fold |
|---|---|
| R24-I1 one OTP-mismatch pick cannot carry "rogue key" | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:15Z: §4.4 image check: one OTP-mismatch row with three sub-ids, each its own pick: (i) rogue key (exposure by itself, every seed since provisioning, image-suspect follow-up), (ii) unknown image or refused flash range (their existing rule, unchanged; both flash rows point to it), (iii) any other OTP difference, (a) and (b) included (the exposure question, from the last passing check); the offline row shows the sub-id by name, the online menu asks for it, "Not sure" is (i); "Retired" handles exposure by sub-id |
| R24-M1 bit table is plan §3b | §4.4 expected OTP state cites plan §3b; the R23-M3 row above corrected |
| R24-M2 / plan R11-M1 bit-table source | Per UI brainstorm ruling 2026-10-05 04:00Z, sourcing note: §4.4 expected OTP state: bit positions from pico-sdk `otp_data.h` (master 079c6f3); plan H0 checks the table against the RP2350 datasheet's OTP section before S4 ships; any difference is filed as a spec change |
| R24-M3 prefix rule without continuations | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:15Z: §4.4 step 1: the fixed order (key rows, `KEY_VALID`, image install, `DISABLE_OTP_BOOT` ×3, Advanced `KEY_INVALID`, page locks), prefixes counted per row write, a step resumable when its set bits lie inside its target, a set bit outside condemns, a set valid bit with another key is a rogue key, the complete sequence goes to the image check; step 3: partly written key rows completed, and a new branch for the pinned hash with its valid bit already set (step done); step 5: the page-lock write, only where provisioned differs from retail (removed if H0 confirms they are equal) |
| R24-M4 plan S4 "refused" for a foreign slot-1 hash | Plan-side: plan R11 table |
| R24-N1 whitespace-only line in the image-check Failures | Removed |
| R24-N2 append-only sentence inside the "Later releases" parenthesis | Moved after the parenthesised sentence in §4.6.2; paragraph rewrapped |
| R24-N3 step 1 retail list includes the pinned hash | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:15Z: §4.4 step 1: retail is slot 1 empty; the pinned hash is a prefix |
| R24-N4 rewrap fragments and over-width lines | §4.6.2 Channels, §8.1 step 3, §8.2 abandon list and §10.1 residual trust rewrapped |
| R24-N5 step 8 offers the refusing model | §8 step 8: another of the v1 Coldcard models (Mk4, Mk5, Q), never the model that refused |
| R24-N6 §8 step 6 "SeedHammer not seen in BOOTSEL" has no next action | §8 step 6: no payload is written; "Check the button route and cable; if it keeps failing, use another provisioned SeedHammer", as at the image check (step 6 runs on a provisioned SeedHammer) |
| 04:15Z item 4 unclassified bits (plan R11-M6) | §4.4 expected OTP state: an unclassified bit is a revision bit (recorded per pair, never written, not fixed at retail; a new retail revision differing in one is an unrecorded pair, refused); replaces 04:00Z's fail-closed sentence. Reference reads: the two reads define every revision bit; #1 to #3 qualify; on disagreement a third sealed unit, then Brian |
| 04:15Z item 5 retired fork keys (plan R11-M7) (superseded: removed by 04:40Z, R26-I1) [owner N4] | §4.4 fixed rows: a later release may retire earlier fork keys by listing their hashes in its signed data; image check: a new row, slot 1 holding a retired key is retired, "Provisioned for an earlier fork key; it can no longer take seeds", no public plates; any other slot-1 key is (i); "Retired" carries the exception; §4.6.2 "Later releases" carries the retired-keys list; §13: moving engravers to a new key in slot 2 is a later design item for Brian |

Re-check R25 (`UI-R25-fold-check.md`: 0 C / 1 I / 5 M / 7 N) on draft 22, with plan
review R12 (`PLAN-R12.md`), the UI brainstorm ruling of 2026-10-05 04:15Z (addendum) and
the UI brainstorm ruling of 2026-10-05 04:30Z:

| Finding | Fold |
|---|---|
| R25-I1 retired-key row has no precedence | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:30Z: §4.4 precheck and the image check's retired-key row: Retired (earlier key) applies only when every other row is at its expected (earlier release's provisioned) value, slots 2 and 3 empty and every fixed and revision bit as expected; otherwise a rogue key is (i), any other mismatch (iii); "Retired" paragraph says "with nothing else wrong" |
| R25-M1 resume rule per row vs revision bits | §4.4 step 1: "every fixed bit already set in the rows it writes"; a fixed bit outside the target condemns; revision bits in those rows compared as revision bits against the pair's record, after the pair check; "fixed bits" for "fixed rows" |
| R25-M2 sub-id (ii) circular | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:30Z: §4.4 (ii) defined in full: an unknown image in flash or a refused flash range; exposure by itself, every seed since the last passing image check of the CHIPID (none if the registry shows none); the image-suspect follow-up always, offline and online; both flash rows say "sub-id (ii)"; "Retired" paragraph: (i) and (ii) decide exposure by themselves, follow-up for both |
| R25-M3 plan S4 fail-closed sentence | Plan-side: plan R12 table |
| R25-M4 plan S4/A9 exposure question for every condemned CHIPID | Plan-side: plan R12 table |
| R25-M5 plan S4 Done-when contradiction on a retired key | Plan-side: plan R12 table |
| R25-N1 boot-key rows are ECC rows | §4.4 step 1 and step 3: partly written key rows compared and completed as the raw row, ECC bits included (*inferred* until plan S4 confirms the tool); ECC verified, pico-sdk `otp_data.h` (`OTP_DATA_BOOTKEY0_0`: "Bits 15:0 of SHA-256 hash of boot key 0 (ECC)") |
| R25-N2 retired key with its valid bit clear | Folded per UI brainstorm ruling 2026-10-05 04:15Z, addendum: §4.4 step 1: key rows exactly matching a hash on the release's retired list, valid bit set or clear, are refused, "Provisioned for an earlier fork key", nothing written, recorded retired with its own pick, and the online app asks no exposure question; any other non-empty slot 1 stays (i) |
| R25-N3 manifest omits the retired-key list | §4.6.2: the manifest list names the retired fork key hashes; "read only from the signed manifest" names the retired-key list |
| R25-N4 step 8 hard-codes the models | §8 step 8: "another of the v1 Coldcard models H0 confirmed (§4.3), never the model that refused" |
| R25-N5 precheck faults have no sub-id | Sent to the UI brainstorm thread; folded per UI brainstorm ruling 2026-10-05 04:30Z: §4.4 step 1: precheck faults shown by sub-id in the offline row: key fault (i), refused flash range (ii), any other fixed-bit fault (iii); online handling as at the image check; the provisioning failure row for a refused range names (ii) |
| R25-N6 generic "Retired" text vs retired-key outcome | §4.4 "Retired": the retired-key outcome shows its own text and engraves nothing, public plates included |
| R25-N7 plan §9 item 13 lacks S7b | Plan-side: plan R12 table |
| 04:30Z item 4 two retired states | §4.4 "Retired": "Retired (public plates)" (provisioning failed or install kept failing) and "Retired (earlier key)" (engraves nothing), each a registry state with its own pick; the image check's pick renamed "Retired (earlier key)"; the retired-key test is a fixed-bit test before the pair |
| 04:30Z item 7 revision-bit variants | §4.4 reference data and step 1: at the precheck, clean fixed bits with revision bits differing from the record are refused, "This board's revision rows differ from the record; cannot check it yet"; the registry notes the variant, recorded only under the two-read rule keyed by its full revision-bit set; at the image check any change is (iii); replaces the precheck half of the 03:10Z rule |

Re-check R26 (`UI-R26-fold-check.md`: 0 C / 2 I / 3 M / 6 N) on draft 22, with plan
review R13 (`PLAN-R13.md`) and the UI brainstorm ruling of 2026-10-05 04:40Z. That ruling
removes the retired-key outcome from v1 and replaces the pair and its variants with one
revision id, so the R25, 04:15Z-item-5, addendum and 04:30Z-item-2/4 rows above describe
text that is now gone, as do the 04:30Z item 7 row (revision-bit variants), the 04:15Z
item 4 row ("recorded per pair") and every earlier row using "pair" or "variant" (R21-M2,
R22-M2 to M5, R22-N3, R23-M2, R23-N2, R23-N3 among them); they stay as history [R27-N1].

| Finding | Fold |
|---|---|
| R26-I1 "and no flash mismatch" beyond 04:30Z | Clause removed from the image check's retired-key row; flash handling for a retired key sent to the brainstorm thread. Sent to the UI brainstorm thread; settled by UI brainstorm ruling 2026-10-05 04:40Z: the retired-key row, the "Retired (earlier key)" state and its picks are removed; any slot-1 key other than the pinned hash is (i); rotation (retired-key outcome with its precedence and flash rules, and the slot-2 move) is one §13 item |
| R26-I2 revision variants unchecked at the image check | Sent to the UI brainstorm thread; settled by UI brainstorm ruling 2026-10-05 04:40Z: §4.4: the revision id, a short hash over silicon revision, white-label board version and the full revision-bit set; reference data keyed by it; two-read rule per id; the CHIPID paragraph, check sheet (§4.6.3), online entry and holder report carry CHIPID and revision id with check characters; the image check computes and shows it; same CHIPID with a different id is (iii); an unknown id is refused. "Pair" and "variant" swept from all live text |
| R26-M1 precheck precedence for a retired key | Sent to the UI brainstorm thread; settled by UI brainstorm ruling 2026-10-05 04:40Z: no retired-key outcome in v1; the precheck's retired-list rule and its precedence sentence removed |
| R26-M2 Retired (earlier key) text drops the custody rule | Sent to the UI brainstorm thread; settled by UI brainstorm ruling 2026-10-05 04:40Z: moot, the state is removed; the one Retired text keeps the custody rule |
| R26-M3 / plan R13-M4 two precheck refusals (superseded: two picks, R27-N3) [owner M1] | Sent to the UI brainstorm thread; settled by UI brainstorm ruling 2026-10-05 04:40Z: one precheck outcome "refused: revision unknown", one pick, recorded online as unprovisioned with the revision id noted; the image check's unknown-id row uses the same pick |
| R26-N1 §15 R25-I1 row vs spec text | Superseded: the text the row describes is removed by 04:40Z; this table records the removal |
| R26-N2 order of retired test vs "pair unknown" at the image check | Folded, then removed with the retired-key row by 04:40Z |
| R26-N3 generic retired wording | Folded as "Retired (public plates)", then simplified by 04:40Z: with no retired-key state, v1 has one state, **Retired** (public plates may still be engraved), with its own pick |
| R26-N4 pick name "Retired (earlier key)" | Moot: the state and its pick are removed by 04:40Z |
| R26-N5 "a key fault is (i)" broader than (i) | Sent to the UI brainstorm thread; settled by UI brainstorm ruling 2026-10-05 04:40Z: §4.4 step 1 and (i): any key fault, a valid bit without a matching hash included, is (i), and so is a state change between reads |
| R26-N6 picotool ECC rows | §4.4 step 1: picotool 2.3.1 `otp set` refuses an ECC write to a partly written row ("Cannot modify OTP ECC row(s)"), so completion is a raw write of the full target value; still *inferred* until S4 |
| plan R13-N7 manifest list | §4.6.2: the manifest names the pinned fork key hash, a retired fork key hash list (empty in v1) and the reference data keyed by revision id; "read only from the signed manifest" names the reference data |
| 04:40Z A manifest and §13 | §4.6.2 "Later releases": the retired-key list stays empty in v1, kept for later releases; §13: one rotation item replaces the slot-2 item |

Re-check R27 (`UI-R27-fold-check.md`: 0 C / 0 I / 2 M / 5 N) on draft 22, with plan
review R14's N5 (`PLAN-R14.md`) and the UI brainstorm ruling 2026-10-05 04:40Z
(refinement: the recording rule, the R27-M2 ruling and the R14-M1 image-check ruling)
[R28-N3]. The R26-I2 "short hash" and R26-M3 "same pick" wording above is superseded by
it; those rows stay as history [R28-N5]:

| Finding | Fold |
|---|---|
| R27-M1 / plan R14-N5 image-check order | §4.4 image-check paragraph: (b) first (a revision id that differs from the check sheet is condemned, sub-id (iii), even when also unknown to the release), then the revision-unknown refusal, then (a); the Failures row is qualified "a revision id that matches the check sheet" |
| R27-M2 known id with different revision rows | Folded per UI brainstorm ruling 2026-10-05 04:40Z (R27-M2 ruling): §4.4: the precheck refuses a known id whose revision rows differ from its reference as Refused: revision unknown; at the image check the same mismatch is (a), sub-id (iii); the id is at least 64 bits of SHA-256 over the canonical revision-bit encoding (plan §3b), shown in the same form as the CHIPID check characters; recording refuses an id already recorded with different revision rows |
| Recording rule (refinement) | Folded per UI brainstorm ruling 2026-10-05 04:40Z: §4.4: an id is recorded once two qualifying units produce that exact id; different ids are different revisions, each needing its own second read; no third-unit step; Brian rules only when no second unit with an id can be found and it blocks a phase (plan S7, for #4). §4.6.2 and §13 hold no two-read text, so nothing changed there |
| R27-N1 R26 preamble history list | The R26 preamble names the 04:30Z item 7 row, the 04:15Z item 4 row and the earlier "pair" and "variant" rows as history |
| R27-N2 header history wording | The header's Draft 22 note adds that "pair" is now the revision id, the two retired states one Retired state, and v1 has no retired-key outcome |
| R27-N3 one pick, two texts | Folded per UI brainstorm ruling 2026-10-05 04:40Z (R14-M1 ruling), not unified: two outcomes, each its own pick. Precheck: **Refused: revision unknown**, "This Sitting release cannot check this board's revision yet", recorded unprovisioned with the revision id noted. Image check: **Image check: revision unknown**, "This Sitting release does not know this board's revision; use the release this SeedHammer was provisioned with, or a later one", no seed and no plates, registry state unchanged with the revision id noted |
| R27-N4 / plan R14-N5 "(sub-id (i))" placement; "refusing" in steps 3 and 5 | §4.4 provisioning Failures: "a precheck fault (by its sub-id), or the state changed between reads (sub-id (i))"; steps 3 and 5: any change condemns the engraver, sub-id (i) |
| R27-N5 (i)'s explanation | §4.4 (i): "a BOOTSEL host changed the key state or the OTP (burned a key, set a valid bit without a matching hash, or wrote between reads)" |
| UI brainstorm ruling 2026-10-05 04:40Z (refinement), Reading 1 | Confirmed: one Retired state with its own pick; §4.4 already says so, no change [R28-N4] |

Re-check R28 (`UI-R28-fold-check.md`: 0 C / 0 I / 3 M / 5 N) on draft 22, with plan
review R15's N1 (`PLAN-R15.md`) and the UI brainstorm ruling 2026-10-05 04:55Z on plan
R15-I1. The R27-M2 row's id wording and the R27-N4 row's "any change condemns" are
superseded by it; those rows stay as history [R29-N3].

| Finding | Fold |
|---|---|
| R28-M1 known id with different rows told to wait | §4.4 revision-id paragraph and provisioning Failures: "until a record arrives" and "once its revision id is recorded" now cover only an id with no record; a known id whose revision rows differ from its reference is never recorded for those rows, so that board stays unprovisioned under every release |
| R28-M2 steps 3 and 5 condemn on a CHIPID change | Reverts the R27-N4 overreach: steps 3 and 5 and the provisioning Failures: a different CHIPID between reads stops provisioning with no verdict, as the image check's CHIPID row; a change in the OTP state of the same CHIPID condemns as (i) (UI brainstorm ruling 2026-10-05 04:40Z, part D, confirmed by 04:55Z) |
| R28-M3 "Retired" sentence covers both refusals | §4.4 "Retired": the sentence names only the precheck's Refused: revision unknown (not provisioned); Image check: revision unknown leaves the registry state as it is |
| R28-N1 id wording vs plan §3b | §4.4: "the first 64 bits of SHA-256 over the canonical revision encoding plan §3b defines (silicon revision, board version and revision-bit set)" |
| R28-N2 "no third-unit step" citation | §4.4: "the UI brainstorm ruling 2026-10-05 04:40Z (refinement) replaces 04:15Z's third-unit step" |
| R28-N3 R27 preamble cites a scratchpad file | The R27 preamble cites "UI brainstorm ruling 2026-10-05 04:40Z (refinement)" and is rewrapped |
| R28-N4 Reading 1 row; R14-N5 in the R27-N4 row | R27 table: a row for Reading 1 (one Retired state confirmed, no text change); the R27-N4 row's label names plan R14-N5 |
| R28-N5 R26-I2 and R26-M3 rows superseded | The R27 preamble marks the R26-I2 "short hash" and R26-M3 "same pick" wording as superseded history |
| plan R15-N1 what Brian rules on | §4.4: the one exception to the two-unit rule is Brian's ruling, only when no second unit with an id can be found and that blocks a phase (plan S7, for #4), on whether that phase may proceed with the single-unit id |
| UI brainstorm ruling 2026-10-05 04:55Z (plan R15-I1) id display form | §4.4: the id's byte-exact encoding, vectors and display form are plan §3b's; the silicon revision is §3b's token (`A` and the boot ROM's version byte at 0x13), never picotool's printed text (folded by R29-I1); the spec refers to §3b and no longer says "the same form as the CHIPID check characters" |
| UI brainstorm ruling 2026-10-05 04:55Z raw inputs as the primary record | §4.4: the reference record's primary content is the raw inputs (every row read, every copy); ids are derived and recomputed if the definition changes before S7 is signed; nothing freezes until then |
| UI brainstorm ruling 2026-10-05 04:55Z unreadable revision row at the precheck | §4.4 step 1's sub-id list and the provisioning Failures: an unreadable revision row condemns as (iii); H0 confirms a retail unit reads every compared row, else a spec change before S4 ships |
| UI brainstorm ruling 2026-10-05 04:55Z R28-M2 revert | Confirmed: a different CHIPID between reads stops provisioning with no verdict; an OTP change on the same CHIPID is (i) |

Re-check R29 (`UI-R29-fold-check.md`: 0 C / 1 I / 2 M / 6 N) on draft 22, with the UI
brainstorm ruling 2026-10-05 04:55Z, its addendum and its R16 rulings (plan review R16,
`PLAN-R16.md`). The R28 table's plan R15-N1 row ("may proceed with the single-unit id")
is superseded by R29-M1; it stays as history [R30-N3]:

| Finding | Fold |
|---|---|
| R29-I1 silicon revision as picotool's text | Folded per UI brainstorm ruling 2026-10-05 04:55Z (brainstorm-approved): §4.4: the silicon revision is plan §3b's token (`A` and the boot ROM's version byte at 0x13, read in BOOTSEL), never picotool's printed text and never the white-label structure; the 04:55Z display-form row above updated |
| R29-M1 Brian's exception and the recording rule | Brainstorm-approved wording: §4.4: an id is recorded once two qualifying units produce it, "or by Brian's typed ruling below"; a single-read record for #4 happens only on Brian's typed ruling naming #4's CHIPID and the revision id, recorded as a named exception in the reference record, never a default; otherwise the phase waits |
| R29-M2 precheck order | §4.4 step 1: reads every row first, shows the CHIPID, evaluates the fixed bits, then computes the revision id and shows it beside the CHIPID; an unreadable revision row leaves no id and condemns as (iii), after the fixed bits (so a rogue key with an unreadable row is (i)) |
| R29-N1 recording refusal inputs | §4.4: "with different inputs (silicon revision, board version or revision rows)" |
| R29-N2 stale *inferred* | §4.4: the sealed-unit step cites plan H0; "*inferred* until the plan records them" dropped |
| R29-N3 R27 rows superseded | The R28 preamble marks the R27-M2 id wording and the R27-N4 "any change condemns" as history |
| R29-N4 CHIPID split citation | §4.4 steps 3 and 5 and the provisioning Failures cite "UI brainstorm ruling 2026-10-05 04:40Z, part D, confirmed by 04:55Z" |
| R29-N5 written form of the revision id | §4.6.3 check sheet: "its revision id (16 characters, written like the CHIPID, plan §3b)" |
| R29-N6 unqualified "state change between reads" | §4.4 step 1's sub-id list, "Retired" and (i): "an OTP state change on the same CHIPID between reads" |
| UI brainstorm ruling 2026-10-05 04:55Z addendum, redundant copies | §4.4: the id emits every redundant copy raw, as its own row, never a combined value, so copies that disagree always change the id |
| R16 mirror (UI brainstorm ruling 2026-10-05 04:55Z, R16-I1 and R16-M2) white-label pointer into a fixed or written row; ECC rows in the id | §4.4 revision-id paragraph, step 1 and the provisioning Failures: at the precheck, a white-label pointer, or any string it reaches, landing in a plan §3b fixed row or any row provisioning writes is Refused: revision unknown; H0 confirms retail units never point there; it cannot arise at the image check. The spec does not say how ECC rows enter the id, so it keeps "plan §3b defines" (§3b hashes them as full raw 24 bits) |

Re-check R30 (`UI-R30-fold-check.md`: 0 C / 0 I / 4 M / 5 N) on draft 22, with the UI
brainstorm ruling 2026-10-05 04:55Z, its second addendum and its R30-M2 and R17-M1
rulings (plan review R17, `PLAN-R17.md`). The R29 table's "R16 mirror" row ("plan §3b
fixed row") and the R28 table's "raw inputs as the primary record" row are superseded by
R30-N2 and R30-M1 (itself corrected by R31-M1); they stay as history [R31-N4].

| Finding | Fold |
|---|---|
| R30-M1 comparisons are byte equality of §3b's encoding | §4.4: plan H0's raw reads (every row, every copy) are the primary record; the shipped reference record carries each id's preimage with those reads as provenance; every comparison of revision data (recording, the precheck's "rows differ", the image check's (a)) is byte equality of §3b's encoding, so fixed bits in shared rows never take part; recording refuses an id already recorded with a different preimage |
| R30-M2 condemned board with no revision id | Folded per UI brainstorm ruling 2026-10-05 04:55Z (R30-M2 ruling): §4.4 CHIPID paragraph: when no revision id exists, the offline computer shows the CHIPID alone, check characters over the CHIPID, an explicit "no revision id" mark and the sub-id; that form only records a condemned outcome; the online app refuses it for provisioning; step 1 and the image check's unreadable-row sentence point to it |
| R30-M3 Brian's exception scope | §4.4: the one exception to the two-unit rule is for #4's id only (plan S7), on Brian's typed ruling naming #4's CHIPID and the revision id, matching plan §3a, H0 and S3 |
| R30-M4 pointer refusal told to wait | §4.4 revision-id paragraph and provisioning Failures: the pointer refusal is permanent, no record lifts it, the board stays unprovisioned under every release; H0 confirms retail units never point there, else a spec change before S4 ships |
| R30-N1 pointer clause without a verb | §4.4 revision-id paragraph and step 1: "the board's white-label pointer, or any string it reaches, lands on …" |
| R30-N2 "plan §3b fixed row" | §4.4 revision-id paragraph, step 1 and Failures: "a row with a fixed bit (plan §3b item 5; every row provisioning writes is one)" |
| R30-N3 R29 preamble | "ruling … ruling" fixed, wrapped, the R16 rulings named, and the R28 plan R15-N1 row marked superseded by R29-M1 |
| R30-N4 header and the pointer refusal | The header's Draft 22 note names the precheck refusal for a white-label pointer onto a row with a fixed bit |
| R30-N5 plan-side | Plan-side: three plan places to say "an OTP state change on the same CHIPID between reads" |
| plan R17-M1 mirror (UI brainstorm ruling 2026-10-05 04:55Z, R17-M1) ECC state of walked rows | §4.4 revision-id paragraph, step 1 and the provisioning Failures: the precheck's Refused: revision unknown also covers a white-label row the walk reads that is not a clean ECC encoding (BRP-inverted or needing correction); a walked row the boot ROM would treat as uncorrectable counts as unreadable, condemned (iii), added where unreadable rows are listed; the walk decodes rows as the boot ROM's ECC read does; H0 confirms retail walked rows are clean |

Re-check R31 (`UI-R31-fold-check.md`: 0 C / 0 I / 3 M / 8 N) on draft 22, with plan
review R18's M6 and N5 (`PLAN-R18.md`) and the UI brainstorm ruling 2026-10-05 04:55Z's
R18 rulings (R18-M1 and R18-M5) [R32-N2]. The R30-M1 row's "with those reads as
provenance" is superseded by R31-M1, and the R30 table's "plan R17-M1 mirror" row is
narrowed by the R18-M5 ruling (only walked rows the boot ROM reads condemn) [R32-N3];
they stay as history.

| Finding | Fold |
|---|---|
| R31-M1 / plan R18-M6 "as provenance" | §4.4: H0's raw reads are the primary record and ship in the reference record, with each id's preimage derived from them; plan S3 re-derives the preimage at build and at load and refuses a record whose preimage or id differs; "as provenance" dropped |
| R31-M2 non-clean walked row told to wait | §4.4 revision-id paragraph and Failures: "until a record arrives" and "once its revision id is recorded" now cover only an id with no record; a non-clean walked row (and, per the R18-M5 ruling, an uncorrectable walked row the boot ROM never reads) stays refused under every release with the pointer case; no record lifts them |
| R31-M3 no-id cases (history; corrected by R32-M1) | §4.4 CHIPID paragraph lists every no-id case: a precheck condemned on its fixed bits, a revision row the precheck cannot read, an uncorrectable walked row the boot ROM reads, a revision row the image check cannot read; step 1 and the image check say the same |
| R31-N1 doubled citation | §4.4 step 1: one citation, "[R29-M2, plan R17-M1, plan R18-M5, R31-N1]" |
| R31-N2 "[R17 mirror]" tag | Retagged "[plan R17-M1]" throughout; the R30 table row renamed "plan R17-M1 mirror" |
| R31-N3 header | The header's Draft 22 note names the R17-M1 and R18 rulings' rules |
| R31-N4 / plan R18-N5 R30 preamble | Wrapped; names the second addendum and the R30-M2 and R17-M1 rulings; marks the R28 "raw inputs as the primary record" row as history |
| R31-N5 the walk and walked rows | §4.4: "walked row" defined once (a row the walk reads, following `USB_WHITE_LABEL_ADDR` to the white-label structure and its strings, plan §3b item 5) and used throughout; a walked row the boot ROM reads and cannot correct condemns (iii), not refused; the id still hashes every walked row's raw 24 bits |
| R31-N6 "yet" for permanent refusals | §4.4: the precheck text keeps "yet" only for an id with no record; the causes no record lifts show the same text without "yet" |
| R31-N7 plan-side | Plan-side: plan S4 Done-when "an OTP state change on the same CHIPID between reads" |
| R31-N8 "bound to it" | §4.4 CHIPID paragraph: "Every OTP write is bound to the CHIPID" |
| UI brainstorm ruling 2026-10-05 04:55Z, R18-M1 precedence | §4.4 revision-id paragraph, step 1 and Failures: a board with both a pointer or string on a row with a fixed bit and an uncorrectable walked row the boot ROM reads is condemned, (iii), entered by CHIPID alone |
| UI brainstorm ruling 2026-10-05 04:55Z, R18-M5 rows the boot ROM never reads | §4.4 revision-id paragraph, step 1 and Failures: only rows the boot ROM actually reads can condemn; an uncorrectable walked row the boot ROM never reads is Refused: revision unknown, permanently |

Re-check R32 (`UI-R32-fold-check.md`: 0 C / 0 I / 5 M / 5 N) on draft 22, with plan
review R19's M1, M4 and N4 (`PLAN-R19.md`), and the UI brainstorm ruling 2026-10-05
04:55Z's R32 rulings (R32-M4, R32-M5). The R31 table's R18-M5 row ("only rows the boot
ROM actually reads can condemn") is narrowed to walked rows by R32-M5, and the R30-M2
row's "only records a condemned outcome" is widened by the R32-M5 follow-up (the refusal
for an unreadable walked row the boot ROM never reads, recorded unprovisioned) [R33-N4];
they stay as history.

| Finding | Fold |
|---|---|
| R32-M1 image check's no-id case for an uncorrectable walked row | §4.4 CHIPID paragraph's no-id list adds, at the image check, a walked row the boot ROM reads and would treat as uncorrectable; the image-check verdict order and its unreadable-row sentence add it; the R31-M3 row's "every no-id case" claim is marked history, corrected here |
| plan R19-M4 image-check order | §4.4 image check: the CHIPID comparison first (a different CHIPID follows the CHIPID row with no verdict), then the no-id condemnation (iii), then (b), then the revision-unknown refusal, then (a) |
| R32-M2 vacuous "the boot ROM never reads an uncorrectable walked row" | §4.4 revision-id paragraph: "an uncorrectable walked row the boot ROM never reads" |
| R32-M3 / plan R19-M1 walked rows and boot-ROM-read rows | §4.4: a walked row is the address row, the 16 structure rows and the string rows of all 11 definitions whatever their valid bits, when the majority address-valid bit is set and the address is not 0 (plan §3b item 5); the rows the boot ROM reads are a subset given there (structure rows whose valid bit is set, their strings up to each field's buffer cap, none for a Unicode definition at 8 to 15) |
| R32-M4 second displayed text | Folded per UI brainstorm ruling 2026-10-05 04:55Z (R32 rulings): §4.4 keeps two texts for the precheck's Refused: revision unknown, "yet" only for an id with no record, the same without "yet" for the causes no record lifts; both marked *default* |
| R32-M5 scope of "only rows the boot ROM actually reads can condemn" | Folded per UI brainstorm ruling 2026-10-05 04:55Z (R32 rulings): §4.4 scopes the rule to walked rows: an unreadable or uncorrectable walked row the boot ROM never reads is Refused: revision unknown, permanently (revision-id paragraph, step 1, Failures, the CHIPID no-id list); unreadable fixed-bit rows and §3b's other revision rows still condemn (iii) |
| R32-N1 "only for an id with no record" | §4.4: "For an id with no record this lasts until a record arrives; for the other causes, under every release (below)" |
| R32-N2 unwrapped lines; possessive | CHIPID paragraph and the R31 preamble rewrapped; "the UI brainstorm ruling 2026-10-05 04:55Z's R18 rulings (R18-M1 and R18-M5)" |
| R32-N3 R30 "plan R17-M1 mirror" row | The R31 preamble marks it narrowed by the R18-M5 ruling, as history |
| R32-N4 plan-side | Plan-side: plan §3a row |
| R32-N5 header "pointer refusal" | The header says "winning over the fixed-row refusal (the pointer or any string)" |
| plan R19-N4 missing "or" | §4.4 step 1's sub-id list: "an unreadable revision row, or a walked row the boot ROM reads and would treat as uncorrectable" |
| UI brainstorm ruling 2026-10-05 04:55Z, R32-M5 follow-up | §4.4 CHIPID paragraph: the CHIPID-only form also records the permanent precheck refusal for an unreadable walked row the boot ROM never reads (recorded unprovisioned); the online app still refuses the form for provisioning. Image check: any OTP row it cannot read condemns, (iii), walked rows the boot ROM never reads included; the carve-out is the precheck's only |

Re-check R33 (`UI-R33-fold-check.md`: 0 C / 0 I / 4 M / 5 N) on draft 22.

| Finding | Fold |
|---|---|
| R33-M1 precedence sentence's antecedent | §4.4: condemnation wins when the board has "a walked row the boot ROM reads that it cannot read or correct"; when the uncorrectable walked row is one the boot ROM never reads, both causes are refusals |
| R33-M2 the refusal for an unreadable walked row the boot ROM never reads | §4.4 CHIPID paragraph: the no-id list includes it (the carve-out dropped there); the form carries the sub-id only for a condemned outcome, none for this refusal; revision-id paragraph: "with its revision id noted (for a board with no id, by the CHIPID-only form, above)" |
| R33-M3 image-check procedure bullets | §4.4 image check: shows the revision id only when there is one, the CHIPID-only form otherwise (condemned, (iii)); "After the user has compared the CHIPID and, when there is one, the revision id" |
| R33-M4 which text when causes combine | §4.4: "yet" only for an id with no record when no cause that no record lifts applies; the text without "yet" whenever such a cause applies (both *default*) |
| R33-N1 boot-read subset | §4.4: adds "majority" before valid bit and excludes a definition reading 0x0000 or 0xffff |
| R33-N2 "such a walked row" | §4.4 image check: "a walked row the boot ROM reads and would treat as uncorrectable" |
| R33-N3 verbless clause; split citations | §4.4: "or the board has an unreadable or uncorrectable walked row the boot ROM never reads", one citation |
| R33-N4 R30-M2 row widened | The R32 preamble marks the R30-M2 row's "only records a condemned outcome" as widened by the R32-M5 follow-up, as history |
| R33-N5 carve-out limited to the precheck | §4.4: "At the precheck, among walked rows, only those …"; the header says "at the precheck" |

Owner read 45c3fe4 (`OWNER-READ-45c3fe4.md`: 0 C / 6 I / 16 M / 5 N) on plan draft 8 and
this draft, with the UI brainstorm ruling 2026-10-05 06:30Z. This is a restructure:
§4.4's engraver outcomes are one table (rows P1 to P9 and C1 to C11), each rule stated
once, and the old Failures lists, the "Retired" paragraph and the image check's
OTP-mismatch sub-id list are replaced by it. Earlier rows about the walked-row
condemn/refuse split, the boot-read subset at the precheck, the two precheck texts
("yet"), the known-id-rows-differ refusal and its permanence stay as history. The
rehearsal key condemned as (i) (plan trigger p2; rows P4 and C5) [plan R22-N4] and the
two-unit rule that lets a unit be one of the two reads for its own id are intended: they
supersede the 03:25Z ruling's "condemned with the exposure question" and the 03:40Z
ruling's "a board is never its own reference".

| Finding | Fold |
|---|---|
| owner I1 check (b) rests on the user's eyes | §4.4 image check "The revision id goes online too": the user types the revision id the check showed, with check characters, beside the code; the online app compares it with the registered id; a difference is row C3, condemned (iii); row C4 (Image check: revision unknown) is accepted only on equality. §4.6.3 item 9, §4.6.2 Channels, §8.1 step 4 and §10.1 name the typed id. The §8 table's step 3 row is left as is (no table edits) and points to §4.6.3 |
| owner I2 registry downgrade; complete sequence | §4.4 new "engraver registry" bullet: the registry never downgrades; condemned is terminal; a CHIPID recorded provisioned or retired, or with seeds, is never overwritten by an unprovisioned, refused or CHIPID-only record, and the online app points to an image check. Step 1 and row P2: the precheck runs only on a retail board or an interrupted run; a complete sequence skips it |
| owner I3 BOOTSEL not seen on a seed-taking board | Rows C10 and C11: after the button-route and cable steps, a persistent failure on a CHIPID the registry shows has taken seeds is Retired, no seeds and no plates, with the exposure question counted from its last passing check; a board that never took seeds is unchanged |
| owner I4 retail values per revision id | §4.4 Expected OTP state: fixed bits are only the bits provisioning writes or must find empty (key rows of slots 1 to 3, `KEY_VALID`, `KEY_INVALID`, the OTP-boot flags, the page locks of pages 1 and 2); slot 0's key hash and the locks of pages provisioning never writes are revision bits; page locks use plan §3b's exact equality (the `LOCK_S`/`LOCK_BL`/`KEY_R`/`KEY_W` property test is dropped; retail values *inferred* until H0); "an honest new unit is never condemned" is now "an honest unit whose fixed bits match the retail values above is never condemned at the precheck". Secure boot (on) stays fixed, marked *pending*, since the ruling's list does not name it. Risk 9's known limitation is plan-side |
| owner I5 S4 path to a recorded id | §4.4 revision-id paragraph: S4 needs a recorded id for its development board, from the two-unit rule among #1 to #3, else a sealed second unit or Brian's typed ruling naming the CHIPID and id. Plan-side: S4, H0, §9 item 10 |
| owner I6 one outcome table | §4.4 "Engraver outcomes": short prose (evaluation order, exposure rules, sub-ids, follow-up) and one table (row, check, condition, outcome, sub-id, exposure, what the user sees and does); step 1, steps 3 and 5 and the image check cite row ids. Plan-side: S4's table, A7's menu ids and S4's Done-when use the same row ids |
| owner M1 contradictory fold rows | The R26-M3 row's label marks it superseded by R27-N3 (two picks) |
| owner M2, M3, M8, M9, M10, M12, M16 | Plan-side |
| owner M4 rehearsal key as (i) | Plan-side; the preamble above records it as intended, superseding 03:25Z |
| owner M5 rulings not in the log (settled by 06:45Z: the rulings are the owner's) | No spec change; for Brian to confirm the 04:55Z ruling, its addenda and R16 to R32 rulings, and 04:40Z's refinements, and the 03:07Z/03:10 spelling |
| owner M6 "never its own reference" | §4.4 revision-id paragraph: "this two-unit rule replaces 03:40Z's 'a board is never its own reference'"; the preamble records it as intended |
| owner M7 silicon source (confirmed by 06:45Z) | No change; rests on the 04:55Z ruling (M5) |
| owner M11 resume semantics | §4.4 step 1: a resumed run repeats steps 2 and 4, which write no OTP, and skips OTP writes already complete (*default*) |
| owner M13 walked-row split at the precheck (buffer-cap overrun dropped by 06:55Z F) | Row P7: at the precheck every white-label anomaly (a walked row not clean, unreadable or uncorrectable; a pointer or string on a row with a fixed bit; a buffer-cap overrun) is Refused: revision unknown, permanent, CHIPID-only form when there is no id; row C2: at the image check a walked-row fault is still (iii). The boot-read subset, the condemn/refuse split and the precedence rule are removed from §4.4 |
| owner M14 known id, rows differ | Row P7: a known id whose preimage differs counts as an id with no record; no own text or permanence rule |
| owner M15 two precheck texts | Row P7: one text, "This SeedHammer's revision can't be checked by this Sitting release."; the guide adds that a later release may know the revision |
| owner N1, N2, N3 | Plan-side |
| owner N4 retired-key fold row | The 04:15Z item 5 row's label marks it superseded by 04:40Z |
| owner N5 re-reads and this run's writes | §4.4 steps 3 and 5 and row P4: "other than this run's own writes" |
| 06:30Z CHIPID-only form (superseded by R35-M4: P4 also produces it) | §4.4 CHIPID bullet: the form records only a condemned outcome or the precheck's Refused: revision unknown; rows P6, P7 and C2 produce it; the registry's no-downgrade rule applies to it |

Review R35 (`UI-R35-review.md`: 0 C / 5 I / 11 M / 6 N) on draft 22 at 15a4b54, with plan
review R22's spec-side items (`PLAN-R22.md`) and the UI brainstorm rulings 2026-10-05
06:45Z (with its point-3 clarification: 06:30Z wins at the precheck) and 06:55Z. The
owner-read rows above on secure boot (*pending*), the precheck order and P7's "buffer-cap
overrun" are superseded by these rows and stay as history. Row ids P1 to P9 and C1 to C11
are unchanged.

| Finding | Fold |
|---|---|
| R35-I1 / plan R22-I1 no precedence among the image check's rows | §4.4 "Engraver outcomes": the severity order (06:55Z A) stated once above the table: among C2, C3 and C5 to C9 every row that applies is found; condemned (i), then (ii), then (iii), then retired, then revision unknown; the widest exposure window; every matching sub-id recorded. C7 and C9, which condemn nothing, decide only when no condemning row applies (a consequence of "condemned first") |
| R35-I2 "has taken seeds" undefined; C3's window | §4.4 "The revision id goes online too": typing a session's code marks the CHIPID as having taken seeds, recorded before the id comparison; online, a passing check is one whose code and typed id were both accepted, and exposure windows start at the last such check, else at provisioning (06:55Z B); the exposure question points to that definition |
| R35-I3 honest-unit claim and lock-induced unreadable rows | Row P6: a row outside the walk that cannot be read under its page's retail lock is (iii); row P7: a row that cannot be read on a page whose lock differs from the retail value is refused (06:55Z C); the claim reads "… and whose rows under their pages' retail locks all read" |
| R35-I4 BOOTSEL not seen at a payload write | §4.4 "Each cycle": BOOTSEL not seen at the payload write or the wipe is rows C10 and C11; rows C10 and C11 name the payload write (06:55Z D). The §8 step 6 cell's pointer now reads "as at the image check, §4.4 rows C10 and C11" (pointer text only) |
| R35-I5 holder's revision id never goes online | §4.4 holder bullet and §8.1 holder gate: the holder types the revision id beside their code, compared with the reported id (rows C3, C4) (06:55Z E) |
| R35-M1 / plan R22-M1 secure boot *pending* | §4.4 fixed bits: `SECURE_BOOT_ENABLE`, must be found set, named in the list; *pending* removed (06:45Z #1) |
| R35-M2 / plan R22-M3 buffer-cap overrun | Dropped from row P7 (06:55Z F); the owner M13 row's label notes it |
| R35-M3 C2/C8 and P5/P9 overlaps; plan R22-N6 | C8: "any other OTP row it cannot read (a row with only fixed bits; C2 takes revision rows)"; P9: "an install whose verify keeps failing by a mismatch" |
| R35-M4 / plan R22-M6 CHIPID-only producers | §4.4 CHIPID bullet: rows P4 and P6 at the precheck, P7 with no id, and C2 produce the form; P4 at a re-read shows the precheck's id; P4's and P6's cells name it |
| R35-M5 image-suspect follow-up in P4 and P5 | Rows P4 and P5 name it, as C5 and C6 do |
| R35-M6 two Retired plate rules; C11 exit | §4.4 "Retired": one state, recorded with its row (P9 or C11), its plate rule stated once there; C11's Retired is terminal, with its own text (*default*), disposal by destroying the flash chip and custody as an ms1 plate until then |
| R35-M7 board first met complete | §4.4 registry bullet and row P2: the online app refuses an image-check result for a CHIPID it does not hold as provisioned and points to the guide (buy new and sealed) |
| R35-M8 codeless image checks | §4.4 "The revision id goes online too": an image check with no code has the id typed alone (06:55Z E) |
| R35-M9 resume wording | Row P1: "repeats steps 2 and 4 and resumes the OTP writes at the first incomplete one"; step 1's resume rule cites 06:45Z #4 in place of *default* |
| R35-M10 one P7 text and permanent refusals | Row P7: only for an id with no record does the guide say a later release may know it; for the other causes the refusal is permanent and the guide says to use another SeedHammer, bought new and sealed |
| R35-M11 / plan R22-M4 C10 and C11 one pick | Row C10: nothing is recorded online, and C11 is its own pick |
| R35-N1 / plan R22-M7 order sentence | "The precheck, after P2, evaluates P4, P6 and P7 … P3 and P4 apply again at each re-read"; step 1: "rows P4 and P6"; the image check takes C10 first, since nothing is read without BOOTSEL, then C1 |
| R35-N2 CHIPID-only form in the coded sentence | §4.4: "A check that ends in row C2 is entered by its pick with the CHIPID-only form" |
| R35-N3 lock row and `KEY_VALID` read-back | Row P9: "A key row, `KEY_VALID` bit or lock row that reads back wrong" |
| R35-N4 why `ENABLE_OTP_BOOT` clear | §4.4 fixed bits: provisioning must find it empty (06:30Z) |
| R35-N5 / plan R22-I1 "complete sequence" | Step 1 and row P2: "every bit of provisioning's writes is set" |
| R35-N6 known limitation | §4.4 revision bits: an upstream key SeedHammer adds in slot 2 or 3 is a rogue key, (i), by rule (06:45Z #5) |
| plan R22-I2 resume order | No spec change: the spec already repeats steps 2 and 4 in their places and skips complete OTP writes; plan-side |
| plan R22-M2 page locks 1 and 2 | §4.4 fixed bits and step 5: they stay fixed; if H0 finds no lock step where one is needed, a spec change adding it is filed before S4 ships (06:45Z #2) |
| plan R22-N4 stale "(plan P2)" | The owner-read preamble: "(plan trigger p2; rows P4 and C5)" |
| plan R22 other items | Plan-side |
| 06:45Z #3 and its clarification | Row P6 keeps its split: at the precheck any walked-row fault is P7; P6's (iii) covers only rows outside the walk; at the image check any unreadable row is (iii) (C2, C8) |
| 06:45Z #4 resume | Step 1 and row P1 (above) |
| 06:45Z #5 slot 2 or 3 key | Rows P4 and C5: "any key in slot 2 or 3"; known limitation (R35-N6) |
| 06:45Z #6 precedence over C5 to C8 | Replaced by 06:55Z A (R35-I1 row) |
| 06:45Z #7 rulings, M7, 03:10, M6 | §4.4 revision id: the ROM byte 0x13 token supersedes 03:25Z's `picotool info -a`; at the two-unit rule, 03:55Z supersedes "a board is never its own reference"; every "03:07Z" now reads "03:10Z", the log's time (six places, rows of §15 included); the owner M5 and M7 rows' labels note 06:45Z; the rulings-log rows pointing to `RULINGS-0440Z-0455Z-verbatim.md` are outside this file |
| 06:55Z A to F | Rows above: A (R35-I1), B (R35-I2), C (R35-I3), D (R35-I4), E (R35-I5, M8), F (R35-M2) |

Review R36 (`UI-R36-review.md`: 0 C / 2 I / 11 M / 6 N) on draft 22 at 261d588, with plan
review R23's spec-side items (`PLAN-R23.md`: I1, M2, M7, N4, N5) and the UI brainstorm
rulings 2026-10-05 07:00Z and 07:10Z (with the accepted alignment list), and 07:15Z and
07:20Z (the full dump and its hash, rows outside plan §3b's set, `KEY_INVALID` on the
check sheet, the unreadable lock row, P7's lifting rule) [R37-M11]. The R35 rows on
06:55Z B's trigger (R35-I2), the step-5 lock text (plan R22-M2) and C11's disposal
(R35-M6), and the "06:30Z CHIPID-only form" row (R36-N5), are superseded where these rows
say so and stay as history; so are R35-N5's "every bit of provisioning's writes is set",
which R36-M8 replaced with "every mandatory write", and R35-M7's refusal, which R36-M7
narrowed to passing and C4 results [R37-N7]. Row ids P1 to P9 and C1 to C11 are unchanged.

| Finding | Fold |
|---|---|
| R36-I1 seeds marked too late | §4.4 "The revision id goes online too": the online app marks a CHIPID as having taken seeds as soon as it issues a session number for it (Start or Resume), replacing 06:55Z B's trigger; the window still starts at the last check whose code and id were both accepted (07:10Z #2) |
| R36-I2 disposal and custody exit | §4.4 custody bullet, Condemned and C11 texts: destroy the whole control board (RP2350 and flash together) (07:10Z #3, replacing 07:00Z #4's "flash chip"); the custody exit is a passing image check from a later, independently obtained release, and an erase alone is not an exit; §10.1: "in its flash or its OTP", exit by a passing image check. **Not papered over:** the spec's image check compares only the OTP rows plan §3b names (fixed rows and the id's row set), not every OTP row, so the reason 07:10Z asks the documents to give does not hold; the custody bullet marks it *pending* and it is flagged to the owner |
| R36-M1 / plan R23-N4 C4 and C7/C9 | §4.4 severity order: "among C2 to C9"; C7 and C9 decide only when no condemning row applies, and before C4; when both apply both are shown (07:00Z #3) |
| R36-M2 (i) window | §4.4: sub-id (i) counts from provisioning; every other window (P5, C6, C7, C11, the exposure question) from the last passing check, else provisioning; a codeless check never resets a window (07:00Z #2) |
| R36-M3 / plan R23-M7 page-lock step | §4.4 step 5: the step is kept; 06:45Z #2 replaces 04:15Z's removal; the removal sentence is struck |
| R36-M4 / plan R23-M2 retail lock value; fixed rows under a different lock | §4.4 revision bits: a never-written page's retail lock value is what H0 records on retail units under the two-unit rule, the vectors' 0 a placeholder pending H0 (07:00Z #1); rows P6 and P7: an unreadable fixed row under a lock that differs from retail is P7, under the retail lock (iii) (07:10Z #4). An unreadable lock row itself is not ruled (reported) |
| R36-M5 P7 permanence | P7 Outcome: "permanent for a white-label anomaly or an unreadable row" |
| R36-M6 sub-id input | §4.4: the offline row names the sub-id of every matching row, most severe first; the online menu takes one sub-id input per matching row |
| R36-M7 "provisioned" transition | §4.4 registry: a CHIPID becomes provisioned when typed from a passing precheck (P1) or when a holder's report is verified, and a later P5 or P9 changes it; the refusal covers passing and C4 results only, holder reports are exempt, and a condemned outcome for any CHIPID is recorded |
| R36-M8 / plan R23-I1 `KEY_INVALID` and the complete sequence | §4.4 step 1 and row P2: every mandatory write set, `KEY_INVALID` clear or 0xC; the precheck never treats a complete sequence as a prefix; the registry records which value each board got; the provisioned fixed bits say the image check expects the recorded value (07:10Z #1). How the offline check learns it is marked *pending* (reported) |
| R36-M9 C11 custody wording | "kept at least as carefully as an ms1 plate, never where one is kept" |
| R36-M10 which check starts the window | §4.4 exposure question: "since <the last passing check>", filled in by the online app with its session number and date, or "provisioning, <date>" |
| R36-M11 P8 on a seeded board | Row P8: a board that has taken seeds is reported online as C11; the guide says so; Exposure cell points to C10 and C11 |
| R36-N1 "retired" in the order | "then retired (only C11, which is decided before C2)" |
| R36-N2 owner M5 cell | That cell reads "the 03:07Z/03:10 spelling" again, the question it recorded; the spec's other history rows were aliased to 03:10Z in the R35 round, while the plan kept its history rows |
| R36-N3 pass outcome | §4.4: "A board none of whose C rows applies passes the image check: seeds may be typed and the code is shown" |
| R36-N4 cross-document differences | Row C11 says the online app identifies the engraver by the CHIPID and revision id from the check sheet, with their check characters; C10 and C11 already name the wipe; the rest plan-side |
| R36-N5 superseded history | The "06:30Z CHIPID-only form" row's label marks it superseded by R35-M4; the owner M13 row's label already notes the dropped buffer-cap overrun |
| R36-N6 P9 board's public plates | §4.4 Retired: a P9 board, which cannot pass an image check, engraves public plates only while it stays in the user's custody |
| plan R23-N5 C11 *default* | C11's text and terminality cite 07:00Z #4, not *default* |
| plan R23 other items | Plan-side |
| 07:00Z #1, #2, #3 | R36-M4, R36-M2, R36-M1 rows |
| 07:00Z #4 | C11 own text and terminal; its "flash chip" is replaced by 07:10Z #3 |
| 07:00Z #5 S4 boards | §4.4 revision-id paragraph: the real-board run uses #2, then #3, then the bought sealed unit, never #1 |
| 07:00Z #6 rulings pointer | Header: the 04:40Z and 04:55Z texts are verbatim in `design/agent-reports/RULINGS-0440Z-0455Z-verbatim.md`; the §15 intro repeats the pointer |
| 07:10Z #1 to #4 | R36-M8, R36-I1, R36-I2, R36-M4 rows |
| 07:10Z alignment list | C4 after C7/C9 (R36-M1); windows (R36-M2); the question names its session (R36-M10); page-lock step (R36-M3); one sub-id input per row (R36-M6); provisioned transition (R36-M7); wipe in C10/C11 (already in the spec); Nits (above) |
| UI brainstorm ruling 2026-10-05 07:15Z, custody exit (supersedes this table's R36-I2 "not papered over" note) | §4.4 Expected OTP state: the precheck and the image check each read every OTP row (the full dump); provisioning's full dump, taken at its closing image check, is part of the board's record and the check sheet carries its hash (§4.6.2 check sheet item). Row P7 adds a row outside plan §3b's set that is not erased and not recorded for the revision id (H0 confirms retail units leave those rows empty); row C5 adds any row outside that set that differs from the provisioning record, (i), exposure from provisioning. The custody bullet states the reason, every OTP row compared, and drops *pending* |
| UI brainstorm ruling 2026-10-05 07:15Z, `KEY_INVALID` at the offline check | §4.4 provisioned fixed bits and the check-sheet item: the check sheet records the value set at provisioning (clear or 0xC); the offline image check compares it, and the online app compares it when the id is typed; *pending* dropped |
| UI brainstorm ruling 2026-10-05 07:15Z, unreadable lock row | Row P6: a page-lock row the precheck cannot read is (iii); row C8: at the image check it is (iii) unless a more severe row also applies |
| UI brainstorm ruling 2026-10-05 07:20Z, item 1 (where the dump lives) | §4.4 Expected OTP state, the image check and the custody bullet: the offline image check compares rows outside plan §3b's set with the signed release's reference for the revision id and recomputes the check sheet's dump hash as a cross-check; the full dump is kept online only, in the registry; no offline store. Row C5 compares against that reference, in place of 07:15Z's "provisioning record" |
| UI brainstorm ruling 2026-10-05 07:20Z, item 2 (P7 permanence) | Row P7's Outcome: a non-erased row outside plan §3b's set lifts only when a later release records those exact values for that id under the two-unit rule; the white-label and unreadable-row causes stay permanent |

### R37

Review R37 (`UI-R37-review.md`: 0 C / 4 I / 12 M / 7 N) on draft 22 at 15d51bf, with plan
review R24's spec-side items (`PLAN-R24.md`: N7, M1, M6, M13) and the UI brainstorm
rulings 2026-10-05 07:15Z, 07:20Z, 07:25Z and 07:40Z. The 07:25Z ruling settles the two
points R37 left open (page 0's per-chip rows; the full dump's channel online), and the
07:40Z ruling decides the five R37 findings that needed a ruling (R37-I3, I4, M8, M9,
M10), so no row is pending. The 07:20Z row above on where the dump lives ("kept online
only, in the registry") is corrected by 07:25Z item 2, the R35-M10 row's "only for an id
with no record" by R37-I1, the R36-M7 row's "provisioned at P1" by 07:40Z item 5, and the
R36-N6 row's public plates for a P9 board by 07:40Z item 7; they stay as history. Row ids
P1 to P9 and C1 to C11 are unchanged; row C12 is new.

| Finding | Fold |
|---|---|
| R37-I1 / plan R24-N7 P7 user text | Row P7's user text follows the per-cause permanence: for an id with no record, or a row outside plan §3b's set whose values no release records, a later release may know the revision; a white-label anomaly or an unreadable row is permanent, and the guide says to buy another SeedHammer new and sealed (07:20Z item 2) |
| R37-I2 exposure question names the online computer | §4.4: "… connected to anything other than its own USB-PD supply and the offline Sitting computer (for example this online computer, or any other computer)?"; plan A9 mirrors (cross-file ask) |
| R37-I3 holders never take seeds (07:40Z item 2) | §4.4 holder bullet and "The revision id goes online too": a holder's CHIPID is marked as having taken seeds when the online app issues that holder's plan; the creator answers the exposure question for a holder's engraver, and its text first says to ask the holder |
| R37-I4 boot-ROM OTP writes for rollback (07:40Z item 1) | §4.4 Expected OTP state and step 4: v1 fork images, and every earlier fork release a Sitting release lists, carry no OTP rollback version and no TBYB flag; the release check enforces it with the pinned picotool's `info` (plan F9a, F9b), S4 tests the full dump byte-identical before and after step 4's boot, H0 reads rows 0x04e to 0x053 and `ROLLBACK_REQUIRED` on retail units; row C7's official release is benign only while it carries neither; §13: fork anti-rollback, beside key rotation. The fork-side cross-repo entry is drafted for the coordinator to file |
| R37-M1 / plan R24-N7 P6 omits rows outside §3b's set | Row P6: "(a fixed-bit row, a plan §3b revision row, or a row outside plan §3b's set)", citing 07:15Z |
| R37-M2 / plan R24-M6, N7 C2 and C8 unreadable rows | Row C2: "a row of the id's row set it cannot read, the lock rows of pages other than 1 and 2 included"; row C8: "a row with only fixed bits, or a row outside plan §3b's set; C2 takes every row of the id's row set …"; an unreadable lock row is (iii), in C8 for pages 1 and 2 and in C2 for the others. Plan C2/C8 to align (cross-file ask) |
| R37-M3 how the offline check learns the sheet's values | §4.4 "No plan stick is needed": the user types the check sheet's `KEY_INVALID` value and dump hash into the check, or marks that the sheet has none yet; the image check compares them (C8, C3); step 6: provisioning's closing check compares neither and shows both, which the user writes on the sheet and types online |
| R37-M4 online inputs; C3's "its copy"; typed returns | §4.4: the user types the `KEY_INVALID` value and dump hash beside the id after every image check (at the closing check, the values it showed), and a holder's report carries both (07:40Z item 3); the online app compares them with the registered ones, a difference being C3; C3's text reads "the check sheet, or the copy typed into Refugium, may be wrong"; §4.6.2 Channels and §10.1 now name four typed returns, the fourth being the `KEY_INVALID` value and dump hash; §4.6.3 item 9 and §8.1's step 4 and holder gate list them |
| R37-M5 Condemned custody level | Condemned text: "until disposal, keep it at least as carefully as an ms1 plate, never where one is kept" |
| R37-M6 / plan R24-M1 P8 on a seeded board | The spec's reading is kept, as it matches the registry's no-downgrade rule and C11: nothing is recorded online as P8, since no CHIPID was read; a board that has taken seeds is reported online as C11, identified by the check sheet's CHIPID and revision id with their check characters. Plan P8 and A9 to align (cross-file ask) |
| R37-M7 rehearsal key (p2) in P4 and C5 | Rows P4 and C5: "the rehearsal key hash in any key slot of a CHIPID not on the rehearsal-board list (plan trigger p2)" |
| R37-M8 sub-id (i)'s reason (07:40Z item 6) | §4.4: (i) decides exposure by itself "since a BOOTSEL host changed a fixed bit, slot 0's key, or a row outside plan §3b's set". The rows' routing is unchanged (see the report's flag) |
| R37-M9 provisioned at P1 (07:40Z items 4 and 5) | §4.4 registry: a new state, provisioning in progress, set when a passing precheck (P1) is typed; provisioned only when the closing check's result, with its `KEY_INVALID` value and dump hash, is accepted, or a holder's report is verified. Row P1 says so. New row C12: an image check with no values on the check sheet on a board whose fixed bits are a prefix short of the complete sequence refuses with "Finish provisioning" and sends the user to the precheck's resume; nothing condemned, nothing recorded. Row P2 and C3: a complete board with no sheet values is the closing check only while the registry shows provisioning in progress, otherwise C3 (iii) |
| R37-M10 retired by P9 (07:40Z item 7) | §4.4 Retired: the "may still engrave public plates" sentence and R36-N6's custody clause are dropped; a retired board does nothing in Refugium; the P9 text reads "This SeedHammer cannot be used in Refugium. Every plate needs another provisioned SeedHammer" |
| R37-M11 rulings not named | Header, §15 intro and the R36 preamble name 07:15Z and 07:20Z, and the header and §15 intro also 07:25Z and 07:40Z |
| R37-M12 §8 step 6 failure rows | Disconnect, jam or power loss: the plate is spoiled, destroyed and engraved again, with an image check (C6, C7) first if custody was broken; `picotool load --verify` mismatch: write once more, and if it repeats run an image check (C6, C7) before any further write (*default*) |
| R37-N1 over-width line | Rewrapped; "can't" reads "cannot" |
| R37-N2 P1 cells | Row P1: "Provisioning runs (a resumed run repeats steps 2 and 4 …)"; Condition adds "none of P4, P6 and P7 applies" |
| R37-N3 mandatory writes | Step 1 names them once: slot 1's 16 key rows and its `KEY_VALID` bit, `DISABLE_OTP_BOOT` in its three copies, and the page locks of pages 1 and 2 |
| R37-N4 picks | "… except P3, P8, C10 and C12, which record nothing" |
| R37-N5 CHIPID-only producers | "… and C2, or any image-check outcome where C2 also applies, produce it" |
| R37-N6 check-sheet item | Split: at the precheck, the CHIPID and revision id; at provisioning's closing image check, the `KEY_INVALID` value and dump hash; from the online app, each payload's digest |
| R37-N7 R36 preamble history | The R36 preamble adds R35-N5 (replaced by R36-M8) and R35-M7 (narrowed by R36-M7) |
| plan R24-M13 C7 with C9 | Row C9 repeats §4.4's "when both apply both are shown: install the pinned image, write the wipe payload, then check again"; the plan's Order paragraph mirrors it |
| plan R24 other items | Plan-side |
| 07:25Z item 1 page 0's per-chip rows | §4.4 Expected OTP state, custody bullet, image check, rows P7 and C5: page 0's per-chip rows (`CHIPID0` to `3`, `RANDID0` to `7`, `ROSC_CALIB`, `LPOSC_CALIB`, `NUM_GPIOS`, `INFO_CRC0` and `1`; H0 lists the exact rows from the datasheet) are excluded from the per-revision comparison and stay in the dump hash and the CHIPID comparison. Guard: page 0's factory write lock is a fixed bit, retail and provisioned value set (P6, C8 when not); if H0 finds it unlocked at retail, a spec change before S4 adds a per-chip-rows hash whose difference is (i) |
| 07:25Z item 2 registry keeps the hash only | §4.4 registry and Expected OTP state: the registry keeps the dump hash, typed from the check sheet beside the id, never the dump; this corrects 07:20Z's "full dump kept online, in the registry"; only typed codes cross from offline to online |
| 07:25Z (a) a lock's retail value | §4.4 revision bits and row P7: a lock holds its retail value when it equals the value recorded for the board's own revision id |
| 07:25Z (b) dump hash input | §4.4 Expected OTP state: first 64 bits of SHA-256 over `refugium-otp-dump-v1` and all 4096 rows (64 pages of 64 rows, 24 raw bits each), framed as plan §3b says; H0 checks the count against the datasheet |
| 07:25Z (c) unreadable lock row | Rows P6 and P7: an unreadable lock row is P6, whatever its page's lock |
| 07:40Z items 1 to 7 | R37-I4, R37-I3, R37-M4 (item 3), R37-M9 (items 4 and 5), R37-M8 and R37-M10 rows above |
| Pending | None: 07:40Z decides R37-I3, R37-I4, R37-M8, R37-M9 and R37-M10 |

Addendum, UI brainstorm ruling 2026-10-05 07:45Z (on this round's flags):

| Finding | Fold |
|---|---|
| 07:45Z item 1 sub-id (i)'s reason (supersedes the R37-M8 row's wording) | §4.4: (i) decides exposure by itself since a BOOTSEL host made "an added or changed boot key slot, a rehearsal key, or a written row outside §3b's set"; the table decides the outcome, the reason only describes it; no routing change |
| 07:45Z item 2 page 0 lock | §4.4: retail `LOCK1` 0x040404 marked likely, pending H0; the 07:25Z fallback adds that if H0 confirms page 0 is not write-locked, page 0's write lock becomes a revision bit instead of a fixed bit, with the per-chip-rows hash, in the spec change filed before S4 |
| 07:45Z item 3 / plan R24-N3 collision guard | Row P7: a known id whose preimage differs is permanent, with white-label anomalies and unreadable rows; the user text says so |
| 07:45Z item 4 C3 text for a closing check outside provisioning | Row C3: the text explains step 6's closing-check rule, so a user who lost the sheet sees why |

### R38

Review R38 (`UI-R38-review.md`: 0 C / 3 I / 12 M / 8 N) on draft 22 at db4a686, with plan
review R25's spec-side items (`PLAN-R25.md`: I1, I2, M3, M6, M10, N8, N9) and the UI
brainstorm rulings 2026-10-05 07:50Z (a lock's retail value for a board with no revision
id) and 08:05Z (five items). The 08:05Z ruling decides the four R38 findings that needed
a ruling (R38-I2, I3, M8, M9) and plan R25-I2, so no row is pending. The R37 table's
07:25Z (a) row ("the value recorded for the board's own revision id") is narrowed for a
board with no id by 07:50Z, and the R37-M8 and 07:45Z item 1 rows' reason text is
extended by 08:05Z item 5; they stay as history. Row ids P1 to P9 and C1 to C12 are
unchanged.

| Finding | Fold |
|---|---|
| R38-I1 / plan R25-N8 no-id retail lock (07:50Z) | §4.4 revision bits: when the board has no revision id, a lock holds its retail value when it equals that lock row's value in any recorded revision; no-id case only, so an unreadable row of the id's row set under such a lock stays P6, condemned (iii); V19 and V20 unchanged. Rows P6 and P7 say so |
| R38-I2 closing check bound to the precheck (08:05Z item 2) | §4.4 registry, step 1, step 6, the image check's inputs and its code: the precheck entry is required before step 1 writes anything; the online app returns a short provisioning number, typed into the Sitting image at step 1 and folded into the closing check's code; closing values are accepted only with the matching code; at provisioning only typed codes cross, in both directions; the text says it guards against mistakes, not a user who lies. §4.6.2 Channels: the number adds no typed return. §8.1 step 3 gate names the entry. A holder's number source is marked *pending* (flagged) |
| R38-I3 / plan R25-I1 seed session before the closing check (08:05Z item 3) | Step 6: the spec's one-button flow stays; the session's code is accepted only together with the closing values; a failed closing check is recorded by its row as usual; seeds count from the session's issue (07:10Z). Plan A9 aligns (cross-file ask) |
| R38-M1 page 0's guard bits | §4.4 Expected OTP state and fixed bits: page 0's write lock is `LOCK_S` at read-only or stricter; `LOCK_BL` alone does not count ("No hardware effect", pico-sdk `otp_data.h`); H0 confirms how the copies combine |
| R38-M2 / plan R25-M3 in-progress P7 loop | §4.4 registry: a P7 refusal for a CHIPID in progress is recorded by its cause, not rejected; a cause that may lift keeps it in progress (resume with the run's release or a later one), a permanent cause retires it (row P7). Row P7 and Retired say so; "in progress" stays in the no-downgrade list |
| R38-M3 unknown id with an unreadable row | §4.4 revision bits and row P7: the refusal shows the unknown-id cause; a later release that records the id judges the row by that id's lock record (P6 or P7) |
| R38-M4 holder's per-session return | Holder bullet: beside the code, in the report the creator types online, the holder gives the revision id, `KEY_INVALID` value and dump hash; the online app compares them |
| R38-M5 / R38-N7 holder's exposure question | §4.4: for a holder's engraver the window starts at the issue of the holder's plan (07:40Z item 2), filled in as "<holder>'s plan, issued <date>"; the question names "their own offline Sitting computer" |
| R38-M6 holder's report and C3 | §4.4 registry: a holder's verified report is exempt from both rules; row C3's Condition says it is not a closing check. Superseded by 08:15Z (a holder's closing report is a closing check; R39 table); kept as history |
| R38-M7 / plan R25-M8 source of the typed values | The spec's reading is kept: the values typed after an ordinary check are the check sheet's, never values read from the board; plan A9 aligns (cross-file ask) |
| R38-M8 / plan R25-M6 outside rows (08:05Z item 4) | §4.4 Expected OTP state and row P7: a row outside plan §3b's set must hold the value recorded for the id, erased where the record holds none; the precheck and the image check make the same comparison. P7's lifting clause reads "a row … that differs from the record" |
| R38-M9 sub-id (i)'s reason (08:05Z item 5) | §4.4: "… or a written row outside §3b's set, or an OTP change between the provisioning reads"; no routing change |
| R38-M10 rulings not named | Header and §15 intro name 07:45Z, 07:50Z and 08:05Z |
| R38-M11 step-6 custody | §8 step 6, overwrite failed and its tick: kept at least as carefully as an ms1 plate, never where one is kept |
| R38-M12 retired after taking seeds | Custody bullet and Retired: a board retired by P9 or P7 while the registry shows it has taken seeds gets the condemned custody and disposal (destroy the whole control board), since no later release can pass an image check on it |
| plan R25-I2 `ROLLBACK_REQUIRED` (08:05Z item 1) | §4.4 fixed bits: `ROLLBACK_REQUIRED` is a fixed bit, retail and provisioned value clear; set at the precheck it is a permanent P7 refusal before any write (P6 excepts it), text "This SeedHammer has run firmware with a rollback version …"; H0's Done-when requires retail units clear, else 07:40Z item 1 is reconsidered; row C7 names C8 among the rows a rollback-versioned official boot trips. The text is superseded by 08:30Z item 6 (R39 table, R39-M5); kept as history [R40-N6] |
| R38-N1 typed-return wording | §4.6.2 and §10.1: "about 65 bits (the 64-bit dump hash and one bit of `KEY_INVALID`), entered at provisioning's closing check or in a holder's report, and afterwards only compared" |
| R38-N2 item 9 | §4.6.3 item 9: "the check showed or took" |
| R38-N3 / plan R25-N9 C12 | Row C12: the empty prefix of a never-provisioned board is included ("Provision this SeedHammer"); "the registry entry, if any, is unchanged" |
| R38-N4 "a later P5 or P9" | §4.4 registry: "a P5 or P9 during provisioning changes the in-progress state to condemned or Retired" |
| R38-N5 reason grammar | §4.4: "since a BOOTSEL host is the cause of …", the ruling's phrase kept |
| R38-N6 plan-side | Plan-side |
| R38-N8 implicit-buy erase | §4.4 Expected OTP state and step 4: no partition table and a normal power-on boot, never a flash-update boot; the boot ROM's downgrade erase is set only for a flash-update boot (`varm_flash_boot.c`), and picotool 2.3.1's `load -x` requests one; the fork image's partition table and S4's picotool route are UNVERIFIED; S4's before-and-after test adds the flash outside the image and payload region (cross-file ask). The S4-route UNVERIFIED is stale (plan S4 never runs `load -x`), and the partition-table point is narrowed to the sealed image (R39 table, R39-N1); kept as history |
| Known pending point: custody bullet's page-0 lock | Custody bullet: "which page 0's factory write lock, if plan H0 confirms it, keeps from any write" |
| plan R25-M10 C10 menu id | The spec's reading is kept: C10 is not a pick and records nothing; plan A7 and A9 align (cross-file ask) |
| plan R25 other items | Plan-side |

Addendum, UI brainstorm ruling 2026-10-05 08:10Z (on the readings sent after the
08:05Z fold; items 7 and 8 ruled in its update, also cited 08:10Z). It closes the
holder's number source, which the R38-I2 row above marked *pending*; that row stays as
history. Readings 2, 3, 5 and 6 were already folded and gain only the citation.

| Finding | Fold |
|---|---|
| 08:10Z item 1 holder's provisioning number | §4.4 holder bullet: the creator's online app, which holds the holder's precheck entry, issues the number, and it goes to the holder with the holder's plan; the *pending* mark is dropped. Plan A9 mirrors it. Superseded by 08:15Z item 1 (the number goes back before provisioning step 1; R39 table); kept as history |
| 08:10Z item 2 in-progress P7 by cause | Citation only: §4.4 registry and row P7 (a permanent cause retires, a cause that may lift keeps the entry in progress) |
| 08:10Z item 3 `ROLLBACK_REQUIRED` | Citation only: §4.4 fixed bits (any of its three copies at the precheck, P7; found set at an image check, C8 (iii), now said in the provisioned values) and rows P7 and C8 |
| 08:10Z item 4 power-on boot, no partition table | §4.4 Expected OTP state and step 4: the normal power-on boot cited; the fork image's partition table marked UNVERIFIED and made a check: plan F9a's and F9b's release check refuses an image with a partition table (`picotool info -a`), and plan H0 or F9 confirms; FOLLOWUPS `mr-gui-f9-no-otp-rollback` (updated at 1ed0eae) and mnemonic-engrave F-707 (being extended by the fork thread) cited |
| 08:10Z item 5 closing code mismatch | Citation only: §4.4 registry ("refused and typed again, never accepted, and is not row C3") and row C3's Condition |
| 08:10Z item 6 whole-board disposal | Citation only: custody bullet and Retired (a board retired by P9 or P7 that has taken seeds) |
| 08:10Z item 7 permanent P7 on a board in progress | §4.4 registry, Retired and row P7 (Outcome and Exposure): Retired with no exposure only when no session number has been issued for the CHIPID; otherwise the 07:10Z marking stands, the exposure question is asked as for any retired board that has taken seeds, with the condemned custody and disposal |
| 08:10Z item 8 re-typed precheck entry | §4.4 registry and row C3: the precheck entry typed again for a CHIPID in progress returns the same number; a re-typed revision id that differs is C3 (iii) |
| Plan cross-file ask (plan R25-M4) | §4.4 registry: a closing check that ends in C4 records nothing; the entry stays in progress and its provisioning number is not used up. "Records nothing" is superseded by "records no state change (the id is noted)" (R39 table, R39-N2); kept as history [R40-N6] |

### R39

Review R39 (`UI-R39-review.md`: 0 C / 3 I / 7 M / 9 N) on draft 22 at 50d2acc, with plan
review PLAN-R26's spec-side items (`PLAN-R26.md`: I1, I2, I3, M2, M3, M5, M9, M10), the
UI brainstorm rulings 2026-10-05 08:15Z (the holder flow and the window start) and
08:30Z (six items, on this round's flags), and the fork thread's 08:19Z report (relayed
data, not a ruling). 08:30Z decides every finding that needed a ruling (R39-I2, I3, M2,
M3, M5; PLAN-R26-M3, M5, M10), so no row is pending. The 08:10Z item 1 row, the R38-M6
row and the R38-N8 row above are superseded or narrowed and stay as history. Row ids P1
to P9 and C1 to C12 are unchanged.

| Finding | Fold |
|---|---|
| R39-I1 / PLAN-R26-I1, I2 holder flow (08:15Z items 1 and 2) | §4.4 holder bullet: the holder reports the precheck's CHIPID and revision id first; the creator types them, the online app records the CHIPID in progress (the holder's) and returns the number, which goes back with the guide or kit before provisioning step 1; the holder provisions and reports the closing values with the closing code, written on their own check sheet (blank lines with the guide or kit; the plan page does not exist yet); the online app accepts them only with a code matching the number (a mismatch is refused and typed again); the plan is issued after that, with the seeds-taken mark at its issue (07:40Z item 2). Guide order restated. Registry and row C3: a holder's closing report is the closing check of its in-progress entry, under the same rules, replacing R38-M6's exemption. Header and the 08:10Z item 1 row cite 08:15Z |
| R39-I2 / PLAN-R26-I2 holder's closing code (08:30Z item 2) | §4.4 "Its code", the image check's typed inputs and §4.6.2 "A holder's run": a holder's provisioning closing check takes neither the holder id nor the seat number and shows the no-session closing code, over the provisioning number and the CHIPID; §4.6.2's holder sentence is qualified "after the holder's plan is issued". Ruled, not *default* |
| R39-I3 / PLAN-R26-I3 one-button code (08:30Z item 1, option (b)) | §4.4 step 6, "Its code", §4.6.2 Channels and §8.1 step 3 and step 4 gates: the closing check that opens a session shows two codes, once in a board's life: the closing code (provisioning number and CHIPID), typed online, and the session's ordinary code, unchanged, which the fork checks as at any session; the number is never folded into the session's code; the online app accepts the session's code only with the matching closing code. This narrows 08:05Z item 2's single folded code; the "one button entry does both" wording is dropped. §4.6.2 "The plan comes first" and §14 item 8 are unchanged, since the fork's plan and code are unchanged |
| R39-M1 / PLAN-R26-M2 window start (08:15Z item 3) | §4.4 exposure rules: for a CHIPID with a session number issued and no passing check, every window, (i)'s included, starts at that issue, and the question names "session N, issued <date>"; cited in the registry's retirement sentence, step 6, the Retired paragraph and the P7 and P9 Exposure cells |
| R39-M2 / PLAN-R26-M3 P9 exposure (08:30Z item 3) | Registry, Retired and row P9's Exposure: a P9 retirement after a session number was issued asks the exposure question, counted from that issue, as P7 does |
| R39-M3 / PLAN-R26-M5 P7 cause precedence (08:30Z item 5) | Registry and row P7 (Outcome and user text): the permanent cause wins, so a board in progress is Retired; both causes are shown, the permanent one first; an unreadable row not judged under the unknown-id cause (R38-M3) is not a permanent cause |
| R39-M4 P7's stale H0 clause | Row P7's Condition: "(plan H0 records each revision's non-empty rows outside §3b's set from retail units)". §15's 07:15Z row is history and keeps its wording |
| R39-M5 `ROLLBACK_REQUIRED` text (08:30Z item 6) | Row P7's user text: under P7's usual headline, the cause reads "This SeedHammer's OTP carries a rollback flag; it can't be used with Refugium"; routing (any copy, permanent P7) unchanged |
| R39-M6 P1 and P2 user texts | Row P1: "Type the CHIPID and revision id into Refugium, then type the provisioning number it shows into the Sitting; steps 2 to 6 follow" (a holder's variant per 08:15Z); row P2: type the number Refugium shows, or mark "no number" when it shows none |
| R39-M7 wrong provisioning number in the Sitting | §4.4 registry: refused again, the online app shows the CHIPID's number and says "Run the closing check again and type this number into it" (matches plan A9) |
| R39-N1 / fork thread 08:19Z partition table | §4.4 Expected OTP state: the S4-route UNVERIFIED is dropped (plan S4 never runs `load -x` or a flash-update reboot and tests its command log); the unsealed fork images at c0f9379 carry no partition table (one picobin block, an `IMAGE_TYPE` item and the last item, from TinyGo's `rp2350_embedded_block.s`; mnemonic-engrave F-707 extended at 3098076, PR 10); the sealed image stays UNVERIFIED and the F9a/F9b release check proves it. The R38-N8 row is marked as history |
| R39-N2 C4 at the closing check | §4.4 registry: "records no state change (the id is noted, as at row C4)" |
| R39-N3 C3 re-typed precheck entry | Row C3: Check "Image check, then online; or the online precheck entry"; user text adds that the revision id now differs from the one this board's provisioning started with |
| R39-N4 / PLAN-R26-M9 test order | §4.4 registry and row C3: the state is tested first; closing values for a CHIPID not in progress are C3 whatever their code; only for a CHIPID in progress is a mismatched code refused and typed again |
| PLAN-R26-M9 lost sheet, no number | §4.4 step 6 and row P2: a user with no number (complete board, entry not in progress) runs the closing check with "no number" marked, and the online app records C3 (*default*) |
| PLAN-R26-M10 Retired by P9 terminal (08:30Z item 4) | §4.4 registry, Retired and rows P1 and P9: Retired is terminal for every cause; a precheck entry for a Retired CHIPID is refused with "This SeedHammer was retired" and no number is issued |
| R39-N5 quotation mark | §8 step 6: the second ending tick opens its quotation |
| R39-N6 lock-copy combination | §4.4 Expected OTP state: per-bit majority, citing `otp_data.h` ("Locks are stored with 3-way majority vote encoding"); H0 confirms against the datasheet |
| R39-N7 check characters | §4.4 registry: the provisioning number carries check characters, checked when typed into the Sitting |
| R39-N8 "step 1" | §4.4: "provisioning step 1" where the number is meant; §8.1: "wizard step 1" |
| R39-N9 / PLAN-R26-M6, N4 plan-side differences | Plan-side: C3's condition clauses and C7's C8 mention are already in the spec's rows; §3b's "likely" mark and A10's timing wording are the plan's |
| Pending | None: 08:30Z decides R39-I2, I3, M2, M3 and M5 and PLAN-R26-M3, M5 and M10 |

**Addendum, UI brainstorm ruling 2026-10-05 08:35Z.** Both readings are confirmed as
rules, the custody exit is checked for consistency, and the two holder-flow choices are
ruled. The PLAN-R26-M9 row above keeps its *default* mark as history.

| Point | Fold |
|---|---|
| 08:35Z item 1 lost sheet, no number | §4.4 step 6 and row P2: a closing check run with "no number" marked on a complete board whose entry is not in progress is recorded as row C3 (iii); a rule, the *default* mark dropped |
| 08:35Z item 2 every Retired cause terminal | §4.4 registry, Retired and rows P9 and C11: Retired is terminal for every cause (P7, P9 and C11); no later release, image check or entry lifts it; no Retired text offers any exit. Row P7's user text: "a later release may know the revision" is not added when a permanent cause also applies or the CHIPID is Retired |
| 08:35Z consistency check, custody exit: states reached | A board under the custody rule has taken seeds, so its CHIPID is provisioned, in progress (a session number issued before the closing check; a P7 cause that may lift keeps it there; a closing check ending in C4 keeps it there), Retired (P7 or P9 after a session number's issue, or C11) or condemned. A provisioned board stays provisioned through C1, C4 (state unchanged), C7, C9 and C10. Unprovisioned or no entry never takes seeds |
| 08:35Z consistency check, custody exit: ruling | The exit applies to exactly one state: **provisioned** with seeds, the creator's or a holder's; the online app accepts the passing result only for a CHIPID held as provisioned. In progress with seeds reaches it only once its closing check is accepted (provisioned) and a later image check passes. Condemned and Retired (every cause) are terminal and never offered it; their texts give the whole-board disposal. The exit therefore still applies to something and is kept, not deleted. Stated in the custody bullet (with the kit notes' and the Condemned and Retired texts' sentence) and §10.1 |
| 08:35Z holder-flow item 1 | §4.4 holder bullet and the holder's guide order: the holder's provisioning number is printed on the holder's own check sheet, sent with the guide or kit; a rule |
| 08:35Z holder-flow item 2 | §4.4 holder bullet, registry and provisioning step 1: the Sitting asks for the number after the read-only precheck and before provisioning's first write, for holders and creators alike; a rule |

### R40

Review R40 (`UI-R40-review.md`: 0 C / 0 I / 7 M / 7 N) on draft 22 at 6ea90f0, with plan
review PLAN-R27's spec-side items (`PLAN-R27.md`: M1, M2, M4, M5, N6, N7) and the UI
brainstorm ruling 2026-10-05 08:55Z, which confirms four readings as rules: (1) a
condemning result escalates a Retired CHIPID to condemned, which never goes back; (2)
every window with no passing check counts from the first session number issued; (3)
C3's lost-sheet reason is a wording fix only; (4) the holder writes the CHIPID and
revision id by hand on blank lines (folded in the R40-M2 row; "four" per R41-N4). R40-M4's P1-entry rule stays *default*.
The 08:35Z holder-flow item 1 row above ("sent with the guide or kit") and the R39-I1
row's "before provisioning step 1" and "blank lines with the guide or kit" are narrowed
by R40-M1 and R40-M2 below and stay as history. Row ids P1 to P9 and C1 to C12 are
unchanged.

| Finding | Fold |
|---|---|
| R40-M1 "before provisioning step 1" | Header, §4.4 holder bullet (twice) and registry: the holder's number arrives after the read-only precheck and before provisioning's first write (08:35Z holder-flow item 2); "The precheck entry is required before provisioning writes anything". The holder's guide reaches the holder before their precheck, since its first instruction is to run it; the check sheet carrying the number follows once the creator has typed the precheck entry (*default*). Row P1's holder variant aligned. Plan A9's quotation of "before provisioning step 1" follows (cross-file ask) |
| R40-M2 / PLAN-R27-M4 holder's check sheet | §4.4 holder bullet and guide order, row P1 and §4.6.2 "The paper": the holder's own check sheet is printed by the creator's online app with only the provisioning number and its check characters (08:35Z holder-flow item 1), and blank lines on which the holder writes the CHIPID and revision id by hand at the precheck and the two closing values at the closing check; the CHIPID and id are not printed, so the sheet stays the holder's own copy of what the board showed (PLAN-R27-M4 option (a); R40-M2's printed-lines fix is not taken). A holder who stopped after the precheck runs it again and then types the number. Plan A11 aligns (cross-file ask) |
| R40-M3 / PLAN-R27-N7 window start (08:55Z item 2) | §4.4 registry, step 6, the exposure rules, the question's fill-in, Retired and the P7, P9 and C11 Exposure cells: a CHIPID with no passing check counts every window from the issue of the first session number issued for it; C11's cell reads "counted from its last passing check, or, with none, from its first session number's issue". Ruled, not *default* |
| R40-M4 P1 entry on a held CHIPID | §4.4 registry and row P1's Outcome: a precheck entry for a CHIPID held as provisioned or condemned is refused and issues no number (no downgrade; the board is not the one held under that CHIPID, or the CHIPID was mistyped; the user is pointed to the guide); one for a CHIPID recorded unprovisioned, or with no entry, is recorded in progress like any new entry (*default*). Plan A9 adds the tests (cross-file ask) |
| R40-M5 Retired and the image-check pointer | §4.4 registry's no-downgrade sentence: for a Retired CHIPID the online app shows the Retired text for its cause instead of pointing to an image check |
| R40-M6 lost code at a one-button closing check | §4.4 "Its code": for a session opened at provisioning's closing check, while the CHIPID is in progress, the disabled mint reason says "Run the closing check again on the offline computer, typing the provisioning number and session N; it shows both codes again"; step 6: while the entry is in progress the closing check may be run again whatever the sheet already holds, marking that the sheet has no values yet. Plan A9 adds a test (cross-file ask) |
| R40-M7 C3's lost-sheet reason (08:55Z item 3) | Row C3's user text: for a CHIPID held as provisioned, "a lost sheet can't be checked against the board" (a closing check compares nothing with what the board held at provisioning); for a CHIPID with no entry, the earlier reason stays. Wording only; 08:35Z item 1's routing is unchanged, and R40-M7's alternative (giving back the registered values) is not adopted |
| R40-N1 / PLAN-R27-N6 holder's window reason | §4.4 exposure rules: "A holder's code carries no session number and the holder takes no seed before their plan is issued (holder bullet above), so …"; the rule is unchanged |
| R40-N2 one-button closing code in the step-3 lists | §4.6.3 item 9 and §8 step 3: "and, for a session opened at provisioning's closing check, its closing code with the closing values"; §8.1: "the session's own code (typed on the fork, and online with the closing code) and the closing code" |
| R40-N3 P7 "recorded unprovisioned" | Row P7's user text: "For a CHIPID not in progress, recorded unprovisioned, …" |
| R40-N4 states not in progress | §4.4 registry: "a CHIPID in any state but in progress (unprovisioned, provisioned, Retired, condemned or with no entry)" |
| R40-N5 P2 holder variant | Row P2: "(a holder: the number on their own check sheet)" |
| R40-N6 §15 drift | §15 intro names 08:35Z (and 08:55Z, R40, PLAN-R27 and the framework addendum); the R38 "plan R25-I2" row and the R38 addendum's "Plan cross-file ask (plan R25-M4)" row are marked superseded and kept as history |
| R40-N7 sub-id (i)'s reason | §4.4: one list, "an added or changed boot key slot, a rehearsal key, a written row outside §3b's set, or an OTP change between the provisioning reads", plan A7's shown string, noted as merging 07:45Z item 1 and 08:05Z item 5 without changing either |
| PLAN-R27-M1 closing code only on a pass | §4.4 step 6: the closing code, the dump hash and the `KEY_INVALID` value are shown only when the closing check passes, as any check's code is; a closing check that does not pass (a condemning row, C4, C7 or C9) shows its row and pick and none of them. Mirrors the plan's fold of PLAN-R27-M1 |
| PLAN-R27-M2 the "no number" closing code | §4.4 step 6: the "no number" mark is its own input to the closing code, never a number such as zero, so a no-number input never equals a numbered one; the "no number" form is recognised by its typed mark, not by the code's value (two short codes can coincide), and the Sitting shows the mark beside the code; plan A7 defines the encoding (presence byte 0x00 alone, or 0x01 and the number) and vectors |
| PLAN-R27-M5 condemning result on a Retired CHIPID (08:55Z item 1) | §4.4 registry and Retired: terminal means no exit, not no escalation; a condemning result on a Retired CHIPID (any condemned row, C3 included) records it condemned, with that row's sub-id, text and exposure, and it never returns to Retired. Ruled, not *default* |
| Plan-side differences (R40, not counted) | A9's "since provisioning, <date>" fill-in, A11's printed CHIPID and id (R40-M2), A9's "before provisioning step 1" (R40-M1), and A9 tests for R40-M4 and R40-M6: plan-side (cross-file asks) |
| PLAN-R27-M6 session number only in progress or provisioned | §8.1 step 3: a session number is issued only for a CHIPID in progress or provisioned; Start or Resume is refused for any other state (plan A9, S4) |
| PLAN-R27-M7 custody exit is text only | §4.4 custody bullet: the exit is text in the kit notes and the registry view, with no online action (plan §3b, A9) |
| PLAN-R27-M8 provisioning as a window's start | §4.4 exposure rules: provisioning, as a window's start, is the P1 (precheck) entry (plan A9) |
| PLAN-R27-M9 where the "later release" line is left out | §4.4 row P7's user text: left out by the Sitting for a permanent cause, by the online app for a Retired CHIPID (plan A7, A9) |
| Pending | None: 08:55Z decides R40-M3, R40-M7 and PLAN-R27-M5; R40-M4 and the guide's timing (R40-M1) are *default* (the guide's timing since confirmed, 09:25Z item 2; RC2-N5) |

### Slint addendum

The framework addendum `design/SPEC_framework_slint.md` (refugium-wallet PR 3, head
commit 12d81b1c183006a83c19c19f074600f7adfe088f, merged at a8dd5f2) proposes, in its
§10, changes to this spec and to the plan. The UI brainstorm thread ruled on them,
relayed (UI brainstorm ruling 2026-10-05 06:36Z): P-1 to P-11, P-15, P-17 ("none"), P-19 to P-22 adopted as proposed;
P-6 with its interim; P-12 and P-14 adopted; P-13 held (accepted later, Brian's decision 2026-10-05 10:35Z); P-13a already settled; P-16's
two bullets and helper note adopted verbatim as the owner's copy; P-18 adopted as the
proposed default, *pending* Brian (O-8). The addendum's open items O-1, O-2, O-5 to O-8,
O-10 and O-12 stay open in plan §9, cited to the addendum; this spec answers none of
them. Plan-targeted proposals are the plan's to fold and are listed here only.

| Proposal | Fold |
|---|---|
| P-1 §4.5 Framework | §4.5: Brian adopted Slint (pure Rust) on 2026-10-05 at 03:41 UTC, after the spike, with one Nix flake cross-building all three platforms; how this spec's rules are met in Slint and how builds are made reproducible is in `design/SPEC_framework_slint.md`, which this spec governs; the rest stays framework-neutral. Cites PR 3's head commit |
| P-2 §14 item 1 | §14 item 1: closed by Brian (2026-10-05 03:41), Slint; still open under the plan's gate G: macOS builds (addendum G-14, O-1) and the Slint licence (addendum O-5) |
| P-3, P-4, P-5, P-6, P-7, P-8, P-9, P-10, P-11 | Plan-side (gate G, §9 item 1, §0 Baselines with PR 3's head commit, A0 with its interim on O-10, R1, R4, A0 and A0d, S1, lane U) |
| P-12 secret widget for the passphrase and RPC password | §10.1: the profile passphrase and the RPC password use the secret text-field widget, though they are not secrets in §10.1's sense (O-11 decided for this point) |
| P-13 residuals of key events and displayed words | Accepted (Brian's decision, 2026-10-05 10:35Z, "Accept" on the P-13 card): §10.1 gains the addendum's residual bullet (single keystrokes and single displayed words may stay in freed memory; no full secret assembled outside the locked buffer; core dumps off while a secret is held). O-11 closed |
| P-13a Jade in v1 | No text change: v1 is Coldcard only and Jade is deferred (Brian, decision card 2026-10-05 03:41Z), as §4.3, §13 and §14 item 3 already say; the addendum's off-by-default-feature text is not folded, since Jade is simply absent from v1. Plan §9 item 3 is the plan's |
| P-14 secret fields in the accessibility tree | §10.1 (and §5.5's wording): by default a secret field is exposed by its role and a label such as "Passphrase, 14 characters, hidden", without its value; the value only after the per-screen opt-in, with its warning. Amended by UI brainstorm ruling 2026-10-05 09:20Z, item 4: the label is "Passphrase, hidden" and the length comes only after the opt-in (R41 table, R41-N8) |
| P-15 Core discovery | §4.2 "Finding the node": the cookie in the network-specific data directory, or `-rpccookiefile`; Core 28.0's Windows move to `%LOCALAPPDATA%\Bitcoin`, both checked; an unreadable cookie gives a clear error and the `rpcauth` path; `test` and `testnet4` kept apart; custom signets told apart. Plan A1's part is the plan's |
| P-16 crashes, logging and residual writes | §10.3: "Crashes and logging" and "Residual writes" bullets and the helper note, verbatim as the owner's copy (edited since with the owner's word, UI brainstorm ruling 2026-10-05 09:20Z, item 5: R41 table); the crash text never says what did or did not happen; the next-start guidance after a send cites its dependency on P-21 |
| P-17 software rendering control | None: no visible control; the choice stays the addendum's command-line flag or environment variable (G-4). No text change |
| P-18 D1 architectures | §2 D1: Linux and Windows on x86_64, macOS universal (x86_64 and arm64), the proposed default, *pending* Brian (addendum O-8); not asked now |
| P-19, P-20, P-21, P-22 | Plan-side (§8 risk 7, lane A's `unwrap_used`/`expect_used`, the pending-broadcast record in A2, A4 and U2, A0's static-Nix precondition). §10.3 cites P-21 |
| Open items O-1, O-2, O-5 to O-8, O-10, O-12 | Open; not answered here. O-6 is cited at D3 [R41-N7], O-8 at D1, O-11 at §10.1, closed (P-12 and P-14 decided; P-13 accepted, Brian's decision 2026-10-05 10:35Z) |

### R41

Review R41 (`UI-R41-review.md`: 0 C / 0 I / 9 M / 8 N) on draft 22 at 132005f, with the
UI brainstorm ruling 2026-10-05 09:20Z: item 3 confirms R41-M8's reading of 08:30Z item
1; item 4 amends P-14 (R41-N8); item 5 gives the owner's word to edit P-16's verbatim
copy as proposed (R41-M5, R41-M6, R41-N1), recorded below as owner edits; items 1, 2
and 6 are plan-side (O-10 and S1's builders, R4's mirror wording, U1's test pending
P-13). The R41-N6 edit to the same copy and R41-M4's reading are confirmed by the same
09:20Z ruling. The review's addendum defects and its plan-side differences are the framework thread's and
the plan's. Row ids P1 to P9 and C1 to C12 are unchanged.

| Finding | Fold |
|---|---|
| R41-M1 secret displays | §10.1: a secret display (words or an ms1 string shown, not typed: the hot child's words, a seed loaded from its plate) follows the secret-field rule: its role and a label such as "Word 3 of 24, hidden" by default, the words only after the opt-in; §5.5: "The values of secret fields and secret displays are the one exception" |
| R41-M2 revision id in a holder's closing report | §4.4 holder bullet and the holder's guide order: the holder reports the revision id their closing check showed, with its check characters (compared on screen with the id written by hand on their sheet), beside the `KEY_INVALID` value, dump hash and closing code; the online app compares the id with the registered one as at the creator's closing check, a difference being row C3. Plan A9 holder gate (3) and its test follow (cross-file ask) |
| R41-M3 exposure on escalation from Retired | §4.4 registry and the Retired paragraph: when a Retired CHIPID is condemned, an exposure question already answered at its retirement stands and is not asked again; (i) and (ii) expose by themselves. Matches plan A9 |
| R41-M4 the testnet profile's chain (09:20Z) | §4.2 new bullet "Which chain 'Testnet' is" (UI brainstorm ruling 2026-10-05 09:20Z, not *default*): the chain is bound at creation and never switches; a testnet profile is bound at creation to `testnet4` when the node is Core 28.0 or newer, else to `test` (testnet3); a node on the other chain is "wrong network for this profile"; node floor consequence: `testnet4` needs Core 28.0 (`chaintype.cpp`, absent at v27.0, present at v28.0, checked), so 26.0 and 27.x serve only testnet3, which Core 28.0 marks deprecated (`chainparamsbase.cpp` at v28.0, checked); mainnet, signet and regtest keep the 26.0 floor; the profile's text tells a Core 26 or 27 user that testnet3 is deprecated ("Your node is Core <v>: this profile uses testnet3, which Bitcoin Core 28.0 deprecated; testnet4 needs Core 28.0 or newer."). Plan A1 names the mapping in its chain-map test (cross-file ask) |
| R41-M5 P-16's pointers (owner edit, 09:20Z item 5) | §10.3 "Crashes and logging": "follow the resume rules (§4.6.3, §4.6.5) and the wipe rule (§4.4), and treat a plate not shown as 'engraving completed' as §8 step 6, §8.2 and §4.6.3 'Resume' direct"; the SeedHammer engraves on its own USB-PD supply, disconnected from both computers (§4.4 "Each cycle"), so a crash interrupts a payload write, never an engraving; the closing sentence drops "or an engraving" and now reads "false after a broadcast, or during a payload write". Owner edit of the verbatim copy |
| R41-M6 residual writes (owner edit, 09:20Z item 5) | §10.3 "Residual writes": "A sitting writes no file outside the sitting drive, tmpfs included; the writes its steps name (provisioning's writes, payloads and wipe payloads to the SeedHammer, a plan stick's wipe) are not residual writes." Owner edit of the verbatim copy |
| R41-M7 condemned CHIPID at the precheck entry | §4.4 registry and row P1's Outcome: a precheck entry for a CHIPID held as condemned is refused with the Condemned text (condemned is terminal), not the "not the board Refugium holds" text; the no-downgrade pointer shows the Retired or the Condemned text for a Retired or condemned CHIPID, since no image check lifts either. Plan A9 follows (cross-file ask) |
| R41-M8 one-button acceptance (09:20Z item 3) | §4.4 step 6: while the CHIPID is in progress, the closing values, the closing code and the session's code are one entry, accepted or refused together (refused, typed again); once the CHIPID is provisioned, that session's code is accepted from an ordinary image check of session N like any session's. Ruled, not *default*. Plan A9 adds the tests (cross-file ask) |
| R41-M9 "since" in the exposure question | §4.4: the question reads "During or since <the last passing check>, did …", so the named session (session N, the session a passing check opened, provisioning or a holder's plan issue) is inside the window; window unchanged. Plan A9's text test follows (cross-file ask) |
| R41-N1 "and nothing else" (owner edit, 09:20Z item 5) | §10.3: "with the version and the source location, and nothing else but the documented hints: it never says what did or did not happen". Owner edit of the verbatim copy |
| R41-N2 (i)'s window start | §4.4 exposure rules: with a session issued and no passing check, every window but (i)'s starts at the first session number's issue; (i)'s start, the P1 entry, precedes it and exposes the same seeds |
| R41-N3 C3's lost-sheet reason | Row C3's user text: for a provisioned CHIPID, "Without its check sheet, this board can't be checked against what it held at provisioning: a closing check compares nothing, so it would accept any change made since"; for any state but provisioned or no entry, "Refugium shows no provisioning in progress for this SeedHammer". Wording only, under 08:55Z item 3 |
| R41-N4 citations of 08:55Z item 4 and 08:35Z | 08:55Z item 4 cited in the §4.4 holder bullet (twice), §4.6.2 "The paper" and the header; the R40 intro says "four" readings; "printed" is cited to the R40-M2 fold and plan A11, and 08:35Z holder-flow item 1 only for the number going on the holder's own sheet |
| R41-N5 the holder's re-run precheck | §4.4 holder bullet: the CHIPID and id are written "from their Sitting's precheck screen (the precheck run again if the Sitting was stopped)", matching the guide order and row P1. Plan S4 "Codes and records" aligns (cross-file ask) |
| R41-N6 P-16's helper note (owner edit, 09:20Z) | §10.3 "Residual writes": "Note for the owner" dropped and "the addendum's G-4 no-write test" written. Owner edit of the verbatim copy under UI brainstorm ruling 2026-10-05 09:20Z, not *default* |
| R41-N7 D3 packaging | §2 D3: "Packaging is Brian's (*pending*, framework addendum O-6); the framework thread recommends …"; the Slint table's open-items row cites O-6 at D3 |
| R41-N8 P-14's label (09:20Z item 4) | §10.1: the default label is "Passphrase, hidden"; the value and its length are exposed only after the opt-in. Amends P-14's adopted text; the Slint table's P-14 row notes the amendment. Ruled, not *default* |
| Addendum defects 1 to 8 | Not folded here: the framework thread's (`design/SPEC_framework_slint.md` is not edited by this thread) |
| Plan-side differences | "With the guide or kit", A1's custom-signet mechanism on nodes before 29.0, the S4 P7 Exposure cell, and A9's wording for R41-M2, M3, M7, M8 and M9: plan-side (cross-file asks) |
| Pending | None: 09:20Z decides R41-M4, R41-M8, R41-N6, R41-N8 and the P-16 owner edits (R41-M5, M6, N1) |

### Re-check R28/R41

The re-check `RECHECK-R28-R41.md` (0 C / 0 I / 9 M / 7 N, cited RC28-*) of the R41 fold
and the plan's PLAN-R28 fold at 23d2c43, with the UI brainstorm rulings 2026-10-05
09:25Z (item 1, plan A1's block-1 fallback, is plan-side; item 2 confirms the holder's
guide-first flow) and 09:30Z (item 1: the P-16 edits beyond R41's proposals are owner
edits, the PD-supply claim to be verified in the plan's R2; item 2: "Word 3, hidden";
item 3: F9a's builders, plan-side). Row ids P1 to P9 and C1 to C12 are unchanged.

| Finding | Fold |
|---|---|
| 09:25Z item 2 the holder's guide first | §4.4 holder bullet: the guide reaches the holder before their precheck and carries no number, cited to 09:25Z item 2; the *default* mark dropped |
| RC28-M1 header | The header's "(*default*)" on the testnet profile's chain dropped: the UI brainstorm thread relayed at 09:20Z its confirmation of both the mapping and the Core 26/27 deprecation line (not quoted verbatim; RC2-N1) |
| RC28-M2 testnet profile with no node | §4.2 "Which chain 'Testnet' is": a testnet profile created with no node reachable is bound at its first successful connection, before any address is shown (*default*). Plan A1 owns the chain label and the testnet3 text, with tests (cross-file ask) |
| RC28-M3 P-16's extra edits (09:30Z item 1) | Confirmed as owner edits (the PD-supply sentence, the dropped "or an engraving", the §4.6.3 "Resume" pointer, "provisioning's writes"). §10.3 marks the PD-supply sentence a device claim to be verified in the plan's R2 rehearsal; if R2 finds otherwise, "or an engraving" goes back in |
| RC28-M4 next-start states | Plan-side (S5's payload-write record, U3's plate guidance at the online app's next start); §10.3 unchanged |
| RC28-M5 secret display label (09:30Z item 2) | §10.1: "Word 3, hidden" by default, the word count and the words only after the opt-in |
| RC28-M6 holder's missing line | §4.4 holder bullet: a report missing the revision id, the `KEY_INVALID` value or the dump hash is refused and typed again, recording nothing (*default*). Plan A9 follows |
| RC28-M7 one entry against C3 | §4.4 step 6: an entry with that session's code missing or mistyped is refused and typed again before any verdict, except that a revision id differing from the registered one is row C3 whether or not the session's code is there (*default*). Plan A9 follows |
| RC28-M8, M9, N1 to N4, N6 | Plan-side |
| RC28-N5 "which" | §4.4 holder bullet: "the creator sends that sheet to the holder once the precheck entry is typed" |
| RC28-N7 row P1's citation | Row P1's user text: "printed there by the R40-M2 fold", 08:15Z item 1 and 08:35Z holder-flow item 1 cited for the number going back on the holder's own sheet |
| RC2-M1 order of the one-entry checks | §4.4 step 6: (1) a closing code not matching the provisioning number is refused and typed again, never row C3; (2) once it matches, a differing revision id is row C3 whether or not the session's code is there; (3) then a missing or mistyped session code is refused and typed again (*default*). Plan A9 and its test follow |
| RC2-M2 to M4, N7 | Plan-side (U1 depends on A1; A9 records the per-plate "engraving completed" mark, *default*; S6's run-in-progress record; A1's default-signet node) |
| RC2-N1 RC28-M1's basis | The row cites the 09:20Z confirmation as relayed by the UI brainstorm thread, not verbatim |
| RC2-N5 stale *default* | The "Pending" row notes the guide's timing since confirmed (09:25Z item 2) |
| Pending | None: 09:25Z and 09:30Z decide the guide timing, RC28-M3 and RC28-M5; RC28-M2, M6 and M7 (as ordered by RC2-M1) are *default* |
| 09:45Z item 1: custom signets | §4.2 "Finding the node": on Core 26.0 to 28.x a custom signet's `signet_challenge` comes from `getblocktemplate` with rules `["segwit","signet"]` (non-main chains skip the not-connected and initial-sync checks), Core 29.0 and later from `getblockchaininfo`; the source lines are cited and marked verified by reading the source, not by running a node. Plan A1 follows |
| 09:45Z item 2: three defaults confirmed | §4.2 "Which chain 'Testnet' is" (no node reachable, bound at first connection), §4.4 holder bullet (a missing line is refused and typed again) and §4.4 step 6 (the check order) are rules, the *default* marks dropped; the plan's per-plate "engraving completed" record (A9) and S6's "run in progress" record likewise. RC28-M2, M6, M7 and RC2-M1, M2 to M4 rows above stay as history |

### 09:50Z ruling

| Item | Fold |
|---|---|
| 09:50Z item 1: §4.5 macOS (P-1) | §4.5: the Nix flake's Linux and Windows builds are proven; macOS has not been attempted yet (addendum G-14, O-1). The P-1 row above stays as history |
| 09:50Z item 2: P-23 archives | Plan only (S7, F9b, R4); no spec text changes |

### Brian's decision 2026-10-05 10:35Z (P-13)

| Item | Fold |
|---|---|
| P-13 accepted | §10.1: new "Residual" bullet, the addendum's P-13 text verbatim; the P-13 placeholder row above replaced. O-11 closed (P-12, P-13 and P-14 all decided); the Slint addendum table's intro and open-items row now say so; the draft note's "held" and the R41 table's intro ("U1's test pending P-13") stay as history. RECHECK-1035 (Sonnet): 0C/0I/3M/2N, folded; its Nit 2 (the addendum's own O-11, P-13 and §3 rows) is the framework thread's |

### Brian's decisions 2026-10-05 11:00Z (gate G, framework thread)

| Item | Fold |
|---|---|
| O-1, O-5 | §14 item 1 and §4.5: macOS cross-built on Linux; Slint royalty-free licence 2.0 with the badge; gate G waits only on G-14. The P-2 row and the 09:50Z §4.5 row above stay as history |
| O-6 | D3: tarball and AppImage approved; the .deb not yet confirmed (plan §9 item 11) |
| O-2 | Plan-side (gate G, §9 item 1): the arm64 start stays in R1 (G-17) |

### Brian's decision 2026-10-05 11:07Z (the .deb)

| Item | Fold |
|---|---|
| O-6 | D3: the .deb ships, installing the udev rules; O-6 fully decided (addendum draft 29). The 11:00Z O-6 row stays as history |

### Brian's decision 2026-10-05 13:51Z (macOS tier 2)

| Item | Fold |
|---|---|
| macOS tier 2 | §14 item 1 and §4.5: Linux and Windows are tier 1; gate G is met without macOS; G-14 gates only a release carrying macOS; v1.0 without macOS is the addendum's O-13. D1's platform list is unchanged (one codebase for all three). The 11:00Z rows above stay as history |

### Brian's decision 2026-10-05 13:52Z (O-13)

| Item | Fold |
|---|---|
| v1.0 without macOS | §14 item 1: v1.0 ships on Linux and Windows; macOS joins the first release after G-14 and G-17 pass. D1 unchanged |

### mr1 spec PR 45 (§9 Q43) and Brian's decision 2026-10-05 13:43 ("Every card")

Source: mnemonic-refugium master af81664, §5c *Minting from the hot child's public
record*, §7 `create` and `verify` (parentage form), §9 Q43, and the spec thread's
companion notes. FOLLOWUPS `mr-gui-m0e-hot-child-public-record` resolved.

| Item | Fold |
|---|---|
| Every card names the hot child | §4.6.1: the first setup mints the child from its record; every later one names it by mr's sharing form, the newest card naming the child given as `--sibling` or `--bundle-card`; mr's own-card question and "unconfirmed" line shown verbatim and answered by the user; the hot-seat rule kept for `--hot-on` with `--hot`. §7 device loss (3) and §12 follow |
| Tried children and passphrase answer | §4.6.4 hot-seed field: every child typed and not used is given to `create` as a tried `--hot-record` value (its public record only); the parent-passphrase answer |
| Companion note 1: `hot_public_record` | §4.1 rows: the record carries the BIP 84, 49 and 44 account xpubs beside BIP 86; plan M0d gives the signature |
| Companion note 2: the whole parentage form | §4.6.4 and §4.6.5: the closing sitting runs mr's `verify` parentage form, history rerun included, with seed P and its passphrase, never the child's words; the old fallback (a passphrased parent given as the child's words) removed; on every setup whose card names the child |
| Companion note 3: stale mr1 line references | §14 item 7 closed and rewritten with section references in place of the L8006, L10994 and L8061 line numbers |

### Review UI-Q43-fold-review-r1 (0 C / 8 I / 9 M / 3 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r1.md`.

| Finding | Fold |
|---|---|
| I-1 §4.1 `--hot-on` preconditions | §4.1 `hot_child` row: both forms' preconditions, checked online by the record mint and rerun by the parentage form, every hot-seat card holding the child named |
| I-2 check sheet | §4.6.2: the spending line on each setup whose card names the child |
| I-3 seed P at later sittings | §12: a later setup's closing sitting takes seed P and its passphrase, counted in the plan, seed list and "What you will need"; plan A9 test |
| I-4 parentage refusal line | §4.6.4: mr's text and remedy per refusal kind; the app's re-type line only after a derived-child mismatch with seed P confirmed, on the minting setup; a whole-bundle line on a sharing-form setup |
| I-5 index on later setups | §4.6.1: i from the named cards' entry (mr's history floor), never `hot_floor`; `hot_public_record` called again at i; plan A9 |
| I-6 several hot-seat cards | §4.6.1 and §4.1: every given card whose hot seat holds the child named with `--hot-on`; any one entry card otherwise |
| I-7 letter not free on a later card | §4.6.1: *default* mint without the sharing form, with a kit note; open for Brian in §14 item 7 (decision card) |
| I-8 | Plan-side (M0d/M0e split, §9 item 6) |
| M-1 | §4.6.5 and §14 item 11: mr refuses the record mint for a passphrased parent until verify takes passphrases; step 2 warns |
| M-2, M-3, M-4, M-9, N-3 | §4.6.1 and §4.6.3 reworded: no search in a record run; the hot-seed field moves the index; the full argument set; one own-card question per unconfirmed card, asked again at the sitting; mr's own "closing sitting checks it" tail kept, the app's note dropped |
| M-8 | §4.1 `verify_set` row points to `hot_child` for parentage |
| M-5, M-6, M-7, N-1, N-2 | Plan-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r2 (0 C / 4 I / 7 M / 5 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r2.md`.

| Finding | Fold |
|---|---|
| I-A A9 and S6 need M0e | Plan-side |
| I-B a cold seed typed as the child | §4.6.4: an online fingerprint pre-check before the record is kept; check (f) and the sitting's "seed <L>'s own" print mapped to an exposure text, never mr's "load the child on the signer" |
| I-C later-setup mismatch | §4.6.4: the earlier pass proves the child, so the app asks to type seed P and its passphrase again; no compromise flow |
| I-D seed P's letter on a later card | §4.6.1 and §4.6.3: P's letter is in use on a later setup; a clash with a seed that cannot be remade takes the same *default* as the child's letter, found at step 2 or 4; §14 item 7's question widened (to be confirmed against the build, raised with the mr1 spec thread) |
| M-A | Plan-side (only hot-seat cards named; the rest only given) |
| M-B | §4.6.1: the sitting asks again, in parent-run wording, only about cards seed P cannot decide |
| M-C | §4.6.1: after a "no", another card is offered; if every one is disowned, the setup mints without the sharing form |
| M-G | §4.6.4: a record not matching the card's entry is the app's fault (plan stick written again); "seed <L>'s own" mapped (I-B) |
| N-1 | "What you will need": seed P on a later setup; plan A10 |
| N-2 | §4.6.1 and §12: a setup minted without the sharing form needs neither seed P nor the parentage check |
| N-4 | §4.6.1: `--sibling-keys` where neither a fingerprint nor a Pubkeys TLV key |
| M-D, M-E, M-F, N-3, N-5 | Plan-side |

### Review UI-Q43-fold-review-r3 (0 C / 4 I / 6 M / 5 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r3.md`.

| Finding | Fold |
|---|---|
| I-1 pre-check split | §4.6.4: hot seats excluded as cold seeds; a hot-seat match takes mr's (g) or compromised text; a cold seat with the child's letter takes the guardrail remedy then the exposure text; field-typed words only |
| I-2 exposure remedy | §4.6.4: remake each of K's seats, plan a move where funded, K into the exposure ledger; when K = P a new, unexposed parent |
| I-3 P's own words | §4.6.4: a P-letter question before the letter test and the fingerprint compare, covering passphrased and no-seat P; the sitting mapping kept as a backstop with a wipe result code |
| I-4 no earlier pass | §4.6.4: "unreachable" dropped; with no pass yet, mr's remedy then a line covering every setup naming the child |
| M-1 | §4.6.1 and §4.6.3: only another seed of P's letter clashes |
| M-2 | §4.6.1: the app names its own card and asks again; the kit note names no disowned set |
| M-4 | §4.6.1: the parent-letter clash tagged *inferred*; FOLLOWUPS `mr-gui-q43-parent-letter-clash` added (the spec thread is folding a parent-fingerprint field) |
| M-5 | §4.6.4: the pre-check runs at entry and again at the mint |
| M-6 | §4.6.4: the kit notes' fingerprint line dropped (offline only) |
| N-1 | "What you will need": only setups whose card names the child |
| N-4 | §4.6.4: the record rebuilt from the profile's hot seed before the plan stick is written again |
| N-5 | §4.6.4: a holder-record match has its own text |
| M-3, N-2, N-3 | Plan-side |

### Brian's decision 2026-10-05 14:20 ("Mint without")

| Item | Fold |
|---|---|
| Letter clash on a later card | §4.6.1 and §14 item 7: a later setup whose card cannot take the hot child's letter is minted without the sharing form, with the kit note; seed P's letter follows the same rule (*default*, the card asked only about the child's letter) |

### Review UI-Q43-fold-review-r4 (0 C / 1 I / 6 M / 6 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r4.md`.

| Finding | Fold |
|---|---|
| I-1 pass order | §4.6.4: mismatch texts keyed on any setup's pass with this record (plan stick and same-session sitting drive); a later setup without a pass first runs the first setup's check |
| M-1 | §4.6.4: fingerprint compare first; the P-letter question only for a passphrased or unexported P, with a "not sure" path that keeps nothing |
| M-2 | §4.6.4: every cold-seat match is the typed seed itself (exposure text); the guardrail branch dropped for typed words |
| M-3 | §4.6.4: the step-4 rerun wipes the profile's hot seed; no re-asked question |
| M-4 | §4.6.4: a holder match enters the exposure ledger with move-if-funded |
| M-5 | Step 7's online mapping lists the new outcomes |
| N-1 | §4.6.4: for K other than P, the next step restored |
| N-2 | §4.6.4: the sitting backstop called unreachable through the app |
| N-4 | §4.6.1: the "Refugium made set <id>" line only when the profile's records show it |
| N-5 | §4.6.3: P's letter checked on any setup whose card names the child |
| M-6, N-3, N-6 | Plan-side |

### Review UI-Q43-fold-review-r5 (0 C / 2 I / 6 M / 6 N) and mr1 PR 47

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r5.md`. mr1 PR 47
(0cf68d8) adds `--hot-parent-fp` (§5c *The parent's fingerprint*).

| Finding | Fold |
|---|---|
| I-1 step-4 rerun scope | §4.6.4: the rerun only for the setup whose field took the words; a later setup never wipes the hot seed (a cold seat matching it is mr's (f) guardrail, the seat remade); the hot-seat clause carries mr's (g) qualifier |
| I-2 "not sure" | §4.6.4: the first words' public record kept in memory and compared with the menu's words; leaving the field puts seed P in the exposure ledger |
| M-1 | §4.6.4: a cold-seat match names index i + 1 with mr's guardrail note |
| M-2 | §4.6.4: every pass on the sitting drive for this record counts, any session |
| M-5 | Step 7: the minting setup's check, the plate re-check and mr's history and floor remedies added; seed P's retype is a sitting action |
| M-6 | §4.6.4: a key or account mismatch with letter and fingerprint matching blames the plate or card, not seed P |
| N-1, N-2, N-4, N-6 | §4.6.4 step-4 text verbatim; the holder branch's next step; "the setup that minted the child (set <id>)"; a restored profile's re-ask shows the card's id and entry |
| PR 47 | §4.6.1: `--hot-parent-fp` read from seed P's own signer or plate, never a seat; mr refuses before engraving; the app check stays as backup; FOLLOWUPS resolved |
| M-3, M-4, N-3, N-5 | Plan-side |

### Review UI-Q43-fold-review-r6 (0 C / 2 I / 5 M / 5 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r6.md`.

| Finding | Fold |
|---|---|
| I-1 `--hot-parent-fp` source | §4.6.1: the export made on seed P's own signer (step 3 on the first setup; the profile's record of it later), never a lookup by letter, a holder record or a TLV; the first setup always passes it |
| I-2 step (1) refusals | §4.6.4: step (1)'s seed-P refusals take the pass-keyed texts; mr's "choose a parent" only after confirmation; field mismatches are the app's fault; the fingerprint-less seat's plate typed at the sitting; step 7 mapping extended |
| M-2 | §4.6.4: a later setup's guardrail case says the seat needs a new seed, not a new child |
| M-3 | §4.6.4: "not sure" compares words 1 to 3 with P's plate or signer, untyped, then asks again |
| M-4 | §4.6.1: the unknown-fingerprint seat reaches step 7; mr's warning shown without its last clause |
| N-1, N-2, N-4, N-5 | §4.1 row and §4.6.1 list `--hot-parent-fp`; i = 15 takes mr's other-parent text; the step-4 rerun's next index stated; the backup check's compare stated |
| M-1, M-5, N-3 | Plan-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r7 (0 C / 2 I / 5 M / 2 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r7.md`.

| Finding | Fold |
|---|---|
| I-1 second field-mismatch text | §4.6.4: "… not `--hot-parent-fp <fp>`: first check seed <L> …" is a seed-P retype until the sitting shows P's exported fingerprint; only "was mistyped here" is the app's fault |
| I-2 step (1) routing | §4.6.4: step (1) has its own outcomes, never step (2)'s branches: fingerprint refusals are a seed-P retype; the unknown-fingerprint key refusal is a real clash (later setup: mint without and engrave again; first setup: new parent and new child); the missing-record refusal is the app's fault |
| M-2 "not sure" compare | §4.6.4: words 1 to 3 compared on the two signer screens (BIP-85 child and seed P's own words), under §4.6.2's rule; no plate |
| M-3 field source | §4.6.1: this setup's step-3 export when P is seated, else the profile's record; a restored profile takes it at "Restore the spending wallet" or step 3; §4.6.4 refuses a passphrase answer contradicting that export |
| M-4 | Step 7: the first setup's new-parent outcome; the plan stick carries the key records of P-letter seats of unknown fingerprint (A10) |
| N-2 | §4.6.1 and step 7: at step 7, mint again and engrave again before any deposit, destroying the plates listed |
| M-1, M-5, N-1 | Plan-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r8 (0 C / 1 I / 3 M / 2 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r8.md`.

| Finding | Fold |
|---|---|
| I-1 field source | §4.6.1: always the child's parent export stored with the child's record (or the restore's export), never a later setup's own export of P; a re-seated P is compared with it at step 2 or 4, another fingerprint minting without |
| M-1 "not sure" | §4.6.4: seed P's words 1 to 3 compared with the first three words typed; "cannot tell" answers "seed <P>'s own" |
| M-2 restored profile | §4.6.6: P's export goes online as a step-3 export, with the child's passphrase; a later setup on a restored profile needs the restore first (*default*) |
| M-3 retype exit | §4.6.4 and step 7: after two confirmed retypes, export P again; a new fingerprint makes the child again |
| N-1, N-2 | "exported for the spending wallet"; "Restore the spending wallet" cited as §4.6.6 |

### Review UI-Q43-fold-review-r9 (0 C / 1 I / 4 M / 2 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r9.md`.

| Finding | Fold |
|---|---|
| I-1 retype exit | §4.6.4 and step 7: the exit is keyed on passes; with a pass, retype from plate and record; minting setup without a pass, re-export, then the step-3 remake (never §7's path); later setup, the minting setup's check; a re-export showing <fp> handled |
| M-1 | §4.6.1: a device-loss profile makes a new child, whose field stores its own parent export |
| M-2 | §4.6.1: the re-seated-P compare at step 4, with a re-export offered before minting without |
| M-3 | §4.6.4: the hot-seed field checks only with or without a passphrase; another passphrase surfaces at step (1) |
| N-1 | §4.6.4: "cannot tell" is a third answer |
| N-2 | §4.6.1, §4.6.4: "the child's parent export" throughout |
| M-4 | Plan-side |

### Review UI-Q43-fold-review-r10 (0 C / 0 I / 4 M / 2 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r10.md`.

| Finding | Fold |
|---|---|
| M-1 | §4.6.4: the exit counts only a pass whose run was given `--hot-parent-fp` |
| M-2 | §4.6.4: the re-export-shows-<fp> branch has its own text and end; the remake's new export replaces P's seat export and the child's parent export; the pass branch warns of a lost passphrase |
| M-4 | §4.6.2: the failure menu adds §4.6.4's parentage outcomes |
| N-1 | §4.6.4: the passphrase "as you enter it on its signer", no record |
| N-2 | Step 7: the re-export-shows-<fp> branch |
| M-3 | Plan-side |

### Review UI-Q43-fold-review-r11 (0 C / 0 I / 3 M / 2 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r11.md` (Minor re-check).

| Finding | Fold |
|---|---|
| P2-2 | §4.6.2: the failure menu takes step 7's parentage outcomes, each with an A7 id |
| P2-3 | §4.6.1: the re-seat compare offers "the earlier export was wrong" until a field-given pass proves it |
| P2-4 | §4.6.4 and step 7: a new export re-mints with the child kept; step (2) decides any remake |
| P2-1, P2-5 | Plan-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r12 (0 C / 0 I / 2 M / 0 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r12.md` (Minor re-check).

| Finding | Fold |
|---|---|
| P3-1 | §4.6.2: the parentage menu is plan A7's PA1 to PA13 |
| P3-2 | §4.6.1: "the earlier export was wrong" replaces the child's parent export with this setup's step-3 export and lists the minting setup for a re-mint |

### Review UI-Q43-fold-review-r13 (0 C / 0 I / 1 M / 1 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r13.md` (Minor re-check).

| Finding | Fold |
|---|---|
| M-1 | §4.6.2: plan A7's PA1 to PA14 ("type the hot child again" is PA14) |
| N-1 | Line wrapping left as is |

## Errata of SPEC_no_trace (plan A5d)

Brian, 2026-12-27: "we want to leave no trace anywhere, in the app or core, between
application runs." The rule and the design are in `SPEC_no_trace_v0_2.md` in the
coordinator's folder ("the no-trace spec"). Where an erratum here and the text above
differ, the erratum holds. The text above is not rewritten: its line numbers are cited.

- **NT-E1 (§4.2.1, the node).** Refugium Wallet needs Bitcoin Core 29.0 or newer on every
  network (check 4: `getnetworkinfo` `version` is 290000 or more; "Your node is Core
  <major>.<minor>. Refugium Wallet needs Core 29.0 or newer."). The way older versions name
  their signet challenge, and the sentence "not shown for Core before 29.0", are gone.
  Check 8 (`listwallets`) and its state are gone: a node with `-disablewallet` works. Row
  R6 is gone. Check 9 keeps its number, and its text is: "This Bitcoin Core deletes old
  blocks (it is pruned), so Refugium Wallet cannot read payments made before its oldest
  block." and on the next line "Refugium Wallet needs an unpruned node."
- **NT-E2 (§12.1 step 6, the watch).** Refugium Wallet makes, loads and reads no wallet in
  Bitcoin Core. It works out the addresses itself, lets Core work out the first address of
  each descriptor too, and stops when one differs. Then it reads the blocks from the
  wallet's start to the tip with `getdescriptoractivity`, 100 at a time, and keeps the
  coins in memory and in the save file. The step's states are Ready, In progress, Stopped,
  Address mismatch, Core refused and Watching; their texts and buttons are the no-trace
  spec's 4.6. The reading can be cancelled, and "Go on" goes on where it stopped. "Read the
  chain again" takes the place of "Rescan the chain". Rows E7, E8, E9, E11, E12, E14, E20,
  E30, E35, E36, E37, E38 and E39 are gone. Row E6 has "Go on" (Stopped) and "Retry" (Core
  refused) only. In row E13 "a run's import, or item 5c's pass" reads "a run's reading of
  the blocks", and "with Core's RPC evidence" goes. Row E5 starts at the no-trace spec's
  4.6, step 2.
- **NT-E3 (§12.1, "The scan's end from earlier sessions").** It is gone, with the file
  `scan-records` and its lock (D24-E6, D24-E10): the save file says how far the chain was
  read.
- **NT-E4 (§12.2 and §12.3).** No screen shows the note that Bitcoin Core may have looked
  only from a later block. Every amount and every coin comes from the reading of NT-E2. No
  amount and no address shows before a reading has ended and the first addresses agree. A
  Balance read, a Receive read and a Build first read the blocks that came since.
- **NT-E5 (§12.3, the unsigned PSBT).** Refugium Wallet chooses the size, the fee, the
  change and the outputs itself and builds the PSBT; Core adds what it knows of the inputs
  and outputs (`utxoupdatepsbt`, `getrawtransaction`). Every check of the built PSBT stays.
  Row R9's text is "The payment was not built: <message>".
- **NT-E6 (§10.3, §4.2.1, files).** In its config folder the app keeps `cookie-paths` and
  `app-settings` (with their `.tmp` while they are replaced, and `app-settings.lock`), and
  neither names a Refugium. `scan-records`, `scan-records.lock`, `grid-settings` and
  `last-save-path` are not written, and a signing device's registration file only where the
  holder saves it. The order of the grid's rows and the dismissed notices are kept in the
  save file. The folder for the offline sitting is asked for and never made by the app. The
  saved restore page is not opened in the browser: a note says where it was saved, and K1's
  instruction (`SPEC_minimal_owner_heir.md` K1) ends "then print it from a private window of
  your browser." Create's short-lived files for `mr` are in memory on Linux. When the app
  ends, it empties the clipboard if that still holds the text of the last "Copy" button.
