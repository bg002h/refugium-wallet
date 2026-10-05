R18: 0 Critical / 2 Important / 8 Minor / 2 Nit

# R18 fold check: SPEC_ui_refugium_wallet.md draft 19 (818a4fe)

Lnn = line of the spec at 818a4fe. What I read: `git diff 6be9497 818a4fe` (spec), the R17 report, plan
draft 3 (errata 4, 7, 9, 10, 11; M0c; H0; S1; S2), and mr1 master (origin/master 6605fdbf):
§6 hand-out re-tests, lock-up slots, "How far `create` checks", §7 kit notes (per-row consent lines),
§7a step (2) and "Moving to a new set". I grepped the spec for Receive, "Move the excess", hand-out,
consents, `--check-all-epochs`, upgrade, open-slot, white-label, Secure Boot, shim, MOK, T2, modem,
WWAN, pending, "new set" and Recovery manual. I checked the driver names against upstream Linux
Kconfig (`drivers/net/wwan/Kconfig`, `drivers/usb/class/Kconfig`, `drivers/usb/serial/Kconfig`).
R17's Minors and Nits are not re-reported.

## Status of the R17 Importants

- **R17-I1 (Receive gets erratum 4): partly closed.** Receive (L1349-1355) now passes the recorded
  consents and shows mr's refusal with ways out. Step 9 refers to Receive. "Move the excess" and
  Send destinations take their address from Receive (L1242, L1249), so the change reaches them.
  Gaps: the window refusal's way out is not mr's (R18-I1); consents are lost on the restore path
  (R18-I2); plus R18-M1 to M5.
- **R17-I2 (`--check-all-epochs` at the hand-out): closed.** The flag and the cap line moved to
  step 4, and step 9 no longer offers it. Leftovers are under R18-M3.
- **R17-I3 (white-label source): closed.** The rows are named, the source is marked *inferred*,
  and H0 records the values (plan H0, plan table row). Leftovers are under R18-M8.
- **R17-I4 (cellular modem): mostly closed.** Modem drivers are excluded and counted, `wwan`
  class is counted, and built-in drivers are covered. Leftovers are under R18-M6 and R18-M7.
- **Brian's rulings:** T2 is recorded faithfully (L670-672, plan item 10, S1 target laptops). The
  network ruling is recorded, but its attribution also covers text that is not Brian's (R18-M7).
- **Dropping the shim route:** contradicts nothing. The only Secure Boot or shim text is L673-677;
  plan erratum 9 and S1 agree, and the shopping list says nothing about shim (R17-M2 is still
  unfolded, as intended). Only the header leaves it out (R18-N1).

## Important

### R18-I1. "Consent now" with `--lockup-no-window` is not mr's way out of a window refusal

- **Where:** L1351-1355 (§7 Receive): "if mr refuses a later-deposit reorder or a lock-up window,
  the app shows mr's text and its two ways out, an Advanced 'consent now' that re-runs the hand-out
  with the consent ..., or moving the coins to a new set". Plan erratum 4 (L129-130) says the same.
- **Problem:** mr gives "consent now" only for the reorder refusal. For a row created without
  `--lockup-no-window` whose window `address` refuses, mr's procedure is different. It finds the
  longest lead with `mr current --slot S --lead <horizon> --min-lead M`, and reruns at that lead
  (taken from the refusal's L', from the cap line, or else the horizon) when it is longer than the
  lead used. Only when that rerun is refused again, or no longer lead exists, do the funds move by
  "Moving to a new set". Giving `--lockup-no-window` afterwards is not offered at all.
  - Evidence: mr1 §7a step (2), the passage beginning "When `address` refuses for a short lock-up
    window (`--lockup-no-window`) at a row created without that flag ...", and ending "this row's
    funds move by 'Moving to a new set' ... the window is shorter than `--min-lead` at every
    destination epoch".
  - Evidence: the kit-note suffix for a capped lock-up row, "..., or refuse for a short lock-up
    window; the `mr1` specification's §7a step (2) says what to do" (mr1 §7 kit notes).
  - Evidence: the reorder rule, which alone reads "give `--reorder-slot` to consent now, as
    `create` would have asked, or ... move the funds by 'Moving to a new set'".
