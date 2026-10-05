R17: 0 Critical / 4 Important / 7 Minor / 5 Nit

# R17 fold check: SPEC_ui_refugium_wallet.md draft 18 (6be9497)

Lnn = line of the spec at 6be9497. What I read: the diff d2cd925..6be9497, plan §3 (errata 1 to 12), §3a and §9. I grepped the whole spec for MainnetUntilPr, Q35, provisional, socket, Pr', T2, Mac, Secure Boot, shim, trailer, "under its signature", reorder, hand-out, Receive and capture. I checked facts against mr1 master (8a754c9a, PR 32 0900d639, PR 33 413a4d93, PR 35 1f53d2e2), against mnemonic-engrave (ba03958: `crates/me-cli/src/sysw/pubhash.rs`, `design/HARDWARE_INVENTORY.md`, `design/RUNBOOK_custom_boot_key.md`, FOLLOWUPS `bootkey-rehearsal-fidelity-residue`), against upstream seedhammer `cmd/controller/platform_sh2.go` (`writeOTPValues`), and against the Bitcoin Core 26.0, 28.0, 29.0 and 30.0 release notes and bitcoin/bitcoin PR 22838.

## Answer

All 12 errata appear in the text, and errata 1, 2, 3, 5, 8, 9 and 10 are folded correctly where they land. Four gaps reach Important:

- Erratum 4 is applied only to step 9, never to the dashboard's Receive. Receive is where a hand-out past the guard cap meets the refusal, possibly years after `create`.
- Erratum 4 puts `--check-all-epochs`, a `create`/`upgrade` flag, at the hand-out.
- Erratum 7 cites a source, the hardware inventory, that does not hold the white-label values.
- Erratum 11's rule lets a cellular modem through, because that modem binds a serial driver, not a network driver.

The release trailer (erratum 12) does not weaken either stick check, provided N is taken from the signed manifest. The text leaves some mechanics open (Minor M4). One stale "blocked until Q35" line remains.

## Per erratum

