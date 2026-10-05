# PLAN-R28: full adversarial review of plan draft 8 at 132005f (PLAN-R27, 08:55Z and Slint addendum folds)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 132005f, branch
`claude/project-thread-rcj081`. I checked it against:
- the framework addendum `design/SPEC_framework_slint.md` (A), read in full; unchanged
  since 12d81b1 (`git diff 12d81b1 HEAD` on the file is empty);
- the UI spec `design/SPEC_ui_refugium_wallet.md` (S) at 132005f, where P cites it:
  §4.4 "Engraver outcomes" row by row, §10.1, §10.3 and the "Slint addendum" and R40
  fold tables;
- `design/agent-reports/PLAN-R27.md` and `design/FOLLOWUPS.md`;
- the verbatim rulings in the scratchpad: `ruling-slint-addendum.md` (06:36Z), and
  07:25Z, 07:40Z, 07:45Z, 07:50Z, 08:05Z, 08:10Z, 08:15Z, 08:30Z, 08:35Z, with 08:55Z as
  the brief states it.

Nothing in any document was edited and nothing was committed. Line numbers are P's,
A's and S's at 132005f. Downloads went to the session scratchpad only.

Counts: **0 Critical, 2 Important, 10 Minor, 4 Nit.**

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`
  (exit 0). No `__pycache__` exists under `design/`.
  - Every id and status quoted in §3b and A7 matches the script:
    - V1 0833bcf14fbd482b, V2 = V1, V3 64e8fb37bd09e010, V4 9d6de337405f3e88,
      V5 9f13b9da98d8e446, V6 f2a45ae169f0974e, V7 0aa2af0722fa921e,
      V8 26edf673bf5aa735;
    - V9 c468289a5dffe292 REFUSED, V10 23459dabfb87eab9, V11 fd2cc672988dae21
      REFUSED, V12 ac2cf5a05f7ae582 REFUSED, V13 5eacffe70c88760e REFUSED;
    - V18 and V22 REFUSED (no id); V19, V20, V23, V25 and V26 UNREADABLE (no id);
    - V21 16ef455f84786156; V24 REFUSED with 0833bcf14fbd482b; V27 0833bcf14fbd482b;
    - D1 baefe977b39639d0, D2 999ad18a1ce00898, D3 d613a8db26c860c3 (outside §3b's
      set: True), D4 37470a520caaea7c, D5 None.
  - The V1 (866 bytes) and V3 (967 bytes) preimages printed at P:564-592 and P:600-630
    are byte-identical to the script's, compared by program. Their SHA-256 prefixes are
    the ids.
  - Masks in the script: `CRIT1` 0xfffffe, `BOOT_FLAGS0` 0xff97ff (printed),
    `BOOT_FLAGS1` 0xfff0f0, as §3b item 4 says. §3b's status lists (P:555-556) agree.
- **§6.** I parsed the table by program:
  - 60 phases (F8 excluded); every dependency is a phase or an external gate (Brian,
    §9 items 4 and 5, the mr1 spec change);
  - a DFS finds no cycle; every phase is upstream of R4;
  - the new A5 → A4 edge is in A4's body (P:1410) and in §6 (P:2626); A5's upstream is
    {A0, M0d, ...}, none downstream of A4;
  - I spot-checked the body Depends of A0, A4, A5, H0, A3b, S1, S7, U2 and R1 against
    §6; they agree.
- **S4 against S §4.4, row by row** (P1 to P9, C1 to C12): conditions, outcomes,
  sub-ids, exposure, A7 ids and severity order agree, except PLAN-R28-M1. The plan's
  "By sub-id" exposure cells are its stated convention.
- **Addendum folds.** Every P-n against the 06:36Z ruling and against P's text: P-3,
  P-4, P-5 (12d81b1c183006a83c19c19f074600f7adfe088f; `git log` shows a8dd5f2 is the
  merge whose second parent is 12d81b1), P-6 with its interim, P-7 without its Jade
  clause, P-8, P-9, P-10, P-11, P-12, P-13 held (placeholder row only), P-13a (Jade
  simply absent, no feature text), P-14, P-15, P-16, P-17 ("none"), P-18 (*pending*
  Brian, O-8), P-19, P-20, P-21, P-22, and O-1, O-2, O-5 to O-8, O-10, O-12 in §9
  item 1. Each is folded as ruled, apart from PLAN-R28-I1, I2, M6 and M9.
- **Cross-references.** Every `addendum G-n`, `O-n` and `P-n` cited in P exists in A;
  every spec R36 to R40 id cited in P exists in S; every PLAN-R27-* id exists in
  PLAN-R27.md.
- **External facts, checked at source** (raw.githubusercontent.com unless stated):
  - slint v1.18.1 `Cargo.toml`: `rust-version = "1.92"`, `version = "1.18.1"`.
  - rust-lang/rust `RELEASES.md`: "Version 1.92.0 (2025-12-11)".
  - cargo-deny: CHANGELOG 0.20.0 (2026-07-09), PR #881 refactored the CLI and removed
    deprecated flags; `check.rs` at 0.18.2 and 0.19.9 has `disable_fetch`, main's has
    none; main's `main.rs` has a root `--offline` ("Disables fetching crates, advisory
    databases, and std-replacement-data"); **0.18.2's `main.rs` L328-332 and 0.19.9's
    L343-346 already turn the root `--offline` into `disable_fetch`** (PLAN-R28-N2);
    the advisories docs: `db-path`, and `maximum-db-staleness` "only checked when
    advisory database fetching has been disabled".
  - rust-clippy master `clippy_lints/src/methods/mod.rs`: `pub EXPECT_USED` (L751) and
    `pub UNWRAP_USED` (L4870).
  - Bitcoin Core v28.0 `doc/release-notes.md` "Windows Data Directory" (L58-64), as P
    quotes; v28.0 `src/util/chaintype.cpp`: "main", "test", "testnet4", "signet",
    "regtest". `getblockchaininfo`'s `signet_challenge` field is absent from
    `src/rpc/blockchain.cpp` at v26.0, v27.0 and v28.0 and present from v29.0
    (PLAN-R28-M3). v31.1 and v26.0 tags exist.
  - picotool 2.3.1 `main.cpp`: L3721-3723 ("tbyb", "not bought"), L3733-3736
    ("partition table"), L3789-3797 ("rollback version", "rollback rows"), L4072-4097
    (every block, then the best block), L6148-6152 (`seal --rollback` defaults to
    `DEFAULT_BOOT_VERSION0/1` rows), L5378-5389 (`load -x` of a flash image uses
    `REBOOT2_FLAG_REBOOT_TYPE_FLASH_UPDATE`), L1437 "Dump entire OTP".
  - pico-bootrom-rp2350 tag `A4` `varm_launch_image.c` (identical to master by `diff`):
    L111-145 (`s_varm_crit_buy_update_otp_version`, which also sets
    `ROLLBACK_REQUIRED`), L416-423 (the rollback-required assertion), L434-445 (the OTP
    version write under secure boot, deferred when TBYB is flagged).
  - pico-sdk master `otp_data.h`: `BOOT_FLAGS0` row 0x048, `ROLLBACK_REQUIRED` bit 11,
    `DISABLE_OTP_BOOT` bit 13, `ENABLE_OTP_BOOT` bit 14, `DEFAULT_BOOT_VERSION0/1` rows
    0x04e and 0x051, `USB_WHITE_LABEL_ADDR` 0x05c, `NUM_GPIOS` 0x018, `INFO_CRC0`
    0x036, `PAGE0_LOCK1` `LOCK_S` bits 0x3 and `LOCK_BL` 0x30 ("No hardware effect"),
    "Locks are stored with 3-way majority vote" (128 lock rows), "This OTP location is
    always readable".
  - async-hwi master `Cargo.toml`: `default = ["ledger", "specter", "coldcard",
    "bitbox", "jade", "service"]`, and `jade` pulls `reqwest` (PLAN-R28-M6). The
    version the plan will pin is not named: UNVERIFIED for that version.
  - UNVERIFIED: the RP2350 datasheet (not fetched, as in earlier rounds); P-22's musl
    `SYS_close_range` finding (A's, as P says).

## Critical

None.

## Important

### PLAN-R28-I1 — the second builder (O-10) gates S1, S7 and R1, but only A0 has P-6's interim

- Location: A0 (P:1261-1262, P:1278-1284), S1 Done-when (P:2052-2053), S7 Done-when
  (P:2424, P:2429-2430), R1 Done-when (P:2525), §6 rows S1 and S7 (P:2635, P:2641),
  §9 item 1 O-10 (P:2800-2801).
- Quotes:
  - A0: "a reproducibility check (two builders, same SHA256SUMS) from day one", and
    later "until Brian names the second builder (addendum O-10), A0 passes on G-13
    alone and adds the independent rebuild once he has".
  - S1: "Done when: two builders produce the same image hash for this configuration".
  - §9 O-10: "who the second builder is ... until then A0 passes on G-13 alone
    (addendum P-6)".
  - A G-13a (A:991-999): "The builders whose `SHA256SUMS` plans A0, R1, S1 and S7
    compare: do not share a Nix store, an OS install or an admin account ...".
- Problem:
  - Since the fold, the second builder is an open item for Brian (O-10). The ruled
    interim (06:36Z: "A0 passes on G-13 alone until Brian names the second builder")
    covers A0 only.
  - S1's and S7's Done-when still need two builders, and neither Depends line (nor
    §6) names O-10 or Brian.
  - S1 is on the critical path: S2 and S3 depend on it, S4 on S3, and H0's #4 read on
    S1. So O-10 is an unstated gate on lane S, H0's #4 read, S7 and R2. An S1
    implementer can build it two ways: wait for O-10, or pass on G-13 by analogy with
    A0.
  - S1 and S7 also do not cite G-13a's independence rules, though A says they apply to
    them.
  - A0 contradicts itself: "two builders ... from day one" against the interim.
- Suggested fix, either:
  - (a) name O-10 (§9 item 1) in the Depends of S1, S7 and R1, and in §6, so the gate
    is visible; or
  - (b) ask the owner whether P-6's interim extends to S1 (and S7), and fold the answer.
  - In both cases, S1 and S7 cite G-13a, and A0's "from day one" sentence is aligned
    with its interim (for example "G-13 from day one; two builders once O-10 names the
    second").
- Rule-meaning flag: (b) would widen a ruled interim beyond A0, so it needs a ruling.
  (a) changes no rule.

### PLAN-R28-I2 — R4 "publishes" the offline source archive while its public timing (O-12) is open

- Location: R4 (P:2584-2590); §9 item 1 O-12 (P:2802-2803); fold row P-8 (P:3775).
- Quotes:
  - "Publishes R1's app artifacts and S7's Sitting release together, and the offline
    source archive of addendum G-10a with each release, which every builder mirrors
    (addendum P-8) ...; when the archive, the signatures and the attestations become
    public is addendum O-12, open (§9 item 1)."
  - Done-when: "... and the archive is published and mirrored by every builder."
  - A G-10a (A:925-927): "**Before the FOSS release** the archive is mirrored privately
    by the builders, not published, like the signatures (§6). It is published with the
    first public release. Whether v1.0.1 is that release is Brian's call (O-12)."
- Problem:
  - The archive holds a `git bundle` of the repository, so publishing it publishes the
    source.
  - R4's Done-when requires the archive "published". If v1.0.1 is not the FOSS release
    (O-12, open by ruling), the Done-when either cannot be met or is met by publishing
    the source, which decides O-12 by default.
  - The same sentence says publication timing is open. That is two builds of one phase
    with an irreversible public act. Brian's go-ahead naming the release mitigates it,
    but it does not resolve the text.
- Suggested fix: R4's Done-when reads "the archive is mirrored by every builder, and
  published with the first public release (O-12)", or names O-12 in R4's Depends.
- Rule-meaning flag: this narrows P-8 as adopted ("publishes ... with each release").
  It needs the owner's confirmation; it must not answer O-12.

## Minor

### PLAN-R28-M1 — S4 rows P1 and P2 lack two of the spec's row contents (R40-M4, R40-N5)

- Location: S4 outcome table, rows P1 (P:2305) and P2 (P:2306); S4 Order paragraph
  (P:2207-2211).
- Quotes:
  - S row P1 (S:1143): "... and so is one for a CHIPID held as provisioned or condemned,
    with no number issued; one for a CHIPID recorded unprovisioned, or with no entry, is
    recorded in progress (registry above) (*default*) [R40-M4]".
  - P row P1 names only the Retired refusal.
  - S row P2 (S:1144): "type the provisioning number Refugium shows for this CHIPID (a
    holder: the number on their own check sheet) [R40-N5]".
  - P's P2 and Order paragraph: "typing the provisioning number again as the online app
    shows it".
- Problem:
  - S4 says "Each precheck and image-check rule is stated here once, with the same row
    ids as the spec's", but row P1 omits R40-M4's refusal. A9 has the rule and the test
    (P:1638-1642, P:1951-1953), so this is only the table.
  - A holder at a P2 closing check has no view of the creator's online app. The plan
    never says the holder types the number from their own check sheet.
- Suggested fix:
  - Row P1's Outcome gains the R40-M4 clause, *default*, citing A9.
  - Row P2 and the Order paragraph add "(a holder: the number printed on their own check
    sheet, A11)".

### PLAN-R28-M2 — §0 and the PLAN-R27-M6 fold row are stale against 132005f

- Location: §0 spec row (P:98, "... at 3ccc584, its PLAN-R27 M6 to M9 not yet folded
  there"); fold row PLAN-R27-M6 (P:3740, "Spec §8.1 step 3's gate not yet folded
  spec-side (flagged back)").
- Problem: 132005f folds PLAN-R27 M2 and M6 to M9 into the spec, including §8.1 step 3's
  gate (S:2194-2197) and the custody-exit, window-start and P7-line texts. §0 exists "so a
  later staleness check has something to compare against", but it still names 3ccc584
  as the spec baseline and says M6 to M9 are missing.
- Suggested fix: §0's spec row names 132005f ("PLAN-R27 M2 and M6 to M9 at 132005f");
  the PLAN-R27-M6 row notes the spec fold at 132005f.

### PLAN-R28-M3 — "custom signets told apart" has no mechanism on Core 26.0 to 28.x

- Location: A1 (P:1325-1326, Done-when P:1339-1340); fold row P-15 (P:3783).
- Quote: "the chain map keeps `test` and `testnet4` apart ..., and custom signets are
  told apart"; Done-when: "... and of two custom signets told apart (addendum P-15)".
- Problem:
  - Every signet shares one genesis block and one data subdirectory (`signet`), so
    neither tells two signets apart.
  - The obvious RPC field, `getblockchaininfo`'s `signet_challenge`, exists only from
    Core 29.0. It is absent at v26.0, v27.0 and v28.0, checked in
    `src/rpc/blockchain.cpp`. The plan's floor is 26.0, and A1 runs regtest on 26.0.
  - On 26.0 to 28.x the only RPC source is `getblocktemplate`'s `signet_challenge`,
    which needs a synced, connected node, or a recorded block hash (block 1 or the tip
    anchor). The plan names none, so the test can be built two ways, or not at all on
    26.0.
- Suggested fix: A1 states the mechanism, for example `signet_challenge` from
  `getblockchaininfo` on Core 29 and later, and on older Core a block hash recorded in
  the profile (block 1). The fixture test covers both Core lines. Flag the gap to the
  framework thread (addendum defect AD7).

### PLAN-R28-M4 — P-16's next-start guidance: U2's half is untested and the sitting half has no owner

- Location: U2 (P:2493-2496); U4 (P:2500-2502); U1 Done-when (P:2490-2491); S §10.3
  (S:2392-2395).
- Quote, S: "On the next start, when the profile or the sitting drive shows work in
  progress, Refugium says what to check: after a send, look up the transaction on the
  node before sending again; in a sitting, follow the resume and wipe rules (§4.6.2),
  and treat a plate being engraved at the crash as §4.4 directs."
- Problem:
  - U2 renders the send half but has no Done-when beyond lane U's generic checks. A4
    tests the record and the lookup, not the text or the "no send-again offer before
    the lookup".
  - The sitting half (sitting drive state, the resume and wipe rules) is in no phase:
    not S2, S5, S6 or U4.
  - U1's provoked-crash test does not name the Sitting configuration. A G-4 requires
    the crash test "including on the Sitting configuration", through the message-only
    child.
- Suggested fix:
  - U2's Done-when: with a pending record present, the spec's next-start text is shown
    verbatim and no send is offered before the lookup.
  - U4 (or S2) owns the sitting next-start text, from the sitting drive's state, with a
    test.
  - U1's crash and start-failure test runs on the Sitting configuration too.

### PLAN-R28-M5 — U1's "never enters a toolkit string" cannot hold in Slint (tied to held P-13)

- Location: U1 Done-when (P:2485-2487).
- Quote: "typed secret text never enters a toolkit string, lives in A5's locked arena
  and is zeroed on drop".
- Problem:
  - A §3 (A:489): "each keystroke passes through winit's `KeyEvent.text` (`String`) and
    Slint's `KeyEvent.text` (`SharedString`), and neither is wiped". A's own test fails
    only on the full secret or a run of two or more words; single-keystroke residues are
    "measured and reported, not failed".
  - So U1's test as written cannot pass, or would be weakened ad hoc. P-13, which would
    record the residual, is held.
- Suggested fix: mark U1's clause *pending* P-13 (O-11). Until Brian answers, say which
  test U1 runs: A §3's memory scan, with single-keystroke residues reported.
- Rule-meaning flag: adopting A's weaker test pre-empts held P-13. Leave the choice to
  Brian's answer; only mark the dependency now.

### PLAN-R28-M6 — "Jade simply absent" is not enforced, and async-hwi's defaults include `jade`

- Location: A3a (P:1379); P-7 and P-13a fold rows (P:3774, P:3781); A0d.
- Quote: "`async-hwi` with Coldcard only".
- Problem:
  - async-hwi master's `default` features are ledger, specter, coldcard, bitbox, jade
    and service, and `jade` pulls `reqwest`.
  - The plan states neither `default-features = false` nor any check. P-7's Jade clause
    was rightly not folded (P-13a), but with it went the only release-graph check (A
    G-6a's CI check on `reqwest` and async-hwi's `jade`).
  - "Coldcard only" with default features would link Jade's PIN-server HTTPS client,
    against UI §4.2's "no other server".
- Suggested fix:
  - A3a: `default-features = false, features = ["coldcard"]`.
  - A0d's feature-graph check also fails if any release graph contains async-hwi's
    `jade` or `reqwest`.
- Rule-meaning flag: none. This enforces "simply absent"; it adds no off-by-default
  `jade` feature.

### PLAN-R28-M7 — lane A's `unwrap_used`/`expect_used`: "workspace" lints would hit `mr-gui`'s generated code, and no test

- Location: lane A intro (P:1250-1253); A0 (P:1262, "the workspace's clippy lints
  (lane A's `unwrap_used` and `expect_used`, above)").
- Problem:
  - A G-5a (A:427-432): the lints "are not denied crate-wide" in `mr-gui`, since the
    module `slint::include_modules!` generates "emits `.unwrap()` in many places" and
    allows only `clippy::all`, `pedantic` and `nursery`. `unwrap_used` is a restriction
    lint, so it is not covered by those allows.
  - "The workspace's clippy lints" reads naturally as `[workspace.lints.clippy]`. If
    `mr-gui` inherits it, the build breaks.
  - A0's Done-when has no test that the deny fires (for example a planted `unwrap` in a
    lane A crate failing CI).
- Suggested fix: A0 says the deny is set per lane A crate (and per hand-written module
  in `mr-gui`, A G-5a), not as a workspace table that `mr-gui` inherits. A0's Done-when
  adds a planted `unwrap` failing CI.

### PLAN-R28-M8 — A0's deliverable builds macOS universal2 before O-1's licence half

- Location: A0 (P:1258-1260) against A0's Done-when (P:1279-1280) and P-6's reason
  (A:1651-1652).
- Quote: "the Nix flake building a headless binary for Linux and Windows (mingw) on
  x86_64 and macOS universal2 (x86_64 and arm64)".
- Problem: P-6 was adopted so that "an A0 implementer would otherwise cross-build with
  the SDK before the licence ruling" does not happen. A0's Delivers still tells the
  implementer to build macOS universal2 in the flake (Xcode SDK on Linux, G-14), while
  only the Done-when defers the macOS leg.
- Suggested fix: A0's Delivers: "... and, once Brian decides O-1's licence half, macOS
  universal2".

### PLAN-R28-M9 — O-8 is "asked now", against the ruling's "don't ask now"

- Location: §9 "Asked now (each blocks something):" with item 1's O-8 (P:2783,
  P:2798-2799); §6 "E4b and the open §9 items go to Brian now" (P:2669-2670).
- Quote, ruling 06:36Z: "P-18: adopt as proposed default ...; mark 'pending Brian, O-8';
  don't ask now."
- Problem: O-8 sits under "Asked now", and §6 sends every open §9 item to Brian now.
- Suggested fix: O-8's sub-bullet reads "*pending* Brian, not asked now (06:36Z)", and
  §6 excludes it.

### PLAN-R28-M10 — no phase makes or checks G-10a's archive, and R1's signatures can be built as SHA256SUMS-only

- Location: R1 (P:2518-2533); R4 (P:2584-2590); fold rows P-7, P-8.
- Quotes:
  - R1: "detached signatures, multi-builder SHA256SUMS"; R1 Done-when: "the builders
    meet addendum G-13a (no shared Nix store, OS install or admin account; the CI runner
    is not a builder)".
  - A G-10a (A:817-822): "Each signer makes **one detached signature over
    `ATTESTATION-1`** ... A signature on either file alone is not a valid attestation."
  - A G-13a's third bullet (A:995-997): "before signing, check the named release
    builder's archive as G-10a sets out".
- Problem:
  - R4 publishes (or mirrors) an archive that no phase makes. The named release builder
    makes it; the other builders run G-10a's five checks before signing; CI runs the
    pre-signing rebuild. None of this is in R1's Delivers or Done-when.
  - R1's paraphrase of G-13a drops the check-before-signing bullet. An R1 implementer
    can sign `SHA256SUMS` alone, which A says is invalid.
- Suggested fix:
  - R1 delivers G-10a's archive (by the named release builder, O-10), `ARCHIVE-SHA256SUMS`
    and `ATTESTATION-1`.
  - R1's Done-when: every signer's checks 1 to 5 pass and each signature is over
    `ATTESTATION-1`; CI's pre-signing rebuild passes.
  - R4 then publishes or mirrors what R1 made (PLAN-R28-I2).

## Nit

### PLAN-R28-N1 — PLAN-R27-N5's row and §4 are stale on FOLLOWUPS

- Location: fold row PLAN-R27-N5 (P:3749); §4 row (P:793).
- Problem:
  - The row says FOLLOWUPS "still says the fork image's partition table is UNVERIFIED
    without 08:19Z's unsealed-image result". `mr-gui-f9-no-otp-rollback` now carries it
    ("The fork thread found no partition table in the unsealed default and
    `-tags refugium` images at fork main c0f9379"), added at d2a5def.
  - §4 cites the entry's commits up to 1ed0eae and da2be7e only.
- Suggested fix: the row notes the FOLLOWUPS update at d2a5def, and §4 adds d2a5def.

### PLAN-R28-N2 — cargo-deny's root `--offline` predates 0.20.0

- Location: A0 (P:1267-1270); fold row P-9 (P:3776).
- Quote: "fetching is disabled by `check --disable-fetch` up to 0.19.x (0.18.2's
  `check.rs`) and by the root `--offline` flag from 0.20.0".
- Problem: 0.18.2's `main.rs` L328-332 and 0.19.9's L343-346 already set `disable_fetch`
  from the root `--offline` ("network access disabled via --offline flag, disabling
  advisory database fetching"). One form, the root `--offline`, works on every version
  cited. The text implies it does not.
- Suggested fix: "fetching is disabled by the root `--offline` flag (0.18.2 onward; the
  `check --disable-fetch` alias was removed in 0.20.0, PR #881)", and A0 uses
  `--offline`.

### PLAN-R28-N3 — "the `sitting` feature" now names two features

- Location: A0d (P:1299-1301); S1 (P:2045-2048).
- Problem: A0d puts "S5's payload writer and S4's picotool wrappers ... behind the
  `sitting` feature". `sitting` was defined as `mr-codec`'s feature (M0d). Since P-10 it
  is also `mr-gui`'s (`mr-gui` (`sitting` feature)). S4's and S5's code is not in
  `mr-codec`, so it is unclear which crate's feature gates it.
- Suggested fix: name the crate ("behind `mr-gui`'s `sitting` feature, which enables
  `mr-codec`'s").

### PLAN-R28-N4 — A0 states the toolchain twice

- Location: A0 (P:1255-1256 and P:1278).
- Problem: "Rust 1.92.0 (addendum G-10 ...)" opens A0, and "The toolchain is Rust
  1.92.0 (addendum G-10)" repeats it after "Depends: none". This is P-6's text appended
  beside the existing sentence.
- Suggested fix: keep one.

## Findings that would change a rule's meaning (flagged separately)

- **PLAN-R28-I1:** fix (b), extending P-6's A0-only interim to S1 and S7, widens a ruled
  interim and needs the owner's ruling. Fix (a), naming O-10 as a dependency, changes no
  rule.
- **PLAN-R28-I2:** making the archive private until O-12 narrows P-8 as adopted ("with
  each release"). The owner confirms; it must not answer O-12.
- **PLAN-R28-M5:** replacing U1's "never enters a toolkit string" with A §3's
  residual-tolerant test would pre-empt held P-13. Only mark the dependency now.
- **PLAN-R28-M6:** no rule change, but it touches P-13a. The fix enforces absence and
  adds no `jade` feature text.

## Defects in the addendum for the framework thread

- **AD1 — §3's accessibility mechanism still implements the old default.** The §3 row
  (A:493) says "one variant exposes nothing", and calls the role-and-label default "a UI
  question (P-14)". P-14 (A:1734) says "The addendum follows the current text until the
  owner decides". P-14 is adopted (S §10.1), so the default variant must expose role
  and label, with the value only after the opt-in. A U1 implementer reading §3 builds
  the superseded default.
- **AD2 — Jade.** These still describe a `jade` feature or a Jade decision as open:
  - G-6a, its CI check "until plan §9 item 3 is decided", and O-9;
  - G-16 ("Jade's serial ids only if O-9 and plan §9 item 3 enable Jade");
  - P-7's last clause, and P-13a.
  Jade is simply absent from v1. Also, G-6a's list of async-hwi defaults ("Ledger,
  BitBox and Specter") is incomplete at async-hwi master, whose defaults also include
  `jade` (with `reqwest`) and `service`. The version pinned is UNVERIFIED.
- **AD3 — cargo-deny flags.** P-9's `--disable-fetch` was removed in 0.20.0 (PR #881).
  The root `--offline` already disabled advisory fetching in 0.18.2 and 0.19.9, so it
  is the one form for every version (PLAN-R28-N2). The plan already flagged the removal;
  this adds that `--offline` is not new.
- **AD4 — P-8 against G-10a.** P-8 has R4 "publish the offline source archive ... with
  each release". G-10a (A:925-927) says that before the FOSS release it is "mirrored
  privately ..., not published", and that is O-12 (PLAN-R28-I2).
- **AD5 — G-13a against P-6 and O-10.** G-13a applies the two-builder rule to A0, R1,
  S1 and S7. P-6's interim and O-10's text address A0 only (O-10: "Until this is
  decided, plan A0 cannot meet P-6's two-builder Done-when"); S1, S7 and R1 are
  equally blocked (PLAN-R28-I1).
- **AD6 — P-7 and P-8 omit G-10a's archive work.** Neither hands R1 the archive's
  creation by the named release builder, the builders' checks 1 to 5, CI's pre-signing
  rebuild, or the rule that every signature is over `ATTESTATION-1`. P-7 also drops
  G-13a's third bullet (PLAN-R28-M10).
- **AD7 — P-15 "custom signets are told apart" names no mechanism.**
  `getblockchaininfo`'s `signet_challenge` exists only from Core 29.0. Every signet
  shares one genesis block and the `signet` data directory. The plan's floor is 26.0
  (PLAN-R28-M3).
- **AD8 — stale status text after the 06:36Z fold:**
  - the header's Precedence names UI spec draft 21 and plan draft 7 (now 22 and 8);
  - §1 "Where the decision is recorded" still says UI §4.5 and the plan say "pending";
  - §3's "Proposed, pending the UI owner (O-11, P-12)" (now decided);
  - G-5a and P-21's "no plan step holds today" (A4 now holds it);
  - O-4 "pending" (now in R1);
  - O-9 open (settled) and O-11 (P-12 and P-14 decided, P-13 held).
