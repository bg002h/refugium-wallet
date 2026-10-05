# UI spec fold check R20 (Minor re-check of draft 22, aea969c)

Tally: 0C/0I/6M/3N

Lnn = line of design/SPEC_ui_refugium_wallet.md at aea969c. Read: `git diff 677e907 aea969c` for the spec, R17/R18/R19 fold-check reports, plan draft 8 (header, errata 4/7/11/12, A1, A2, S1, S3, S4, §3a, §10 tables), spec §4.4, §4.6.2, §7, §10.2, §12, §15.

## Answer

1. Coverage: every Minor/Nit id of R17 (M1-M7, N1-N5), R18 (M1-M8, N1-N2) and R19 (M1-M7, N1-N3) appears in §15, and counts in the header (7M/5N, 8M/2N, 7M/3N) match the reports. Each fold addresses its finding. "Already fixed" for R19-M4 is true (§12 L1692-1695, draft 21). "No longer applies" for R17-M6(d) is true (shim route dropped, L715-719, so no Secure Boot signatures in the image; see N2 for wording).
2. Meaning changes: the 03:07Z ruling is carried faithfully (refused at the precheck, not condemned; no OTP write, key burn or seed; kept unprovisioned until values recorded). Every other newly written rule is also in plan draft 8 (version rollback refusal: plan S3 L752; "consents entered" mark: plan A2 L553-562; stored-consent set; separate manifest files; nothing read past N), so no contradiction with the plan. They are, however, new rules relative to draft 21, not pure consistency fixes: see M1, M5 and M6. No Critical or Important found.
3. Cross-references, tags, header order and hashes check out (Draft 19 = 818a4fe, 20 = 4dbc7f7, 21 = bafb3eb, 18 = 6be9497 all exist in git log; order 18, 19, 20, 21, 22 correct; §15 follows §14; "§8.2 Move to a new setup", "§4.1 hand_out", "§10.2", "§11" targets exist). Small points below.
4. External facts: confirmed unless stated (see "External checks").

## Findings

### Minor

- **R20-M1. The "consents entered" mark is a new hard gate with no exit when the kit notes are lost** (§7 Receive L1436-1439; §12 L1696-1699).
  - Draft 21 asked for the lines "instead of a refusal"; draft 22 blocks every first hand-out after a restore until the lines are confirmed, even when mr would hand out with no consent. This is R19-M2's recommended trigger and matches plan A2, so it is not a contradiction. But the restore path exists for a user who lost the computer, and the creator's kit notes are the thing an heir may not hold. Nothing says what such a user does (the "move to a new setup" itself needs the same consents, §7 "Move coins" L1403-1405).
  - Also unstated: whether a setup created in this app starts with the mark set or is exempt (the text says only "opened from its plates").
  - Fix: say a created setup is exempt, and say the lost-notes outcome (e.g. Receive refuses with the reason; or "no consent needed" may be confirmed by the user at their own risk, shown as mr refusing later). Pick one and mirror it in plan A2.

- **R20-M2. Unrecorded board revision: its source and the image-check case are unspecified** (§4.4 L366-374; step 1 L396-399; image check L486-490, L527-531).
  - The ruling covers "the precheck". The expected-state paragraph is used by every image check too. The text does not say how the revision is determined. The plan's own text says one white-label string is the board version, i.e. a value a host can rewrite (L355-357 states the white-label rows are host-settable). A tampered unit that reports an unrecorded revision is then "refused, not condemned" and stays a candidate for later provisioning; a unit that reports a recorded revision with wrong rows is condemned. Both end with no seed, so this is fail-safe, but the distinction should be stated.
  - Fix: say the revision is read from the board-version string (and what else, e.g. CHIPID family), say an image check never meets an unrecorded revision because provisioning requires a recorded one, and say what the app does if one appears there (condemn).

- **R20-M3. "The registry" (L371) is not a term the spec defines** and §4.4 L349 says the expected state is chosen "so that ... no record needs keeping". The ruling's "kept unprovisioned" needs a home: the spec has only the plan's A9 registry (plan L655, L784). Fix: write "the profile's engraver list (plan A9)" or add one sentence defining it, and reconcile with "no record needs keeping".

- **R20-M4. Tunnel-interface sentence is incomplete** (§4.6.2 L~816-818, R17-M6a fold). "The image's kernel has no built-in tunnel driver, which would add `sit0`, `tunl0` or `ip6tnl0`" covers built-in drivers only. In upstream Linux the fallback device is created in the per-netns init of the tunnel driver (`ipip_init_net` creates "tunl0" via `ip_tunnel_init_net`, gated by `net_has_fallback_tunnels(net)`; `sit.c` likewise creates "sit0"), so a loadable module that is present in the image and auto-loaded produces the same interface and trips the network refusal at the next re-check. The `ip_gre`, `ip6_gre`, `ip_vti` family has the same pattern (`gre0`, `gretap0`, `erspan0`, `ip6gre0`, `ip_vti0`). The list of excluded drivers above it does not name any tunnel driver.
  - Fix: "carries no tunnel driver, built in or as a module (`ipip`, `sit`, `ip6_tunnel`, `ip_gre`, `ip6_gre`, `ip_vti`, `ip6_vti`)"; keep the booted-image-shows-only-`lo` test.