- P-E1 (purpose number): folded at L176-178 and in §14 item 5. Path spelling L243 is updated, and no other `Pr'` remains. Facts: mr1 PR 35 is merged at 1f53d2e2. It retires `MainnetUntilPr`, `NetworkNotGiven` and the mainnet hand-out warning, and a run with no `--network` is a mainnet run (mr1 changelog L3612-3640). Stale leftover at L584: see M1. Note that PR 35 is a spec change; its build impact is M-1 work, which §14 states.
- P-E2 (`--seat-lines`): text updated, but I could not verify it. The local `mr-build` `build` branch is stale (2a5ff126), and origin has no `build` branch. See N4.
- P-E3 (Core): correct. Core has no JSON-RPC over a Unix socket. Core 26.0 added miniscript in tap leaves (release notes: "Miniscript expressions can now be used in Taproot descriptors", #27255). Multipath import arrived with PR 22838 (v29 era); the 29.0 release notes do not mention it, so see N4.
- P-E4 (hand-out reorder, guard cap): incomplete and partly misplaced. See I1 and I2.
- P-E5 (`mint_mk1`, `export_descriptors`): correct. mr1 L726 and L3123 confirm that `create` prints `mk encode` commands. Step 4 already says "the library then mints ... the set's mk1 strings". One leftover in the app-crates paragraph: see M3.
- P-E6 (digest from the packed blob, 255 cap): correct. `public_data_hash` hashes `records.len() as u8` and enforces no cap (`sysw/pubhash.rs:27`). Leftover: see M3.
- P-E7 (white-label rows, `lock-boot` removal): partly folded. See I3 and M5. The §14 item 8 removal is correct. Upstream `LockBoot` runs `writeOTPValues` (white-label strings, then a boot key) and then `EnableSecureBoot`.
- P-E8 (capture, secret widget): correct. One interaction is not stated: see M7.
- P-E9 (Secure Boot): the facts are sound. Debian's shim is signed by Microsoft's third-party UEFI CA; with MOK, GRUB and the kernel can be signed by a key the user enrolls; shim ≥15.3 enforces SBAT on what it loads; Secured-core PCs ship with the third-party CA off, so "which Microsoft CA its firmware trusts" is the right caveat; shim-review requires an EV certificate. The shopping list was not updated: see M2. Reproducibility of a signed image: see M6.
- P-E10 (T2): folded and marked *pending*. The reason given is incomplete (N2), and the shopping list was not updated (M2).
- P-E11 (network refusal): the rule is mostly sound but has one hole. See I4 and M6.
- P-E12 (release trailer): consistent at L477 and L688-691. Soundness is discussed under M4.

## New findings

### Important

- **R17-I1. Receive and every later hand-out do not get erratum 4.**
  - Where: §7 Receive (L1335-1343), "Move the excess" (L1235) and any §7 destination. Only step 9 (L1365) was changed.
  - Problem: mr1 caps `create`'s reorder and lock-up window sweeps at two horizons. An epoch past the cap "is tested when `member` or `address` hands it out ... at that hand-out, possibly years after `create`" (mr1 L9605-9609). So the refusal lands mostly on Receive, not on step 9. Step 9's epoch is inside the cap, so `create` already tested it.
  - Also missing:
    - Every hand-out must re-pass the row's hand-out consents (`--reorder-slot`, `--lockup-slot`, `--lockup-no-window`). The card records none of them (mr1 L13692-13698). The app must therefore keep them in the encrypted file. "unless the plan was made with `--reorder-slot`" says this only by implication.
    - On a refusal at a row created without the flag, mr's way out is to consent now or move by "Moving to a new set", never to slot 0 (mr1 L13700-13707). The UI offers neither path.
  - Fix:
    - In §7 Receive (and through it "Move the excess" and every §7 destination), say that the app passes the consents stored in the setup on each hand-out.
    - On a reorder or window refusal, show mr's text with the two ways out: an Advanced "consent now" that re-runs with `--reorder-slot`, or the move procedure (Recovery manual).
    - At step 9, say "the setup's recorded consents" rather than "the plan was made with".

- **R17-I2. `--check-all-epochs` is put at the hand-out.**
  - Where: L1365, "mr's guard sweep checks epochs up to two horizons, `--check-all-epochs` (Advanced) for all of them".
  - Problem: the cap and `--check-all-epochs` belong to `create` and `upgrade` ("the printed line and `--check-all-epochs` on both verbs", mr1 L3520). The hand-out does not sweep: it tests the one epoch it hands out. As written, the build would offer the flag at the address call, where mr does not take it. A reader would also think step 9 runs a capped sweep. The cap's printed line ("checked each row to epoch <c> ...") and the kit-note "checked to epoch <c>" have no home in the UI.
  - Fix:
    - Move the sentence to step 4 (Mint), and to any upgrade flow. Show mr's printed cap line there and offer `--check-all-epochs` as an Advanced option.
    - Keep only the refusal at step 9 and at Receive (I1).

- **R17-I3. The white-label "retail values" are not in the source the spec cites.**
  - Where: L343-346, "`USB_BOOT_FLAGS` and the white-label rows hold their retail values from mnemonic-engrave's hardware inventory".
  - Problem: `design/HARDWARE_INVENTORY.md` (163 lines) records neither `USB_BOOT_FLAGS`, nor `USB_WHITE_LABEL_ADDR`, nor any white-label row. The values come from the retail `lock-boot` path: upstream `writeOTPValues` writes the white-label address at `otp.FirstUserRow` and eight strings. One string is `boardVersion()`, so the values differ by board revision, not one constant. mnemonic-engrave FOLLOWUPS `bootkey-rehearsal-fidelity-residue` (b) says that the retail SH2 "was sealed by on-device bootrom calls that also populated white-label strings and `USB_BOOT_FLAGS`", and that this is unverified against a second retail unit. A safety check that condemns the engraver therefore has no recorded reference values, and the per-board variation is unstated. Plan §3a gives the item to "S4 test" only.
  - Fix:
    - Say that the expected values are recorded per board revision by H0 (a raw read on SeedHammer #1) and added to mnemonic-engrave's hardware inventory. The spec should cite them once recorded, and until then mark them "*inferred*, the plan records them".
    - Name the rows: `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR`, and the white-label structure in the user area that `USB_WHITE_LABEL_ADDR` points to.

- **R17-I4. The network refusal misses a cellular modem.**
  - Where: L748-751 (erratum 11).
  - Problem: the rule refuses on "any bound network driver, or any network interface other than loopback". Many laptops have an internal WWAN module, and a USB 3G/LTE stick or a phone can be plugged in. These expose an AT-command port through USB serial drivers (`option`, `qcserial`, `cdc_acm`). Those drivers are not "network drivers" and create no netdev, yet code on the image can send data with AT commands (SMS, or a modem-internal data session) with no interface ever appearing. The old rule had the same gap, but erratum 11 now asserts that driverless hardware is inert and that only network drivers count, so the rule now presents itself as complete.
  - Fix: count as up any bound WWAN or modem function, and leave the WWAN serial drivers out of the image. That means USB-serial drivers bound to a modem (`option`, `qcserial`, `cdc_acm` on a modem interface), `cdc_mbim`, `qmi_wwan`, `wwan` class devices and `ppp`. If a sitting device needs `cdc_acm`, allow it only for that device's USB IDs. Also state that "no drivers" covers drivers compiled into the kernel as well as modules (M6).

### Minor

- **R17-M1. A stale Q35 gate remains.** At L584, the §4.4 Blocker paragraph says "(Mainnet is blocked until Q35 anyway.)". This contradicts L176-178 and §14 item 5: mr1 PR 35 closed Q35 and retired the gate (mr1 L3619). Fix: delete the sentence.

- **R17-M2. The shopping list does not reflect errata 9 and 10.** At L715-716, the list asks for "a second x86 computer that will never go online again". A 2018-2020 T2 Mac is x86 and is now unsupported, and Apple Silicon cannot boot the image. The list also does not say that Secure Boot must be turned off on this computer (the new *default*). Some laptops lock that setting behind a firmware password, and that is a purchase question. Fix: add "not a 2018 to 2020 Intel Mac or an Apple Silicon Mac; one whose firmware lets you turn Secure Boot off (or Advanced: the signed-shim route, §4.6.2)".

- **R17-M3. Erratum 6 leftovers.**
  - (a) At L166-168, the app-crates list still says "through mnemonic-engrave's `sysw::pubhash` (the digest only, held to the container's vectors)". Erratum 6 now requires the app to pack and open the blob, so it links the container's pack and open code too.
  - (b) At L518-520, "refuses a payload whose digest differs from the manifest's" is unclear: the online app writes the manifest itself. Which digest is compared with which? Presumably the digest computed from the input list against the one computed from the opened blob.
  - Fix: reword (a) to "pack, open and digest, held to the container's vectors". For (b), say "a payload whose blob, once opened, does not hold exactly the manifest's records in order".

- **R17-M4. The trailer mechanics are underspecified.** The check is not weakened when N, the image hash and the accepted list are read only from the signed manifest. Four points should still be stated:
  - (a) How the verifier finds the trailer when N is not yet known. Scanning for the magic is one way. The check must then require that the trailer's offset equals the signed N.
  - (b) The per-OS command for the first stick can no longer be a bare `minisign -V` on a file, because the signature covers the manifest inside the trailer. Either publish the manifest and signature as separate files beside the one-file release, or say that the verifier is required (and how the verifier itself is checked).
  - (c) The hash covers only N bytes, and the trailer makes bytes past N normal. The image must not read anything else past N: no live-boot persistence or label scan of other partitions on the stick.
  - (d) The manifest has no release version or date, so the offline later-release check cannot refuse a rollback to an older signed release. This gap predates the erratum, but the manifest is being defined now.
  - Fix: add (a) to (c) to L688-691 and a version field per (d).

- **R17-M5. The provisioning precheck lacks the white-label rows.** Erratum 7 says "The image check and provisioning compare `USB_BOOT_FLAGS` and the white-label rows". The fold adds them only to "Expected OTP state" (L343). Provisioning step 1 (L358-361) does not list them. A unit with altered rows is then burned first and condemned at its first image check, after an irreversible write. Fix: add them to the step 1 precheck.

- **R17-M6. Smaller points on erratum 11 and erratum 9.**
  - (a) "Any network interface other than loopback counts as up", with no override, refuses forever if the kernel creates built-in virtual interfaces (`sit0`, `tunl0`, `ip6tnl0` with IPv6 tunnelling built in). The build needs a test that a booted image shows only `lo`.
  - (b) With no driver, a plugged Ethernet cable can no longer be seen, though the old rule caught it as carrier. Host exfiltration is still impossible, but out-of-band firmware such as Intel AMT on vPro laptops uses the NIC without the OS. The guide should ask the user to keep no cable plugged in.
  - (c) Say that "no drivers" includes built-in drivers and the USB-net (`cdc_ether`, `rndis_host`, `cdc_ncm`), `thunderbolt_net` and `firewire-net` classes. FireWire and Thunderbolt DMA is not a network path, but the guide could say to leave those ports empty.
  - (d) Erratum 9: if GRUB and the kernel are signed with the Refugium key inside the hashed image, the D2 pipeline's reproducibility holds only modulo signatures. Say how a third party reproduces the image, for example with signatures stripped or appended deterministically.

- **R17-M7. The custom secret widget and the accessibility opt-in.** At L1468-1471, the custom widget replaces the stock input. §10.1's "left out of the accessibility tree unless the user turns that on" and its spellcheck, IME and masking rules then work only if the widget implements them itself. The Sitting image's screen-reader users depend on the opt-in (§4.6.2, §5.5). Fix: "the widget implements the opt-in accessibility exposure, masking and IME suppression of the rules below".

### Nit

- **R17-N1.** At L1620, "(*fixed in draft 18*, [P-E2])" is a new marker outside the spec's *default*/*pending* convention. It also leaves a satisfied item inside a list of open prerequisites. Fix: drop the item, or write "built [P-E2]".
- **R17-N2.** At L664-666, the T2 reason is incomplete. External boot also needs "Allow booting from external or removable media". Mainline kernels lack the T2 keyboard and trackpad driver (`apple-bce`), which is a stronger reason for "not supported". Fix: add both, briefly.
- **R17-N3.** At L1625, the §14 item 5 release-process line does not name the trailer (§4.6.2). At L700, "the release hash" on step 1's card is now ambiguous between the image hash (first N bytes) and the one-file hash. Fix: "the image hash and N".
- **R17-N4.** Some facts could not be verified here:
  - P-E2 (seat-lines built): no reachable build branch.
  - Core 29.0 as the first release with multipath `importdescriptors`: the 29.0 release notes do not mention it. PR 22838 adds it, but I could not see its milestone.
  - The plan's recon should cite the source for each.
- **R17-N5.** The fold left very long unwrapped lines at L477, L1365 and L1660 (as R16-N1). Fix: rewrap.

## Totals

0 Critical / 4 Important / 7 Minor / 5 Nit.
