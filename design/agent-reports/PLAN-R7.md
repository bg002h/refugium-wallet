# Plan review R7 (Minor re-check of draft 8, aea969c)

Tally: 0C/1I/9M/5N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` DRAFT 8 (diff `677e907..aea969c`), against
PLAN-R1-A .. PLAN-R6, UI spec draft 22 (`design/SPEC_ui_refugium_wallet.md` incl. its §15),
and the two 2026-10-05 03:07Z rulings. Line numbers are those of the plan at aea969c unless
prefixed "UI". Read-only review; no repo state changed.

## 1. Coverage of the fold (check 1)

Every Minor and Nit id of R1-A (m1-m11, n1-n5), R1-B (M-1..M-13, N-1..N-3), R2-A (m1-m6,
n1-n5), R2-B (M-1..M-12, N-1, N-2), R3-A (m1-m6, n1), R3-B (M-1..M-8, N-1, N-2), R4-A
(m1-m5, n1, n2), R4-B (m-1..m-8, n-1), R5 (m1-m3) and R6 (m1-m5) appears in §10 "R1-R6 Minors
and Nits (draft 8)" (plan 1233-1351). R6 has no Nits. Round tallies in the header (3-19)
match the reports and UI §15. I checked each fold claim against the current text; the
"already fixed" and "no longer applies" claims hold (SBAT, "majority vote", Jade QEMU
transport, E3b key burn, §7 board table, A9a help-output parse, E1 injected validator, A0d
dependency). Residual deviations are listed below as findings (R7-M3, M4, M6, M7, N2, N3).

## 2. Findings

### Important

**R7-I1. Production profile "refuses the whole S4 run" on the rehearsal key hash, but the
outcome (registry state, exposure) is undefined, and the refusal can skip the spec's
"unexpected key decides exposure by itself" rule.** S4, plan 809-815 and 825-827; UI
§4.4 image check ("A key hash in slot 2 or 3, or any valid bit outside the expected state,
decides exposure by itself"; "an OTP mismatch ... the engraver is condemned"); A9 registry
(655-658).
- The 03:07Z ruling (per the task) refuses the whole run, read-only rows included. That is
  right for a listed rehearsal CHIPID (Brian's own board in a production run: refuse, no
  consequence). It is not safe as the only outcome for a board that carries the rehearsal
  key hash but whose CHIPID is not listed: that is an unknown key in a slot, which the spec
  treats as a mismatch (condemned) and, for a rogue key, as exposure of every seed since
  provisioning. A bare "refuses" returns no code, so the user is blocked from a new seed,
  but the exposure ledger is never fed for earlier sessions and the registry state is not
  stated (A9's states are provisioned, retired, condemned, unprovisioned).
- Fix: state the outcome per trigger. Listed CHIPID: refuse, registry unchanged, "this is a
  rehearsal board". Rehearsal key hash on an unlisted CHIPID: refuse the run, then treat as
  an unexpected key (condemned, exposure question as UI §4.4), since the refusal must not
  weaken that rule. Add one S4 Done-when row for each.

### Minor

**R7-M1. The rehearsal key hash has no stated source, and "refused before its first row"
cannot hold for a key-hash trigger.** S4, 809-815 and 825-827.
- The committed, reviewed file (812) is described as the rehearsal-board (CHIPID) list. The
  production gate also fires on "the rehearsal key hash", yet nothing says the file (or
  another committed constant) carries that hash, and the "release build's list equals the
  committed file" test (830-831) covers only the CHIPID list. A production build that does
  not know the hash cannot implement the gate.
- Detecting a key hash needs a read of the key rows, so "each before its first row (the
  read-only precheck included)" is only true for the CHIPID trigger. Say "after the CHIPID
  and key-slot reads, before any other row".

**R7-M2. §3a RP2350-E10 row names E3a as the place that confirms the flash-map entry, which
E3a cannot do.** §3a 192 vs E3a 412-429.
- Row: "E3a confirms on hardware what an install leaves there ... Done when: E3a's dump after
  an install". E3a runs on 4 MB Pico 2 boards, installs nothing, and states it cannot prove
  the "flash map above 4 MB" (423-425); the block's default address 0x10ffff00 is at the top
  of the 16 MB window, which aliases on a 4 MB part (E3a 420-422, §7 1048).
- Fix: owner S4 on the A4 16 MB mimic board (and S4's expected-map table), or state E3a
  checks only that picotool skips the block on `load`, with the on-flash result at S4.
- Facts checked and correct: picotool 2.3.1 `build_rmap_uf2` skips the absolute block under
  `SUPPORT_RP2350_A2` and saves `abs_block_loc` (main.cpp 3320-3323, 4545-4548); the default
  location is 0x10ffff00 (main.cpp 1311); CMakeLists 2.3.1 sets `SUPPORT_RP2350_A2=1`
  unconditionally.

**R7-M3. New edge H0 -> E3a is whole-phase, and E3a's text still consumes H0's output.**
H0 (245-246), E3a (417-425), §6 H0 and E3a rows, §6 note (1019-1023).
- The R2-B M-5 fold makes H0 wait on all of E3a (including the Pico 2 board rehearsals and
  §9 item 5). Only the picotool pin is needed. Meanwhile E3a's precheck list still reads
  "the white-label rows against H0's values" and "FLASH_DEVINFO ... compared with the
  board's own values", so E3a delivers code that consumes H0's table, which cannot exist
  until E3a is done. Not a cycle in the Depends lines, but the "no cycle" note (1019-1023)
  is true only because E3a's Done-when omits that comparison.
- Fix: split "E3a-pin" (decision, early) from E3a's hardware rehearsal, or say E3a's
  white-label comparison is implemented against H0's table when it lands and is tested in S4.
  Same for the §6 row ("E3a (picotool pin)" is not what the E3a phase is).

**R7-M4. A5 is missing an edge to M0d.** A5 Done-when (604-608), Depends (604), §6 A5 row.
- Draft 8 adds "the hot seed passes only through `hot_public_record` (M0d)" and "a test that
  the hot-seed path calls no other seed function". Both need M0d's function, and the call
  graph test needs A0d's online/Sitting split; A5 Depends only A0 and §6 lists "A5, A8 | A0".
  This is the R1-B M-1 class (implicit edge). Add M0d to A5 and the §6 row (no cycle:
  M0d depends M0c <- M0b <- A9a <- M-1).

**R7-M5. S1 adopts A0d's Sitting invocation but does not depend on A0d.** A0d (508-511), S1
(733-734), §6 S1 row and note (1022-1023).
- S1 "built with `mr-codec`'s `sitting` feature from A0d on" and "A0d defines the Sitting
  build's cargo invocation, which S1 adopts". The §6 note proves only that A0d does not wait
  on S1; S1's Depends (A0, E3a) is silent on A0d, so a reader can start S1 first and invent
  a second invocation. Add A0d to S1's Depends and §6 row, or say S1's placeholder uses the
  invocation recorded by A0d when it lands.

**R7-M6. A0's new vector-replay Done-when conflicts with "Depends: none".** A0 (500-506).
- A0 now "runs mr-codec's published corpus and me's container vectors under the app's own
  `Cargo.lock`" and its Done-when requires the crate to pass. The corpus re-minted at 270028
  is M-1's, and me's mr1 container vectors are E1's. A0 is a "start at once" phase (§6
  1029). The same defect class as R2-B M-1 (A0's D13 Done-when) which was cured by splitting
  A0d. Say the crate passes on the vectors that exist when A0 runs and is re-run at M-1 and
  E1 (E1's Done-when names A0's codec check, not the replay crate), or add M-1, E1 as later
  re-runs.

**R7-M7. The unrecorded-revision refusal leaves the real board of S4/R2 (#2) and the image
check path unspecified.** §3a 194, S4 782-787, H0 242-243, §7 1050-1056, risk 9.
- H0 records the retail values of #1 and "the board revision of #3 by a raw read". S4's
  real-board run and R2 use #2 (§7). If #2's revision is not one of the recorded ones, S4's
  precheck refuses it under the 03:07Z ruling and R2 is blocked. Add #2's revision to H0's
  raw reads (a read, no write), or state why it is covered.
- The ruling and plan text speak of the precheck. The image check compares the same rows
  (UI "Expected OTP state"); for an already-provisioned board of an unrecorded revision
  (the three existing SeedHammers were provisioned outside Refugium) the outcome (refuse,
  not condemned, no code) is not stated. UI §4.4 has the same gap; fold in one sentence in
  S4 and send the spec side to the spec thread.

**R7-M8. A5's stated reason for `setrlimit(RLIMIT_CORE, 0)` is not supported by kernel
source.** A5 (596-600), fold R1-A m4.
- Text: "a system with `fs.suid_dumpable` 2 and a pipe `core_pattern` still dumps a
  non-dumpable process". Linux master `fs/coredump.c`: a dump is skipped when the task's
  dumpable snapshot is `TASK_DUMPABLE_OFF` (about line 1082); `fs.suid_dumpable=2`
  (`TASK_DUMPABLE_ROOT`) is the state a setuid exec gets, not what `prctl(PR_SET_DUMPABLE,0)`
  sets. Also: "Normally core limits are irrelevant to pipes" (about 979-995); only
  systemd-coredump itself refuses a dump below one page (`coredump-submit.c` 265), so the
  limit helps against that handler and not against others (apport, a custom pipe).
- The control is harmless and worth keeping. Restate the reason as defence in depth
  (systemd-coredump honours the limit; other pipe handlers may not), and make the test
  assert both calls, so the text does not claim `PR_SET_DUMPABLE` fails where it does not.

**R7-M9. `hot_public_record` is said to check the index against the floor, but its signature
carries no floor input.** M0d (321-327), A9 (683-685), R3-A m1 fold.
- `hot_public_record(words, index, hot_seat_path, network)` returns "the stated index checked
  against the floor"; the floor comes from `hot_floor(cards, retired, parent_letter)`, which
  is a separate call. Either the check is in A9 (using `hot_floor`) or `hot_public_record`
  takes the floor. State which; the Done-when (341-343) tests record equality and
  `hot_floor`, not the check.

### Nit

**R7-N1. Erratum 11 attribution reads ambiguously.** Plan 166-170. "(Brian, 01:55): network
hardware with no driver bound counts as off; any bound ... refuses (*default*, UI R17-I4)":
the colon lets "(Brian, 01:55)" govern both clauses, with the *default* tag at the end.
UI §4.6.2 and R18-M7 attribute only the first clause to Brian. Split into two sentences.

**R7-N2. A5 promises, but does not name, the Windows and macOS crash-dump controls.** Plan
600-602 ("named per OS in A5"); fold R1-A m4 says "named per OS". The text says they are
named and then does not. Name them (WER LocalDumps exclusion; macOS crash reporter / core
limit) or say the A5 implementer names them with the vendor documentation as Done-when.

**R7-N3. §9 item 14 contradicts itself, though R1-B M-4 is folded as "already fixed".**
Plan 1126-1127: "may be burned on test boards #1 and #2 (*default*: not on #1 to #3)".
Pre-existing in draft 7 (old plan line 936); say "#1 to #3" in both places.

**R7-N4. Erratum 7 does not mention the unrecorded-revision refusal.** Plan 152-157 says any
override "counts as an OTP mismatch, so the engraver is condemned". §3a 194 and S4 now add a
not-condemned case for a revision with no recorded values. One cross-reference sentence
avoids a reader taking erratum 7 as the whole rule.

**R7-N5. M0g cites a reviewer inside the plan body.** Plan 381-383: "R4-B suggests mr's
`m13a` stress set or the `m14_regtest` set; M0g names it". A plan phase should name the
fixture set (or say the implementer picks one of the two before tests are written), not
attribute it to a review.

## 3. Checks passed (safety rules, graph, spec consistency)

- Meaning of rules. Apart from R7-I1, no gate, go-ahead, refusal or consent changed in
  meaning. Irreversible rules (§5 notation, E3b, S3/S7 signing, F9, R1, R2, R4, §9 item 13)
  are intact; S3 now signs only with a test key and S7 owns the first release-key signing,
  with S3's go-ahead sentence kept as R3-B M-2 intended. Consent handling (M0g, A2, M0c,
  erratum 4) matches UI §7, §12 and R19-M1..M3 including "consents entered", other-kind
  refusals, composed line keeping other consents and the checked-to suffix, and `--open-slot`
  never stored.
- Rulings. Ruling 1 (unrecorded revision refused at precheck, not condemned, kept
  unprovisioned) is consistently carried in §3a, S4, A9 registry, risk 9, H0 and matches UI
  §4.4 provisioning step 1 (text at UI 366-376 and R18-M8). Ruling 2 appears in S4 and in
  R2's rehearsal row; the UI spec does not mention rehearsal, which is correct for a
  plan-only gate. Open points are R7-I1, M1, M7.
- §6 table against Depends lines. Checked row by row for all 52 phases: every row matches its
  phase text, except the gaps in R7-M4, M5 and the whole-phase nature of R7-M3. M-1, A0 and
  E2 remain roots; E3a depends only on §9 item 5; no cycle found (including H0 -> E3a, A3a
  -> H0, E3a -> S1/H0, A9a -> M0b). "Every phase is upstream of R4 except F8" holds. §6 long
  pole (1) chain follows the Depends lines (S3 -> S4 -> S5 -> U4 -> S7 and R1 -> R2).
- Cross references. Section numbers §3a, §4, §5, §6, §7, §9 items 4, 5, 10, 11, 12, 13, 14,
  UI §4.6.2, §4.6.4, §4.6.6, §7, §8.1, §8.2, §10.2, §12, §14 and the UI draft 22 fold rows
  resolve. Names are consistent (`refugium-provision`, `rehearsal`, `hot_floor`,
  `hot_public_record`, `mr1-cli`, `mr-gui-tip-anchor-refresh`). No typos of substance found.
- UI draft 22 cross-file table (plan 1334-1351) agrees with the UI §15 rows (1-8), including
  #5 and the S1 module list versus UI §4.6.2 (UI 805-812): same modules, plus the `usbnet`
  core which the plan adds.

## 4. External facts spot-checked against authoritative sources

- RP2350 OTP row addresses (pico-sdk master `otp_data.h`): CRIT1 0x040 with copies to 0x047
  (eight); BOOT_FLAGS0 0x048, R1 0x049, R2 0x04a (three copies, plan "0x048 to 0x04a"
  correct); FLASH_DEVINFO 0x054; USB_BOOT_FLAGS 0x059, 0x05a, 0x05b; USB_WHITE_LABEL_ADDR
  0x05c; PAGE0_LOCK0 0xf80 .. PAGE63_LOCK1 0xfff (64 pages, 128 rows); BOOT_FLAGS0 holds
  `FLASH_DEVINFO_ENABLE` (0x20), `ENABLE_OTP_BOOT`, `DISABLE_OTP_BOOT`; `KEY_INVALID` is a
  BOOT_FLAGS1 field (0xf00). All correct.
- Linux Kconfig symbols and module names (torvalds/linux master): `USB_NET_CDCETHER` ->
  cdc_ether, `USB_NET_RNDIS_HOST` -> rndis_host, `USB_NET_CDC_NCM` -> cdc_ncm, `USB_USBNET`
  -> usbnet, `USB_NET_QMI_WWAN` -> qmi_wwan, `USB_NET_CDC_MBIM` -> cdc_mbim, `USB4_NET` ->
  thunderbolt_net, `FIREWIRE_NET` -> firewire-net, `WWAN`, `MTK_T7XX` -> mtk_t7xx, `IOSM` ->
  iosm, `MHI_WWAN_CTRL`, `MHI_WWAN_MBIM`, `MHI_NET` -> mhi_net, `USB_SERIAL` (menuconfig),
  `USB_SERIAL_GENERIC`, `USB_SERIAL_OPTION` -> option, `USB_SERIAL_QUALCOMM` -> qcserial,
  `USB_SERIAL_SIERRAWIRELESS` -> sierra, `USB_ACM` -> cdc-acm (module cdc_acm), `USB_WDM` ->
  cdc-wdm (cdc_wdm), `PPP`. All correct.
- picotool 2.3.1: `guess_flash_size` exists (main.cpp 3176); E10 behaviour confirmed (R7-M2).
- Rust Reference `abi.used.intro`: the linker is still free to remove a `#[used]` static;
  M0d's black_box reference is the right fix.
- async-hwi: `src/coldcard.rs` has a `Coldcard` struct and `impl HWI for Coldcard`, no
  transport trait; Jade has `pub trait Transport` (src/jade/mod.rs). A3a text correct.
  Coldcard firmware `unix/simulator.py` exists.
- Not verifiable from here: mr1 §7a "E49 rule" wording (only `/mnt/project-files/spec-thread`
  patches mention E49) and the existence of `m13a` and `m14_regtest` sets in the unreachable
  mnemonic-refugium repo (a `m14_regtest.rs` test file appears in journeys/FIXLIST-r2.md).