- **R20-M5. Step 4's lock-up consent offer is a new consent surface, thinner than R18-M3(b) asked** (§8 step 4, L1458).
  - New sentence: "A `create` refusal for a lock-up row or its window shows mr's text and offers that consent in Advanced." The spec has no other lock-up UI (grep: lock-up appears only here, in Receive and in §12), and plan draft 8 stores the three consents (A2 L553, plan L368, L686) but nowhere says they are offered in Advanced at create. `--lockup-no-window` consents to a window shorter than `--min-lead`; R18-M3(b) asked the offer to carry "mr's per-row opening dates and safe gap". The fold dropped that clause. "mr's text" probably carries the gap, but the spec does not say so.
  - Judgement: needed for create to proceed (mr refuses without it), so a consistency fix in intent, but a new consent offer all the same. Fix: add "with the opening dates and safe gap mr prints", and add it to the plan's U-item for step 4.

- **R20-M6. The Draft 22 header and §15 intro describe the fold as Minors and Nits only** (header L69-73; §15 L1802-1805). It also contains the 03:07Z ruling (a changed provisioning rule), plan cross-file edits, and the new version-rollback refusal and nothing-past-N rule (R17-M4(c)/(d)). Prior headers name rulings (Draft 19). Fix: add "and Brian's 03:07Z ruling (a board revision with no recorded retail values is refused at the precheck, not condemned)" to the Draft 22 note, and name the rollback refusal in §15's R17-M4 row (it is named there already, but not as a new refusal).

### Nit

- **R20-N1.** §15 R17-N5 says rewrapped in §4.4 and §14 items 5 and 8, yet changed lines remain long: L567 (106 chars), L571 (112), L1741 (112, §14 item 5), L1726 (101). Cosmetic.
- **R20-N2.** §15 R17-M6(d) says "the image carries no signatures". The image still carries minisign material in the release trailer and the release signature; the intended meaning is "no Secure Boot signatures (shim, GRUB, kernel)". Reword.
- **R20-N3.** §15 R17-N4 states Core multipath import is "from v29.0 (absent in v28.0)" without a citation. I verified PR 22838 (merged 2024-08-28, milestone 29.0), but the 29.0 release notes do not mention it, so cite the PR in §4.2 or the plan's recon (R17-N4's own request).

## External checks (authoritative sources)

- Bitcoin Core: bitcoin/bitcoin PR 22838 "descriptors: Be able to specify change and receiving in a single descriptor string", merged 2024-08-28, milestone 29.0 (GitHub API). The 29.0 release notes (doc/release-notes/release-notes-29.0.md) have no mention of multipath or `importdescriptors`. Claim holds via the milestone; see N3.
- Linux drivers (torvalds/linux master): `drivers/net/wwan/Makefile` has `wwan`, `mhi_wwan_ctrl`, `mhi_wwan_mbim`, `iosm`, and the `t7xx` directory, whose Makefile builds `mtk_t7xx.o` (CONFIG_MTK_T7XX). Names `mtk_t7xx`, `iosm`, `mhi_wwan_ctrl`, `mhi_wwan_mbim` correct. Not fetched individually (known upstream names, not contradicted): `mhi_net`, `option`, `qcserial`, `sierra`, `usbserial`, `cdc_acm`, `cdc_wdm`, `qmi_wwan`, `cdc_mbim`, `cdc_ether`, `rndis_host`, `cdc_ncm`, `thunderbolt_net`, `firewire-net`.
- Tunnel fallbacks: `net/ipv4/ipip.c` `ipip_init_net` creates "tunl0"; `net/ipv4/ip_tunnel.c` `ip_tunnel_init_net` creates the fallback unless `!ops || !net_has_fallback_tunnels(net)`; `net/ipv6/sit.c` creates "sit0" under `net_has_fallback_tunnels`. Names right; module case is M4.
- Apple: support.apple.com HT208198 (Startup Security Utility, T2): Secure Boot Full (default) / Medium / No Security; external boot is disallowed by default and can be allowed. Matches the spec's "external boot allowed in that utility" (the exact label wording is not quoted by the spec). `apple-bce`: t2linux/apple-bce-drv README: "driver for MacBook models 2018 and newer, implementing the VHCI (required for mouse/keyboard/etc.) and audio". It is a separate t2linux project; the README does not say whether it is in mainline, so "outside the mainline kernel" stays *inferred* as marked.

## Confirmed correct (no finding)

- Draft-history hashes and order; Draft 22 note's counts; §15 covers all 12 + 10 + 10 ids and the five plan cross-file rows (plan R1-B M-11, R5 m1, R5 m2 exist in plan §10).
- Ruling wording matches plan §3a row, S4 text and risk 9; no OTP write, key burn or seed stated at §4.4 L370-372.
- R19-M5/M6/M7, R18-M1/M2/M4/M5/M7/M8(a), R17-M1/M2/M3/M4(a-d)/M5/M7, R17-N1/N2/N3 folds read correctly in the text.
- `--open-slot` handling (step 4 L1458, §12) is consistent with §10.2's confirmation and plan A2/M0g.
