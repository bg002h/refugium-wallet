# UI spec fold check R21 (re-check of draft 22, e96d8b2)

Tally: 0C/1I/4M/2N

Lnn = line of design/SPEC_ui_refugium_wallet.md at e96d8b2; "plan Lnn" = line of
design/IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 8) at e96d8b2. Read: `git diff aea969c e96d8b2`
for both files, UI-R20-fold-check.md, spec §4.4 (L343-560), §4.6.2 network refusal, §7 Receive
(L1430-1474), step 4 and step 9 rows, §12 (L1723-1746), §15 (L1843-1907); plan header, errata
4 and 7, §3a, H0, M0b, M0c, A2, A9a, A9, S1, S3, S4, risk 9, §10 R7 table and addendum. The
03:25Z ruling itself was not read (no thread access; this review must not use the hearthbot
tools), so "faithful" below means consistent with how the spec's §15, the plan's §10 R7 table
and the plan's ruling/addendum paragraphs (plan L1437-1449) record it.

## Answer

1. Folds. Every R20 id (M1-M6, N1-N3) has a §15 row and each row's claimed text is present.
   R20-M1/M5 (consents) are folded faithfully and consistently across §7 Receive, §12, step 4,
   step 9 and the plan (erratum 4, M0c, A2, A9a). R20-M2/M3 (board revisions, registry) are
   folded as recorded, but the new image-check rule has no data path and contradicts the
   registry sentence beside it (R21-I1), and leaves a dangling "unknown engraver" (R21-M1) and an
   ambiguous "the same way" (R21-M2). R20-M4 is folded in the spec but not in plan S1 (R21-M3).
   R20-M5's plan half is not done (R21-M4). R20-M6, N2, N3 correct; N1 partly (R21-N1).
2. Consent rules (checked, all hold in the spec and the plan):
   - "consent now" only for `--reorder-slot` (Receive "reorder" row, L1443-1449) and
     `--lockup-slot` ("a missing `--lockup-slot`" row, L1455-1458); summary sentence L1460-1465;
   - never for `--lockup-no-window`: the window row (L1450-1454) ends "There is no 'consent now'
     for a window", and the summary routes a window refusal to that row [R18-I1]; §12 L1736-1737
     says the same. Step 4's create-time offer (L1493) is a create consent, not a hand-out
     "consent now", so it does not breach R18-I1;
   - never for `--open-slot`: never stored, §10.2 at each hand-out (L1463-1464; §12 L1729-1731,
     L1737-1738; step 4);
   - re-entering kit-note lines "in every case" a further way back (L1464-1466; §12 L1738-1739);
   - "consents entered" mark: set at create (L1468-1469); after a restore asked once before the
     first hand-out (L1471-1472, §12 L1734-1735); "lines lost"/"none" set it with no stored
     consent (L1470-1471, §12 L1733-1734); "not a gate beyond that question" (L1472-1474).
   - Unrecorded revisions: pair (silicon revision from the chip as `picotool info -a` reports,
     never from the white label; board version from the white label) L377-380; refused, not
     condemned, no OTP write/key burn/seed L382-384; provisioned board compared to the
     registry's recorded revision for its CHIPID L390-394. All as stated in the task.
   No new rule beyond the recorded rulings was found, except that the fold silently widens what
   the registry holds (see R21-I1).
3. Plan agreement: erratum 4 (plan L144-153), M0c kinds (plan L312-330), A2 (plan L573-602),
   A9a (plan L680-683), §3a row (plan L69), H0 (plan L243-260), S4 (plan L824-838), risk 9 (plan
   L1140-1144) agree with the spec on every point in item 2. Disagreements: S1 tunnel modules
   (R21-M3), step-4 refusal display (R21-M4), A9 registry contents (R21-I1), erratum 7 wording
   (R21-N2).
4. External facts: all confirmed (see "External checks").

## Findings

### Important