- **Why it matters:** `--lockup-no-window` consents that the owner may have less than `--min-lead`
  to migrate before the heirs can spend. The fold offers it as a one-click Advanced remedy on a
  refusal that may come years after `create`. It also leaves out mr's own first remedy, the
  longer-lead rerun.
- **Fix:** split the refusal handling by kind.
  - Reorder refusal at a row created without `--reorder-slot`: mr's inversion lines, then Advanced
    "consent now" (`--reorder-slot`) or a move to a new set.
  - Window refusal at a row created without `--lockup-no-window`: the app runs `current` for the
    longest lead (as mr1 §7a step (2)) and offers the address at that lead when it is longer. If
    that is refused, or no longer lead exists, it offers only the move to a new set. No "consent
    now".
  - Mirror this in plan erratum 4 and M0c/U2's done-when.

### R18-I2. The recorded consents do not survive "Open a setup from its plates", and a later consent never reaches the kit notes

- **Where:** L1374 (step 4: consents "stored in the setup, since the card does not record them");
  L1354 ("consent (recorded in the setup)"); §12 "Open a setup from its plates" (L1592-1599: "the
  `mr1` card strings plus the seats' keys ... public data only").
- **Problem:** the fold makes the encrypted setup file the only home of the hand-out consents. §12
  is the spec's documented return path after losing the computer or the app passphrase, and it
  rebuilds a setup from the card and mk1 plates, which hold no consent (mr1 §7: "the card records
  none of them but the mark"). After that restore, Receive passes no consents:
  - every hand-out on a lock-up row is refused, since `member` and `address` "require
    `--lockup-slot` again" (mr1 §6);
  - every hand-out on a reorder-consented row is refused.

  The UI's only ways out are then a blind Advanced "consent now" or a move to a new set. mr's
  answer is the creator's kit notes, which list per row "slot s: a hand-out needs `--lockup-slot`,
  …, which the card does not record" (mr1 §7 kit notes, r32 M-2). The spec never reads them back.

  In the other direction, a consent given later at Receive ("consent now") is written only to the
  setup file. The creator's kit notes, which heirs and a future restore rely on, then go stale.
- **Fix:**
  - §12: when reopening from plates, ask for the creator kit notes' per-row consent lines. They are
    public, so the user can type or pick them. Store them as the setup's recorded consents. Until
    they are entered, Receive on that setup shows "enter the hand-out consents from the creator's
    kit notes" rather than a refusal with "consent now".
  - Receive: a "consent now" prints a replacement kit-note line for the creator's kit ("slot s: a
    hand-out needs `--reorder-slot` (consented <date>)"), in the same way L1294 prints a line for
    the waypoint.

## Minor

### R18-M1. The Receive refusal is framed as a past-the-cap event only, and step 9 does not handle a refusal

- **Where:** L1350-1352; L1379.
- **Problem:**
  - "An epoch beyond `create`'s two-horizon sweep is tested here" suggests that only epochs past the
    cap can be refused. The window test is "for a deposit at the given tip" and "depends on the
    tip" (mr1 §6). The reorder re-test covers "the given tip or later". So a hand-out inside the cap
    can still be refused at a later tip, including at step 9.
  - "a later-deposit reorder" leaves out the at-tip inversion that mr also refuses, or prints first
    under the flag.
  - Step 9 now says only that it "passes the setup's recorded hand-out consents, as Receive does".
    It dropped draft 18's "with mr's text" and says nothing about what happens on a refusal.
- **Fix:**
  - Receive: "Every hand-out re-tests the order and, on a lock-up row, the window at the current
    tip; an epoch past `create`'s two-horizon sweep is first tested here, possibly years later. On
    a refusal ... (as R18-I1)."
  - Step 9: "passes the setup's recorded hand-out consents and handles a refusal as Receive does
    (§7)."

### R18-M2. `--open-slot` is missing from the hand-out consents

- **Where:** L1374 lists `--reorder-slot`, `--lockup-slot` and `--lockup-no-window`.
- **Problem:** mr's per-row kit-note consents are four: `--lockup-slot`, `--lockup-no-window`,
  `--reorder-slot` and `--open-slot`. The fourth is "for an unmarked row the open test finds open
  at the first receivable epoch ... a hand-out from that row" (mr1 §7 kit notes). Advanced "edited
  rows" (step 1) can produce such a row. R17's three-flag list came from §7a step (2), the
  destination run, which "never takes `--open-slot`". That list is the wrong source for ordinary
  hand-outs. The spec never mentions `--open-slot`.
- **Fix:** add `--open-slot` to the stored consents for ordinary hand-outs, and say that a §7a
  destination run never passes it. Alternatively, state that Create refuses an unmarked open row
  in v1.

### R18-M3. Step 4's new sentences overstate or point nowhere

- **Where:** L1374.
- **Problems:**
  - (a) "prints the epoch it checked to": mr prints the cap line only "when the cap stops some row"
    (mr1 §6). The same holds for the kit notes' ", checked to epoch <c>" suffix.
  - (b) "The hand-out consents chosen here": only `--reorder-slot` has a UI, at step 1. The spec
    nowhere says where `--lockup-slot` or `--lockup-no-window` are offered. mr's `create` refuses
    without them, and that refusal would be shown at step 4.
  - (c) "also on any upgrade": the spec has no upgrade flow (§12: successor sets are "later").
- **Fix:**
  - (a) "when the cap stops a row, shows mr's line ... and the kit notes carry it".
  - (b) "a `create` refusal for a lock-up row or its window offers the consent in Advanced (with
    mr's per-row opening dates and safe gap); the consents chosen at steps 1 and 4 are stored".
  - (c) Drop "also on any upgrade", or say "(and on upgrade, when built)".

### R18-M4. Moves and destinations: the consents and the "new set" pointer

- **Where:** L1340-1342 ("Move coins" → Recovery manual "with the library's commands filled
  in"); §11 L1563-1565 ("the mr1 §7a spend, sweep and move commands filled in"); L1354-1355
  ("moving the coins to a new set (Recovery manual)").
- **Problems:**
  - mr1 §7a step (2): "The destination repeats the row's own create-time consents ... It never takes
    `--open-slot`, `--accept-clamped`, `--accept-deadline` or `--beyond-horizon`." The filled-in
    move commands are a hand-out the fold touches, yet they are not said to carry the recorded
    consents.
  - "a new set" points to the Recovery manual, but the spec's own term and flow is "Move to a new
    setup: a new setup, then mr1 §7a's move" (§8.2, L1429).
  - At Receive there are no coins yet: what moves is future deposits, and the setup.
- **Fix:**
  - §11: "filled in for this setup, the destination `address` carrying the setup's recorded
    consents (never `--open-slot` ...)".
  - Receive: "or moving to a new setup (§8.2 'Move to a new setup', mr1 §7a 'Moving to a new set')".

### R18-M5. §4.1's library table has no hand-out call

- **Where:** L1349-1350 ("through the library's hand-out call"); §4.1 table (L146-161).
- **Problem:** the table is M0's contract ("M0 moves what the table below needs"). It has
  `current` and `index_check` but no hand-out function. Plan M0c has `hand_out` with "every guard
  `member`/`address` apply", and its done-when includes the reorder refusal. The re-tests of
  erratum 4 therefore have no named home in the spec.
- **Fix:** add a row: "`hand_out` | The member and index for a setup at a tip, with every guard
  `member`/`address` apply (open-member, reorder and lock-up window re-tests), taking the recorded
  consents; returns mr's refusal text and its kind".

### R18-M6. The modem driver list: the `cdc_acm` qualifier, `cdc_wdm`, and the PCIe modems

- **Where:** L754-759; plan S1 (L540-542).
- **Problems:**
  - (a) "carries no ... drivers ... (`cdc_acm` on a modem interface ...)": an image carries a driver
    or does not. It cannot leave a driver out for some interfaces only. Plan S1 says "USB-serial
    modem drivers", which does not cover `cdc_acm`: that driver lives in `drivers/usb/class`, not
    `drivers/usb/serial`. So the spec and plan disagree on whether `cdc_acm` ships. Nothing in a
    sitting needs it: the SeedHammer is written in BOOTSEL through picotool and libusb, and no
    signer is exported to the offline computer (step 3). Kernel help for USB_ACM: "supports USB
    modems and ISDN adapters".
  - (b) `cdc_wdm` is not named. Kernel help for USB_WDM reads: "supports the WMC Device Management
    functionality of cell phones ... You can use AT commands over this device." It binds on its own
    to CDC WMC interfaces, creates no netdev and no `wwan` class device, and is exactly R17-I4's
    class of hole. The general clause "cellular-modem drivers" arguably covers it, but the named
    list feeds S1's "kernel config test finds none of the excluded drivers".
  - (c) Other drivers worth naming for the same test:
    - `sierra` (USB_SERIAL_SIERRAWIRELESS);
    - the generic `usbserial`, which any external modem can bind;
    - the PCIe WWAN drivers in recent laptops' M.2 slots: `mtk_t7xx` (MTK_T7XX, "MediaTek PCIe
      based 5G WWAN modem"), `iosm` (IOSM, "Intel M.2 WWAN"), `mhi_wwan_ctrl` and
      `mhi_wwan_mbim` (MHI_WWAN_*, "QCOM-based PCIe modems"), and `mhi_net`.

    These all create `wwan` or net devices, so the runtime rule catches them, but the image
    exclusion should list them.
- **Fix:** "... cellular-modem drivers, built in or modules: the WWAN core and its drivers
  (`mtk_t7xx`, `iosm`, `mhi_wwan_ctrl`, `mhi_wwan_mbim`, `mhi_net`), USB modem drivers (`option`,
  `qcserial`, `sierra`, `usbserial` generic, `cdc_acm`, `cdc_wdm`, `qmi_wwan`, `cdc_mbim`), and
  `ppp`; none is needed by a sitting". Make plan S1's list the same.

### R18-M7. The 01:55 attribution covers text Brian did not rule on

- **Where:** L759 ("... counts as up (Brian, 2026-10-05 01:55) [P-E11]"); plan erratum 11
  (L149-152).
- **Problem:** Brian ruled that network hardware with no driver bound counts as off. The cellular
  and WWAN extension and the "`wwan` class device counts as up" rule are R17-I4's fold, the
  author's, but the single parenthetical at the end of the sentence attributes all of it to Brian.
- **Fix:** "... so network hardware with no driver bound is inert and counts as off (Brian, 01:55)
  [P-E11]; any bound network or modem driver, any `wwan` class device ... counts as up (*default*,
  R17-I4)". Do the same in plan item 11.

### R18-M8. White-label: unrecorded board revisions, and the sentence reads as Advanced-only

- **Where:** L345-352.
- **Problems:**
  - (a) The check now hangs on the clause "and, only with the Advanced hardening below,
    `KEY_INVALID` is 0xC; `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR` and the white-label structure
    ... hold their retail values". Read literally, the white-label comparison happens only under
    Advanced hardening. Plan erratum 7 says that the image check and provisioning always compare
    them. The ambiguity was there in draft 18, but the fold rewrote the sentence.
  - (b) "recorded per board revision by a raw read of a retail unit": H0 reads one unit (SeedHammer
    #1), which is one board revision. The spec does not say what the check does on a board revision
    that is not in the inventory. Condemning it ("Never type a seed into it") would condemn every
    genuine unit of a new revision. Passing it would make the check meaningless.
- **Fix:**
  - (a) Move the white-label clause before "and, only with the Advanced hardening below".
  - (b) Add: "a unit whose board revision is not recorded is refused as 'cannot check this board
    revision yet', not condemned, and takes no seed until its values are recorded". Optionally,
    derive the expected strings from upstream `writeOTPValues` per `boardVersion()` and
    cross-check them with the raw read.

## Nit

- **R18-N1.** The header (L57-61) says draft 19 folds R17's Importants and Brian's rulings. It does
  not mention that the Advanced shim route was dropped (L673-676, from plan review A-I6), which is
  a separate design change. Fix: add "and drops the Advanced shim route (*default*, plan R1
  A-I6)".
- **R18-N2.** L759 is an unwrapped long line made by the fold ("... [P-E11]. The sitting refuses
  ... how to turn"), the same kind as R17-N5. Fix: rewrap.

## Totals

0 Critical / 2 Important / 8 Minor / 2 Nit.