- **R21-I1. The provisioned-board revision check has no data path to the offline check, and
  contradicts the registry sentence above it** (§4.4 L356-360 vs L390-394; image check L494-506;
  plan S4 L833-836, A9 L695-697).
  - New rule (03:25Z): "A board already provisioned is checked against the revision the registry
    recorded for its CHIPID at provisioning: a different revision is a mismatch (condemned); a
    CHIPID missing from the registry is an unknown engraver". Plan S4 places it "in the image
    check of a provisioned board".
  - The image check runs on the offline Sitting computer, and "No plan stick is needed" (L494):
    the user types only the plan id and session number. The registry is "the online app's
    engraver registry" (L384, plan A9). Nothing in either document carries the recorded revision
    (or the registry's CHIPID list) to the offline check, nor brings the revision read by the
    check back to the online app for comparison (the image-check code hashes plan id, CHIPID and
    session number only, L509-511). Provisioning, also offline, likewise has no stated step that
    gets the read revision into the registry (the user types only the CHIPID, L345-348). Holders'
    image checks (their own engraver, their own sitting) have the same gap.
  - The same paragraph says the expected state is fixed so that "no record of a unit's own
    values needs keeping ... the engraver registry records only each engraver's state" and
    defines the registry as "each engraver's CHIPID and state" (L356-360, L384-385). A
    per-CHIPID revision recorded at provisioning is a record of a unit's own value, and plan A9
    (L695-697) records a revision only for an *unprovisioned* engraver. So the spec, the plan's
    A9 and the plan's S4 disagree on what the registry holds.
  - Why Important: the ruling's check is a security comparison an implementer of S4/A7/A9 cannot
    build without inventing a data flow (a spec-level choice: e.g. the revision added to the
    image-check code's hash so the online app's recomputation catches a change; or written on
    the check sheet beside the CHIPID and typed into both; or shown by the check and typed into
    the online app). Also the three already-provisioned boards (L431-432) need their revisions
    entered.
  - Fix: state how the revision is recorded at provisioning (where it is typed or carried) and
    how the image check compares it (on which computer, with what input); reword L356-360 and
    L384-385 so the registry holds the provisioning revision; mirror in plan A9's registry bullet
    and S4.

### Minor

- **R21-M1. "Unknown engraver, as the image check's CHIPID row says" points at a row that says
  neither** (§4.4 L392-394 → L527-529; plan S4 L835). The CHIPID row covers "The CHIPID shown
  differs from the check sheet" and its outcome is "connect the provisioned one, or provision
  this one" — it compares with the check sheet, not the registry, and never uses "unknown
  engraver" (grep: the term occurs only at L393 and plan L835). The outcome of an unknown
  engraver (refuse the session? provision? condemn?) is therefore unstated. Fix: name the outcome
  (presumably the CHIPID row's: no seed; provision it or connect the provisioned one) and say how
  the offline check learns registry membership (ties to R21-I1).

- **R21-M2. "Handled the same way" is ambiguous** (§4.4 L388-389). It follows "and if the
  board's rows then differ from that read, it is condemned", so it can be read as "condemned".
  The plan says it plainly (S4 L828-829: "a pair with no recorded retail values, a white label
  claiming an unrecorded board version included, is refused at the precheck"). Fix: "A white
  label claiming an unrecorded board version is such a pair: refused, not condemned."

- **R21-M3. Plan S1 still excludes only built-in tunnel drivers** (plan L772 "no built-in tunnel
  driver"; Done-when L778-779 "no built-in tunnel driver: no `sit0`, `tunl0`, `ip6tnl0`"; §10 row
  plan L1406) while spec §4.6.2 (R20-M4 fold) says "carries no tunnel driver, built in or as a
  module (`ipip`, `sit`, `ip6_tunnel`, `ip_gre`, `ip6_gre`, `ip_vti`, `ip6_vti`)" and "(the plan
  tests this)". S1's kernel-config test ("finds none of the excluded drivers") therefore would not
  catch a tunnel module. §15's "What is refused is unchanged" is true of the runtime refusal, but
  the plan's build rule and test did change. Fix: S1's exclusion list and Done-when name the seven
  modules (CONFIG_NET_IPIP, IPV6_SIT, IPV6_TUNNEL, NET_IPGRE, IPV6_GRE, NET_IPVTI, IPV6_VTI, none
  =y or =m) and the nine fallback interfaces; add a plan cross-file row.

- **R21-M4. R20-M5's plan half is not folded** (spec step 4 L1493; plan A9 L726-727, A9a
  L680-683, M0b L292-294). R20-M5 asked for "the opening dates and safe gap mr prints per row" in
  step 4 *and* in the plan. The spec now has it; the plan has A9a offering `--lockup-slot` and
  M0b returning the consents, but no item displays a `create` refusal for a lock-up row or its
  window with mr's per-row opening dates and safe gap, or offers that consent there, and no
  Done-when tests it. Fix: add to M0b (refusal carries the per-row dates and gap) and A9 or the
  step-4 U-item (shown, consent offered in Advanced), with a test.

### Nit

- **R21-N1. Rewrap leftovers** (R20-N1 fold). L595 is 116 characters ("leave custody ... 'Cleartext,
  then wipe')", inside the digest bullet §15 says was rewrapped); dangling one-word or fragment
  lines L399-400 ("plan confirms on" / "a retail unit)"), L771 ("itself: the"), L1742 ("the").
  Cosmetic.
- **R21-N2. Plan erratum 7 keeps the old term** (plan L162-163: "one string is the board
  revision, so H0 records the expected values per board revision"). Under the 03:25Z definition
  the string is the board *version*, and a revision is the (silicon revision, board version)
  pair (spec L375-380, plan H0 L253-256, S4 L824-826). Fix: "one string is the board version".

## External checks (authoritative sources)

- Linux tunnel fallbacks, torvalds/linux master (raw.githubusercontent.com):
  - `net/ipv4/ipip.c` L642: `ip_tunnel_init_net(net, ipip_net_id, &ipip_link_ops, "tunl0")`.
  - `net/ipv6/sit.c` L1846-1849: under `net_has_fallback_tunnels`, `alloc_netdev(..., "sit0", ...)`.
  - `net/ipv6/ip6_tunnel.c` L2344-2347: "ip6tnl0" (comment L1635: "created during module").
  - `net/ipv4/ip_gre.c`: `ipgre_init_net` passes NULL, and `__ip_tunnel_create`
    (net/ipv4/ip_tunnel.c) names it `ops->kind` + "%d" with kind "gre" → `gre0`; L1737 "gretap0";
    L1756 "erspan0"; aliases L1843-1845.
  - `net/ipv6/ip6_gre.c` L1592-1594: "ip6gre0".
  - `net/ipv4/ip_vti.c` L517: "ip_vti0". `net/ipv6/ip6_vti.c` L1157-1160: "ip6_vti0".
  - `ip_tunnel_init_net` skips the fallback only when `!ops || !net_has_fallback_tunnels(net)`,
    so built in or loaded, the init net gets it.
  - Module names from Makefiles: `net/ipv4/Makefile` `ipip.o` (CONFIG_NET_IPIP), `ip_gre.o`
    (CONFIG_NET_IPGRE), `ip_vti.o` (CONFIG_NET_IPVTI); `net/ipv6/Makefile` `ip6_vti.o`
    (CONFIG_IPV6_VTI), `sit.o` (CONFIG_IPV6_SIT), `ip6_tunnel.o` (CONFIG_IPV6_TUNNEL),
    `ip6_gre.o` (CONFIG_IPV6_GRE). All seven module names and nine interface names in §4.6.2
    are correct.
- `picotool info -a` silicon revision, raspberrypi/picotool `main.cpp`:
  - master and tag 2.3.1 L4113-4117 (2.2.0-a4 L3739): in the device-info group,
    `info_pair("revision", model->revision_name())` printed when `show_debug || all`, so `-a`
    prints it.
  - `determine_chip_revision` (master L2344-2383) derives it from the boot ROM version byte at
    address 0x13 (2 → A2, 3 → A3, 4 → A4), i.e. from the chip, not the white-label structure. The
    spec's "read from the chip as `picotool info -a` reports it, never from the white-label
    structure" holds.
  - Both pin candidates (2.3.1, 2.2.0-a4) know `rp2350_a4`; plain 2.2.0 (and 2.1.1) prints only
    "A2" or "Unknown" for RP2350, so the E3a pin matters (consistent with the plan's pin; no
    finding).

## Confirmed correct (no finding)

- Header Draft 22 note (L69-79) names the 03:07Z ruling, plan cross-file edits, R20 counts
  (6 M / 3 N) and the 03:25Z ruling's three topics plus the rollback/past-N confirmation.
- §15 intro and R20 sub-table (L1843-1907): every id present; R17-M4, R17-M6, R17-N4 rows
  updated as stated; R20-N2 wording "no Secure Boot signatures (shim, GRUB, kernel)"; R20-N3 cites
  PR 22838 in §4.2 (L211-212).
- Step 9 handles a refusal as Receive does; the Receive refusal rows and plan M0c kinds (reorder,
  short window, missing stored consent, open-member confirmation, other) map one to one.
- Plan S3 rollback refusal and "nothing past N" (plan L792-801) match spec §4.6.2 L761-768.
- Plan H0/S4/risk 9 on the revision pair and genuine-retail-read rule match spec L377-390.
- Cross-references §10.2, §8.2 "Move to a new setup", §12, §4.6.2 resolve.
