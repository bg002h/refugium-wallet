# FOLLOWUPS — refugium-wallet (`mr-gui`)

Cross-repo asks from the build plan (`design/IMPLEMENTATION_PLAN_mr_gui_v1.md` §4).
Each entry here is the companion of a primary entry in the target repository's
`design/FOLLOWUPS.md`. The two cite each other and close in lockstep. A `Companion:`
line reads "pending" until the owning thread files the primary entry.

## mr-gui-m1-catchup

- Tier: cross-repo (mnemonic-refugium)
- Owner: thread "Begin the Refugium build"
- Ask: plan phase M-1. Build mr1 PRs 32 to 35 (guard cap, hand-out `--reorder-slot`,
  journeys round 4, purpose number 270028 on the card, retire `MainnetUntilPr` and
  `NetworkNotGiven`). Re-mint the vectors, and update toolkit manual chapter `45-mr.md`
  in the same PR.
- Done when: the plan's M-1 Done-when holds.
- Companion: mnemonic-refugium `design/FOLLOWUPS.md` entry `mr-gui-m1-catchup`
  (resolved there by `84ef86a0b`, branch `claude/project-thread-k5qgvp`, draft PR 254;
  the built work itself is on mnemonic-refugium master).
- Status: resolved (2026-11-29). Evidence on mnemonic-refugium master `25051a06b`:
  spec PR 32 GREEN `c142bff` (18 TRACE rows by exact name; review
  `whole-diff-mr-PR32.md`; manual `fdc2c3d`); PR 33 no build impact; PR 34 GREEN
  `87f823a`; PR 35 GREEN `fbbeedc` (38 rows over the two logs; `PURPOSE_NUMBER =
  270_028`; `MainnetUntilPr` and `NetworkNotGiven` gone; every card vector re-minted);
  spec PR 37 GREEN `6d3f106` (12 rows; review `whole-diff-mr-PR37-38.md`); reviews
  `whole-diff-mr-PR34-35.md` and `-r2.md`; `45-mr.md` covers `--reorder-slot` and
  `--check-all-epochs`.

## mr-gui-m0-library-api

- Tier: cross-repo (mnemonic-refugium)
- Owner: thread "Begin the Refugium build"
- Ask: plan phases M0-pre (golden corpus) and M0a to M0g, as cut by mnemonic-refugium's
  `design/SPEC_mr_codec_api.md` (round 1) and `design/SPEC_mr_codec_api_m0_remaining.md`
  (round 2; its section 9, rows L1 to L27, lists what is left out and what each needs).
- Built (mr-codec `mr_codec::api`): round 1, on master: `create`, `create_typed`,
  `verify`, `export`, `record_plates` (the plan's `mint_mk1`), `address`,
  `first_receivable_epoch`, `member_policy`, `analyze_create_plan`. Round 2, on
  mnemonic-refugium branch `claude/project-thread-k5qgvp` (draft PR 254, head
  `ba5021ea6`), **provisional: built before Brian ruled on section 9**:
  `api::current` and `api::longest_lead` (`91f853697`); `api::hand_out` with typed
  guardrail refusals (`HandOutRefusal`, `RefusalKind`) and the longest lead on a
  lock-up window refusal (`WindowLead`) (`9220769be`); `api::verify_plate`, one plate
  or key record against one card (`09692b21d`, fold `18594a480`; it judges one value,
  the set is still `api::verify`'s); `TypedOutcome::{rows, check_all_epochs,
  closing_items}` with `typed::{RowNeeds, ChecklistItem, ChecklistSource}`
  (`abb42c4e5`). Nothing `mr` prints, takes or writes changed (golden replay: 17824
  runs compared, 0 differ).
- Void: every cargo feature (`serde` behind a feature, `sitting`), the `#[used]`
  marker and the compile-fail test (L4, L5; erratum S4-E5 is applied in the mr entry by
  `84ef86a0b`, which closes the "Owed" line of `design/SPEC_w14s4_root.md` S4-20 here);
  the M0d sitting calls as written (mr-sitting does the sitting; `hot_public_record`
  and `hot_floor` belong under `w2-hot-wallet-spend`).
- Not built, waiting on Brian's ruling on section 9: collect mode / the diagnostics
  model (L1, L27), `create_plan` (L2), cancel and progress (L3), the consent-line
  parser and "consented <date>" composer (L6, an mr1 §7 spec PR first), the seed-text
  matcher moved into the library (L7, PMD-7r), `plates_to_destroy` (L8),
  `compromise_plan` (L9), `manual_commands` (L15), the differing-character count
  (L16), a `min_lead_given` request field (L19). Waiting on mnemonic-refugium PR 246
  and PR 249 merging: typed failing seats from `api::verify` (L10), a member's
  descriptors as typed values (L11), a passphrase on the read verbs (L5b). Served by
  existing items, no call of that name: `export_descriptors` and `rebuild_from_plates`
  (`api::verify` then `api::export`), `index_check` (`HandOutRun::index_warning`), the
  seed-free `letter_check` (`seeds::word1_letter`, `block_bounds`, `block_table`),
  `build_kits` (`kits::build_kits`, `TypedOutcome::kits`).
- Pin: mr-gui gets round 2's calls only after this workspace moves its `mr-codec` git
  rev (now `2c67cebfae9963ffcdd78b35005a5473ad5b3b18`, 0.1.0-alpha.1) to a
  mnemonic-refugium master commit that holds PR 254's merge, and re-checks that its
  miniscript `[patch.crates-io]` rev equals mnemonic-refugium's workspace's (both
  `ff4732e5f75aa555682343cb180fa72ee3e8e9d5` on 2026-11-29). Do not pin the unmerged
  branch: round 2's scope may change with the section 9 rulings.
- Done when: each phase's Done-when holds, as cut by the two specs and the rulings.
- Companion: mnemonic-refugium `design/FOLLOWUPS.md` entry `mr-gui-m0-library-api`
  (rewritten by `84ef86a0b`, branch `claude/project-thread-k5qgvp`, draft PR 254;
  reaches master when PR 254 merges), and its lines `mr-api-m0r-*` at the end of that
  file.
- Status: open (rounds 1 and 2 built; round 2 provisional and unmerged; the rest waits
  on section 9 rulings or on PR 246 / PR 249)

## mr-gui-m0e-hot-child-public-record

- Tier: cross-repo (mnemonic-refugium spec)
- Owner: thread "Reusing seeds across key slots"
- Ask: an mr1 spec change so that `create` (`--hot-child`, `--hot-on`) can mint from the hot
  child's public record without the parent seed, with the closing sitting confirming
  parentage (UI spec §14 item 7). Plan phase M0e builds it. If it slips, plan §9 item 6
  applies.
- Companion: mnemonic-refugium `design/SPEC_refugium_mr1.md` §9 Q43 (on master since PR 45, af81664)
- Status: resolved. mnemonic-refugium spec PR 45 (merge af81664) added §5c *Minting from the hot child's public record* (`--hot-record`, `--hot-key`, `--hot-parent-passphrase`, tried children), `verify`'s parentage form, and the sharing form, which Brian ruled on a card (2026-10-05 13:43, "Every card": later setups' cards also name the shared hot child). Folded into UI §4.1, §4.6.1 to §4.6.5, §7 (device loss (3)), §12 and §14 items 7 and 11, and plan §1 (cut line), §2, §4's owner table, M0d, M0e, A9, the dependency table, the long poles, risk 8 and §9 item 6. Plan M0e now waits on the build's mirror of PRs 45 and 47; plan §9 item 6 applies if that slips. Spec PR 47 (0cf68d8) added `--hot-parent-fp` (entry `mr-gui-q43-parent-letter-clash`); the app supplies it from seed P's own export and leaves `hot_public_record`'s signature unchanged.

## mr-gui-q43-parent-letter-clash

- Tier: cross-repo (mnemonic-refugium spec)
- Owner: thread "Reusing seeds across key slots 2"
- Ask: a later sharing-form card is a record run with `--hot-child <L>:<len>` while seed L may fill no seat; another seed of letter L on that card is not seen online, and the closing sitting then needs two seeds of one letter (UI review UI-Q43-fold-review-r2 I-D, *inferred* from mr1's letter rules). The app checks it at step 2 or 4 (UI §4.6.1); an mr-side refusal before engraving backs it up.
- Companion: mnemonic-refugium `design/SPEC_refugium_mr1.md` §5c *The parent's fingerprint* (on master since PR 47, 0cf68d8)
- Status: resolved. mnemonic-refugium spec PR 47 (merge 0cf68d8) adds `--hot-parent-fp`, seed L's master fingerprint, required on a record run whose card has a non-hot seat of letter L; a seat of that letter with another known fingerprint is refused before engraving, an unknown one only warns. Folded into UI §4.6.1 and plan M0e, A9 and A10 (the app takes it from the child's parent export, the export of seed P stored with the child's record, on a restored profile the export at "Restore the spending wallet", or after a device loss the new child's own step-3 export; never a later setup's own export of P, a lookup by letter, a holder's record or a card's TLV).

## mr-gui-verify-passphrase-ruling

- Tier: cross-repo (mnemonic-refugium spec), only if needed
- Owner: thread "Reusing seeds across key slots"
- Ask: say whether `verify` with passphrases (UI §14 item 11; build FOLLOWUP
  `mr-m11-passphrase-prompt`) needs a spec ruling before M0d builds it.
- Companion: mnemonic-refugium `design/SPEC_refugium_mr1.md` §9 Q44 (branch `claude/project-thread-4lxmv5`; reaches master with the next spec PR)
- Status: closed, no ruling needed (Q44): mr1 §5c already gives `verify` `--passphrase <n>=…` and the prompt. M0d builds the library's verify the same way; build FOLLOWUP `mr-m11-passphrase-prompt` covers the read-verb prompt.

## mr-gui-kit-note-codex32

- Tier: cross-repo (mnemonic-refugium spec; ms1 spec told)
- Owner: thread "Reusing seeds across key slots"
- Ask: the kit-note wording "never use Coldcard's Import Codex32 on an ms1 plate" (UI
  §14 item 13).
- Companion: mnemonic-refugium `design/SPEC_refugium_mr1.md` §9 Q45 (on master since PR 38, c3b90a15)
- Status: resolved. mnemonic-refugium spec PR 38 (merge c3b90a15) added §9 Q45 and the ms1 restore note to `create`'s kit notes (commit c8907657, refined in 417d82c1 and db778814).

## mr-gui-e1-mr1-class

- Tier: cross-repo (mnemonic-engrave)
- Owner: new thread "mnemonic-engrave for Refugium"
- Ask: plan phase E1. `Class::Mr` with its packed string form, partial-set rule,
  vectors, a spec §3.3 amendment and an R0 loop. The library takes an injected mr1
  validator; me's CLI supplies one from `mr-codec` behind the optional feature `mr1-cli`.
- Companion: mnemonic-engrave `design/FOLLOWUPS.md` F-699 (branch `claude/project-thread-eda5dt`, 9994c11; reaches master by PR)
- Status: open

## mr-gui-e2-library-surface

- Tier: cross-repo (mnemonic-engrave)
- Owner: new thread "mnemonic-engrave for Refugium"
- Ask: plan phase E2. Region padding as a library function, a `[features]` table with a
  lean default, and an md-codec pin equal to mr's. When mr re-pins md-codec, me is
  bumped in the same week.
- Companion: mnemonic-engrave `design/FOLLOWUPS.md` F-700 (branch `claude/project-thread-eda5dt`, 9994c11; reaches master by PR)
- Status: open

## mr-gui-e3-otp-tooling

- Tier: cross-repo (mnemonic-engrave)
- Owner: new thread "mnemonic-engrave for Refugium"
- Ask: plan phases E3a and E3b. The picotool pin; `DISABLE_OTP_BOOT`; `KEY_INVALID` 0xC
  accepted; the precheck rows (`FLASH_DEVINFO`, white label, page locks); raw reads of
  all three copies; explicit-range erase. Pico 2 rehearsal first. E3b runs on one real
  SeedHammer, and only on Brian's typed go-ahead per board and step.
- Companion: mnemonic-engrave `design/FOLLOWUPS.md` F-701 (branch `claude/project-thread-eda5dt`, 9994c11; reaches master by PR)
- Status: open

## mr-gui-f-refugium-features

- Tier: cross-repo (bg002h/seedhammer)
- Owner: new thread "SeedHammer fork for Refugium"
- Ask: plan phases F1 to F7. The mr1 port, plan entry and codes, letter and set check,
  read-back, the ms1 plus Standard SeedQR layout, numbered groups, and the Refugium
  build profile. Each is Rust-first against the `refugium-codes` and `mr-codec` vectors.
- Companion: mnemonic-engrave `design/FOLLOWUPS.md` F-702, the fork's tracker (branch `claude/project-thread-59q2a6`; reaches master by PR)
- Status: open

## mr-gui-f9-fork-release

- Tier: cross-repo (bg002h/seedhammer)
- Owner: new thread "SeedHammer fork for Refugium"
- Ask: plan phase F9. A signed UF2 under the key model Brian picks (E4), a reproducible
  unsigned build, and a fork `copy-signature`. Signing needs Brian's typed go-ahead.
  Pre-release fork builds (the rehearsal images) pass on the framework addendum's G-13
  alone; only the release-signed image needs two builders (G-13a, second builder O-10)
  (UI brainstorm ruling 2026-10-05 09:30Z item 3; F-703 updated at mnemonic-engrave
  5f5ce5d, PR 12). The F9b release also gets its own offline source archive in the fork,
  built and checked the same way as the framework addendum's G-10a archive and mirrored
  by every builder (UI brainstorm ruling 2026-10-05 09:50Z item 2; in F-703 at
  mnemonic-engrave ae7dccc, PR 13).
- Companion: F-703 (bg002h/mnemonic-engrave) (blocked on E4; archive rule at ae7dccc, PR 13), the fork's tracker (branch `claude/project-thread-59q2a6`; reaches master by PR)
- Status: open

## mr-gui-f9-no-otp-rollback

- Tier: cross-repo (bg002h/seedhammer)
- Owner: thread "SeedHammer fork for Refugium"
- Ask: every v1 fork image (plan phases F9a and F9b) carries no OTP rollback version
  and no TBYB flag. Under secure boot the RP2350 boot ROM, on first booting a signed
  image with a rollback version, burns a thermometer bit in `DEFAULT_BOOT_VERSION0/1`
  (OTP rows 0x04e to 0x053) and sets `BOOT_FLAGS0.ROLLBACK_REQUIRED` (pico-bootrom-rp2350
  `varm_launch_image.c`; pico-sdk `otp_data.h`). That OTP write would condemn every
  honestly provisioned board at its closing image check, and a later release would
  condemn every board. The release check enforces it with the pinned picotool's `info`
  in both F9a and F9b (no `seal --rollback`). Anti-rollback is on the post-v1 list,
  next to key rotation (UI brainstorm ruling 2026-10-05 07:40Z; plan R24-I1, spec R37-I4).
  The image also carries no partition table, and Refugium's step 4 boots it by a normal
  power-on, never a flash-update boot: on a flash-update boot of an image with a
  partition table, the boot ROM's implicit buy can erase a flash sector
  (`varm_launch_image.c`, `varm_flash_boot.c`). The fork thread found no partition table
  in the unsealed default and `-tags refugium` images at fork main c0f9379 (one picobin
  block, IMAGE_DEF and LAST only); the sealed image is UNVERIFIED, and the F9a/F9b
  release check refuses one (UI brainstorm ruling 2026-10-05 08:10Z item 4).
- Companion: mnemonic-engrave `design/FOLLOWUPS.md` F-707 (bg002h/mnemonic-engrave, commit 35daadb, PR 9; partition-table extension 3098076, PR 10)
- Status: open

## ui-spec-d23-r1-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r1 of draft 23 (`design/agent-reports/ui-spec-d23-r1-create.md`,
  `ui-spec-d23-r1-restore.md`, `ui-spec-d23-r1-send.md`); not fixed in the r1 fold
  (record `design/agent-reports/ui-spec-d23-r1-fold.md`).
- create M-1: §8.4 "unchanged" rows for texts the GUI's `fixtures/wizard.rs` does not hold should read "cited". [d24 → D23-3]
- create M-2: §8.3's Guided consent-refusal detection rule is not fixed (the `mr: ` line contains `--same-seed`, `--reorder-slot`, `--lockup-slot` or `--lockup-no-window`). [xr-consent-override-line: done: a `mr: ` or `override: ` line holding the flag names the consent (UI §8.3); rows `s4_override_*`]
- create M-3: the step-2 sibling form's input format for `sibling_keys` is not fixed.
- create M-4: Mint waits for Synced, which includes states 8 and 9; create needs only the tip. [d24 → D23-3]
- create M-5: the file-entropy ruling is in the Must-decide header only; §8.3 and MD23-1 (a) still say "from words or dice they type". [d24 → D23-3]
- create N-1: §8.3's example omits `--template-preset owner-heir`.
- restore M1: Receive step 1 "the" member (0, 0) descriptor on a multi-shape card: say the first in export order (shape 0).
- restore M2: §4.1.1's legend has no lines for `--card`, `--try-seatings`, `@i=`, `--history`. [d24 → D23-4] [D23-4: still deferred (spec text; the panel shows mr's text and the spec's texts are built verbatim)]
- restore M3: mr's "`-keypool` left at 1000 or more" prerequisite (`export.rs:1183`) is not shown. [d24 → D23-5] [D23-5: still deferred (spec text; export prints the line in step 5's panel)]
- restore M4: step 6.7 with several `importdescriptors` calls: read `txcount` before the first and after the last. [D23-5: done: one `txcount` read before the first import call and one after the last, `watch_item7_rescan_rule` (1,001 missing: two calls)]
- restore M5: `digest` should be sent with its spaces removed. [D23-4: built, row `restore_digest_sent_without_spaces`]
- restore M6: no state when no `WatchDescriptor` matches member (0, 0).
- send M-1: Windows cookie default should check `%APPDATA%` before `%LOCALAPPDATA%`.
- send M-2: §4.2.1 check 1 text sends the holder to the `rpcauth` hash instead of the password.
- send M-3: §12.3 does not say `getaddressinfo` runs on wallet N's endpoint. [D23-7: done (assigned: on wallet N): `send_payto_getaddressinfo_on_n`]
- Status: deferred-minor

## ui-spec-d23-r2-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r2 of draft 23 (`design/agent-reports/ui-spec-d23-r2-create.md`,
  `ui-spec-d23-r2-restore.md`, `ui-spec-d23-r2-send.md`); not fixed in the r2 fold
  (record `design/agent-reports/ui-spec-d23-r2-fold.md`).
- create M-1: §8.3 step 1 offers the `-tr` presets without saying Send refuses taproot members (MD23-17). [d24 → D23-3]
- create M-2: the sibling tick asks only the creator, while mr's question covers every card on these paths for any of the seeds. [d24 → D23-3]
- create M-3: §4.1.1's legend has no line for `--role`, `--seat-map`, `--sibling`, `--no-other-cards-on-these-paths`; §8.3 does not say when step 2 is complete. [d24: legend part → D23-3]
- create N-1: step 3's `--keys` legend names Restore's field; §8.3's per-seat key field has no name. [d24 → D23-3]
- restore M1: `listunspent` omits `lockunspent`-locked outputs that `getbalances` counts; the check line misattributes them. [d24 → D23-6] [D23-6: still deferred (Refugium locks nothing, so no output it watches is locked; no build effect)]
- restore M2: §12.1 5b and §12.2 Rescan run item 7's rule, which reads `txcount` "before the import"; say "before the first `rescanblockchain`". [D23-5: done for item 5a: the read is before its first `rescanblockchain`, `watch_5a_txcount`]
- restore M3: an import interrupted in this session (lost connection, -1) leads on Retry to 5a's "earlier session" text and no forced rescan; treat it as 5b. Closed by the r7 fold (restore I1: "N import unfinished" is set when an import into N starts, so item 5 gives 5b; record `design/agent-reports/ui-spec-d23-r7-fold.md`). [settled by draft 24 (S3: no "N import unfinished"; "scanned" is cleared when an import starts)]
- restore M4: a blank line in Card strings or an empty "Add another" entry is refused; say they are dropped. [D23-4: built (PMD-7e), row `restore_blank_lines`]
- restore M5: `loadwallet` of a long-unloaded N runs a catch-up scan with no screen text. [d24 → D23-5] [D23-5: still deferred (UX text; no build effect)]
- restore M6: §4.1.1's legend has no line for `mk repair`. [d24 → D23-4] [D23-4: still deferred (spec text; the panel shows mr's text and the spec's texts are built verbatim)]
- send M-1: §12.3 "Amounts" names only `amount` for decimal parsing; add `fee` and `value`.
- send M-2: §4.2.1 "for the quorum path only" should read "for a path that spends at any time only". [d24 → D23-7] [D23-7: still deferred (spec text frozen at draft 24; no build effect)]
- send M-3: a Send call that gets no reply (Core stopped mid-Send) has no state; say Not reachable.
- send M-4: §4.2.1 Cookie file: the field's value and Cookie unreadable's path when no default exists are not said. [settled by draft 24 (§4.2.1 Cookie file, review r1 I-5)]
- send N-1: §12.3 From: a member both `tr(` and with no ` any time` part gets which greyed text is not said. [D23-7: done (PMD-7g, the taproot text first): `send_from_both_failing`]
- Status: deferred-minor

## ui-spec-d23-r3-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r3 of draft 23 (`design/agent-reports/ui-spec-d23-r3-create.md`,
  `ui-spec-d23-r3-restore.md`, `ui-spec-d23-r3-send.md`); not fixed in the r3 fold
  (record `design/agent-reports/ui-spec-d23-r3-fold.md`).
- create M-1: a record with fingerprint `00000000` is refused naming `--accept-typed-letter` or a seed; Refugium offers neither and §8.3 gives no text or legend line. [d24 → D23-3]
- create M-2: a key pasted with its own `@j=` becomes `@j=@j=[…]`; say a leading `@<j>=` equal to the field's seat is dropped, any other refused with a named text.
- create M-3: step 3/4 refusals name `--network main` and "If a seat's key is in doubt"; §4.1.1's legend has no line for either. [d24 → D23-3]
- create N-1: "The seed's letter" shows mr's table "as a fixture" while §4.1 says never re-implement; call `block_table()` or pin the fixture to it by a test.
- restore M1: undecided unbound plates (`--no-fingerprints`, shared paths) give export exit 0 and "Nothing to watch" with no hint that `@i=` binding in step 3 is the remedy. [d24 → D23-4] [D23-4: still deferred (spec text; the panel shows mr's text and the spec's texts are built verbatim)]
- send M-1: checks 1 to 9 run only at Connect and Retry; while Send is open the node can fall to Syncing or Tip old and Send stays enabled. [settled by draft 24 (S1: no background watching; R14 checks 5 to 7 at each job's start)]
- send M-2: check 10's triggers name only §12.2's screens; add "when Send opens and before its `walletcreatefundedpsbt` call". [settled by draft 24 (S1: no check 10; Send follows Balance's read)]
- send M-3: with "Send everything" no change output exists, yet the change address is derived and its refusal stops Send; skip the change step. [d24 → D23-7] [D23-7: still deferred; built as written (the change step runs with "Send everything" and its state stops Send; fails closed)]
- send N-1: the change step reuses Receive's "No unused address" text, which names receiving payments; say "change address". [d24 → D23-7] [D23-7: still deferred; built as written (Receive's texts verbatim for the change step)]

## ui-spec-d23-r4-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r4 of draft 23 (`design/agent-reports/ui-spec-d23-r4-create.md`,
  `ui-spec-d23-r4-restore.md`, `ui-spec-d23-r4-send.md`); not fixed in the r4 fold
  (record `design/agent-reports/ui-spec-d23-r4-fold.md`).
- create M-1: on create, the `--keys` legend names a field "Plates and key records" that no create screen has; give create its own line ("the key field of each seat in step 3"). [d24 → D23-3]
- create M-2: the Minted `--seeds` legend sends holders to mr's `--seeds "THEIR_OWN_SEED"`, argv-only at 94757414 (secret handling; waits on `mr-create-seeds-from-file`). [d24 → D23-3]
- create M-3: the SLIP-132 pre-check does not say whether surrounding whitespace or a leading `@<j>=` is stripped first, so such a paste reaches mr's checksum text.
- restore M1: step 3's record refusal says the kit notes print the `kit mk1 plate for seat @<i>` lines; they are top-level `create` output (`create/kitrun.rs:418-447`); say "the creator's saved Kits output (§8.3 step 5)". [d24 → D23-4] [D23-4: still deferred (spec text; the panel shows mr's text and the spec's texts are built verbatim)]
- restore M2: whether the whitespace rule runs per Card-strings line or on the whole field is unsaid; say "each line".
- restore M3: an import interrupted in this session (now via Reconnecting) shows 5a's text, which says "an earlier session"; fail-safe. Closed by the r7 fold (restore I1: "N import unfinished" is set when an import into N starts, so item 5 gives 5b; record `design/agent-reports/ui-spec-d23-r7-fold.md`). [settled by draft 24 (S1 and S3: no "N import unfinished"; Node not reachable clears "scanned")]
- send M-1: a JSON-RPC error from a Send call other than `walletcreatefundedpsbt` had no state; the r4 fold's table ("Replies after Connect", row R10) now gives Node error; the reviewer's Not built wording ("Bitcoin Core refused <method>: <message>") is not adopted.
- send M-2: the Amount and Fee rate regexes are unbounded; a 20+ digit Amount overflows a u64 parse; refuse a value that does not fit in a u64 with the field's text. [D23-7: done (assigned: past `u64` is the field's text): `send_amount_field`, `send_fee_field`]
- send M-3: after the Reconnecting give-up, Retry re-runs with the same credentials and cookie path; add "Change connection…" beside Retry, opening Node with its values kept. [settled by draft 24 (S1: no give-up)]
- send M-4: Pay to's handling of surrounding spaces or a newline is not said; remove spaces and line breaks at both ends before `validateaddress`. [D23-7: done (PMD-7s): `send_payto_trim`]
- send N-1: "its whole part without leading zeros" gives "" for amounts below 1 sBTC; add "(0 when it is zero)". [D23-7: done (assigned: §12.3's own `"0.00150000"`): `send_amount_strings`]
- Status: deferred-minor

## ui-spec-d23-r5-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r5 of draft 23 (`design/agent-reports/ui-spec-d23-r5-create.md`,
  `ui-spec-d23-r5-restore.md`, `ui-spec-d23-r5-send.md`); not fixed in the r5 fold
  (record `design/agent-reports/ui-spec-d23-r5-fold.md`).
- create M-1: Advanced -> Guided after choosing a `-tr` preset (or ticking a consent) is undecided; say switching to Guided sets the preset to its `wsh` form and clears (or keeps, stated) ticked consents.
- create N-1: "Cleared: the setup changed. …" does not say when it goes (on the next paste into that field).
- restore M1: the 10-minute give-up during Core start-up or catch-up (2a Starting, 6 Syncing, 7 Tip old) says "cannot reach Bitcoin Core. Start it with `-signet`" for a running node, then 2a's "tries again every 5 seconds" after it stopped; word the give-up for 2a/6/7 or exclude them from the timer. [settled by draft 24 (S1, MD24-1: reason U4 says Core is starting)]
- restore M2: R8's parenthetical says `importdescriptors` gives -1 after "a node shutdown"; at v31.1 a shutdown ends the scan as `USER_ABORT`, which `RescanFromTime` ignores, so the call returns `success` true; only `abortrescan` gives -1. Fix it, and say a `success` reply does not end the import until item 7 does. [d24 → D23-5] [D23-5: still deferred (spec text); built so that an import's `success` true never gives Watching before item 7 and the cookie read after it: `watch_item7_cookie_after_last_reply`, `regtest_restart_during_import`]
- restore M3: during Core's shutdown window new requests get HTTP 503 (`httpserver.cpp` L283, L295), classified R8/R10 instead of R4 Reconnecting; add "HTTP 503" to R4's Reply cell.
- send M-1: same as restore M1 (give-up during a long start-up or catch-up). [settled by draft 24 (S1, MD24-1)]
- send M-2: R10 during Build or while Review is shown does not say whether the fields stay read-only or whether the built PSBT, Review and Save survive Retry; say R10 drops an unsaved PSBT and leaves the fields editable, as Reconnecting does. [D23-7: done for the fields (editable again, Build enabled): `send_fields_after_error`; whether an earlier Review stays beside a later Build's error is D23-7 STOP 1 (c), provisional]
- send M-3: input change while a step 6 run is in progress (Balance after an old run reaches Watching); closed by the r5 fold's restore I1 text (inputs disabled during a run), recorded here for the next review to confirm. [D23-5: confirmed: `run_e02_open_step_during_job_disabled`, `run_inputs_disabled_per_job`]

## ui-spec-d23-r6-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r6 of draft 23 (`design/agent-reports/ui-spec-d23-r6-restore.md`,
  `ui-spec-d23-r6-send.md`); not fixed in the r6 fold
  (record `design/agent-reports/ui-spec-d23-r6-fold.md`).
- restore M1: an R8 reply to step 6's 2-second `getwalletinfo` poll (e.g. HTTP 503 in Core's shutdown window) gives Core refused and ends the run while `importdescriptors` is still in flight, re-enabling the inputs; whether its late reply is used (R11) is unsaid. Say a run ends only when no call of it is in flight, or that the polls' replies other than R1-R4 and R11 are ignored. [settled by draft 24 (S1: no poll)]
- send M-1: §4.2.1 checks 6 (Syncing) and 7 (Tip old) say Refugium waits but do not re-run by themselves; add "While in this state the checks re-run by themselves every 5 seconds." [settled by draft 24 (S1: Retry only)]
- send M-2: an Amount equal to From's confirmed sum gets Core's "The preselected coins total amount does not cover…" advice, which names controls Refugium lacks; when the message begins so, add "Lower the amount, or choose \"Send everything from this member\"." [d24 → D23-7] [D23-7: still deferred (advice text; Not built shows Core's message verbatim)]
- send M-3: r1 send M-3 re-graded, still Minor: §12.3 calls `getaddressinfo` with no wallet endpoint (two wallets loaded gives -19); fix "call `getaddressinfo` on wallet N". [D23-7: done: `getaddressinfo` on wallet N, `send_payto_getaddressinfo_on_n`]

## ui-spec-d23-r7-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r7 of draft 23 (`design/agent-reports/ui-spec-d23-r7-restore.md`);
  not fixed in the r7 fold (record `design/agent-reports/ui-spec-d23-r7-fold.md`).
- restore M1: row E13's screen for a Rescan's end is "Watching (item 8)", step 6's state, though the Rescan was started from Balance; say a Rescan's end leaves the open screen as it is (Balance refreshes). [settled by draft 24 (S2: no Rescan button)]
- restore M2: row E11 (5b) gives "item 7's texts" for 5b's first `rescanblockchain`, which exist only for the extra passes; no progress text or 2-second `getwalletinfo` read is given for it. Say item 6's progress line and poll apply. [settled by draft 24 (S1, MD24-2: no poll; the elapsed-time display)]
- restore M3: opening step 1 (Node) during a run is in no row (E2 covers steps 2 to 4, E3 needs no run); say step 1's fields and Connect are disabled as in row E2. Closed by the r8 fold (Brian's ruling (A): row E2 now covers step 1, with Port, Sign in with, its fields, Connect and Retry disabled; record `design/agent-reports/ui-spec-d23-r8-fold.md`). [D23-5: confirmed: `run_e02_open_step_during_job_disabled` (steps 1 to 4, by the rail and the flow's Back)]

## ui-spec-d23-r8-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r8 of draft 23 (`design/agent-reports/ui-spec-d23-r8-restore.md`);
  not fixed as Minors in the r8 fold (record `design/agent-reports/ui-spec-d23-r8-fold.md`).
- restore M1: row E15's Before lacked "no Rescan running" (a second Rescan press during a Rescan). Closed by the r8 fold through Brian's ruling (A), not as a Minor fix: E15's Before is now "no run in progress, no Rescan running and not Reconnecting"; the next review confirms. [settled by draft 24 (S2: no Rescan button)]
- restore M2: §12.2's "this export's `WatchDescriptor`s" is unsaid after row E4 (Check while Watching replaces step 5's results, kept results unchanged); say §12.2, Receive and Send use the kept results' export until row E5 runs again.
- restore M3: row E4's Before lacked "no Rescan running" while Check stayed enabled at step 5 during a Rescan. Closed by the r8 fold through Brian's ruling (A): E4's Before is now "no run in progress, no Rescan running, not Reconnecting, node Synced", and row E3 disables Check during a run, a Rescan or Reconnecting; the next review confirms. [D23-5: confirmed: `run_e04_check`; the Rescan part settled by draft 24 (S2)]

## ui-spec-d23-r9-must-decide

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: GUI plan (create/restore)
- Status: closed — closed by the r9 fold (Brian ruling: Check is a job under (A))
- Owning phase: GUI plan update (create/restore); closed before the plan (draft 9) was written
- Source: review r9 of draft 23 (`design/agent-reports/ui-spec-d23-r9-restore.md`).
  Draft 23 is FROZEN after r9 (Brian 2026-10-19, thrash breaker: r5-r9 each found
  Importants in the restore state machine); this Important is not folded into the spec.
- restore I1 [pre-existing]: a Check still running when steps 2-4 change gives its
  result afterwards, so step 5 shows, and "Watch this setup" watches, set X while the
  fields hold set Y (Receive fails closed). Reviewer fix: E1's After and E4 say "a
  Check still running gives no result (as rows E18 and E25)". Reviewer's design
  alternative: treat a Check as a job under ruling (A) (inputs and Connect disabled
  while it runs), which removes the class. Coordinator recommends the ruling-(A)
  form.

## ui-spec-d23-r9-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r9 of draft 23 (`design/agent-reports/ui-spec-d23-r9-restore.md`); not fixed.
- restore M1: §12.2 Receive has no "without kept results" clause; say R comes from the kept results' export.
- restore M2: Balance's "kept results exist" also holds after a failed run and during a run; show amounts only while N is Watching (or Watching, earlier scan).
- restore M3: row E26 can show amounts between a Rescan's passes; show none while a Rescan runs.
- restore M4: R10's Retry has no decided state for checks 5-7 whose content fails; classify checks 1-9 by the checks table, as Connect's Retry does. [settled by draft 24 (MD24-9: R10 has no Retry)]

## ui-spec-d23-r10-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r10 of draft 23 (`design/agent-reports/ui-spec-d23-r10-restore.md`); not fixed.
- restore M1: after row E18 ends a Check whose mr worker still runs, step 5's text is undecided ("mr is working" vs "waits for Check"), and a re-pressed Check overlaps the old worker; decide step 5's text and that only the newer worker's result is used. [settled by draft 24 (ruling (A) and S1)]
- restore N1: r9 fold record's (D) E5 cell says "step 5 is not Checked until the Check ends"; E4 keeps an earlier Check's results until it ends (record text only). [d24 → D23-5] [D23-5: still deferred (record text, no build effect)]

## ui-spec-d23-r11-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 23)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, plan draft 10 lane D23, table "D23 follow-up reconciliation"
  (Assigned, PMD-7 and Folded items: the D23 phase named there, with its test;
  Closed: confirmed by the named test). Re-owned by the GUI plan re-fold onto draft 24
  (2026-10-19): an item tagged `[→ D23-n]` or `[d24 → D23-n]` stays deferred, owned by
  that D23 phase; one tagged `[settled by draft 24 (...)]` is closed by that rule
- Source: review r11 of draft 23 (`design/agent-reports/ui-spec-d23-r11-restore.md`); not fixed.
- restore M1: E4's After names only E18 as giving no result, and E24's "its state before Check" is ambiguous; add "or row E24" to E4, and say "step 5's state and results before this Check was pressed" in E24. [D23-5: done: step 5's state and results from before that Check, with and without earlier results, `run_e24_r10_job_error`]
- restore M2: E24's "Check is enabled again once the node is Synced" can read as enabled at once under Node error; say "once R10's Retry has passed checks 1 to 9". [settled by draft 24 (MD24-9: enabled again at once)]
- restore N1: E24 does not say whether step 5's "Set id" and "Card digest" lines show with verify's panel. [D23-5: done (PMD-7q): this Check's "Set id" and "Card digest" not shown, `run_e24_r10_job_error`]

## mr-gui-api-anytime-input-weight

- Tier: cross-repo (mnemonic-refugium, `design/SPEC_mr_codec_api.md`)
- Owner: GUI plan (create/restore)
- Owning phase: the next mr-codec API round (after lane D23)
- Ask: an API value for the input weight of a member's any-time path (UI spec draft 23
  MD23-17), so Send can pass each input's `weight` to `walletcreatefundedpsbt` and
  lift its refusal of taproot (`-tr`) members. Today `WatchDescriptor` has no weight
  and `address` prints only the largest path's minimum deposit.
- Companion: pending (mnemonic-refugium `design/FOLLOWUPS.md`)
- Status: open

## mr-gui-api-current

- Tier: cross-repo (mnemonic-refugium, `design/SPEC_mr_codec_api.md`)
- Owner: GUI plan (create/restore)
- Owning phase: the next mr-codec API round (after lane D23)
- Ask: an `api::current` call (UI spec draft 23 MD23-7 (b)), so Receive can hand out
  the epoch and slot `mr current` picks instead of member (0, 0) only.
- Companion: pending (mnemonic-refugium `design/FOLLOWUPS.md`)
- Status: open

## gui-plan-d23-must-decide

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 9, lane D23)
- Owner: GUI plan (create/restore); Brian rules
- Owning phase: before D23-0 starts (the build waits)
- Items: PMD-1 (regtest network seam), PMD-2 (sibling list form), PMD-3 ("Print…"),
  PMD-4 (save dialogs), PMD-5 (Node screen sign-in), PMD-6 (entry points and the
  stand-in dashboard), PMD-7a to 7s (Minors whose fix needs a ruling).
- Ruled (Brian 2026-10-19): PMD-1 to PMD-4, PMD-6 and PMD-7a to 7s as the plan
  recommended; PMD-5 replaced: cookie file sign-in only this round (see
  `gui-rpc-user-password-signin`). The rulings are in the plan's "D23 rulings"; no
  PMD-7 item changes its D23 phase. UI spec draft 24 folded PMD-2, 3, 5, 7c, 7e, 7k,
  7o and 7p into its body and superseded PMD-7f, 7l, 7m and 7n (plan draft 10, "D23
  rulings").
- Status: closed

## gui-rpc-user-password-signin

- Tier: spec and plan (this repo, `design/SPEC_ui_refugium_wallet.md` §4.2.1, plan lane D23)
- Owner: GUI plan
- Owning phase: a later GUI round, with U1 secret handling
- Ask: RPC user name and password sign-in on the Node screen, beside the cookie file
  (removed from lane D23 by PMD-5's ruling, Brian 2026-10-19). Brian: "we probably
  need to support RPC user and RPC password as well as cookie... eventually".
- Status: open

## gui-plan-d23-r1-deferred-minors

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 9, lane D23)
- Owner: GUI plan (create/restore)
- Owning phase: per item, in brackets (the D23 phase each touches, or D23 close)
- Source: plan review r1 (`design/agent-reports/gui-plan-d23-r1-build.md`,
  `gui-plan-d23-r1-tests.md`); not fixed in the r1 fold (record
  `design/agent-reports/gui-plan-d23-r1-fold.md`).
- build M1 [D23-1]: `arboard` with default features adds `fax` and `tiff` to `Cargo.lock` against "No crate new to the graph"; say `default-features = false` and check each phase's lock diff adds no `[[package]]`. [closed: fixed in code by cdf177b (D23-1): `crates/mr-gui/Cargo.toml` declares `arboard` with `default-features = false`, and `Cargo.lock` holds no `fax` or `tiff` package (D23-8 checked; D23 minors re-grade, process note 2)]
- build M2 [D23 close]: `scripts/deny.sh`'s advisory pin (ef6173cb, 2026-10-03) turns stale on 2026-11-02, likely mid-lane; name who bumps it and in which commit. [D23-8: not bumped here (the coordinator's brief: a separate PR); still open, due before 2026-11-02]
- build M3 [D23-2]: Core 26.0's pin (`get-core.sh` takes one version; its SHA-256 and signature check unprinted); the regtest job copies `ci.yml`'s `linux` preamble (pinned checkout, Nix, fetch step, `CARGO_NET_OFFLINE`), not mnemonic-refugium's job.
- build M4 [D23-0]: commit shapes name the gate-output commit only in D23-0; `windows` and `g13` run only on PRs, so each `build/d23-<phase>` branch needs a draft PR.
- build M5 [D23-1]: the clipboard rows run in the `linux` gate, which has no display; say whether they use a clipboard seam or move to the xvfb job.
- build N1 [D23 close]: FOLLOWUPS `ui-spec-d23-r3-deferred-minors` has no `Status:` line. [closed: D23-8 added its `Status: deferred-minor` line]
- build N2 [D23 close]: Closed reconciliation items stay listed under `deferred-minor` entries with no per-item closed mark. [D23-8: in part: the items D23-8 closed carry a `[closed: …]` mark; earlier entries are unchanged]
- tests M-1 [D23-8]: the seed rule's wiring is pinned per field only on Create's key fields; one row per screen (`<screen>_fields_take_seed_rule`). Secret-handling class. [D23-8: done: added row `round_fields_take_seed_rule` (`crates/mr-gui/tests/round_screens.rs`) tries the seed rule on every enabled field of every round screen the tour draws (the Node screen, Create steps 1 to 4 and its save dialog, Restore steps 1 to 4, Send and its save dialog), beside D23-2's, D23-4's and D23-7's per-screen rows]
- tests M-2 [D23-2]: `connect_timeout_is_10s` asserts a constant and `no_read_timeout` passes for any read timeout over 12 s; assert `read_timeout() == Ok(None)` and pass the connect timeout through an observed seam.
- tests M-3 [D23-7]: `send_fee_field` has no value past `u64`, and the boundaries `1000.001` and `0.999` are absent. [D23-7: done: `send_fee_field` has `18446744073709551616`, `1000.001` and `0.999` refused, `1000` accepted]
- tests M-4 [D23-3]: `create_step4_wrong_path_refusal` gives `REC1` (labelled `@1=`) in seat @0's field, which PMD-7h refuses before mr runs; say "`REC1`'s record without its `@1=` label". [done in D23-3's RED: the row gives `REC1`'s record without its label; its `--keys` legend part is D23-3 STOP 5]
- tests M-5 [D23-4]: `check_plate_of_another_wallet` needs another wallet's plate the corpus lacks; name the fixture and how it is made, or STOP. [D23-4: fixture named and made, `OTHER1` (another wallet's key under the card's declared fingerprint) and `FOREIGN1` (its own fingerprint) in `crates/refugium-view/tests/restore_check.rs`; that mr 922027fe refuses `FOREIGN1` without a seat check too, against §12.1's JR-7 text, is D23-4 STOP 1, provisional] [decided by D23-4 STOP 1, BOUND (step 5's table; fixture option A, row `stop_1_foreign_plate_refused_either_way` added); JR-7's text: `gui-d23-4-stop-1-spec-text`]
- tests M-6 [D23-6]: Receive item 4's "no value with code 0" case has no row; add a hand-built `Outcome` with code 0 and `None`. [D23-6: done: `receive_addresses_disagree` second case, a constructed code-0 `Outcome` with `None` gives Addresses disagree]
- tests M-7 [D23-6]: `balance_getbalances_line` with `getbalances` below the members' total gives a negative difference; sign and format undecided. [D23-6: built with a minus sign (the d24 r1 create-balance-send N-3 suggestion), case in `balance_getbalances_line`; the spec text is still to add]
- tests M-8 [D23-5]: race-dependent regtest rows (`regtest_restore_loading_and_loaded`, `regtest_rescan_during_import`, `regtest_restart_during_import`) need a fixture that holds the window open and a retry bound. [D23-5: done: `regtest_restore.rs` holds each window open with a Core wrapper acting between the run's calls (a `loadwallet`, a `rescanblockchain` or a `stop` started by the test), with bounded attempts (5, 4); `regtest_rescan_during_import` is not a draft 24 row]
- tests M-9 [D23-0]: `api_runs_on_stack_bytes_worker` tests a helper the crate table puts in `mr-gui`; `mr_call_uses_stack_bytes` asserts a stack size std does not expose; put the spawn helper in `refugium-view` behind a seam the test reads.
- tests M-10 [D23-3]: Advanced's `preset` `"classic"` mapping is not asserted; `reorder_slot`, `lockup_slot`, `lockup_no_window` have no row. [D23-3: `classic`'s mapping asserted in `create_step1_advanced_choices`; the three other consents have no fixture that makes mr name them, so no row [xr-consent-override-line: rows `s4_override_*`: classic on the example Vault and on `3of5-2heirs` names `--reorder-slot`; the lock-up consents through a test rows file, since no rw input writes a lock-up row]; `create_step4_consents` pins the four flags]
- tests M-11 [D23-2]: check 1's advice on a node with `rpcpassword` set (no cookie) cannot resolve it this round; add "Refugium signs in with Core's cookie file only in this version." (spec draft 24). [settled by draft 24 (reason U1 says "Refugium signs in with the cookie file only in this version")]
- tests M-12 [D23-5]: ruling (B) end to end (Check and "Watch this setup" after Reconnecting or Connect giving "Watching, earlier scan" with the amber text) has no row; extend `regtest_restart_during_import`. [d24: reshaped: after Retry, Check and "Watch this setup", item 5a rescans by itself; `run_journey_seat_checks_then_restart` and `regtest_restart_during_import` now walk it] [D23-5: done: `run_journey_seat_checks_then_restart`, `regtest_restart_during_import`]
- tests M-13 [D23-2]: `reply_first_matching_row` covers only R5's error on another call; add R7's message on a call R7 does not list. [d24: R7 is gone (MD24-7); `reply_first_matching_row` was rewritten with R6's -35 and R1's 401 on other calls]
- tests N-1 [D23-0]: `api_export_restore_set_first_descriptor` "is §8.3's string" means the API spec's §8.3.
- tests N-2 [D23-6]: the coverage table counts `watch_poll_replies` under R8 though it pins PMD-7l; `receive_open_rows_never` is vacuous while Receive hands out slot 0 only. [d24: the `watch_poll_replies` half settled by draft 24 (S1: no poll); the `receive_open_rows_never` half still applies] [D23-6: the `receive_open_rows_never` half still applies: the row counts the restore set's open rows (0, 15) and (0, 16) in Balance and asserts R is member (0, 0)'s, which slot 0 only makes vacuous]
- Status: deferred-minor

## gui-plan-d23-r2-deferred-minors

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 9, lane D23)
- Owner: GUI plan (create/restore)
- Owning phase: per item, in brackets (the D23 phase each touches, or D23 close)
- Source: plan review r2 (`design/agent-reports/gui-plan-d23-r2-tests.md`,
  `gui-plan-d23-r2-build.md`); not fixed in the r2 fold (record
  `design/agent-reports/gui-plan-d23-r2-fold.md`), except where an item says the fold's
  placement check (brief step 3) moved the assertion it names.
- tests M-1 [D23-6]: `balance_refresh` should say the refresh does not run during a run or Reconnecting and starts again at the next Watching. Done by the fold's placement move (D23-2's `reconnecting_end_runs_no_step6` clause now in `balance_refresh`). [settled by draft 24 (S1: no refresh timer; `balance_refresh` is now `balance_reads`)] [D23-6: confirmed: `balance_reads` asserts no call after a read with no press]
- tests M-2 [D23-2]: `one_core_job_at_a_time` does not say how Reconnecting takes the `JobLock` while a run, Rescan or Check holds it (E18); say the lock refuses input-requested jobs and an R1-R4 reply installs Reconnecting at once, a fake Rescan in flight included. [settled by draft 24 (S1: no Reconnecting; a job ends on its own call's reply)]
- tests M-3 [D23-7]: `receive_descriptor_r` asserted Send's change step (PMD-7b) in D23-6. Done by the fold's placement move (the PMD-7b case is in `send_change_address`). [D23-7: confirmed: `send_change_address` case (d)]
- tests M-4 [D23-2]: `reply_r4_no_reply` lacks the 10-second connect timeout as a classification; `reply_r9_not_built` and `reply_r10_node_error` lack the non-JSON-RPC body case.
- tests M-5 [D23-5]: `watch_poll_replies` names item 6's poll only; add a 5b case (PMD-7n gives 5b item 6's poll). [settled by draft 24 (S1: no poll)]
- tests M-6 [D23-2]: `regtest_restart_gives_reconnecting` expects "the old cookie 401", which the client never sends (`cookie_read_before_every_request`); send it in a raw request from the test and classify that reply. [settled by draft 24 (rows R12 and R13: the rewritten `regtest_restart_gives_node_not_reachable` claims no 401)]
- tests M-7 [D23-6]: `amounts_from_decimal_text` does not say each value goes through each of `amount`, `fee`, `value` and `mine.trusted`. [D23-6: done for `amount` and both `getbalances` fields (through a read in `amounts_from_decimal_text`); `fee` and `value` are D23-7's calls and go through the same `balance::sats`, asserted there on its own] [D23-7: `fee` (`walletcreatefundedpsbt`) and `value` (`decodepsbt`) are read through `balance::sats` from their decimal text, asserted by `send_review` (fee 141 sat, change 49,859 sat)]
- tests M-8 [D23-6]: no row asserts check 10's `getwalletinfo` before each open, Refresh and 60-second refresh (§4.2.1); add it to `balance_refresh`. [d24: reshaped: no check 10; `balance_reads` asserts each read's `getblockchaininfo` then `getwalletinfo`] [D23-6: done: `balance_reads` asserts the read's calls in order, `getblockchaininfo` then `getwalletinfo` on N]
- tests M-9 [D23-7]: `send_save_binary` omits PMD-4's home directory and "Go back writes nothing". [D23-7: done: `send_save_binary` asserts `save_dialog_path(home)` is `home/unsigned.psbt`, and that the replace question writes nothing until "Replace"]
- tests M-10 [D23-7]: `send_disabled_states` has no Give-up case. [settled by draft 24 (S1: no give-up)]
- tests M-11 [D23-3]: PMD-7h's "paste it into that seat's field" has no field when `k` is past the template's last seat (fails closed). [D23-3: built (the same text, `@7` asserted in `create_step3_key_normalisation`); fails closed]
- tests N-1 [D23-3]: §8.3's negative text rules ("Step 3 names no `mr` command…", step 5's "'Kept at' and the running total … are not shown") have no row. [D23-3: built (no `mr` command, no "Kept at" or total is shown); no row added, still deferred]
- build M-1 [D23-2]: regtest nodes in parallel on PMD-1's port 18443 collide; each node gets its own datadir and a free port (mnemonic-refugium's `m14_common` `free_port`). [closed: fixed in code by 561fc24 (D23-2 RED): `crates/refugium-node/tests/regtest_node.rs` gives each node its own datadir and `free_port()` for its RPC and P2P ports (D23 minors re-grade, process note 2)]
- build M-2 [D23-2]: feature-gated code reaches no clippy; add `cargo clippy --locked -p refugium-node -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest --all-targets -- -D warnings` to the `regtest` gate row. [closed: fixed in code by 4d90a95 (D23-2): `.github/workflows/ci.yml`'s `regtest` job runs that clippy (D23 minors re-grade, process note 2)]
- build M-3 [D23-2]: say D23-2 adds both crates' `test-regtest` features (the script passes `refugium-view/test-regtest` from D23-2); `refugium-view`'s `[[test]]` lines come with each regtest file.
- build M-4 [D23-2]: `regtest_no_signet_challenge_on_regtest` (in GUI-free `refugium-node`) asserts "the Node screen shows none"; say the Node model's challenge value is absent.
- build M-5 [D23-1]: `seed_rule_clears_clipboard_after_paste` needed a round field D23-1 did not build. Done by the fold's placement move (D23-1 builds the guarded field as a shared Slint component; the row tests it alone).
- build N-1 [D23 close]: "Starts from" pins the UI spec at 54d35b3, but the build follows errata D23-E0 to D23-E13 that exist only on this branch; name the spec at this PR's merge commit. [d24: "Starts from" now names main b11fae88, the spec at draft 24, with no errata]
- build N-2 [D23-6]: `receive_copy_clipboard_rule`'s "an OS where `arboard` offers no exclusion is a STOP" cannot fire (arboard 3.6.1 has `exclude_from_history` on all three OSes). [D23-6: confirmed: arboard 3.6.1 has `exclude_from_history` on Linux, Windows and macOS (`SetExtLinux`, `SetExtWindows`, `SetExtApple`); `Clipboard::set_text_excluded` uses each; no STOP]
- Status: deferred-minor

## gui-plan-d23-r3-deferred-minors

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` lane D23)
- Owner: GUI plan (create/restore)
- Owning phase: per item, in brackets (the D23 phase each touches, or settled by draft 24)
- Source: plan review r3 of draft 9 (`design/agent-reports/gui-plan-d23-r3-build.md`,
  `gui-plan-d23-r3-tests.md`); not fixed in the re-fold onto draft 24 (record
  `design/agent-reports/gui-plan-d24-refold.md`).
- build M-1 [D23-2]: the `regtest` gate's `cargo tree … -e normal,build,features` excludes dev-dependencies; add a `git grep -n 'test-regtest' -- '*Cargo.toml'` check.
- build M-2 [D23-8]: no commit shape or owner for a signet-walk divergence that earns a change. [D23-8: not the build phase's: the signet walk is the coordinator's with Brian, after this build; still open for the coordinator to settle with the walk report]
- tests M-1 [D23-2]: Node screen Port: a text that is not a number from 1 to 65535 has no decided text or state. [decided by D23-2 STOP 1, PROVISIONAL: `gui-d23-2-provisional-stops`]
- tests M-2 [D23-4]: "Line <n>" and "Entry <n>" after blank lines are dropped: whether `<n>` counts the dropped ones. [D23-4 STOP 2, provisional: `<n>` counts every line and entry shown, empty ones included; no row asserts it] [decided by D23-4 STOP 2, PROVISIONAL (A): `gui-d23-4-provisional-stops`; row `stop_2_numbers_count_empty_values`]
- tests M-3 [D23-3]: §8.3 Tokens after a row is removed: whether later tokens renumber. [decided by D23-3 STOP 6, PROVISIONAL (renumber): `gui-d23-3-provisional-stops`]
- tests M-4 [settled by draft 24 (MD24-9: row R10 has no Retry)]: R10's Retry and the facts.
- tests M-5 [D23-3]: PMD-7i covers `-tr` only; Advanced with `classic` to Guided has no case. [done in D23-3: case in `create_step1_advanced_to_guided`]
- tests M-6 [D23-3]: `create_keys_kept_on_other_step2_change` has no role or kit-letter case. [done in D23-3: role and kit-letter cases added]
- tests M-7 [D23-5]: Wallet unusable's "rename or unload it": unloading does not help (as `ui-spec-d24-r1-node-restore-deferred-minors` M-3). [D23-5: still deferred (advice text, as the spec's M-3)]
- tests M-8 [D23-2]: `reply_r4_http_503` has no case for a 503 with a JSON-RPC error body.
- tests M-9 [D23-7]: `send_amount_field` and `send_fee_field` have no case for surrounding spaces. [D23-7: done: `" 0.29 "` and `" 7 "` accepted]
- tests M-10 [D23-6]: `receive_api_address_request` and `send_change_address` do not destructure `AddressRequest` exhaustively. [D23-6: done for Receive: `receive_api_address_request` destructures `AddressRequest` exhaustively (the recording stand-in in `tests/balance_support`); `send_change_address` is D23-7's] [D23-7: done: `send_change_address` case (a) records through the same exhaustive destructuring stand-in]
- tests M-11 [settled by draft 24 (S1: no check 10)]: no row asserts no `getwalletinfo` before step 6.
- tests M-12 [D23-1]: the seed rule's `ms1` prefix in upper case (`MS1…`) is undecided (secret-handling class).
- tests N-1 [D23-5]: `watch_each_session_current_tip` and `create_step4_mint_twice` test a model restart and mr's determinism; build two models with different scripted tips. [D23-5: done: two models, tips 324,700 and 324,701, the export's `height` asserted, `watch_each_session_current_tip`]
- Status: deferred-minor

## gui-plan-d24-r1-deferred-minors

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` lane D23)
- Owner: GUI plan (create/restore)
- Owning phase: per item, in brackets (the D23 phase each touches, or settled by the r1 fold)
- Source: plan review r1 of draft 10 (`design/agent-reports/gui-plan-d24-r1-tests.md`,
  `gui-plan-d24-r1-build.md`); not fixed in the r1 fold (record
  `design/agent-reports/gui-plan-d24-r1-fold.md`).
- tests M-1 [D23-3, a STOP before GREEN: "Implementer protocol", *Known open points*]: the consent tick while the node is not Synced (disabled with Mint's "waits" text, or the consent recorded); add case (d) to `create_consent_tick_is_a_mint` once decided. [decided by D23-3 STOP 1, PROVISIONAL (the tick takes Mint's gate): `gui-d23-3-provisional-stops`; case (d) is row `stop_1_tick_waits_when_not_synced`]
- tests M-2 [D23-5]: `run_inputs_disabled_per_job` lists Create's Mint but not step 4's consent ticks (D24-E1's list); add them. [D23-5: done: a consent tick offered and asserted per job]
- tests M-3 [D23-2]: `check_2_not_reachable` has no case for the 10-second connect timeout passing (check 2 lists it beside refused and closed).
- tests M-4 [D23-3, D23-4]: where both "not Synced" and "a job runs" apply, §8.3 Gating and §12.1's Check text give two disabled texts and no order. [D23-3 reading: §4.2.1 "While a job runs, every input that starts a job is disabled, with the running job's line beside it" puts the job's line first; built so for Mint and the ticks; D23-4 owns Check's] [D23-4: Check's built the same way, `RestoreModel::check_gate` (the running job's line first, then the not-Synced text); `check_waits_for_synced` asserts the job's line for each kind]
- tests M-5 [D23-6]: `receive_addresses_disagree` has no case for §12.2 item 4's "no value with code 0". [D23-6: done: `receive_addresses_disagree` second case]
- tests M-6 [D23-5]: `elapsed_display_text` has no case for a new run after E6 (Try again, Retry, Check again): the start must be the new run's. [D23-5: done: "Try again" at 1,000 s, its own start]
- tests M-7 [D23-7]: `send_disabled_states` does not assert the elapsed-time lines §12.3 shows under Balance's text. [D23-7: done: every case compares Send's elapsed-time lines with Balance's at 61 s; items 3 and 4 assert "Elapsed: 0 h 01 min"]
- tests M-8 [D23-5]: `run_e02_open_step_during_job_disabled` opens steps 1 and 3 only; E2 lists steps 1 to 4 and two ways (the rail, the flow's Back). [D23-5: done: steps 1 to 4, by the rail and by the flow's Back, each of the seven jobs]
- tests M-9 [D23-4, D23-7, D23-2; secret-handling class]: no row asserts that Restore's, Send's and the Node screen's fields use the seed guard. [D23-4 part done: row `restore_fields_take_seed_rule` added (Card strings, Card digest, a plate and a seat-check entry)] [D23-7 part done: added row `send_fields_take_seed_rule` (Pay to, Amount, Fee rate)]
- tests N-1 [D23-2]: `no_timer_in_node_or_models`' pattern list misses `Condvar::wait_timeout` and `thread::park_timeout` (so does `round_no_call_on_mock_time`'s scan, D23-8). [D23-8: done for `round_no_call_on_mock_time`'s scan: it adds the wider patterns of `gui-plan-d24-r2-deferred-minors` tests M-4, `wait_timeout` and `park_timeout` among them; `no_timer_in_node_or_models` (D23-2) is unchanged]
- build M-1 [settled by the r1 fold (tests I-4): *Known open points* now names the open consent-tick point; the R10/R14 re-Mint example is gone].
- build M-2 [D23-3, the same point as tests M-1]. [decided by D23-3 STOP 1, PROVISIONAL: `gui-d23-3-provisional-stops`]
- build M-3 [settled by ruling MR-3 (erratum D24-E2): `create_remint_failure_keeps_card` cases (e) and (f)].
- build M-4 [D23-2]: "Test seams", *Clocks* fixes `refugium-node`'s wall `Clock` only; say how `mr-gui`'s in-process tests and the xvfb hook get one that agrees with the scripted tip (the fixture tip is 17 days old: check 7 fails under the real clock). [closed: fixed in tests by 561fc24 (D23-2 RED): `mr-gui`'s in-process tests script each tip's `time` as `SystemClock.now()`, the clock check 7 reads (later rows the same: `create_round_behaviour.rs`, `balance_behaviour.rs`); the xvfb hook does the same, 1d8d888 (D23-8, `src/test_hooks.rs`) (D23 minors re-grade, process note 2)]
- build M-5 [D23-6]: no clipboard seam is fixed (`arboard` in the `linux` job has no display); a recording fake in tests, its clear on the Slint testing backend's mock time. [D23-6: done: the clipboard is the round fields' (`round_fields::install`, re-installable by a test), Receive's Copy goes through `RoundBridge.copy-excluded`, the clear is `round_timers::ClipboardClear` on the Slint timer; `receive_copy_clipboard_rule` uses a recording fake and the mock time]
- build N-1 [D23-2]: "Test seams" says the existing tests "run no start-up try"; the binary-launch tests do, and get U1 with no request (harmless; say so).
- Status: deferred-minor

## gui-plan-d24-r2-deferred-minors

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` lane D23)
- Owner: GUI plan (create/restore)
- Owning phase: per item, in brackets (the D23 phase each touches)
- Source: plan review r2 of draft 10, tests slice (`design/agent-reports/gui-plan-d24-r2-tests.md`);
  not fixed in the r2 fold (record `design/agent-reports/gui-plan-d24-r2-fold.md`).
- tests M-1 [D23-3, a STOP before GREEN if the build needs it]: ruling MR-3 does not say when the "This Mint was refused" panel goes (at the next Mint job's start or result, or at a change to steps 1 to 3 that clears the card, which would leave the panel with no card above it); the reviewer's suggested ruling text for Brian: "the refusal panel goes when the next Mint job starts, and when a change to steps 1 to 3 clears the card"; then add a case (g) to `create_remint_failure_keeps_card`. [decided by D23-3 STOP 3, PROVISIONAL (option A, the reviewer's text): `gui-d23-3-provisional-stops`; case (g') is row `stop_3_refused_panel_goes`]
- tests M-2 [D23-3; spec text, frozen at draft 24]: in case (f) of `create_remint_failure_keeps_card`, §4.1.1's code-2 text "… This is a bug in Refugium; nothing was saved." shows under a kept card the holder has saved; read literally it says their kit-notes file was not saved (the wrong action, an extra save, is harmless).
- tests M-3 [D23-3]: erratum D24-E2 covers "code 1, code 2, or a result shown as code 2", and cases (e) and (f) test codes 1 and 2 only; add a case to `create_remint_failure_keeps_card`: a constructed code-0 `Outcome` with `None`, as (f). [done in D23-3: case (g) in `create_remint_failure_keeps_card`]
- tests M-4 [D23-8, D23-2]: the source scan's four patterns miss a `Timer` reached without `Timer::` (a `#[derive(Default)]` struct field of type `Timer`, `let t: Timer = Default::default();`, `use std::thread::{self, sleep}` then `sleep(…)`), and a count-preserving edit inside `child.rs`'s existing `Timer::single_shot` closures; scan `\bTimer\b|TimerMode|sleep\(|park_timeout|wait_timeout|recv_deadline` and recount the base with `scripts/plan-d23-timers.py` (widens `gui-plan-d24-r1-deferred-minors` tests N-1). [D23-8 part done: `round_no_call_on_mock_time` also scans `crates/mr-gui/src/` for the four patterns or `\bTimer\b|TimerMode|sleep\(|park_timeout|wait_timeout|recv_deadline`, at b11fae88's counts by `git grep -c -E` (`child.rs` 6, `launcher.rs` 4; outside `round_timers.rs`); a mutant `use slint::{Timer as …}` that the four patterns miss fails it. Still open: a count-preserving edit inside `child.rs`'s closures, and D23-2's `no_timer_in_node_or_models`]
- tests M-5 [D23-6]: `receive_shown_only_when` does not say whether Receive's own Refresh is enabled while Receive shows Balance's item 8 text ("Press Refresh to read this setup's amounts."); §12.2's two conditions ("the same conditions as Balance's read (Balance showing amounts)") differ there; add a line naming Refresh's state for each of items 1 to 8, or STOP on it. [D23-6: built: Receive's Refresh is enabled only while Balance shows amounts, otherwise disabled with Balance's text (item 8's included); `receive_shown_only_when` asserts it disabled in each of items 1 to 8]
- tests N-1 [D23-5]: `watch_each_session_current_tip` has no value a wrong build fails (empty Catches); give the new session's Check tip read a `height` other than the first session's (for example 324,701 against 324,700) and assert the export's `height`. [D23-5: done: 324,701 against 324,700]
- Status: deferred-minor

## gui-electrum-backend-option

- Tier: spec and plan (this repo, `design/SPEC_ui_refugium_wallet.md`, a later round)
- Owner: GUI plan
- Owning phase: a later GUI round
- Ask: an OPTIONAL electrum/electrs backend (for example via BDK) for holders who run
  one, so restore needs no Core import or rescan; Core-only stays the default. Not
  required this round: its install burden, the non-pruned node and index it needs, and
  Send would need Refugium's own coin selection and fees (Brian 2026-10-19).
- Status: open

## ui-spec-d24-r1-node-restore-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 24)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, the D23 phase tagged `[→ D23-n]` or `[d24 → D23-n]` (re-owned by
  the GUI plan re-fold onto draft 24, 2026-10-19; plan lane D23, table "D23 follow-up
  reconciliation"); still deferred
- Source: review r1 of draft 24, slice node-restore
  (`design/agent-reports/ui-spec-d24-r1-node-restore.md`); not fixed in the r1 fold
  (record `design/agent-reports/ui-spec-d24-r1-fold.md`).
- M-1 [d24 → D23-2]: U5 + "Press Retry when Bitcoin Core is running": Core is running and refuses the cookie (cookie of another datadir, or a Port that does not match), so Retry cannot help.
- M-2 [d24 → D23-2]: U1 tells a holder whose cookie exists but cannot be read (permissions: Core runs as another OS user, cookie owner-only) that Core "writes it when it starts".
- M-3 [pre-existing]: Wallet unusable's "rename or unload it": unloading does not help, because item 3 reloads N from `listwalletdir`; the text also names no next step (press Check, then "Watch this setup"). [→ D23-5] [D23-5: still deferred (advice text; spec frozen)]
- M-4 [pre-existing, now contradicted]: §4.2 "Import and rescan show progress" and "rescan in progress (with progress)" contradict MD24-2's ruling, and "Where this differs from plan A1" does not list it. [→ D23-5] [D23-5: still deferred (v1 text; §4.2.1 and MD24-2 bind this round: no percentage is shown)]
- M-5 [d24 → D23-5]: after E18 or E25 clears the results, E3 has step 6 show "the latest run's state", which can be Watching with Continue, while §12.2 shows the check-again text; say step 6 shows "Watch this setup", disabled, as E1. [D23-5: still deferred (spec text); built as the item says: with no step 6 results, step 6 shows "Watch this setup", disabled (with the node state's text while it is not Synced), `run_e18_node_not_reachable`, `run_e25_connect`]
- M-6 [d24 → D23-2]: R3/U6 says "it has restarted" also when another client unloaded N (text only).
- M-7 [d24 → D23-5]: the journey row "closes Refugium during the import or the rescan" is class "warning", but no warning at close is decided. [D23-5: still deferred (no warning built; the next session rescans by itself, item 5a)]
- M-8 [d24 → D23-5]: the elapsed display's "monotonic clock" may stop while the system is suspended (Linux `CLOCK_MONOTONIC`), so it under-reports; name a boot-time clock, or accept this. [D23-5: still deferred (built on `std::time::Instant`; the display may under-report across a suspend; no Core effect)]
- N-1 [d24 → D23-2]: §4.2.1 cites §4.2 "Amounts and dates are never invented"; that sentence is in §10.2.
- N-2 [pre-existing]: check 6's `headers` equals `blocks` can fail for a moment while a new block arrives; Retry fixes it (the r1 fold's row R14 applies check 6 at each job too: the job's own button fixes it there). [→ D23-2]
- The report's two ungraded design concerns (an idle Connect clears "scanned" and the next run rescans the whole chain without warning; a Core call that never returns holds the only job slot) are recorded there, not graded.

## ui-spec-d24-r1-create-balance-send-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 24)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, the D23 phase tagged `[→ D23-n]` or `[d24 → D23-n]` (re-owned by
  the GUI plan re-fold onto draft 24, 2026-10-19; plan lane D23, table "D23 follow-up
  reconciliation"); still deferred
- Source: review r1 of draft 24, slice create-balance-send
  (`design/agent-reports/ui-spec-d24-r1-create-balance-send.md`); not fixed in the r1
  fold (record `design/agent-reports/ui-spec-d24-r1-fold.md`).
- M-1 [d24 → D23-7]: §12.3 From shows the confirmed sums of Balance's latest read with no read time; add "Confirmed sums as Bitcoin Core gave them at <hh:mm> (Balance). Build reads them again." [D23-7: still deferred (spec text frozen at draft 24; built as written: the label and confirmed sum only)]
- M-2 [d24 → D23-6]: §12.2 "Read from Bitcoin Core at <hh:mm>": no date, and under S1 a session can span days; show "<yyyy-mm-dd> <hh:mm>" when the read was not today. [D23-6: still deferred (spec text frozen at draft 24; built as written: `<hh:mm>` of this computer's local time)]
- M-3 [d24 → D23-3]: §8.3 "The path for each seat": a Retry that gives Synced while step 3 is open leaves "shows once your node is synced (Node: Synced)"; add "and when the node state becomes Synced while step 3 is open". [built by the D23-3 whole-diff r1 fold (I-3, BOUND by §8.3 Gating "step 3's path line … also waits for a Synced node"; `design/agent-reports/gui-d23-3-r1-fold.md`): row `fold_r1_i3_path_line_once_synced`; the spec sentence is still to add]
- M-4 [pre-existing]: Mint's `getblockchaininfo` reply is not checked against check 6 or 7. Settled by the r1 fold's I-1 fix (§4.2.1 "The node at each job's start", rows R14 and E34: Mint's tip read now passes checks 5 to 7), not as a Minor fix; the next review confirms. [settled by draft 24 (review r1 I-1: rows R14 and E34)]
- M-5 [d24 → D23-3]: §8.3 "Consents at step 4": "the tick re-runs `api::create`" does not say whether the tick is a Mint job or a bare call at the last Mint's tip; say "the tick runs a Mint (§4.2.1) with the field set". [settled by MR-1 (plan fold of the Mint rulings; its sha is in `design/agent-reports/gui-plan-d24-mint-rulings.md`): erratum D24-E1; `create_consent_tick_is_a_mint`]
- M-6 [d24 → D23-7]: §12.3 Build: with "Send everything", the "sum to less than Amount" check cannot fire; with no confirmed output for From, Core gets `inputs` [] and refuses (R9); add "With 'Send everything' and no such output, Build ends with From's text 'No member has confirmed funds yet.'" [D23-7: still deferred; built as written (`inputs` [] goes to Core, which refuses: Not built; fails closed)]
- M-7 [pre-existing]: §12.3 Pay to has no trim rule, so a pasted trailing space or newline gets "Bitcoin Core does not accept this as a signet address."; say "with leading and trailing spaces removed". [→ D23-7: PMD-7s decides it (`send_payto_trim`)] [D23-7: built (PMD-7s, `send_payto_trim`); spec text still to add]
- M-8 [d24 → D23-7]: §12.3/§12.1: only E18 says an unsaved PSBT is dropped; when E1 or E25 stops Balance showing amounts, whether Review and Save stay is undecided; add "rows E1 and E25". [D23-7: STOP 1 (`design/agent-reports/gui-d23-7-stop-1.md`), built provisionally with option A: a Build's result is shown only while the Watching it was built under stands] [decided by D23-7 STOP 1: (a) E1, E8, E25 and a new run BOUND (drop), (b) and (c) PROVISIONAL: `gui-d23-7-provisional-stops`; rows `stop_1_*`]
- M-9 [pre-existing]: §12.3 From: an open-row member's "… any time (open: not for receiving)" is greyed with the false "No path of this member spends at any time" (fails closed). [→ D23-7] [D23-7: still deferred; built as written (greyed with the any-time text; `send_from_no_anytime_greyed` has the open-row case)]
- N-1: §12.2 Receive: "under the same conditions as Balance's read (Balance showing amounts)": those two differ; say "only while Balance shows amounts". [→ D23-6] [D23-6: built as "only while Balance shows amounts" (`receive_shown_only_when`'s item 8 case needs it: no Receive read call there); still deferred as spec text]
- N-2: §12.2 item 1: name Node error's text (and Not connected) too. [→ D23-6] [D23-6: built as written: item 1 shows the node state's text, Node error's included; Not connected has no text and no kept results, so item 2 shows; still deferred as spec text]
- N-3: §12.2 `getbalances` check: the difference can be negative; say it is shown with a minus sign. [→ D23-6] [D23-6: built with a minus sign (`balance_getbalances_line`); still deferred as spec text]
- N-4: §12.1 E24 for a Mint when a card is already Minted: "R10's text in place of the job's result" against §8.3's "only a change to steps 1 to 3 clears it"; say the earlier card stays (the r1 fold's row E34 refers to E24, so the same applies to it). [→ D23-3] [settled by MR-2 (plan fold of the Mint rulings; its sha is in `design/agent-reports/gui-plan-d24-mint-rulings.md`): no spec text affected; `create_remint_failure_keeps_card`]
- The report's ungraded design concern (change from any member goes to member (0, 0)'s change chain, *pending* MD23-15) is recorded there, not graded. [across refuges: settled by design/FIX_xr_send_change_refuge.md (xhigh review s10 C-1; Brian 2026-11-11: change stays in the From member's refuge, at member (0, 0) of its own shape); within one refuge (a member of another epoch or slot): still open]

## ui-spec-d24-r2-node-restore-deferred-minors

- Tier: spec (this repo, `design/SPEC_ui_refugium_wallet.md` draft 24)
- Owner: thread "GUI UI spec (create/restore)"
- Status: deferred-minor
- Owning phase: per item, the D23 phase tagged `[→ D23-n]` or `[d24 → D23-n]` (re-owned by
  the GUI plan re-fold onto draft 24, 2026-10-19; plan lane D23, table "D23 follow-up
  reconciliation"); still deferred
- Source: review r2 of draft 24, slice node-restore
  (`design/agent-reports/ui-spec-d24-r2-node-restore.md`); not fixed (0C/0I, PR #22 merges).
- M-1 [pre-existing] At a Connect, a call after check 2 that gets no HTTP reply (Core stops between two of the Connect's calls) is "any other failure" (L612), so the state is Node error. But Node error's text template has a slot only for an HTTP status or an RPC error. Conditions: Core stops within the milliseconds between two calls of one Connect. It fails closed, with Retry. [→ D23-2] [decided by D23-2 STOP 2, BOUND: U2 or U3 on any call of the Connect, `design/agent-reports/gui-d23-2-stops-decided.md`; `stop_2_later_call_no_reply_is_check_2`]
- M-2 [pre-existing] HTTP 503 "Work queue depth exceeded" (`src/httpserver.cpp` v31.1 L255-257) is classed as U3, "Bitcoin Core is shutting down". After a Connect it is R4, so E18 clears "scanned" and the next run rescans the whole chain. Conditions: another RPC client queues 100 or more requests, during one of Refugium's calls. It fails closed. [→ D23-2]
- M-3 [r1-fold] After R14 the node state stays Synced, so the status bar reads "Synced" beside a job's "Your node is still syncing …" or tip-old text. This is text only. [→ D23-2]
- M-4 [r1-fold] "The session tip is the latest tip a job read" (L771) does not say whether a `getblockchaininfo` that failed R14 updates it, or whether a Balance read's does. The read is not listed as "the tip". Only Create step 3's path line uses the session tip, and that line does not depend on the tip (MD24-8), so this fails closed. [→ D23-2]
- M-5 [pre-existing; the r1 fold extended it to R14] L662 says that in none of the states of R8 to R10 and R12 to R14 is "any amount shown". But after R9, R10 or R14 on a Receive read or a Build, Balance's earlier read still shows its amounts, and Send's From list still shows its sums (§12.2, §12.3). Say "in place of that job's result" for R9, R10 and R14. [→ D23-6] [D23-6: built: a Receive read ended by row R10 or R14 replaces only Receive's address (`ReceiveState::ReadFailed`); Balance keeps its latest read's amounts; still deferred as spec text]
- M-6 [r1-fold] Balance's line "Read from Bitcoin Core at <hh:mm>, block <blocks>" (L3790) has no date. Conditions: Refugium is left open for more than a day, and the holder reads the time as today's and ignores the block number. [→ D23-6] [D23-6: still deferred (as create-balance-send M-2)]
- M-7 [d24; the r1 fold extended it to R14] Mint pressed again on a Minted card, followed by R10 or R14, puts the error "in place of that job's result" (E24, E34). The spec does not decide whether the earlier, unsaved Minted card stays: §8.3's "stays on screen through every node state change" names neither row. A deterministic re-mint recovers the card. Conditions: re-pressing Mint after Minted, and the node falling behind in between. [→ D23-3] [settled by MR-2 (plan fold of the Mint rulings; its sha is in `design/agent-reports/gui-plan-d24-mint-rulings.md`): no spec text affected; `create_remint_failure_keeps_card`]
- N-1 [r1-fold] The signet-challenge line comes "from the latest Connect's `getblockchaininfo` reply once that Connect has passed check 5". What the Node screen shows when the latest Connect did not pass check 5 is not stated (blank is implied). [→ D23-2]

## gui-plan-d24-r3-tests-i1-owed-to-build

- Tier: plan (this repo, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` lane D23, draft 10)
- Owner: GUI build implementer
- Status: closed (D23-6: RED 2b9fa2b writes `receive_shown_only_when` to the report's fix
  text, each of items 1 to 8 from Address ready by the events it lists; GREEN 46e9c30 passes
  it. The plan cell's text and `scripts/plan-d23-mutants.py`'s `recv_gate` are plan tooling,
  not changed by the build.)
- Owning phase: D23-6 (its RED commit)
- Source: plan review r3 (LAST round), `design/agent-reports/gui-plan-d24-r3-tests.md` I-1.
  Per Brian 2026-10-19, an r3 Important is fixed by the build implementer in that phase's
  RED commit, not by another plan round.
- I-1 [refold]: `receive_shown_only_when` (D23-6) never starts with an address on screen;
  apply the report's fix text exactly (start each of items 1 to 8 from Address ready by the
  events the report lists; give `recv_gate` a held-address input). Closed by the D23-6 GREEN commit.

## gui-plan-d24-r3-deferred-minors

- Tier: plan (lane D23, draft 10)
- Status: deferred-minor
- Owning phase: the D23 phase each row belongs to (M-1 D23-7, M-2 D23-3, N-1 D23-8)
- Source: plan review r3, `design/agent-reports/gui-plan-d24-r3-tests.md`; not fixed.
- M-1 [refold] `send_disabled_states` has no case that starts with Send enabled (From chosen). A Send whose enabled state is worked out once, when the screen first opens, passes every listed case. `send_node_not_reachable_drops_unsaved` covers item 1 only. Likelihood test: (1) Build's own calls still pass row R14 and, with the kept results gone, Build ends at its reads or Core refuses. That is not quite fail-closed, but it gives no wrong PSBT. (2) No printed command fails. (3) Conditions: a build that does not re-bind Send's enabled state to the model, and the holder going from Send to Restore and back without a re-open re-evaluating it. Fix: give the row the same Before as I-1 ("from Send open and enabled, From chosen") for the events I-1 lists. [D23-7: done: every case of `send_disabled_states` starts from Send enabled with From chosen]
- M-2 [refold] §8.3 consents: unticking a ticked consent on a Minted card is undecided. So is going from Advanced to Guided on a `wsh` preset, where PMD-7i drops the ticks with no step 1 change. Either the card clears (a change, §8.3 Gating "Any change after Minted"), or it stays ("only a change to steps 1 to 3 clears it"), or the untick runs a Mint (D24-E1 names only the tick). No row asserts any of these. No wrong card: the kept card is what mr minted under a consent the holder gave, and its kit notes print mr's same-seed text. Conditions: Advanced; a setup that needs a consent (one seed on two seats); and an untick after Minted followed by a Save. Owner D23-3: a STOP if the build meets it. [decided by D23-3 STOP 2, PROVISIONAL (option B: the card clears): `gui-d23-3-provisional-stops`]
- N-1 [fold] `round_no_call_on_mock_time` advances 61 minutes, so a timer with a longer period (a 2-hour re-check, say) fires in no case. Neither does a Slint `changed` callback on an `animate`d property, which is not a `Timer {` element. Neither form is a plausible reading of draft 23 or 24. The FOLLOWUPS M-4 family holds the rest of the scan's blind spots. [D23-8: still deferred: built as the row says (61 minutes)]

## gui-d23-0-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-0)
- Status: deferred-minor
- Owning phase: M-1 D23-1 (closed), N-1 ownerless (any later pin that removes `crates/mr-cli/src/create.rs`)
- Source: whole-diff review, `design/agent-reports/whole-diff-gui-d23-0.md`; not fixed.
- M-1 [plan] Row `api_runs_on_stack_bytes_worker` says "the helper the GUI will use is the one under test", which D23-0 cannot meet (the GUI worker is D23-1's `mr_call_uses_stack_bytes`). D23-0 tests its own `STACK_BYTES` helper; D23-1 owns the GUI worker. Closed by D23-1's GREEN: `mr_call_uses_stack_bytes` (`crates/mr-gui/tests/worker.rs`) runs on `mr_gui::worker::mr_call`, the one helper every screen's `api` call uses, and checks its thread's stack is `STACK_BYTES` (the OS's report on Linux, and a 48 MiB frame probe on every OS).
- N-1 [build] `wizard_texts.rs`'s `mr_checkout` still asserts `crates/mr-cli/src/create.rs` exists though no test reads it; its message would mislead if a later pin removes the file.

## gui-d23-1-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-1)
- Status: deferred-minor
- Owning phase: M-1 the phase that first calls `round_fields::install` (D23-2 or D23-3); M-4 D23-8 (per-screen checks); M-2, M-3 (secret-handling class), N-1, N-2 ownerless
- Source: whole-diff review, `design/agent-reports/whole-diff-gui-d23-1.md` (full text there); not fixed.
- M-1 [build] `RoundBridge.guard`'s uninstalled default passes seed words through; make it fail closed or install in `shell::install`, with a seed-rule assertion on a real round field. Closed by D23-2's GREEN 2 (8c98f08): both. `FieldEdit` is `accepted` (default false: with no guard a field refuses and clears), `shell::install` installs the guard with the system clipboard, and the added row `node_fields_take_seed_rule` (`crates/mr-gui/tests/node_screen.rs`) asserts the rule on the Node screen's Cookie file and Port fields.
- M-2 [build] Seed rule misses numbered-list and comma-separated seed layouts (secret-handling class).
- M-3 [build] `ms1` matched only at a token's start (`@0=ms1…`, `"ms1…"` pass; secret-handling class).
- M-4 [plan] No row asserts `MrPanel`'s amber failure lines, warning icon or per-line selectability at the widget. [closed: D23-8 added row `mr_panel_widget_lines` (`crates/mr-gui/tests/round_screens.rs`): the `mr: ` line at the panel's top as an amber notice with its icon, the warning icon on the `warning: ` line only, each line read-only selectable text]
- N-1 [build] `RoundPartsWindow` test window ships in the binary.
- N-2 [build] `legend` uses `contains`, so `--keys-file` would show the `--keys` line (unreachable this round).

## gui-d23-2-provisional-stops

- Tier: build (lane D23, phase D23-2)
- Owner: Brian (ratify or switch)
- Status: closed (Brian 2026-10-20: STOP 1, 3a, 3b and 3c ratified as built; no code change)
- Owning phase: D23-2 (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/gui-d23-2-stops-decided.md`, deciding
  `gui-d23-2-stop-1.md` and `gui-d23-2-stop-3.md` (STOP 2 was BOUND by the spec
  and is not listed). Decided by the coordinator's decision agent under the D23
  autonomy, not by Brian.
- STOP 1 (Port): accepted when the text, spaces removed at both ends, is digits only and from 1 to 65535; otherwise "Port: from 1 to 65535." under the field (§12.3 Fee rate's form), Connect and every Retry disabled, no call, state unchanged. Alternative: no text, or other words. Switch: `refugium_node::node::PORT_REFUSAL` (the words) or `Node::port_refusal` returning `None` (no text); rows `stop_1_port_accepts_1_to_65535`, `stop_1_node_screen_port_refusal`. **ratified by Brian 2026-10-20**.
- STOP 3a (text forms): the HTTP status as `HTTP 500`; an RPC error as its code, a space, its message (`-5 Invalid Bitcoin address`). Alternative: A2 `HTTP 500 Internal Server Error` and `error -5: …`, or A3 `500` and `-5: …`. Switch: `refugium_node::reply::http_status_text` and `error_detail`; rows `stop_3_node_error_detail_form`, `stop_3_reply_detail_forms`. **ratified by Brian 2026-10-20**.
- STOP 3b (check 9's join): a line break between mr's line and "Refugium needs an unpruned node.". Alternative: one space. Switch: `refugium_node::checks::PRUNED_TEXT`'s `\n`; rows `check_9_pruned`, `node_screen_state_text_and_retry` (the check 9 case). **ratified by Brian 2026-10-20**.
- STOP 3c (a null-`error` result missing a field a check reads, or of another type): as a body that is not a JSON-RPC reply at HTTP 200 (Node error at a Connect, R10 on a job's tip read). Alternative: a state or text of its own. Switch: the two `let … else` arms in `refugium_node::checks::connect` and the `chain_info` `None` arm in `reply::classify`; rows `stop_3_result_missing_field_is_http_200`, `stop_3_reply_detail_forms`. **ratified by Brian 2026-10-20**.

## gui-d23-3-provisional-stops

- Tier: build (lane D23, phase D23-3)
- Owner: Brian (ratify or switch)
- Status: closed (Brian 2026-10-20: STOP 1, 3, 7b-d and 8 ratified as built; STOP 2 and STOP 6 switched by fix PR `fix/d23-rulings`, GREEN 50fec84079f613460126af44545ba365262ea97e, spec errata D24-E3 and D24-E4)
- Owning phase: D23-3 (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/gui-d23-3-stops-decided.md`, deciding
  `gui-d23-3-stop-1.md` to `-stop-8.md` (STOP 4, STOP 5 and STOP 7a were
  BOUND by the spec and the plan's rows and are not listed). Decided by the
  coordinator's decision agent under the D23 autonomy, not by Brian.
- STOP 1 (consent tick while the node is not Synced): the tick takes Mint's gate, disabled with "Mint waits for a key record for every seat and a synced node (Node: <state>)."; no consent recorded, no call. Alternative: B, record the consent with no job. Switch: `CreateModel::begin_consent` (tick before the gate; no job when only the node state refuses) and `consent_offers`' gate; row `stop_1_tick_waits_when_not_synced`. **ratified by Brian 2026-10-20**.
- STOP 2 (untick, or Advanced to Guided dropping a ticked consent, on a Minted card): a change after Minted: the card and any refusal panel clear, step 5 closes, key fields kept. Alternative: A, the card stays (the consent changes only); or C, the untick runs a Mint job. Switch: the `changed(false)` calls in `CreateModel::untick_consent` and `set_level`; row `stop_2_untick_clears_card`. **Switched by Brian 2026-10-20** to A′ (reason: minimise user effort; stray clicks happen): the untick, or Advanced to Guided dropping a ticked consent, keeps the card, step 5 and the key fields; Save is disabled with "Tick the consent again to save this card." while any consent the card was minted under is unticked; the re-tick restores Save with no Mint job. GREEN 50fec84079f613460126af44545ba365262ea97e; row `stop_2_untick_keeps_card_save_waits` (replaces `stop_2_untick_clears_card`) and `stop_2_save_waits_on_screen`; spec erratum D24-E3.
- STOP 3 ("This Mint was refused" panel): goes when the next Mint job starts, and when the card clears. Alternative: B, at the next Mint's end; or C, only when the card clears. Switch: the `self.refused = None` in `CreateModel::begin_mint` (B: move it to `finish_mint`; C: drop it); row `stop_3_refused_panel_goes`. **ratified by Brian 2026-10-20**.
- STOP 6 (tokens after a row is removed): renumber among the rows there now (heir2 becomes heir1). Alternative: B, keep each row's number (gaps). Switch: `CreateModel::token` (store the number on the row when `set_role` first gives the role); row `stop_6_tokens_renumber`. **Switched by Brian 2026-10-20** to B with the lowest free number reused: a row's number is fixed when `set_role` gives it the role, removing a row renumbers no other, a newly roled row takes the lowest free number for that role. GREEN 50fec84079f613460126af44545ba365262ea97e; row `stop_6_tokens_keep_numbers` (replaces `stop_6_tokens_renumber`); spec erratum D24-E4.
- STOP 7b-d (save dialog texts): field label "Save to"; replace question "A file already exists at <path>. Replace it?" with "Replace"; failed write "Refugium could not write <path>: <the OS error>." under the field, dialog kept open, not counted as saved. Alternative: other words. Switch: `SAVE_FIELD_LABEL`, `REPLACE_LABEL`, `replace_question`, `save_failed` in `refugium_view::create::texts` and the literal "Replace" in `create.slint`; row `stop_7_save_dialog_texts`. **ratified by Brian 2026-10-20**.
- STOP 8 (a change to steps 1 to 3 while a Mint runs): every step 1 to 3 input disabled while a Mint job runs, with "Refugium is minting the card."; enabled during any other job. A Mint whose inputs changed while it ran still shows no result (defence). Alternative: A, inputs stay enabled and such a Mint's result is dropped; B (shows a card that does not match the inputs) is excluded. Switch: `CreateModel::inputs_gate` (always on for A) and `CreateBridge.inputs-enabled`; rows `stop_8_inputs_gate_during_mint`, `stop_8_inputs_disabled_during_mint`. **ratified by Brian 2026-10-20**.
- Not provisional, for the spec thread: STOP 5 is BOUND by §4.1.1's legend rule, but §8.3's code 1 example and its journey row still say the wrong-path refusal shows "with the `--keys` legend", which mr's text at 94757414 and 922027fe does not produce. Filed as `gui-d23-3-stop-5-spec-text`.

## gui-d23-4-provisional-stops

- Tier: build (lane D23, phase D23-4)
- Owner: Brian (ratify or switch)
- Status: closed (Brian 2026-10-21 ratification batch: STOP 2 and STOP 3(i) ratified as built, items 27 and 28; STOP 3(ii) changed to option B, item 29, closed by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`, spec erratum D24-E11)
- Owning phase: D23-4 (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/gui-d23-4-stops-decided.md`, deciding
  `gui-d23-4-stop-1.md` to `-stop-3.md` (STOP 1 is BOUND by §12.1's step 5
  table and is not listed; its spec text is `gui-d23-4-stop-1-spec-text`).
  Decided by the coordinator's decision agent under the D23 autonomy, not by
  Brian.
- STOP 2 (`<n>` in "Line <n>" / "Entry <n>" after a dropped empty value): `<n>` counts every line of Card strings and every Plate entry shown, blank lines and empty entries included (1 first). Alternative: B, count only the non-empty values. Switch: number the filtered values in `RestoreModel::card_lines` and in `RestoreModel::plate_refusal` / `plate_values`' `plate_check` calls; row `stop_2_numbers_count_empty_values`. **ratified by Brian 2026-10-21 ratification batch (item 27)**.
- STOP 3(i) (what "not kept" keeps): a refused card line stays in the field as typed, its refusal under it, and gives no request value. Alternative: B, remove the refused lines when Check or step 2's Continue is pressed. Switch: clear them in `RestoreModel::begin_check` (and the step 2 Continue handler in `ui/round/restore.slint` / `RestoreBridge`); row `stop_3_refused_line_stays_typed`. **ratified by Brian 2026-10-21 ratification batch (item 28)**.
- STOP 3(ii) (Check while a value is refused or no card line is given): Check disabled, beside it the first refusal's text (card lines, digest, plate entries, seat checks), and no text when only the card is missing; nothing sent. Alternative: B, a text of the spec thread's for both cases (e.g. for the missing card); or C, run with the refused values left out. Switch: B, give `RestoreModel::check_gate`'s `None` arm a reason; C, drop the `first_refusal` test in `RestoreModel::inputs`; row `stop_3_check_disabled_while_refused`. **Switched by Brian 2026-10-21 ratification batch (item 29) to B**: with no card line, Check is disabled with "Check waits for the card: type or paste its strings at step 2." (`CHECK_WAITS_CARD`); a refused value keeps the first refusal's text. Closed by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`; rows `stop_3_check_disabled_while_refused` (updated), `ratify_item_29_check_waits_for_card` (crates/mr-gui/tests/restore_behaviour.rs); spec erratum D24-E11.

## gui-d23-6-provisional-stops

- Tier: build (lane D23, phase D23-6)
- Owner: Brian (ratify or switch)
- Status: closed (Brian 2026-10-21 ratification batch: STOP 2 ratified as built, item 30; no code change)
- Owning phase: D23-6 (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/gui-d23-6-stops-decided.md`, deciding
  `gui-d23-6-stop-1.md` and `gui-d23-6-stop-2.md` (STOP 1 is BOUND by §12.2
  item 4 and Address ready and is not listed; its spec text is
  `gui-d23-6-stop-1-spec-text`). Decided by the coordinator's decision agent
  under the D23 autonomy, not by Brian.
- STOP 2 (Receive's earlier address once Balance shows amounts again after a new run reached Watching): an address is shown only when its Receive read was made after the latest run reached Watching (the read's watch stamp equals the current one); until then Receive shows no address, and opening Receive or its Refresh reads again. Alternative: B, the earlier address comes back as soon as Balance shows amounts again, until the next Receive read. Switch: drop the `.filter(|r| Some(r.stamp) == stamp)` on `self.recv` in `refugium_view::balance::BalanceModel::receive`; row `stop_2_address_not_kept_across_runs` (crates/refugium-view/tests/receive.rs) then expects Address ready with the earlier address before the new read. **ratified by Brian 2026-10-21 ratification batch (item 30)**.

## gui-d23-7-provisional-stops

- Tier: build (lane D23, phase D23-7)
- Owner: Brian (ratify or switch)
- Status: closed (Brian 2026-10-21 ratification batch: STOP 1 (b), STOP 1 (c) and STOP 2 ratified as built, items 31 to 33; no code change)
- Owning phase: D23-7 (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/gui-d23-7-stops-decided.md`, deciding
  `gui-d23-7-stop-1.md` and `gui-d23-7-stop-2.md` (STOP 1 (a) is BOUND by
  §12.2 "Reads" with §12.3 Save and is not listed). Decided by the
  coordinator's decision agent under the D23 autonomy, not by Brian. Rows in
  `crates/refugium-view/tests/send.rs`.
- STOP 1 (b) (a Balance Refresh ending at item 6 or 7 under the same Watching): the Review and Save are hidden while Send is disabled and shown again after a good Refresh, unless a Balance read that ended after the Build does not list every output the PSBT spends with 1 or more confirmations (Brian 2026-11-11; architect xr-send-stale-review-s1; rows `stop_1_refresh_from_member_gone_drops_review` and `stop_1_refresh_fewer_outputs_drops_review`); nothing is dropped. Alternative: B, drop the PSBT whenever Send is disabled. Switch: clear `result` in `refugium_view::send::SendModel` when its gate is off (a `&mut` step from the bridge); row `stop_1_balance_refresh_hides_then_restores` then expects no Review after the good Refresh. **ratified by Brian 2026-10-21 ratification batch (item 31)**.
- STOP 1 (c) ("Build PSBT" pressed again, no field change, ending without a PSBT): rows R10 and R14 (§12.1 E24, E34) and a result the Build cannot use keep the earlier Review and Save under the same Watching, with that row's text beside them until the next Build starts (ruling MR-2's reading; D23-3 STOP 3); R9 (Not built), a change-step state, `isvalid` false and the sum check replace the Review (each says the PSBT's basis changed); E18 drops it (bound). Alternative: A (the implementer's stand-in), every ending replaces the Review; or C, every ending but E18 keeps it. Switch: A, remove the two `keep_beside` calls in `SendModel::finish_build` and invert `stop_1_rebuild_reply_keeps_review`; C, route every non-E18 arm through `keep_beside` and invert `stop_1_rebuild_state_drops_review`. **ratified by Brian 2026-10-21 ratification batch (item 32)**.
- STOP 2 (the Review's line forms): in §12.3's order, `<address>: <amount> sBTC` per output in the PSBT's order, the change as `<address>: <amount> sBTC (Change, back to this setup)`, then `Fee: <amount> sBTC`, `Inputs: <count>, <sum> sBTC`, the fee warning when it applies, and the "Not signed. …" text last. Alternative: B, a two-column table; or other words from the spec thread. Switch: `output_line`, `fee_line`, `inputs_line` in `refugium_view::send::texts` (and `review_of`'s order); row `stop_2_review_line_forms`. **ratified by Brian 2026-10-21 ratification batch (item 33)**.

## gui-d23-8-provisional-stops

- Tier: build (lane D23, phase D23-8)
- Owner: Brian (ratify or switch)
- Status: closed (Brian 2026-10-21: STOP 1 (a) and (c) ratified as built; no code change)
- Owning phase: D23-8 (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/gui-d23-8-stops-decided.md`, deciding
  `gui-d23-8-stop-1.md` (STOP 1 (b), Retry on Balance, Receive and Send in
  Node not reachable, is BOUND by §4.2.1 "with 'Retry'" and is not listed).
  Decided by the coordinator's decision agent under the D23 autonomy, not by
  Brian. Rows in `crates/mr-gui/tests/round_screens.rs`.
- STOP 1 (a) (what opens the Node screen from a screen that needs the node): a "Connect to your node" button (the start screen's label) on Create step 3 (under the path line's waiting text), Create step 4 (under Mint's text), Balance, Receive and Send (under the text in place of the amounts, address or fields), shown in every state but Synced (Not connected included), hidden while Synced; it opens the Node screen, makes no call and discards nothing (Create keeps its step and key fields). Alternative: B, the status bar's node state as a button on every round screen in every state. Switch: drop `NodeOpener` / `NodeActions`' opener from `ui/round/create.slint`, `balance.slint`, `send.slint` and make the `Footer`'s state a button in `ui/shell.slint`; rows `round_entry_points` (finds the opener whatever its name), `stop_1_node_opener_only_while_not_synced`. **ratified by Brian 2026-10-21**.
- STOP 1 (c) (Retry beside the other node states' texts on Balance, Receive and Send): shown in every state that shows Retry on the Node screen (`NodeState::shows_retry`: all but Synced and Not connected), with (b)'s behaviour (a Connect; disabled with `NodeBridge.can-connect`). Alternative: Retry only in Node not reachable, the other states' "press Retry" reached through the Node screen. Switch: `if NodeBridge.state-name == "Node not reachable"` on `NodeActions`' Retry in `ui/round/node.slint`; row `stop_1_retry_beside_check_state_text` then expects no Retry. **ratified by Brian 2026-10-21**.
- Fold STOP 1 (r1 I-1 fold, `design/agent-reports/gui-d23-8-fold-stop-1.md`: the status bar's text and Retry in the Retry states other than Node not reachable): **ruled B by Brian 2026-10-21** (the state's own text tells the holder how to fix it). The status bar shows the state's text and Retry whenever `NodeState::shows_retry` holds (`if root.round && NodeBridge.show-retry` in `ui/shell.slint` `Footer`); `NodeBridge.not-reachable` dropped. Rows `fold_i1_status_bar_not_reachable_text_and_retry`, `fold_i1_status_bar_every_retry_state_text_and_retry`. The spec text is `gui-d23-8-fold-stop-1-spec-text`.

## gui-d23-2-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-2)
- Status: deferred-minor
- Owning phase: M-3 D23-3; M-5 ratified as built (Brian 2026-10-21 ratification batch, item 35); M-2, M-4, N-1..N-3 ownerless; M-1 closed
- Source: whole-diff review, `design/agent-reports/whole-diff-gui-d23-2.md` (full text there); not fixed.
- M-1 [build] `http.rs` `read_reply` sizes the body from Content-Length / chunk size with no cap; `n + 2` unchecked (security plugin flag, graded Minor). **Closed** 2026-10-20 by the GREEN commit on `fix/http-body-cap` ("fix(GREEN): cap Core reply body size"): `http::MAX_BODY` (64 MiB), over-cap or overflowing lengths give `Failure::Http { status }`; rows `reply_*` in `crates/refugium-node/tests/transport.rs`.
- M-2 [plan] `connect_timeout_is_10s` does not pin that the configured timeout is the one used.
- M-3 [build] The Node screen gates its fields and job line on a Connect only; other jobs (D23-3 on) need the same gate. [closed by D23-3's GREEN screens: `NodeBridge.job-running`; row added `node_screen_gated_during_mint` (crates/mr-gui/tests/create_round_behaviour.rs)]
- M-4 [build] Check 4's text names Core before 22.0 wrongly ("Core 21.1" for 0.21.1).
- M-5 [build] STOP 2's BOUND reading is weaker for a non-JSON 503 reply; Brian should see it with the provisional stops. **ratified as built by Brian 2026-10-21 ratification batch (item 35)**: a non-JSON HTTP 503 stays named "shutting down".
- N-1 [build, metrics], N-2 [build] (cleared Cookie file field holds ""), N-3 [plan] (`reply_r14_tip_check` wording): see the report.

## fix-http-cap-whole-diff-deferred-minors

- Tier: build (fix PR #27)
- Status: deferred-minor
- Owning phase: N-1 ownerless; M-1 closed (Brian 2026-10-20: fix it)
- Source: whole-diff review, `design/agent-reports/whole-diff-fix-http-cap.md`; N-1 not fixed.
- M-1 `http.rs` `read_reply`: status-line, header-line and chunk-size-line `read_line` calls are unbounded; a peer that never sends a newline grows the String to OOM. Fix: `(&mut r).take(LIMIT).read_line` per line. **Closed** 2026-10-20 by GREEN a6b0a1b9 on `fix/http-line-cap` ("fix(GREEN): cap Core reply line length"): `http::MAX_LINE` (64 KiB); a line reaching it with no newline is `Failure::NoReply` for the status line, `Failure::Http { status }` for a header or chunk-size line; rows `reply_status_line_over_cap`, `reply_header_line_over_cap`, `reply_chunk_size_line_over_cap`, `reply_line_at_cap_minus_one_ok` in `crates/refugium-node/tests/transport.rs`.
- N-1 A non-hex chunk size or a short body stays NoReply (U2) while an overflowing size is Http: classes inconsistent (pre-existing).

## ci-trim-review-deferred-minors

- Tier: CI (PR #28)
- Status: deferred-minor
- Owning phase: ownerless
- Source: `design/agent-reports/review-ci-trim.md`; not fixed.
- M1 ci.yml's comment "pushes to main (and manual runs) are never cancelled" overstates it: a pending run is still cancelled when a newer one joins the group.
- M2 Re-running a superseded PR run joins the PR group and cancels the head's in-progress run (fails closed: head shows CANCELLED).

## gui-d23-3-r2-deferred-minors

- Tier: build (lane D23, phase D23-3)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r2, `design/agent-reports/whole-diff-gui-d23-3-r2.md` (full text there); not fixed. Both from the r1 fold.
- M-1 [build] No row reaches `paths_running`'s bookkeeping (removing the result handler's decrement passes every test); add a second-cycle case to `fold_r1_i3_path_line_once_synced`.
- M-2 [build] The due path call is re-checked only on a node change, not when a stale path result arrives; step 3 can stay "(Node: Synced)" waiting until step 2's Continue. Fix: after the `path_rx` loop, start the call when `path_call_due` and none runs.

## fix-http-line-whole-diff-deferred-nits

- Tier: build (fix PR #29)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff review, `design/agent-reports/whole-diff-fix-http-line.md`; not fixed.
- N-1 `reply_line_at_cap_minus_one_ok` also covers a line of exactly MAX_LINE; the name says only "minus one".
- N-2 A 64 KiB cut inside a multi-byte UTF-8 character gives NoReply, not `Http { status }` (fails closed; rides with the fix-http-cap N-1 class item).

## gui-settle-early-quit-flake

- Tier: build (tests; lane D23)
- Status: closed
- Owning phase: fix PR `fix/d23-rulings`
- Source: CI run on main after PR #26: `crates/mr-gui/tests/create_round_behaviour.rs` `settle()` failed once, "a job or an mr call did not end" after 0.276s (deadline 60s); 200/200 locally.
- Cause: the testing backend (`i-slint-backend-testing` 1.18.1, `testing_backend.rs` `run_event_loop`) queues each `quit_event_loop()` as an `Event::Quit` and stops at the first one it pops. `settle`'s `TimerMode::Repeated` timer could ask to quit again before the queued quit was reached (other queued events first), and the second quit, left in the queue, ended the next `settle`'s loop at once while a job still ran.
- Fix: `settle` in `create_round_behaviour.rs` and its copy in `crates/mr-gui/tests/node_screen.rs` ask to quit at most once (a flag in the timer's closure) and stop the timer after the loop. `crates/mr-gui/tests/worker.rs` quits once from a one-shot callback and is unchanged. **Closed** by the commit "test: settle quits the event loop at most once" on `fix/d23-rulings`.

## gui-d23-3-stop-5-spec-text

- Tier: spec (UI spec draft 24, §8.3)
- Owner: spec thread
- Status: open
- Owning phase: the next UI spec erratum or draft
- Source: `design/agent-reports/gui-d23-3-stops-decided.md` STOP 5 (BOUND) and `gui-d23-3-stop-5.md`; row `stop_5_wrong_path_refusal_no_keys_legend` (crates/refugium-view/tests/create_round.rs).
- §8.3 "What step 4 shows from the `Outcome`", code 1's example ("… with the `--keys` legend line"), and the journey row "gives a record exported at another seat's path or network" ("mr's refusal (code 1) with the `--keys` legend") say the wrong-path refusal shows the `--keys` legend line. mr's text for it (`crates/mr-cli/src/create.rs:1567` at 94757414, and at the pin 922027fe) names no `--keys`, so §4.1.1's legend rule ("only the lines whose flag occurs"), which binds, gives no such line. The two clauses need correcting to match.

## gui-d23-8-fold-stop-1-spec-text

- Tier: spec (UI spec draft 24, §4.2.1)
- Owner: spec thread
- Status: closed (spec text written by erratum D24-E14, signet walk 2 PR 1: §4.2.1 "Node not reachable" and the status bar's sentences in the paragraph "States 6, 7 and 9 let the holder reach every screen"; the build is unchanged by it except that the Node screen's and Restore step 1's status bar shows the name only, `walk2-pr1-build-impact` item 3; Restore step 1 added by walk-2 PR 1 spec r1 I-2)
- Owning phase: the next UI spec erratum or draft
- Source: `design/agent-reports/gui-d23-8-fold-stop-1.md` (ruled B by Brian 2026-10-21; `gui-d23-8-provisional-stops`); rows `fold_i1_status_bar_not_reachable_text_and_retry`, `fold_i1_status_bar_every_retry_state_text_and_retry` (crates/mr-gui/tests/round_screens.rs).
- §4.2.1 binds the text and "Retry" on the status bar's state for Node not reachable only ("On the Node screen, on the status bar's state, and in place of every amount and address …"; §12.1 row E18), says "Every state but Synced shows 'Retry'" without saying where, and says "The status bar shows the node state's name". The build, at Brian's ruling, shows the state's text and Retry on the status bar in every state that shows Retry (all but Synced and Not connected). §4.2.1 should say so: every state that shows "Retry" shows its text and "Retry" on the status bar, beside the state's name.

## gui-d23-4-stop-1-spec-text

- Tier: spec (UI spec draft 24, §12.1)
- Owner: spec thread
- Status: open
- Owning phase: the next UI spec erratum or draft
- Source: `design/agent-reports/gui-d23-4-stops-decided.md` STOP 1 (BOUND) and `gui-d23-4-stop-1.md`; rows `check_plate_of_another_wallet` and `stop_1_foreign_plate_refused_either_way` (crates/refugium-view/tests/restore_check.rs).
- §12.1 "Journey decisions", step 3, "types a plate of another wallet": "with a seat check, mr refuses the key; without one, mr's verify last line says the seat is only filled (amber state)". At mr 922027fe a card that declares fingerprints (the restore set's: `mr create` prints "this card declares fingerprints") refuses another wallet's plate made the ordinary way at verify with or without seat checks, before any seat check is compared: "mr: the seating rule fails: plate 2 at seat @1's path m/270028'/1'/1' carries fingerprint 9a6a2580, but the card declares 5d388376 for seat @1: most likely another wallet's plate, …" (exit 1, both ways, re-run by the decision agent). The amber outcome needs a `--no-fingerprints` card, or a plate minted under the declared fingerprint over a foreign key. The GUI shows mr's state either way (step 5's table), so only the row's text needs correcting.

## gui-d23-6-stop-1-spec-text

- Tier: spec (UI spec draft 24, §12.2 and MD23-10)
- Owner: spec thread
- Status: open
- Owning phase: the next UI spec erratum or draft
- Source: `design/agent-reports/gui-d23-6-stops-decided.md` STOP 1 (BOUND) and `gui-d23-6-stop-1.md`; row `receive_not_tied_repeats_line` (crates/refugium-view/tests/receive.rs).
- §12.2 Address ready: "After a step 5 state of "Checked, not every seat tied", the amber block also repeats verify's last line", and MD23-10 (a) "repeat the line beside Receive". At mr 922027fe `api::address` refuses every seat verify calls only filled (code 1, "mr: seat @0: filled by plate 1, but nothing on this card ties this key to this wallet: …"), so after S5-2 a Receive read ends in item 4's refusal state and the repeated line never shows. Suggested note (the STOP's): at 922027fe an untied seat makes `api::address` refuse, so the repeated line shows only with a future mr that hands out an address for a filled seat. Spec text only; the build follows both rules as written.
- Update (Brian 2026-10-21 ratification batch, item 36): step 5's "Checked, not every seat tied" text now warns before Watch that Receive can refuse to give an address until the seat checks are added (spec erratum D24-E8, amended; GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`). §12.2 Address ready's and MD23-10 (a)'s repeated line are not changed by it; this entry stays open for them.

## fix-d23-rulings-whole-diff-deferred-minors

- Tier: build (fix PR #30)
- Status: deferred-minor
- Owning phase: M-1 closed (Brian 2026-10-21 ratification batch, item 34); M-2..M-4, N-1..N-3 ownerless
- Source: whole-diff review, `design/agent-reports/whole-diff-fix-d23-rulings.md` (full text there); not fixed.
- M-1 [advice lens] After Advanced→Guided drops a consent, Guided shows no tick, so "Tick the consent again to save this card." cannot be followed where it is shown; fails closed (Save disabled). Fix at Brian's word: a "Switch to Advanced…" line in Guided. **Closed** (Brian 2026-10-21 ratification batch, item 34: "yes, add the line") by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`: in Guided, Save's gate text is "Switch to Advanced and tick the consent again to save this card." (`SAVE_WAITS_CONSENT_GUIDED`); Advanced keeps "Tick the consent again to save this card."; row `ratify_item_34_guided_consent_text` (crates/mr-gui/tests/create_round_behaviour.rs); spec erratum D24-E12.
- M-2 D24-E3 / §8.3 Gating text omits the ratified re-tick-through-Mint-gate and refused-panel-stays choices.
- M-3 `gui-settle-early-quit-flake` closure should cite f46ba30.
- M-4 No row for `set_role` re-picking the held role (keeps its number) or for the `on_open_save` Rust guard.
- N-1..N-3: see the report.

## gui-d23-3-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-3)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff review r1, `design/agent-reports/whole-diff-gui-d23-3.md` (full text there);
  not folded (record `design/agent-reports/gui-d23-3-r1-fold.md`, which folded I-1 to I-3 only).
  Filed by D23-8 from the D23 minors re-grade (`design/agent-reports/d23-minors-regrade.md`,
  branch `reports/d23-minors-regrade`, process note 1: never filed before); re-graded there M/N.
- M-1 [build] A step 1 to 3 change leaves a Mint's earlier refusal (`shown`, no card) and a job's reply text (`job_text`) on step 4, and `begin_mint` does not clear `job_text`, so an R10/R14 text stays beside "Refugium is minting the card." during the next Mint; the stale refusal also keeps its consent tick offered for the changed setup (mr still judges every Mint: fails closed).
- M-2 [build] `step2_complete` is true with no participant rows at all (`all` over an empty list), so step 2's Continue opens step 3 with no role; mr's refusal shows as the path line's other result (fails closed).
- M-3 [build] The bridge's `toggle-consent` untick path is not refused while a Mint runs (the box is disabled in the UI and the generation check drops that Mint's result, so no wrong card); STOP 8's bridge-level refusal covers steps 1 to 3 only.
- N-1 [build] The presets are read from `mr_codec::app::create::TEMPLATE_PRESETS`, a `#[doc(hidden)]` module: a later pin bump may move it without notice; `preset_descriptions_are_the_pinned_mr_sources` would catch a text change, not a move.
- N-2 [build] `CFLAGS_x86_64_unknown_linux_gnu` shadows any plain `CFLAGS` for the cc crate (it takes the first variable found); none is set today.

## gui-d23-4-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-4)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-gui-d23-4.md` (full text there); not fixed.
- M-1 [build] Step 3 opens with no Plate entry (`RestoreModel::new` has `plates: []`); §12.1 reads "'Plate': one entry per mk1 plate, 'Add another' for more". Fails closed.
- M-2 [build] `restore_round::start_check`: on a worker spawn failure `RestoreModel::checking` stays `true` (stale "mr is working" line).
- M-3 [build] No mr-gui screen test reads `s5-lead`, `watch-reason` or the interrupted block; the model side is pinned in `restore_check.rs`.
- N-1 [build], N-2 [plan], N-3 [build]: see the report.

## gui-d23-5-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-5)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-gui-d23-5.md` (full text there); not fixed.
- M1 [build] `restore/run.rs` `item_6`: an import entry with no `success` field counts as failed with an empty message line; Core always sends `success`.
- M2 [build] `watch_item5_scanning`'s 6-second no-call check runs on the synchronous pure model; D23-8's `round_no_call_on_mock_time` is the backstop. [D23-8: backstop built: `round_no_call_on_mock_time`'s case "Restore step 6, Scanning" on the window, test clock and mock time]
- N1 [build], N2 [build]: see the report.

## fix-ci-skip-deferred-minors

- Tier: CI (PR #33, fix/ci-skip-redundant-runs)
- Status: deferred-minor
- Owning phase: ownerless
- Source: `design/agent-reports/whole-diff-fix-ci-skip.md` (r1: M-1..M-5, N-1, N-2), `whole-diff-fix-ci-skip-r2.md` (r2: M-1, N-1, N-2), `whole-diff-fix-ci-skip-r4.md` (r4: M-1), `whole-diff-fix-ci-skip-r5.md` (r5, after merging main: M1 stale G-13 store step in ci.yml decide job, M2 run-decision.sh header still names g13.yml, M3 readme-skip tests do not pin the *.toml condition, N1); full text there; not fixed. r1 M-3 was re-graded in r3 and closed by removing skip (B).
- r1 N-1 (token in curl argv) is secret-handling: logged, never C/I.

## gui-d23-6-whole-diff-deferred-minors

- Tier: build/plan (lane D23, phase D23-6)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-gui-d23-6.md` (full text there); not fixed.
- M1 [plan] `regtest_balance_split`'s values cannot catch the mutant its own row names.
- M2 [plan] The no-call clauses (6 seconds, +61 minutes) are not exercised on the GUI timer. [D23-8: backstop built: `round_no_call_on_mock_time` runs Balance with amounts, Receive at Address ready and Send with a Review on the window, test clock and mock time]
- M3 [plan] What Balance and Receive show in place of amounts and address: see the report. [D23-8: the Node screen from Balance, Receive and Send is STOP 1 (`design/agent-reports/gui-d23-8-stop-1.md`, option C adds their Retry); `round_entry_points` asserts it once decided] [decided by D23-8 STOP 1: (a) PROVISIONAL opener, (b) BOUND Retry in Node not reachable, (c) PROVISIONAL Retry in the other states: `gui-d23-8-provisional-stops`; rows `round_entry_points`, `stop_1_*`]
- M4 [build] Receive's Waiting state (STOP 2) draws a blank screen with no text.
- M5 [plan] Holder work after S5-2 (STOP 1): the holder watches, then gets no address; goes in the D23-7 ratification batch to Brian. [D23-7: not a build item (the coordinator's ratification batch); nothing built] **Closed** (Brian 2026-10-21 ratification batch, item 36: warn at step 5, before Watch) by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`: "Checked, not every seat tied"'s text (`NOT_TIED_TEXT`) now says "You can watch this setup, but Receive can refuse to give an address until the seat checks are added."; row `ratify_item_36_not_tied_warns_receive` (crates/mr-gui/tests/restore_behaviour.rs); spec erratum D24-E8, amended.
- N1 [build], N2 [build]: see the report.

## gui-d23-7-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-7)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-gui-d23-7.md` (full text there); not fixed.
- M-1 [build] `send_build_sum_changed` boundary untested: mutant `sum < a` -> `sum <= a` survives.
- M-2 [build] STOP 1 (b): a good Balance read under the same Watching shows the Review and Save again whatever the new amounts are (stale, not wrong); goes with the (b) item in the D23-7 ratification batch to Brian. [ratified as built with STOP 1 (b), Brian 2026-10-21 ratification batch, item 31]
- M-3 [build/decision] STOP 1 (a) cites a Balance/Receive read rule for a Build; the outcome (drop) is fail-closed.
- N-1 [build], N-2 [build], N-3 [build]: see the report.

## gui-d23-8-whole-diff-deferred-minors

- Tier: build (lane D23, phase D23-8)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-gui-d23-8.md` (full text there); not fixed. Its I-1 (status bar text and Retry) is folded in D23-8 at Brian's word (2026-10-21), with fold STOP 1 ruled B (`gui-d23-8-provisional-stops`).
- M-1 [build], M-2 [build], M-3 [build], M-4 [build], N-1 [plan]: see the report.

## gui-d23-8-whole-diff-r2-deferred-minors

- Tier: build (lane D23, phase D23-8)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r2, `design/agent-reports/whole-diff-gui-d23-8-r2.md` (full text there); not fixed. Both caused by the r1 fold.
- M-1 [build] (status bar has no height bound; a Core error over ~1,400 chars in a near-minimum window hides the screen), N-1 [plan] (port remedy on Create 1-2 / Restore 2-4 has no opener on screen): see the report.

## fix-deny-pin-whole-diff-deferred-minors

- Tier: build (CI policy)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-fix-deny-pin.md` (full text there); not fixed.
- M-1 [report] `fix-deny-pin-build.md` keeps its STOP-stage lines ("NOT committed", "PR number: none"), stale after ruling A was applied.

## walk1-provisional-wordings

- Tier: spec text (UI draft 24 erratum D24-E5), built in the walk1 fixes PR
- Owner: Brian (ratify or reword)
- Status: ratified (Brian 2026-10-21: "I agree with your recommendations"). The walk1 nits PR changes the new line's last sentence to "Restore's card, plates and seat checks can change after that." (erratum D24-E9, PROVISIONAL, FOLLOWUPS `walk1-nits-provisional`).
- Owning phase: walk1 fixes (written and built there; a rewording is a later build commit with its erratum)
- Source: the signet walk's M-2; `design/agent-reports/walk1-im-build.md`.
- D24-E5 (§4.2.1 jobs table, row Run; §12.1 row E2): while a run waits at item 3's screen (the wallet file) for the holder's answer, the Run's line, shown beside every disabled job input and on Restore steps 1 to 4, Create's Mint and §12.2 item 4.
  - Old: "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends."
  - New: "Refugium is waiting for your answer about Bitcoin Core's wallet file: open Restore, step 6, and press 'Create the wallet' or 'Back'. The card, plates and seat checks can change after that."
  - State unchanged (the run is in progress, row E2: fields and job inputs stay disabled). Alternatives: other words; or the new line on Restore steps 1 to 4 only, keeping the old line elsewhere. Switch: `refugium_node::job::RUN_WAITS_LINE`; `Node::set_run_waits` / `job_line` for the scope; rows `walk1_m2_wallet_file_wait_line` (crates/mr-gui/tests/round_screens.rs), `run_e02_open_step_during_job_disabled` and `run_e07_create_the_wallet` (crates/refugium-view/tests/restore_run.rs).

## walk1-provisional-stops

- Tier: build (walk1 fixes)
- Owner: Brian (ratify or switch)
- Status: ratified (Brian 2026-10-21: "I agree with your recommendations"): STOP 1 option A and STOP 2 option B. STOP 2's 360 x 560 re-test is done in the walk1 nits PR (N-8). The patch's removal stays open as `walk1-accesskit-patch-drop`.
- Owning phase: walk1 fixes (decided and built there; a switch is a later build commit)
- Source: `design/agent-reports/walk1-im-stop-1.md` and `walk1-im-stop-2.md`, decided by the implementer as recommended under the brief's STOP rule, not by Brian.
- STOP 1 (M-3: disabled buttons report enabled over AT-SPI; cause `accesskit_atspi_common` 0.19.1 under the Slint pin, fixed upstream by 0.21.0): option A, a workspace patch, `third_party/accesskit_atspi_common` (crates.io 0.19.1 plus upstream's `state()` hunk) through `[patch.crates-io]`. Alternative: B, no patch, a FOLLOWUPS item closed by the Slint upgrade. Switch: delete `third_party/accesskit_atspi_common`, its `[patch.crates-io]` and `exclude` lines in the root `Cargo.toml`, run `cargo update -w --offline`; row `walk1_m3_atspi_disabled_button_state` (crates/mr-gui/tests/atspi_state.rs) then fails. Drop the patch at any Slint upgrade that brings 0.21 or later.
- STOP 2 (I-1: "the spec's minimum window", which the spec does not name): option B, Save and "Watch this setup" reached by Tab at 1512 x 1230 and 720 x 1080 (`NARROW`). At the AppWindow minimum, 360 x 560, the fixed 280 px step rail leaves the page 80 px and Create's rail pushes the status bar off the window (walk N-8): the N-8 fix re-runs `walk1_i1_save_by_tab_from_copy_all` and `walk1_i1_watch_by_tab_from_copy_all` at 360 x 560 (add it to `WALK1_SIZES`).

## walk1-accesskit-patch-drop

- Tier: build (dependency)
- Owner: the GUI build lane, in the PR that upgrades Slint
- Status: open
- Owning phase: the Slint upgrade (any upgrade whose accessibility stack resolves `accesskit_atspi_common` 0.21 or later)
- Source: `walk1-provisional-stops` STOP 1, option A, ratified by Brian 2026-10-21 with the patch to be dropped at the Slint upgrade.
- Do: delete `third_party/accesskit_atspi_common`, its `[patch.crates-io]` and `exclude` lines in the root `Cargo.toml`, run `cargo update -w --offline`, drop the gate's `patch-diff` step; row `walk1_m3_atspi_disabled_button_state` (crates/mr-gui/tests/atspi_state.rs) must still pass on the upgraded stack.

## walk1-im-whole-diff-deferred-minors

- Tier: build (signet walk 1 fixes, PR 40)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-walk1-im.md` (full text there); not fixed.
- M-1, M-2, M-3, M-4, N-1, N-2: see the report.

## rescan-offer-provisional

- Tier: spec + build (spec erratum D24-E6; branch `fix/rescan-offer`)
- Owner: Brian (ratify or switch)
- Status: closed (STOP 1 ruled 2026-10-21 and built; every item below that was PROVISIONAL ratified as built by Brian 2026-10-21 ratification batch, items 1 to 8; no code change)
- Owning phase: fix/rescan-offer (decided and built there; a switch is a later build commit)
- Source: Brian's rulings of 2026-10-21, verbatim: "Reconnecting should not force a rescan but if scan not completed recently it should offer one." and (binding) "Recently means during that session or within 24 hours". STOPs `design/agent-reports/rescan-offer-stop-1.md` and `-stop-2.md`; build report `design/agent-reports/rescan-offer-build.md`. Rows in `crates/refugium-view/tests/rescan_offer.rs` (`rescan_ruling_*`), `crates/refugium-view/tests/regtest_restore.rs` (`regtest_rescan_ruling_*`) and `crates/mr-gui/tests/restore_behaviour.rs` (`rescan_ruling_*`).
- Old behaviour (ruling (B), S2): a Connect, a Core restart or a reply of row R1 to R4, R12 or R13 cleared "scanned", and the next "Watch this setup" on a wallet holding every descriptor rescanned the whole chain by itself with the amber doubt text (74 to 76 s on signet in the walk; hours on mainnet). No Rescan button.
- New behaviour: a Connect, a restart and those replies leave "scanned" (they still clear steps 5 and 6's results, so Check and "Watch this setup" again). When nothing is missing and "scanned" holds: Watching, no rescan, no offer. When it does not hold: Watching with the offer on step 6 and the offer note on Balance, Receive and Send; nothing rescans until "Rescan the chain" is pressed, which runs one run (items 2 to 5, one `rescanblockchain`, item 7's passes) and sets "scanned".
- Definition of "the scan completed recently" (BOUND part: Brian's "during that session or within 24 hours"): "scanned" holds when this wallet's import or rescan ended without an error in this session (row E13, after item 7's cookie read), under a Connect with the same port and cookie file. A scan cut off by a Core restart or an abort never sets it, because an import or rescan clears it when it starts.
- STOP 1 RULED (Brian 2026-10-21, verbatim): "Look in debug.log; time is usually recorded there. But also store time manually as in A". Built in the fold (`design/agent-reports/rescan-offer-build.md` "Fold: STOP 1 ruling"); its debug.log half is CLOSED by the ruling below ("Never counts"). At item 5 the run takes N's end from Refugium's scan record only; recent (not after now, at most 86,400 s before) gives item 5b and sets "scanned". Rows `rescan_ruling_record_*`, `rescan_ruling_debug_log_never_counts`, `regtest_rescan_ruling_earlier_session_sources`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 1; was PROVISIONAL) (fold, config folder): `scan-records` in `$XDG_CONFIG_HOME/refugium/` (else `~/.config/refugium/`), macOS `~/Library/Application Support/Refugium/`, Windows `%APPDATA%\Refugium\`. Switch: `refugium_view::restore::scan_record::record_path`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 2; was PROVISIONAL) (fold, record form): first line `refugium scan records 1`, then `<unix seconds>\t<port>\t<wallet>\t<cookie file>` per (port, cookie file, wallet), or `pending` in place of the time (whole-diff r1 C1 fold): the line becomes pending when an import or a rescan starts and gets the end only at row E13 with Core's RPC evidence (never for a cut-off scan, a scan without that evidence, row E37, or a recent end found at item 5); replaced atomically (temp file flushed to disk, then rename); a read failure is no line (the offer) and an end that cannot be written is silent (the pending line stays: the offer). The pending line fails closed (whole-diff r2 I1, below), which closes the disclosed case "an older end that can still count". Only a real node writes it: mr-gui installs the file store in `child.rs` when no scripted Core (test hook) is used; `RestoreModel::new()` keeps an in-memory store, so tests write nothing.
- Whole-diff r1 C1 fold (Brian 2026-10-21, verbatim: "Bitcoin address/wallet scans have an opening and a closing line in debug.log"; "Multiple users may scan simultaneously, so knowing when your scan starts and ended matters"; "Debug log may not be enough"). BUILT hierarchy: (1) Refugium's own scan is complete only on Core's RPC evidence (calls returned without error; every `rescanblockchain` pass's `stop_height` a number at or past the following `getwalletinfo`'s `lastprocessedblock.height`; item 7 finished with its cookie read; item 7's last `getwalletinfo` `scanning` false); only that writes the end over the pending line; never debug.log. Core's "Wallet is currently rescanning" refusal (-4) is row R8, never complete. (2) An end on record decides alone. (3) A wallet with no record line gets the offer.
- CLOSED, ruled "never counts" (Brian 2026-10-21, verbatim: "Never counts"; binding; supersedes the debug.log half of the STOP 1 ruling). The r1 fold's provisional debug.log items (where debug.log is looked for; what counts in it: matched same-wallet whole-chain pair, cut scans cancel, catch-ups ignored; rule 2's AddToWallet-new / MarkUnusedAddresses / rate-limit / lastprocessedblock-at-tip checks) are closed: fold 2 (`design/agent-reports/rescan-offer-r1-fold.md` "Fold 2") removed the debug.log reader, parser, location logic, `RunCall::tip` and their rows (`rescan_ruling_log_within_24h_no_offer`, `rescan_ruling_log_pass_rule`, `rescan_ruling_log_needs_rpc_now`, `rescan_ruling_log_unreadable_record_decides`, `rescan_ruling_both_older_offers`, `regtest_rescan_ruling_log_pass_rule`). Row `rescan_ruling_debug_log_never_counts` pins that a valid debug.log pair beside the cookie file changes nothing. Whole-diff r1 Minors now moot: M2 (stale debug.log after `-debuglogfile`), M3 (debug.log read whole into memory), M5 (Core logs "Rescan completed" after a failed scan: Refugium's ends rest on RPC, and `rescanblockchain` errors on failure), N1 (the parser's abort branch, gone). N2's reasoning is restored: an empty or unwritable record gives no line, which gives the offer. Still open: M1, M4, N2 (as a fail-safe nit).
- Whole-diff r2 I1 fold (`design/agent-reports/whole-diff-rescan-offer-r2.md`, fold report `design/agent-reports/rescan-offer-r2-fold.md`). BUILT: before an import or item 5c's rescan, and before "scanned" is cleared, the pending line is written and read back under the lock; a failed write, lock or read-back (the file must hold N's pending line and no end of N) starts no scan and changes nothing: row E38 (after "Rescan the chain": Watching, the offer, the refusal under it) or row E39 (before an import: state "Scan record unwritable", "Retry"). A key the file cannot hold (cookie path not UTF-8 or with a line break) is not refused: no end of it can ever count. Rows `rescan_ruling_record_unwritable_refuses_scan`, `rescan_ruling_record_read_back_mismatch_refuses`, `rescan_ruling_record_two_writers_no_lost_update`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 3; was PROVISIONAL) wording (whole-diff r2 I1, rows E38 and E39): "Refugium could not write its scan record, <path>: <reason>. It did not start the scan: without that record, a scan cut short could later count as finished. Free space on that disk, or make that folder writable for your user account, then try again." `<reason>` is the OS error's text (for the lock: "its lock file scan-records.lock could not be opened: …" or "… could not be locked: …") or "reading it back did not show the new pending line". State name for row E39: "Scan record unwritable". Switch: `record_unwritable_text` in `crates/refugium-view/src/restore/texts.rs`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 4; was PROVISIONAL) (whole-diff r2 I1, two processes): every write holds an exclusive advisory lock (`std::fs::File::lock`: `flock` on Unix, `LockFileEx` on Windows) on `scan-records.lock` beside the record from its read to its read-back. Chosen over "unique temp name plus a re-read just before the rename", which still leaves a window between that re-read and the rename. Cost: one more empty file in the config folder (spec §10.3's file list names it), and a write waits while another process holds the lock. A lock that cannot be opened or taken refuses a pending write (rows E38, E39) and skips an end's write (silent). Switch: `FileRecords::set` in `crates/refugium-view/src/restore/scan_record.rs`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 5; was PROVISIONAL) (whole-diff r1 C1, rule 1's tip check): `stop_height` must be at or past the `lastprocessedblock.height` read right after the pass; a block that arrives between the pass's end and that read gives row E37 (an extra offer). Alternative: allow one block. Switch: `Steps::item_7` in `crates/refugium-view/src/restore/run.rs`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 6; was PROVISIONAL) (fold, when "recent" is judged): once, at item 5, by this computer's clock; a found end sets "scanned" for the rest of the session even if the session outlasts the 24 hours.
- RATIFIED (Brian 2026-10-21 ratification batch, item 7; was PROVISIONAL) (STOP 2): "scanned" holds only while the latest Connect's port and cookie file equal those of the run that set it. Alternative: B keep it for every Connect. Switch: drop the values comparison in `RestoreModel::scanned`; row `rescan_ruling_other_node_offers` then expects no offer.
- RATIFIED (Brian 2026-10-21 ratification batch, item 8; was PROVISIONAL) wording: offer (step 6, amber, under "Watching"): "Refugium has no record that Bitcoin Core finished a scan of the chain for this setup's wallet in this session or the last 24 hours. If a scan was cut short, amounts and addresses can miss payments. A rescan scans the whole chain again: hours without `-blockfilterindex=1`, and amounts and addresses wait until it ends. You can go on watching without one." Button: "Rescan the chain". Note (Balance, Receive, Send, amber): "Refugium has no record that Bitcoin Core finished a scan of the chain for this setup's wallet in this session or the last 24 hours, so these amounts and addresses can miss payments. Restore, step 6, offers a rescan." While it runs (amber, replaces the doubt text): "Bitcoin Core is scanning the whole chain for this setup's wallet again, as you asked (hours without `-blockfilterindex=1`). Amounts and addresses show when it ends."

## rescan-offer-review-deferred-minors

- Tier: build (PR 39, branch `fix/rescan-offer`)
- Status: deferred-minor
- Owning phase: ownerless
- Source: the whole-diff reviews of the rescan offer; full text in each report (not fixed, no re-review round):
  - r1, `design/agent-reports/whole-diff-rescan-offer.md`: M1 (an earlier session's end sets "scanned" for the rest of the session, even past 24 h; the PROVISIONAL "when recent is judged" item; ratified as built by Brian 2026-10-21 ratification batch, item 6), M4 (a clock set back makes an old end look recent), N2 (fixed `scan-records.tmp` name; the lock covers two Refugium processes, the fsync was added by the r2 fold). Moot after fold 2: M2, M3, M5, N1. r1's M1 test case was added in the r2 fold.
  - r2, `design/agent-reports/whole-diff-rescan-offer-r2.md`: M2 (an import with no item-7 pass has no `stop_height` evidence; practically unreachable false E13 on a Core shutdown), N1 (`Network::genesis()` unused public API with a stale doc comment), N2 (row E37 repeats the pre-scan offer's wording). M1 was folded (r2 fold).
  - r3, `design/agent-reports/whole-diff-rescan-offer-r3.md`: M1 (config folder on a file system that refuses `flock`/`LockFileEx` refuses every import and rescan, with advice that cannot fix it), M2 (a cookie path or wallet name ending in `\r` never reads back, so E38/E39 refuse every time; fix: treat `\r` like `\n` in `set`'s unholdable-key test), M3 (advice for the ENOTDIR/183 and read-back reasons does not describe the fix), M4 (`lock()` blocks with no timeout), N1 (`rescan_ruling_record_two_writers_no_lost_update` costs about 3 s per run). I1 was folded (platform error text, `rescan-offer-r3-fold.md`). [M1 and M4: built by PR D, branch `fix/lock-diagnostics` (UI erratum D24-E10, PROVISIONAL), at Brian's word of 2026-10-21; see `pr-d-lock-diag-provisional`.]
  - The r2 fold's over-long doc-comment line on `again_gate` in `crates/refugium-view/src/restore/watch.rs` (cosmetic; fmt and clippy do not check comment width).

## walk1-nits-provisional

- Tier: spec text (UI draft 24 errata D24-E8 and D24-E9) and build (STOP 1), in the walk1 nits PR
- Owner: Brian (ratify, reword or switch)
- Status: D24-E8 (N-6) and D24-E9 (N-7) RATIFIED (Brian 2026-10-21: "N6,7 ratified"); STOP 1 option A RATIFIED (Brian 2026-10-21 ratification batch, item 9).
- Owning phase: walk1 nits (written and built there; a rewording or switch is a later build commit with its erratum)
- Source: the signet walk's N-6, N-7 and N-8; `design/agent-reports/walk1-nits-build.md` and `walk1-nits-stop-1.md`.
- D24-E8 (RATIFIED; N-6; §12.1 "Step 5, Check", state "Checked, not every seat tied"; `refugium_view::restore::texts::NOT_TIED_TEXT`):
  - Old: "mr checked the card and the plates, but nothing ties every seat's key to this wallet: its last line above says which and why. You can watch this setup. Before anyone deposits, add the seat checks from your kit notes (step 4) and check again."
  - New: "mr checked the card and the plates, but nothing ties every seat's key to this wallet: the last line of the first panel below says which and why. You can watch this setup. Before anyone deposits, add the seat checks from your kit notes (step 4) and check again."
- D24-E9 (RATIFIED; N-7; §4.2.1 jobs table, rows Check and Run; `refugium_node::job::JobKind::line`, `RUN_WAITS_LINE`): "The card, plates and seat checks" becomes "Restore's card, plates and seat checks" in three lines.
  - Check, old: "mr is checking this setup. The card, plates and seat checks can change when it ends." New: "mr is checking this setup. Restore's card, plates and seat checks can change when it ends."
  - Run, old: "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends." New: "Bitcoin Core is setting up this setup's wallet. Restore's card, plates and seat checks can change when it ends."
  - Run waiting (D24-E5, ratified), old: "… press 'Create the wallet' or 'Back'. The card, plates and seat checks can change after that." New: "… press 'Create the wallet' or 'Back'. Restore's card, plates and seat checks can change after that."
  - Alternative: change the Run's line only (the walk saw it), or only where Create shows it. Rows `walk1_n7_mint_reason_names_restores_card` (crates/mr-gui/tests/round_screens.rs), `one_core_job_at_a_time` (crates/refugium-node/tests/jobs.rs).
- STOP 1 (RATIFIED, Brian 2026-10-21 ratification batch, item 9; was PROVISIONAL; N-8 and N-1, the narrow layout; `walk1-nits-stop-1.md`): option A. Below 960 px wide (`Theme.narrow-below`) Create's and Restore's step rails stack above the step inside the page's scroll, and a step opens with its own first line at the page's top (the rail just above it, reached by scrolling up or Shift+Tab); at 960 px and wider the rail sits beside the page in its own scroller. Below 480 px the flow header's brand shows its shield only. Alternatives: B, a compact rail (numbered tabs in one row) above the page; C, a rail folded behind a "Steps" button. Switch: `CreateScreen` and `RestoreScreen` (ui/round/create.slint, restore.slint), `StartFlowHeader` (ui/shell.slint); rows `walk1_n8_every_screen_fits_minimum_window`, `walk1_n1_steps_open_at_top`.

## walk1-nits-whole-diff-deferred-minors

- Tier: build (signet walk 1 nits, PR 41)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-walk1-nits.md` (full text there); not fixed. Its I-1 and I-2 are folded in PR 41 (`design/agent-reports/walk1-nits-r1-fold.md`).
- M-1 [spec] (D24-E8's "the last line of the first panel below" is a `warning:` line, not verify's `verify: passed, but …` line, when verify also writes to stderr), M-2 [spec] (D24-E5 still marked PROVISIONAL in SPEC_ui_refugium_wallet.md though ratified), M-3 [build] (N-2 drops the repeat on exact equality only; §12.2 item 4 still repeats the Run's line), N-1 [build] (the narrow layout's content height leaves up to a window's height of blank page under a short step, by design): see the report.

## walk1-nits-r2-deferred-minors

- Tier: build (signet walk 1 nits, PR 41)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r2, `design/agent-reports/whole-diff-walk1-nits-r2.md` (full text there); not fixed.
- M-1 [build, fold] (the "stays scrolled when resizing within narrow" case covers Create only; a mutant removing Restore's scrolled guard survives; add the Restore case), M-2 [process] (the r2 brief's I-2 check was worded backwards; code and fold follow §12.2, no build effect): see the report.

## fix-xvfb-stale-locks-r1-deferred-minors

- Tier: build (test harness, PR 44)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-fix-xvfb-stale-locks.md` (full text there); not fixed.
- M1 (claim() removing the files is redundant and the only source of new races), M2 (EPERM skip rule untested; add a pid-1 lock case), M3 (test (a) does not assert it reclaimed a stale number), M4 (a SIGKILLed test process orphans its Xvfb, which holds its number for good), M5 (pid_is_gone ignores pid namespaces: a container X server sharing /tmp can have its lock reclaimed), N1-N5 (stop() on try_wait Err; leftover .reclaim-<pid> file; pid<=0 guard untested; shared fbdir readiness; Planted::drop read/unlink window): see the report.

## fix-xvfb-stale-locks-r2-r3-deferred-minors

- Tier: build (test harness, PR 44)
- Status: deferred-minor
- Owning phase: ownerless
- Source: reviews r2 and r3, `design/agent-reports/whole-diff-fix-xvfb-stale-locks-r2.md` and `-r3.md` (full text there); not fixed. r2's I1 is folded (fold2, `fix-xvfb-stale-locks-fold2.md`).
- r2 M1 (pre-existing `Planted::drop` read/unlink window; fold1 widens exposure), r3 M1 (race-only vacuous window in the reclaim test's precondition; pre-existing, fold2 widens slightly): see the reports.

## pr-d-lock-diag-provisional

- Tier: spec + build (UI spec erratum D24-E10; branch `fix/lock-diagnostics`, PR D)
- Owner: Brian (ratify or reword, in one batch)
- Status: closed (Brian 2026-10-21 ratification batch: items 10 to 14 and 16 to 26 ratified as built; item 15, "Holder, not running", changed and closed by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`, spec erratum D24-E10 amended)
- Owning phase: PR D, lock diagnostics (decided and built there; a rewording or a switch is a later build commit with its erratum)
- Source: Brian 2026-10-21 on PR 39's review Minors (`design/agent-reports/whole-diff-rescan-offer-r3.md` M1 and M4), verbatim: M1 "make error also state something like: note, network mounted folder doesn't support file lock (if we can tell that statement is true)"; M4 "display lock status with the id of what instance owns the lock? can we tell if that instance is running?". Design decided by the coordinator from those words; build report `design/agent-reports/pr-d-lock-diag-build.md`. Rows: `crates/refugium-view/tests/lock_diag.rs` (`lock_diag_*`), `crates/refugium-view/tests/rescan_offer.rs` (`lock_diag_run_*`), `crates/mr-gui/tests/restore_behaviour.rs` (`lock_diag_wait_and_cancel_on_step6`).
- Built (M4): a write that takes the scan record's lock writes its holder into `scan-records.lock` and empties it before letting go; a write that cannot take the lock tries again every 100 ms (`LOCK_POLL`) and, after 3 s (`LOCK_WAIT_SHOW`), step 6 shows who holds it with a Cancel button. Same computer: running or not by process id AND start time (Linux `/proc/<pid>/stat` field 22, macOS `proc_pidinfo` start time, Windows `GetProcessTimes` creation time while `GetExitCodeProcess` is `STILL_ACTIVE`); another computer: the name only. Malformed or empty: "unknown holder". Cancel before a scan: rows E38/E39 with the cancelled text; Cancel at row E13's end write: the end is not written, silently (the pending line stays, so the next session offers). [Both ratified as built, Brian 2026-10-21 ratification batch, items 24 and 25.] Switch: `crates/refugium-view/src/restore/lock_diag.rs`, `FileRecords::take_lock` in `scan_record.rs`, `RestoreModel::cancel_lock_wait` in `watch.rs`. The pause between tries is mr-gui's `round_timers::LockPause`, given to the app's `FileRecords` in `child.rs` (`with_pacer`): refugium-view holds no timer (ruling S1, row `no_timer_in_node_or_models`); a `FileRecords` without a pacer waits on the OS's blocking lock with nothing shown, as before PR D.
- Built (M1): when taking the lock fails with an error, the E38/E39 refusal ends with a note only when the folder's file system is a known network one (Linux `statfs` `f_type`: nfs, smb, cifs, smb2, afs, coda, ncp, ceph; macOS `f_fstypename`: nfs, smbfs, afpfs, webdav; Windows `GetDriveTypeW` `DRIVE_REMOTE`) or the error says no lock (Unix ENOLCK, EOPNOTSUPP, ENOTSUP; Windows ERROR_INVALID_FUNCTION, ERROR_NOT_SUPPORTED; kind Unsupported). FUSE and 9p are never claimed. The note is added after the existing advice, which is unchanged [ratified as built, Brian 2026-10-21 ratification batch, item 26]. Switch: `lock_note`, `fs_kind_from_*` in `lock_diag.rs`; `refusal_text` in `texts.rs`.
- RATIFIED (Brian 2026-10-21 ratification batch, item 10; was PROVISIONAL) (lock file form): `refugium lock holder 1`, then `<pid>\t<start>\t<host>` (`-` for an unknown start time). Before PR D the lock file was always empty.
- RATIFIED (Brian 2026-10-21 ratification batch, item 11; was PROVISIONAL) (Windows lock range): `LockFileEx` on one byte at offset 2^62 instead of std's whole-file lock, so a waiter can read the holder line (a whole-file `LockFileEx` lock makes the locked bytes unreadable to every other handle). The `flock` lock on Unix is unchanged (std's `try_lock`).
- RATIFIED wording (Brian 2026-10-21 ratification batch, items 12 to 23; was PROVISIONAL), every new string verbatim (`<…>` filled in at run time), but item 15's, changed:
  - Step 6 button: "Cancel"
  - Wait lead: "Another Refugium is writing its scan record, so this one is waiting for its lock file, <lock file path>."
  - Holder, running: "The lock is held by Refugium process <pid> on this computer (<host>), which is still running."
  - Holder, not running: "The lock is held by Refugium process <pid> on this computer (<host>), which is no longer running." **Changed** (Brian 2026-10-21 ratification batch, item 15; PR 42 r1 M1) to "The lock file names Refugium process <pid> on this computer (<host>), which is no longer running, so another process holds the lock now."; closed by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`; rows `ratify_item_15_lock_holder_gone_text` (crates/mr-gui/tests/restore_behaviour.rs), `lock_diag_liveness_other_host` (updated).
  - Holder, cannot tell: "The lock is held by Refugium process <pid> on this computer (<host>); Refugium cannot tell whether it is still running."
  - Holder, another computer: "The lock is held by Refugium process <pid> on another computer, <host>; Refugium cannot check from here whether it is still running."
  - Holder unknown: "The lock file does not say which process holds it (unknown holder)."
  - What Cancel does: "Cancel stops waiting and leaves the scan record as it is."
  - Rows E38/E39 after Cancel: "Refugium did not write its scan record, <path>: you cancelled the wait for its lock file. It did not start the scan: without that record, a scan cut short could later count as finished. Try again when the other Refugium has let go of the lock."
  - Note, network file system: "Note: that folder is on a network file system (<fs>), and network-mounted folders often do not support file locks." (`<fs>` is nfs, smb, cifs, smb2, afs, coda, ncp, ceph, smbfs, afpfs, webdav, or "Windows network drive")
  - Note, no lock: "Note: the file system that folder is on could not provide a file lock, which is common for network-mounted folders."
  - Internal reason (not shown; Cancel shows its own text): "the wait for its lock file was cancelled" (`CANCELLED_REASON`)

## pr-d-lock-diag-r1-deferred-minors

- Tier: build (PR D lock diagnostics, PR 42)
- Status: deferred-minor
- Owning phase: ownerless; M1 closed (Brian 2026-10-21 ratification batch, item 15)
- Source: whole-diff r1, `design/agent-reports/whole-diff-pr-d-lock-diag.md` (full text there); not fixed.
- M1 [build/wording] (a stable "no longer running" while the lock is still held is false; say the process the lock file names is gone and another process holds the lock) [closed by GREEN bb99587a4b5dc532ecbac63e262308a78675d449 on `fix/ratification-batch`, item 15], M2 [build] (Cancel racing take_lock leaves the flag set; E13's record wait then gives up silently; fails safe), M3 [build] (holder read can race set_len(0)+write; corrected on the next 100 ms read), N1 [build] (macOS host-name change shows "another computer"), N2 [build] (macOS proc_pidinfo partial size reads stale errno; treat as CannotTell): see the report.

## ci-g13-pre-merge-r1-deferred-minors

- Tier: CI / coordinator merge scripts (PR 45)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-ci-g13-pre-merge.md` (full text there); not fixed. I-1 and I-2 are folded in the coordinator's scripts (refugium-coordinator a48c3872).
- M-1 (G-13 dispatched even when CI failed), M-2 (dispatched run can be missed; refusal names the wrong cause), M-3 (merged tree never G-13'd when main has moved), M-4 (docs-only PR spends a G-13 run and is refused), N-1 (cancelled G-13 run reported as FAILED): see the report.

## ci-g13-dedicated-runner-r1-deferred-minors

- Tier: CI (PR 46)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-ci-g13-dedicated-runner.md` (full text there); not fixed.
- M1 (ci.yml comments say a stopped G-13 run "no longer touches this workspace"; false for branches without #46), M2 (three heavy jobs on a 16 GB VM until the 24 GB cold start), N1 (g13.yml line 11 still says its runners are ci.yml's): see the report.

## fix-ratification-batch-r1-deferred-minors

- Tier: GUI (PR 47)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff r1, `design/agent-reports/whole-diff-fix-ratification-batch.md` (full text there); not fixed.
- N1 (STOP 1's flipped doc comments run past the wrapping width; e.g. restore/run.rs:51-52, tests restore_check.rs, send.rs): see the report.

## walk2-fix-provisional

- Tier: spec text (UI draft 24 errata from D24-E13), built in the signet walk 2 fix PRs
- Owner: Brian (ratify, reword or switch)
- Status: owed-to-brian (each item below, except P-1 and P-3: ratified 2026-10-22, and P-28: ratified 2026-10-25)
- Owning phase: the walk-2 fix PR that writes the item (written and built there; a rewording or switch is a later build commit with its erratum)
- Source: signet walk 2 (`rw-d23-8-logs/signet-walk-live/findings.md`); `design/agent-reports/walk2-fix-spec-brief.md` (P-1 to P-21); PR 1's items written by `design/agent-reports/walk2-pr1-spec-author.md`. PRs 2 and 3 add their own items here (P-6 to P-17 and P-19 to P-21, and P-18's "Copy" buttons on summaries). PR 2's are P-6 to P-13, P-18c, P-19 and P-21 (`design/agent-reports/walk2-pr2-spec-author.md`), P-8b (`design/agent-reports/walk2-pr2-spec-r1-fold.md`) and P-8c (`design/agent-reports/walk2-pr2-spec-r2-fold.md`). PR 3's are P-7b, P-14 to P-17, P-18d, P-20, P-22 and P-23 (`design/agent-reports/walk2-pr3-spec-author.md`) and P-24 (`design/agent-reports/walk2-pr3-spec-r1-fold.md`). OP-1 to OP-20 are PR 1's plan's open points (`design/PLAN_walk2_pr1.md`), decided as UI erratum D24-E32 by an Opus agent under Brian's autonomy grant through PR 3 (2026-10-21; record `design/agent-reports/walk2-pr1-plan-decide.md`). PR 2's plan's OP-1 to OP-17 (`design/PLAN_walk2_pr2.md`; lines "OP-n [PR 2, …]" below) are decided as UI erratum D24-E33 the same way (record `design/agent-reports/walk2-pr2-plan-decide.md`); R1-1 [PR 2] is the plan review r1 fold's one open point, D24-E33 (18) (record `design/agent-reports/walk2-pr2-plan-r1-fold.md`). PR 3's plan's OP-1 to OP-9 (`design/PLAN_walk2_pr3.md`; lines "OP-n [PR 3, …]" below) are decided as UI erratum D24-E34 the same way (record `design/agent-reports/walk2-pr3-plan-decide.md`). P-25 to P-27 are UI erratum D24-E35's (a) (Brian 2026-10-25 ruled that mr's `warning: ` lines show above the "Show details" fold; where, as what text and without which line are the author's, `design/agent-reports/warnings-above-fold-spec-author.md`). P-28 is UI erratum D24-E35 (c)'s (Brian 2026-10-25, ruling on spec review r1 M-4, gave the note's text; record `design/agent-reports/warnings-above-fold-spec-r1-fold.md`).
- P-1 [PR 1, D24-E15, W-1] (ratified 2026-10-22, Brian: "These are approved"): the whole state texts of reasons U1 (no cookie file: start Core with `-signet` and `-server`; or, when it runs on signet without `-server`, restart it with `-server`; or put the network folder's `.cookie` of its `-datadir`, or its `-rpccookiefile`, in Cookie file; `-rpcpassword` writes none) and U1a (unreadable: the error's text, then one of three endings: a folder, a permission refusal, anything else). Recommendation: as written in §4.2.1. Known limits kept on purpose: the file name is spelled `signet/.cookie` with `/` on Windows too; a relative `-rpccookiefile` (under the network folder) is not spelled out; the text says "on the Node screen" also where Restore step 1 shows the same form; `-rpccookieperms` (Core 28.0 and later) is not named, so the advice works on Core 26.0 to 31.1. Switch: the texts in `refugium-node` `Reason::text()`.
- P-2 [PR 1, D24-E16, W-3] (owed-to-brian): the Connected line "Connected to Bitcoin Core <major>.<minor> on signet, synced to block <blocks>." and the labels "Continue to the start screen", "Continue to Create a setup", "Continue to Open a setup from its plates", "Continue to Balance", "Continue to Receive", "Continue to Send", focused after a Synced Connect on the Node screen. Recommendation: as written. Alternative: the line only, no button. Switch: the Connected line's and labels' constants in the build.
- P-3 [PR 1, D24-E17, W-34] (ratified 2026-10-22, Brian: "These are approved"): the Node form's list "Cookie files that worked before:" with "Use this file" and "Forget" per remembered path other than the field's. Recommendation: as written. Alternatives: remember silently with no list, or show the most recent only. Switch: the list's component in `ui/round/node.slint`.
- P-4 [PR 1, D24-E13, W-2/W-33] (owed-to-brian): the line "Network: signet" above the fields, and the signet challenge moved under "Show details" (closed at start). Recommendation: as written. Alternatives: no network line (the status bar's band already says Signet); the challenge shown as before, wrapped. Switch: `NodeForm` in `ui/round/node.slint`.
- P-5 [PR 1, D24-E17, W-34] (owed-to-brian): the first-run line "Refugium needs your Bitcoin Core node, running on signet on this computer. It did not find the node's cookie file where Bitcoin Core keeps it by default.", shown when nothing was remembered at start and the start-up try gave reason U1, until the next Connect starts. Recommendation: as written. Alternative: no line (U1's text alone). Switch: the line's constant and its flag in the build.
- P-18 [PR 1, D24-E30, W-42] (owed-to-brian): the scope of selectable text: values, state texts and notices, refusals and mr's panel text, each one block; titles, intros, labels, hints and button texts not selectable; secret fields and displays never. Recommendation: as written. Alternatives: every text on screen, titles and labels included (more Tab stops); values only. The "Copy" buttons on row-laid summaries are PRs 2 and 3's half of P-18. Switch: which components use `SelectableText` in `ui/round/`. On the Node form the blocks are named exactly (UI §5.5, review r1 I-3): Address's value, Sign in with's value, "Network: signet", the first-run line, Port's refusal, each remembered path, the state's text, the Connected line and the signet challenge line; the field notes and the running job's line are hints. Any other borderline text on a round screen is a stop to Brian.
- P-18b [PR 1, D24-E30, W-42; walk-2 PR 1 spec r1 I-1] (owed-to-brian): mouse selection on a page that scrolls. Pages keep `mouse-drag-pan-enabled` at its default, so a quick press-and-drag over a block pans the page and selects nothing; a press held still for half a second then dragged selects; double- and triple-click select a word and a paragraph; Tab then the select-all key selects a whole block; on a page that cannot scroll a drag selects at once. Why: Brian scrolls by dragging (walk 2: pages have no scroll bars, W-12, W-32), and the other choice takes that away. Recommendation: as written. Alternative: every round page sets `mouse-drag-pan-enabled: false`, so a drag always selects at once and the page scrolls only with the wheel and by Tab keeping a focused block in view. Switch: one property on each round page's `Flickable` (`RoundPage` in `ui/round/parts.slint`, `NodeScreen` in `node.slint`, Restore's in `restore.slint`).
- OP-1 [PR 1, D24-E32 (1); spec r1 M-2] (owed-to-brian): the start-up try ending while the Node screen is shown keeps the place "Continue to <place>" was given when the Node screen opened. Alternative: reset it (the start screen). Switch: `AppView::navigate` in refugium-view.
- OP-2 [PR 1, D24-E32 (2); spec r2 M-3] (owed-to-brian): the focus moves to "Continue to <place>" only when the Node screen is shown as the Connect gives Synced; after the holder left it, no focus moves, then or later. Alternative: move it when the Node screen is next shown. Switch: the Synced handling in mr-gui `node_screen.rs`.
- OP-3 [PR 1, D24-E32 (3); spec r1 M-3] (owed-to-brian): `cookie-paths` lines: written with `\n` after every line; read as Rust's `str::lines` reads (a `\r` before `\n` dropped, the last line with or without `\n`); blank, `\r`-holding and repeated lines skipped; a file that is not UTF-8 is unreadable; `\n` and `\r` are a path's line breaks. Alternative: any irregular line makes the file unreadable. Switch: `refugium_node::remembered::parse` and `render`.
- OP-4 [PR 1, D24-E32 (4); spec r2 M-4] (owed-to-brian): the Connected line's check mark is the app's `WizIcons.check` path `M5 12l5 5 9-10`, 14 px, `ice`, placed as an amber notice's icon; the text Plex Sans, `body-size`, `text`. Alternative: r2's `M5 12.5 L10 17.5 L19 7`. Switch: `ConnectedLine` in `ui/round/node.slint`.
- OP-5 [PR 1, D24-E32 (5); spec r2 M-1] (owed-to-brian): the status bar's block is outside the page: focusing it does not scroll the page (r2's fix text). Alternative: it reports its place as the page's blocks do. Switch: `SelectableText.in-page` on the `Footer`.
- OP-6 [PR 1, D24-E32 (6); spec r1 N-3] (owed-to-brian): a focused block shows the text cursor (it marks where Shift and the arrow keys start a selection); no code. Alternative: hide it (`text-cursor-width: 0px`). Switch: the three block components in `ui/round/parts.slint`.
- OP-7 [PR 1, D24-E32 (7)] (owed-to-brian): a list of amber notices is one block per notice, each with its icon. Alternative: one block for the list, an icon per line (fewer Tab stops, a new banded component). Switch: the `for` loops using `SelectableNotice`.
- OP-8 [PR 1, D24-E32 (8)] (owed-to-brian): a reason under a disabled button or choice is not a block (the control speaks it as its description). Alternative: a block (one more Tab stop per disabled control). Switch: the `Muted` reason elements.
- OP-9 [PR 1, D24-E32 (9)] (owed-to-brian): the running job's or an mr call's line is not a block anywhere (a hint, as on the Node form). Alternative: a block off the Node form. Switch: `MrWorking`, the inputs' reasons, the `Footer`'s job line, Send's "Building…".
- OP-10 [PR 1, D24-E32 (10)] (owed-to-brian): legend lines (under each panel, Create step 3's path legend) are not blocks. Alternative: part of the panel's block. Switch: `MrPanel`'s legend and Create step 3's.
- OP-11 [PR 1, D24-E32 (11)] (owed-to-brian): preset descriptions, the letter hint, Create step 5's mk1 note and Receive's "Shown until …" are not blocks. Alternative: notices (blocks). Switch: those `Muted`/`Body` elements.
- OP-12 [PR 1, D24-E32 (12)] (owed-to-brian): Balance's read line and Core line, and Send's saved lines (one block), are blocks; the elapsed-time lines are not (redrawn from the clock). Alternative: all hints. Switch: those elements in `balance.slint`, `send.slint`, `restore.slint`.
- OP-13 [PR 1, D24-E32 (13)] (owed-to-brian): Restore step 6's state name is not a block (a state's name). Alternative: a block. Switch: `restore.slint` step 6.
- OP-14 [PR 1, D24-E32 (14)] (owed-to-brian): Create step 5's plate-plan tokens, kit lines and checklist lines are one block per list; step 2's participant token and letter table are not blocks. Alternative: step 2's too. Switch: `create.slint` steps 2 and 5.
- OP-15 [PR 1, D24-E32 (15); spec r1 design concern] (owed-to-brian): Balance: each member's label one block, and its two amounts one block on one line (three spaces between): two Tab stops per member shown; Send's From list labels are control labels, not blocks. Alternative: the amounts as two blocks, as they are laid out today (three stops per member). Switch: `MemberRow` in `balance.slint`.
- OP-16 [PR 1, D24-E32 (16)] (owed-to-brian): the save dialog's replace question and the close question are not blocks. Alternative: blocks. Switch: `create.slint`, `send.slint` dialogs.
- OP-17 [PR 1, D24-E32 (17)] (owed-to-brian): the status bar's network band and tagline are not blocks. Alternative: blocks. Switch: `Footer` in `ui/shell.slint`.
- OP-18 [PR 1, D24-E32 (18)] (owed-to-brian): Create step 3's waiting path line and Send's "No member has confirmed funds yet." are not blocks (waiting texts). Alternative: state texts (blocks). Switch: those elements.
- OP-19 [PR 1, D24-E32 (19)] (owed-to-brian): "Network: signet" a note's look (Plex Sans, `body-min`, `text-muted`); the first-run line body text (Plex Sans, `body-size`, `text`), no icon, not amber; the list heading a field label's look, not a block. Alternative: the first-run line an amber notice. Switch: `NodeForm` in `ui/round/node.slint`.
- OP-20 [PR 1, D24-E32 (20); spec r1 N-4] (owed-to-brian): a remembered path's row: the path on its own line, as wide as the column, "Use this file" and "Forget" under it. Alternative: the buttons beside the path. Switch: `RememberedCookieFiles` in `ui/round/node.slint`.
- P-6 [PR 2, D24-E21, W-5/W-19/W-36] (owed-to-brian): Create's page titles and intros, §8.3 "Each step's page" (1 "Who can spend, and when?", 2 "Who holds each seat?", 3 "Bring each seat's public key", 4 "Check, then mint the card", 5 "What each kit gets"; step 1's intro says a setup has one shape in this version and Refugium can make it only while the holder has no other Refugium card, since another card puts its keys on the same paths; review r1 I-1 replaced "to use another shape as well, make another setup after this one", which invited a second card this version cannot mint, mr1 §7 `create`, PMD-2). Recommendation: as written. Alternative: the rail titles as page titles, no intro. Switch: the step texts in `refugium_view::create::texts`.
- P-7 [PR 2, D24-E22, W-35] (owed-to-brian): the preset cards' titles, blurbs, who-and-when lines and the `3of5-2heirs` heir-1 line (§8.3 "Step 1's cards"), mr's description kept verbatim on each card. Recommendation: as written. Alternative: mr's names and descriptions as the titles and blurbs (no composed text). Switch: the card data function in `refugium_view::create`.
- P-8 [PR 2, D24-E23, W-7/W-8/W-13/W-28] (owed-to-brian): step 2's instruction, the glance card's texts and columns, the seat names and Spends texts (owner-heir "Owner"/"Heir", "Key k of n", "Heir 1"/"Heir 2"; quorum seats "With any 1 other key, any time" / "With any 2 other keys, any time"), "Add a participant first.", the other gate texts (review r1 I-2 added "Tick the seeds <row title> keeps, or remove them."; review r2 I-1 added "Make one person the Creator: the one making this setup, who keeps a seed of it." and "Only one person can be the Creator: pick another role for <row title>."; the r2 fold's class sweep added P-8c's heir text) and the cleared-keys notice, one notice on steps 1 and 2 ("A change at step 1 cleared every key record at step 3: paste each again there." after a step 1 change; otherwise "A change cleared the key record of … at step 3: paste each again there.", review r1 I-4). Recommendation: as written. Alternative: "Seat 1" … numbering with the role in brackets. Switch: `refugium_view::create::seat_name` and the step 2 texts.
- P-8b [PR 2, D24-E23, W-28; review r1 I-4, decided in the r1 fold] (owed-to-brian): the cleared-keys notice's step 1 text reads "A change at step 1" where r1's fix text read "A change to the shape" (the slot table is also a step 1 change and clears every key field, §8.3 "Key fields after a change"), and a step 1 change after a step 2 notice replaces its text with the step 1 text (r1's fix decided only the other order). Recommendation: as written. Alternative: "A change to the shape" (wrong after a slot-table change); the step 2 text kept and "every seat" appended. Switch: the notice's texts in `refugium_view::create::texts`.
- P-8c [PR 2, D24-E23, W-15/W-16/W-25; decided in the r2 fold's class sweep] (owed-to-brian): a new step 2 gate rule, §8.3 "An heir's seeds": an Heir row whose ticked letters fill the Owner seat (`owner-heir`), two or more Key seats (`2of3-heir`) or three or more (`3of5-2heirs`) holds Continue with "An heir cannot keep seeds that spend at any time: <row title> keeps the seeds of <seat names>. Untick some of them, or pick another role for <row title>.", last in the first-of order, its notice under the row's ticks. Why: mr refuses such a kit ("heir … kit spends today" or "would hold every seat") only at Mint, after every key record is collected; the rule matched mr on all 580 Heir letter sets of every preset and slot table (run at mr 922027fe). Review r2's design concern placed these with W-25's Mint-refusal texts (PR 3); the fold brief's sweep rule (every refusal no gate stops before key records are collected gets a gate rule) moved them here. Recommendation: as written. Alternative: no gate, mr's text at Mint (PR 3's W-25 texts). Switch: the rule and its text in `CreateModel`'s step 2 gate.
- P-9 [PR 2, D24-E23, W-17] (owed-to-brian): the heir card mode label "How this heir's card is kept" and the Sealed, Open and Executor lines. Recommendation: as written (checked against mr1 §5c *Heir card modes*). Alternative: the mode names only, with mr's help text. Switch: the mode-line texts.
- P-10 [PR 2, D24-E23, W-9/W-10] (owed-to-brian): the letter help (once above the rows, with the wrong-letter consequence, run at mr 922027fe) and the letter table behind "Show the letter table". Recommendation: as written. Alternative: the help under each row's ticks. Switch: the help text and its place in `ui/round/create.slint`.
- P-11 [PR 2, D24-E24, W-10/W-20] (owed-to-brian): "Other Refugium cards" at step 3, its text, the tick "No other mr1 or md1 card of mine is on these paths" and Mint's wait "Mint waits for your answer about other cards (step 3)."; the tick changes no Minted card and no Save. The text says, after mr1 §7 `create`, that the question covers every card of the owner's on these paths whatever its keys, so an owner with an earlier Refugium card cannot mint another in this version (no sibling list, PMD-2). Recommendation: as written. Alternative: keep the tick at step 2 with the new text. Switch: the texts and the tick's place.
- P-12 [PR 2, D24-E24, W-22] (owed-to-brian): the key-record text at step 3 (the record's form with `REC0`'s example, export at the seat's path, no hardware wallet link this version), with no device menus (FOLLOWUPS `walk2-key-record-how-to`). Recommendation: as written. Alternative: none until a device route is verified. Switch: the step 3 text.
- P-13 [PR 2, D24-E25, W-27] (owed-to-brian): a new gate, one first-word tick per seat letter at step 4 ("Seed <L> (<holders>): its first word is between <first> and <last>"), Mint waiting with "Mint waits until you tick each seed's first-word check."; kept per letter; no effect on a Minted card or Save. Recommendation: as written (the one online mitigation of W-27; the holder's own check before the first deposit still refuses a wrong letter, run). Alternative: no gate, the text only. Switch: `mint_gate`'s order and the ticks in `refugium_view::create`.
- P-18c [PR 2, D24-E23, W-42] (owed-to-brian): P-18's "Copy" half for PR 2's one row-laid summary, step 2's "Your setup at a glance": a "Copy" button copying its plain text (title, one line per seat, the sentence under the rows), its texts not selectable blocks. Recommendation: as written. Alternative: each cell a selectable block (more Tab stops). Switch: the glance card in `ui/round/create.slint`.
- P-19 [PR 2, D24-E21, W-23/W-28] (owed-to-brian): the rail's note "Go back to any step you have reached: what you entered is kept, also through Back to start, until you close Refugium." and the per-step statuses done / needs attention with their rules. Recommendation: as written. Alternative: statuses without the note. Switch: `CreateModel::rail` and the rail texts.
- P-21 [PR 2, D24-E21, W-19/W-23] (owed-to-brian): the fixed action bar (Back to <rail title>, Continue to <rail title>, Mint on step 4, Mint secondary beside "Continue to Plate plan" once Minted, the disabled reason beside the button, step 1's "Pick a shape for this setup first."), labels from the rail's titles rather than the page titles (a question inside a button, "Continue to Who holds each seat?", reads as a broken sentence). Recommendation: as written. Alternative: page titles in the labels; the buttons at the page's end. Switch: `CreateScreen`'s bar and the label texts.
- OP-1 [PR 2, D24-E33 (1)] (owed-to-brian): the status bar's state name is Plex Sans 14 px, weight 500, `text` on this round's screens (the `Footer` with `round`); the stand-in shell's footers (dashboard, stand-in wizard) keep Plex Mono. Alternative: every `Footer` (eight more golden sets re-blessed). Switch: `Footer` in `ui/shell.slint`.
- OP-2 [PR 2, D24-E33 (2)] (owed-to-brian): an amber notice keeps its size: a state's or result's text 15 px (`body-size`), every other amber notice 14 px (`body-min`), step 2's gate notices and the cleared-keys notice included. Alternative: every amber notice on Create and Restore 15 px (§5.2's body row read literally). Switch: `SelectableNotice`'s `font-size` default and each instance's override in `ui/round/`.
- OP-3 [PR 2, D24-E33 (3)] (owed-to-brian): Restore step 2's "Card strings" field text Plex Mono 14 px, as every round field. Alternative: 15 px ("card strings 15 px"). Switch: that `GuardedField` in `ui/round/restore.slint`.
- OP-4 [PR 2, D24-E33 (4)] (owed-to-brian): the rail's step titles (Plex Sans 14 px, 600 current / 400 otherwise) and disc numerals (Cinzel 700 12 px) unchanged. Alternative: the concept's weights and colours (500 current; `#8FA8C8` otherwise). Switch: `RailBody` and `Disc` in `ui/wizard/parts.slint` (shared with the stand-in wizard).
- OP-5 [PR 2, D24-E33 (5)] (owed-to-brian): "line height ×1.55" / "×1.5" read as CSS (relative to the font size): Slint `line-height-factor` 1.55 / 1.3 and 1.5 / 1.3. Alternative: Slint's factor as written (lines 2.015 em and 1.95 em apart). Switch: `PageIntro` and `ShapeCard`'s blurb in `ui/round/`.
- OP-6 [PR 2, D24-E33 (6)] (owed-to-brian): 26 px under the page title on Restore's step pages (no intro). Alternative: the step's spacing, 18 px. Switch: `StepHead` in `ui/round/parts.slint`.
- OP-7 [PR 2, D24-E33 (7)] (owed-to-brian): a preset card's spoken description: blurb, each path line, the heir-1 line where shown, mr's description, joined by `\n`. Alternative: the blurb and mr's description only. Switch: `refugium_view::create::cards::preset_card`'s `spoken`.
- OP-8 [PR 2, D24-E33 (8); spec r1 M-4] (owed-to-brian): an heir whose mode names a row no longer an Executor keeps that mode, with no pill chosen and no mode line; the pill is chosen again if that row is an Executor again; step 3's path call shows mr's refusal ("the executor names no helper role", run at mr 922027fe) until a mode is picked. Alternative: the mode falls back to Sealed. Switch: `CreateModel`'s heir modes and `create_round.rs`'s mode pills.
- OP-9 [PR 2, D24-E33 (9); spec r1 M-5] (owed-to-brian): Guided's disabled-letter reasons under the seat block, one line per disabled letter in letter order, each naming the first seat in seat order that chose it. Alternative: one line only (the first disabled letter). Switch: `CreateModel::seat_choices`' reasons and `SeatPicker`.
- OP-10 [PR 2, D24-E33 (10); spec r2 M-3] (owed-to-brian): only a step 1 change that clears a key field holding text replaces a step 2 cleared-keys notice with the step 1 text; one that clears none leaves it. Alternative: every step 1 change replaces it (the text then says step 1 cleared records it did not). Switch: `CreateModel::cleared_notice`.
- OP-11 [PR 2, D24-E33 (11); spec r1 M-3] (owed-to-brian): "Other Refugium cards" (title, text, tick) last on step 3 whatever the path line shows (r1's fix text). Alternative: shown only beside the paths. Switch: `OtherCards`' place in `Step3`.
- OP-12 [PR 2, D24-E33 (12)] (owed-to-brian): a seat block's Path line: "Path:" a field label (not a block), the path alone a Plex Mono block 8 px to its right. Alternative: the whole line one block in Plex Mono or Plex Sans. Switch: `KeySeatBlock` in `ui/round/create.slint`.
- OP-13 [PR 2, D24-E33 (13)] (owed-to-brian): the glance card's columns as the concept's seat table: Seed 64 px; Seat, Spends, Held by 2 : 1.4 : 2 of the rest; 16 px between columns; cells wrap. Alternative: equal quarters. Switch: `GlanceCard` in `ui/round/create.slint`.
- OP-14 [PR 2, D24-E33 (14)] (owed-to-brian): pills that do not fit one line wrap (role, heir-mode, seed and slot-table pills), left-aligned, 8 px apart along and between lines (`FlexboxLayout`). Alternative: one line, clipped or scrolled. Switch: the pill rows in `ui/round/create.slint`.
- OP-15 [PR 2, D24-E33 (15)] (owed-to-brian): "What mr printed" a section title (Cinzel 19 px) everywhere the panel shows, Balance, Receive and Send included. Alternative: 19 px on Create and Restore only (a size property on `MrPanel`). Switch: `MrPanel` in `ui/round/parts.slint`.
- OP-16 [PR 2, D24-E33 (16)] (owed-to-brian): pressing a seat's chosen seed pill again does nothing and is no change. Alternative: it unchooses the seed (and clears the seat's key field). Switch: `CreateModel::choose_seat_seed`.
- OP-17 [PR 2, D24-E33 (17)] (owed-to-brian): Create step 5's "<token>: <name>" block Plex Sans 14 px `text`. Alternative: Plex Mono as before (the token is mr's). Switch: `create-plate-plan` in `ui/round/create.slint`.
- R1-1 [PR 2, D24-E33 (18)] (owed-to-brian): a tick's check mark (the "✓" a ticked box draws) keeps its look, Plex Sans 14 px 400 `on-frost`; `round_type_roles` lists it among the looks it accepts. Why: it is the box's mark, not a text of §5.2's table (plan review r1 I-4 found it in no listed look). Alternative: the body role (Plex Sans 15 px), or an icon in place of the glyph. Switch: `TickBox`'s check mark `Text` in `ui/round/create.slint`.
- P-7b [PR 3, D24-E20, W-6] (owed-to-brian): mr's preset description moves off each step 1 card (and out of its spoken description) into step 1's "Show details", which holds "<mr's name>: <mr's description>" per offered preset and, with a `3of5-2heirs` card, the sentence that heir 1's wait is 65,535 blocks, "<W>" as Refugium writes it (rounded down) and "about 410 days" as mr writes it (settles `walk2-pr2-spec-r1-deferred-minors` M-2). mr's privacy and heir-1 notes are not public in mr-codec 922027fe, so step 3's "Show details" (the path call's panel) holds them. Recommendation: as written. Alternative: mr's description kept on each card (PR 2's) with the sentence added under the `3of5-2heirs` card. Switch: the step 1 card data and the details lines in `refugium_view::create`. Seen again by the 2026-11-06 2-of-3 walk (coordinator `agent-reports/walk-mrgui-2of3-heirs-emergency.md` N-1, shot 06-details.png: "owner-heir: the owner spends any time, the heir after the epoch deadline" on a Build my own screen); architect walk-2of3 Q4 folds it here, no separate entry.
- P-14 [PR 3, D24-E26, W-25] (owed-to-brian): a refused Mint's lead, "mr refused to mint this card." and, for the first failure line matching one of five rows (a record at another path; one seed's records on two seats with different letters; two seeds on one letter; one seed inside a quorum, `--same-seed`; a kit letter no seat uses), a plain lead with seat names and row titles, and the reason "Correct it at step <n>, then press Mint again." Recommendation: as written (each row's line run at mr 922027fe). Alternative: mr's failure lines only, as draft 24. Switch: the lead table function in `refugium_view::create` and its use in step 4's refusal and "This Mint was refused".
- P-15 [PR 3, D24-E27, W-26/W-29/W-30/W-31] (owed-to-brian): the Minted section first on step 4, shown from the page's top: "Card minted" with "Set <set id>, minted at block <h>.", the values, "Who can spend, and when" (step 1's lines at the Mint's tip, with seat names), "To do before the first deposit" (save, one check per seat from mr's "typed, not checked against a seed" lines, engrave and the checklist; never amber), warnings in amber without mr's set-end line, the placeholder legend under "Show details". Recommendation: as written. Alternatives: mr's seat lines in amber above the panel and every warning shown (draft 24); the set-end line kept. Switch: `MintedView` and step 4's Minted part in `ui/round/create.slint`.
- P-16 [PR 3, D24-E27, W-39/W-40] (owed-to-brian): "Keep a copy" and its text (what the file holds, no seed, no names, keep it as the kits), "Saved to <path>." after a save, the dialog's `kit-notes-<set id>.txt`. Recommendation: as written. Alternative: `kit-notes.txt` and no line (draft 24). Switch: the save's default name function and the Keep-a-copy texts.
- P-17 [PR 3, D24-E28, W-41] (owed-to-brian): step 5's kit cards (title "<row title>'s kit", "<role> · <token> in mr's text", MR1/MS1/MK1 tiles, a solid `heir` bag outline and "SEALED" for a sealed kit since Slint 1.18.1 draws no dashed stroke, the executor-mode line, the count line, "Show this kit's notes"), "Plates to engrave: <total>", the checklist and mr's other plate lines behind disclosures, the end note on the page, "Save as text file…" in step 5's bar; the "<token>: <name>" lines gone. Recommendation: as written. Alternative: mr's plate lines verbatim under disclosures, no cards (draft 24 plus W-41's disclosures). Switch: `Step5` in `refugium_view::create` and `Step5` in `ui/round/create.slint`.
- P-18d [PR 3, D24-E25/E27/E28, W-42] (owed-to-brian): P-18's half for PR 3's summaries: "What Mint makes" copied by its "Copy" button, its texts not blocks; Minted's "Who can spend, and when" lines one block; each to-do its own block with its mark; a kit card's tiles and texts not blocks (its notes are). Recommendation: as written. Alternative: each cell a block (more Tab stops). Switch: the summary card and the Minted section in `ui/round/create.slint`.
- P-20 [PR 3, D24-E29, W-21/W-39] (owed-to-brian): Create's legend lines: before Minted "`--keys` is the Key record field of each seat at step 3."; on Minted, `--keys`, `--seat-check`, `--digest` and `--set-id` "(in the kit notes): …" lines. Recommendation: as written. Alternative: §4.1.1's lines (which name fields Create lacks). Switch: `refugium_view::mr_panel::legend_line`'s contexts.
- P-22 [PR 3, D24-E25, W-24/W-31] (owed-to-brian): step 4's "What Mint makes" before Mint: the preset's title and lines at the session tip, a seat table (Seat, Seed, Held by, Key record: the record's fingerprint, "mk1 plate", "entered (mr reads it at Mint)" or "not yet", read from the field's text only, review r1 I-1), each heir's card mode, "Mint makes one card (mr1) and the kit notes of each person at step 2: <k> kits.", and Copy; replaced by the Minted section once Minted. Recommendation: as written. Alternative: the summary also shown while Minted, above the Minted section. Switch: the summary function in `refugium_view::create`.
- P-23 [PR 3, D24-E20, W-6/W-21/W-26] (owed-to-brian): Create's "Show details" disclosures (steps 1, 3 and 4; step 5's named disclosures): closed when Refugium starts, each keeping its state for the session, also while its content changes; every panel of steps 3 and 4 inside one with its legend; step 3's path call panel (every line it printed) in place of mr's line under "Export each seat's key at this path"; "Path: see Show details" when mr's line gives a seat no path. Recommendation: as written (the Node form's and the letter table's disclosures behave so). Alternative: a disclosure closes when its content is cleared (the brief's first text). Switch: the disclosure states in `CreateBridge` / `CreateModel`.
- P-24 [PR 3, D24-E27, review r1 I-3] (owed-to-brian): on a Minted card, step 4's order after the Minted section: the first-word checks, the node line, the working line and the job line, the consents and the Guided consent text, then "This Mint was refused" (§8.3 "What step 4 shows from the `Outcome`"). The review fixed only the order before Minted; this keeps the same order under the Minted section, so row 4's "tick `--same-seed` above" holds in both states. Recommendation: as written. Alternative: the node, working and job lines above the Minted section (where a Mint's progress is seen without scrolling). Switch: the order of `Step4`'s parts in `ui/round/create.slint`.
- STOP2-1 [PR 2, D24-E33 (19)] (owed-to-brian): in mr's text shown in Plex Mono (the "What mr printed" panel, its block and its "Copy all"), "Δ" (U+0394) is shown and copied as "∆" (U+2206), Plex Mono's same glyph; nothing else changes. Why: no IBM Plex Mono release maps U+0394 (2.3 shipped; 2.005, `@ibm/plex-mono` 2.5.0, checked 2026-10-22), and G-18 forbids a fallback face (record `design/agent-reports/walk2-pr2-stop-2-ruling.md`). Alternatives: a renamed Plex Mono with U+0394 added (the OFL's reserved name "Plex"; a G-3 change), or mr printing "delta" in place of "Δ" (a mnemonic-refugium change, after which the substitute goes). Switch: `refugium_view::mr_panel::MONO_SUBSTITUTES`.
- OP-1 [PR 3, D24-E34 (1); spec r2 N-1] (owed-to-brian): step 1's heir-1 wait line shown as written between its outer quotes, `<W>` filled, its inner double quotes and backticks shown; "(§5.4)" leaves the shown text. Alternative: no inner quotes and no backticks (plain words). Switch: `create::texts::HEIR1_WAIT_SENTENCE`.
- OP-2 [PR 3, D24-E34 (2)] (owed-to-brian): the card tile's mark "◊" (U+25CA), Cinzel 700 20 px, in place of the concept's "◈" (U+25C8), which no shipped face maps. Alternative: no mark on the card tile (its kind "MR1" alone). Switch: `create::texts::CARD_MARK`.
- OP-3 [PR 3, D24-E34 (3)] (owed-to-brian): in a sealed kit the bag (card, then key tiles) first, the seed tiles after it in mr's order, their tops level with the bag's tiles. Alternative: the seed tiles before the bag (mr's order kept for the card, broken for the keys). Switch: `KitCardView`'s tile row in `ui/round/create.slint`.
- OP-4 [PR 3, D24-E34 (4)] (owed-to-brian): a kit card is a `groupbox`, labelled by its title, its description the role line, the tag or the no-card line and the count line joined by `\n`; no Tab stop; a plain "Kit" card has no description. Alternative: accessible role `text` (a leaf, as `StepKicker`). Switch: `kits::KitCard.spoken` and `KitCardView`'s accessible properties.
- OP-5 [PR 3, D24-E34 (5)] (owed-to-brian): "What Mint makes"' Seat, Seed and Held by cells and the Key record cells "not yet" and "mk1 plate" in the glance card's cell look, Plex Sans 14 px 400 `text`. Alternative: "not yet" and "mk1 plate" in the hint role (`text-muted`). Switch: `MintSummaryCard` in `ui/round/create.slint`.
- OP-6 [PR 3, D24-E34 (6)] (owed-to-brian): an heir whose mode is `HeirCard::Executor(None)` shows "<row title>'s card: no way of keeping it is chosen (step 2)", as a mode naming a row that is no longer an Executor (both send `executor:` naming no helper, which mr refuses). Alternative: no line for that heir. Switch: `create::summary`'s heir lines.
- OP-7 [PR 3, D24-E34 (7)] (owed-to-brian): a Minted seat line whose seat <j> this setup lacks, or whose letter <L> no kit holds, is a to-do as the line itself, verbatim (what mr printed). Alternative: a check line naming "seat <j>". Switch: `create::minted::todo_line`.
- OP-8 [PR 3, D24-E34 (8)] (owed-to-brian): the "SEALED" tag in Plex Sans (as step 1's "Selected" chip, whose values it has). Alternative: Plex Mono, as the concept draws it. Switch: the tag `Text` in `KitCardView`.
- OP-9 [PR 3, D24-E34 (9)] (owed-to-brian): a Mint that gives Minted puts the page where a step opens (`to-step-top()`: the step's first line at the top of the view; a narrow window's stacked rail out of view above it). Alternative: the page's own top (`content-y` 0, the rail first on a narrow window). Switch: `CreateScreen`'s `changed CreateBridge.minted-count` handler.
- P-25 [D24-E35 (a)] (owed-to-brian): where a result's warning lines stand: outside its "Show details", directly above the button, after the result's other parts: on step 3 under the last seat block (mr's path line) or under the heading and failure lines or usage text (any other result); on step 4 under the reason line (code 1) or the usage text (code 2), before Minted and under "This Mint was refused". Recommendation: as written (Minted's item 5 also stands after the plain parts; the line sits beside the disclosure that holds it in context). Alternative: first in each result (above the seat blocks on step 3, above the lead of a refusal). Switch: the order of the parts in `Step3` and `Step4` of `ui/round/create.slint`.
- P-26 [D24-E35 (a)] (owed-to-brian): each warning line is mr's whole line verbatim, `warning: ` included, its own selectable block spoken as its text, with Minted's item 5 look (an amber notice at `body-min`: IBM Plex Sans 14 px, 400, `amber`, the warning icon), and stays in the panel too. Recommendation: as written (the icon has no accessible text, so the prefix is what says it is mr's warning; the failure lines keep `mr: `). Alternatives: the prefix dropped (the icon marks it); Plex Mono (mr's verbatim text). Switch: the warning-line filter in `refugium_view::create` (shared with `MintedView::warnings`) and the lines' `SelectableNotice` in `ui/round/create.slint`.
- P-27 [D24-E35 (a)] (owed-to-brian): mr's set-end line (§8.3 Minted item 5's pattern) stays only in the panel at step 3 and at a refused or usage Mint, as on Minted. Recommendation: as written (one filter for every place; the line says the set ends after the year 9999). Alternative: every `warning: ` line shown (the ruling's letter). No refusal or path call run here printed it (mr 922027fe, 2026-10-25: the path call, row 1's and row 4's refusals, slot tables `none` and `classic`, heights 100 and 324,700), so this decides an unseen case. Switch: `minted::is_set_end` in the warning-line filter.
- P-28 [D24-E35 (c)] (ratified 2026-10-25, Brian: "One note under last tip warning in each block"): on Create, at each place that shows mr's tip warning lines outside a disclosure (step 3, step 4 before Minted, "This Mint was refused", and Minted's item 5), one fixed note, once, directly under the last tip warning line there (Brian 2026-10-25: "One note under last tip warning in each block") in the hint role, not a selectable block: "In Refugium the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this warning is unexpected, let the node finish syncing and check that it is on the right network, then press Connect again." Recommendation: as written (Brian's text; mr's line stays verbatim, P-26). Alternatives: one note under each tip warning line (Brian 2026-10-25 ruled one per place instead); a legend line under the panel instead. Switch: the tip-warning note in `refugium_view::create`'s warning-line filter and the note's element in `ui/round/create.slint`.

## walk2-pr2-build-stop-2-deferred-minors

- Tier: mr's printed text (cross-repo: mnemonic-refugium) and the app's fonts (framework G-3)
- Status: deferred-minor
- Owning phase: ownerless
- Source: `design/agent-reports/walk2-pr2-stop-2-ruling.md` (STOP 2 ruling, item 1).
- M (STOP 2 ruling): mr 922027fe's printed text holds two more characters IBM Plex Mono does not map and has no same-glyph code point for: "σ" (U+03C3) in the refusals `malformed: σ_base is 0 on an addendum card` (`crates/mr-codec/src/error.rs:3362`) and `σ_base <x> of card <card> is not the chain's next slot …` (`crates/mr-codec/src/chain_text.rs:29`, `:38`), and "⁺" (U+207A, which Plex Sans lacks too) in `P⁺ is <n> bits long; total_bits is at most 20,480 (spec §3)` (`error.rs:3699`). Each is a refusal (fails closed) that a holder reaches only with a crafted card or an addendum set; its panel line would take a host fallback face or show a missing glyph. Fix when one becomes reachable: mr's text in ASCII ("sigma_base", "P+"; companion in mnemonic-refugium), or a face that maps them (G-3).

## walk2-key-record-how-to

- Tier: spec text (UI §8.3 "The path for each seat", the key-record text, D24-E24)
- Owner: Brian (a device route to verify, or none)
- Status: owed-to-brian
- Owning phase: a later walk-2 spec PR or the next walk (no PR of the three needs it)
- Source: signet walk 2 W-22; `design/agent-reports/walk2-fix-spec-brief.md` P-12; `design/agent-reports/walk2-pr2-spec-author.md`.
- Step 3 says what a key record looks like and that it is exported at the seat's path, but names no device menu: §4.3 says keys there come over USB only, and no Coldcard (or other) menu route that exports a `[fingerprint/path]tpub` record at `m/270028'/1'/<j>'` has been verified on a device. Recommendation: verify one route on a signet Coldcard (and any second device Brian uses) and add it as a "How to export it" disclosure; until then the text stays device-neutral.

## walk2-pr2-build-deferred-minors

- Tier: build tests and screens (walk-2 PR 2)
- Status: deferred-minor
- Owning phase: ownerless
- Source: the walk-2 PR 2 build, `design/agent-reports/walk2-pr2-build.md`.
- M-1: `round_type_roles` sees "What mr printed" on Create, Restore and Receive only: Balance shows no panel, and Send shows one only after a refused Build, which the tour does not reach. The title is one component's (`MrPanel`, D24-E33 (15)), so Send's is drawn the same way; a refused-Build scenario in the test would check it there too.
- M-2: the action bar's reason line (`ActionBar`'s `beside` Text) stays in the tree as an accessible text with an empty label while no button is disabled (seen as `Text ""` in walk1_n3's report at the STOP 3 candidate); Slint 1.18.1's `accessible-role` must be a constant, so it cannot be made `none` while empty. Not a Tab stop and not drawn; a screen reader may meet an empty text.
- M-3 (whole-diff r1 M-1, `design/agent-reports/whole-diff-walk2-pr2.md`): the cleared-keys notice can name no seat: `cleared_notice` drops seat indices at or past the current preset's seat count, so a shrinking preset change that clears no text leaves "A change cleared the key record of  at step 3: paste each again there." (empty list). Spec does not decide this case; no wrong card or binding.

## walk2-pr2-build-impact

- Tier: build (signet walk 2 fix PR 2, from the UI spec's "Build impact (walk-2 PR 2)" list)
- Owner: the walk-2 PR 2 build implementer
- Status: closed (each item below by its GREEN commit: S4 ec16336 items 1 and 2, S5 f70f5df item 3, S6 93ec18c item 4, S7 afa9f85 item 5, S8 03fd67d items 6 and 7)
- Owning phase: walk-2 PR 2's build
- Source: `design/SPEC_ui_refugium_wallet.md` header, "Build impact (walk-2 PR 2)"; `design/agent-reports/walk2-pr2-spec-author.md`.
- 1 [D24-E18] (closed (ec16336)): Roman numerals in Create's (I to IX) and Restore's (I to VI) rail discs; each step page's kicker "STEP <Roman> OF IX" / "OF VI", spoken "Step <n> of 9" / "of 6"; rail rows still spoken with Arabic numbers.
- 2 [D24-E19] (closed (ec16336)): §5.2's type roles on every round screen and the status bar (kicker, 34 px page titles, intros, 19 px section and card titles, Plex Mono for values and mr's verbatim text only); `#8FA8C8` kicker on the page's ground; step 2's Name field, the Node form's Sign in with value and the status bar's state name in Plex Sans; the font test walks the round screens.
- 3 [D24-E21] (closed (f70f5df)): Create's page titles and intros; the action bar outside the page's scroll (Back, Continue or Mint, Mint secondary once Minted, the disabled reason beside the button or on its own line under 160 px of room), the in-page Continue buttons and Mint gone; the rail's note and each reached step's done / needs-attention status by §8.3's rules.
- 4 [D24-E22] (closed (93ec18c)): step 1's preset cards (radio buttons, frame at rest, selected ground, border, glow and "Selected" chip, title, blurb, lines with dots, the 3of5 heir-1 line, mr's description), the cards-per-row rule, the detail switch's pill group, framed slot-table pills; `<D>` and `<W>` from `format::when` and `format::wait_text` at the session tip.
- 5 [D24-E23] (closed (afa9f85)): step 2 as §8.3 "Step 2's page": the glance card with its Copy, one Creator row at start, row titles, framed role and mode pills, the quiet Remove, the letter help once and "Show the letter table", Executor rows without ticks (taking the role unticks), the heir card mode lines, seat pickers among the kits' letters (the letter field and `LETTER_REFUSAL` gone; Guided's disabled letters), seat names and Spends texts, step 2's gate with its eight texts (review r1 I-2 added "Tick the seeds <row title> keeps, or remove them.": every row but an Executor's needs a ticked letter before step 3 opens; review r2 I-1 added exactly one Creator, two texts; the r2 fold added P-8c's heir rule and text, "An heir's seeds"; step 2's rail status follows the gate), a seat's seed cleared when its letter stops being held by any kit, a row's removal and the Executor role included (review r2 I-2) and the amber notices under items, the cleared-keys notice shown on both steps 1 and 2 with its step 1 and step 2 texts (review r1 I-4); existing pins of "Seat @j's seed letter", `LETTER_HINT` and `LETTER_REFUSAL` rewritten in the RED commit that changes them.
- 6 [D24-E24] (closed (03fd67d)): step 3's seat blocks (seat line, Path parsed from mr's line, "Key record"), the key-record text, mr's line under the blocks, "Other Refugium cards" with its tick (`SIBLING_TICK`'s new text), the path call always sending `no_other_cards_on_these_paths` = true, the tick no longer a change (no card clear), Mint's other-cards wait first after the job line.
- 7 [D24-E25] (closed (03fd67d)): step 4's first-word ticks, one per seat letter in first-use order, kept per letter, Mint's wait for them after the other-cards wait; neither tick changes a Minted card or Save.

## walk2-pr4-build-impact

- Tier: build (signet walk 2 fix PR 4, from the UI spec's "Build impact (walk-2 PR 4)" list)
- Owner: the walk-2 PR 4 build implementer
- Status: closed (each item below by its GREEN commit, build PR #60)
- Owning phase: walk-2 PR 4's build
- Source: `design/SPEC_ui_refugium_wallet.md` header, "Build impact (walk-2 PR 4)" (erratum D24-E31, W-38); `design/agent-reports/walk2-pr4-spec-author.md`; diagnosis `design/agent-reports/walk2-pr4-w38-diagnose.md` on branch `reports/walk2-pr4-w38-diagnose` (3f9f9a6), whose `w38_*` rows, `tests/w38_xvfb.rs` and `scripts/w38-xvfb-diag.sh` the build takes.
- 1 [D24-E31] (closed (65488fe)): `crates/mr-gui/src/modifiers.rs` with `releases_for(state, apple)`, `resync(window, state)` (releases only, never a press) and the debug-only `resync_record()`; row `modifiers_releases_for_each_state` (`crates/mr-gui/tests/modifiers.rs`), the ten cases the spec's item 1 gives.
- 2 [D24-E31] (closed (65488fe)): `child::arm_first_frame_signal` installs one winit event filter on every window it arms, for every renderer: `ModifiersChanged` calls `modifiers::resync`; the software first-frame branch kept in the same filter; `Propagate` always; every row of `tests/xvfb.rs` unchanged and green.
- 3 [D24-E31] (closed (65488fe)): the three `w38_*` rows of 3f9f9a6 in `round_screens.rs`, `w38_event_stream_shift_release_dropped_tab_forward` un-ignored, with helpers `w38_mods` and `w38_backtab` and the platform's reports (`w38_mods`) in `w38_shift_tab` and after the RED row's second Shift press; assertions unchanged.
- 4 [D24-E31] (closed (65488fe)): rows `w38_event_stream_shift_r_release_dropped_tab_forward`, `w38_event_stream_ctrl_release_dropped_tab_forward` (Control and ControlR), `w38_event_stream_alt_release_dropped_tab_forward` and `w38_event_stream_super_release_dropped_tab_forward` (Meta and MetaR), as the spec's item 4 gives them.
- 5 [D24-E31] (closed (65488fe)): row `w38_event_stream_held_modifier_kept`, steps (a) to (f) as the spec's item 5 gives them (no press from a report; no release of a key reported held).
- 6 [D24-E31] (closed (65488fe)): rows `w38_real_x11_filter_wired_femtovg` and `w38_real_x11_filter_wired_software` in `tests/w38_xvfb.rs` (the product's filter through `arm_first_frame_signal`, real `xdotool` keys under Xvfb, `resync_record()` holding SHIFT then empty, and Brian's Tab form on Start, Brian 2026-10-25, OP-1 (B): Tab to stop 1, then 1. Tab -> stop 2, 2. Tab -> stop 3, 3. Shift+Tab -> stop 2, 4. Tab -> stop 3, the focused stop asserted after every key); `scripts/w38-xvfb-diag.sh` reads `$W38_XDOTOOL` and runs one test at a time; the flake's `xvfb` shell provides `xdotool` and `W38_XDOTOOL`; CI's `xvfb` job runs the script (a CI and flake change, said in the build PR).

## slint-modifier-release-upstream

- Tier: upstream report (slint-ui/slint; filed)
- Status: filed: https://github.com/slint-ui/slint/issues/14429 (2026-10-25; Slint master 8e5a10b5 re-checked first: no change to `i-slint-backend-winit` or `i-slint-common` `key_codes.rs` since 592a25e3)
- Owning phase: ownerless
- Source: `design/agent-reports/walk2-pr4-spec-author.md` § "Draft upstream issue" (the text to file); diagnosis `design/agent-reports/walk2-pr4-w38-diagnose.md` §2 and §4 option 3 (branch `reports/walk2-pr4-w38-diagnose`, 3f9f9a6).
- Ask: report to Slint that i-slint-backend-winit 1.18.1 (the latest release; and master at 592a25e3, 2026-10-25) drops a modifier release winit names by its level-2 keysym (Shift's release named `Caps_Lock` under xkb option `shift:both_capslock_cancel`, Alt's `ISO_Next_Group` under `grp:alts_toggle`), since `CapsLock` has no winit mapping and the backend never reads `WindowEvent::ModifiersChanged`, so the modifier stays held until focus loss. Nearest existing issue: slint-ui/slint #6263 (closed; a window closed while a key was held). Filing is Brian's call; nobody files it without his word.
- Done when: an issue is filed (link here) or Brian declines. Done: filed as slint-ui/slint #14429 (closed in the D24-E35 + E31 plan commit). D24-E31's resync stays after any upstream fix: it is harmless when Slint already agrees, and it is dropped only by a later erratum.

## walk2-pr3-build-impact

- Tier: build (signet walk 2 fix PR 3, from the UI spec's "Build impact (walk-2 PR 3)" list)
- Owner: the walk-2 PR 3 build implementer
- Status: closed (each item below by its GREEN commit, build PR #56)
- Owning phase: walk-2 PR 3's build
- Source: `design/SPEC_ui_refugium_wallet.md` header, "Build impact (walk-2 PR 3)"; `design/agent-reports/walk2-pr3-spec-author.md`.
- 1 [D24-E20] (closed (ee08048)): the "Show details" disclosures of Create steps 1, 3, 4 and 5, each closed when Refugium starts and keeping its state for the session; every panel "What mr printed" of steps 3 and 4 inside one, with its legend lines.
- 2 [D24-E20, W-6] (closed (92adcd5)): step 1's cards without mr's description (their spoken description too); step 1's "Show details" with mr's names and descriptions and the heir-1 wait sentence.
- 3 [D24-E20, W-21] (closed (92adcd5)): step 3's path call panel, every line it printed, under "Show details" in place of mr's line under its heading; "Path: see Show details" for a seat mr's line gives no path for; step 3's other results without step 4's lead.
- 4 [D24-E25] (closed (373f219)): step 4's "What Mint makes" with its Copy, before Mint and not while a card is Minted; the first-word checks under it (after the Minted section once a card is Minted).
- 5 [D24-E26] (closed (17de98c)): a refused Mint's lead, "mr refused to mint this card." and the five rows' texts, and "Correct it at step <n>, then press Mint again.", on a first Mint and on a re-Mint.
- 6 [D24-E27] (closed (17de98c)): the Minted section in its order (headline, set line, values, "Who can spend, and when", the to-do list in place of the amber seat lines and the Minted text, warnings without the set-end line, "Keep a copy", "Show details" with the placeholder legend), shown from the page's top when a Mint gives Minted.
- 7 [D24-E27] (closed (17de98c)): the save dialog's `kit-notes-<set id>.txt` and the "Saved to <path>." line.
- 8 [D24-E28] (closed (ee08048)): step 5's kit cards (title, role and token, tiles, the bag's outline and tag, the executor line, the count line, "Show this kit's notes"), the plate total, the mk1 note, the closing checklist and mr's other lines behind disclosures, the end note, Save in step 5's bar; the "<token>: <name>" lines gone.
- 9 [D24-E29] (closed (17de98c)): Create's legend lines, before Minted and on Minted.
- 10 [D24-E25, D24-E27, review r1 I-1/I-3] (closed (17de98c)): "What Mint makes"'s Key record column read from `KeyField::record()` (fingerprint, "mk1 plate", "entered (mr reads it at Mint)" or "not yet"); step 4's order before Minted (intro, "What Mint makes", first-word checks, node, working and job lines, consents and Guided consent text, then a code 1 or 2 result) and on Minted (the Minted section first, then the same parts, then "This Mint was refused").
- 11 [D24-E27, review r1 I-2] (closed (17de98c)): the Mint request's tip (`height`, `time`) kept with the Minted card, read by the set line and "Who can spend, and when"; a refused re-Mint changes neither, nor the to-do list, "Keep a copy" or "Saved to".
- 12 [D24-E28, review r2 I-1] (closed (ee08048)): a kit card's plate count beside its title and its count line in the singular when the kit holds one plate ("1 plate", "1 plate: ", e.g. an executor-mode heir's kit: "1 plate: seed plate P"); the no-card line and that plate count not selectable blocks.

## d24-e35-build-impact

- Tier: build (UI erratum D24-E35, from the UI spec's "Build impact (D24-E35)" list)
- Owner: the D24-E35 build implementer
- Status: closed (each item below by its GREEN commit, build PR #60)
- Owning phase: D24-E35's build
- Source: `design/SPEC_ui_refugium_wallet.md` header, "Build impact (D24-E35)"; `design/agent-reports/warnings-above-fold-spec-author.md`. D24-E35 (b) has no item: built in walk-2 PR 3 (S3, row `create_step1_change_clears_shown`).
- 1 [D24-E35 (a), places 1 and 2] (closed (e6b6eb3)): step 3's warning lines directly above step 3's "Show details" button, under the seat blocks (mr's path line) and under the heading and failure lines or usage text (any other result); rows `create_step3_warnings_above_details` (refugium-view) and `create_step3_warnings_on_screen` (mr-gui), as the spec's item 1 gives them.
- 2 [D24-E35 (a), places 3 and 4] (closed (e6b6eb3)): step 4's warning lines before Minted, between the reason line and "Show details" (code 1) and between the usage text and "Show details" (code 2); rows `create_refused_warnings_above_details` (refugium-view; the test's `Fake::Usage` gains a `warning: ` line) and `create_refused_warnings_on_screen` (mr-gui).
- 3 [D24-E35 (a), place 5] (closed (e6b6eb3)): "This Mint was refused"'s warning lines between its reason line and its own "Show details", the Minted section's item 5 lines unchanged; row `create_remint_refused_warnings_on_screen` (mr-gui, `refused_remint()`'s steps with every tip at height 100).
- 4 [D24-E35 (a)] (closed (e6b6eb3)): existing tests extended: `round_screens_selectable_blocks`'s `expected_blocks` (the new blocks on steps 3 and 4, open or closed), `round_blocks_keep_their_look`'s `LOOKS_S5B` (one row per new element id, `create-warning`'s look), `step3_path_line_panel`'s `PathLine::Paths` pattern if the variant gains a field.
- 5 [D24-E35 (a), place 2] (closed (c25e44e)): step 3's warning lines for a result that is not mr's path line on screen; row `create_step3_other_warnings_on_screen` (mr-gui), with the scripted path call result the plan names (mr-gui calls mr through `RealApi` only).
- 6 [D24-E35 (a), place 4] (closed (c25e44e)): step 4's warning lines for a code 2 result on screen; row `create_usage_warnings_on_screen` (mr-gui), the same scripted result as item 5.
- 7 [D24-E35 (c)] (closed (c25e44e)): one note at each of places 1 to 5 and on Minted's item 5, directly under the last tip warning line there (Brian 2026-10-25), nowhere else; row `create_tip_note_under_last_tip_warning` (refugium-view), and its look and block status checked in the mr-gui rows of items 1, 2, 3, 5 and 6 (r1 M-4, folded at the owner's word).
- 8 [D24-E35 (a), mr's tip warning text] (closed (b164683), cross-repo, owner mnemonic-refugium): D24-E35's build bumps the mr-codec git dependency to the mnemonic-refugium rev that adds 'days' to the tip warning (fix/tip-warning-days), runs `cargo update -p mr-codec` (no vendoring: refugium-wallet has no `vendor/`), pinning #108's master merge commit, and updates any refugium-wallet test that quotes the line (r1 design concern: mr's first tip warning ended "more than 180" with no unit, mr-codec 922027fe `tip.rs` L236-238, now shown above the fold; Brian 2026-10-25).

## walk2-pr3-build-deferred-minors

- Tier: minor (signet walk 2 fix PR 3's build, found by its implementer; none blocks)
- Owner: Brian / the walk-2 PR 3 whole-diff review
- Status: deferred-minor
- Owning phase: none (residue; cross-cutting)
- Source: `design/agent-reports/walk2-pr3-build.md`.
- M-1 (deferred-minor): a sealed kit's tile row spaces its seed tiles by their own 8 px left padding (a repeater's hidden slot took the flex spacing, S9 GREEN), so a seed tile that wraps to a new line starts 8 px in from the row's left edge. Reached only by a sealed kit with more seed tiles than one card row holds (no preset this round gives one at the widths measured).
- M-2 (deferred-minor): the bag's tag line is 16 px high with 6 px under it, so a sealed kit's seed tiles start 28 px down (tag, gap, the outline's 6 px padding); plan r1 M-3 left the tag-to-outline gap unsaid. `create_step5_kits_on_screen` measures the levelled tops; a change of the tag's size moves them.
- M-3 (deferred-minor): "This Mint was refused"'s reason line needed a bridge property the plan's list does not name: `refused-reason` (as `shown-reason` for a first Mint).
- M-4 (deferred-minor): several new texts are literals in `ui/round/create.slint` ("Path: see Show details", "What Mint makes", "Card minted", "Who can spend, and when", "To do before the first deposit", "Keep a copy", "SEALED", the disclosures' labels, as "Path:", "Set id" and "Card digest" already are), not the `texts.rs` constants through the bridge; `create_pr3_texts_are_the_specs` checks the constants, and the screen rows check the drawn texts.
- M-5 (deferred-minor): the three step 5 "Hide …" labels (`HIDE_KIT_NOTES`, `HIDE_CHECKLIST`, `HIDE_OTHER_LINES`) are not quoted in the spec, which gives them by the rule "read \"Hide\" in place of \"Show\" while open" (§4.1.1); `create_pr3_texts_are_the_specs` finds each as its "Show …" text. The plan's row asked for every text in the spec.
- M-6 (deferred-minor): a kit whose `mk1 plates:` line names a seat this setup does not have is drawn as a plain "Kit" card (the build's reading of "does not read so"; unreachable while mr's seats are the preset's).
- M-7 (closed (D24-E35 (b), the spec records the ruling)): coordinator-added row `create_step1_change_clears_shown` (Brian's ruling on plan r1 M-4, 2026-10-23: any step 1 change also clears a refused Mint's result) is built (S3); the spec records the ruling later.

## whole-diff-walk2-pr3-deferred-minors

- Tier: minor (walk-2 PR 3 whole-diff review r1; none blocks)
- Status: deferred-minor
- Owning phase: none (residue; cross-cutting)
- Source: `design/agent-reports/whole-diff-walk2-pr3.md` (full text there); not folded (RULES).
- M-1 (closed (6f1413c)): spec §8.3 Minted item 6 ("Saved to" goes when a Mint gives another card) is not pinned by a test; code correct.
- M-2 (closed (6f1413c)): the e8aec16 item 12 check accepts any 7-40 hex sha, not item 12's GREEN or an existing commit.
- N-1 (closed (6f1413c)): `step3_path_line_panel`'s 4-line count holds only at tip 324,700; the plan row does not say so.
- r2 M-1 (closed (0ae94a0); from fold 6f1413c): `Fake::OtherCard` differs from the example card in all three fields, so a `same_card` that compares only the set id passes all tests (two cards can share a set id per mr1). Code correct; test gap. Source `design/agent-reports/whole-diff-walk2-pr3-r2.md`.
- Design concern (ungraded, for Brian; ruled 2026-10-25, written as UI erratum D24-E35 (a), its open parts `walk2-fix-provisional` P-25 to P-27, built by `d24-e35-build-impact`): a refused Mint's and step 3's `warning:` lines show only inside the closed "Show details" (spec decides; only Minted lifts warnings out).

## walk2-pr3-spec-r1-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E20, D24-E25 to D24-E29, signet walk 2 PR 3)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r1, `design/agent-reports/walk2-pr3-spec-r1.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 to I-4 are folded, `design/agent-reports/walk2-pr3-spec-r1-fold.md`.
- M-1: "Who can spend, and when" on a `classic` card says the heir spends "from block 1,260,000", while slots 15 and 16 open the heir's path at the tip; true for slot 0, where Refugium receives (needs Advanced with `classic` and an outside `--open-slot` deposit). Fix: add "(slot 0, where this version receives)" to the heading's line.
- M-2: the placeholder legend's closing claim ("the capitalised placeholders of mr 922027fe's Minted text") omits the one-letter ones (`X`, `I`, `N`), which mr's text explains in place.
- M-3: step 5's kit notes hold the same placeholders and flags (MR1_CARD, THEIR_SEEDS, `--seat-check`) but step 5 shows neither the placeholder legend nor legend lines.
- M-4: step 5's per-kit "Show this kit's notes" keeps "its own state for the session"; which kit's state a card takes after a re-Mint that changes the kits is unsaid; say "by the kit's token".
- M-5 (secret-handling class, never C or I): "Keep a copy" says the file holds "no seed, no passphrase"; it holds every seat-check value and fingerprint, which with a seed test a passphrase.
- Design concern (ungraded, r1): row 4's reason line "Correct it at step 2, then press Mint again." sits beside a lead whose other remedy is a consent tick that itself runs the Mint; Brian may prefer the reason to name both.

## walk2-pr3-spec-r2-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E20, D24-E25 to D24-E29, signet walk 2 PR 3)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r2, `design/agent-reports/walk2-pr3-spec-r2.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 is folded, `design/agent-reports/walk2-pr3-spec-r2-fold.md`.
- M-1: the cites `crates/mr-cli/src/create.rs:5017` (and `:1330`, `:1567`) and `crates/mr-cli/src/create/kitrun.rs:441` in step 5 and the code-1 text are 94757414 cites (§8.4's baseline); at the pin 922027fe `kitrun.rs` is `crates/mr-codec/src/app/create/kitrun.rs` L436-444.
- M-2: the Minted legend line "`--set-id` (in the kit notes): …": at 922027fe `--set-id` occurs only in the closing checklist; fix: "(in the closing checklist)".
- M-3 (re-grade of r1 M-1, text touched by the r1 fold): `classic`'s "from block 1,260,000" is right for slot 0, where this version receives; stays Minor.
- M-4: the P-14 row-3 lead offers only "Choose another seed … at step 2", where mr's remedy is "make a new seed for one of them with a free letter"; the key field clears on the letter change, so the holder pastes again (fails closed). Conditions: Advanced, two real seeds whose word 1 shares a block, on two seats.
- N-1: step 1's details line nests double quotes ("Heir 1's wait is …: "<W>" as Refugium writes it, …"); whether the inner quotes are shown is unsaid; either reading is harmless.
- Closed by D24-E34 (2026-10-22, PROVISIONAL owed-to-brian, `walk2-fix-provisional` line OP-1 [PR 3]): N-1 (OP-1 of the walk-2 PR 3 plan, item (1): the inner quotes and backticks are shown, "(§5.4)" is not). Still deferred: M-1, M-2, M-3, M-4.
- Design concern (ungraded, r2): none raised.

## walk2-pr2-plan-r1-deferred-minors

- Tier: plan text (`design/PLAN_walk2_pr2.md`; spec erratum D24-E33), signet walk 2 PR 2
- Status: deferred-minor
- Owning phase: walk-2 PR 2's build (the implementer meets each in the step named)
- Source: review r1, `design/agent-reports/walk2-pr2-plan-r1.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 to I-5 are folded, `design/agent-reports/walk2-pr2-plan-r1-fold.md`.
- M-1 (spec §8.3 step 3: "Each Path line is a selectable block" beside D24-E33 (12)'s path-alone block), M-2 (D24-E33 (2) and (17) cite §5.5's "keeps a block's size" while (17) and R-4 change a block's font), M-3 (R-4 and §5.2's "otherwise unchanged" predate D24-E33 (15)), M-4 (S1/F-1: rows added in a loop or `map` closure; say how the start row stands in), M-5 (S5 `create_rail_on_screen`: "its typed record cleared" with a fixture that types no record), M-6 (S3 `create_rail_statuses`: the re-tick, the re-typed REC1 and the key edit unnamed), M-7 (S4 `round_type_roles`: create.slint's 17 px `Heading`s never named as becoming `SectionTitle`s), M-8 (D24-E33 (14): `PillRow` for step 1's slot-table pills at S6, not "from S7"): see the report.
- N-1 (Names: `SEED_PILL` written as ("<L> · <…>") where `create_texts_are_the_specs` needs the spec's text verbatim): see the report.
- Design concern (ungraded, r1): with D24-E33 (8), step 2 shows nothing for an orphaned Executor mode; the holder meets it only at step 3 as mr's `--heir-card` refusal; a step 2 notice under the heir's mode pills would say it where it can be fixed.

## walk2-pr2-spec-r1-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E18 to D24-E25, signet walk 2 PR 2)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r1, `design/agent-reports/walk2-pr2-spec-r1.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 to I-4 are folded, `design/agent-reports/walk2-pr2-spec-r1-fold.md`.
- M-1: the Executor mode line says the heir's kit holds "a note naming <that row's title>", but names never reach mr (§8.3 "Tokens, not names"), so mr's note names the token (`helper1`); fails closed; text only.
- M-2: the `3of5-2heirs` card shows `wait_text` "409 days" and mr's verbatim description "about 410 days" on the same card (create.rs L106); one sentence saying both are the same wait, or W-6's PR, settles it.
- M-3: "Other Refugium cards" stands "Below mr's line"; whether its title, text and tick show while step 3 waits for the node or shows another result is unsaid; fix text: "Last on step 3, whatever the path line shows".
- M-4: an heir whose card mode is "Executor: X" when X leaves the Executor role or is removed: no pill is chosen and no mode line is decided (pre-existing in the model; mr refuses `executor:` with no helper at step 3; fails closed).
- M-5: Guided's disabled-letter reason "under the block": with several disabled letters, one line per letter or one only, and for a letter filling two seats (kept from Advanced) which seat's name, are unsaid.
- M-6: the glance card's "Copy" puts row titles (names) on the clipboard without saying whether it uses §8 step 9's rule (excluded from history); privacy class, never gating.
- M-7 (re-grade): `ui-spec-d24-r2-node-restore-deferred-minors` M-4's premise "Only Create step 3's path line uses the session tip" is now false (step 1's `<D>` reads it); still Minor. `ui-spec-d24-r1-create-balance-send-deferred-minors` M-3: still Minor.
- N-1: cards per row use "the width they are given"; name it as the page's content column inside its padding.
- N-2: a first-word tick is kept when its letter's holders change, so the tick's text names a holder who did not check; "any other change keeps the ticks" decides it, by choice.
- Design concern (ungraded, r1): the other-cards tick, unticked on a Minted card, leaves Save enabled (P-11), while an unticked consent holds Save (D24-E3); Brian may want D24-E3's rule for it too.
- Closed by D24-E33 (2026-10-22, PROVISIONAL owed-to-brian, `walk2-fix-provisional` lines OP-n [PR 2]): M-3 (OP-11, item (11), the fix text adopted), M-4 (OP-8, item (8)), M-5 (OP-9, item (9)). Still deferred: M-1, M-2, M-6, M-7, N-1, N-2, and the design concern.
- Closed by D24-E20 (walk-2 PR 3, 2026-10-22, PROVISIONAL owed-to-brian, `walk2-fix-provisional` line P-7b): M-2 (mr's description moves off the `3of5-2heirs` card into step 1's "Show details", with a sentence saying that "409 days" and mr's "about 410 days" are one wait of 65,535 blocks, §8.3 "Step 1's details"). Still deferred: M-1, M-6, M-7, N-1, N-2, and the design concern.

## walk2-pr2-spec-r3-deferred-minors

- Tier: spec text (walk-2 PR 2)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r3, `design/agent-reports/walk2-pr2-spec-r3.md` (full text there).
- M-1 [fold]: "<seat names> are those seats' names" can read as every seat the heir's letters fill (Owner, Heir) or only the any-time ones (Owner); say "the seats of that list it fills, in seat order".
- M-2 [fold]: with three or more Creator rows, "one notice per item that fails" leaves open whether every Creator row after the first shows the second-Creator notice or only the second row; say "under every Creator row after the first".
- N-1 [fold]: two Creator rows with empty names are both titled "Creator", so "pick another role for Creator." names no row by itself; the notice under the second row locates it.

## walk2-pr2-spec-r2-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E21 to D24-E23, signet walk 2 PR 2)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r2, `design/agent-reports/walk2-pr2-spec-r2.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 and I-2 are folded, `design/agent-reports/walk2-pr2-spec-r2-fold.md`.
- M-1: step 1's intro says "only while you have no other Refugium card", but the tick it points to covers "mr1 or md1" cards on these paths; an owner with only an md1 card there reads step 1 as clear (step 3 still asks; fails closed at the tick).
- M-2: "Tick the seeds <row title> keeps, or remove them." can read "them" as the seeds; "or remove <row title>" is unambiguous.
- M-3: a step 1 change that clears no field holding text while a step 2 notice shows: "a later step 1 change replaces it" makes the notice say step 1 cleared every record, which it did not; three conditions; text only.
- Closed by D24-E33 (2026-10-22, PROVISIONAL owed-to-brian, `walk2-fix-provisional` line OP-10 [PR 2]): M-3 (OP-10, item (10)). Still deferred: M-1, M-2.

## walk2-pr1-plan-r1-deferred-minors

- Tier: plan text (`design/PLAN_walk2_pr1.md`, signet walk 2 PR 1)
- Status: deferred-minor
- Owning phase: walk-2 PR 1's build (the implementer meets each in the step named)
- Source: review r1, `design/agent-reports/walk2-pr1-plan-r1.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 to I-7 are folded, `design/agent-reports/walk2-pr1-plan-r1-fold.md`.
- M-1 (S1: `http.rs`'s third G1 hit, `Signing::Connect(None)`, is not a read error; name its variant, `CookieMissing`), M-2 (S5a/S5b: block ids inside components and how `round_blocks_keep_their_look` reads a component's defaults), M-3 (S4b: the focus move is tested only for a Connect started on the Node screen, not for a Retry pressed elsewhere then the Node screen opened), M-4 (S5a: `status_bar_state_text_block`'s "the page at its top" against "Tab to the block"; say Shift+Tab twice with nothing focused) [folded by plan commit `plan: walk-2 PR 1 row status_bar_state_text_block per STOP 2 ruling`, re-graded Important by `design/agent-reports/walk2-pr1-stop-2-ruling.md`], M-5 (every RED step: whether a compile failure is an accepted RED, or RED adds signature stubs; S5a's harness is now in its RED, review r1 I-7): see the report.
- N-1 (S1: `cookie::read_failure`'s `path` parameter is unused by its stated rule): see the report.
- Design concern (ungraded, r1): `balance_round::refresh` re-sets `[string]` models on every node change and on the once-a-minute redraw, so blocks in `for` loops over them are re-created, dropping a focused block's focus and selection.

## whole-diff-walk2-pr1-deferred-minors

- Tier: build (walk-2 PR 1, #50)
- Status: deferred-minor
- Owning phase: ownerless
- Source: whole-diff review r1, `design/agent-reports/whole-diff-walk2-pr1.md` (full text there).
- M-1 [build, S2 `remembered.rs` `FileStore::save`]: the `.tmp` name is fixed.
- M-2 [build, S4c/S5b]: blocks inside `for` loops are re-made whenever their `[string]` model is set again.
- N-1 [build, `remembered::parse`]: a `cookie-paths` saved with a UTF-8 BOM fails the first-line test and holds no path.
- N-2 [build, `remember`]: a relative Cookie file path that gave Synced is remembered as typed.

## walk2-pr1-plan-r3-deferred-minors

- Tier: plan + spec §5.5 text (walk-2 PR 1)
- Status: deferred-minor
- Owning phase: ownerless
- Source: plan review r3, `design/agent-reports/walk2-pr1-plan-r3.md` (full text and fix text there).
- M-1: §5.5's Node form "exactly" list omits a field's seed-rule refusal (`parts.slint:127`), which the inventory makes a block; no row shows it. The build follows the inventory (selectable). Fix text in r3.

## walk2-pr1-plan-r2-deferred-minors

- Tier: plan text (`design/PLAN_walk2_pr1.md`, signet walk 2 PR 1)
- Status: deferred-minor
- Owning phase: walk-2 PR 1's build (the implementer meets each in the step named)
- Source: review r2, `design/agent-reports/walk2-pr1-plan-r2.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). I-1 to I-4 are folded, `design/agent-reports/walk2-pr1-plan-r2-fold.md`.
- M-1 (S1: `cookie_read_failure_kinds` says "the two" raw-errno cases are `#[cfg(unix)]`, but three are; the seam's general rule decides it), M-2 (S5a: `SelectableHarness`'s layout is not placed: a button before and after the first `SelectableText`, the blocks inside the `RoundPage`), M-3 (Names: `continue_pressed` "navigates, then calls the opener", the reverse of the app's openers; either order works): see the report.
- N-1 (PROVISIONAL items: the lead line still calls P-1 and P-3 owed-to-brian, which FOLLOWUPS marks ratified 2026-10-22): see the report.

## walk2-pr1-build-impact

- Tier: build (signet walk 2 fix PR 1, from the UI spec's "Build impact (walk-2 PR 1)" list)
- Owner: the walk-2 PR 1 build implementer
- Status: closed (each item below closed by its GREEN commit, walk-2 PR 1 build, `design/agent-reports/walk2-pr1-build.md`)
- Owning phase: walk-2 PR 1's build
- Source: `design/SPEC_ui_refugium_wallet.md` header, "Build impact (walk-2 PR 1)"; `design/agent-reports/walk2-pr1-spec-author.md`.
- 1 [D24-E13] (closed (be55d2692cd39ac2894eaa4f3ecd5f9969732e8e)): the Node form's set column width (720 px, or the given width when less), centred, wrapping with long words broken anywhere, and the order of §4.2.1 "Layout"; Restore step 1's form alike.
- 2 [D24-E13] (closed (be55d2692cd39ac2894eaa4f3ecd5f9969732e8e)): the "Network: signet" line and the signet challenge under the Node form's "Show details" (expandable, closed at start, kept for the session).
- 3 [D24-E14] (closed (be55d2692cd39ac2894eaa4f3ecd5f9969732e8e)): the status bar shows only the state's name while the Node screen or Restore step 1 is shown (review r1 I-2); elsewhere every Retry state's text and Retry, as now.
- 4 [D24-E15] (closed (fd1a4895d77ef1af873084dcee7a94a4376408d4)): reasons U1 (not found) and U1a (any other read error; folder, permission and other endings) at check 1 and row R12, with their whole texts; the existing U1 text pins updated in the same commits.
- 5 [D24-E16] (closed (b4034748cf7e624d6f519b261cb62637fb3966c6)): the Connected line, "Continue to <place>" with the place the Node screen opened from, its focus after a Synced Connect on the Node screen, Connect drawn secondary while Synced; Restore step 1 shows the line without the button.
- 6 [D24-E17] (closed (9e0c0cb2d69b655f3518a8fae182d8f80ee5742e)): `cookie-paths` in the config folder (read once at start, remember on Synced with `.tmp` and rename, forget), the Cookie file default's order, the Node form's list and the first-run line; tests point the config folder away from the real one.
- 7 [D24-E30] (closed (193d86474de420a41fc4a11fd0366914e3cc6a4d)): selectable values, state texts, notices and refusals on the round's screens, one Tab stop per block, a focused block kept in view, Tab and the mouse wheel unchanged over a block; never on a secret field or display. Each block keeps its text's font, size, colour and icon; a table in the build's test names every round screen's selectable blocks, and the keyboard-traversal test counts them as Tab stops (review r1 I-3). Pages keep `mouse-drag-pan-enabled` at its default, with rows `selectable_text_quick_drag_pans` and `selectable_text_held_drag_selects` (review r1 I-1, P-18b).
- 8 [D24-E30] (closed (7706c3ed5af07e821f47186e166d942e02c9fbf5)): every selectable block, `SelectableText` and `PanelLines` included, keeps its value through a middle-click and shows each new value (review r1 C-1: `edited` restores the text, a `changed` callback on the value sets it again); test row `selectable_text_middle_click_keeps_value`: the testing backend ignores the selection clipboard (`i-slint-backend-testing` `testing_backend.rs` L238-250), so the test installs its own platform, whose selection clipboard holds `EVIL`, in its own binary. It runs once for each component in `ui/` that holds a selectable block's read-only `TextInput` (`SelectableText`, `PanelLines`, and each component the look rule adds, such as the amber notice). For each one, it middle-clicks an instance showing `bc1qREALADDRESS` and expects `bc1qREALADDRESS`. It then sets the value to `bc1qNEWVALUE` and expects `bc1qNEWVALUE`. The test lists those components by name. A second assertion fails when any `.slint` file under `ui/` (`widgets.slint`, `shell.slint`, `round/`, `wizard/`, `dashboard/` and the rest) holds a `read-only: true` `TextInput` outside the listed components, other than `PanelRow`'s disabled band (UI spec header, build impact item 8).

## walk2-pr1-spec-r1-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E13 to D24-E17 and D24-E30, signet walk 2 PR 1)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r1, `design/agent-reports/walk2-pr1-spec-r1.md` (full text there); not folded (RULES: Minors and Nits are not fixed in the same PR). C-1 and I-1 to I-3 are folded, `design/agent-reports/walk2-pr1-spec-r1-fold.md`.
- M-1 (U1a's folder and "else" endings omit "on the Node screen", so shown by row R12 on Balance, Receive, Send or Create they name a field and a button that screen lacks; fails closed), M-2 (the start-up try ending while the Node screen is already open: whether the second `navigate(Route::Node)` resets "Continue to <place>" is undecided; fails closed), M-3 (`cookie-paths` with blank, duplicate or CRLF lines under a good first line is undecided), M-4 ("Forget" is not offered for the remembered path that is the field's current default), M-5 (a relative path in Cookie file is remembered as typed and resolved against the next session's working directory): see the report.
- N-1 (the Connected line's thousands separator named only by example; check 6's text has none), N-2 (FOLLOWUPS entries answered by this PR not marked: `ui-spec-d24-r1-node-restore-deferred-minors` M-2 by U1a, `ui-spec-d24-r2-node-restore-deferred-minors` N-1 by E13), N-3 (a focused read-only `TextInput` also shows a blinking cursor, `items/text.rs` L1230; §5.5 names only the focus ring), N-4 (a remembered path's row does not say whether its buttons sit beside or under the path): see the report.
- Design concern (ungraded, r1): one Tab stop per value puts a stop per amount and per address on Balance and on Send's From list, which can grow large with many members (P-18 is Brian's taste).
- Closed by D24-E32 (2026-10-21, PROVISIONAL owed-to-brian, `walk2-fix-provisional` OP lines): M-2 (OP-1, item (1)), M-3 (OP-3, item (3)), N-3 (OP-6, item (6)), N-4 (OP-20, item (20)); the design concern is answered by items (7) to (18) (lists one block, Balance two stops per member, Send's From list none). Still deferred: M-1, M-4, M-5, N-1, N-2.

- Walk-2 PR 1 build (S6): no item here was answered by a build ruling (STOP 1 and STOP 2 ruled plan rows, `design/agent-reports/walk2-pr1-stop-1-ruling.md`, `walk2-pr1-stop-2-ruling.md`); the D24-E32 closures above stand as built. N-1 is built as plan reading R-9 ("," every three digits).
## walk2-pr1-spec-r3-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E15, signet walk 2 PR 1)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r3, `design/agent-reports/walk2-pr1-spec-r3.md` (full text there); I-1 folded by the coordinator (fix text verbatim).
- M-1: U1's "`server=1` in its `bitcoin.conf`" route loops for an app user whose `settings.json` holds `server` false (settings.json wins; `optionsmodel.cpp` L216-217, L679-683); fails closed; if reworded, put the checkbox route first.
- N-1 (review r4, `design/agent-reports/walk2-pr1-spec-r4.md`): the two header lines the r3 fold changed are not rewrapped (102 and 124 chars).

- Walk-2 PR 1 build (S6): no item here was answered by a build ruling (STOP 1 and STOP 2 ruled plan rows, `design/agent-reports/walk2-pr1-stop-1-ruling.md`, `walk2-pr1-stop-2-ruling.md`); the D24-E32 closures above stand as built.
## walk2-pr1-spec-r2-deferred-minors

- Tier: spec text (UI draft 24 errata D24-E13 to D24-E17 and D24-E30, signet walk 2 PR 1)
- Status: deferred-minor
- Owning phase: ownerless
- Source: review r2, `design/agent-reports/walk2-pr1-spec-r2.md` (full text there); I-1 and I-2 are folded, `design/agent-reports/walk2-pr1-spec-r2-fold.md`.
- M-1: the status bar's state text is a block; focusing it (Tab) can make `RoundPage` scroll the page down, since the footer lies below the page; fix text: "The status bar's block is outside the page: focusing it does not scroll the page."; fails closed.
- M-2: E17's default (the most recent remembered cookie file that exists) can pick a stale cookie left by a killed Core now run with another data directory; every Connect gets HTTP 401 (U5) and Retry re-resolves the same file; fails closed; re-grades `ui-spec-d24-r1-node-restore-deferred-minors` M-1, still Minor.
- M-3: D24-E16 moves the focus to "Continue to <place>" on Synced but does not say what happens when the holder left the Node screen ("Back to start") before the Connect ended; fails closed.
- M-4: the Connected line's check-mark icon names no path and no size; fix text: "the path `M5 12.5 L10 17.5 L19 7`, 14 px, stroke `ice`, as the amber warning icon is drawn (`parts.slint` L219-225)."
- N-1: "P-18" has two meanings (the walk-2 item in §5.5, and the framework addendum's §10 P-18 on architectures, also in the UI spec's §15); write "walk-2 P-18" and "walk-2 P-18b" in the UI spec.
- N-2: P-18b's switch names "Restore's in `restore.slint`", but `restore.slint` L401's own `Flickable` (like `create.slint` L616's) is the step rail; "No page sets `mouse-drag-pan-enabled`" should say whether the rails count as pages.
- N-3: "Show details" "keeps its state for the session" does not say whether the Node screen and Restore step 1 share that state; both `NodeForm` instances die with their route, so it lives in a global either way.
- Design concern (ungraded, r2): the status bar's state text as a Tab stop adds one stop at the end of every round screen's order while the node is not Synced; the build's keyboard-traversal counts change on every screen.
- Closed by D24-E32 (2026-10-21, PROVISIONAL owed-to-brian, `walk2-fix-provisional` OP lines): M-1 (OP-5, item (5), the fix text adopted), M-3 (OP-2, item (2)), M-4 (OP-4, item (4), with the app's own check-mark path `M5 12l5 5 9-10` in place of the fix text's). Still deferred: M-2, N-1, N-2, N-3, and the design concern.

- Walk-2 PR 1 build (S6): no item here was answered by a build ruling (STOP 1 and STOP 2 ruled plan rows, `design/agent-reports/walk2-pr1-stop-1-ruling.md`, `walk2-pr1-stop-2-ruling.md`); the D24-E32 closures above stand as built. N-3 is built as plan reading R-2 (one `NodeBridge.details-open` for the Node screen and Restore step 1).
## walk2-pr1-build-stop-1-deferred-minors

- Tier: spec §4.2.1 text (walk-2 PR 1)
- Status: deferred-minor
- Owning phase: ownerless
- Source: `design/agent-reports/walk2-pr1-stop-1-ruling.md` (STOP 1 ruling, option A).
- M (STOP 1 ruling, `design/agent-reports/walk2-pr1-stop-1-ruling.md`): §4.2.1 "Connected" says "(opening Balance or Receive reads, §12.2)", but every route by which "Continue to Balance" or "Continue to Receive" can open runs through a Connect (§12.1 row E25), so that read is always gated to the check-again text; the plan read the parenthesis as "the read runs". A clarifying clause, or a Continue that names Restore step 5 in that state, is Brian's to weigh at the next walk; fails closed.

## walk2-pr3-plan-r1-deferred-minors

- Tier: plan text (`design/PLAN_walk2_pr3.md`; spec erratum D24-E34), signet walk 2 PR 3
- Status: deferred-minor
- Owning phase: walk-2 PR 3's build (the implementer meets each in the step named)
- Source: review r1, `design/agent-reports/walk2-pr3-plan-r1.md` (full text there); 0 C / 0 I, not folded (RULES: Minors and Nits are not fixed in the same PR).
- M-1 (S2/S4 "Stubs at RED": `save_dialog_path` becoming `Option` and `PathLine::Paths` gaining `panel` need a RED body that keeps today's behaviour), M-2 (step 5's bar Save: the rule setting `bar-primary-to` to -1 and the Slint `-1 => open-save()` branch are unnamed), M-3 (D24-E34 (3): the bag's geometry, padding origin, tag gap and seed-tile levelling unsaid), M-4 (R-4: a code 1 `shown` survives a step 1 preset change, so the refusal lead can name the new preset's seats for mr's old line; spec question: clear `shown` on a step 1 change, or read the lead at the Mint), N-1 (two `Tip` types in scope for `MintedView.tip`/`Called.tip`), N-2 (`fold_r1_i3_path_line_once_synced` rewrite: each case's window needs its own toggle): see the report.

## create-tests-read-clock-twice

- Tier: test (`crates/mr-gui/tests/create_round_behaviour.rs`)
- Status: deferred-minor
- Owning phase: ownerless
- Source: grade `agent-reports/grade-2026-11-03-rw-heir-date.md` in the Refugium coordinator folder (F1-M); triage `design/agent-reports/triage-heir-date.md`.
- M (F1-M): `create_step1_cards_on_screen`, `create_step2_glance_on_screen` and `create_step4_summary_on_screen` each read `now()` a second time, after the Connect's read in `script()`. A test fails only if a whole-second tick falls between the two reads and that tick is the very second at which `wall clock - 660 + 505,062,000` reaches 00:00 UTC on the 1st of a month, about 1 in 2.6 million runs; fails closed (a red test naming the mismatched line, no product output involved).
- Fix: pin the harness tip `time`. The Connect gets `mediantime: TIP_TIME` through `synced_but(now(), Method::GetBlockchainInfo, ...)`, and the three tests expect `TIP_TIME`. No clock is needed in production code (`checks.rs:133` checks only the tip's `time`, and the Mint read already passes with `mediantime: TIP_TIME`). About 24 tests in the binary use `script()`, so this changes the whole binary and needs its own gate.

## ui-spec-session-tip-sentence

- Tier: spec text (`design/SPEC_ui_refugium_wallet.md`)
- Status: deferred-minor
- Owning phase: ownerless
- Source: grade `agent-reports/grade-2026-11-03-rw-heir-date.md` in the Refugium coordinator folder (observation O1, filed as a Nit).
- N (O1): L1919-1920 says "The **session tip** is the latest tip a job read; only Create step 3's path line uses it", but Create step 1's cards and step 4's summary date from the session tip too (spec L4423 and L4745; `cards.rs:82-89`, `create_round.rs:937` and `:1072`). Proposed rewording for the next UI-spec PR: "Create step 1's dates, step 3's path line and step 4's summary use it".

## review-fix-heir-date-minors

- Tier: FOLLOWUPS text (`create-tests-read-clock-twice`, `ui-spec-session-tip-sentence`)
- Status: deferred-minor
- Owning phase: ownerless (applied when either entry is worked)
- Source: review `design/agent-reports/review-fix-heir-date.md` (PR 64; 0 C / 0 I, not folded).
- M-1 (`ui-spec-session-tip-sentence`'s rewording omits step 2's glance card, which also dates from the session tip, `create_round.rs:976`, `cards.rs:81`), N-1 (`create-tests-read-clock-twice`: pin `mediantime`, not `time`; the reviewer ran it, 27/27), N-2 (its odds are nearer 1 in 15 million at 0.12-0.19 s runs), N-3 (both entries cite the grade only by a coordinator-folder path): see the report.

## create-accept-late-unlock-consent

- Tier: wallet spec (`design/SPEC_ui_refugium_wallet.md`, Create consents)
- Status: deferred-minor
- Owning phase: ownerless
- Source: architect ruling `architect-wallet-pin-d954848b.md` in the Refugium coordinator folder (Minor).
- The wallet never sets `accept_late_unlock`, so a regtest Create (tip height in the hundreds) is always refused. Ran: `--network regtest --height 200` exits 1 with "paths that open in 2046 or later". This is the never-set pattern by design and safe. Possible fifth consent: wallet spec round; product wording owed there.

## create-executor-role-without-letters

- Tier: wallet code and spec (Create step, Executor picker)
- Status: deferred-minor
- Owning phase: ownerless
- Source: architect ruling `architect-wallet-pin-d954848b.md` in the Refugium coordinator folder (Minor).
- mr now lets an executor name an "executor role without letters" (refusal text in the ruling). The wallet's Executor picker offers only Helper rows (`create_round.rs:933-953`). Check whether the wallet should offer such a row.

## wallet68-review-minors

- Tier: wallet code, tests and spec text (see each bullet)
- Status: deferred-minor
- Owning phase: ownerless
- Source: reviews `design/agent-reports/whole-diff-wallet68-s1.md` and `design/agent-reports/whole-diff-wallet68-s2.md` (PR 68; both 0 C / 0 I).
- s1 M-1: `crates/mr-gui/tests/round_screens.rs:7515` (`create_minted_section_on_screen`): half of the "set-end line shown outside the details" guard can no longer fail. It looks for `contains("warning: slot 0 ends at epoch 7,610")`, but at d954848b this Mint prints `warning: slot 0 ends at epoch 9,488 (height 499,949,280, …)`. Fix: `.any(|t| t.text.contains("warning: slot 0 ends at epoch "))` (the reviewer ran it on a scratch copy: 1 run, 1 passed).
- s1 M-2: `design/SPEC_ui_refugium_wallet.md:4886-4888`: the set-end example is now a quote that no mr ever printed (labelled "`guard.rs` L2495-2560 at 922027fe"). Fix: cite d954848b (`guard.rs` `set_end_warning`, L2647) and paste the probe's lines. The same stale epoch/height is in the test constant `SET_END` (`crates/refugium-view/tests/create_round.rs:1535-1536`) and the `minted_warnings_set_end` literals (L3691-3697); those only feed constructed panels, so they are not wrong, just no longer mr's numbers.
- s1 M-3: Step 9's placeholder still says "about Mon YYYY" after §5.4 dropped that form: `design/SPEC_ui_refugium_wallet.md:4208`, `crates/refugium-view/src/wizard/texts.rs:44` (`FIRST_ADDRESS_LIMITS`), `fixtures/wizard.rs:566` (the `fill` key) and the doc at `fixtures/wizard.rs:92`. Fix: in all four places, "block H (about Mon YYYY)" -> "block H (estimated between <e> and <l>)"; change the spec, the const and the `fill` key together.
- s1 M-4: `crates/refugium-view/src/dashboard/fixtures.rs:566`: the stand-in "Stand-in for mr's words: @1 can spend from block 98,200, about Mar 2026" imitates a date form that neither mr nor the wallet prints. Fix: word it with `format::when(98_200, …)` or "estimated between …".
- s1 N-1: `dashboard/format.rs:103`: with no node a date reads "estimated between A and B (estimated, no node)", so "estimated" appears twice. The label is UI §4.2's; record it for the next wording pass.
- s1 N-2: `dashboard/mod.rs:670` (103 chars) and `format.rs:110` (106 chars): doc comment lines run past the wrapped width.
- s1 N-3: CHANGELOG records only the pin. The holder-visible changes (date band in place of "about Mon YYYY", default Δ 52,560, the 2046 refusal) have no line.
- s2 M-1: `crates/refugium-view/tests/create_round.rs:1535` `SET_END`, `minted_warnings_set_end`, and `crates/mr-gui/tests/round_screens.rs:7515`: the set-end warning text is a hand-copied literal, tied to mr's `guard::set_end_verdict` (`guard.rs` ~L2592) by nothing but the author. The same drift (I-1) would recur silently. Only the mr-cli binary prints that line, so a derived check is not cheap; file it, or add a one-line comment naming `guard.rs` `set_end_verdict` as the source to re-read on each mr bump.
- s2 M-2: The "tags stay inside the card" property of the 360px strip has no geometry assertion; the three golden tests are the only guard, and they fail on any pixel change. Acceptable; a golden is the project's existing guard for layout.
- s2 N-1: `dashboard_format.rs` `dates_are_mrs_band_verbatim`: `far.starts_with("estimated")` is weak beside the equality on the line before it; harmless.
- s2 N-2: `format.rs` doc comment of `when`/block line (the `922,345,` sentence) is now one very long line after the sed-style rewrap (`dashboard/format.rs` ~L109); rustfmt does not reflow comments.
- s2's open point (is_set_end matches only the 9999 tail) is by design: UI spec §8.3's pattern is anchored to `estimated after the year 9999`; mr's 'before the tip plus the horizon' lines are real warnings and stay listed.

## s4-spec-r1-m1-same-utc-day

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A1: Mint's refusal reads at least 456 days; L368's same UTC day was folded in 0a843e9; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-1)
- L363 "457 days" is false for a Mint late on the next UTC day: say "on the same UTC day"; S4-9's "at least 455 days" understates 39,321,000 s (455.1 d).

## s4-spec-r1-m2-classic-needs-lock

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A2: classic is disabled, with its reason, on a refuge with no lock; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-2)
- Advanced's "classic" Slot table pill is offered on a refuge with no lock, and mr refuses it (exit 1); disable it, with a reason, on a refuge with no lock.

## s4-spec-r1-m3-no-path-notice-n0

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (plan disposition: design/PLAN_w14s2_s4.md "Deferred minors: disposition")
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-3)
- S4-3 L185: the removal notice for a person on no path (n = 0) is undecided; say "shown only when n ≥ 1".

## s4-spec-r1-m4-pill-and-field-undecided

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A3: both halves were already decided, S4 L284 and L352, and built)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-4)
- S4-5: what happens to a chosen type pill that a later tick disables, and whether switching Not before between "Blocks after Mint" and "Date (UTC)" keeps or empties the field, are both undecided.

## s4-spec-r1-m5-not-before-low-blocks-hint

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A4: the hint's sentence under 4,800 blocks; code owed-to-build `preset-s4-minors-build`; the Date case is `preset-s4-date-not-before-lead`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-5)
- Not before 1 to about 4,800 blocks after Mint: the path opens at o + 52,560 (probe P02), while the summary says "from 1 blocks after Mint"; the editor hint could say so.

## s4-spec-r1-m6-epoch-move-no-warning

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: S3 spec (with s4-spec-r3-3, W84's epoch move text; design/agent-reports/architect-preset-spec-stops.md STOP-2)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-6)
- Reachable editor values (65,535 waits plus a Not before of 65,535) put the epoch move at the Mint tip with no step 3 warning, so W84's "move ... in time" can be false when shown.

## s4-spec-r1-m7-ui-spec-lists

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A6: SPEC_ui §8.3's field list and consent sentence name Build my own's)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-7)
- S4-13 item 1 does not update SPEC_ui §8.3's own lists (L4812-4817 and the "exactly four" consents at L4833), which are false for Build my own.

## s4-spec-r1-m8-decay-wait-counts

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (plan disposition: design/PLAN_w14s2_s4.md "Deferred minors: disposition")
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-8)
- Warning B's "has a wait" is unclear for a Decaying multisig with no path wait; say "the decay wait counts".

## s4-spec-r1-m9-creator-remove-advice

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (M-9)
- Gate item 9's "or remove them at step 2" for the Creator works only through a role swap; drop it when the row is the Creator.

## s4-spec-r1-n1-singular-days-blocks

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A7: 1 block, 1 day, 1 block after Mint; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-1)
- "<d> days" and "<o> blocks after Mint" print "1 days" and "1 blocks" (S4-5 summary, Warning B).

## s4-spec-r1-n2-letter-order-contradiction

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-2)
- S4-8 L630 "in letter order" contradicts "main seed's letter followed by their emergency seed's" (probe T04); it also does not say that a Creator with only Emergency key paths lists only F.

## s4-spec-r1-n3-vault-refuge-number

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A8: S4 L701's example is refuge 0, as row S4-M01)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-3)
- S4-9 item 1's example `refuge 1 "Vault"` differs from S4-8's one-refuge Vault, which is refuge 0.

## s4-spec-r1-n4-who-is-who-join

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A9: in seat order, as the code builds it)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-4)
- The "Who is who" join for two or more emergency seats is unstated.

## s4-spec-r1-n5-secondary-heir-range-2038

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A10: ratified; Blocks after Mint stays open)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-5)
- The Secondary heir Date range is empty once today + 457 days passes 2038-01-19 (from 2036-10-20).

## s4-spec-r1-n6-step2-intro-executors

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A11: the intro names executors; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-6)
- The step 2 intro "Add everyone who will hold a key" ignores executors, who hold none.

## s4-spec-r1-n7-decay-wait-format

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (plan disposition: design/PLAN_w14s2_s4.md "Deferred minors: disposition")
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r1.md` (N-7)
- The decaying summary's "<decay wait>" format is unstated (it presumably follows `<wait>`).

## s4-spec-r2-m1-dominated-earlier

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (M-1)
- L426 still defines Warning A as "dominated by an earlier path i", against L442-444 where a later path can warn: read "dominated by another path i".

## s4-spec-r2-m2-emergency-only-letters

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (M-2)
- A Creator whose only path is an Emergency key path has no main seat, yet L637-638 lists the main seed's letter first, so mint lead row 5 is reachable (L672 says not): add "A person with no main seed seat lists only their emergency seed's letter."

## s4-spec-r2-m3-gate10-remedy

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A12: items 10 and 13 name people who hold a key; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (M-3)
- Gate item 10's "remove a person at step 2" does not say one removal may not be enough or that removing an Executor-only person does not help: read "remove a person who keeps a seed at step 2 (and again if this shows again)".

## s4-spec-r2-m4-row2-dead-end

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (M-4)
- Mint lead row 2 (L670) has no way out when one seed really was meant for both seats: append "If one seed is meant to serve both, make a second seed and pick its letter at step 4."

## s4-spec-r2-n1-no-other-heir

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (N-1)
- L294's "tick an heir instead" fails when step 2 has no other heir: read "...tick an heir instead, or add one at step 2."

## s4-spec-r2-n2-letter-help-wording

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A13: superseded by S5 erratum S5-E6, which replaces the help)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (N-2)
- L544's "preferably one that serves no other card" is not something the holder can read off the screen; also add "First check that both letters are right."

## s4-spec-r2-n3-creator-heir-tests

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (plan disposition: design/PLAN_w14s2_s4.md "Deferred minors: disposition")
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r2.md` (N-3)
- No S4-12 test names the Creator-heir variants (the pill reason at L294, gate item 5 at L500-502): add them to `s4_picker_type_gating` and `s4_refuges_gate_order`.

## s4-spec-r3-i1

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G3b)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-1), folded as its exact fix text
- Secondary heir "Not before" cannot be unticked: the spec is silent (Brian 2026-11-05). Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G3b)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-2), folded as its exact fix text
- A Decaying multisig's summary line states the wrong wait when the path's own wait is longer than the decay wait. Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i3

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G4)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-3), folded as its exact fix text
- Default seed letter rule can give two seeds one letter, against "Two seeds never share a letter". Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i4

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G7)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-4), folded as its exact fix text
- Inherited holder-facing texts still say "step 3" where the key records now live at step 4 (or are not covered). Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i5

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G4)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-5), folded as its exact fix text
- The hot_cold_seed tick label leaves "<seed title>" undefined when more than one seed is affected. Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i6

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G3c)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-6), folded as its exact fix text
- Default refuge names can collide after a removal. Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i7

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G3b)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-7), folded as its exact fix text
- The removal notice is undefined for n = 0 and for two removals in a row. Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i8

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G5)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-8), folded as its exact fix text
- Gate item 7 names one "<row title>" for a path that can let several heirs spend alone. Must-decide closed by the fold; the S4 build plan maps the folded text to a RED row (a test that fails before the build implements it), and that row's GREEN commit closes this line.

## s4-spec-r3-i9

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G7)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (I-9); architect ruling
  coordinator `agent-reports/architect-s4-r3.md`
- S4-9 "Before Mint, "What Mint makes"": before Mint, Build my own shows each refuge name and
  its path rows, one holder per seat, Heir rows = rows with Heir ticked, item 4 "..., one kit
  per role: <k> kits." with <k> = the number of `role` values in S4-8's request (mr row
  S4-M15d: 3 rows, 4 roles, 4 kits), and first-word ticks naming the one holder.
- RED row: `cargo nextest run --locked -p refugium-view --test create_menu -E 'test(s4_what_mint_makes)'`
  fails before the build's Build my own branch of the card (with S4-12's setup it shows the
  preset's title, "Bob, Bob" or "3 kits", not "4 kits"), and passes at the GREEN commit, which
  closes this line.

## s4-spec-r3-1

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (M1)
- L498-499 gate item 4 does not say which field of a path is reported when several refuse; say "in the editor's order (keys, decay wait, wait after each deposit, Not before)". Fails closed.

## s4-spec-r3-2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A1: Mint's refusal reads at least 456 days; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (M2)
- L676-679 and L361: "at least 455 days after the current block's time" while the check is 39,321,000 s = 455.1 days: a date 455.05 days out is refused with text that says it is fine; reachable only when Mint is days after step 3 (two unusual conditions). Say "at least 455 days and 2 hours".

## s4-spec-r3-3

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: S3 spec (its GUI wording: W84's epoch move text; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (M3)
- L690-693 W84's "mr's epoch move line above says when": with two Not-before paths mr's single epoch move line (probe P1) names one pair of paths, not necessarily the heir's; text still true, wording only.

## s4-spec-r3-4

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (M4)
- L285 "or of roles at step 2": roles cannot change at step 2 while step 3's picker is open; the clause is dead.

## s4-spec-r3-5

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A14: ratified; S4 L646 states the request's letters)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (M5)
- L534 / L550: a Creator whose only path is an Emergency key gets no main-seed block and `creator=creator:<emergency letter>` (probe P2 mints). Undecided whether intended; file the case or add it to gate item 9.

## s4-spec-r3-6

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (plan disposition: design/PLAN_w14s2_s4.md "Deferred minors: disposition")
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r3.md` (N1)
- L181-186 the notice says "Removing" for the Executor-only case; covered by I-7's fix, nit if I-7 is declined.

## s4-spec-r4-i1

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G4)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (I-1), folded as the architect's exact fix text (coordinator `agent-reports/architect-s4-r4.md` E1-E4, E8)
- The `hot_cold_seed` rule covered only "no lock". mr also refuses a wait of at most 2,016 blocks or 15 days, a Multisig with k = 1, and a Decaying multisig with k1 = 1. mr counts a Decaying k1 = 1 path as a quorum only when its decay wait is longer than its opening, and never counts a Not before as soon. The tick labels now say "at once or within about 15 days". RED row: `s4_hot_cold_consent` as amended (the tick names exactly the seeds mr's `--hot-cold-seed` warnings name over rows S4-M03, S4-M03c to S4-M03h and the grid); its GREEN commit closes this line.

## s4-spec-r4-i2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G5)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (I-2), folded as the architect's exact fix text (coordinator `agent-reports/architect-s4-r4.md` E5-E7)
- Two refuges equal but for the name (e.g. the Everyday offer pressed twice) reached mr's "shapes 0 and 1 are equal" at Mint. Step 3's gate item 11 now stops them. RED row: `s4_refuges_gate_order` item 11 (the Everyday offer pressed twice; not with slot tables none and classic), with mr row S4-M20; its GREEN commit closes this line.

## s4-spec-r4-i3

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (GREEN G5)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (I-3, design question), ruled and folded as the architect's exact fix text (coordinator `agent-reports/architect-s4-r4.md` Q3, E5-E7)
- A Decaying multisig over mr's 4,096-path work limit was refused only at Mint, after n keys were pasted. Step 3's gate item 12 now runs mr-codec's own `cost::path_limit` on each template, keyless. RED row: `s4_refuges_gate_order` item 12 (10 people at the default and 8 needing 8 then 1 refused; 9 at the default not; agreement with `mr create` over n = 2 to 12, every k0 and k1, and two Decaying paths in one refuge), with mr row S4-M21; its GREEN commit closes this line.

## s4-spec-r4-1

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (M-1)
- S4-8 `role` letters: "in letter order ... main seed's letter followed by their emergency seed's" is ambiguous when the emergency letter sorts first, and silent for a Creator whose only path is an Emergency key. mr's output is identical for B,F and F,B (run). Text: "The letters are the person's main seed's letter (when they have a main seed) followed by their emergency seed's, whatever their order; e.g. `creator=creator:B,F`."

## s4-spec-r4-2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A2: classic is disabled, with its reason, on a refuge with no lock; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (M-2)
- Advanced's "Slot table: classic" on a refuge with no lock is refused by mr ("preset classic needs a lock ... use preset none", exit 1). It fails closed at Mint. Owed: the build hides or disables classic for a refuge with no wait and no Not before, giving that mr text as the reason.

## s4-spec-r4-3

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A12: items 10 and 13 name people who hold a key; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (M-3)
- S4-6 gate item 10: ", or remove every emergency key path" cannot fix n = 18 on its own, and "remove a person at step 2" is false advice for an Executor-only person (no seed). Owed: "remove a person who holds a key at step 2".

## s4-spec-r4-4

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (M-4)
- S4-3's notice "<row title> is now only an executor, so <n> spending path(s) were removed" reads "1 spending path were removed". Fix: "... so <n> spending path(s) <was|were> removed ...", with "was" for n = 1.

## s4-spec-r4-5

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (S1)
- Owning phase: S4 build
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (N-1)
- S4-4's name rule ("no control character", "no space at its start or end") does not name the classes. mr refuses Cc (U+0085, run) and accepts NBSP, U+3000, U+200B and U+2028. State Rust `char::is_control` and `str::trim`, which are stricter and never mint a refused name.

## s4-spec-r4-6

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A1: Mint's refusal reads at least 456 days; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
- Source: review `design/agent-reports/review-w14s2-s4-spec-r4.md` (N-2)
- Mint's refusal "at least 455 days after the current block's time": the floor is 39,321,000 s = 455.1 days, so a date exactly 455 days ahead is refused under that text. Owed: "at least 455.1 days (39,321,000 s)" or "more than 455 days".

## s4-build-spec-ui-8-3

- Tier: S4 build (`design/PLAN_w14s2_s4.md`)
- Status: closed (G1 GREEN and G9)
- Owning phase: S4 build
- Source: `design/SPEC_w14s2_s4_create.md` S4-13 item 1.
- SPEC_ui §8.3 table row 1's intro is replaced with S4-1's text in the GREEN of plan group G1 (`create_round::create_texts_are_the_specs` reads it), and the pointer line to S4 is added in G9 with the 16 SPEC_ui cites past §8.3's title moved by 2 (plan G1 paragraph). Closed by G9 GREEN.

## s4-build-pin-bump

- Tier: S4 build (`design/PLAN_w14s2_s4.md`)
- Status: closed (S0 commit; G9 gate green)
- Owning phase: S4 build
- Source: `design/SPEC_w14s2_s4_create.md` S4-13 item 2.
- The mr-codec pin moves to 93643997723a42eff286ae28d7022a8ab4c6cee2 or later (plan step S0); the spec gate is re-run against it in S1 and G9. Closed by the S0 commit once G9's gate is green.

## s4-build-toolkit-manual-none

- Tier: S4 build (`design/PLAN_w14s2_s4.md`)
- Status: closed (G9 gate green)
- Owning phase: S4 build
- Source: `design/SPEC_w14s2_s4_create.md` S4-13 item 3.
- No toolkit manual change: the build prints no new `mr` or `md-cli` flag or text. The plan gate greps the manual for the W-LOUD line and `--hot-cold-seed`. Closed by G9 GREEN if the grep holds and no `mr`/`md-cli` text changed.

## s4-plan-r1-m1-step-p-stale

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-1.
- PLAN line 11 and Step P are stale: 19e935e (now on main) already made both the ci.yml and run-decision.sh edits, so Step P has nothing left to do. Fix: drop Step P and its table row, or say it is done.

## s4-plan-r1-m2-s1-proof-command

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-2.
- S1 (the E1 to E11 spec edits) prints no proof command; only `green` passes `--want-post-edits`. Fix: add to S1 "`scripts/plan-w14s2-s4-check.py --want-post-edits` (with the gate's PLAN, SPEC, COV and FOLLOWUPS) gives 0 failures".

## s4-plan-r1-m3-s1-no-reflow

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-3.
- A reflow of the spec paragraphs at S1 moves coverage line numbers and fails part 1. Fix: tell the implementer "edit in place, no reflow" (E1 to E11 applied inline give 0 failures).

## s4-plan-r1-m4-new-once-claim

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-4.
- The plan says the checker proves the E-edit "new present once", but the checker tests only presence, not the count. Fix: count the new text, or say "present".

## s4-plan-r1-m5-red-reason

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-5.
- `red <group>` checks that all of the group's rows fail, not that they fail for the stated reason (`not implemented`) or that nothing else newly fails. Fix: grep the run log for the panic text per row, and run the workspace suite at RED.

## s4-plan-r1-m6-g1-existing-red

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-6.
- G1's rewritten existing tests have no printed RED command or expected count (on the unmodified code with the new assertions: view 6 failed; gui 3 failed and 3 passed). Fix: print both commands and counts.

## s4-plan-r1-m7-e11-position

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-7.
- E11's position in the spec (which text it replaces, or which paragraph it goes after) is not stated. Fix: name the anchor (gate item 9's Creator variant).

## s4-plan-r1-m8-455-current-text

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-8.
- The row `s4_secondary_date_mint_refusal` lacks the "use the current text until the follow-up is decided" sentence that the plan gives the other parked texts (s4-spec-r3-2, s4-spec-r4-6). Fix: add it to the row.

## s4-plan-r1-m9-pin-bump-closer

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-9.
- FOLLOWUPS `s4-build-pin-bump` says "Closed by the S0 commit once G9's gate is green"; S0 is not a GREEN and the plan's closing table says S0 then G9. Fix: pick one wording.

## s4-plan-r1-m10-card-mutant

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-10.
- The `s4_build_my_own_card` mutant ("appends the card to the preset list") cannot be told apart by the row as written. Fix: pin the card count (4) and its position (last).

## s4-plan-r1-m11-key-typed-field

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-11.
- "with a key typed" (`s4p_key_fields_after_change`) does not say which entry field. Fix: name the field (seat 1's key record).

## s4-plan-r1-m12-e5-leg-fixture

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-12.
- The E5 advice "pick its letter at step 4" has nothing to pick when L1 and L2 already differ. Fix: make the row's fixture's letters collide, or drop the leg.

## s4-plan-r1-m13-g8-red-stub

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` M-13.
- G8 RED for the Slint properties does not say how the stub fails (a missing property is a compile error, not a test failure). Fix: RED declares the properties unbound (empty), so each row fails on its assertion.

## s4-plan-r1-n1-gate-pin-var

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-1.
- Gate line 67 assigns an unused `pin`; `grep -q "$rev"` passes on an empty `$rev`. Fix: drop `pin`; fail when `$rev` is empty.

## s4-plan-r1-n2-mutants-part

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-2.
- The plan's implementer protocol names a gate part "mutants"; no such part exists (the numeric mutants are the checker's section 8). Fix: say "part 1 (checker section 8)".

## s4-plan-r1-n3-sets-equal

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-3.
- The plan says the existing-tests "sets are equal"; the checker tests only that each name occurs. Fix: say "each is named", or compare sets.

## s4-plan-r1-n4-round-mutant

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` N-4.
- `s4_days_encoding`'s mutant text "floor or round instead of ceil (d = 1 gives 4194472)": round gives 4194473 (= ceil) at d = 1; only floor gives 4194472, and d = 91 catches both. Fix: "floor (d = 1 gives 4194472) or round (d = 91 gives 4209660)".

## s4-plan-r1-i5-gate13-wording

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: deferred-minor
- Owning phase: wording review (mnemonic-refugium `design/WORDING_REVIEW.md` master list)
- Source: `design/agent-reports/review-w14s2-s4-plan-r1.md` I-5 (architect ruling, erratum S4-E1).
- The new step 3 gate item 13 text "This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person at step 2." is auto-approved (Brian 2026-10-14, wordings deferred) and goes on the master list for the dedicated wording review.

## s4-plan-r2-m1-g5-item13-fixture

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r2.md` M-1.
- G5 `s4_refuges_gate_order` item 13 legs leave the fixture open (which people sit on the 5-person path, each path's k and wait, refuge 1's waits); the seat count and so the output cannot change. Suggested: "on the 5-person path the first five people in step 2 order (the first four for M22b); every path keeps its Multisig default keys and has no wait; in the two-refuge leg refuge 1's paths have no wait and refuge 2's path 2 has a wait of 4,321 blocks."

## s4-plan-r2-m2-gate13-remedy-paths

- Tier: S4 spec erratum S4-E1 (`design/SPEC_w14s2_s4_create.md` step 3 gate item 13)
- Status: deferred-minor
- Owning phase: wording review (with `s4-plan-r1-i5-gate13-wording`, mnemonic-refugium WORDING_REVIEW S4P-W1)
- Source: `design/agent-reports/review-w14s2-s4-plan-r2.md` M-2.
- Seats grow with paths per seed, so 33 seats can come from few people on many paths; the remedy names neither fewer paths nor that removing a person may not suffice. Fails closed. Suggested: "...at most 32: put fewer people, or fewer spending paths, on one refuge, or remove a person at step 2."

## s4-plan-r2-n1-gate-target-dir

- Tier: S4 plan (`design/PLAN_w14s2_s4.md` lines ~39-40)
- Status: closed (S1)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r2.md` N-1.
- A build outside the devShell then the gate inside it share `target/` and recompile (toolchains differ, ~77 s). Suggested: use a separate CARGO_TARGET_DIR for the gate.

## s4-plan-r2-n2-page-intros-step4

- Tier: S4 plan (`design/PLAN_w14s2_s4.md` line ~401)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met, or the next S4 plan fold)
- Source: `design/agent-reports/review-w14s2-s4-plan-r2.md` N-2.
- `s4p_page_intros_and_statuses` header says "step 4 no gate" but its Expect line and group (G5) test nothing about step 4. Drop the phrase or move that leg to G6.

## s4-plan-r3-i1-g3a-singular

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (GREEN G3a)
- Owning phase: S4 build
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` I-1, folded as its exact fix text (plan line ~242 + gate `run_group`)
- nextest prints `1 test run:` for the one-row group G3a. RED row: at G3a's RED commit `scripts/plan-w14s2-s4-gate.sh red G3a` prints `ok   RED G3a: 1 rows run, all fail`; its GREEN commit (gate `green` passes G3a) closes this line.

## s4-plan-r3-i2-records-mount

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (GREEN of s4-build-choices13-code: full green gate at its head, ok ci: clippy, RESULT: 0 failure(s))
- Owning phase: S4 build
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` I-2, folded as its exact fix text (plan line ~107)
- Mount `support/menu_records.rs` from `create_menu.rs` alone (`#[allow(dead_code)]` + `#[path]` + `mod menu_records;`). Must-decide closed by the fold; the commit adding the records file shows `cargo clippy --locked --workspace --all-targets -- -D warnings` -> `Finished`, and closes this line.
- Closure (architect s4-build-choices-13 Q2): the mount is unchanged since `590da12`, beside `#[allow(dead_code)] mod support;` (plan text amended to match). The next commit that records a full `green` gate at its head (the GREEN of `s4-build-choices13-code`) closes this line, citing that gate's `ok ci: clippy`.

## s4-plan-r3-i3-mutation-gate

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (cited in the Settled section of coordinator/briefs/whole-diff-w14s2-s4-s2.md: f91d152 hard part caught 70, missed 120; re-runs at the landed head 6e89edcd: refugium-view caught 55, MISSED 4, all graded equivalent in whole-diff-w14s2-s4-s2.md; mr-gui caught 56, MISSED 2; each "unviable 5" is SIGKILLed builds, see coordinator/agent-reports/architect-s4-close.md)
- Owning phase: S4 build
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` I-3 (design question; resolved by the controller from the standing rule RULES-main "Mutation gate and risk class": the controller runs `coordinator/scripts/mutation-gate.sh` before any review)
- G9 no longer lists a mutation gate as an implementer step; the controller runs `mutation-gate.sh <worktree> origin/master` on the build head before the whole-diff review. Closed when that run's summary is cited in the review brief's Settled section.

## s4-plan-r3-m1-mr-row-count

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (S1)
- Owning phase: S4 build (fix inline when met)
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` M-1.
- Stale count: plan 15-16 says `32 mr rows`; gate prints `mr rows 34`. Fix: "34 mr rows".

## s4-plan-r3-m2-changelog-pin

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (S0)
- Owning phase: S4 build (fix inline when met)
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` M-2.
- `CHANGELOG.md:8` names mr-codec `d954848b`; S0 makes it false. Fix: add to S0 "and `CHANGELOG.md` line 8 (`d954848b` -> `93643997`)".

## s4-plan-r3-m3-red-moves-mod-cite

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met)
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` M-3.
- RED commits edit `create/mod.rs` above line 1006, breaking the spec cite `mod.rs:1006 "fn token"` at RED; plan 272-275 re-points only GREEN. Fix: "Each RED or GREEN that moves ...".

## s4-plan-r3-n1-red-no-fail-fast

- Tier: S4 plan (`design/PLAN_w14s2_s4.md`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met)
- Source: `design/agent-reports/review-w14s2-s4-plan-r3.md` N-1.
- Printed RED command (plan 241) lacks `--no-fail-fast`, which the gate has. Add it.

## s4-build-stop1-n1-checker-ok-after-fail

- Tier: S4 plan tooling (`scripts/plan-w14s2-s4-check.py`)
- Status: closed (lapsed: the S4 plan is built; coordinator/design/agent-reports/architect-s4-build-choices-14.md Q3)
- Owning phase: S4 build (fix inline when met)
- Source: `coordinator/design/agent-reports/architect-s4-build-stop-1.md` Nit.
- The checker prints its "8 existing tests named" ok line even after that check fails; the overall RESULT still fails. Print ok only on pass.

## s4-build-choices1-q2-later-row-pair

- Tier: S4 spec/plan (S4-3 item 6; plan row `s4_people_gate_order`)
- Status: closed (G2b)
- Owning phase: S4 build (next round, before G3c continues)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-1.md` Q2, folded as its exact Edits 1-2
- Gate item 6's duplicate pair is found by its later row (first row whose title case-insensitively matches an earlier one, with the lowest such earlier row). RED row: the new `s4_people_gate_order` leg (Alice, Bob, bob, alice -> names "Bob" and "bob", notice under "bob" only) fails at 35b7ede; the GREEN commit changing `people.rs` `duplicate()` closes this line.

## s4-build-choices2-code

- Tier: S4 spec/plan (S4-5 number fields, summaries, Decaying `<w1>`; S4-3 picker; plan G3b/G3c rows)
- Status: closed (GREEN G3b2)
- Owning phase: S4 build (next round, before G4)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-2.md` Q1, Q4, Q5, folded as its exact Edits 1-10
- Q1 comma parse ("1,5" days is silently 15 today), Q4 Decaying summary with a refused path/decay wait, Q5 opening the picker in another refuge acts as the open picker's Cancel and re-opening the same refuge keeps ticks. RED legs (Edits 6, 7, 9) seen failing at c318d33's code; plant-proved legs (Edits 8, 10) shown failing with the named fault planted. The GREEN commit fixing the code closes this line.

## s4-build-choices3-code

- Tier: S4 spec/plan (S4-4 offers, picker/editor on refuge removal; plan G3c/G5 rows)
- Status: closed (GREEN G5)
- Owning phase: S4 build (next round, before G4)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-3.md` Q2, Q4, Q5, folded as its exact Edits 1-5
- Q5: pressing an M2/M3 offer while a picker is open first does that picker's Cancel (code: `offer_press`). Owed legs: Edit 3 (removing a refuge closes its picker/editor), Edit 4 (offer press cancels the open picker), Edit 5 (Warnings part position, G5). Each leg is seen failing on unmodified code, or, where the code already behaves, shown failing with the named fault planted. The commit making the last of them GREEN closes this line.

## s4-build-choices4-code

- Tier: S4 spec/plan (gate item 12 oracle, G5 rows, S4-8 slots on level switch, Warning B text)
- Status: closed (GREEN G5)
- Owning phase: S4 build (round h, G5)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-4.md` Q1-Q3, folded as its exact Edits 1-15 (98954cc)
- Owed: regenerate `crates/refugium-view/tests/support/menu_records.rs` from `records --emit` (105 entries, j = 0 to 14); merge the `s4_refuges_gate_limits` legs into `s4_refuges_gate_order` as a helper; fix the `mr_too_many` oracle (one key record per seat; any other refusal than the path line or the two later refusals fails the row) and add the two-Decaying-multisig and Not before legs (working code: `/scratch/cache/arch-s4-choices4/oracle-legs.diff`, drop its `arch4_probe*` tests); Q3.2 Advanced->Guided resets every refuge's Slots to none as a step 3 change; Q3.9 Warning B "1 day" at d = 1; RED legs for plan Edits 2, 3, 4; re-point spec l.640 cite `mod.rs:1926` to the current `fn token` line. Closed by the GREEN commit that makes the static gate `RESULT: 0 failure(s)` with these legs green. Closed at GREEN G5 with one part open: the Q3.2 leg's "clears a Minted card" assertion cannot be seen while a Build my own model has no seats to key (`seat_count` is 0 for it), so `s4_shapes_file` asserts the Slot table reset only; the code does call `changed(true)`. Asserting it is reported to the architect (build report, round h).

## s4-build-choices5-code

- Tier: S4 spec/plan (S4-6 item placement, step 3 notices, Minted card on level switch; plan G3b/G5/G7 rows)
- Status: closed (GREEN G7)
- Owning phase: S4 build (next round, G6)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-5.md` Q1-Q3, folded as its exact Edits 1-7
- Owed: `set_refuge_classic` calls `plane_changed()` (RED leg, Edit 5; seen failing at 2603d3f); a model call giving each gate item's place (RED leg, Edit 4); the G7 leg of Edit 2 (proved by its two mutants), which also closes the open part of `s4-build-choices4-code`; the `checks.rs` doc comment above `GATE_HEIGHT` describes the height (Nit). Closed by the GREEN commit that makes the last of these legs green.

## s4-build-choices6-code

- Tier: S4 spec/plan (S4-6 item 1 placement, S4-7 cleared-keys notice; plan G5/G7 rows)
- Status: closed (GREEN fix)
- Owning phase: S4 build (next round, G7)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-6.md` Q1-Q2, folded as its exact Edits 1-5
- Owed: `sync_menu_seats` drops seats no longer on the card from the notice and clears the notice when none is left (RED leg, Edit 4; seen failing at f110193); the item 1 leg of Edit 2 (proved by its mutant); the `at_top` doc comment says item 1 shows only in the bar (Nit). Closed by the GREEN commit that makes the last of these legs green.

## s4-build-choices7-code

- Tier: S4 spec/plan (S4-7 result clearing, S4-9 pre-call refusal and W84; plan G7 rows)
- Status: closed (GREEN legs)
- Owning phase: S4 build (next round, before G8)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-7.md` Q1-Q2, folded as its exact Edits 1-8
- Owed (tests only; no production code): the W84 leg of Edit 6 with its mutant seen failing; in `s4p_mr_warnings_shown` the assert comparing `menu::mint::warnings` with the card removed and the W-LOUD prefix check replaced by S4-M16's full line, once (Edit 7), with the "drops mr warnings" mutant seen failing. Closed by the commit that makes both legs green.

## s4-build-choices8-code

- Tier: S4 plan G3b and G8 rows; refugium-view constants
- Status: closed (GREEN G8)
- Owning phase: S4 build (round l or next; before GREEN of the people page)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-8.md` Q1, folded as its exact Edits 1-5
- Owed: production code `menu::BMO_PEOPLE_INSTRUCTION`, `menu::ROLES_LABEL`, `menu::ADD_PERSON` with Edit 1's leg (RED E0425, then GREEN, its mutant seen failing); the stub `CreateBridge.tick-role(int, int, bool)`; `s4p_people_on_screen` and `s4_editor_on_screen` rewritten and `s4_plane_on_screen`'s "Remove refuge" replaced by its spoken name, as Edit 2, each RED seen at the line Edit 2 gives; `all_shown` refusing an empty text. Closed by the commit that makes Edit 1's leg green and, for the gui rows, by GREEN G8.

## s4-build-choices9-code

- Tier: S4 plan G8 rows; refugium-view doc comment; mr-gui people and seeds pages
- Status: closed (GREEN G8 Mint page; clippy exit 0)
- Owning phase: S4 build (round m or next; before GREEN G8)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-9.md` Q1-Q2, folded as its exact Edits 1-5
- Owed: `cargo clippy --locked --workspace --all-targets -- -D warnings` seen exiting 0 (at bfb7971 it failed, `missing documentation for a constant` at menu/mod.rs:65; round m's d9b4c4b moved `BMO_INTRO_2`'s doc comment back); `s4p_people_on_screen` given Edit 1's page legs with its five mutants seen failing; `s4p_seeds_on_screen` rewritten as Edit 2 (RED seen at the line Edit 2 gives, then GREEN with the seeds page, its four mutants seen failing); the seed pills drawn as `Pill`s labelled with the letter alone, `spoken` empty, the refusal as `reason`. Closed by GREEN G8.

## s4-build-choices11-code

- Tier: S4 plan G8 rows; mr-gui plane page
- Status: closed (GREEN G8 out-of-range arms; clippy exit 0)
- Owning phase: S4 build (round o or next; before GREEN G8)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-11.md` Q1-Q2, folded as its exact Edits 1-7
- Owed: `sync_bands` in place of the fresh `bands` model per redraw, with the plan's focus legs in `s4_plane_on_screen` and `s4_editor_on_screen` (RED "1" for "12", then GREEN, two mutants seen failing); the picker's "About <type>" buttons and their leg (RED `the screen does not show "About Primary heir"`, three mutants); `CrEdPart.field-label` with "Not before (date)" under Date (UTC) and its leg; the step 3 callbacks' coded ints outside their range changing nothing (`set-path-keys`, `set-path-unit`, `set-path-field`, `set-nb-mode`; unreachable from the page, so no row). Closed by GREEN G8.

## s4-build-choices11-a11y

- Tier: mr-gui plane page, spoken names
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (one small refugium-wallet PR before S4 closes; coordinator/agent-reports/architect-s4-close.md Q2)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-11.md` Q2
- Owed: Tab reaches each path row's "Edit" and "Remove" and each Keys stepper's buttons by a name that does not say which path or which stepper: two refuges' paths read "Edit", "Remove" alike, and a Decaying multisig's two steppers both read "Fewer keys", "More keys". Proposal to rule then: spoken "Edit spending path <j> of <refuge name>" and "Remove spending path <j> of <refuge name>" (S4-6 item 8's phrasing), and "Fewer keys at first" / "More keys after the wait" on a Decaying multisig.
- Ruled (architect-s4-close Q4): spoken "Edit spending path <j> of <refuge name>" and "Remove spending path <j> of <refuge name>" (create.slint:1429, :1434); a Decaying multisig's steppers "Fewer keys at first" / "More keys at first" and "Fewer keys after the wait" / "More keys after the wait" (create.slint:1274, :1287; a Multisig keeps "Fewer keys" / "More keys"). An accessibility row finds each by that name, seen failing before the change; the words go to WORDING_REVIEW per Brian 2026-10-14. Closed by its GREEN commit.

## s4-build-choices12-code

- Tier: S4 plan G7 row `s4_minted_who_can_spend`; refugium-view `CreateModel::step5`
- Status: closed (GREEN s4_minted_who_can_spend kit titles; mutants seen failing)
- Owning phase: S4 build (round p or next; before G9's green gate)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-12.md` Q1, folded as its exact Edits 1-2
- Owed: Build my own's step 6 kit cards titled from step 2's people by role token, not from the preset's rows, with the plan leg in `s4_minted_who_can_spend` (RED `["Creator's kit", "Kit", "Kit"]`, then GREEN, one mutant seen failing). Closed by its GREEN commit.

## s4-build-choices13-code

- Tier: S4 plan G8 row `s4_editor_on_screen`; mr-gui `MenuPicker`
- Status: closed (GREEN s4_editor_on_screen About text body face and place; two mutants seen failing)
- Owning phase: S4 build (round r or next; its GREEN re-runs the full green gate)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-13.md` Q1, folded as its exact Edits 1-4
- Owed: the picker's info text in the body role (IBM Plex Sans 15 px, not `SelectableText`'s Plex Mono 14 px default) and drawn above every disabled pill's reason, with the plan leg in `s4_editor_on_screen` (RED `(Some("IBM Plex Mono"), Some(14.0))`, then GREEN, two mutants seen failing). Closed by its GREEN commit.

## s4-build-choices14-owning-phase

- Tier: FOLLOWUPS bookkeeping (the S4 build's deferred minors)
- Status: closed (re-homed by the Appendix A of coordinator/agent-reports/architect-s4-close.md)
- Owning phase: S4 close: the controller, in the commit that closes `s4-plan-r3-i3-mutation-gate`
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-14.md` Q3
- Owed: 46 deferred-minor lines still name "S4 build" as their owning phase, a phase that ends at that commit. Re-home each one in that commit. (1) The 24 `s4-spec-*` lines follow the plan's "Deferred minors: disposition". `s4-spec-r2-n3-creator-heir-tests`, `-r1-m3-no-path-notice-n0`, `-r1-m8-decay-wait-counts`, `-r1-n7-decay-wait-format` and `s4-spec-r3-6` become `closed (plan disposition)`. `s4-spec-r1-m1-same-utc-day` (E1 applied; its 455-day half is with `s4-spec-r3-2`) and `-r1-m4-pill-and-field-undecided` (pill half closed) move to the owning phase "next S4 spec fold". So do 16 of the 17 parked lines; the 17th, `s4-spec-r3-3`, goes to "S3 wording". (2) The 21 `s4-plan-r*` lines and `s4-build-stop1-n1-checker-ok-after-fail` each name a defect in the S4 plan, its gate script or its checker, which no later phase runs. Each becomes `closed (lapsed: the S4 plan is built)`.


## s4-wd-s1-m1-kit-titles-two-roles

- Tier: S4 build (Build my own, step 6 kit cards)
- Status: closed (design/SPEC_preset_multi_role.md §PM-6 states walk K2 for kit titles, "<row title>'s kit (<Role>)" for a person with more than one kit; architect O3)
- Owning phase: the Preset multi-role phase (its spec words the kit titles of a person with several roles; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s1.md` M-1.
- Step 6 kit cards of a person with two roles are all titled "<name>'s kit" (two "Bob's kit" in bmo_multi_roles); they differ only in their role line, and the count lines list seat names that contain ", key 1"/", key 2", so a comma-joined list reads ambiguously. Labels only; fails closed.

## s4-wd-s1-m1-kit-notes-disclosure

- Tier: S4 build (Build my own, step 6 kit cards)
- Status: closed (GREEN G6)
- Owning phase: the Preset multi-role phase's build (with the kit titles; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `agent-reports/grade-fix-two-role-kit-lines.md` section 2 (Minor), under M-1.
- The two kit cards of one person with two roles share one notes disclosure (`Disclosure::KitNotes(token)` is keyed by the person's token): opening one card's notes opens the other's. Fix: key `Disclosure::KitNotes` by the card's index or its header label. Fails closed.

## s4-wd-s1-n1-stale-pin-comment

- Tier: S4 build (`Cargo.toml`)
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (one small refugium-wallet PR before S4 closes; coordinator/agent-reports/architect-s4-close.md Q2)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s1.md` N-1.
- The comments above the mr-codec pin and the miniscript patch still say mnemonic-refugium master d954848b (PR 146) though the rev is now 93643997 (the patch rev ff4732e5 matches mr at 93643997). Update the comment text. Also Cargo.toml:49 ends on the fragment "Upstream master" before "Kept by decision": finish or drop it. Closed by its commit.

## s4-build-r2-m1-gate-fn-name

- Tier: S4 build (refugium-view Create model)
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (one small refugium-wallet PR before S4 closes; coordinator/agent-reports/architect-s4-close.md Q2)
- Source: `design/agent-reports/whole-diff-w14s2-s4-r2.md` M-1
- Owed: `date_refusal_gate` returns the whole step 3 gate's reason, not only a date refusal; rename it `step3_gate_off` (mod.rs:2775, 2846, 2952, 2975 at 5b2a3c9c) so its name says what it checks. Closed by its commit.

## s4-build-r2-m2-secondary-heir-crossing-row

- Tier: S4 build (refugium-view Create model tests)
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (one small refugium-wallet PR before S4 closes; coordinator/agent-reports/architect-s4-close.md Q2)
- Source: `design/agent-reports/whole-diff-w14s2-s4-r2.md` M-2
- Owed: no row moves the clock past a Secondary heir's earliest allowed date with step 4 or 5 open and reads Mint's and the path line's reason (the S4-6 Secondary heir date text); `rv_refused_lock_dropped` covers only a Multisig Not before date. A refugium-view row: the model's `set_now` moves the clock (no mr-gui seam), a second assert block in `rv_refused_lock_dropped` (create_menu.rs:3916) with `PathKind::SecondaryHeir`, seen failing with its branch of `nb_refusal` mutated. Minor by the likelihood test (U9 at run.rs:110 still refuses at Mint); built here because it is the same family and S4-owned. Closed by its GREEN commit.

## s4-build-choices15-refresh-clock-row

- Tier: S4 build (mr-gui Create `refresh` and `start_mint`)
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (one small refugium-wallet PR before S4 closes; coordinator/agent-reports/architect-s4-close.md Q2)
- Source: `coordinator/design/agent-reports/architect-s4-build-choices-15.md` Q3; `design/agent-reports/whole-diff-w14s2-s4-r2.md` I-1
- Owed: the same seam must also cover `start_mint`, which calls `model.set_now(SystemClock.now())` before Mint is judged (r2 I-1: without it, a window left idle across 00:00 UTC at step 5 mints a Not before date that is already today, so its lock opens at once); its row deletes that call as its mutant. And no row shows that mr-gui's Create `refresh` passes the wall clock to the model (`ctl.model.set_now(SystemClock.now())`): `create_round` reads `SystemClock` itself, so its harness cannot move the clock. The seam: `create_round`'s install takes a `refugium_node::node::Clock`, as `shell::install` takes a `MonotonicClock`; then a `create_round_behaviour` row moves that clock past a Not before date with step 5 open and reads Mint's reason (S4-9 "Step 3's gate at steps 4 and 5"), with the `set_now` call deleted as its mutant. Without the call, a session that crosses 00:00 UTC judges dates against the day the model was made. A date entered as tomorrow is then not refused once it is today, but its `after()` still derives, so no lock is dropped.
- Grade: Important for its `start_mint` half (architect-s4-close Q2): that call is the whole fix of r2 I-1, a wrong result (a lock already open at Mint), and no row or generated mutant sees it (cargo-mutants makes no mutant at create_round.rs:584 or :1543; with :584 deleted, the mr-gui suite still passes, see the report). The `refresh` half alone stays Minor (choices-15 Q3) and rides the same seam.
- Seam (replaces "install takes a Clock"): `CreateHandle::set_clock(Arc<dyn Clock>)` beside `set_api` (create_round.rs:83), defaulting to `SystemClock`, read by `start_mint`, `refresh` and the `run_mint` call (now :584, :1543, :619); no caller of `install` changes. Two `mr-gui` rows, each seen failing with its own call deleted: (a) Not before tomorrow at step 3, step 5 open, the test clock moved a day with no redraw, Mint pressed: Mint refuses with step 3's reason; (b) the same with a redraw and no press: the screen shows that reason. Closed by its GREEN commit.

## s4-build-s2-1

- Tier: S4 build (refugium-view Create model)
- Status: closed (design/SPEC_preset_multi_role.md §PM-7 line 1 ratifies today's behaviour; walk Q7, Brian "A")
- Owning phase: the Preset multi-role phase's spec (a Create-menu behaviour line; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s2.md` M-1
- Owed: Back from step 4 stays enabled-by-rule when a date Not before has gone by (mod.rs:2667); no spec line decides it. Test `s2_back_from_step_four_when_a_date_has_gone_by` pins today's behaviour.

## s4-build-s2-2

- Tier: S4 build (refugium-view Create model)
- Status: closed (design/SPEC_preset_multi_role.md §PM-7 line 2 ratifies today's behaviour; walk Q7, Brian "A")
- Owning phase: the Preset multi-role phase's spec (a Create-menu behaviour line; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s2.md` M-2
- Owed: setters called with an unchanged value keep a Minted card; no spec line decides it. Test `s2_unchanged_setters_keep_minted_card` pins today's behaviour.

## s4-build-s2-3

- Tier: S4 build (refugium-view Create model)
- Status: closed (design/SPEC_preset_multi_role.md §PM-7 line 3 ratifies today's behaviour; walk Q7, Brian "A")
- Owning phase: the Preset multi-role phase's spec (a Create-menu behaviour line; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s2.md` M-3
- Owed: choosing the same preset again keeps the keys; no spec line decides it. A test in `create_round.rs` pins today's behaviour.

## s4-build-s2-4

- Tier: S4 build (refugium-view Create model)
- Status: closed (design/SPEC_preset_multi_role.md §PM-7 line 4 ratifies today's behaviour; walk Q7, Brian "A")
- Owning phase: the Preset multi-role phase's spec (a Create-menu behaviour line; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s2.md` M-4
- Owed: picker sanitising (`picker_add_reason`, `remove_path`) has no spec line. Test `s2_picker_sanitising_reason_and_editor` pins today's behaviour.

## s4-build-s2-5

- Tier: S4 build (refugium-view Create model)
- Status: closed (design/SPEC_preset_multi_role.md §PM-7 line 5 ratifies today's behaviour; walk Q7, Brian "A")
- Owning phase: the Preset multi-role phase's spec (a Create-menu behaviour line; coordinator/agent-reports/architect-s4-close.md Q3)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s2.md` M-5
- Owed: `template_text` numbering in a second refuge has no spec line. (Test `s2_second_refuge_rows_numbers_and_templates`, create_menu.rs:4018, pins today's behaviour; `template_text` has no caller in crates/*/src.)

## s4-build-s2-6

- Tier: S4 build (refugium-view Create model)
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (one small refugium-wallet PR before S4 closes; coordinator/agent-reports/architect-s4-close.md Q2)
- Source: `design/agent-reports/whole-diff-w14s2-s4-s2.md` N-1
- Owed: bound `Plane::default_name`'s `find` loop (plane.rs:54); the mutant deleting its `!` is caught only by a hang (TIMEOUT). Fix: take `MAX_REFUGES + 1` candidates before `find` (at most `MAX_REFUGES` names are taken, so one is always free and behaviour is unchanged); the existing "Vault 2" rows (create_menu.rs:520, 1637) then fail the `!` mutant fast. Closed by its commit, with that mutant seen failing.

## s4-mut-gui-focus-survivors

- Tier: S4 build (mr-gui Create, advisory mutation survivors)
- Status: closed (GREEN G7 c279361: kill rows for 1294:27, 1294:45, 1331:62; 1294:37 `&&` to `||` is equivalent, architect-preset-g8 Q2)
- Owning phase: the Preset multi-role phase's build (the next mr-gui Create build; RULES-main-detail advisory survivors; coordinator/agent-reports/architect-s4-close.md)
- Source: `coordinator/agent-reports/grade-gui-survivors-d73cde0.md`; re-run /scratch/cache/mutation-gate/w14s2-s4-build-6e89edcd-gui
- Owed: rows that kill create_round.rs 1294:27, 1294:37, 1294:45 (`sync_bands`) and 1331:62 (`sync_people`); each changes only which nested model keeps the widget (identity and focus), not a shown value. At 6e89edcd 1331:62 is MISSED and the three 1294 mutants are "unviable" only because their builds were SIGKILLed, so none is killed. 852:17 (`kind: 0` = Default) is equivalent.

## s4-close-c11-wording-review

- Tier: S4 close (wording list, mnemonic-refugium)
- Status: open
- Owning phase: S4 close build (landing)
- Source: design/FIX_w14s2_s4_close.md item 7 (c11); author report M-A; coordinator routing
- Owed: add the six c11 spoken names to mnemonic-refugium design/WORDING_REVIEW.md as S4C-W1..S4C-W6 under the S4 section (auto-approved, Brian 2026-10-14): "Edit spending path <j> of <refuge name>", "Remove spending path <j> of <refuge name>", "Fewer keys at first", "More keys at first", "Fewer keys after the wait", "More keys after the wait".

## s4-close-fix-r1-n1

- Tier: S4 close FIX review r1 (nit)
- Status: closed (GREEN G8)
- Owning phase: Preset multi-role phase
- Source: `coordinator/agent-reports/review-fix-s4-close-r1.md` N-1
- Owed: FIX L998 and L1000 define "RED tree" / "Proof tree" twice in a row; drop L998's copy.

## s4-close-fix-r1-n2

- Tier: S4 close FIX review r1 (nit)
- Status: closed (GREEN G8)
- Owning phase: Preset multi-role phase
- Source: `coordinator/agent-reports/review-fix-s4-close-r1.md` N-2
- Owed: design/PLAN_w14s2_s4.md:637-638 ("the path rows' "Edit" and "Remove" have no spoken name") becomes historical; a plan, so no edit needed, but no pointer says so.

## s4-close-fix-r1-n3

- Tier: S4 close FIX review r1 (nit)
- Status: closed (GREEN G4 c1e25e7)
- Owning phase: Preset multi-role phase
- Source: `coordinator/agent-reports/review-fix-s4-close-r1.md` N-3
- Owed: refugium-view create/mod.rs:2709 "R-7: step 5's Save is step 4's ..." is in `q` terms (Guided 5 or Build my own 6) next to the code the FIX re-keys; the FIX re-words the mr-gui and Slint comments but not this one.

## s4-close-fix-r1-n4

- Tier: S4 close FIX review r1 (nit)
- Status: deferred-minor
- Owning phase: wording review (WORDING_REVIEW, spoken-name duplicates)
- Source: `coordinator/agent-reports/review-fix-s4-close-r1.md` N-4
- Owed: two refuges with the same name (refused by step 3's gate, but on screen while typing) give two identical "Edit spending path 1 of <name>" names; the same as today's "Remove <name>" (author N-4 territory), so wording-level only.

## s4-close-fix-r1-n5

- Tier: S4 close FIX review r1 (nit)
- Status: closed (GREEN G7 c279361)
- Owning phase: Preset multi-role phase
- Source: `coordinator/agent-reports/review-fix-s4-close-r1.md` N-5
- Owed: row (b) `s4c_redraw_reads_the_clock` reads the bridge property `mint_reason`, not the shown bar text, against the FOLLOWUPS ruling "the screen shows that reason"; P1543 still makes it fail, so it guards what it must.

## s4-bmo-path-line-call

- Tier: S4 close (mr-gui Create, Build my own step 4)
- Status: closed (GREEN, S4 close build, design/FIX_w14s2_s4_close.md)
- Owning phase: S4 close build (fix/w14s2-s4-close, beside item 8)
- Source: coordinator `agent-reports/walk-mrgui-2of3-heirs-emergency.md` Round 2 R4 (shots 101-105); `coordinator/agent-reports/architect-walk-2of3-r2.md` Q1
- Owed: create_round.rs@ebe9f81f:358 starts the path line call only when internal step 3 opens (`n == 3`), so Build my own's seat step (internal step 4) never calls and shows "The path for each seat's key shows once your node is synced (Node: Synced)." with the node Synced (S4 L375 "step 4's keyless path call", L562-571; SPEC_ui L4657). Fix: make `CreateModel::seat_step` pub and test `n == c.borrow().model.seat_step()`. RED row `s4_close_bmo_seat_step_path_line` in crates/mr-gui/tests/create_menu_behaviour.rs (text in the architect report), seen failing on ebe9f81f. Closed by its GREEN commit.

## s4-picker-reason-lines

- Tier: S4 follow-up (mr-gui Create, Build my own path picker)
- Status: closed (GREEN G2 96ad0ed)
- Owning phase: the Preset multi-role phase's build (the next mr-gui Create build)
- Source: coordinator `agent-reports/walk-mrgui-2of3-heirs-emergency.md` N-2 and M-1 (shots 23-oneheir.png, 44.png); `coordinator/agent-reports/architect-walk-2of3.md` Q3, Q4
- Owed: the type pills' disabled reasons stand under the pills with no pill named, and Primary and Secondary heir print one line twice (create_round.rs@ebe9f81f:977-990), so "Tick at least two people." (Decaying multisig) reads as the Multisig's hint. Spec erratum, S4 L290-291: old "and a disabled pill shows its reason under the pills, spoken as its description." new "and the disabled pills' reasons stand under the pills, one line per distinct reason, in pill order: \"<the names of the pills it disables, joined by ', ' with ' and ' before the last>: <reason>\". Each pill's spoken description stays its reason alone."; and the heir pills' none-or-several reason (S4 L294, mod.rs:1247) "For one heir: tick one person." becomes "Tick one person, an heir." (PROVISIONAL wording, WORDING_REVIEW). Row: one heir ticked shows exactly "Decaying multisig: Tick at least two people." and "Emergency key: For you alone: tick only <creator>.", and none ticked shows "Primary heir and Secondary heir: Tick one person, an heir." once.

## s4-close-wd-m1

- Tier: S4 follow-up (mr-gui Create)
- Status: closed (GREEN G7 c279361)
- Owning phase: Preset multi-role phase
- Source: coordinator `agent-reports/review-s4-close-wd.md` M-1 (rw#73 head f1da4f89)
- Owed: GAP, Minor under the likelihood test. The mutant starts a path call after every successful open_step (and when a seat-step open is refused), not only at the seat step. Observable effect: a redundant off-thread codec call that rewrites `model.path` with the same-input result (`paths_running` feeds only the node on_change gate); no wrong card, binding or text reaches the holder, which is why no screen test sees it. Fix: a counting `CreateApi` via `set_api` (round_screens.rs:8739 shows the seam); assert the path-request count is 0 after opening BMO steps 1, 2, 3, 5, 6 and 1 after step 4 (Guided: step 3 only).

## s4-close-wd-m2

- Tier: S4 follow-up (mr-gui Create)
- Status: closed (GREEN G7 c279361)
- Owning phase: Preset multi-role phase
- Source: coordinator `agent-reports/review-s4-close-wd.md` M-2 (rw#73 head f1da4f89)
- Owed: start_mint clones `ctl.clock` into the worker (create_round.rs:611-616, used at :632), but no test moves the clock between the Mint press and the worker's read, so `&SystemClock` there survives. Production uses SystemClock, so no effect today; the FIX's "read at :619" claim is only half-proved. Fix: a clock whose `now()` changes after its first read, asserting what the worker derives from it; or narrow the claim.

## s4-close-wd-m3

- Tier: S4 follow-up (mr-gui Create)
- Status: deferred-minor
- Owning phase: wording review (WORDING_REVIEW, same as r1-n4)
- Source: coordinator `agent-reports/review-s4-close-wd.md` M-3 (rw#73 head f1da4f89)
- Owed: Edit/Remove spoken names use the live refuge name; two refuges briefly named alike while typing (NAME_DUPLICATE is a refusal, not a typing block) give two buttons with one spoken name until fixed. Self-heals; file as a follow-up if wanted.

## s4-close-wd-n1

- Tier: S4 follow-up (mr-gui Create)
- Status: closed (GREEN G8)
- Owning phase: Preset multi-role phase
- Source: coordinator `agent-reports/review-s4-close-wd.md` N-1 (rw#73 head f1da4f89)
- Owed: The `.last()` pick of the bar's Mint/Save button relies on tree order (body Save at create.slint:1809, bar at :2240); holds, and mutant B proves the rows are not vacuous.

## s5-spec-ui-pointer

- Tier: S5 (mr-gui Create step 4)
- Status: closed (GREEN G7)
- Owning phase: S5 build
- Source: design/SPEC_w14s2_s5_seeds.md §S5-13 item 1
- Owed: SPEC_ui §8.3 gets "Step 4 of the Build my own entry is specified in design/SPEC_w14s2_s5_seeds.md."

## s5-spec-manual-pages

- Tier: S5 (mr-gui Create step 4)
- Status: owed-to-build
- Owning phase: S5 build
- Source: design/SPEC_w14s2_s5_seeds.md §S5-13 item 2
- Owed: toolkit manual: the signer line with its Coldcard EDGE firmware text (walk Q13: "Use a signer that can load this wallet's descriptor. For a Coldcard, that means EDGE firmware (6.6.1X or later on a Mk4 or Mk5, 6.6.1QX or later on a Q).") and a "Making a lettered seed" page (word 1 by 7 flips, 22 draws or W60's dice rule or coins, word 24 by 3 flips among `mnemonic final-word`'s 8).

## s5-spec-secret-hardening

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5
- Source: design/SPEC_w14s2_s5_seeds.md §S5-13 item 3
- Owed: seed files stay on the GUI machine after step 4 and `cat > file` input may be kept by the terminal; reproduction: run §S5-6's commands, then `ls seed-*.txt`.

## s5-spec-letter-a

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5
- Source: design/SPEC_w14s2_s5_seeds.md §S5-13 item 4
- Owed: when roots come, decide whether letter defaults start at B (the W-14 note's "ordinary seeds skip A").

## s5-spec-architect-folds

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5
- Source: design/SPEC_w14s2_s5_seeds.md §S5-13 item 5; coordinator agent-reports/s5-architect.md
- Owed: fold the architect's changes into the staging file (S5 goal, U2, U5) and the walk ledger (W16, W47, W48, W57); amend the fact-check's BitBox02 row; mr Minor: policy.rs's ">15 keys" line says BitBox02 takes 20, true only for its policies path.

## s5-spec-r1-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r1.md M-1 (fix text there)
- Owed: §S5-12's "Existing tests that change" leaves out refugium-view `create_menu::s4_what_mint_makes` (tests/create_menu.rs:3482); add the row "§S5-3: Bob's Co-signer seed and Heir seed (two letters), 4 seats' seeds, 4 first-word ticks, `mr_full` with four words".

## s5-spec-r1-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r1.md M-2 (fix text there)
- Owed: §S5-3 (two-role person with one seat-holding role lists that one seed under both roles): cite mr's refusal "role cosigner1=heir lists no seed: its letters are mandatory" as the reason, in place of "as today".

## s5-spec-r1-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r1.md M-3 (fix text there)
- Owed: Row S5-C08's title says "the record mr takes" but no row passes a printed-command record to `mr create`; add an mr-row that takes `--keys` from the record command, or retitle the row.

## s5-spec-r1-m5

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r1.md M-5 (fix text there)
- Owed: scripts/s5-spec-gate.sh has no coordinator catalog row; add one in the same commit as the script (RULES: a new or changed script updates its catalog row).

## s5-spec-r1-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r1.md N-1 (fix text there)
- Owed: `.github/workflows/ci.yml` (lines 89, 127) is edited by the S5 change; the PR description must say so (RULES "Builds and tests").

## s5-spec-r2-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r2.md M-1 (fix text there)
- Owed: a stale letter file after a letter swap can feed another seed's record if the holder skips the make step; optional fix appends to the §S5-6 Values paragraph "The folder holds one file per letter; when a letter changes, delete the old file before making the seed again."

## s5-spec-r3-i1-owed-to-build

- Tier: S5 (mr-gui Create step 4)
- Status: closed (GREEN G5)
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md I-1 (folded 07bec64)
- Owed: RED rows S5-C10 (21-word file -> no record, exit 1) and the word-count remedies are built and tested in s5_record_command; closed by its GREEN commit.

## s5-spec-r3-i2-owed-to-build

- Tier: S5 (mr-gui Create step 4)
- Status: closed (GREEN G5)
- Owning phase: S5 build
- Source: design/agent-reports/s5-r3-architect.md I-2 (folded 07bec64)
- Owed: the page's mnemonic >= 0.106.0 line and `mnemonic --version` (row S5-C00) and the 'not found' line are built and tested; closed by its GREEN commit.

## s5-spec-r3-i3-owed-to-build

- Tier: S5 (mr-gui Create step 4)
- Status: closed (GREEN G1)
- Owning phase: S5 build
- Source: design/agent-reports/s5-r3-architect.md I-3 (folded 07bec64)
- Owed: erratum S5-E8: a lone seed keeps its letter and key field on a kind change; s5_role_seeds RED cases (Dave G kept vs B/cleared; one seed -> two) built; closed by its GREEN commit.

## s5-spec-r3-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-1 (fix text there)
- Owed: one seat per (seed, refuge) vs S4-8.

## s5-spec-r3-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-2 (fix text there)
- Owed: 'seats already ascending' false across refuges.

## s5-spec-r3-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-3 (fix text there)
- Owed: record remedy names wrong cause when run in another folder.

## s5-spec-r3-m4

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-4 (fix text there)
- Owed: testnet/regtest record rows untested.

## s5-spec-r3-m5

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-5 (fix text there)
- Owed: step 1 points to an unbuilt, unnamed manual page.

## s5-spec-r3-m6

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-6 (fix text there)
- Owed: S5-12 omits s4_hot_cold_consent / S4-M15 / S4-M03 re-derivation.

## s5-spec-r3-m7

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md M-7 (fix text there)
- Owed: record command's stderr note may be pasted (from fold 8792171).

## s5-spec-r3-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md N-1 (fix text there)
- Owed: status line 3 still says draft 1.

## s5-spec-r3-n2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-spec-r3.md N-2 (fix text there)
- Owed: 16-key multi rule has no row.

## s6-emergency-key-own-kit

- Tier: S6 follow-up (mr-gui Create, mr kit rule)
- Status: closed (moved to mnemonic-refugium; owner mr FOLLOWUPS, design/FOLLOWUPS.md@240b4235:L7326)
- Owning phase: Preset multi-role phase (its walk Q1 decides creator second role)
- Source: coordinator `agent-reports/s6-walk-notes.md` K3 (Brian 2026-11-07: "Let us not forget"); design/SPEC_w14s2_s6_kits.md §S6-12 item 1
- Owed: a separate emergency-key kit for the creator (seed F in its own kit, apart from main seed B); needs mr to allow a second creator role (row S4-M14 refuses today)

## s6-spec-ui-pointer

- Tier: S6 (mr-gui Create step 6)
- Status: closed (GREEN G8)
- Owning phase: S6 build
- Source: design/SPEC_w14s2_s6_kits.md §S6-12 item 2
- Owed: SPEC_ui §8.3 gets "Step 6 of the Build my own entry is specified in design/SPEC_w14s2_s6_kits.md."

## s6-w66-grown-seed-plates

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: the stage that ships grown seeds (mr stage 5a / W-14 stage 3)
- Source: design/SPEC_w14s2_s6_kits.md §S6-12 item 3, §S6-8
- Owed: W66 binds that stage: every grown seed gets its own plate in its holder's kit; the parent is a secondary backup only. No grown seed reaches step 6 today (S5-E7).

## s6-staging-ledger-fold

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6
- Source: design/SPEC_w14s2_s6_kits.md §S6-12 item 4 (erratum S6-E3)
- Owed: fold S6-E3 into design/W14S2_STAGING.md's S6 goal (L142 at 53776c35, "kits whose paths open only after a wait are sealed") and the walk ledger's W67 class line: sealing follows the Heir role only, each Heir row Sealed by default, Open and Executor kept.

## s6-wording-review

- Tier: S6 (mr-gui Create step 6)
- Status: open
- Owning phase: wording review (mnemonic-refugium `design/WORDING_REVIEW.md` master list; the coordinator adds the entries at landing)
- Source: design/SPEC_w14s2_s6_kits.md §S6-6, §S6-4, §S6-12 item 5 (auto-approved, Brian 2026-10-14); S6-W6 design/agent-reports/review-w14s2-s6-spec-r3.md M-7 (FOLLOWUPS s6-spec-r3-m7); S6-W7 design/agent-reports/whole-diff-s6-s1.md M-1 (ruling architect-s6-wholediff-i1.md Q3, number architect-s6-fold-stops.md STOP 1)
- Owed: S6-W1 the whole-file Save's saved state "Saved. Save again…"; S6-W2 the per-kit Save's saved state "Saved. Save again"; S6-W3 the per-kit file names `kit-notes-<set id>-<token>.txt` and `kit-notes-<set id>-<token>-<role>.txt`; S6-W4 "Save this kit's notes" (Brian's words, walk K5) opens a dialog yet carries no "…", unlike "Save as text file…". S6-W5 the two-kit no-card line "… in <the Executor row's title>'s kit (Executor)." (§S6-3, S6-E7). Also on the list as drafted text: K3's line placement on the Creator's kit card (§S6-4, PROVISIONAL layout). S6-W1 to S6-W5 landed (mnemonic-refugium PR 161, merge 240b4235: design/WORDING_REVIEW.md@240b4235:L2349). Still owed, the coordinator adds them at the S6 landing: S6-W6 Build my own's step 5 "Keep a copy" text ends "Each holder needs their own kit's part (step 5 shows which)." but its kits are on step 6 (FOLLOWUPS s6-spec-r3-m7; plan S6-W6). S6-W7 S6-T2's "A person's kit lets them recover what their own spending paths reach." (§S6-2, Brian's walk-ruled words, K1) overstates an Executor-mode heir's kit (one seed plate; mr's notes say "this kit alone cannot find this set's funds: the card is with executor helper1" in probe heir-m15d) and the Executor's kit (it signs nothing); the card's no-card line corrects it on the same page, so it fails closed; not changed in S6.

## s6-preset-kit-save

- Tier: S6 follow-up (mr-gui Create, preset entry step 5)
- Status: deferred
- Owning phase: the next phase that changes the Preset entry (W71 lifts); this build keeps the whole-file Save
- Source: design/agent-reports/architect-s6-spec-stops.md STOP-1; design/SPEC_w14s2_s6_kits.md §S6-12 item 6, §S6-13
- Owed: S6 gives walk K5 (per-kit "Save this kit's notes", saved states) and K6 (the closing line) to Build my own only; the preset entry's step 5 keeps today's whole-file Save. That phase's spec decides whether its step 5 takes them: K5's reason (an heir handed the whole file holds every kit's notes) holds there too, more so once a preset person can hold two kits.

## s6-spec-r1-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-1 (fix text there)
- Owed: §S6-9's refusal table omits pre-empted refusals (heir spends today S4-M11; role-letter refusals).

## s6-spec-r1-m2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-2 (fix text there)
- Owed: a per-kit save that replaces the file at the whole-file saved path leaves the whole-file saved state.

## s6-spec-r1-m3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-3 (fix text there)
- Owed: §S6-14 counts S6-T6 (Brian's words, walk K5) among the PROVISIONAL words.

## s6-spec-r1-m4

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-4 (fix text there)
- Owed: §S6-12 item 5 names S6-W1 to S6-W4, but the spec defines only S6-W1 and S6-W2; owning phase differs from FOLLOWUPS s6-wording-review.

## s6-spec-r1-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md N-1 (fix text there)
- Owed: §S6-13 STOP-2 has a stray "The" before "Ruled (b)." (from fold 3bd8e8d).

## s6-spec-r1-n2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md N-2 (fix text there)
- Owed: s6_emergency_plate_line does not say which seed takes letter C and which K.

## s6-spec-r1-n3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md N-3 (note only)
- Owed: every card's per-kit button has the same accessible name; told apart only by its groupbox title.

## s6-spec-r2-m1

- Tier: S6 (mr-gui Create step 6)
- Status: closed (GREEN G2): ruled by design/agent-reports/architect-s6-plan-r2m1.md; the kit is plain too (§S6-3, S6-E10)
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r2.md M-1
- Owed: §S6-3's two-kit no-card line when the Executor's own kit is a plain "Kit" card (kits.rs:262 `plain()`): the count rule still gives "(Executor)" while that card is titled "Kit"; decide the line for that case.

## s6-spec-ui-files-written

- Tier: S6 (mr-gui Create step 6)
- Status: closed (GREEN G8)
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md I-1; design/SPEC_w14s2_s6_kits.md §S6-12 item 8, S6-E9
- Owed: SPEC_ui §10.3 "This round" says Refugium writes exactly five kinds of file, three to a path the holder picks in a save dialog: a minted card's "Save as text file…", Build my own's per-kit "Save this kit's notes" and "Save unsigned PSBT…"; "the text files hold role tokens, never names".

## s6-spec-r3-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-1
- Owed: M-1 [fold 550f024] §S6-10 has two errata labelled S6-E7 (L490 "S6-E7 (walk K2)", L491 "S6-E7 (W65, W66)"); §S6-12 item 7 and FOLLOWUPS `s6-wording-review` cite "S6-E7" ambiguously. Fix: rename L491's label "- **S6-E7 (W65, W66).**" to "- **S6-E8 (W65, W66).**" (no reference to that erratum exists; grep run).

## s6-spec-r3-m2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-2
- Owed: M-2 [fold 550f024] §S6-12 item 7 is `owed-to-build` but has no FOLLOWUPS entry (items 1-6 each have one), and it gives no exact SPEC_ui sentence (only the constant's text is fixed). Fix: append to design/FOLLOWUPS.md "## s6-no-card-line-executor-kit" with "- Tier: S6 (mr-gui Create step 6)", "- Status: owed-to-build", "- Owning phase: S6 build", "- Source: design/SPEC_w14s2_s6_kits.md §S6-12 item 7, §S6-3, S6-E7 (walk K2)", "- Owed: SPEC_ui §8.3 gets, directly under the no-card line, the bullet: on Build my own, when the row whose token mr's `card: none` line names has more than one kit, the line (hint role) \"The card and this heir's key plates are in <the Executor row's title>'s kit (Executor).\"; texts.rs gets `NO_CARD_LINE_EXECUTOR_KIT` holding it, listed in WALK2_PR3_SPEC."

## s6-spec-r3-m3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-3
- Owed: M-3 [author] §S6-6 L248-249 says the same card minted again "differs only in the re-mint line's `--height` and `--time`"; run: S6-M01 with all five consent flags gives the same card and a re-mint line that also gains "the consent flags (`--same-seed`, `--lockup-slot`, `--lockup-no-window`, `--reorder-slot`, `--hot-cold-seed`)". `tick_consent` re-Mints without clearing (create/mod.rs:3221-3234), so a per-kit saved state can survive a consent tick. The saved line still re-makes the card at its pinned height (it minted then without the flag), so no false state; only the stated reason is incomplete. Fix: replace "differs only in the re-mint line's `--height` and `--time`" with "differs only in the re-mint line's `--height`, `--time` and consent flags".

## s6-spec-r3-m4

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-4
- Owed: M-4 [author] Uncited cite wrong line: §S6-0 L11 "at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L728 "**Step 6's kit cards** are today's step 5 kit cards"": the anchor is at L725 (`git show 8b0d8d16:design/SPEC_w14s2_s4_create.md | grep -n` gives 725). The gate skips it (no "(at"). Fix: "L728" -> "L725" in that cite (run: with "(at" added the gate reports "ok cite …L725", rc 0). The other four uncited cites (L69, L114, L196, L286) check OK by script.

## s6-spec-r3-m5

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-5
- Owed: M-5 [author] SPEC_ui D24-E34 (4) (L906-L912) says a kit card's "Tab stops are its "Show this kit's notes" and, open, its notes block"; S6 adds "Save this kit's notes" and the per-kit "Saved to <path>." block (and a plain card's button) with no erratum, and states no Tab order. Derivable from layout (left to right, top to bottom), so Minor. Fix: add to §S6-6 after "Each kit's state is its own.": "On Build my own a kit card's Tab stops are, in order, "Show this kit's notes", "Save this kit's notes", its "Saved to <path>." line while shown, and, open, its notes block; a plain "Kit" card's are its block, its button and its "Saved to <path>." line."

## s6-spec-r3-m6

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-6
- Owed: M-6 [author] A per-kit save of kit B to the file kit A was saved to (holder edits the path and confirms Replace) leaves A's card showing "Saved. Save again" and "Saved to <path>." while the file holds B's notes. Conditions: path edited away from the default AND Replace confirmed (the replace question warns). Same class as filed s6-spec-r1-m2 (per-kit vs whole-file); extend that entry to kit vs kit.

## s6-spec-r3-m7

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-7
- Owed: M-7 [pre-existing, S4] On Build my own, step 5's "Keep a copy" text is SPEC_ui's KEEP_COPY_TEXT ending "Each holder needs their own kit's part (step 5 shows which)." (texts.rs:519-522, set for every entry at mr-gui create_round.rs:746), but Build my own's kits are on step 6, beside the per-kit Save S6 adds. S6 re-labels that section's button (S6-E4) but leaves its pointer wrong. Fix (needs a wording choice, so for the coordinator): a Build my own form reading "(step 6 shows which, and saves each kit's notes)", PROVISIONAL as S6-W6.

## s6-spec-r3-m8

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-8
- Owed: M-8 [author] §S6-12 item 2 places the pointer "under S5's" (FOLLOWUPS s6-spec-ui-pointer); S5's pointer is still owed-to-build (FOLLOWUPS L2591 `s5-spec-ui-pointer`), not in SPEC_ui (only S4's at L4293). Lands fine if S5's build lands first; else the builder must choose. Fix: "under S5's (or, while S5's is absent, under S4's line "The Build my own entry (step 1's fourth card) is specified in design/SPEC_w14s2_s4_create.md.")".

## s6-spec-r3-m9

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md M-9
- Owed: M-9 [author] Row S6-M07's title says the Executor's kit is "unsealed", but its `out sealed in a tamper-evident bag: …` is heir1's kit and nothing pins helper1's kit (the gate's `out!` is whole-stdout); the row is cited nowhere. Fix: retitle "```mr-row S6-M07 an Executor who keeps no heir's card still gets a kit (helper1, no card: none line); the Sealed heir's kit (heir1) holds the bag" (run: gate rc 0, "ok row S6-M07").

## s6-spec-r3-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md N-1
- Owed: N-1 [author] §S6-0 L64 "mr names them `creator`, `cosigner1` (two kits) and `helper1` (rows S6-M01, S6-M02)": S6-M02 has no helper1.

## s6-spec-r3-n2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md N-2
- Owed: N-2 [fold 550f024] §S6-12 item 7 cites "texts.rs:702" with no commit; S5's build will move it (cite `@8b0d8d16`).

## s6-spec-r3-n3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r3.md N-3
- Owed: N-3 [author] §S6-6 L271-272 "(`Verify`, `Procedure` in at mr:…" reads "in at"; write "in mr:crates/mr-cli/src/main.rs (at mr:…)" so the gate checks the cite.

## s6-spec-gate-tmp-leak

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: coordinator observation 2026-11-07 (171 `/tmp/s6gate-*` dirs on 13764k)
- Owed: `scripts/s6-spec-gate.sh` keeps its `tempfile.mkdtemp(prefix="s6gate-")` dir whenever the gate fails (L157 removes it only when there are no fails), so every `--self-test` plant leaves one; the `--self-test` `mktemp -d` dir (L264) is never removed. Also both live under /tmp (RULES: never under /tmp for builds; here scratch only). Fix: `trap` cleanup of both dirs, keeping them only with an opt-in env var for debugging.

## s6-plan-r1-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-1
- Owed: M-1 [fold c3b395e] PLAN:310 "the two-kit leg" is not in the E9 row (Carol's Heir kit is "(when she has one)"): name the leg, fed lines with `kit helper1 (heir):` reading and the helper kit at `@0, @7`, as in the architect's test (`git -C /scratch/cache/w14s2-s6-r2m1-scratch diff`), or the third mutant survives.

## s6-plan-r1-m2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-2
- Owed: M-2 [pre-existing] G7 names the mutant "the K3 line drawn on every card" but no G7 leg says the line is found once, inside Alice's card; add that leg.

## s6-plan-r1-m3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-3
- Owed: M-3 [pre-existing] G6 leg (e) compares the file to `kit_save_text` (same code path), so a missing last line break in `kit_save_text` survives; compare to the card's notes each followed by `\n` (spec row's wording).

## s6-plan-r1-m4

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-4
- Owed: M-4 [pre-existing] No row pins that a Preset kit card gets no "Save this kit's notes" (S6-13 STOP-1; KitCardView is shared); add a G7 leg on the Preset `minted_example`.

## s6-plan-r1-m5

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-5
- Owed: M-5 [pre-existing] check.py section 7 checks the S6 pointer only comes after any "design/SPEC_w14s2_s5_seeds.md." text, not "directly under" S5's pointer (PLAN:387).

## s6-plan-r1-m6

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-6
- Owed: M-6 [pre-existing] kits::read is shared with the Preset (E7's demotion reaches it), the architect ran only refugium-view, and no GREEN before G8 runs mr-gui `round_screens` (Preset "Eve's kit" no-card line, :8252-8260); G2's GREEN should also run `cargo nextest run --locked -p mr-gui --test round_screens -j 8` so the "unlisted test fails at a GREEN" STOP fires at G2, not G8.

## s6-plan-r1-m7

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md M-7
- Owed: M-7 [fold c3b395e] PLAN:437 gives only "Status: closed (GREEN <id>)"; the architect's exact closure line for `s6-spec-r2-m1` (architect-s6-plan-r2m1.md, "FOLLOWUP closure") is not transcribed.

## s6-plan-r1-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md N-1
- Owed: N-1 [pre-existing] G8 "the cite re-points" (PLAN:388) names no cite.

## s6-plan-r1-n2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r1.md N-2
- Owed: N-2 [pre-existing] E3's check is not printed: `git show 8b0d8d16:design/SPEC_w14s2_s4_create.md | sed -n 725p` (ran: prints the anchor line).

## s6-plan-r2-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r2.md M-1
- Owed: M-1 [4232457] Gates "Modes" list does not name `s0`; the fold record says it does Where: PLAN_w14s2_s6.md:456-458 ("Modes: `static` ..., `build` ..., `red <group>` ..., `green` (everything)"). The commit message and fold-s6-plan-r1.md say the Gates modes list was updated; only the S0 row (:73), the gate header and usage were. Fails closed (the S0 row names the mode and the gate prints usage). Fix: after "`static` (parts 1 to 3), " insert "`s0` (parts 1 to 3 with the post-S0 checks E1 to E9, F1, T1: S0's gate), ".

## s6-plan-r2-m2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r2.md M-2
- Owed: M-2 [4232457] G0 "F-M01 built without m15d's call" contradicts the plan's own definition of F-M01 Where: :280-281 against :140 ("F-M01 is `m15d()` (S5's) minted"). Only way to build it is a local copy of m15d()'s body minus the one line (m15d is shared; I did exactly that and it works). The row should say so. Fails closed (the row fails to build or the plant passes visibly). Fix: replace "F-M01 built without m15d's `set_person_heir_card` call" by "F-M01 built from a local copy of `m15d()`'s body without its `set_person_heir_card` call".

## s6-r3-i1

- Tier: S6 (mr-gui Create step 6)
- Status: closed (GREEN G7)
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md I-1; ruling architect-s6-plan-r3.md
- Owed: G7 s6_kit_page_on_screen builds F-M01C through the bridge (`fm01c_on_screen`, with the second GetBlockchainInfo reply before `toggle-consent`) and unticks the consent for leg (e); RED row: G7's printed command `cargo nextest run --locked -p mr-gui --test create_menu_behaviour -E 'test(=s6_kit_page_on_screen)' -j 8` gives `1 test run: 0 passed, 1 failed`; closed by GREEN G7.

## s6-r3-i2

- Tier: S6 (mr-gui Create step 6)
- Status: owed-to-build
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md I-2; ruling architect-s6-plan-r3.md
- Owed: F-M01C and `tick_now` in create_menu.rs serve G5 leg (a) and G6's "while a consent waits" sentence (refusal read from `mint_shown()`, not `refused()`); RED rows: G5's and G6's printed commands (`-E 'test(=s6_whole_save_saved_state)'`, `-E 'test(=s6_kit_save_writes_notes)'`) each give `1 test run: 0 passed, 1 failed`; closed by GREEN G6.

## s6-r3-i3

- Tier: S6 (mr-gui Create step 6)
- Status: owed-to-build
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md I-3
- Owed: G2's and G8's SPEC_ui edits move the unpinned `(at design/SPEC_ui_refugium_wallet.md:<line>` cites of `SPEC_w14s2_s4_create.md` and `SPEC_w14s2_s5_seeds.md`; the same GREEN re-points them. RED row: `scripts/s4-spec-gate.sh` on the S5 head plus G2's SPEC_ui bullet gives `failures 3` (two SPEC_ui anchors plus the S5-owed `mod.rs:2027`); after the re-point `failures 1`. Closed by GREEN G8 when `scripts/s4-spec-gate.sh` and `scripts/s5-spec-gate.sh` gain no failure over the S5 head (output pasted in the build report).

## s6-plan-r3-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md M-1
- Owed: M-1 [pre-existing, a4f0ee2] PLAN:128-130: the twins grep as printed, run on the S5 head, also lists `crates/mr-gui/tests/round_screens.rs` (7 hits, :5696-8956, all Preset step 4/5 flows), which the parenthetical "(`create_round.rs`, `wizard_model.rs`, `wizard_behaviour.rs`)" omits; fails safe (the gate's twins check reads only the two Build my own files, and editing a Preset test would fail it). Fix: add "`round_screens.rs`" to the list.

## s6-plan-r3-m2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md M-2
- Owed: M-2 [fold c3b395e, Sonnet judgement fold] PLAN:231-232 "There are 7 view rows and 1 gui row": the index (:238-246) has 8 view rows since E9 added `s6_executor_kit_plain`; text only (the gate counts from the index). Fix: "8 view rows".

## s6-plan-r3-m3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md M-3
- Owed: M-3 [pre-existing, a4f0ee2] PLAN:478 "(1, 1 view + 1 gui, 1 + 1, 1, 1, 1, 1 and 1 tests; G0 1 test)": G1 runs 3 view + 1 gui and G2 2 + 1 (the gate computes the right counts: `red G1` gave 3 and 1, `red G2` 2 and 1). Fix: "(G0 1; G1 3 view + 1 gui; G2 2 + 1; G3 to G7 1 each)".

## s6-plan-r3-m4

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md M-4
- Owed: M-4 [pre-existing, a4f0ee2] The twins check (gate part 5) flags the comment create_menu_behaviour.rs:1156 ("// Minted: the primary is \"Continue to Plate plan\" ...") inside `s4c_bmo_step5_mint_button_mints`, which the "Notes on the changes" (PLAN:271-272) only tell the implementer to re-press; run on 62e62d0 with G1's test edits it is the one hit. Fails closed with the line named. Fix: add to the s4c note "and its comment's \"Continue to Plate plan\"".

## s6-plan-r3-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md N-1
- Owed: N-1 [pre-existing] gate `run_group` prints "RED G2 create_round: 1 tests run, all fail" (plural for one).

## s6-plan-r3-n2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-s6-plan-r3.md N-2
- Owed: N-2 [pre-existing] Stale source comments naming "Continue to Plate plan" on Build my own (refugium-view create/mod.rs:366, create.slint:2177) are in no step.
## s5-plan-r1-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-1 (fix text there)
- Owed: S1's kind rule (first path's kind) contradicts S5-3 for a Heir-only person on a Multisig; the plan never says G1 replaces it, so the S1 helper choice follows a dropped rule.

## s5-plan-r1-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-2 (fix text there)
- Owed: The plan decides, instead of STOPping, that a disclosure's open state follows the seed index; after a seed is inserted an open disclosure moves to another seed. Send to the architect or say state follows seed identity.

## s5-plan-r1-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-3 (fix text there)
- Owed: Gate part_manual greps search the whole manual, so a signer line in the wrong chapter passes, and the final-word grep already passes today; restrict them to chapter 3C.

## s5-plan-r1-m4

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-4 (fix text there)
- Owed: FOLLOWUPS line s5-spec-manual-pages closes at GREEN G7 only when step M has merged, but M ships after the GUI PR review, so no step closes it; close it when the step M PR lands.

## s5-plan-r1-m5

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-5 (fix text there)
- Owed: The Copy-leg recorder is said to be like create_step2_glance_on_screen's, but that one cannot tell copy from copy-excluded and lives in another binary; use a new recorder logging (method, text).

## s5-plan-r1-m6

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-6 (fix text there)
- Owed: The new manual chapter says Entropia, which fails cspell; it needs a cspell:ignore comment under its H1, and the CI list misses verify-examples, anchor-check and the PDF/HTML builds.

## s5-plan-r1-m7

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md M-7 (fix text there)
- Owed: Coverage units (no source choice and no parent warning; no other computer mentioned; record command under its path line) point at rows with no leg for them; add legs or map them NOT:reviewer.

## s5-plan-r1-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md N-1 (fix text there)
- Owed: Plan says 'one git worktree off /tmp', readable as branched from /tmp; say not under /tmp.

## s5-plan-r1-n2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md N-2 (fix text there)
- Owed: Plan says G1 rewrites s4_seed_letters' order-and-titles part, but nothing there changes at G1 beyond S1's helpers, which invites an invented rewrite.

## s5-plan-r1-n3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r1.md N-3 (fix text there)
- Owed: G4 and G5 public item names are left to follow the existing items although the plan claims to hold the names the implementer would otherwise choose.

## s5-plan-fold-e6-quotes

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: controller check of fold 7fd6497
- Owed: Plan S0 row E6 has unescaped double quotes inside a table cell (Nit).

## s5-plan-r2-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md M-1 (fix text there)
- Owed: The RED proof writes `red-<id>-all.txt` to the worktree root and nothing keeps it out of the commit; write it outside the repo, e.g. under the build-out dir.

## s5-plan-r2-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md M-2
- Owed: S1 says Letters and key fields still key on person and emergency-or-not while `SeedId` (derived Eq/Hash) gains a kind; the mechanism (hand-written equality or a pair key) is unstated, and a derived Eq can silently drop a letter when the path-based kind changes, which the same-pass-count proof may not exercise.

## s5-plan-r2-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md M-3 (fix text there)
- Owed: The gate's `red` mode checks "0 passed, n failed" but not the failure reason; add each RED row's panic line to the pasted RED proof.

## s5-plan-r2-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md N-1
- Owed: Coldcard EDGE "Mk5" sharing the 6.6.1X build is not confirmed in sources found; the signer line is Brian's exact text and stays; recheck when Coinkite documents Mk5.

## s5-plan-r2-n2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md N-2
- Owed: Plan "Who builds it" still says "off `/tmp`"; same item as s5-plan-r1-n1 and closes with it.

## s5-plan-r3-i1-owed-to-build

- Tier: S5 (mr-gui Create step 4)
- Status: closed (GREEN G5)
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md I-1; ruling design/agent-reports/s5-plan-r3-architect.md Q1
- Owed: `SeatBlock` gets `pub record: Option<String>` (RED G5: `record: None`; GREEN G5: `Some(record_command(s, letter, run::NETWORK))` on a Build-my-own seat with a letter, `None` on a preset). RED row: `scripts/plan-w14s2-s5-gate.sh red G5` prints `RED G5: 4 rows run, all fail` ("4 tests run: 0 passed, 4 failed"), with `s5p_no_bitbox_line` failing at its `record.is_some()` assertion. Closed by the GREEN G5 commit.

## s5-plan-r3-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-1 (fix text there)
- Owed: S1 gives a person's one seed kind Cosigner for any Multisig or Decaying multisig path; spec S5-3 gives Heir when Co-signer is not one of the person's roles. Implement S5-3's rule at G1 (`s5_role_seeds`' table row catches the S1 wording).

## s5-plan-r3-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-2 (fix text there)
- Owed: The G7 row lists "cite re-points" while the Implementer protocol re-points in the GREEN that moves the line; follow the protocol (S4 spec cite `create/mod.rs:2027 "fn token"` moves at S1/G1/G5), G7 only re-points what is left.

## s5-plan-r3-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-3
- Owed: G4/G5/G6 model items other than `record_command` and `SeatBlock.record` (page headings and texts, order lines, seed-block disclosure, make-command lines, Copy spoken texts, signer line) are unnamed; they follow the existing `seat_blocks`/`seed_letter_help` style and the RED commit names them.

## s5-plan-r3-m4

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-4
- Owed: Coordinator `scripts/catalog/refugium-wallet.tsv` row for `plan-w14s2-s5-check.py` says "E1 to E4 spec edit states"; it checks E1 to E6. Fix the row (coordinator repo).

## s5-plan-r3-m5

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-5 (fix text there)
- Owed: S0 says to wrap E4's new sentence "over the same three lines" without break points; any break passes the checker (whitespace folded), so use the reviewer's three-line break.

## s5-plan-r3-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md N-1
- Owed: The RED proof command writes `red-<id>-all.txt` in the worktree root and sets no CARGO_TARGET_DIR (a second build in `target/`); write to `$OUT/red-<id>-all.txt` with the gate's `CARGO_TARGET_DIR=` prefix. Same item as s5-plan-r2-m1 plus the target dir.

## s5-plan-r3-n2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md N-2
- Owed: Plan "Who builds it" still says "off `/tmp`"; same item as s5-plan-r1-n1 and closes with it.

## launcher-windows-real-temp-race

- Tier: S5 (mr-gui tests)
- Status: closed by the GREEN commit (architect ruling launcher-windows-foreign-files: launcher_windows skips FOREIGN_SUBTREES, Temp and Microsoft\PowerShell, of the real %LOCALAPPDATA%)
- Owning phase: S5 build
- Source: rw#76 run 42405891499 (passed on rerun)
- Owed: mr-gui tests/launcher_windows.rs:151 `assert_nothing_written` diffs the REAL per-user Temp (Known Folder API) and fails when a concurrent nextest process writes there; seen as the file refugium-shapes-<pid>-<n>.txt from refugium-view src/create/run.rs:78 (create_round tests). Fix by isolating the Temp the test watches or ignoring files from other processes; not part of S5's rows.

## s5-launcher-windows-fix-review-minors

- Tier: S5 (mr-gui tests)
- Status: deferred-minor
- Owning phase: ownerless (end-of-cycle Minor batch)
- Source: design/agent-reports/review-s5-launcher-windows-fix.md M1, M2, M3, N1
- Owed: (M1) `foreign_subtrees_are_exact` lacks asserts for `.../Local` and `.../Local/Microsoft` (expected false). (M2) `KnownFolders::skipped` re-reads LOCALAPPDATA and `temp_dir()` per entry; hoist once per snapshot (perf only). (M3) the pre-existing `starts_with(std::env::temp_dir())` skip hides a different tree when TEMP is custom; harness-intended, note only. (N1) add a comment at `diagnostic_from_a_terminal_and_from_explorer` that it shares `assert_nothing_written`, since the RED plant could not reach it.

## s5-merge-resolution-review-minors

- Tier: S5 (mr-gui tests)
- Status: deferred-minor
- Owning phase: ownerless (end-of-cycle Minor batch)
- Source: design/agent-reports/review-s5-merge-resolution.md M1, M2, N1
- Owed: (M1) the merged skip no longer flags a launcher write to a non-writer-named file in the real %LOCALAPPDATA%\Temp (rw#81 did); the child's own temp is redirected, so this needs an explicit Known Folder call; architect accepted, record only. (M2) the Temp/PowerShell plant RED was not re-run on the merged file (CI 42458988869 green with no plant). (N1) nothing exercises `changed_since` flagging a write in a non-skipped real root (e.g. `LOCALAPPDATA\shader-cache.bin`); add a positive guard test.

## s5-wd-m1-word24-file-command

- Tier: S5 (toolkit manual 3C page)
- Status: deferred-minor
- Owning phase: ownerless (end-of-cycle Minor batch)
- Source: design/agent-reports/whole-diff-w14s2-s5.md M1
- Owed: 3C "Word 24" says to put words 1 to 23 in a file but gives no command to make it (the GUI S1 gives `cat > seed-<L>.txt`). Suggested (not run): "Make the file by running `cat > seed-B.txt`, typing the 23 words, pressing Enter, then Ctrl-D."

## s5-wd-m2-disclosure-name

- Tier: S5 (toolkit manual 3C page)
- Status: deferred-minor
- Owning phase: ownerless (end-of-cycle Minor batch)
- Source: design/agent-reports/whole-diff-w14s2-s5.md M2
- Owed: 3C says the block is "under 'Your seeds'"; name the disclosure "Show letter <L>'s 128 words" (S5-5 item 3).

## s5-wd-m3-language-flag

- Tier: S5 (toolkit manual 3C page)
- Status: deferred-minor
- Owning phase: ownerless (end-of-cycle Minor batch)
- Source: design/agent-reports/whole-diff-w14s2-s5.md M3
- Owed: 3C's final-word command passes `--language english`; the GUI's omits it (default english). Align the texts.

## s5-wd-seedpage-dead-fallback

- Tier: S5 (refugium-view seedpage.rs)
- Status: deferred-minor
- Owning phase: ownerless (end-of-cycle Minor batch)
- Source: design/agent-reports/whole-diff-w14s2-s5.md Q1.1
- Owed: seedpage.rs:181 `unwrap_or(l * 128)` fallback is unreachable (survivor); make it `.expect("block start is in the list")` so the mutant cannot exist.

## saveload-spec-ui-pointer

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 phase 1
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 1
- Owed: SPEC_ui §10.3 gets "Save files (v0) are specified in design/SPEC_gui_save_load_v0.md." when phase 1 lands.
- Closed: P1d GREEN: SPEC_ui §10.3 carries "Save files (v0) are specified in design/SPEC_gui_save_load_v0.md." (plan EDIT SL-18-1, checked by `plan-saveload-check.py --after P1d`).

## saveload-errata-fold

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: owed-to-build
- Owning phase: save/load v0 phases 1 and 4
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 2
- Owed: Fold errata SL-E1 to SL-E15 into the plan and SPEC_ui in the phase that makes each true (SL-E14 with phase 4, the rest with phase 1).
- P1d part closed: SL-E1 to SL-E13 and SL-E15 folded into SPEC_ui and the mr-gui v1 plan (the P2, P4 and P5 clauses of SL-E9, SL-E14 and SL-E11 remain, with their groups; SL-E8, SL-E10 and SL-E15 are read by the phase review).
- P4 part closed: SL-E14 folded into SPEC_ui section 12.1 by P4's GREEN (the SL-E11 and SL-E19 clauses remain with P5).

## saveload-crates

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P7)
- Owning phase: save/load v0 phases 1 and 7
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 3
- Owed: Phase 1 adds argon2, chacha20poly1305 (XChaCha20-Poly1305), a CSPRNG source and unicode-normalization (already in Cargo.lock through bip39 and mr-codec; the KDF input is NFKD), each passing cargo deny; phase 7 adds zxcvbn.
- P1a part closed: argon2 0.5.3, chacha20poly1305 0.10.1, getrandom 0.3.4, unicode-normalization 0.1.25 and zeroize 1.9.0 added to refugium-view after `bash scripts/deny.sh` passed (advisories, bans and sources ok); only zxcvbn (phase 7) remains owed.
- P7 part closed: zxcvbn 3.1.1 (no default features) added to refugium-view after `bash scripts/deny.sh` passed inside `nix develop` (advisories, bans and sources ok); Cargo.lock gained zxcvbn, fancy-regex, bit-set, bit-vec, itertools, time, time-core, deranged, num-conv and powerfmt and no existing version moved.

## saveload-kdf-benchmark

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 4
- Owed: Phase 1 measures one unlock of the release build on the reference machine (Intel Core i7-13700K, Linux x86_64, otherwise idle), raises the passes until it takes at least 1 s there and freezes v0's values (SL-E16).
- Closed: sweep: KDF_FROZEN is set (passes=11, design/PLAN_gui_save_load_v0.md), `KdfParams::V0` holds it (crates/refugium-view/src/saveload/format.rs:76) and `slp1_kdf_frozen_values` checks it.

## saveload-fuzz-target

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 phase 1
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 5
- Owed: A fuzz target for the save-file body parser (records, lengths, unknown kinds).
- Closed: P1d GREEN: `fuzz/fuzz_targets/save_body.rs` (cargo-fuzz crate outside the workspace, seeded with the P1a corpus); the root manifest excludes `fuzz`.

## saveload-draft-schema

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 phases 1 and 4
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 6
- Owed: The plan fixes the Create draft's JSON schema and schema number (phase 1) and the Restore draft's (phase 4).
- Closed: P1b GREEN commit: plan D-5 and D-6 fix the Create draft's schema (schema 1, `signet`), built in `crates/refugium-view/src/create/draft.rs` (`to_draft`, `from_draft`, rows `slp1_draft_fields_accounted`, `slp1_draft_schema_refusals`); the Restore draft's schema is fixed by plan D-10 and built in phase 4.

## saveload-residual-writes

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 phase 1
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 7
- Owed: The residual-writes list and G-4's no-write test learn the save file, <name>.lock, <name>.tmp and last-save-path.
- Closed: P1d GREEN: SPEC_ui §10.3 "Residual writes" gains D-14's sentence; the save-side proof is row `slp1_residual_writes_named` (P1c).

## saveload-secret-hardening

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: A5b
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 8
- Owed: A5b: password fields move to the secret widget, K1 into the locked arena, save files are marked for backup exclusion (until then old copies of an encrypted save file may sit in backups), and last-save-path's disclosure that a save file exists is reconsidered; until then warned and accepted (Brian's standing rule 2026-11-07); (P1c) the Save and Open dialogs' passwords pass through plain `String` model and `SaveLoadBridge` properties.

## saveload-p1a-secret-review

- Tier: save/load v0 (refugium-view saveload, P1a)
- Status: deferred-minor (secret handling never gates, operator ruling 2026-08-27)
- Owning phase: A5b (with saveload-secret-hardening)
- Source: automated security review of the P1a commits (2026-11-08)
- Owed: (1) decrypted plaintext is not zeroized: `saveload/format.rs` `Record.data` is a plain `Vec<u8>` (built by `data.to_vec()`), and `saveload/file.rs` keeps the decrypted `Body` in `OpenFile` and copies it (`self.body.clone()`) on save; make `Record`/`Body` zeroize on drop and drop the body on close. (2) `saveload/file.rs` `DiskOps::create` uses `File::create`, so the `.tmp` and `.lock` files get umask permissions; on Unix open with `create_new(true)` and mode 0o600.

## saveload-windows-home

- Tier: save/load v0 (refugium-view saveload)
- Status: deferred-minor
- Owning phase: end of save/load cycle
- Source: design/agent-reports/architect-saveload-names.md (Minor)
- Owed: `ConfigEnv` holds `HOME` but not `USERPROFILE` (scan_record.rs:568-586), so on Windows a relative "Save to" name resolves against the process's current folder and the start path has no home folder (it stays `%APPDATA%\Refugium`). Fixing it touches `ConfigEnv`, which the scan record shares. Not a wrong card, binding or address.

## saveload-wording-review

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: wording review (mnemonic-refugium `design/WORDING_REVIEW.md` master list)
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 9 and §SL-19
- Owed: the texts and words §SL-19 lists are auto-approved (Brian 2026-10-14, wordings deferred) and go on the master list for the dedicated wording review; the coordinator carries them across (an rw spec cannot write that file). The made-name form "Create draft, started <date>" (plan D-16, a Create draft saved while the entry is Preset with none chosen) is on the list.

## saveload-spec-r1-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-1
- Owed: "Creation never replaces an existing file" (§SL-2) is unmet in a two-window race (exists check, lock, 1 s KDF, rename over); re-check existence after the KDF and create with a no-replace rename. A Save whose `<name>.lock` is held by another window (its file moved away while open) has no text; show T11 in the Save dialog.
- Closed: sweep: `slp1_save_dialog_check_order` (crates/refugium-view/tests/save_file.rs:2261) and `slp1_create_rechecks_before_rename` (crates/refugium-view/tests/save_file.rs:1291) pin T11 in the Save dialog and the re-check before the rename; rw#97 head 34b9b5e.

## saveload-spec-r1-m2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: wording review (saveload-wording-review)
- Source: design/agent-reports/review-saveload-spec-r1.md M-2
- Owed: A valid save file in a read-only folder (write-protected stick, backup browser) cannot be opened, since `<name>.lock` cannot be created; it fails closed with T19 and the OS error but no remedy. Decide a remedy (T19 names copying the file to a writable folder, a wording-review item) or an unlocked read-only open.

## saveload-spec-r1-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: after save/load v0
- Source: design/agent-reports/review-saveload-spec-r1.md M-3; design/agent-reports/architect-saveload-spec-r1-fold.md
- Owed: Open creates `<name>.lock` beside any file the holder points at (a wrong pick, a random file) and never deletes it; and Open of `scan-records` in the app-data folder takes the scan record's own lock while it tries. Decide whether a failed Open removes a lock file it created, and whether Open also refuses T6b's reserved names.

## saveload-spec-r1-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P3)
- Owning phase: save/load v0 phases 1 and 3
- Source: design/agent-reports/review-saveload-spec-r1.md M-4
- Owed: T14's place (dialog message line or save line; dialog closes or stays) is undecided, and "The save line reads T2." follows the T14 sentence in §SL-5 "What opens", so it can be read as applying to it. Phase 3's zero-item file (last draft deleted) has no decided list or T14 outcome.
- P1 part closed (sweep): T14 shows in the dialog's message line and the dialog stays open (plan D-8); the empty list after the last delete (D-15, row slp3_empty_list_after_last_delete) closes in P3's GREEN.
- Closed: GREEN P3: the empty list after the last Delete (D-15) is `slp3_empty_list_after_last_delete` (crates/refugium-view/tests/save_file.rs); P1 part closed by the sweep.

## saveload-spec-r1-m5

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-5
- Owed: §SL-2's item record "saved at" is not said to be rewritten at each save, yet §SL-9's "Last saved" reads it; say each save rewrites the open item's "saved at".
- Closed: sweep: `slp1_saved_at_rewritten` (crates/refugium-view/tests/save_file.rs:960).

## saveload-spec-r1-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-6
- Owed: An authenticated body that does not parse (L over 1,048,364, a record running past L, records before the first item record) has no decided outcome (T13 or T14); name one so the fuzz target asserts one output.
- Closed: sweep: `slp1_body_parse_outcomes` (crates/refugium-view/tests/save_file.rs:784) (an authenticated body that does not parse is T13, plan D-8, design/PLAN_gui_save_load_v0.md L242-L245).

## saveload-spec-r1-m7

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1 (with saveload-draft-schema)
- Source: design/agent-reports/review-saveload-spec-r1.md M-7
- Owed: A draft whose schema number this build does not know, or whose network is not this build's, has no decided outcome; saveload-draft-schema names it (T14 or a new text on the wording list).
- Closed: sweep: `slp1_draft_schema_refusals` (crates/refugium-view/tests/save_file.rs:2165) (an unknown schema or network is T14, plan D-6).

## saveload-spec-r1-m8

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-8
- Owed: §SL-4's "no later than 2 seconds" (TRACE sl1_autosave) cannot hold on slow media (each save writes 4 MiB and two fsyncs; slow USB or a network folder); state the bound as 2 s plus the write time, or bound the media the test uses.
- Closed: sweep: `sl1_autosave` (crates/mr-gui/tests/save_load_behaviour.rs:390) (SL-E18 states the 2 s bound for saves under 1 s; SPEC_gui_save_load_v0.md SL-15).

## saveload-spec-r1-m9

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: wording review (with saveload-add-to-existing-file)
- Source: design/agent-reports/review-saveload-spec-r1.md M-9
- Owed: T6's advice "open it" (§SL-4) normally meets T8, since the first Save has Create input, and following T8 (close Refugium) loses the work being saved (T15 warns, so not silent). Revisit T6's advice in the wording review, or with saveload-add-to-existing-file if that is taken up.

## saveload-spec-r1-m10

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-10
- Owed: The header "Save" shares its accessible name with the kit-notes dialog's and the Save dialog's "Save"; create_round_behaviour.rs `press` takes the first button by label, so create_print_button's `press(&app, "Save")` may hit the header Save. Disambiguate (test helper or names) and give that test's §SL-17 row the reason.
- Closed: sweep: `slp1_gui_save_label_disambiguated` (crates/mr-gui/tests/save_load_behaviour.rs:599).

## saveload-spec-r1-m12

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phases 1, 2 and 5
- Source: design/agent-reports/review-saveload-spec-r1.md M-12
- Owed: §SL-18 item 2 folds SL-E11 (its phase-5 clause) and SL-E9 (phase 2's last-save-path) with phase 1, before that behaviour exists; split those errata by clause and fold each with the phase that makes it true.
- Closed: sweep: errata are folded by clause, plan D-12 (design/PLAN_gui_save_load_v0.md L256-L257) and the ERRATA lines (SL-E9 P1d,P2; SL-E11 P1d,P5; SL-E14 P4).

## saveload-spec-r1-m13

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 4 (text: wording review)
- Source: design/agent-reports/review-saveload-spec-r1.md M-13
- Owed: The close question's text when both Create and Restore hold unsaved work (§SL-10) is undecided; it is asked either way. Choose the text and put it on the wording list.

## saveload-spec-r1-m14

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P3)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-14
- Owed: §SL-2 keeps only unknown kinds on a save; a phase-1 build saving a file a later phase wrote (several items, known kinds) has no rule keeping the other items. Say a save rewrites only the open item's records and keeps every other item's records byte for byte.
- Closed: GREEN P3: `slp3_save_keeps_other_items` (crates/refugium-view/tests/save_file.rs) pins that a save rewrites only the open item's records and keeps every other item's records byte for byte; `OpenFile::save` merges into the open item's own records.

## saveload-spec-r1-m15

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-15
- Owed: Decided rules with no TRACE row: T4 and T9 disabled, T10, T21 (Full), "the highest step below it", app-data folder creation, T20 by a missing file or a wrong size. Add a row for each.
- Closed: sweep: rows exist for T4 and T9 (`slp1_save_dialog_gating` (crates/refugium-view/tests/save_file.rs:2232), `slp1_open_dialog_gating` (crates/refugium-view/tests/save_file.rs:2311)), T10 and T21 (`slp1_full_t21` (crates/refugium-view/tests/save_file.rs:883)), the highest step below (`slp1_highest_step_below` (crates/refugium-view/tests/save_file.rs:2898)), folder creation (`slp1_folder_creation` (crates/refugium-view/tests/save_file.rs:2633)) and T20 by missing file or size (`slp1_t20_missing_or_size` (crates/refugium-view/tests/save_file.rs:2587)).

## saveload-spec-r1-m16

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-16
- Owed: §SL-2 "Opening" has no size check before reading the whole file, so a multi-GB file picked by mistake is read into memory before T13; check the size (4,194,336 bytes) first.
- Closed: sweep: `slp1_open_size_check_first` (crates/refugium-view/tests/save_file.rs:757).

## saveload-spec-r1-n2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P3)
- Owning phase: save/load v0 phase 3
- Source: design/agent-reports/review-saveload-spec-r1.md N-2
- Owed: A Create draft's name (§SL-9) is made once; switching entry later leaves a stale name. Decide whether the name follows the entry.
- Closed: GREEN P3: `slp3_name_follows_entry` (crates/refugium-view/tests/save_file.rs); a name with a started date follows the entry, any other name is written back as is (`items::name_to_write`).

## saveload-add-to-existing-file

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0, a convenience step after phase 7 (walk SCOPE: conveniences after the core)
- Source: design/agent-reports/review-saveload-spec-r1.md Design concern; design/agent-reports/architect-saveload-spec-r1-fold.md
- Owed: No route saves unsaved Create or Restore work into an existing save file: phase 3's several items are reached only by opening the file first (§SL-9), and T6's "open it" with Create input meets T8. Out of v0's basic scope (no silent loss: T15 warns). A later step may add "Add to an existing file" (Open with unsaved work, the work joining the opened file as a new item); whether to take it up is Brian's.

## saveload-spec-r2-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r2.md M-3
- Owed: T6b's reserved-name check (§SL-4, the Save dialog's check 2) compares the path as typed and with case, so `Last-Save-Path` on a case-insensitive file system (macOS, Windows), a roundabout path such as `<app-data>/../<app-data>/last-save-path`, a symlinked app-data folder, or a Windows name with a trailing dot or space reaches a reserved file. State that names are compared without case and paths after resolving the folder (trailing dots and spaces stripped on Windows), and add those cases to sl1_reserved_name_refused.
- Closed: sweep: `sl1_reserved_name_refused` (crates/refugium-view/tests/save_file.rs:1710) (names compared without case, folder resolved; SL-E18).

## saveload-spec-r2-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r2.md M-4
- Owed: A first Save to `<name>` truncates a foreign file `<name>.tmp` already beside it (§SL-2 writes `<name>.tmp` with a plain create). Decide whether a first save refuses while `<name>.tmp` exists (T6 or T6b; a new text goes on the wording list) or keeps the plain create; a later save may still replace a `.tmp` its own crash left.
- Closed: architect-saveload-plan-r1 I-5: the plain create stays; a `<name>.tmp` beside a name with no file is this save's own crash leftover.

## saveload-spec-r2-m5

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: wording review (saveload-wording-review)
- Source: design/agent-reports/review-saveload-spec-r2.md M-5
- Owed: When the window closes while the open item's screen is not shown (the holder on the start screen) and the close-time save fails, the failure's text goes to a save line that is not visible; T15 still asks, so nothing is lost silently, but the holder does not see why. Decide whether the close question shows the failure's text (a wording-review item) or the window shows the item's screen first.

## saveload-spec-r2-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P3)
- Owning phase: save/load v0 phase 3 (taking it up is a product choice: Brian's)
- Source: design/agent-reports/review-saveload-spec-r2.md M-6
- Owed: With a write that fails every time (T17 on a read-only file or folder, T21 too large), the in-app "Close" (§SL-9) never ends the item, so the holder reaches no other item of the file without closing the window (T15 asks; its Close drops the unsaved change knowingly). A "Close without saving" choice after a failed Close would remove the dead end; take it up only if a walk asks for it.
- Closed: GREEN P3 (Brian 2026-11-09, SL-E24): the save line's "Close without saving" button, shown after a failed Close save and gone at the next write, edit or end of the item; row `slp3_close_without_saving` (crates/mr-gui/tests/save_load_behaviour.rs), view rows `sl3_close_save_fails`.

## saveload-spec-r3-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r3.md M-1
- Owed: §SL-7's "Changed" check compares only presence, size and salt, so a same-salt older or newer copy of the open file (a sync service, a backup restore) is overwritten by the next autosave with no notice; the lock is per computer. Hardening: also compare slot 0's body nonce with the one this window last read or wrote, and show T20 when it differs; add the case to TRACE sl1_file_changed.
- Closed: sweep: `sl1_file_changed` (crates/refugium-view/tests/save_file.rs:1842) (cases salt and nonce; SL-E18).

## saveload-spec-r3-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P5)
- Owning phase: save/load v0 phases 4 and 5
- Source: design/agent-reports/review-saveload-spec-r3.md M-3
- Owed: With a file open and a Restore item open (§SL-10), a Mint on Create shows neither T23 nor T24 and no rule saves the Minted setup in the file; the window close question still asks (T16) and in-app Close does not end Create, so nothing is lost silently. Decide whether such a Mint offers T24 or saves the setup as a new item, and add a TRACE row.
- Closed: 038bd00 (view) and 872b582 (GUI): a Mint with a file and a Restore item open shows no T23 or T24, and Close that ends Restore's item writes the Minted work as a finished setup (D-17); row slp5_gui_mint_with_restore_open.

## saveload-spec-r3-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P5)
- Owning phase: save/load v0 phase 5
- Source: design/agent-reports/review-saveload-spec-r3.md M-4
- Owed: After T24's "Not now", with a Minted card showing and no file open, the header Save's first save writes a Create draft (no Mint result), so the card stays "not saved" and the close question still asks; the spec does not say so. Decide: the header Save saves the finished setup as T24's Save does (recommended: one save covers the card, fewest steps), or it writes the draft and the spec says the card stays unsaved. Add a TRACE row either way.
- Closed: 038bd00 (view) and 872b582 (GUI): the header Save after Not now saves the finished setup, as T24's Save does (D-18); row slp5_gui_header_save_after_not_now.

## saveload-spec-r3-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P3)
- Owning phase: save/load v0 phases 1 and 3
- Source: design/agent-reports/review-saveload-spec-r3.md M-6
- Owed: Rules with no TRACE row that saveload-spec-r1-m15 does not list: T14 (a file holding no Create draft), and phase 3's list for a file holding an item of a kind this build does not know (shown, hidden or refused: no rule yet). Write the unknown-kind rule, then add a row for each.
- P1 part closed (sweep): `slp1_t14_no_create_draft` (crates/refugium-view/tests/save_file.rs:2366); the unknown-kind list rule (SL-E17, row slp3_unopenable_items_hidden) closes in P3's GREEN.
- Closed: GREEN P3: an item kind this build does not open is kept and not listed, `slp3_unopenable_items_hidden` (crates/refugium-view/tests/save_file.rs); P1 part closed by the sweep.

## saveload-spec-r3-m7

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (P1c; P3 part void, architect saveload-p3-mint)
- Owning phase: save/load v0 phases 1 and 3
- Source: design/agent-reports/review-saveload-spec-r3.md Minor list, unnumbered last item
- Owed: §SL-17's "Existing tests that change" misses crates/mr-gui/tests/w38_xvfb.rs (ignored Xvfb tests): `START` (L460, three start buttons) goes stale when phase 1 adds "Open saved work", and `MINT_PAGE` (L465, header stops) when Create's header gains Save (phase 1) and Close (phase 3). Two buttons labelled "Save" (header and dialog) can make `by_label(&app, "Save")` ambiguous: the plan names which each test means.
- P1 part closed (sweep): the START and MINT_PAGE Save constants (P1c); the P3 part (MINT_PAGE gaining Close) is void: the header shows Close only while a file is open (spec §SL-9) and the Mint-page walk opens none (architect saveload-p3-mint).

## saveload-plan-r1-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md M-1
- Owed: The fold's open flag, graded Minor: SL-18 item 2's parenthetical (spec :606) omits SL-E16 (P1d) and SL-E17 (P3), and P1d step 2 (plan :241) also lists "SL-E1..SL-E13 and SL-E15" without SL-E16. Fails closed: the ERRATA/GONE/EDIT lines name it and `checker --after P1d` FAILs "EDIT SL-E16: quote absent". Fix: step 2 reads "SL-E1..SL-E13, SL-E15 and SL-E16"; the spec parenthetical gains "SL-E16 with phase 1, SL-E17 with phase 3 (already in this spec)". The spec half (SL-18 item 2) is folded by SL-E18/E19 in the plan r1 fold; the plan half (P1d step 2) remains.
- Closed: sweep: P1d step 2 now reads "SL-E1..SL-E13, SL-E15 and SL-E16" (design/PLAN_gui_save_load_v0.md); the spec half is already in SL-18 item 2.

## saveload-plan-r1-m2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md M-2
- Owed: Protocol rule 7 ("New wording is never invented") conflicts with P1d step 2: SL-E2, E3, E4, E9 (P1d clause), E11 (P1d clause), E12, E13 and E14 have a GONE line but no EDIT and no MANUAL, so the implementer writes their new SPEC_ui/plan text and no line tells the phase review to read it. Fix: mark each GONE-only erratum MANUAL as well, and add "rule 7 is about holder-facing text; an erratum's new doc text uses SL-15's own words".
- Closed: sweep: MANUAL lines added for every GONE-only erratum (SL-E2, E3, E4, E12, E13, E14, and the P1d clauses of E9 and E11) and protocol rule 7 gains "Rule 7 is about holder-facing text; an erratum's new doc text uses SL-15's own words" (design/PLAN_gui_save_load_v0.md).

## saveload-plan-r1-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r1.md M-3
- Owed: Plan :97 STOP "A stub cannot be written because an item's signature is not in Names": Names gives no function signatures at all, so read literally it fires at every RED. Fix: "Names fixes the module, type and test names; function signatures are the implementer's."
- Closed: sweep: the STOP bullet now reads "an item's module, type or test name is not in Names (Names fixes the module, type and test names; function signatures are the implementer's)" (design/PLAN_gui_save_load_v0.md).

## saveload-plan-r1-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md M-4
- Owed: The KDF_FROZEN line's format (`KDF_FROZEN m_kib=262144 passes=<3..10> lanes=1 machine=<text>`) appears only in plan-saveload-check.py:396, not in the plan; and plan :790 says "its numbers are in the KDF_FROZEN line" when the format has no timings. Fails closed (checker message). Fix: write the format into P1d step 4. The I-4 fold writes the KDF_FROZEN format into P1d step 4; what remains is the "numbers are in the KDF_FROZEN line" sentence in the gate section.
- Closed: sweep: the KDF_FROZEN format is in P1d step 4 (design/PLAN_gui_save_load_v0.md L352) and the frozen line is at L777.

## saveload-plan-r1-m5

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r1.md M-5
- Owed: `sl1_wrong_password`'s Catches cell (:448) asks for the same timing for a truncated file, while `slp1_open_size_check_first` (:454) wants the size check "before any read"; it is undecided whether a wrong-size open still runs the KDF. Both fail closed. Fix: state "a wrong-size file still runs the KDF and both wrap trials before T13" (or drop "or timing").
- Closed: P1a GREEN commit: architect-saveload-p1a Q5(a): a wrong-size file gives T13 with no key derivation (its size is public); `sl1_wrong_password`'s Catches cell asks the same timing only for a wrong and a right password on a whole file.

## saveload-plan-r1-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r1.md M-6
- Owed: `slp1_open_size_check_first`'s "sparse 8 GiB file" is not sparse on NTFS by default (set_len allocates), which strains the Windows runner's disk; "under 1 s" is a wall-clock assertion on a loaded machine. Fix: 8 GiB on Unix only; on Windows a 5 MiB file and assert no read through the `FileOps` seam.
- Closed: P1a GREEN commit: architect-saveload-p1a Q5(c): `slp1_open_size_check_first` uses a sparse 8 GiB file on Unix only and a 5 MiB file on Windows, asserts no read through `FileOps` on every size, and keeps the 1 s bound (no key derivation and no read run).

## saveload-plan-r1-m7

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md M-7
- Owed: P1d step 2 re-points cites in the S4, S5, S6 and Preset spec files, which "What the build changes" (:35-43) does not list. Fix: list `design/SPEC_w14s2_s4_create.md`, `_s5_seeds.md`, `_s6_kits.md`, `SPEC_preset_multi_role.md` (cite lines only).
- Closed: sweep: "What the build changes" lists the cite lines of the S4, S5, S6 and Preset spec files (design/PLAN_gui_save_load_v0.md).

## saveload-plan-r1-m8

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md M-8
- Owed: D-14 says G-4's no-write test is unchanged, where SL-18 item 7 says it "learn[s]" the new files. The reason holds (the launcher never saves), but the plan overrides the spec with no erratum. Fix: an SL-18 item 7 erratum line, or a one-sentence note in launcher.rs naming `slp1_residual_writes_named` as the save-side proof.
- Closed: sweep: a doc note on `assert_nothing_written` in crates/mr-gui/tests/launcher.rs names `slp1_residual_writes_named` as the save-side proof.

## saveload-plan-r1-m9

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 build, P3 (re-owned by the sweep)
- Source: design/agent-reports/review-plan-saveload-r1.md M-9
- Owed: SPEC_ui at P1d gains "a folder that looks synced is warned", "a weak password is warned" (SL-E6, E7) and D-14's `last-save-path`, which are built only in P6, P7 and P2. For two to five phases the SPEC_ui states behaviour main does not have. Fix: fold those clauses with P6, P7 and P2, as D-12 does for E9, E11 and E14.
- Note: re-owned to P3 by the sweep: it needs a spec decision (SL-E6 and SL-E7 state the synced-folder and weak-password warnings in SPEC_ui verbatim, built only in P6 and P7); moving those clauses to P6 and P7 would change the spec's errata. Not built in P3.

## saveload-plan-r1-m10

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md M-10
- Owed: D-1 lets the coordinator land P1a to P1c before the freeze. A file saved on main in that window (V0 at 3 passes) does not open after the freeze raises the passes (the parameters are not in the file). Signet drafts only. Fix: "until KDF_FROZEN is set, no build of main is handed to Brian" or "P1a..P1c land behind P1d".
- Closed: sweep: KDF_FROZEN is set (passes=11, design/PLAN_gui_save_load_v0.md) and `KdfParams::V0` holds 11 passes (crates/refugium-view/src/saveload/format.rs:76); no build of main carries the unfrozen 3 passes.

## saveload-plan-r1-m11

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 build, P3 (re-owned by the sweep)
- Source: design/agent-reports/review-plan-saveload-r1.md M-11
- Owed: slp1_kdf_frozen_values reads the plan file at test time, so moving or archiving the plan breaks a production test; nothing trips "argon2 version changed in Cargo.lock" (:246). Fix: pin the frozen values in a test constant with a comment citing the plan, and add a cargo-deny/lock grep tripwire.
- Note: re-owned to P3 by the sweep: it needs a design decision (the plan fixes that `slp1_kdf_frozen_values` reads the plan's KDF_FROZEN line; the entry asks for a pinned constant and an undefined lock tripwire instead). Not built in P3.

## saveload-plan-r1-m12

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 build, P3 (re-owned by the sweep)
- Source: design/agent-reports/review-plan-saveload-r1.md M-12
- Owed: If a directory path is given to Open or Save, which text shows is undecided (T10, T13, T6 or T17). It fails closed. Conditions: a directory typed as the file name, and a picker that returns it. Fix: "a path that is a directory gives T10 (open) / T17 (save)".
- Note: re-owned to P3 by the sweep: it needs a text decision (a directory typed as the Open path reaches T13 or T18 today by the size and read checks; the entry proposes T10 for Open and T17 for Save, and a Save onto an existing directory is already T6). Not built in P3.

## saveload-plan-r1-m13

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1b
- Source: design/agent-reports/review-plan-saveload-r1.md M-13
- Owed: If creating `<name>.lock` fails on permission, it is undecided whether T19 or T17 shows. It fails closed. Conditions: a folder writable for the file but not for new files, and a save into it. Fix: "a lock that cannot be created gives T17".
- Closed: sweep: decided by the spec: SL-7 "Lock failed" gives T19 for a lock that cannot be created (design/SPEC_gui_save_load_v0.md L314-L315), pinned by `slp1_t19_lock_failed` (crates/refugium-view/tests/save_file.rs:2549); the entry's suggested T17 is superseded.

## saveload-plan-r1-m14

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r1.md M-14
- Owed: A test placed inside a `mod` block gets a path-qualified name, so the FILTER `test(=name)` lists 0 and the gate fails closed. No line tells the implementer this. Fix: "row tests sit at the top level of their test file".
- Closed: sweep: protocol rule 6 gains "Row tests sit at the top level of their test file, never inside a `mod` block" (design/PLAN_gui_save_load_v0.md).

## saveload-plan-r1-m15

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r1.md M-15
- Owed: No row asserts the item record's 25-byte layout byte for byte (only round trips), so a symmetric layout error would pass. Fix: add the field offsets to `slp1_format_layout`'s Catches cell.
- Closed: P1a GREEN commit: architect-saveload-p1a Q5(b): `slp1_body_parse_outcomes` asserts the item record's layout field by field in parse and in encode (no row `slp1_format_layout` exists).

## saveload-plan-r1-n1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1b
- Source: design/agent-reports/review-plan-saveload-r1.md N-1
- Owed: Rebase table :75 "T15/T16 compose `create::CLOSE_QUESTION` by name": T16 is not a composition of that text. D-9's "returns ... `create::CLOSE_QUESTION`" is the meaning.
- Closed: sweep: the rebase-table cell now reads "`close_question` returns `create::CLOSE_QUESTION` by name (D-9); T15 and T16 are their own texts" (design/PLAN_gui_save_load_v0.md).

## saveload-plan-r1-n2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r1.md N-2
- Owed: plan-saveload-check.py:22 docstring "every spec erratum SL-E1..E15" is stale (it now compares the full set, 17).
- Closed: sweep: the docstring in scripts/plan-saveload-check.py now reads "every spec erratum (the full set) has one".

## saveload-plan-r1-n3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 plan, P3
- Source: design/agent-reports/review-plan-saveload-r1.md N-3
- Owed: `MANUAL SL-E17 P3` sends the phase review to an erratum that is already folded into this spec (SL-9 :342) and touches no other file.

## saveload-plan-r1-n4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1c
- Source: design/agent-reports/review-plan-saveload-r1.md N-4
- Owed: Row `slp1_gui_save_label_disambiguated` tests a test helper and fails at RED only because the helper is a stub (a pin, not behaviour). Row `slp1_kdf_frozen_values` is a text pin by design.
- Closed: sweep: the pins are accepted by design (the entry says so): rows `slp1_gui_save_label_disambiguated` and `slp1_kdf_frozen_values` stay as written (design/PLAN_gui_save_load_v0.md rows L651 and L660); nothing further owed.

## preset-wording-review

- Tier: Preset multi-role (mr-gui Create step 2)
- Status: deferred-minor
- Owning phase: wording review (handover list in G8's commit)
- Source: design/SPEC_preset_multi_role.md §PM-11
- Owed: the drafted texts PT-1 to PT-6 (the disabled Co-signer reason, the disabled letter reason, the per-role set label, the per-role seeds item, the letter item in K2's form, step 2's instruction), and the S4 texts §PM-13 drafts (A2, A4, A11, A12), go to the one wording review after all specs (memory wording-review-deferred), with the master list once it exists.

## preset-spec-ui-texts

- Tier: Preset multi-role (mr-gui Create step 2)
- Status: closed (GREEN G1 11c28f1)
- Owning phase: Preset multi-role build
- Source: design/SPEC_preset_multi_role.md §PM-12 item 1
- Owed: SPEC_ui §8.3 takes errata PE-1 to PE-7 and the texts PT-1 to PT-6, with the pointer "Multi-role rows of the Preset entry are specified in design/SPEC_preset_multi_role.md.", so `create_texts_are_the_specs` keeps reading every Create text from SPEC_ui. Closed by the build's GREEN commit.

## preset-mr-heir-check-per-kit

- Tier: mr (mr-codec §5c heir check)
- Status: closed (moved to mnemonic-refugium; owner mr FOLLOWUPS, design/FOLLOWUPS.md@240b4235:L7318)
- Owning phase: Preset multi-role build (carry to mr's FOLLOWUPS; owner decided at mr's next §5c edit)
- Source: architect-preset-multi-role-redo O4; design/SPEC_preset_multi_role.md rows PM-02, PM-10
- Owed: mr checks the heir rule per role value, not per name: `bob=cosigner:M,F` + `bob=heir:G` on `2of3-heir` mints (exit 0, run 2026-11-07 with mr 93643997). The GUI's step 2 gate refuses it (§PM-4); it fails open only in CLI use.

## preset-spec-ui-executor-quote

- Tier: Preset multi-role (spec text)
- Status: closed (GREEN G1 11c28f1)
- Owning phase: Preset multi-role build
- Source: design/SPEC_preset_multi_role.md row PM-09
- Owed: SPEC_ui D24-E33 (8) quotes mr's refusal as "the executor names no helper role (the run declares no helper role)" (run at 922027fe); the installed mr (93643997) prints "the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)". Update the quote with its run commit. Text only; mr still refuses.

## preset-architect-walk-cites

- Tier: Preset multi-role (coordinator report)
- Status: closed (GREEN G8)
- Owning phase: Preset multi-role build
- Source: author report design/agent-reports/author-preset-multi-role-spec.md (Nit)
- Owed: the architect's post-walk report cites the walk notes at the wrong lines: s6-walk-notes "L13" (K2 is at L4 at coordinator 1c4df22b) and s5-walk-notes "L43" (Q14 is at L25). The spec cites the right lines; nothing reads the report's numbers.

## preset-s4-minors-build

- Tier: Preset multi-role (refugium-view Create menu)
- Status: closed (GREEN G2 96ad0ed)
- Owning phase: Preset multi-role build
- Source: design/SPEC_preset_multi_role.md §PM-12 item 7 (architect design/agent-reports/architect-preset-spec-stops.md STOP-2)
- Owed: the code for §PM-13 A1 (Mint's refusal "456 days", run.rs), A2 (the classic pill disabled with its reason on a lock-less refuge; a chosen classic becomes none when the last lock goes), A4 (the Blocks after Mint hint's sentence under 4,800 blocks), A7 (the singular phrases at 1), A11 (step 2's Build my own intro) and A12 (gate items 10 and 13), with §PM-10's create_menu rows and test `pm_s4_classic_needs_lock`. Closed by the build's GREEN commit.

## preset-s4-date-not-before-lead

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: S3 spec (an epoch warning before Mint, as s4-spec-r1-m6)
- Source: architect design/agent-reports/architect-preset-spec-stops.md (STOP-2, A4)
- Owed: a Date Not before within 30 days of Mint can make Mint start the refuge at its next epoch (as a Blocks after Mint under 4,800 blocks can, §PM-13 A4), but the Date pill's hint says nothing. The bound is a time, not a block count, and depends on the tip's time at Mint; decide whether the Date hint gains a sentence like A4's ("Under 30 days after Mint, …") and draft it for the wording review. No wrong card: Mint still mints a card whose kit notes print the epoch; the holder is only not told before Mint.

## s4-spec-gate-citeless-file-failures

- Tier: S4 (tooling)
- Status: closed (GREEN G8)
- Owning phase: Preset build
- Source: design/agent-reports/architect-preset-spec-stops.md Findings (Nit)
- Owed: `scripts/s4-spec-gate.sh <file>` reports a file with no cites as "failures 3" though no cite failed; say "no cites" instead of counting failures.

## preset-spec-r1-m1-creator-item4-advice

- Status: closed (GREEN G4 c1e25e7)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r1.md@dc103a1 M-1
- Owed: item 4's "pick another role" advice does not clear a second Creator: Creator stays ticked, so item 4 still fires; the text should name unticking Creator, and the Build my own S4:166 flaw needs the same fix.

## preset-spec-r1-m2-item6-one-set-text

- Status: closed (GREEN G4 c1e25e7)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r1.md@dc103a1 M-2
- Owed: item 6's one-set text "Tick the seeds <row title> keeps, or remove them." reaches Co-signer+Executor and Heir+Executor rows, where "remove them" also removes the Executor; choose the text by ticked-role count as item 8 does.

## preset-spec-r1-m3-k2-nocard-kit-title

- Status: closed (GREEN G6)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r1.md@dc103a1 M-3
- Owed: the K2 no-card line (texts.rs:619 NO_CARD_LINE) names "<row title>'s kit", which matches no card once the Executor row has two kits; the spec says no kit-step text changes, but this one's referent does.

## preset-spec-r1-m4-single-role-exceptions

- Status: closed (GREEN G0 0798707)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r1.md@dc103a1 M-4
- Owed: the "sees and does exactly what it does today" exception list omits two single-role changes: Co-signer disabled under PT-1 on `owner-heir(-tr)`, and a preset change unticking a lone Co-signer (§PM-2 :152-155); add both.

## preset-spec-r1-n1-pm01-kit-count-cite

- Status: closed (GREEN G8)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r1.md@dc103a1 N-1
- Owed: the mr-row headers say "four kits" for PM-01; cite PM-01's four `kit` lines as the proof that role values equal kits, since they are gated.

## preset-spec-r2-m1-s4-type-change-unreachable

- Status: closed (GREEN G8)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r2.md@6f7e907 M-1
- Owed: `design/SPEC_w14s2_s4_create.md:623` "its last Decaying multisig changes type" describes a case no S4 editor allows (no editor changes a path's type); drop or reword the clause.

## preset-spec-r2-n1-last-lock-wording

- Status: closed (GREEN G8)
- Owning phase: Preset build
- Source: design/agent-reports/review-preset-spec-r2.md@6f7e907 N-1
- Owed: `design/SPEC_preset_multi_role.md:550` "removing the last lock" should match S4's ticked-box wording.

## preset-spec-r3-m1-pm3-notice-seat-set

- Status: closed (GREEN G4 c1e25e7)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-spec-r3.md@0cbabb5 M-1
- Owed: PM-3 "Notices" / PM-4 vs WT-HEIR advice. The item 9 notice stands "under the row's Heir set", but when the offending any-time seeds sit in the row's Co-signer set (the spec's own Example variant: Bob Co-signer M,F + Heir G) the text says "Untick some of them" and the user looking under the Heir set sees only G. Followed literally, unticking G leaves the refusal (M,F remain) and trades it for PT-4. Fails closed, names the seats, "pick another role" also works; needs multi-role plus two Key seats. Fix (design question, not blocking): place the item 9 notice under the first set that holds one of the named seats' seeds, in the order Creator, Co-signer, Heir.

## preset-spec-r3-m2-pm4-creator-heir-notice

- Status: closed (GREEN G4 c1e25e7)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-spec-r3.md@0cbabb5 M-2
- Owed: PM-4 vs PM-3 item 9: a row with Creator and Heir ticked. PM-4 says "any of its sets (its Co-signer set and its Heir set; a row with Creator and Heir ticked is refused by item 5 first)". It does not say whether item 9's amber notice also shows for that row (the Creator's set can hold the Owner letter, so the union with the Creator set would also fail). Two amber notices versus one is an implementer choice; the gate is closed either way. Fix wording, add to PM-4 after "refused by item 5 first": "; item 9 judges only a row's Co-signer and Heir sets and shows no notice for a row that also has Creator ticked."

## preset-spec-r3-m3-untick-executor-mr-text

- Status: deferred-minor
- Owning phase: the next phase that changes the Preset entry (W71 lifts); ruled there as a step 2 gate item; mr's step 3 refusal fails closed meanwhile
- Source: design/agent-reports/review-preset-spec-r3.md@0cbabb5 M-3
- Owed: PM-8 closing paragraph / PM-2: the one unpre-empted refusal reaches the holder as mr's raw text "mr: `--heir-card` value 1: the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" at step 3's path call, with no remedy naming step 2's "How this heir's card is kept". Fails closed, pre-existing (D24-E33 (8)), now reachable by one more route (untick Executor). Filed as follow-up candidate: a step 2 gate item or a lead text for it.

## preset-spec-r3-n1-ui-quote-mr-text

- Status: closed (GREEN G1 11c28f1)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-spec-r3.md@0cbabb5 N-1
- Owed: SPEC_ui_refugium_wallet.md:4546 still quotes the old mr text "(the run declares no helper role)", while PM-8 row PM-09 pins mr 93643997's longer text; PE-4 edits that sentence's other words but not the quote. Fix: add to PE-4 "and the quoted mr text reads as row PM-09's".

## preset-plan-r2-m1

- Status: closed (GREEN G2 96ad0ed)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b M-1
- Owed: Stale counts and a stale group after the row move: PLAN:130 "plus the seven changed `create_menu` tests" (8 CHANGE G2 lines now, and the new row `pm_s4_picker_reason_lines` is not named; fix: "plus `pm_s4_picker_reason_lines` and the eight changed `create_menu` tests"); PLAN:147 "adds the eight G3 rows" (nine since `pm_row_title_lists` moved; fix: "nine"); PLAN:406 "`pm_row_title_lists` (G5)" (fix: "(G3)"); PLAN:82 group table "| G5 | the request, item 4, row-title lists |" (fix: drop ", row-title lists"). The gate (FILTER/index) catches a missing row, so this misleads rather than breaks.

## preset-plan-r2-m2

- Status: closed (GREEN G2 96ad0ed)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b M-2
- Owed: New row `pm_s4_picker_reason_lines` has no entry in "Row legs" (what it asserts beyond the spec cell and the wrong build it catches); the brief's test "fails on the wrong implementation it names" has nothing to test. Fix: add after the `pm_s4_classic_needs_lock` leg: "- **`pm_s4_picker_reason_lines`** (G2). Legs as the spec cell. RED: the stub panics. Catches one line per disabled pill instead of per distinct reason, lines not in `PathKind::ALL` order, and the heir pills' old text \"For one heir: tick one person.\"."

## preset-plan-r2-m3

- Status: closed (GREEN G8)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b M-3
- Owed: Kill-row text not updated for the two added rows: gate header scripts/plan-preset-gate.sh:20 "the four kill-row mutants" and PLAN:415-419 ("the build report lists the four runs") still count only the first two rows' mutants; the two new rows' mutants (`||`, `&SystemClock`) are in no "planted mutants / build report" list. Fix: "the six kill-row mutants" and "the build report lists the six runs (the four above and the two below)".

## preset-plan-r2-m4

- Status: closed (GREEN G1 11c28f1)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b M-4
- Owed: SPEC_preset_multi_role.md:518 (PM-10, closed spec) still says `create_texts_are_the_specs` "loses the retired item 4 text"; the fold's PLAN:126 now says G1 does not touch it (it lives in `WALK2_PR3_SPEC`, tested by `create_pr3_texts_are_the_specs`, G5). Contradiction a G1 implementer can trip on. Fix: add to PLAN:126 "(this overrides spec PM-10's 'loses the retired item 4 text' for `create_texts_are_the_specs`; G5 deletes it from `WALK2_PR3_SPEC`)".

## preset-plan-r2-m5

- Status: deferred-minor
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b M-5
- Owed: G6-last merge (PLAN:88-98): "resolve conflicts keeping both sides" cannot hold when S6's new tests/code call Row API G3 deleted (`set_role`, `role`); the merge commit then does not compile and the only instruction is the generic STOP. Say so: "S6 code or tests that call a G3-deleted item are ported to the new API in this commit (a STOP only if a test's expectation, not its call, changes)", the wording already used at PLAN:~372.

## preset-plan-r2-n1

- Status: closed (GREEN G8)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b N-1
- Owed: PLAN:128 heading "(PM-13 A1, A2, A4, A7, A11, A12)" omits A15, which G2 now implements.

## preset-plan-r2-n2

- Status: closed (GREEN G2 96ad0ed)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b N-2
- Owed: `picker_reason_lines()` with the picker closed: undecided (the natural result is an empty Vec).

## preset-plan-r2-n3

- Status: closed (GREEN G7 c279361)
- Owning phase: preset multi-role build
- Source: design/agent-reports/review-preset-plan-r2.md@fd7e15b N-3
- Owed: `pmp_gui_mint_worker_clock` needs a `script()` variant with the Mint tip time at the clock's time and "makes one create call" means a count delta after the earlier path call; one sentence would settle both.

## preset-plan-r3-i1-step2-literal

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G1 11c28f1)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md I-1
- Owed: G1 GREEN edits the create.slint step 2 literal to PT-6 wording; RED row: `nextest -p mr-gui --test create_round_behaviour -E 'test(=create_step2_page_order)'` fails with PEOPLE_INSTRUCTION at PT-6 and the slint untouched ("1 test run: 0 passed, 1 failed"), passes after.

## preset-plan-r3-i2-mr-quote-both

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G1 11c28f1)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md I-2
- Owed: G1 edits the mr quote at both SPEC_ui places (lines 4546 and 766-767 on 3c8c1609); `pmp_texts_in_spec_ui` mr-quote leg asserts both; preset-spec-gate.sh 0 failures, SPEC_ui line count unchanged.

## preset-plan-r3-m2

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G4 c1e25e7)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md M-2
- Owed: "Every RED reason is panics `not implemented`" is untrue for G4, G5 (no new items to stub; rows fail on the G3 port's assertions) and G2's `pm_s4_classic_needs_lock`; the gate only needs failure, so no harm.

## preset-plan-r3-m3

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G5 2fa6397)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md M-3
- Owed: G5: `summary.rs::kits_sentence(k, bmo)` already picks `menu::mint::SUMMARY_KITS` (= AT-ITEM4) when `bmo`; after G5 both branches are the same text. The plan does not say to drop the `bmo` argument/branch (clippy-clean, so a choice, not a gate failure).

## preset-plan-r3-m4

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G2 96ad0ed)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md M-4
- Owed: G2 `picker_reason_lines`: "labels joined" omits the joiner; the S4 spec (line 290) says ", " with " and " before the last (the spec row 555 example "Primary heir and Secondary heir" agrees). Add the pointer.

## preset-plan-r3-m5

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G3 d32aa81)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md M-5
- Owed: G3 "only through the compile-forced callers" in `mr-gui/src/create_round.rs` does not say what `set-role`/`toggle-letter` map to (`tick_row_role`, which role for `kit_letters`); gui tests are not run before G7, so any port passes; say "role = the first ticked role; set-role ticks it".

## preset-plan-r3-m6

- Tier: Preset multi-role (plan r3)
- Status: closed (GREEN G2 96ad0ed)
- Owning phase: Preset multi-role build
- Source: design/agent-reports/review-preset-plan-r3.md M-6
- Owed: `picker_reason_lines` is a new public item whose signature is in G2's text, not in "Names", yet STOP rule 3 says stubs come from "Names".

## tempfix-wd-m1-only-untested

- Tier: mr-gui launcher tests (Windows)
- Status: closed (moot: the by-name filter it describes was removed when S5's merge 1ea098c took the architect-ruled subtree skip, design/agent-reports/architect-launcher-windows-foreign-files.md)
- Owning phase: none (ownerless test-hygiene residue; batch at end)
- Source: design/agent-reports/whole-diff-directfix-temp-race.md M1
- Owed: the `only` check of the real-Temp name filter is untested (forcing it true survives); add rows `Temp\ccAbC123\f` and `Temp\refugium-shapes-1-2.txt\f` to `guard_still_flags_a_launcher_write_in_the_real_folders` and raise its expected count from 5 to 7, with a RED row on the forced-true mutant.

## tempfix-wd-m2-rustc-subtree

- Tier: mr-gui launcher tests (Windows)
- Status: closed (moot: the by-name filter it describes was removed when S5's merge 1ea098c took the architect-ruled subtree skip, design/agent-reports/architect-launcher-windows-foreign-files.md)
- Owning phase: none (ownerless test-hygiene residue; batch at end)
- Source: design/agent-reports/whole-diff-directfix-temp-race.md M2
- Owed: the `rustc`+6 match ignores every path beneath that directory; narrow it to the directory itself if a launcher write there ever becomes plausible.

## tempfix-wd-m3-case-sensitive

- Tier: mr-gui launcher tests (Windows)
- Status: closed (moot: the by-name filter it describes was removed when S5's merge 1ea098c took the architect-ruled subtree skip, design/agent-reports/architect-launcher-windows-foreign-files.md)
- Owning phase: none (ownerless test-hygiene residue; batch at end)
- Source: design/agent-reports/whole-diff-directfix-temp-race.md M3
- Owed: the name filter is case-sensitive, so an upper-case `CC...` writer is flagged (fails safe); make it case-insensitive only if such a writer is seen.

## saveload-plan-r2-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1b
- Source: design/agent-reports/review-plan-saveload-r2.md M-1
- Owed: PLAN row 494 still says "in the draft or on the plan's not-saved list"; D-5 now has a third class (derived).
- Closed: sweep: row `slp1_draft_fields_accounted` now reads "in the draft, derived on load, or not saved (D-5 table)" (design/PLAN_gui_save_load_v0.md row).

## saveload-plan-r2-m2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 plan, P2
- Source: design/agent-reports/review-plan-saveload-r2.md M-2
- Owed: Row `slp1_residual_writes_named` (line 528) sets "home and XDG config folders"; on Windows `config_dir` reads `appdata` (scan_record.rs:625) and on macOS Library/Application Support, so from P2 the expected `last-save-path` is absent there. Windows job is advisory; fails closed. Say "home, XDG and APPDATA".

## saveload-plan-r2-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: fixed)
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r2.md M-3
- Owed: `test-kdf = []` under `[features]` is not stated, nor which group adds each manifest line (P1a for refugium-view, P1c for mr-gui); P1a "Files" (line 213) lists only the root Cargo.toml.
- Closed: sweep: P1a Files now names crates/refugium-view/Cargo.toml (`test-kdf = []` under `[features]`, the dev-dependency line) and P1c Files names crates/mr-gui/Cargo.toml (design/PLAN_gui_save_load_v0.md).

## saveload-plan-r2-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r2.md M-4
- Owed: FOLLOWUPS saveload-plan-r1-m4 "what remains" is stale: the new KDF_FROZEN line carries the minimum in ms, so plan "its numbers are in the KDF_FROZEN line" is now true.
- Closed: sweep: the KDF_FROZEN line carries the minimum in ms (min of 5 1026 ms), so "its numbers are in the KDF_FROZEN line" is true (design/PLAN_gui_save_load_v0.md, the gate section).

## saveload-plan-r2-m5

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 plan, P2
- Source: design/agent-reports/review-plan-saveload-r2.md M-5
- Owed: Only the residual row is told to use a test ConfigEnv; other P1c/P2 gui rows that build SaveServices (save_flow, open_flow, reopen) are not, and from P2 would write `last-save-path` in the real config folder. Add "every gui row builds SaveServices with that ConfigEnv".

## saveload-plan-r2-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r2.md M-6
- Owed: The benchmark's wait, sweep and message logic is written but never run by the implementer, so a loadavg parse slip costs a controller run and an implementer resume. Fails closed.
- Closed: sweep: the benchmark was run on the reference machine and froze KDF_FROZEN (load 0.68/1.52, design/PLAN_gui_save_load_v0.md), so its wait, sweep and message logic ran.

## saveload-plan-r3-i1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 plan, P1b
- Source: design/agent-reports/review-plan-saveload-r3.md I-1
- Owed: Row slp1_draft_roundtrip is RED on unmodified main and GREEN at P1b with the r3 I-1 text (rename keeps key fields after load; add_person still clears them). Closed by P1b's GREEN commit.
- Closed: P1b GREEN commit: row `slp1_draft_roundtrip` passes (a rename after the load keeps every key field, `add_person` still clears them).

## saveload-plan-r3-i2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed
- Owning phase: save/load v0 plan, P1a
- Source: design/agent-reports/review-plan-saveload-r3.md I-2
- Owed: bash ci/code-docs-check.sh passes on every phase head (it was red at 721313a; fixed by the r3 fold). Closed by P1a's GREEN commit.
- Closed: P1a GREEN commit: `bash ci/code-docs-check.sh` prints "code-docs check: ok" on the head.

## saveload-plan-r3-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1d
- Source: design/agent-reports/review-plan-saveload-r3.md M-1
- Owed: P1d `slp1_kdf_frozen_values` says it equals "the KDF_FROZEN line of this plan" but not how the test gets the line (include_str! of the plan path and a parse is the only way); implementer picks. Fails closed.
- Closed: sweep: design/PLAN_gui_save_load_v0.md L147 names the include path (`concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/PLAN_gui_save_load_v0.md")`) and `slp1_kdf_frozen_values` (crates/refugium-view/tests/save_file.rs:2939) reads and parses the one line.

## saveload-plan-r3-m2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: closed (sweep: already fixed)
- Owning phase: save/load v0 plan, P1b
- Source: design/agent-reports/review-plan-saveload-r3.md M-2
- Owed: Row `slp1_draft_roundtrip` "a path or Mint result called before the load" names no API for a stale result; the implementer must find the generation-token entry points.
- Closed: sweep: `slp1_draft_roundtrip` (crates/refugium-view/tests/save_file.rs:1938) asserts that a call made before the load gives no result (the "A call made before the load gives no result" block).

## saveload-whole-diff-r1b-m1

- Tier: save/load v0 (refugium-view tests, P1b)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/architect-saveload-whole-diff-r1b.md (Minor)
- Owed: `bmo_full`'s vault classic call (`set_refuge_classic(vault, true)`, save_file.rs near L1463) is made before the vault has a lock and does nothing (mod.rs `set_refuge_classic` refuses without a lock), although `bmo_full`'s doc says "every input group set". `bmo_every_field` covers classic, so `bmo_full` is left alone (11 call sites, byte-identical rows depend on it).

## saveload-whole-diff-r2s1-n1

- Tier: save/load v0 (whole-diff review round 2, Nit)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/whole-diff-saveload-r2-s1.md (N-1)
- Owed: two hard links to one save file still give two names and two locks (file.rs open/lock), so two windows can each autosave their own name and the first rename splits the inode; nothing is lost, but a holder could think the two names are one file. Outside SL-E20's symlink scope; predates the r1 fold. Also (Brian 2026-11-09, out of scope for v0): an export with Replace to a hard link, a Windows 8.3 short name or stream name (`WORKDA~1.DAT`, `work.dat::$DATA`) of an open save file, or to the open save file after the holder deleted its `.lock`, finds no held `.lock` under that name, so SL-6 "Exports and the open file" does not refuse it and the export writes over the open file (design/agent-reports/architect-saveload-xfeature.md Q1; design/agent-reports/review-saveload-xfeature-fix.md Q-A, Q-B).

## saveload-whole-diff-r2s2-m1

- Tier: save/load v0 (whole-diff review round 2, Minor)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (M-1)
- Owed: slp1_tmp_symlink_refused (save_file.rs near L1236) asserts only `r.is_err()`, so a symlink `.tmp` giving `CreateError::Write` instead of `TmpInTheWay` passes; pin it with `matches!(r, Err(CreateError::TmpInTheWay(_)))` (the row calls `OpenFile::create`; the review wrote `SaveError`, corrected by architect-saveload-p2-stops).

## saveload-whole-diff-r2s2-m2

- Tier: save/load v0 (whole-diff review round 2, Minor)
- Status: closed (GREEN P3)
- Owning phase: save/load v0 build, P3
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (M-2)
- Owed: F5 survives: the save merge's append of records the old item lacks (file.rs:564, `merged.extend`) is untested; after the I-1 fix it is unreachable in P1 because the opened item always holds the draft record, so P3 (multi-item files) adds the row.
- Closed: GREEN P3: `slp3_save_appends_missing_records` (crates/refugium-view/tests/save_file.rs) covers the merge appending a record the old item lacks.

## saveload-whole-diff-r2s2-m3

- Tier: save/load v0 (whole-diff review round 2, Minor)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (M-3)
- Owed: D2 survives: a draft step outside 1..=6 gives T14 (draft.rs:440), but PLAN D-6 names no step range and SL-5 ("the highest step below it that can") reads the other way for step 7. Both outcomes fail closed; a file from a later build with steps 7-9 is needed to reach it. Fix: state the rule in D-6 and add `step: 7` and `step: 0` cases to slp1_draft_schema_refusals.

## saveload-whole-diff-r2s2-m4

- Tier: save/load v0 (whole-diff review round 2, Minor)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (M-4)
- Owed: when the link target is removed between press_open and the job (a race, through a link), `OpenDialog::finish` builds T10 from `self.resolved` (model.rs:448, 470), naming the target, while ruling Q2 says "T10 keeps the typed path". Fails closed.

## saveload-whole-diff-r2s2-m5

- Tier: save/load v0 (whole-diff review round 2, Minor)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (M-5)
- Owed: slp1_gui_save_off_ui_thread (mr-gui save_load_behaviour.rs:586) has a 100 ms wall-clock bound and flaked in CI (fold report); raise the bound against the 1000 ms delay knob (for example 500 ms) or assert ordering only.

## saveload-whole-diff-r2s2-n1

- Tier: save/load v0 (whole-diff review round 2, Nit)
- Status: closed (GREEN P2)
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (N-1)
- Owed: D4: the mutant that drops `mints_minted` on load (draft.rs:325, `m.mints_minted = self.mints_minted`) survives because nothing tests it; the code carries it; the effect is scroll-only.

## saveload-whole-diff-r2s2-n2

- Tier: save/load v0 (whole-diff review round 2, Nit)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/whole-diff-saveload-r2-s2.md (N-2)
- Owed: the fold report prints `gh run rerun 42619821949 --failed` without `-R bg002h/refugium-wallet`.

## saveload-whole-diff-p2-o1

- Tier: save/load v0 (whole-diff review P2, outside the diff; architect-saveload-o1-cookie-paths: Critical)
- Status: closed (GREEN P2 O-1)
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-p2.md (O-1); design/agent-reports/architect-saveload-o1-cookie-paths.md
- Owed: SL-4 check 2 reserves `last-save-path` and `scan-records*` but not `cookie-paths`, which the remembered cookie files' store (refugium-node remembered.rs `FileStore::save`) renames over in the same app-data folder, so a save file named `cookie-paths` there is accepted and later replaced without a word when a Connect remembers a cookie file. Add `cookie-paths` to check 2's names (SL-E21), to `is_reserved`, and to sl1_reserved_name_refused.

## saveload-xfeature-i1

- Tier: save/load v0 (cross-feature review, Important; Brian 2026-11-09)
- Status: closed (GREEN xfeature)
- Owning phase: save/load v0 build, P1a fold
- Source: design/agent-reports/review-saveload-cross-feature.md (I-1); design/agent-reports/architect-saveload-xfeature.md
- Owed: a save removed a regular file at `<save>.tmp` (SL-E20) and created its own, so the holder's own file of that name (a card text, a save file `w.dat.tmp` open in another window) was lost at the next autosave. A save never removes an entry at its `.tmp`; it fails with the new T17b naming the `.tmp` (SL-E22); only app-data's `last-save-path.tmp` is still removed. Rows slp1_tmp_left_over_refused, slp1_opened_tmp_file_survives_other_save, slp1_tmp_in_the_way_t17_names_it.

## saveload-xfeature-i2

- Tier: save/load v0 (cross-feature review, Important; Brian 2026-11-09)
- Status: closed (GREEN xfeature)
- Owning phase: save/load v0 build, P1c fold
- Source: design/agent-reports/review-saveload-cross-feature.md (I-2); design/agent-reports/architect-saveload-xfeature.md
- Owed: an export (Create's "Save as text file…", kit notes, Send's PSBT) with Replace wrote over the open save file, and a Close with no due save then lost the work. Every export refuses a path whose `.lock` is held by any window, before the Replace question, with the new T29 (SL-E23); the `.tmp` and `.lock` names drop a file name's trailing dots and spaces (closes the review's M-2). Rows slp1_gui_export_refuses_open_file, slp1_lock_name_drops_trailing_dots; existing send_screen_builds_and_saves.

## saveload-xfeature-m1

- Tier: save/load v0 (cross-feature review, Minor)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/review-saveload-cross-feature.md (M-1); design/agent-reports/architect-saveload-xfeature.md
- Owed: two mr-gui processes whose first saves or opens fall within the same few ms share app-data's `last-save-path.tmp`; one's write removes the other's in-flight `.tmp`, so `last-save-path` ends removed or stale (never a wrong file written: SL-8 only fills the Open dialog's field). Conditions: two windows; their first saves within milliseconds. Fix direction: a per-process `.tmp` name for last.rs.

## saveload-xfeature-m3

- Tier: save/load v0 (cross-feature review, Minor)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/review-saveload-cross-feature.md (M-3); design/agent-reports/architect-saveload-xfeature.md
- Owed: Open's lock probe creates an empty `<name>.lock` beside any path typed into Open that is not a save file (another feature's file, another app's folder; `<dir>/../.lock` for a `..`-ending path, e.g. `~/.bitcoin/.lock`). Open then fails closed with T13; nothing existing changes (the lock opens without truncating). Conditions: a non-save path typed into Open; its folder writable (for the Core case, a `..`-ending path into a datadir). Fix direction: check the 4,194,336-byte size before taking the lock.

## saveload-xfeature-m4

- Tier: save/load v0 (cross-feature review, Minor)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/review-saveload-cross-feature.md (M-4); design/agent-reports/architect-saveload-xfeature.md
- Owed: Open (and, since SL-E23, an export) of app-data's `scan-records` shares `scan-records.lock` with Restore's writer, so while a scan runs Open shows T11 and an export shows T29, each untrue; otherwise Open shows T13. Fails closed. Conditions: the holder types the app-data `scan-records` path; a scan is running.

## saveload-xfeature-m5

- Tier: save/load v0 (cross-feature review, Minor; Brian 2026-11-09)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/review-saveload-cross-feature.md (M-5); design/agent-reports/architect-saveload-xfeature.md
- Owed: `OpenFile::create` re-checks that no file exists and then renames: an export (which takes no lock) landing in that gap is replaced. Conditions: two windows; the same new name typed in both; the export's click timed into one stat-to-rename gap. Fix direction: `renameat2(RENAME_NOREPLACE)` (fallback where unsupported), `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`; the spec sentence then says "against other Refugium saves".

## saveload-xfeature-m6

- Tier: save/load v0 (cross-feature review, Minor)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/review-saveload-cross-feature.md (M-6); design/agent-reports/architect-saveload-xfeature.md
- Owed: a symbolic link at an open save file's path, re-pointed to a copy while the file is open, lets a second window open the copy under its own lock; each window saves its own resolved file, and T20 fires on a changed file, so nothing is lost. Conditions: a symlinked save path; the link re-pointed while open; a second window opening it.

## saveload-xfeature-n1

- Tier: save/load v0 (cross-feature review, Nit)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/review-saveload-cross-feature.md (N-1); design/agent-reports/architect-saveload-xfeature.md
- Owed: the developer-only `--screenshot` mode (crates/mr-gui/src/screenshot.rs:74 `File::create`) truncates a same-named file in its output folder, a save file included. Developer mode only; no holder path.

## saveload-xfeature-q2

- Tier: save/load v0 (cross-feature fix, Minor; Brian 2026-11-09)
- Status: deferred-minor
- Owning phase: save/load v0 build, after P1
- Source: design/agent-reports/architect-saveload-xfeature.md (Q2); design/agent-reports/review-saveload-xfeature-fix.md
- Owed: an export to `<open save file>.tmp` asks Replace only while a save of that file runs (its `.tmp` exists); Replace then truncates the save's `.tmp` while the save's handle keeps writing, and the rename can put a damaged save file in place. Conditions: the `.tmp` name typed; Save pressed during a save; Replace pressed during a later save; Close before another save shows T20. Fix direction: `is_open_save_file` also probes the name with one trailing `.tmp` removed.

## s6-no-card-line-executor-kit

- Tier: S6 (mr-gui Create step 6)
- Status: closed (GREEN G2)
- Owning phase: S6 build
- Source: design/SPEC_w14s2_s6_kits.md §S6-12 item 7, §S6-3, S6-E7 (walk K2)
- Owed: SPEC_ui §8.3 gets, directly under the no-card line, the bullet: on Build my own, when the row whose token mr's `card: none` line names has more than one kit, the line (hint role) "The card and this heir's key plates are in <the Executor row's title>'s kit (Executor)."; texts.rs gets `NO_CARD_LINE_EXECUTOR_KIT` holding it, listed in WALK2_PR3_SPEC.

## s6-kit-save-target-key

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: the next phase that touches create_round.rs
- Source: design/agent-reports/whole-diff-s6-s1.md M-2; ruling design/agent-reports/architect-s6-wholediff-i1.md Q2
- Owed: `SaveTarget::Kit(usize)` (create_round.rs:62-66, :473) binds an open kit dialog to a card index that is resolved again at save time. No path reached today changes the kit order while a dialog is open (a stale Mint result is dropped by the generation check; every input change clears the card; mr orders kits by `--role` order), so it is Minor. Fix: `SaveTarget::Kit { token: String, role: String }`; `save_kit` finds the card by (token, role) and returns `NothingToSave` when none.

## s6-whole-diff-s1-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: W14S2 end-of-cycle
- Source: design/agent-reports/whole-diff-s6-s1.md N-1
- Owed: mod.rs:3698-3725 `kit_card` runs `step5()` (two `kits::read` passes plus the emergency-line pass) on every call; `refresh` calls it three times per card (`kit_save_text`, `kit_save_label`, `kit_saved_to`).

## s6-whole-diff-s1-n2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: W14S2 end-of-cycle
- Source: design/agent-reports/whole-diff-s6-s1.md N-2
- Owed: the installed `mr` is `0.1.0-alpha.1 (08b6ccb7)`, not the spec's Pins `93643997`; the s6 gate does not check the version. The GUI's notes come from mr-codec 93643997 (Cargo.lock); every kit's `mr verify MR1_CARD --network signet --digest <d>` still passed on 08b6ccb7 for all 15 kits of the five probe sets.

## s6-whole-diff-s2-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: W14S2 end-of-cycle
- Source: design/agent-reports/whole-diff-s6-s2.md M1
- Owed: the test `s6_kit_page_on_screen` leg (e) comment and spec row (e) say "ignores clicks", but its accessible-action clicks never exercise the Rust guard; the I1 leg (`invoke_open_kit_save`) of the same fold does.

## s6-whole-diff-s2-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: W14S2 end-of-cycle
- Source: design/agent-reports/whole-diff-s6-s2.md N1
- Owed: `s6_kit_page_on_screen` uses `cards.len() as i32`; a harmless cast.

## w14s4-bi-1

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN A2/A3, mr 32dab049)
- Owning phase: W-14 stage 4, mr step 1 (Part A)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: mr: the move and the two new functions of S4-1 into mr_codec::app::root; test w14s4_app_root_texts_public RED (E0432) then GREEN; its TRACE row in mr TRACE_mr_v0_1.md; the whole mr suite and this spec's gate rows A-1 to A-7, A-H pass on the PR's mr (gate rerun with MR_BUILD_REV). Closed by Part A's GREEN commit.

## w14s4-bi-2

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN A2/A3, mr 32dab049)
- Owning phase: W-14 stage 4, mr step 1 (Part A)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: mr SPEC_mr_codec_api.md inventory line L134 gains the moved and new app/root.rs items (S4-20 item 2 text). Closed by Part A's GREEN commit.

## w14s4-bi-3

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN A2/A3, mr 32dab049)
- Owning phase: W-14 stage 4, mr step 1 (Part A)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: mr FOLLOWUPS mr-gui-m0-library-api M0d takes erratum S4-E5 (MD13 (c) sentence; feature gating, marker and compile-fail test void). Closed by the commit that applies it. Closed by mnemonic-refugium `84ef86a0b` (the M0d line now reads "void as written"; no feature, marker or compile-fail test), on branch `claude/project-thread-k5qgvp`, draft PR 254.

## w14s4-bi-4

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN A2/A3, mr 32dab049)
- Owning phase: W-14 stage 4, mr step 1 (Part A)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: mr FOLLOWUPS gains w14s4-note-errata pointing at S4-E1 to S4-E4 and S4-E9 (the W-14 note is frozen; the spec holds their text). Closed by the commit that adds it.

## w14s4-bi-5

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B0)
- Owning phase: W-14 stage 4, mr-gui (Part B)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: Wallet Cargo.toml mr-codec rev 93643997 -> Part A's merge, Cargo.lock, comment S4-E6; the [patch] miniscript rev equals mr's at that commit. Closed by Part B's GREEN commit.

## w14s4-bi-6

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B6)
- Owning phase: W-14 stage 4, mr-gui (Part B)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: Errata S4-E7 in IMPLEMENTATION_PLAN_mr_gui_v1.md (M0d heading and erratum paragraph, A0d, L1423, L1430, L1438, L2331). Closed by the commit that applies them.

## w14s4-bi-7

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B6)
- Owning phase: W-14 stage 4, mr-gui (Part B)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: Erratum S4-E8 in SPEC_ui_refugium_wallet.md section 10.3 (the Sitting build's files). Closed by the commit that applies it.

## w14s4-bi-8

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B7 e2d89ee)
- Owning phase: W-14 stage 4, mr-gui (Part B)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: mr-gui sitting feature, build.rs, the start, S3, the words view, the file layer and the new tests of S4-4 to S4-17, each RED then GREEN. Closed by Part B's GREEN commit.

## w14s4-bi-9

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B1)
- Owning phase: W-14 stage 4, mr-gui (Part B)
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: scripts/sitting-feature-check.sh with --self-test (cargo error fails it; control uses -i, not -p), its catalog row, the policy job running both, the Linux job's --features sitting nextest and clippy (the .github edit inside the reviewed Part B PR). Closed by Part B's GREEN commit.

## w14s4-bi-10

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (the plan-gate commit: scripts/plan-w14s4-gate.sh runs cargo doc with RUSTDOCFLAGS -D warnings, per-crate ratchet for rw; the four older mr gates are filed in mr as plan-gate-cargo-doc-warnings)
- Owning phase: W-14 stage 4, before the stage-4 plan gate
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: plan-gate-cargo-doc-warnings: the plan gate scripts run cargo doc with RUSTDOCFLAGS="-D warnings"; the stage-4 plan's gate (copied from plan-w14s3-gate.sh) carries it (architect Q1 item 3). Closed by the commit that fixes it, before the stage-4 plan gate runs.

## w14s4-bi-11

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (design/PLAN_w14s4.md row index: one row per S4-17 test, gate static green)
- Owning phase: W-14 stage 4 plan
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: The stage-4 plan names a TRACE row per new test of S4-17. Closed by the plan's GREEN gate.

## w14s4-bi-12

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: w14-stage4
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: WORDING_REVIEW: the PROVISIONAL gui blocks S4-T1, T8, T9, T17 to T20, T25 to T32 go to mr WORDING_REVIEW.md at landing.

## w14s4-bi-13

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: w14-stage4
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: Architect report inaccuracies, measured by the spec gate: T7 runs without a tty (row R-12); mr fj1_base/fj2_base runs.json hold no mr root run; the Q3 grep pipeline passes when cargo fails (S4-16 closes it; also cargo tree -p with an unknown package exits 0).

## w14s4-m-cli-in-gui

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: w14-stage4
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: GUI texts reused verbatim from mr (S4-T5 NONE_WARNING, S4-T14 fingerprint line, S4-T24 destroy line) name CLI flags and commands (`--letters none`, `mr child`, `mr --help`) inside a GUI; architect Q2 (d) rules verbatim reuse. Wording review may want GUI forms later.

## w14s4-m-slint-secrets

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: w14-stage4
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: Slint string copies of the draws, passphrase and words (SharedString) are not zeroizable; the file-layer hardening item covers the files, not these UI copies.

## w14s4-m-catalog-row

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (done: coordinator scripts/catalog/refugium-wallet.tsv has the w14s4-spec-gate row)
- Owning phase: w14-stage4
- Source: design/SPEC_w14s4_root.md S4-20
- Owed: scripts/w14s4-spec-gate.sh needs its row in the coordinator's scripts/catalog/refugium-wallet.tsv (another repo; the coordinator adds it).

## w14s4-r1-m2-gui-io-methods

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md M-2
- Owed: S4-8 names two of mr-codec `Io`'s seven required methods (mr crates/mr-codec/src/app/io.rs L11-L30). The build either gives the other five trivial bodies (a refusing `Failure` where the method returns a `Result`, `false` for `stdout_is_terminal`; none is called by `ask_root_passphrase`) or uses `mr_codec::app::io::ScriptedIo::new("<first>\n<second>\n")` and its `stderr()`, and says which in the plan.

## w14s4-r1-m3-core-wait

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md M-3
- Owed: S4-12 Removal "waits for any running core to return": `worker::spawn_blocking` returns no handle (crates/mr-gui/src/worker.rs L25-L41). The plan names the mechanism (a running-core count the done path lowers, or a variant returning the `JoinHandle`).

## w14s4-r1-m5-source-kept

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md M-5
- Owed: S4-11 keeps "what the holder typed in every field" but does not say the picked source is kept after a letters edit; row G-15 ("after Next three times") assumes it is. The build keeps the picked source; the next spec fold adds "and the picked source".

## w14s4-r1-m6-sitting-core-dumps

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build (with the note's file-layer hardening item)
- Source: design/agent-reports/review-w14s4-spec-r1.md M-6
- Owed: the Sitting UI child runs with core dumps on while it holds the draws, passphrase and words (crates/mr-gui/src/child.rs L155 `TODO(plan A5)`), and a killed run leaves `in/root-1.draws` and `in/root-1.passphrase` on the RAM disk until the next start. File with the file-layer hardening item.

## w14s4-r1-n1-red-row-use

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md N-1
- Owed: S4-3's RED row "error E0432 (unresolved imports)" holds only if the test imports the items with `use`; inline paths give E0425. The test imports them with `use`.

## w14s4-r1-n2-prompt-args

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md N-2
- Owed: S4-8 `ask_root_passphrase(io, 1, …, …)` leaves the two prompt arguments unnamed; the build passes S4-X3's two lines (the GUI `Io` ignores them).

## w14s4-r2-m1-sitting-start-rows

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B3)
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r2.md M-1
- Owed: S4-17 has no row for the dev/inode mismatch (path replaced between lock and check fails the place), removal when `run_ui_child` returns, or the launcher waiting for a killed child; `w14s4_sitting_dir_start` and `w14s4_root_files_layout` stop short. The stage 4 plan adds RED rows for all three, with the seams they need.

## w14s4-r2-m2-unreadable-file-delete

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r2.md M-2
- Owed: S4-7 "A file the core cannot read" does not say whether `in/root-1.draws` is deleted (L267 says so for refusals), and S4-8 leaves `in/root-1.passphrase` unsaid. The stage 4 plan states both (recommended: deleted, as on any refusal).

## w14s4-r2-m3-race-loser-text

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r2.md M-3
- Owed: In a double-launch race the loser gets a place failure (S4-T31, or a fallthrough to the second place so two apps run in different places) rather than S4-T32. Rare; no data risk after r2 I-1. Decide in the plan whether a second place is tried when the first failed only because another live app holds it.

## w14s4-r2-n1-removal-wording

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r2.md N-1
- Owed: S4-12 **Removal** says "exits normally (window closed, or quit)" while the start paragraph says removal on any `run_ui_child` return (including START_FAILED). Align the wording.

## w14s4-r3-i1-write-failure-drop

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (GREEN B2)
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r3.md I-1 (folded as exact text)
- Owed: RED row in the stage 4 plan, added to w14s4_root_files_layout or w14s4_s3_change_drops_results: a letters Next re-press with an unwritable file deletes the later parts' files and shows no result; and a damaged `in/root-1.letters` gives S4-T27's form with "not a list of letters", never mask 0. Closed by its GREEN commit.

## w14s4-r3-m1-io-impl

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r3.md M-1
- Owed: S4-8's mr-gui `Io`: the other required methods return `Failure::fail` / false / no-op, or use `ScriptedIo`; the plan says which (see also w14s4-r1-m2-gui-io-methods).

## w14s4-r3-m2-stale-core-write

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r3.md M-2
- Owed: A core checks its generation before writing `out/root-1.words`, and the part's Next stays disabled until a dropped core has returned; the plan states both.

## w14s4-r3-m3-slint-paste

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r3.md M-3
- Owed: S4-8's claim that Slint 1.18.1 single-line input turns a pasted line break into a space is unverified: the plan adds a build test (paste "a\nb", expect "a b") or the claim is dropped.

## preset-wd-m1-360-slack

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s1.md M1
- Owed: The four Preset role checkboxes fit the 360 px card with 0 px slack (Executor right edge 324.0 = inner edge) and no leg checks it since G7 dropped the 360 px leg; add a within-card-padding assertion at 360 px for the Preset row's four boxes (crates/mr-gui/tests/create_round_behaviour.rs create_step2_rows_on_screen).

## preset-wd-m2-guard-assert

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s1.md M2; design/agent-reports/whole-diff-preset-s2.md M-2
- Owed: crates/mr-gui/tests/create_round_behaviour.rs:3108 `if b.invoke_open_step(2) && sc.made_jobs().is_empty()`: the disabled-M click leg is skipped silently when the guard is false; make the guard an assertion.

## preset-wd-m3-pm08-title

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s1.md M3
- Owed: crates/refugium-view/tests/create_round.rs:6366-6388 (pm_kit_titles_and_notes PM-08 legs): assert Bob's card title ("Bob's kit (Executor)", then "Bob's kit") beside Carol's no-card line, so the line names a title a card has.

## preset-wd-s2m1-hints-sync

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s2.md M-1
- Owed: crates/mr-gui/src/create_round.rs sync `w.hints = keep(&o.hints, &w.hints)` and `if o.role == w.role`: deleting or forcing either leaves all gui tests green; likely equivalent (hints are non-focusable Muted text); decide test or simplification.

## preset-wd-s2m3-dead-write

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s2.md M-3
- Owed: crates/refugium-view/src/create/mod.rs:883 dead write `numbers[Cosigner] = 0` and :2194 `r.id != except` (equivalent mutants); remove or justify.

## preset-wd-s2m4-cursor-pin

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s2.md M-4
- Owed: create_round_behaviour.rs ~3150 checks the not-allowed cursor by reading create.slint for a string (backend limitation); a reformat of that line fails it falsely. Replace when the backend exposes the cursor.

## preset-wd-s2n2-coverage-content

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s2.md N-2
- Owed: The coverage TSV maps spec rows to tests by name only; the plan gate checks existence, not that a mapped test asserts the row's content. Consider a content check.

## preset-wd-s1n1-creator-wording

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s1.md N1 (wording)
- Owed: crates/refugium-view/src/create/mod.rs:2641, 2267: on an unnamed Creator row item 5 reads "Creator is the Creator, who holds no other role: ..." and PT-2 "Seed B is already in Creator's kit (Creator)". Wording item: also owed to mnemonic-refugium design/WORDING_REVIEW.md Part B (master list) at its next batch.

## preset-wd-s2n1-mint-wording

- Tier: Preset multi-role (whole-diff review)
- Status: deferred-minor
- Owning phase: Preset follow-up (next phase touching create_round)
- Source: design/agent-reports/whole-diff-preset-s2.md N-1 (wording)
- Owed: create_menu.rs A4 row expects "About less than 1 hour after Mint." (reads awkwardly; pre-existing phrase builder). Wording item: also owed to mnemonic-refugium design/WORDING_REVIEW.md Part B (master list) at its next batch.
## menu-records-recompute-standing-script

- Tier: tooling
- Status: deferred-minor
- Owning phase: next tooling PR
- Source: design/agent-reports/architect-script-audit-2026-11-08.md (coordinator repo), Reasons "7."
- Owed: Move the recompute of the 105 menu_records test records (part 4 of scripts/plan-w14s2-s4-gate.sh, cited by crates/refugium-view/tests/support/menu_records.rs:4-5) into a standing script (size S), so plan-w14s2-s4-gate.sh can be deleted later.

## audit-wallet-m1

- Tier: tooling
- Status: deferred-minor
- Owning phase: next tooling PR
- Source: design/agent-reports/review-audit-wallet.md M-1
- Owed: fix as the finding states it: scripts/plan-saveload-gate.sh (P1d line): the failure message no longer names the failing gate. Old: one `bad` per gate. New: one line "spec gates fail (...; spec-gates.txt)". Add `; tail -3 "$out/spec-gates.txt"` to the bad branch (the summary line names the gates).

## audit-wallet-n1

- Tier: tooling
- Status: deferred-minor
- Owning phase: next tooling PR
- Source: design/agent-reports/review-audit-wallet.md N-1
- Owed: fix as the finding states it: crates/mr-gui/tests/round_screens.rs:4930 comment cites deleted `scripts/plan-d23-timers.py`; design/IMPLEMENTATION_PLAN_mr_gui_v1.md:3085-3252,3885,3956 still instruct running the deleted tools (historic plan, left as is).

## audit-wallet-fold-m1

- Tier: tooling
- Status: deferred-minor
- Owning phase: next tooling PR
- Source: design/agent-reports/review-audit-wallet-fold.md M-1
- Owed: scripts/README.md:21 usage cell still reads `bash scripts/spec-gates.sh`, which now exits 2; it should read `FOLLOWUPS_FILE=<the follow-ups file> bash scripts/spec-gates.sh`.

## w14s4-rw-doc-baseline

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: a docs-cleanup stage
- Source: design/PLAN_w14s4.md (measured at rw a7fbb7e)
- Owed: rw's `cargo doc --no-deps` with `RUSTDOCFLAGS="-D warnings"` fails at base: refugium-view 66 errors, mr-gui 2, refugium-node 2. The stage-4 plan gate ratchets the counts (no crate may rise; a crate rustdoc did not document fails); stage 4's B1 fixes mr-gui's two (base 0, documented with `--features sitting`); the refugium-view and refugium-node cleanup is owed to a later stage. mr's four older plan gates' `-D warnings` doc step (mr FOLLOWUPS `plan-gate-cargo-doc-warnings`) is fixed in stage 4's A3 (architect-w14s4-plan-stops.md).

## w14s4-p3-pasted-cr

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: the next W-14 stage 4 spec fold
- Source: design/agent-reports/architect-w14s4-plan-stops.md (P3)
- Owed: Slint 1.18.1 replaces only LF with a space when text is pasted into a single-line field (i-slint-core `items/text.rs` L1962-L1963); a CR is kept, so a CRLF clipboard puts an invisible CR into the passphrase, and both fields match. Product point, not decided: refuse a CR in the passphrase, turn it into a space, or keep it as S4-8 says ("exactly what the field holds").

## w14s4-plan-r1-m1

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (M-1)
- Owed: M-1 [fold 1c2860b] PLAN L376: ITEM 10 still says "the four mr scripts are owed a fix, see the report", but the fold's DISP bi-10 makes A3 fix them. Point ITEM 10 at A3.

## w14s4-plan-r1-m2

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (M-2)
- Owed: M-2 [author] FOLLOWUPS `w14s4-m-catalog-row` still reads deferred-minor, though DISP says it was applied and coordinator commit 6e412ce4 closed it.

## w14s4-plan-r1-m3

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (M-3)
- Owed: M-3 [author] The build mode's pin check accepts any rev that contains 08b6ccb7, not 08b6ccb7 itself. The compile then fails closed, so this is not a wrong PASS.

## w14s4-plan-r1-m4

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (M-4)
- Owed: M-4 [author] green's `1 test run: 1 passed` grep alternation is loose. part4's per-name counts mitigate it.

## w14s4-plan-r1-m5

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (M-5)
- Owed: M-5 [author] The generation counter (G-15, late results dropped) is read on the worker side, but the plan does not say how it is shared across threads (it needs an `AtomicU64` or a copy taken on the UI thread).

## w14s4-plan-r1-m6

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (M-6)
- Owed: M-6 [author] B1's "first commit" fixes the 2 mr-gui doc errors, so its order against B1's RED commit is ambiguous. Say "before the RED commit" or "in the GREEN commit".

## w14s4-plan-r1-n2

- Tier: W-14 stage 4 plan review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r1.md (N-2)
- Owed: N-2 [author] PLAN L225-226 quotes cargo's unknown-feature error with backquotes. cargo 1.92.0 prints `error: the package 'mr-gui' does not contain this feature: sitting` (single quotes).

## w14s4-plan-r2-m1

- Tier: W-14 stage 4 plan review r2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r2.md (M-1)
- Owed: M-1 [author, touched by fold] PLAN L377 "B6 ... sets each FOLLOWUPS closing status below" contradicts the folded L441-444 ("Each B-step's GREEN sets ... on its entries"; bi-1..-4 by B0; bi-10/-11 by the plan gate). Reword L377 to "B6 sets bi-6 and bi-7".

## w14s4-plan-r2-m2

- Tier: W-14 stage 4 plan review r2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r2.md (M-2)
- Owed: M-2 [author] gate `red()` L: `each_filter | grep -q ...` under `set -o pipefail` can take SIGPIPE (status 141) and print the false "no FILTER line" FAIL if the producer wrote after grep exited; output is one small write so I could not trigger it (all groups ran); fails closed. Use `each_filter | grep '^FILTER ' >/dev/null`... 

## w14s4-plan-r2-n1

- Tier: W-14 stage 4 plan review r2 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r2.md (N-1)
- Owed: N-1 [fold e3560f2] PLAN L469-470 "each `texts.rs` const" line break leaves `named above equals its spec block` unindented at column 0 in the list item (renders fine in markdown).

## w14s4-plan-r3-m1

- Tier: W-14 stage 4 plan review r3 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r3.md (M-1)
- Owed: M-1 [author] plan L93-125/L248-253: `sitting_root.rs` and `sitting_screen.rs` (and the `sitting` fn of `sitting_build.rs`) are not told to carry `#![cfg(feature = "sitting")]` (or `required-features`); the featureless `rw-nextest` step (`--workspace --all-targets`) then fails to compile them (module cfg'd out). Mechanical fix, found at the first workspace build.

## w14s4-plan-r3-m2

- Tier: W-14 stage 4 plan review r3 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r3.md (M-2)
- Owed: M-2 [author] plan B0 (L293-296): the `Cargo.lock` refresh command is not printed while every command is `--locked`; the implementer must run one unlocked cargo command (`cargo update -p mr-codec`) unprompted.

## w14s4-plan-r3-m3

- Tier: W-14 stage 4 plan review r3 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r3.md (M-3)
- Owed: M-3 [author] plan Gates (L456-464): only the `static` command line is printed; `partA`/`green` need `MR` = the Part A binary and `MR_BUILD_REV` exported (8 hex digits, as `mr --version` prints; part2 of `green` reads it too). Fails closed if wrong.

## w14s4-plan-r3-m4

- Tier: W-14 stage 4 plan review r3 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r3.md (M-4)
- Owed: M-4 [author] gate L118-120/L130: `each_filter` hides checker errors (`2>/dev/null`); `build` mode run alone with an unreadable PLAN prints no FILTER line and can report PASS (zero filters checked). `green` is safe (part1 fails first).

## w14s4-plan-r3-n1

- Tier: W-14 stage 4 plan review r3 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: W-14 s4 build
- Source: design/agent-reports/review-w14s4-plan-r3.md (N-1)
- Owed: N-1 [author] plan protocol 6 (L85): "tempfile-style directory" under `target/` could be read as adding the `tempfile` crate (not an mr-gui dev-dependency; `--locked` then fails); B2 names `env!("CARGO_TARGET_TMPDIR")`, say B3 uses it too.

## w14s4-plan-r3-i1-code-docs

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: owed-to-build
- Status: closed (GREEN B7 e2d89ee)
- Source: design/agent-reports/review-w14s4-plan-r3.md I-1 (folded as exact text, f9f11ee)
- Owed: the gate script no longer names the follow-ups docs file; the build's `green` run of `scripts/plan-w14s4-gate.sh` shows its `rw-code-docs` step PASS (`bash ci/code-docs-check.sh` -> "code-docs check: ok") on the Part B head, and the policy job is green there. Closed by its GREEN commit.

## w14s4-partB-wd-s1-m1

- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s1.md (M1)
- Owed: M1 screen.rs:384-392 (draws done, `Err` arm) and screen.rs:476 (root done, `Refused` arm): a second Next with no edit after a part was accepted, followed by a core refusal, leaves the earlier acceptance shown. See design/agent-reports/whole-diff-w14s4-partB-s1.md M1.

## w14s4-partB-wd-s1-m2

- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s1.md (M2)
- Owed: M2 screen.rs:235/194 vs :372/:455: letters Next and draws Next stay enabled while a *later* part's core runs (only "that part's Next" is disabled, as S4-4 says). See design/agent-reports/whole-diff-w14s4-partB-s1.md M2.

## w14s4-partB-wd-s1-m3

- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s1.md (M3)
- Owed: M3 dir.rs:107-118 and files.rs:68-75 print T31, T32, T25 and T27 from `format!` literals. See design/agent-reports/whole-diff-w14s4-partB-s1.md M3.

## w14s4-partB-wd-s1-n1

- Tier: W-14 s4 Part B whole-diff (Nit, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s1.md (N1)
- Owed: N1 screen.rs:397-403/482-488: a worker spawn failure only goes to `diag!`; the holder sees Next re-enabled and no line. See design/agent-reports/whole-diff-w14s4-partB-s1.md N1.

## w14s4-partB-wd-s1-n2

- Tier: W-14 s4 Part B whole-diff (Nit, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s1.md (N2)
- Owed: N2 SPEC S4-4 says sitting.slint's "first line is `export * from "app.slint";`", but it is line 5, after four `import` lines (ui/sitting.slint:1-5). See design/agent-reports/whole-diff-w14s4-partB-s1.md N2.

## w14s4-partB-wd-s2-m1

- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s2.md (M1)
- Owed: M1 `CoreGuard::drop` (count never lowered) and `CoreCount::wait_idle` (`while *n > 0` -> `>= 0`) hang `w14s4_core_wait_on_exit` (unbounded `remover.join()` / `cores.wait_idle()`); with no nextest `slow-timeout`/`terminate-after` and no `timeout-minutes` in `.github/workflows/ci.yml`, a regression stalls CI for the runner default (6 h) rather than failing. See design/agent-reports/whole-diff-w14s4-partB-s2.md M1.

## w14s4-partB-wd-s2-m2

- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s2.md (M2)
- Owed: M2 `root.rs` `passphrase_next` mismatch arm `delete_from(dir, Part::Passphrase)` -> `Part::Words`: SURVIVES. See design/agent-reports/whole-diff-w14s4-partB-s2.md M2.

## w14s4-partB-wd-s2-m3

- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s2.md (M3)
- Owed: M3 `root_core`'s `files::delete_from(dir, Part::Words)` on a words write failure cannot be observed with a directory in place (`remove_file` on a directory fails silently), nor a read-only `out/` (delete also fails). See design/agent-reports/whole-diff-w14s4-partB-s2.md M3.

## w14s4-partB-wd-s2-n1

- Tier: W-14 s4 Part B whole-diff (Nit, unfixed) [secret-handling: never gates]
- Status: closed (moot: Sitting build removed by W2 phase D (B5))
- Owning phase: W-14 s4 (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-w14s4-partB-s2.md (N1)
- Owed: N1 groups seven Nits: equivalent or redundant mutation survivors, listed one per line, and one secret-handling item (words not cleared on Back). See design/agent-reports/whole-diff-w14s4-partB-s2.md N1.

## saveload-whole-diff-p2-m1
- Tier: save/load v0 whole-diff P2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: save/load v0 build (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-saveload-p2.md (M-1)
- Owed: M-1 sl2_last_file (tests/save_file.rs:3773-3786) does not pin two settled fall-backs of PLAN L359: a folder at the last file's path, and a non-UTF-8 settings file (mutants e1, e9 in last.rs `read` survive). Fails closed (Open refuses T18/T20).

## saveload-whole-diff-p2-n1
- Tier: save/load v0 whole-diff P2 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: save/load v0 build (ownerless; batch at end)
- Source: design/agent-reports/whole-diff-saveload-p2.md (N-1)
- Owed: N-1 last.rs:23 `last::read` reads the whole settings file on the UI thread in `OpenDialog::new`; a FIFO or huge file at `<app-data>/last-save-path` stalls "Open saved work". Possible fix: read only a regular file, bounded prefix.

## saveload-hidden-tiers-v1
- Tier: product (save-file hidden tiers)
- Status: open (v1.0 MUST-HAVE; Brian 2026-11-10)
- Owning phase: A5c (hidden save-file tiers; architect-hidden-tiers-placement 2026-11-10): Depends A5a (landed 4fadb2f6), A5b, Brian (journey walk first, then spec); before R1, whose Depends gains A5c. Walk and spec may overlap W-14 5a/5b (no create/* or D-6 edit); the build waits for A5b.
- Walk questions: 9 (with recommendations), coordinator agent-reports/architect-hidden-tiers-placement.md Q2; the A5c walk with Brian works from them.
- Source: Brian 2026-11-10, answering whether hidden tiers are v1.0 or later: "V1.0 must/have unless we decide later to defer it to a later version. I want to be forced to think about this again."
- Owed: hidden tiers for save files: a second, deniable password that opens one of the 48 hidden slots the v0 format already reserves (design/SPEC_gui_save_load_v0.md "What v0 does not do": no hidden tiers, no second password; layout, derived slot index and record home tiers already in place). v1.0 does not ship without this. Only Brian's explicit decision defers it to a later version; never close or defer it by scope trimming or by default.

## saveload-wrap-trial-seam
- Tier: save/load v0 test seam (Important)
- Status: closed by e3d944e (one wrap_trial for both trials) and the rw#103 whole-diff I1 fold (count after the open, so a skipped open is seen); residual (a plant opening the wrong slot passes) is optional for A5c
- Owning phase: closed (was A5c)
- Source: coordinator agent-reports/architect-hidden-tiers-placement.md Q3 (a)
- Owed: `saveload-wrap-trial-seam`: sl1_open_constant_work counts trial() markers, not wrap openings (file.rs:323-326, 514-526); deleting the derived-slot open passes all 153 save_file tests. Fix: one wrap_trial helper that counts and opens, used for both trials; RED = that plant.

## plan-a5-split-dependents
- Tier: plan erratum (IMPLEMENTATION_PLAN_mr_gui_v1.md)
- Status: open
- Owning phase: A5b (apply when A5b is scheduled; the architect confirms the two readings below)
- Source: coordinator check 2026-11-10 of design/SPEC_gui_save_load_v0.md SL-E3/SL-E4, which split plan A5 into A5a and A5b but rewrote only A5's own paragraph (L1598) and its dependency row (L4541-L4542).
- Owed: references to plain "A5" still stand at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main L1588 and L1592 (A4's pending-broadcast record "into the encrypted profile file (A5)"; "Depends: M0b, A1, A5"), L2816, L2824-L2826 (U1's "zeroizing buffer from A5", "Depends: G, A5, A8, M0f, A1", "typed secret text lives in A5's locked arena"), the dependency rows L4540 "| A4 | M0b, A1, A5 |" and L4560 "| U1 | G, A5, A8, M0f, A1 |", and the review-trace rows L4803 and L4907. Readings from the step texts: A4 needs A5a (the container; the record is a txid, not a secret); U1 needs A5b (the locked arena and zeroizing buffer). So U1's Done-when cannot pass until A5b exists, though A5b is described as "due when a secret first enters the file". Rewrite each reference to A5a or A5b, and order A5b no later than U1's close.

## saveload-xfeature-wd-m1
- Tier: save/load rw#97 xfeature whole-diff (Minor, unfixed)
- Status: deferred-minor
- Owning phase: save/load v0 build (ownerless; batch at end)
- Source: design/agent-reports/review-saveload-xfeature-wholediff.md (M-1)
- Owed: `is_open_save_file` (file.rs:283) probes by taking the real lock for an instant; another window's Open of the same file in that instant sees T11 spuriously. Fails closed (user retries).

## saveload-xfeature-wd-m2
- Tier: save/load rw#97 xfeature whole-diff (Minor, unfixed)
- Status: deferred-minor
- Owning phase: save/load v0 build (ownerless; batch at end)
- Source: design/agent-reports/review-saveload-xfeature-wholediff.md (M-2)
- Owed: on Linux `w.dat` and `w.dat.` share one `.lock`/`.tmp` (file.rs `with_suffix`): opening both gives a false T11; exporting to `w.dat.` while `w.dat` is open gives T29. Fails closed; spec ties trimming to Windows semantics (SL-E23).

## saveload-xfeature-wd-n1
- Tier: save/load rw#97 xfeature whole-diff (Nit, unfixed)
- Status: deferred-minor
- Owning phase: save/load v0 build (ownerless; batch at end)
- Source: design/agent-reports/review-saveload-xfeature-wholediff.md (N-1)
- Owed: no row for the kit-notes export target or Send's Replace press (both pass the guarded save fns create_round.rs:718, balance_round.rs:363); a one-line assertion would pin it.

## ci-speed-review-m1
- Tier: rw#96 CI speed-up whole-diff (Minor)
- Status: closed: fixed by this commit (fix/ci-windows-clippy-component)
- Owning phase: rw#96 (landed 2a1dc719)
- Source: design/agent-reports/review-ci-speed.md (Minor)
- Owed: ci.yml:315 windows job installed `--component clippy`, unused since rw#96 moved windows-gnu clippy to the linux job (ci.yml:253). Removed.

## ci-speed-review-n1
- Tier: rw#96 CI speed-up whole-diff (Nit)
- Status: closed: no change (reviewer: "already adequately stated")
- Owning phase: rw#96 (landed 2a1dc719)
- Source: design/agent-reports/review-ci-speed.md (Nit)
- Owed: comments at ci.yml:340 and the header could say native-host clippy is gone deliberately; ci.yml:340 already says so.

## saveload-whole-diff-p3-s1-m2
- Tier: save/load P3 whole-diff s1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s1.md (M-2)
- Owed: M-2 file.rs:161-166 `SystemClock::utc_offset_secs` calls `chrono::Local.timestamp_opt`; chrono 0.4.45 panics ("No such local time", chrono offset/local/mod.rs:193) when TZ or /etc/localtime names a TZif file with a UT offset of 24 h or more. Filed, not fixed. Fails by panic, not by a wrong address; needs an unusual TZ file.
- P4 sweep: stays open: chrono panics only for a TZ file with a UT offset of 24 h or more; no test can set one up here and the fix belongs in a clock wrapper.

## saveload-whole-diff-p3-s1-n1
- Tier: save/load P3 whole-diff s1 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s1.md (N-1)
- Owed: N-1 items.rs:42 `local_date` takes `[..10]` of a `%Y-%m-%d` string; a started time past year 9999 gives "+11476-08-" (probe `probe_s1_tz`). Only a clock set beyond 9999 reaches it.
- P4 sweep: stays open: only a clock set past year 9999 reaches it.

## saveload-whole-diff-p3-s1-n2
- Tier: save/load P3 whole-diff s1 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s1.md (N-2)
- Owed: N-2 model.rs:729-731: the T20 a Delete left on the start screen (`list_message`) is not cleared when "Open saved work" opens the Open dialog (no file branch), so it stays beneath the dialog and after a Cancel (read, not probed).
- P4 sweep: stays open: read, not probed; needs a failed-Delete fixture and its own test.

## saveload-whole-diff-p3-s1-n3
- Tier: save/load P3 whole-diff s1 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s1.md (N-3)
- Owed: N-3 With the I-3 guard, a Delete pressed while another Delete runs does nothing and says nothing; the Delete buttons could be drawn disabled while `running` (no product text needed).
- P4 sweep: stays open: UI polish: the I-3 guard already makes the second Delete a no-op; a disabled draw needs a new bridge property and a GUI row.

## saveload-whole-diff-p3-s1-n4
- Tier: save/load P3 whole-diff s1 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s1.md (N-4)
- Owed: N-4 model.rs:729-742 `press_open` with a file open, no item, no input, while a save job holds the file (`self.file` is None): no list, no refusal, nothing shown (read, not probed; needs a job running at the press).
- P4 sweep: stays open: read, not probed; needs a save job running at the press.

## saveload-whole-diff-p3-s2-m1
- Tier: save/load P3 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (M-1)
- Owed: M-1 V5 is I-2; V7 (`close()` clearing `close_failed`) and V10 (`finish_save` clearing it) are redundant with the clears in `end_item` and `start()`: equivalent pairs, no test can see them alone. No action beyond recording.
- Closed: Recorded as an equivalent pair (V7/V10 redundant with the clears in `end_item` and `start()`); no action, as the entry said. P4 sweep, c1393fd.

## saveload-whole-diff-p3-s2-m2
- Tier: save/load P3 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (M-2)
- Owed: M-2 `slp3_unopenable_items_hidden` does not kill removal of the item-kind gate (V22): its kind-9 item holds no draft record; only `slp1_open_first_create_item` kills it. Give the kind-9 item a Create draft record so the P3 row names its own behaviour.
- Closed: c1393fd: `slp3_unopenable_items_hidden` gives its kind-9 items a Create draft record, so only the item kind hides them.

## saveload-whole-diff-p3-s2-m3
- Tier: save/load P3 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (M-3)
- Owed: M-3 V36 (`open_item` keeping `list_message`) passes in the view crate; through mr-gui it is invisible because `on_left_start` calls `leave_start`, which clears it once the list is gone. Model-level, unpinned, no user effect today.
- P4 sweep: stays open: model-level and unpinned, with no holder-visible effect.

## saveload-whole-diff-p3-s2-m4
- Tier: save/load P3 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (M-4)
- Owed: M-4 Coverage TSV: the SL-16 SL-E24a row (`PLAN_gui_save_load_v0-coverage.tsv:124`) lists `slp3_close_without_saving,sl3_t8c_with_open_item,sl3_delete_draft`; the failed-Delete-on-screen halves (row stays, text above the list, T20 on the start screen) have no mr-gui unit until `slp3_gui_failed_delete` is listed on their rows. SL-9 and SL-E24 rows need the I-5 and I-6 tests added.
- P4 sweep: stays open: the TSV rows must name tests in the plan index; adding slp3_gui_failed_delete and slp3_gui_list_row_lines to the landed P3 index fails the plan checker ("not in the index"), so it is plan-index surgery on P3.

## saveload-whole-diff-p3-s2-m5
- Tier: save/load P3 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (M-5)
- Owed: M-5 The T22 button emphasis ("Delete" amber, "Go back" default) is not reachable through the accessibility tree; G14 (emphasis swapped) survives. Pin with a Slint property read if a hook exists, else leave to the manual walk.
- P4 sweep: stays open: not reachable through the accessibility tree; left to the manual walk.

## saveload-whole-diff-p3-s2-m6
- Tier: save/load P3 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: P3 (fold on the P4+P5 branch)
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (M-6)
- Owed: M-6 Advice lens: after a failed Delete, T20 ("... Save again to save your work in a new file.") is shown on the start screen with the list closed, and T17b ("... then save again.") above the list; neither screen has a Save control, so the instruction cannot be followed literally. Fails closed (nothing written or lost); needs two unusual conditions. Spec decision: a Delete variant of T20/T17b, or a one-line note in SL-E24a.
- P4 sweep: stays open: product decision: a Delete variant of T20/T17b or a one-line note in SL-E24a (STOP item of the P4 build).
- Closed: the architect-saveload-p4p5-rulings fold: Brian 2026-11-10 "Delete wordings"; SL-E28, T17c and T20b in place of T17b and T20 after a failed Delete; row slp3_delete_failure_texts; sl3_delete_draft and slp3_gui_failed_delete read T20b.

## saveload-whole-diff-p3-s2-n1
- Tier: save/load P3 whole-diff s2 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (N-1)
- Owed: N-1 The s2 kill tests carry an `s2_` prefix; rename to the plan's `slp3_` names and add their names to the P3 RED table. Not renamed in the fold (the brief gives the tests as printed).
- P4 sweep: stays open: renaming the s2_ tests changes the landed P3 RED table and FILTER union.

## saveload-whole-diff-p3-s2-n2
- Tier: save/load P3 whole-diff s2 (Nit, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p3-s2.md (N-2)
- Owed: N-2 V32 (delete while a job runs) and V34 (T28 gate ignoring file open) are equivalent in P3: `start()` takes the file, and only `header_close` calls `close_card_question`, which the shell shows only with a file open.
- Closed: Recorded as an equivalent pair (V32/V34 equivalent in P3); no action. P4 sweep, c1393fd.

## saveload-whole-diff-p6p7-s1-m1
- Tier: save/load P6+P7 whole-diff s1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p6p7-s1.md (M1)
- Owed: M1 save_dialog.slint:127-128 runs zxcvbn twice per edit of "Password" on the UI thread (up to about 657 ms per call, a paste can pause the dialog about 1.3 s). Fails closed. Fix direction: score once per edit; consider a worker thread with a generation counter.
- P4 sweep: stays open: zxcvbn off the UI thread needs a worker thread and a generation counter; fails closed.

## saveload-whole-diff-p6p7-s1-m2
- Tier: save/load P6+P7 whole-diff s1 (Minor, unfixed)
- Status: closed
- Owning phase: P6 (fold on the P4+P5 branch)
- Source: design/agent-reports/whole-diff-saveload-p6p7-s1.md (M2); design/agent-reports/architect-saveload-p6-cloudstorage.md
- Owed: M2 macOS OneDrive folder `OneDrive-<Org>` outside `CloudStorage` matches no §SL-12 name. Brian's 2026-11-10 ruling added `CloudStorage` (SL-E27); a stand-alone `OneDrive-<Org>` piece is still an open product question for Brian.
- P4 sweep: stays open: product decision: whether a stand-alone macOS `OneDrive-<Org>` folder counts as synced (STOP item of the P4 build).
- Closed: the architect-saveload-p4p5-rulings fold: Brian 2026-11-10 "Yes, warn"; SL-E29, a piece beginning `OneDrive-` names a sync service; row slp6_onedrive_dash_folder; slp6_sync_component_list drops `OneDrive-Work` from its none list.

## saveload-whole-diff-p6p7-s1-m3
- Tier: save/load P6+P7 whole-diff s1 (Minor, unfixed; secret handling, never gates (operator ruling 2026-08-27))
- Status: deferred-minor
- Owning phase: A5b (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p6p7-s1.md (M3)
- Owed: M3 each edit of "Password" copies the text into a probe `SaveDialog.password` and zxcvbn copies it again; freed without zeroize. Addendum to `saveload-secret-hardening` (Owning phase A5b); the call path is the reproduction.
- P4 sweep: stays open: addendum to saveload-secret-hardening; the zeroize of copies belongs to the A5b password widget.

## saveload-whole-diff-p6p7-s1-n1
- Tier: save/load P6+P7 whole-diff s1 (Nit, unfixed)
- Status: closed
- Owning phase: P7 (fold on the P4+P5 branch)
- Source: design/agent-reports/whole-diff-saveload-p6p7-s1.md (N1)
- Owed: N1 zxcvbn scores only the first 100 characters, so a weak 100-character prefix with a strong tail shows T26/T27 (fails closed). §SL-13 could say "zxcvbn 3.1.1's score (its first 100 characters)".
- P4 sweep: stays open: wording decision: SL-13 would say "zxcvbn 3.1.1's score (its first 100 characters)" (STOP item of the P4 build).
- Closed: the architect-saveload-p4p5-rulings fold: Brian 2026-11-10 "Document it"; SL-E30, SL-13 says "zxcvbn 3.1.1's score (its first 100 characters)", behaviour unchanged; row slp7_zxcvbn_first_100.

## saveload-whole-diff-p6p7-s1-n2
- Tier: save/load P6+P7 whole-diff s1 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p6p7-s1.md (N2)
- Owed: N2 scripts/deny.sh runs `check advisories bans sources` without `licenses`. Pre-existing, outside the diff; the new crates are MIT or MIT/Apache-2.0.
- P4 sweep: stays open: scripts/deny.sh predates the diff; adding `licenses` may fail on existing crates and is repository-wide.

## saveload-whole-diff-p6p7-s2-m1
- Tier: save/load P6+P7 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p6p7-s2.md (M-1)
- Owed: M-1 the T25 component is only ever `Dropbox` at dialog and GUI level; a planted hard-coded Dropbox sentence passes both P6 view rows and `slp6_gui_t25_on_screen`. Fix: an `OneDrive - Work` dialog assertion and a long `OneDrive - ...` folder in the GUI row (patch in the report).
- Closed: c20392a (the reviewer patch, folded earlier): the P6 view row asserts `OneDrive - Work` and the GUI row types a long `OneDrive - ...` folder. Verified in the tree by the P4 sweep.

## saveload-whole-diff-p6p7-s2-m2
- Tier: save/load P6+P7 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p6p7-s2.md (M-2)
- Owed: M-2 `wrap: word-wrap;` on the synced-line is untested; a long folder name runs off the dialog. The patch's long-component assertion goes RED without it.
- Closed: c20392a: the GUI row asserts the long component wraps (`slp6_gui_t25_on_screen`). Verified in the tree by the P4 sweep.

## saveload-whole-diff-p6p7-s2-m3
- Tier: save/load P6+P7 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p6p7-s2.md (M-3)
- Owed: M-3 the GUI never separates "Password" from "Password again": the weak-line reading `save-again` instead of `save-password` passes both. Patch adds a weak Password beside a strong Password again.
- Closed: c20392a: `slp7_gui_t26_on_screen` sets a weak Password beside a strong Password again and asserts T26 follows Password. Verified in the tree by the P4 sweep.

## saveload-whole-diff-p6p7-s2-m4
- Tier: save/load P6+P7 whole-diff s2 (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p6p7-s2.md (M-4)
- Owed: M-4 PLAN_gui_save_load_v0.md P7 "Catches" cell says a 12-character password with score 2; row `sl7_weak_password` uses `abcd1234` (8 characters). Fix the wording to what the row catches.
- Closed: c1393fd: the P7 "Catches" cell for `sl7_weak_password` now reads "a weak 8-character password (`abcd1234`) passing".

## saveload-whole-diff-p6p7-s2-m5
- Tier: save/load P6+P7 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0 (parked by the P4 sweep)
- Source: design/agent-reports/whole-diff-saveload-p6p7-s2.md (M-5)
- Owed: M-5 zxcvbn runs on the UI thread twice per keystroke and is slow for long passwords (100 characters about 42-100 ms, 128 characters about 107-490 ms). Same hazard as saveload-whole-diff-p6p7-s1-m1.
- P4 sweep: stays open: same hazard as saveload-whole-diff-p6p7-s1-m1, parked with it.

## saveload-whole-diff-p6p7-s2-n1
- Tier: save/load P6+P7 whole-diff s2 (Nit, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p6p7-s2.md (N-1)
- Owed: N-1 save_load_behaviour.rs:914 and :958 say "the Save dialog stays open" on an assert that the dialog is closed. Reword to "the Save dialog closed".
- Closed: c1393fd: both messages read "the Save dialog closed".

## saveload-architect-p6-cloudstorage-m1
- Tier: save/load P6 CloudStorage architect (Minor, unfixed)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/architect-saveload-p6-cloudstorage.md (Minor, gate)
- Owed: m1 plan-saveload-gate.sh:57-58 calls scripts/spec-saveload-gate.sh with no argument, so `SPEC=<file> ... static` still gates the default spec. Fix: pass "$SPEC" on both lines. Plan gate owner.
- Closed: c1393fd: `plan-saveload-gate.sh` passes `"$SPEC"` to the spec gate. The `--self-test` line stays default-spec by design: the self-test plants faults in a copy of `design/SPEC_gui_save_load_v0.md` and takes no spec argument.

## saveload-whole-diff-p4p5-s1-m1
- Tier: save/load P4+P5 whole-diff s1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s1.md (M-1)
- Owed: M-1 (SL-E19, P5): a failed Mint-time save, then Close, then "Close without saving" ends the item. The card is dropped with no T28, because SL-E19 assumes the Mint-time save holds the card. This fails closed: the holder chose a labelled discard, and the window close still asks. Conditions: (1) the Mint-time write fails; (2) the holder presses Close; (3) they choose "Close without saving" over the failure text.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; fails closed (a labelled discard the holder chose, and the window close still asks).

## saveload-whole-diff-p4p5-s1-m2
- Tier: save/load P4+P5 whole-diff s1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s1.md (M-2)
- Owed: M-2 (SL-10, P4): reaching Restore again from the start screen (as T8c_RESTORE directs) calls `restore::open()`, which resets the step to 2 or 1 (restore/mod.rs). The next autosave rewrites 0x0008, so within a session the open draft does not "return to its step". This fails closed: no input is lost and the step is one press away. Conditions: (1) a Restore draft open at step 3 or later; (2) leaving to the start screen and coming back without reopening the file.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; fails closed (no input is lost; the step is one press away).

## saveload-whole-diff-p4p5-s2-m4
- Tier: save/load P4+P5 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-4)
- Owed: M-4 `model.rs:966` A7 `!setup ||` removed (`begin_minted` would start a plain Create-draft save from every redraw, bypassing the 2 s autosave wait) survives view and GUI. Fix: edit a Create field with a file open, `settle`, assert the file unchanged until `mock_elapsed_time(2000)`.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; a timing row (settle, then `mock_elapsed_time(2000)`), not a cheap arm row; no wrong write today.

## saveload-whole-diff-p4p5-s2-m7
- Tier: save/load P4+P5 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-7)
- Owed: M-7 `model.rs:1002-1003` `card_held` without `last_error.is_none()` (G11) and without `shape == SetupCreate` (A6) survive; the close question could omit the card line after a failed card save or a draft write. Fix: two `close_question_with` rows (a failed Mint save then Close asks T16/CLOSE_QUESTION; a Create draft in the file with a Minted card asks).
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; test-only (two `close_question_with` rows), no wrong result found.

## saveload-whole-diff-p4p5-s2-m9
- Tier: save/load P4+P5 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-9)
- Owed: M-9 `file.rs:716` `KNOWN_KINDS` without `KIND_KIT_NOTES` survives; unreachable today (a finished setup is never rewritten), so a future save of a setup would keep a stale kit-notes record. Fix: `save` an item that holds kit notes with new kit notes and assert one 0x0009 record.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; unreachable today (a finished setup is never rewritten).

## saveload-whole-diff-p4p5-s2-m10
- Tier: save/load P4+P5 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-10)
- Owed: M-10 `items.rs:193` the `"Finished setup"` fallback name survives (a setup without a name record); one row opening such an item.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; a row needs a hand-built setup item without a name record.

## saveload-whole-diff-p4p5-s2-m11
- Tier: save/load P4+P5 whole-diff s2 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-11)
- Owed: M-11 `draft.rs:83` `self.interrupted = None;` in `set_inputs` survives; fold it into I-1's row if `interrupted` is observable on step 6.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; `interrupted` is not observed through the public API in save_file.rs (its fixtures live in restore_run.rs).

## saveload-whole-diff-p4p5-s2-n2
- Tier: save/load P4+P5 whole-diff s2 (Nit)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (N-2)
- Owed: N-2 `PLAN_gui_save_load_v0-coverage.tsv` is paragraph-grained with the sentence cut at 40 characters: SL-10 (3 rows) and SL-11 (4 rows) each have a row per paragraph. Every SL-E14, SL-E19, SL-E28, SL-E29, SL-E30 is listed (SL-16 rows 100, 117, 127-129; SL-E28/E29/E30 also in the SL-9, SL-12, SL-13 rows). The one SL-10 sentence with no row of its own is "T15 and T16 name Restore in place of Create" (see M-1) and "returns to its step" rides on sl4_restore_draft. No sentence is wholly unlisted.
- Architect (design/agent-reports/architect-saveload-p4p5-wholediff.md): parked; informational: no sentence is wholly unlisted, and this fold adds its rows to the SL-7, SL-9, SL-10, SL-11 and SL-16 lines.

## saveload-whole-diff-p4p5-s2-m1
- Tier: save/load P4+P5 whole-diff s2 (Minor)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-1)
- Owed: M-1 `model.rs:1564` close-question arm `(false, true, true) => T16_RESTORE` is pinned by no test (view A14 and GUI G12 both survive when it returns `T16`, "Your work in Create ..." on Restore work). SL-10 says "T15 and T16 name Restore"; the literal-text pins in `save_load_behaviour.rs:1545-1548` and `slp1_texts_match_spec` have T8b, T8c-Restore and T15-Restore but not T16-Restore. Needs a Minted card with no Create input and unsaved Restore input, so rare. Fix: one `assert_eq!(texts::T16_RESTORE, "Close Refugium? Your work in Restore is not saved, and the card is not saved anywhere.")` plus a `close_question_with` row for that tuple.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): row `mut_p5_close_question_restore_work_and_card` (fails with the arm returning `T16`).

## saveload-whole-diff-p4p5-s2-m2
- Tier: save/load P4+P5 whole-diff s2 (Minor)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-2)
- Owed: M-2 `save_dialog.slint:281` the T24 `mint-save` button label ("Save" -> "Keep") is not asserted anywhere (G2); the "Not now" label is pinned by the tour (R3). Rows press by element id. Fix: in `sl5_after_mint_question`, `assert!(handles(&app, "SlMintQuestion::mint-save")[0].accessible_label().as_deref() == Some("Save"))`.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): row `mut_p5_gui_t24_buttons_and_go_back` pins the labels "Save" and "Not now" (fails with "Keep").

## saveload-whole-diff-p4p5-s2-m3
- Tier: save/load P4+P5 whole-diff s2 (Minor)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-3)
- Owed: M-3 `create.slint` T23 placement: the `bar-mint-secondary || ...` guard dropped (T23 on every Create page) survives (G4); `sl5_mint_warning` asserts presence on the Mint page only. Fix: assert `!has_label(&app, texts::T23)` after `open_step(1)` in the same test.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): row `mut_p5_gui_t23_on_the_mint_page_only` (fails with the guard dropped: "T23 on step 2").

## saveload-whole-diff-p4p5-s2-m5
- Tier: save/load P4+P5 whole-diff s2 (Minor)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-5)
- Owed: M-5 `shell.rs:100` `c.route_changed(&app)` removed survives the whole GUI binary (G8). A save line left stale when entering Restore. RED row available (GREEN real code; RED with the call replaced by `let _ = &c;`):
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): row `mut_p4_gui_route_change_refreshes_the_save_line` (fails with `route_changed` removed: "no T8b on re-entering Restore").

## saveload-whole-diff-p4p5-s2-m6
- Tier: save/load P4+P5 whole-diff s2 (Minor)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-6)
- Owed: M-6 `save_load.rs:223` `on_mint_save` no longer calling `mint_not_now` survives, as does `model.rs:989` `mint_question` without `!self.is_open()` (G9, G10; each hides the other: T24 closes once the file opens). Case not tested: Save pressed on T24, the Save dialog cancelled, T24 must be gone (SL-11 "the question closes"). Fix: `press_id(.., "SlMintQuestion::mint-save")`, cancel the dialog, `assert!(!has_label(&app, texts::T24))`.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): row `mut_p5_gui_t24_buttons_and_go_back` (T24's Save, then Go back in the Save dialog: no T24).

## saveload-whole-diff-p4p5-s2-m8
- Tier: save/load P4+P5 whole-diff s2 (Minor)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (M-8)
- Owed: M-8 `items.rs:238` the `"\n"` joining card strings survives (swap to `" "` leaves the 146 rows green) because every fixture mints one string; with two strings the Restore card field would load one `mr1... mr1...` line and Check would fail. Fix row (view; wraps the real `api::create`, duplicates the first string so the card has two), GREEN on the real code, RED with `join(" ")`:
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): row `mut_p5_two_string_card_opens_in_restore` (fails with `" "` in place of `"\n"`).

## saveload-whole-diff-p4p5-s2-n1
- Tier: save/load P4+P5 whole-diff s2 (Nit)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (N-1)
- Owed: N-1 Plan P5 says the tour "checks the Minted page and the question dialog"; `walk1_n3_text_clear_of_buttons` skips any visit named "dialog" (round_screens.rs:6112), so only the keyboard row looks at the T24 dialog. Reword the plan sentence or drop the skip for this one dialog.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): the plan's P5 sentence now says the tour checks the Minted page and `round_screens_keyboard` the question dialog, which `walk1_n3_text_clear_of_buttons` skips.

## saveload-whole-diff-p4p5-s2-n3
- Tier: save/load P4+P5 whole-diff s2 (Nit)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s2.md (N-3)
- Owed: N-3 `G1` ("Not now" -> "Later") survives `save_load_behaviour` but the tour catches it (R3), so M-2 is only the Save label.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): M-2's Save label is pinned (`mut_p5_gui_t24_buttons_and_go_back`).

## saveload-whole-diff-p4p5-s1-n1
- Tier: save/load P4+P5 whole-diff s1 (Nit)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/whole-diff-saveload-p4p5-s1.md (N-1)
- Owed: N-1: mr-gui save_load.rs:220 says "T24's Save is the first-save flow". Once I-3 is fixed, add that the work is always Create's.
- Closed: the architect's whole-diff fold (design/agent-reports/architect-saveload-p4p5-wholediff.md): the comment reads "T24's Save is the first-save flow for Create's work, whatever screen T24 shows over; the question closes (SL-11)."

## saveload-arch-p4p5-fold2-autosave-back-to-failed
- Tier: save/load P4+P5 fold 2, architect (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/architect-saveload-p4p5-fold2.md (mutant model.rs:941:42)
- Owed: an autosave whose write failed is not tried again when a later change returns the input to the failed bytes: `tried` still equals them (model.rs:830, 914), so autosave waits for a Save or another change, against SL-7's "autosave tries again at the next change". It fails closed: the failure text stays in the save line, the work stays due and the close question counts it unsaved. The mutation gate's survivor model.rs:941:42 (`&&` to `||` in `begin_save_with`) changes only this case: after a Save with nothing due it clears `tried`, so the change back autosaves. Conditions: (1) a save fails; (2) the holder changes the input back to what was last written; (3) then changes it again to the failed bytes.
- Architect (design/agent-reports/architect-saveload-p4p5-fold2.md): parked; fails closed, and a kill row for the mutant would pin the less faithful behaviour.

## saveload-rereview-p4p5-fold1-m1
- Tier: save/load P4+P5 fold-1 re-review (Minor)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/rereview-saveload-p4p5-fold1.md (M-1)
- Owed: M-1: the comment in `slp4_failed_finish_tried_at_next_save` is garbled ("then the finishing the window starts after every redraw").
- Closed: the architect's fold 2 (design/agent-reports/architect-saveload-p4p5-fold2.md): the comment reads "The header Save (`begin_save_with`), then `begin_finish`, which the window runs after every redraw."

## saveload-rereview-p4p5-fold1-m2
- Tier: save/load P4+P5 fold-1 re-review (Minor)
- Status: closed
- Owning phase: saveload-p5
- Source: design/agent-reports/rereview-saveload-p4p5-fold1.md (M-2)
- Owed: M-2: `card_held`'s doc and `setup_work`'s doc say the key is the records' bytes, kit notes included; both go stale with I-1's fix.
- Closed: the architect's fold 2 (design/agent-reports/architect-saveload-p4p5-fold2.md): both docs say the key leaves out the kit notes (SL-E31).

## saveload-rereview-p4p5-fold1-n1
- Tier: save/load P4+P5 fold-1 re-review (Nit)
- Status: closed
- Owning phase: saveload-p4
- Source: design/agent-reports/rereview-saveload-p4p5-fold1.md (N-1)
- Owed: N-1: `begin_save_with`'s reset of `tried` also runs after a plain failed Restore save whose edits were undone; only the comment says "failing finishing save".
- Closed: the architect's fold 2 (design/agent-reports/architect-saveload-p4p5-fold2.md): the doc and comment say "after a failed save of a Restore draft (a finishing save included)"; the code is unchanged (harmless: nothing is due then).

## saveload-rereview-p4p5-fold2-m1
- Tier: save/load rw#102 fold-2 re-review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: after v0
- Source: design/agent-reports/rereview-saveload-p4p5-fold2.md (M-1)
- Owed: On the screen that is not the open item's, after a failed Close shows T17b, a Save pressed before the obstacle is cleared fails again and the line reads T8b, not T17b/T17 (save_load.rs:623-632, model.rs:1027, 797). Fails closed: the work stays due and the next Close shows T17b again. Fix: one SL-E32 sentence (or keep close_failed across a failed retry).

## saveload-rereview-p4p5-fold2-m2
- Tier: save/load rw#102 fold-2 re-review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: design/agent-reports/rereview-saveload-p4p5-fold2.md (M-2)
- Owed: SPEC_gui_save_load_v0.md L440-441 and L452-454 say the file holds the same kit-notes text as the panel; after SL-E31 a Mint again at a later tip keeps the first Mint's notes. Fix wording: L454 "the file holds the same text" -> "the file holds that card's kit notes (those of the Mint that wrote them, SL-E31)", and L440-441 likewise.

## saveload-rereview-p4p5-fold2-n1
- Tier: save/load rw#102 fold-2 re-review (Nit, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: design/agent-reports/rereview-saveload-p4p5-fold2.md (N-1)
- Owed: format.rs:66 doc comment says the kit-notes record is exactly the text "Save as text file" writes (true only of the Mint that wrote it; same as M-2); the mirror direction of SL-E32's Save (Restore item open, Close failing on Create's screen) has no committed row.

## saveload-fable-v0-m1
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, unfixed, found by reading)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-1)
- Owed: `crates/mr-gui/src/save_load.rs:576` (`delete_confirm`): `ctl.save.saving = job.is_some();` clears the flag when no job starts, also while another job holds the file. Fix text: `ctl.save.saving |= job.is_some();`.

## saveload-fable-v0-m2
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, unfixed, found by reading)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-2)
- Owed: `crates/refugium-view/src/saveload/model.rs:1264-1270` (`press_close_with`): when a save is due but `start` gives `None` (a job holds the file), control falls through to `end_item` and Create is reset with the due change unwritten. Reached only when the bridge's `saving` flag is wrong (M-1 is one way). Fix text: a third `Closing::Busy`, which `close_item` (save_load.rs:487) treats as `closing_item = true`.

## saveload-fable-v0-m3-argon2-zeroize
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, secret handling (never gates, operator ruling 2026-08-27))
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-3)
- Owed: `crates/refugium-view/Cargo.toml:42` builds argon2 with `features = ["alloc"]`, so its `zeroize` feature is off and the pre-hash and final block hash stay in freed memory after every open and first save. Reproduction: `grep -n '^argon2' crates/refugium-view/Cargo.toml`. Fix (run by the reviewer): `features = ["alloc", "zeroize"]` plus the one `Cargo.lock` line it adds.

## saveload-fable-v0-m4
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, unfixed, found by reading)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-4)
- Owed: `crates/mr-gui/src/save_load.rs:810-836` (`close_requested`): a first save's job is not counted by `saving`, so a window close during it asks T15 and Close hides the window while the worker is mid-create; `<name>.tmp` can be left and the next save to that name is refused with T17b. Fix text in the source: `close_requested` keeps the window while `save_dialog` is busy.

## saveload-fable-v0-m5
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, unfixed, found by reading)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-5)
- Owed: `crates/mr-gui/src/save_load.rs:184-191` and `:199-206` (`save-cancel`, `open-cancel`): the handlers drop the dialog without looking at `busy()`; if reached while the job runs, `jobs_ended` drops the result and a file just created stays on disk unheld, with nothing told to the holder. Fix text: each handler returns at once when its dialog is busy.

## saveload-fable-v0-m6
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, unfixed, found by reading)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-6)
- Owed: `crates/mr-gui/src/save_load.rs:513-525` (`close_without_saving`): `item_ended` runs also when the model refused, so the start screen shows while the item is still open. Fix text: `close_without_saving_with` returns whether it ended the item and the bridge calls `item_ended` only then.

## saveload-fable-v0-m7
- Tier: save/load v0 Fable whole-feature review @884670b6 (Minor, unfixed, found by reading; fails safe)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (M-7)
- Owed: `crates/refugium-view/src/saveload/model.rs:790-792` (`save_line_for`): drawing a screen with no input clears the T20 latch, so after T20 on Create a visit to an empty Restore screen removes the advice to save into a new file (the close question still asks T15). Fix text in the source.

## saveload-fable-v0-n1
- Tier: save/load v0 Fable whole-feature review @884670b6 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (N-1)
- Owed: `crates/refugium-view/src/saveload/file.rs:175`: the comment says a failed OS random source will stop the thread; the release profile is `panic = "abort"`, so it ends the program.

## saveload-fable-v0-n2
- Tier: save/load v0 Fable whole-feature review @884670b6 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (N-2)
- Owed: `crates/refugium-view/src/saveload/file.rs:651-661` (`commit`): the whole file is read before its size is tested (`open` tests the size first, :492). Test `len` first.

## saveload-fable-v0-n3
- Tier: save/load v0 Fable whole-feature review @884670b6 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (N-3)
- Owed: `crates/refugium-view/src/saveload/format.rs:428`, `:440`: an item record's home-tier byte is not kept (written as 1 on every save) and every byte after L is written as zero; one sentence in SL-2 should say a later build must not put data in either place of slot 0's body.

## saveload-fable-v0-n4
- Tier: save/load v0 Fable whole-feature review @884670b6 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (N-4)
- Owed: `crates/refugium-view/tests/save_file.rs:562` (`sl1_password_nfkd`): its two spellings are equal under NFC and NFKC too, so it does not tell NFKD from them (the I-1 row `slp1_derive_known_answer` does).

## saveload-fable-v0-oq1-dangling-link
- Tier: save/load v0 Fable whole-feature review @884670b6 (product ruling, Brian 2026-11-11: "replace the link")
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/fable-review-saveload-v0.md` (OQ-1)
- Owed: ruled as built: a first save whose typed name is a symbolic link with no file behind it replaces the link with the new file (no data is lost). SL-2 ("Creation never replaces an existing file") gains one sentence saying so, and one committed row pins it (the reviewer's probe: `create_ok=true link_after=false target_exists=false`).

## saveload-pins-wholediff-m1
- Tier: save/load test pins rw#105 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-directfix-saveload-pins.md` (M-1)
- Owed: `slp1_create_bytes_from_csprng`: the zero-count window 11000..13600 is asymmetric about the mean 12288 (both sides about 12 sigma); harmless; the comment should say "about 12 sigma".

## saveload-pins-wholediff-m2
- Tier: save/load test pins rw#105 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-directfix-saveload-pins.md` (M-2)
- Owed: `slp1_save_takes_fresh_nonce` checks only the body nonce; the wrap nonce is not re-sealed on save (file.rs:670), so nothing is missed today, but a later rekey or password change needs its own row.

## saveload-pins-wholediff-m3
- Tier: save/load test pins rw#105 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-directfix-saveload-pins.md` (M-3)
- Owed: `slp1_derive_known_answer` pins TEST parameters; the V0 production values are pinned at save_file.rs:328-344, so there is no gap, but the row comment does not say so.

## saveload-pins-wholediff-n1
- Tier: save/load test pins rw#105 whole-diff review (Nit, unfixed)
- Status: deferred-minor
- Owning phase: saveload-errata-fold
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-directfix-saveload-pins.md` (N-1)
- Owed: the two GUI rows keep `delay_ms` at 400 for the whole close; correct and intended (it catches hide-before-second-save); a one-line comment would stop a later tidy-up from resetting it.

## send-no-member-text-names-no-shape
- Tier: review r1 M-b of FIX_xr_send_change_refuge (Minor, unfixed)
- Status: deferred-minor
- Owning phase: Receive track (SPEC_receive_refuges_epochs)
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-send-change-r1.md` (M-b)
- Owed: When mr's export lists no member (0, 0) of the From member's shape while it lists shape 0's, Send and Receive stop at No member (0, 0) with the text 'mr listed no receive descriptor for member (0, 0)', which names no shape and is untrue of shape 0. Name the shape in the No member (0, 0) and No unused texts.

## xr-send-change-s2-m1-change-index-unpinned
- Tier: rw#108 whole-diff review s2 of FIX_xr_send_change_refuge (Minor, unfixed)
- Status: deferred-minor
- Owning phase: Receive track (SPEC_receive_refuges_epochs)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-change-s2.md` (M-1)
- Owed: P13: the `index` field of `change_request` can be pinned to 0 and every send row still passes (the rows' mr stub and the regtest row both use index 0; only a used change index would show it). Pre-existing line, not in this diff; fails closed on a real Core (mr's index-0 address would differ from Core's, giving "Addresses disagree"). A row with `script_change(&sc, 1)` asserting the recorded request's `index == 1` would kill it.

## xr-send-change-s2-m2-change-filter-unpinned
- Tier: rw#108 whole-diff review s2 of FIX_xr_send_change_refuge (Minor, unfixed)
- Status: deferred-minor
- Owning phase: Receive track (SPEC_receive_refuges_epochs)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-change-s2.md` (M-2)
- Owed: P15: dropping `.filter(|w| w.change)` survives; a receive descriptor right after member (0, 0)'s receive would be taken as change. Pre-existing; fails closed (mr, asked for `change: true`, disagrees with Core). No row has an export with no change descriptor after R.

## xr-send-change-s2-m3-change-step-order-unpinned
- Tier: rw#108 whole-diff review s2 of FIX_xr_send_change_refuge (Minor, unfixed)
- Status: deferred-minor
- Owning phase: Receive track (SPEC_receive_refuges_epochs)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-change-s2.md` (M-3)
- Owed: P20: the position of the change step relative to ListUnspent is pinned by no row; only affects which stop wins when both No member and the sum-short apply. Pre-existing.

## xr-send-change-s2-n1-regtest-row-skips-without-core
- Tier: rw#108 whole-diff review s2 of FIX_xr_send_change_refuge (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-change-s2.md` (N-1)
- Owed: Regtest row passes as "skipped" if run with `--run-ignored` without RW_BITCOIN_BIN and without RW_REQUIRE_BITCOIND (existing pattern in regtest_support).

## gui-consent-untick-row
- Tier: GUI Replace consent rw#107 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: ownerless (Minor batch)
- Source: whole-diff review of PR #107 (coordinator `agent-reports/whole-diff-xr-gui-replace-consent.md` M-1)
- Owed: `create_round.rs:~436`: no row unticks a ticked consent (P6 passes); the guarantee "unticking takes it back" is unpinned. Add a second invoke of the tick after Minted and assert `consent_ticked` false / no new job.

## gui-consent-tick-two-offers-row
- Tier: GUI Replace consent rw#107 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: ownerless (Minor batch)
- Source: whole-diff review of PR #107 (coordinator `agent-reports/whole-diff-xr-gui-replace-consent.md` M-2)
- Owed: the tick row has one offer, so the label match cannot be told from "first offer" (P7). A row with a flag consent offered beside hot/cold (Advanced) would pin the mapping.

## gui-replace-asked-not-cleared
- Tier: GUI Replace consent rw#107 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: ownerless (Minor batch)
- Source: whole-diff review of PR #107 (coordinator `agent-reports/whole-diff-xr-gui-replace-consent.md` M-3)
- Owed: `asked` is not cleared by Go back, `open_save`, `open_kit_save`, and the Rust `on_replace` is not gated on `ask_replace`; unreachable from the UI (the Replace button is drawn only under `save-ask-replace`, and `open_*` clear it), so no write results. Clearing `asked` there would make it hold by construction.

## gui-replace-question-follows-live-field
- Tier: GUI Replace consent rw#107 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: ownerless (Minor batch)
- Source: whole-diff review of PR #107 (coordinator `agent-reports/whole-diff-xr-gui-replace-consent.md` M-4)
- Owed: `create_round.rs:2161`, `balance_round.rs:667`: the question text is built from the LIVE field at each refresh while Replace now compares to `asked`. After an edit plus any refresh the screen reads "exists at B. Replace it?" and the first Replace press does nothing visible (re-asks, same text); the second writes. Fails closed, no loss. Better: build the question from `asked` (the path Replace will write) so the screen and the button agree.

## gui-kit-notes-replace-row
- Tier: GUI Replace consent rw#107 whole-diff review (Minor, unfixed)
- Status: deferred-minor
- Owning phase: ownerless (Minor batch)
- Source: whole-diff review of PR #107 (coordinator `agent-reports/whole-diff-xr-gui-replace-consent.md` M-5)
- Owed: the kit-notes dialog (`SaveTarget::Kit`) has no row of its own; it shares `create_round::save` with the whole-card row, so it is covered by construction, but a plant in only the `Kit` arm is not exercised.

## xr-2026-11-11-s7-m1
- Tier: xhigh whole-code review 2026-11-11 slice 7 @5fb33a1b (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s7-rw-view-create-wizard.md` (M-1); grade `coordinator/agent-reports/xr-grade-rw.md`
- Owed: `crates/refugium-view/src/create/mod.rs:820-822` (`sync_menu_seats`, S4-7's "same seed" half) has no test that fails when a key field is kept on a letter match alone: plant `/scratch/cache/xr-s7/plants/plantG-bmo-keys-kept-on-seat-change.patch` passes `--test create_round --test create_menu` (219 passed). Reachable by a Creator tick on a row holding a Co-signer and an Heir seed. No wrong binding follows (step 4's record command depends only on seat and letter). Fix: add `xr_s7_new_seed_same_letter_clears_field` from `/scratch/cache/xr-s7/red/xr_s7_minors.rs` to `tests/create_menu.rs` (passes at head, fails under the plant).

## xr-2026-11-11-s7-i2-residual
- Tier: xhigh whole-code review 2026-11-11 slice 7 @5fb33a1b (Minor, residual of the false-positive I-2, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s7-rw-view-create-wizard.md` (I-2) and `xr-2026-11-11-s7-verify.md` (I-2); grade `coordinator/agent-reports/xr-grade-rw.md`
- Owed: `crates/refugium-view/tests/save_file.rs:2032-2039` (`slp1_draft_roundtrip`, "the old Mint result is dropped") cannot fail: its Mint gets no tip reply and ends at "cannot reach Bitcoin Core" with or without STOP 8's check (`create/mod.rs:3454-3458`). Fix: script a `getblockchaininfo` tip reply before `run_mint` and make `mint_call.expect(..)` unconditional (or delete the assertion, since `slp1_draft_load_drops_old_mint` covers the draft-load route). Also add the input-change route's row `stop_8_change_during_mint_drops_result` from `/scratch/cache/xr-s7/red/xr_s7_stop8_test.patch` to `tests/create_round.rs` (fails under `/scratch/cache/xr-s7/plants/plantA-no-generation-check.patch`, passes at head).

## xr-2026-11-11-s7-n1
- Tier: xhigh whole-code review 2026-11-11 slice 7 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s7-rw-view-create-wizard.md` (N-1)
- Owed: `crates/refugium-view/src/wizard/texts.rs:235-239` (`fill`) replaces placeholders one after another, so a typed name holding a later placeholder (a row titled `<later row title>` in `GATE_DUPLICATE_CASE`, people.rs:233-237) is substituted again. Fix: substitute in one pass.

## xr-2026-11-11-s7-n2
- Tier: xhigh whole-code review 2026-11-11 slice 7 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s7-rw-view-create-wizard.md` (N-2)
- Owed: `crates/refugium-view/src/create/texts.rs:230-231`, `create/mod.rs:3982-3983`: in Guided, an unticked `hot_cold_seed` (the one consent Guided shows) still gets "Switch to Advanced and tick the consent again to save this card."; following it works, but Guided can tick it in place.

## xr-2026-11-11-s7-n3-s10-n4
- Tier: xhigh whole-code review 2026-11-11 slices 7 and 10 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s7-rw-view-create-wizard.md` (N-3) and `xr-2026-11-11-s10-seams.md` (N-4)
- Owed: `create/mod.rs:2962-2969` (`mint_request`/`path_request`, test use only) write Build my own's shapes file and nothing removes it (only `create/run.rs:216` does, after a call): `tests/create_menu.rs:6185` `s6_sealing_follows_heir` leaves one `refugium-shapes-<pid>-0.txt` per suite run in the real temporary folder (`/scratch/cache/xr-s10/logs/tmp-leak-one.log`); `/tmp` on the dev machine held 96-98 such files. Fix: remove the file in that test as its siblings do (`:4545-4548`), or have the two test-only builders not write one.

## xr-2026-11-11-s8-m1
- Tier: xhigh whole-code review 2026-11-11 slice 8 @5fb33a1b (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (M-1)
- Owed: `crates/refugium-view/src/send/build.rs:196`: the change step's `getreceivedbyaddress [addr, 0]` minconf is pinned by no test (plant `/scratch/cache/xr-s8/plants/PL5-change-minconf.diff`, 0 -> 1, passes all 36 `--test send` rows). A regression would hand out an unconfirmed earlier change output's index again (address reuse, privacy only). Fix: `/scratch/cache/xr-s8/red/M-change-minconf-test.diff` (in `send_build_order`, pin the two calls as `(Some(N), Some(json!(0)))`); RED on the plant, GREEN at head.

## xr-2026-11-11-s8-m2
- Tier: xhigh whole-code review 2026-11-11 slice 8 @5fb33a1b (Minor, fails closed, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (M-2)
- Owed: `crates/refugium-node/src/reply.rs:269` with `SPEC_ui_refugium_wallet.md` §4.2.1 R3 ("every call") and U6: a `loadwallet` -18 in a Run is read as "it has restarted", but Core v31.1 gives -18 to `loadwallet` also for not-found, bad-format and (v30+) legacy-disabled wallets (`src/wallet/rpc/util.cpp` L134-137), so a hand-made legacy wallet named `watch-<8>` on Core 30+ loops Retry on a false text. Needs a legacy wallet at N's exact name made on Core before 30. Fix (spec first): R3 excludes `loadwallet` in a Run, which falls to R8 "Core refused" with Core's own message.

## xr-2026-11-11-s8-n1
- Tier: xhigh whole-code review 2026-11-11 slice 8 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (N-1)
- Owed: `crates/refugium-node/src/cookie.rs:34` `read()` has no size cap and no file-type check: a holder-typed cookie path at `/dev/zero` grows memory until the process dies, a FIFO blocks the job thread for good. Fix: open, refuse a non-regular file, read at most 4096 bytes (`take(4096)`), U1a otherwise.

## xr-2026-11-11-s8-n2
- Tier: xhigh whole-code review 2026-11-11 slice 8 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (N-2)
- Owed: `crates/refugium-node/src/job.rs:283-286` runs `tip_checks` again after `reply::classify` (`reply.rs:291`) passed it, each with its own `clock.now()`: a tip turning 2 h old between the two gives `Reply::Used` with `tip()` None, so Build/Receive show an "unreadable getblockchaininfo" error in place of check 7's text (fails closed). Fix: classify once and carry the `Tip` out (or pass the first `now`).

## xr-2026-11-11-s8-n3
- Tier: xhigh whole-code review 2026-11-11 slice 8 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md` (N-3)
- Owed: `crates/refugium-view/src/send/amounts.rs:53-55` `amount_string` (the `outputs` amount sent to Core) is the dashboard's display formatter (`dashboard/format.rs:21`), pinned only below 13 coins; a later display change (digit grouping) would change Core's argument unseen (Core then refuses, R9). Fix: its own `format!("{}.{:08}", sats / COIN, sats % COIN)` and one pinned value of 1,000 coins or more.

## xr-2026-11-11-s9-m1
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (M-1)
- Owed: `crates/mr-gui/src/balance_round.rs:637-647` (`members()`): nothing outside the CI-only `xvfb` job pins which member amount sits under Confirmed and which under Unconfirmed; plant `/scratch/cache/xr-s9/plants/plant-batch1-balance-restore-swaps.diff` passed balance_behaviour, send_behaviour, restore_behaviour, round_screens and behaviour (86 run). Fix: one fixture member with different confirmed and unconfirmed sums, each text asserted under its own header.

## xr-2026-11-11-s9-m2
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (M-2)
- Owed: `crates/mr-gui/src/restore_round.rs:622-623`: a swap of step 5's set id and card digest survives the suite (same plant run as s9 M-1): `restore_behaviour` finds `SET_ID` and `DIGEST` anywhere on the page and `round_screens_selectable_blocks` takes its expectations from the bridge. Fix: assert `get_set_id()`/`get_card_digest()` against the fixture's own values, or the line under each label.

## xr-2026-11-11-s9-m3
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (M-3)
- Owed: `crates/mr-gui/src/create_round.rs:1984-1987` with `ui/round/create.slint:1854-1856`: the "What Mint makes" SEED and HELD BY columns are pinned nowhere; plant `/scratch/cache/xr-s9/plants/plant-batch2-create-summary-setid.diff` (swap `seed`/`held_by`) passed `create_step4_summary_on_screen` and `s4p_mint_on_screen`. Fix: in `create_step4_summary_on_screen`, check each cell's x lies inside its header's column.

## xr-2026-11-11-s9-m4
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (M-4)
- Owed: `crates/mr-gui/src/round_timers.rs:63-66` (`ClipboardClear::start`): the "unless the clipboard holds something else" branch is untested; plant `/scratch/cache/xr-s9/plants/plant-batch3-clipboard-clear.diff` (clear every time) passed `receive_copy_clipboard_rule` and the round_fields and selection_paste rows. A regression would wipe a text the holder copied after the address. Fix: in `receive_copy_clipboard_rule`, put another text on the clipboard at 30 s and assert it survives the 60 s timer.

## xr-2026-11-11-s9-m5-secret
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Minor, secret handling: never gates, operator ruling 2026-08-27; found by reading)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (M-5)
- Owed: `crates/mr-gui/src/sitting/root.rs:232-239` with `sitting/screen.rs:464-467`: `still_current()` is checked before `write_part(Words)`, not around it, so an `invalidate` landing between check and write lets a stale core write `out/root-1.words` after the deletes; the words of a superseded root stay on disk until the next root core runs (never shown). Reproduction needs a pause hook between the check and the write. Fix: one `Mutex<()>` shared by the core and `invalidate`, held across the core's check and write and across invalidate's generation bump and deletes.

## xr-2026-11-11-s9-n1
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Nit, developer mode only, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (N-1)
- Owed: `crates/mr-gui/src/args.rs:74-86`: `--screenshot` takes the next argument as DIR whatever it is, so `mr-gui --screenshot --software-render` writes into a directory named `--software-render`. Fix: `Mode::Usage` for a DIR starting with `--`.

## xr-2026-11-11-s9-n2
- Tier: xhigh whole-code review 2026-11-11 slice 9 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s9-rw-mr-gui.md` (N-2)
- Owed: `crates/mr-gui/src/launcher.rs:361-378` (`read_records`): `read_until(b'\n')` has no length cap, so the child (mr-gui's own UI process, or a library in it) printing a long line with no newline grows the launcher's buffer without bound. Fix: read through `take(MAX_LINE + 1)` and skip over-long lines.

## xr-2026-11-11-s10-m1
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams, mr fe4e09b8 x rw 5fb33a1b) (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-1)
- Owed: the wallet's preset tables (`crates/refugium-view/src/create/seats.rs:9-11,52-75`, `create/minted.rs:15-22`) are tied to mr's templates only by text pins; no wallet test reads mr's own paths. They agree today (s10 S-4). Fix: adopt `/scratch/cache/xr-s10/red/xr_s10_presets_oracle.rs` as a test.

## xr-2026-11-11-s10-m2
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-2)
- Owed: no wallet test signs a PSBT that Send builds (`tests/regtest_send.rs` decodes only), so §12.3's "can be signed only by a path that spends at any time" is never tried. It holds today (s10 S-5). Fix: add the signing leg of `xr_s10_fresh_card_restore_receive_send_sign` (`/scratch/cache/xr-s10/red/xr_s10_e2e.rs`) to a regtest row.

## xr-2026-11-11-s10-m3
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-3)
- Owed: `crates/refugium-view/src/create/kits.rs` reads mr's kit lines as text where mr's API gives typed kits (`TypedOutcome.kits`; mr `SPEC_mr_codec_api.md:410` says the GUI reads results as data); no test in either repo ties the two. They agree today (s10 S-2). Fix: adopt `/scratch/cache/xr-s10/red/xr_s10_kits_oracle.rs`, or read the typed kits.

## xr-2026-11-11-s10-m4
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-4)
- Owed: no regtest row pays a setup before its first Watch (every `pay` in `tests/regtest_*.rs` follows `first_session`); finding earlier coins rests on mr's `"timestamp": 0`, pinned only as a literal at `tests/restore_watch.rs:476`. It works (s10 S-8). Fix: add `xr_s10_restore_finds_earlier_funds` (`/scratch/cache/xr-s10/red/xr_s10_e2e.rs`) as a regtest row (and raise `scripts/regtest.sh`'s `EXPECT_310100` by one).

## xr-2026-11-11-s10-m5
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-5)
- Owed: every wallet regtest row uses one fixture card (`tests/support/mod.rs` `CARD`, set id 2137a84b584e5429, delta 65,536 blocks) that no present preset mints; a card from today's `create` is never restored on regtest. It works (s10 S-5). Fix: one row on a card the test mints through `api::create`.

## xr-2026-11-11-s10-m6
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, fails closed, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-6)
- Owed: `crates/refugium-view/src/balance/receive.rs:24` `LAST_INDEX = 999` repeats mr's `export::CORE_RANGE[1]` (mr `crates/mr-codec/src/export.rs:31`) with no test tying them; if mr's import range shrank, Receive would derive indices Core does not watch (fails closed at `getreceivedbyaddress`). Fix: take the value from `CORE_RANGE`.

## xr-2026-11-11-s10-m7-secret
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, secret handling: never gates, operator ruling 2026-08-27)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-7)
- Owed: `crates/refugium-view/src/create/run.rs:80-111` creates Build my own's shapes file world-readable while a call runs (`/scratch/cache/xr-s10/plants/shapes-file-mode.patch`, log `/scratch/cache/xr-s10/logs/shapes-mode.log`: `/tmp/refugium-shapes-2544564-0.txt mode 644`); it holds templates, delta and refuge names, no key. Fix: create it with mode 600 (`OpenOptionsExt::mode` on Unix).

## xr-2026-11-11-s10-m8
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Minor, fails closed, unfixed)
- Status: deferred-minor
- Owning phase: the Receive track (rw spec `design/SPEC_receive_refuges_epochs.md`); the owner answered yes on 2026-11-11 to question 2 of `coordinator/agent-reports/xr-grade-rw.md` (s10 OQ-4): Receive and Send's change use the earliest epoch mr still hands out
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (M-8)
- Owed: a Build my own card whose first refuge starts at epoch 1 (Not before under 4,800 blocks: spec row S4-M03e, `design/SPEC_w14s2_s4_create.md:865`) can never Receive in the wallet, which asks mr for epoch 0 only (`balance/receive.rs:126`, MD23-7): `mr address` at its Mint tip gives "mr: deadline: height 324,701 (...): closer than --min-lead to the tip", exit 1; `--epoch 1` gives the address (`/scratch/cache/xr-s10/work/c-m03e.out`). Conditions: Not before ticked on a path where it is off by default, and under 4,800 blocks against the field's hint.

## xr-2026-11-11-s10-n2
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (N-2)
- Owed: the offline root sitting (`crates/mr-gui/src/sitting/root.rs:8-13`, `sitting/files.rs:164`, `sitting/screen.rs:12-14`) calls mr-codec modules outside `mr_codec::api` (`root`, `app::root`, `error`), which mr's API spec does not promise to keep; they agree today (s10 S-3). Fix: an mr ask to expose them through `api`, then switch.

## xr-2026-11-11-s10-n3
- Tier: xhigh whole-code review 2026-11-11 slice 10 (seams) (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s10-seams.md` (N-3)
- Owed: `design/SPEC_ui_refugium_wallet.md` §12.3 Review's "Change, back to this setup" names neither member nor refuge (part of the ungraded concern at `design/FOLLOWUPS.md:624`). After FIX-rw-1 the change is in the From member's refuge; on a card with several refuges the line could name it (a wording for Brian).

## receive-refusal-printed-command-fails
- Tier: architect pass for the Receive track, 2026-11-11 (Important, a printed command fails as printed)
- Status: fixed on branch `claude/project-thread-xmm60t`, commit `c117e58` (not yet merged): the Receive read (`balance/receive.rs` `calls`, also behind the test-only `begin_receive`/`receive_read`) asks `first_receivable_epoch` for refuge k at `min_lead` 180 at its own tip before `api::address`, and on any answer but e shows T-WS-16, the none-receivable text, or T-WS-19 and mr's line (`ReceiveState::NotDepositEpoch`), so mr's hand-out refusal no longer appears there; rows `receive_first_epoch_asked_at_the_reads_tip`, `receive_epoch_moved_not_deposit_epoch`, `receive_epoch_moved_none_receivable`, `receive_first_epoch_refused_shows_mr_line` (refugium-view `tests/receive.rs`). Send's change step (c = max(e, d(k)) at Build's tip), Create step 9 and Refresh/Move ask `first_receivable_epoch` at the same tip already. The spec row the entry owes is NOT written: `design/SPEC_receive_refuges_epochs.md` is not in this repo and this branch did not touch it, so the row ("Receive and change never ask mr for an epoch below the first receivable one") stays owed to the Receive track's spec; the code half is done. The branch also adds `scpp_recheck_receive_epoch_moved` (the race through the Recheck balance chain), `scpp_receive_tip_back_withholds` (a tip gone backwards, e > d: the address is withheld with T-WS-16, as the wallet screen's e != d rule) and `scpp_receive_refuge_1_epoch_moved` (refuge 1: `shape` Some(1), the network passed, refuge 1's name) in refugium-view `tests/screens_plan.rs`. Open after the whole-diff review (`design/agent-reports/receive-race-whole-diff-review.md`): its M2 and M3. Its M1 (the actions card kept Receive on until the next Recheck balance read) is ruled by Brian 2026-11-28, option (a), and built on the same branch (the commit after `0d7ce83`): a Receive read whose d(k) at its own tip is not the held d(k) asks o(k) at that tip and holds the new d, o and tip as a Continue does (`BalanceModel::finish_receive` through `replace_epochs`); rows `receive_epoch_moved_card_follows_at_once`, `receive_epoch_unmoved_changes_nothing_held`, `receive_epoch_moved_refusals_hold_one_tip`, `receive_epoch_moved_then_back_to_e_hands_out_and_holds` (`tests/receive.rs`), and `scpp_epoch_values_until_next_recheck`, `scpp_recheck_receive_epoch_moved`, `scpp_receive_refuge_1_epoch_moved` extended (`tests/screens_plan.rs`); plan B2 and spec SP-7 record the ruling
- Owning phase: the Receive track (rw spec `design/SPEC_receive_refuges_epochs.md`); it gates that spec's build
- Source: refugium-coordinator `coordinator/agent-reports/architect-receive-refuges-epochs.md` (I-1)
- Owed: when mr refuses the epoch-0 hand-out on its deadline, Receive and Send's change step show mr's line "take its epoch from `mr current ... --lead L --slot 0`" (`crates/refugium-view/src/mr_panel.rs:110-111` puts `outcome.stderr` in the panel) with no word on `L`; run as printed it ends "error: invalid value for '--lead <L>'", exit 2. Reachable on Mint day for a card whose first refuge starts at epoch 1 (S4-M03e) and on every card from 30 days before its epoch-0 deadline. The track's spec owes a row: Receive and change never ask mr for an epoch below the first receivable one, so this refusal no longer appears there.

## xr-2026-11-11-s8-oq1-stale-review
- Tier: xhigh whole-code review 2026-11-11 slice 8 (open question OQ-1, ruled)
- Status: closed (design/FIX_xr_send_stale_review.md, GREEN `67af850`; the fewer-outputs case ruled by architect xr-send-stale-review-s1 and built in the same FIX)
- Owning phase: a small FIX after FIX-rw-1 (the same `send/` code)
- Source: refugium-coordinator `coordinator/agent-reports/xr-grade-rw.md` (section 3b question 5); the owner answered yes on 2026-11-11
- Owed: after Build, when a good Balance Refresh shows the From member with no confirmed output left (spent elsewhere), the Review and "Save unsigned PSBT…" go. STOP 1(b) ("a good Refresh shows them again") gains "unless the From member has no confirmed output left", with one `stop_1_*` row. Today the holder can save a PSBT that cannot be broadcast (no funds lost).

## xr-send-stale-review-r1-m3
- Tier: FIX_xr_send_stale_review Opus review r1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-send-stale-review-r1.md` (M-3)
- Owed: no row pins a Text or Change result (`Shows::Text`, `Shows::Change`) after a gone read; code-read only (the arm for those results is unchanged and names no output).

## xr-send-stale-review-wd-s1-m1
- Tier: whole-diff review s1 of rw#112 (FIX xr send stale review) (Minor, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s1.md` (M-1)
- Owed: `crates/mr-gui/src/balance_round.rs:244-262,366-399,662-666`: the save dialog stays open over a withheld Review. A read started before "Save unsigned PSBT…" was pressed can end while the dialog is open and lack a coin; the Review goes, the dialog stays, and pressing its button closes it with nothing written and no message. Fails safe (nothing is saved). The report's M-1 gives a compiled fix (close the dialog in `refresh` when `send.psbt(..)` is none).

## xr-send-stale-review-wd-s1-n1
- Tier: whole-diff review s1 of rw#112 (FIX xr send stale review) (Nit, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s1.md` (N-1)
- Owed: spec S1 says Build's result "reads" the coins-gone line, but after a failed rebuild the line is followed by the rebuild's reason (FIX section 2, row 14); the spec sentence should say the line comes first, followed by any failed Build's lines.

## xr-send-stale-review-wd-s2-m1
- Tier: whole-diff review s2 of rw#112 (FIX xr send stale review) (Minor, test gap, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s2.md` (M-1)
- Owed: (survivor, "no member chosen" branch). `send/mod.rs` coins_gone, the `if self.chosen(...).is_none() { return true; }` block (spec rule, architect ruling "From has no member chosen"). Removing it, or restricting it to a Counted read, passes all 18. Reason: whenever Send is enabled and a Counted read has no chosen From member, the From member has no confirmed output, so a spent output is missing from `confirmed_outpoints` and the second test withholds anyway; a failed read disables Send before coins_gone is reached. Only a read that lists every spent output as confirmed under another member reaches the branch alone. Production is correct; the rule has no row of its own. Fix wording: add to tests/send.rs after `stop_1_swap_same_count_hidden`: The report gives the row stop_1_spent_listed_under_other_member_hidden (RED on the mutant, GREEN on the head).

## xr-send-stale-review-wd-s2-m2
- Tier: whole-diff review s2 of rw#112 (FIX xr send stale review) (Minor, test gap, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s2.md` (M-2)
- Owed: (survivor, spent from the wrong list). `send/build.rs:394` `spent: mine.iter()...`. Taking `outs.iter()` (every confirmed output of every member, not only those given to walletcreatefundedpsbt) passes all 18. Effect: a Review is hidden, with a notice saying this PSBT "may not be accepted", when an output the PSBT does not spend goes away (another member's coin). It fails closed, but it breaks the spec sentence "every output the PSBT spends" and tells the holder something false. The coverage map has the opposite direction only (`other_member_left`). Fix wording: add to tests/send.rs: The report gives the row stop_1_unspent_output_gone_keeps_review (RED on the mutant, GREEN on the head).

## xr-send-stale-review-wd-s2-m3
- Tier: whole-diff review s2 of rw#112 (FIX xr send stale review) (Minor, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s2.md` (M-3)
- Owed: The gate's default `BASE` is still ec0c908 (script line 50), not the merge commit 367d54d; the document prints the gate command with no `BASE`. Run as printed (default BASE) it passes. Both bases work (the blocks apply to each), so no wrong result; the 1068/334 test counts differ from the build report's 1075/341 only because of that base. Fix wording: set the default to 367d54d, or print `BASE=367d54d` in section 9.

## xr-send-stale-review-wd-s2-n1
- Tier: whole-diff review s2 of rw#112 (FIX xr send stale review) (Nit, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s2.md` (N-1)
- Owed: An Unreadable `listunspent`/`getbalances` outcome is not pinned by any row in the whole refugium-view suite (plant above: 678 pass). Pre-existing line, outside the diff; a row "Unreadable read after Build hides the Review" would be the stop_1 case. Not blocking.

## xr-send-stale-review-wd-s2-n2
- Tier: whole-diff review s2 of rw#112 (FIX xr send stale review) (Nit, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s2.md` (N-2)
- Owed: Two assertions in `stop_1_gone_then_failed_read_then_good` ("failed read: no PSBT", "failed read: no Review") pass on the base too (a failed read disables Send); the later "fewer again" and "back" assertions carry the test. Fine, noted.

## xr-send-stale-review-wd-s2-n3
- Tier: whole-diff review s2 of rw#112 (FIX xr send stale review) (Nit, deferred)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-send-stale-review-s2.md` (N-3)
- Owed: `stop_1_rebuild_fail_after_gone_shows_reason` keeps a debug `eprintln!("RESULT AREA: ...")` (tests/send.rs:2213); `stop_1_swap_same_count_hidden`, `stop_1_saved_lines_hidden_fewer`, `stop_1_gone_then_failed_read_then_good`, `stop_1_second_build_after_gone_shows_new_review`, `stop_1_rebuild_fail_after_gone_shows_reason` have no doc comment.

## xr-create-fields-wd-m1
- Tier: whole-diff review of rw#109 (Create's fields follow the model) (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after FIX-rw-1 to FIX-rw-5)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-create-fields.md` (M-1)
- Owed: no row for "a row that did not move keeps its caret and typing" (remove the last row, remove a middle row): a `drop_moved` that always drops from index 0 would pass the five rows; the walk1 focus rows probably catch it but it was not planted.

## xr-2026-11-11-s17-m1
- Tier: xhigh whole-code review 2026-11-11 slice 17 @5fb33a1b (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after rw-6)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s17-rw-mr-gui-rest.md` (M-1); grade `coordinator/agent-reports/xr-grade-rw-2.md`
- Owed: `crates/mr-gui/ui/round/create.slint:2390-2393`: the action bar's Back has no `enabled`/`reason`. `action_bar` computes `back.enabled = self.step_open(n - 1)` (`crates/refugium-view/src/create/mod.rs:3095-3101`), but no `bar-back-enabled` reaches `CreateBridge`. At Build my own's step 5, once the clock passes a Not before date (step 3's gate off, `step_open(4)` false), "Back to …" looks enabled and does nothing, with no reason. It fails closed (the rail's step 3 and Mint's reason remain). Fix: add `in property <bool> bar-back-enabled` to `CreateBridge`, set it from `back.enabled` in `create_round.rs` `draw`, and bind `enabled: CreateBridge.bar-back-enabled` on that IceButton. It owes a RED row (a Not before date passing at step 5, Back reported disabled) seen to fail first.

## xr-2026-11-11-s17-n1
- Tier: xhigh whole-code review 2026-11-11 slice 17 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after rw-6)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s17-rw-mr-gui-rest.md` (N-1)
- Owed: `crates/mr-gui/ui/round/create.slint:1641`: `SeedBlock`'s `words-open` is per element, and `sync_seed_blocks` updates in place. After a seed above is removed, the words disclosure's open or closed state stays with the position, not the seed, so S5-5 "keeps it open or closed as it was" holds only for a letter change. Display only. Fix: keep the open state in the model row, or redraw moved rows as rw-6's `drop_moved` does.

## xr-2026-11-11-s17-n2
- Tier: xhigh whole-code review 2026-11-11 slice 17 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after rw-6)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s17-rw-mr-gui-rest.md` (N-2)
- Owed: `crates/mr-gui/src/wizard.rs:134-138`: `pick_preset(i)` indexes `Preset::ALL`, not the drawn `draft.presets[i].preset`. The two lists share an order today, so it is correct, but a filtered or reordered preset list would pick the wrong preset. Fix: index the drawn list (stand-in screen).

## xr-2026-11-11-s17-n3
- Tier: xhigh whole-code review 2026-11-11 slice 17 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after rw-6)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s17-rw-mr-gui-rest.md` (N-3)
- Owed: `crates/mr-gui/src/dashboard.rs:189-191`: a stand-in notice ("Stand-in: this action arrives with plan A2.") is cleared only on a profile change, so it stays under later, unrelated actions. Fix: clear it on the next action (stand-in screen).

## xr-2026-11-11-s17-n4
- Tier: xhigh whole-code review 2026-11-11 slice 17 @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch (after rw-6)
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s17-rw-mr-gui-rest.md` (N-4)
- Owed: `crates/mr-gui/src/launcher.rs:180-184` with `crates/refugium-view/src/texts.rs:31`: with no DISPLAY or WAYLAND_DISPLAY, the start failure says "To see why, run mr-gui --diagnostic from a terminal.". That command's output names the cause only as the Debug line `library check: LibCheck { session: None, … }`. The plain sentence "No DISPLAY or WAYLAND_DISPLAY: no window can open." is printed only by `--check-libs` (`libcheck.rs:162-164`). Fix: under `--diagnostic`, also print `libcheck::report(&libs)`.

## xr-2026-11-11-s17-n5
- Tier: xhigh whole-code review 2026-11-11 slice 17 verification @5fb33a1b (Nit, unfixed)
- Status: deferred-minor
- Owning phase: rw-6 (Create's on-screen fields follow the model), inline
- Source: refugium-coordinator `coordinator/agent-reports/xr-2026-11-11-s17-verify.md` (open question); grade `coordinator/agent-reports/xr-grade-rw-2.md`
- Owed: `crates/mr-gui/tests/create_round_behaviour.rs:415` calls STOP 8 "PROVISIONAL, option C", but `design/FOLLOWUPS.md:723` records it ratified by Brian 2026-10-20. Fix: drop "PROVISIONAL" from the comment (comment only).

## xr-create-entry-r1-m5

- Tier: review r1 of FIX_xr_create_entry_shapes (Minor, test gap, unfixed)
- Status: deferred-minor
- Owning phase: rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-create-entry-r1.md` (M-5)
- Owed: `write_shapes` closes the file (`drop(f)`) before `remove_file` so that Windows can remove it (`crates/refugium-view/src/create/run.rs`), and no test tries that: the B2 row `xr_s10_shapes_write_fails_after_create_leaves_no_file` is `#[cfg(unix)]` (`ulimit -f` has no Windows twin). Fix: a row that makes a write fail on Windows and lists the temporary folder.

## xr-create-entry-fold-scoped-minors

- Tier: scoped re-review of the FIX_xr_create_entry_shapes fold (3 Minor, 2 Nit, unfixed)
- Status: deferred-minor
- Owning phase: rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-create-entry-fold-scoped.md` (M-1, M-2, M-3, N-1, N-2)
- Owed: M-1 and M-2: the gate header and this FIX's section 9 say the misspelt-name check covers the three child-running rows; it plants two of them (not `xr_s10_red_shapes_unwritable_path_line`). M-3: the direct-change assertion checks seat 0 only. N-1: section 8 says "The two B rows" print a second panic line, while three rows run a child. N-2: the gate header's first line no longer names the FIX file.

## xr-create-entry-s1-m2

- Tier: whole-diff review s1 of rw#111 (Minor, pre-existing, outside the diff, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-create-entry-s1.md` (M-2)
- Owed: `crates/refugium-view/src/create/mod.rs:2431` (`choose_seat_seed`): Guided's rule that two seats may not take the same seed is not applied to seats chosen in Advanced and then carried into Guided. Probe p07: B,B,G,P stays in Guided after a direct Advanced -> Guided change at the base, and the same after a Build my own visit at the head.

## xr-create-entry-s1-n1

- Tier: whole-diff review s1 of rw#111 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-create-entry-s1.md` (N-1)
- Owed: `crates/refugium-view/src/create/mod.rs:796` and `:3262`: with the model alone, after a repaired temp folder and a successful Mint, `path_line` still reads "... so mr was not asked and nothing was minted ..." until the next path call (`path_text` is cleared only by `changed(true)` and `finish_path_call`). mr-gui's node-change path call (`crates/mr-gui/src/create_round.rs:566-575`) clears it on screen, so nothing wrong is shown, but no row pins that. Fix: clear `path_text` in `take_result` (`mod.rs:3584`) when a Mint gives a result, or add a row on the mr-gui side.

## xr-create-entry-s2-n1

- Tier: whole-diff review s2 of rw#111 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-create-entry-s2.md` (N-1)
- Owed: Section 7 prints sed lines for PN1, PN3, PM2 but not PN2 (it is only in the gate script); a reader reproducing the "four more plants" by hand cannot. Fix wording: add to the code block `sed -i '/Back from Build my own: the Preset seats it kept/,/self\.preset = Some(p);/ s/if self\.entry == Entry::BuildMyOwn {/if true {/' crates/refugium-view/src/create/mod.rs` (the gate's PN2 program; ran `ok` in the gate).

## xr-create-entry-s2-n2

- Tier: whole-diff review s2 of rw#111 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-create-entry-s2.md` (N-2)
- Owed: Gate default BASE is 569889ab while the head's base is b45fdf86 (merge); the blocks apply to both (checked: identical crates/), so the printed command still works. Informational.

## xr-create-entry-fold-s1-m1

- Tier: scoped review of the s1 fold of rw#111 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-xr-create-entry-fold-s1-scoped.md` (M-1)
- Owed: (stale expected output, design/FIX_xr_create_entry_shapes.md:863-864): section 9 still says "`red`: the seven rows each fail ... and the eighth passes", "`ok   GREEN the eight rows: 8 passed`" and "nextest `1057 tests run: 1057 passed (5 slow), 16 skipped`". The gate prints `GREEN the nine rows: 9 passed`; the proof tree ran `1058 tests run: 1058 passed (3 slow), 16 skipped`. Fix: L863 "the eight rows each fail for the reason in section 7, and the ninth passes"; L864 "`ok   GREEN the nine rows: 9 passed`" and "`1058 tests run: 1058 passed (3 slow), 16 skipped`". The commands as printed pass; only the expected text is wrong.

## xr-create-entry-fold-s1-m2

- Tier: scoped review of the s1 fold of rw#111 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-xr-create-entry-fold-s1-scoped.md` (M-2)
- Owed: (no gate plant for the new line): no proof-stage plant reverts the `unwrap_or_default` line, so the gate's own stages never show the leaked-tick assertion (L679) fail; the red stage sees only the earlier assertion. The mutation gate (22 caught) covers the line, and by hand, reverting it makes the row fail at L679 with `left: ['F']`, `right: []`. Fix: add a plant PA3 with sed `s/self\.first_words = self\.bmo_first_words\.take()\.unwrap_or_default();/if let Some(kept) = self.bmo_first_words.take() { self.first_words = kept; }/` (the same revert I applied) and `expect_fail "A: Preset ticks leak into Build my own" pa3 'a Preset first-word tick shows in Build my own after a load'` on `$R_A6`.

## xr-create-entry-fold-s1-m3

- Tier: scoped review of the s1 fold of rw#111 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-xr-create-entry-fold-s1-scoped.md` (M-3)
- Owed: (approval wording, FIX L25 and L872): s1's N-2 gave "The text is approved by Brian (coordinator ruling)."; the fold wrote "approved by Brian (2026-11-12)", a date nothing in this scope records. Fix: use "(coordinator ruling)" in both places.

## xr-create-entry-fold-s1-n1

- Tier: scoped review of the s1 fold of rw#111 (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-xr-create-entry-fold-s1-scoped.md` (N-1)
- Owed: the gate header (L8-10) says the leaked tick is "shown by the row at the head before the GREEN change"; that holds only for the RED commit 4053195, not for any gate stage (same root as M-2).

## rw-changelog-stale-pin

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/recon-rw-pin-bump-3815bb4e.md` (section 1)
- Owed: `CHANGELOG.md:8-9` says the wallet links `mr-codec` at `93643997`; the pin is `3815bb4e` after design/FIX_mr_codec_pin_3815bb4e.md. Fix: replace "at `93643997` (pinned in `Cargo.lock`)" with "by git rev (pinned in `Cargo.lock`)".

## rw-classic-warning-shapes-keywords

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (I-1)
- Owed: from mr-codec 3815bb4e, an Advanced refuge with the classic Slot table gets mr's warning "`slots classic` repeats rows on this template: ... `slots none` gives one slot, and `slots FILE` a table whose rows differ" on step 5; the GUI has the Slot table pills none and classic and no slot-table file, as the preset path's "`--slots` a table" already has none. Decide whether the Minted screen glosses these keywords (a legend line in the placeholder-legend style) or shows the warning as it is.

## rw-pin-3815bb4e-r1-m1

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-1)
- Owed: section 3 limits itself to quoted text in `-` lines and leaves out lost_text.rs (mr.diff L1430-1490: the `--held` value, "counted as gone", "at least N"). rw never calls `api::lost` (its `mr_codec::api` calls are create, address, verify and export), so these texts are unreachable; section 3 does not say so. Not fixed.

## rw-pin-3815bb4e-r1-m2

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-2)
- Owed: item 4b says "rw has no root-mode path", which is not true: the mr-gui Sitting has root cores (`crates/mr-gui/src/sitting/root.rs:10-13`). The real reason is that rw's `CreateRequest` never sets `root` (`create/run.rs:154-193`). Not fixed.

## rw-pin-3815bb4e-r1-m3

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-3)
- Owed: item 5 says "Whether and where rw shows it was not run"; it can be settled by reading: rw sets no `min_lead` and passes no chain, so the printed command is unchanged in rw. Not fixed.

## rw-pin-3815bb4e-r1-m4

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-4)
- Owed: the sentence "These are reached through `api::create` and `api::address`/`export`" after item 6 is too broad. Only the classic warning and the no-fingerprint text can be reached from rw; the `--shapes` block 0 refusals, `ListedFingerprintNoSeat` and `LetterNotComparedNoFingerprints` cannot (rw numbers seats in plane, path and person order, `create/menu/derive.rs:34-63`; it writes letters only, `create/mod.rs:2903-2920`; its `CreateRequest` sets neither `--no-fingerprints` nor a chain, `create/run.rs:154-193`). The block 0 refusals need not be pasted in full, but item 6 does not say they are unreachable. Not fixed.

## rw-pin-3815bb4e-r1-m5

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-5)
- Owed: item 3 describes the changed bag lines only; it also changes the kit notes (`print_kits`, `kit_views`, mr.diff L289-300 and L489-497). With rw's identity numbering there is no visible change; item 3 does not say so. Not fixed.

## rw-pin-3815bb4e-r1-m6

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-6)
- Owed: section 6 calls a subset of the repo's CI commands "the full gate"; its printed bare `scripts/regtest.sh` exits at once with its usage line (it needs the Core directory), and the list leaves out the `sitting` nextest and clippy, the doc tests, the `codec-check.sh` and `sitting-feature-check.sh` self-tests and `ci/code-docs-check.sh`. Fixed in `design/FIX_mr_codec_pin_3815bb4e.md` by the I-2 block of its section 6 (fold e258d583); no action owed.

## rw-pin-3815bb4e-r1-m9

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (M-9)
- Owed: rw's `SEEDS_YOU_HOLD` legend (`create/texts.rs:554-563`, SPEC_ui_refugium_wallet.md:4931-4933, "the seed words ... of whoever runs the command") now sits on the step 5 panel beside mr's narrower gloss (no seed with its own passphrase). It is not contradictory, but a holder who reads only the legend may put a passphrase seed in `--seeds`. File it for the legend's next fold. Not fixed.

## rw-pin-3815bb4e-r1-n2

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (N-2)
- Owed: the grep printed in section 3 has no hit in `create/texts.rs` (the phrase breaks across L546-547), yet the text after it reads as if `texts.rs:556-561` were a hit. Not fixed.

## rw-pin-3815bb4e-r1-n3

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-r1.md` (N-3)
- Owed: section 8 step 2's "apply `fix-D-pin` (run `cargo update -p mr-codec` rather than editing the lock by hand ...)" reads two ways. The review's wording: "edit the three `Cargo.toml` lines of section 1, run `nix develop .# -c cargo update -p mr-codec`, and check that `git diff Cargo.toml Cargo.lock` equals `fix-D-pin`." Not fixed.

## rw-pin-3815bb4e-wd-s1-m1

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw-pin-3815bb4e-s1.md` (M-1)
- Owed: `design/FIX_mr_codec_pin_3815bb4e.md:250` (item 6) says an Advanced refuge whose Slot table pill is classic gives "one more amber warning" on step 5's Minted screen; it gives one per repeating classic shape (two locked classic refuges show two, `shape 0: ` and `shape 1: `), and none where mr refuses (two or more lock-holding paths: no warning once the reorder consent is set). Design text, not holder-visible. The review's wording: "so step 5's Minted screen shows one more amber warning for each classic refuge whose rows repeat (`shape k: ` before it on a card of two or more refuges)". Not fixed.

## rw-pin-3815bb4e-wd-s2-m1

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw-pin-3815bb4e-s2.md` (M-1)
- Owed: `crates/refugium-view/tests/create_menu.rs:7221-7243`: the row `s4_advanced_classic_refuge_warns_repeated_rows` reads mr's stderr only; the PR body's "a new `slots classic` warning on step 5" is not checked through rw's panel or `warning_lines` (the line is shown there only if the panel carries it). Not fixed.

## rw-pin-3815bb4e-wd-s2-m2

- Tier: rw mr-codec pin bump to 3815bb4e (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw-pin-3815bb4e-s2.md` (M-2)
- Owed: `crates/refugium-view/tests/create_round.rs:6522-6523` and `:6526`: the `out` and `save_text` assertions of `step5_verify_line_glosses_seeds_you_hold` are the same panel lines, so the third assertion adds nothing over the second. Not fixed.

## rw-pin-3815bb4e-wd-s2-n1

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw-pin-3815bb4e-s2.md` (N-1)
- Owed: `design/agent-reports/build-mr-codec-pin-3815bb4e.md` says "87 lines copied"; the file gained 88 (a blank separator line). Not fixed.

## rw-pin-3815bb4e-fold-n1

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-fold-scoped.md` (N-1)
- Owed: `design/FIX_mr_codec_pin_3815bb4e.md:60` says "section 7's FOLLOWUPS entry" (singular); section 7 holds 11 entries. The review's wording: "section 7's FOLLOWUPS entries". Not fixed.

## rw-pin-3815bb4e-fold-n2

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-fold-scoped.md` (N-2)
- Owed: `design/FIX_mr_codec_pin_3815bb4e.md` section 8 step 1 says "section 2b's row"; the block label is `fix-R-row-2`. The review's wording: "apply `fix-R-row` and `fix-R-row-2`; both RED lines". Not fixed.

## rw-pin-3815bb4e-fold-n3

- Tier: rw mr-codec pin bump to 3815bb4e (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/review-fix-rw-pin-3815bb4e-fold-scoped.md` (N-3)
- Owed: `design/FIX_mr_codec_pin_3815bb4e.md` plant table row 2 says "(row applied)"; the document now has two rows. The review's wording: "(row `fix-R-row` applied)" (the logged run used one row). Not fixed.

## xr-consent-override-lockup-promise

- Tier: xr-consent-override-line (product decision owed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-advanced-reorder-slot.md` (D-2, D-3, open question)
- Owed: `design/SPEC_ui_refugium_wallet.md` §8.3 promises `lockup_slot` and `lockup_no_window` ticks, but no request rw builds can draw mr's lock-up refusals today (rw writes only `slots none` or `slots classic`, and classic rows add no lock-up). Since xr-consent-override-line both ticks are offered when mr names them (row `s4_override_lockup_consents_offered`, through a test rows file). Decide whether §8.3 says the two are unreachable today or keeps them for a later custom Slot table. Not decided.

## xr-consent-override-dashboard-consent-now

- Tier: xr-consent-override-line (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-advanced-reorder-slot.md` (section 4, interaction)
- Owed: the dashboard's hand-out "consent now" (`design/SPEC_ui_refugium_wallet.md:4143-4146`, `crates/refugium-view/src/dashboard/mod.rs:246-261`) is fixture-only today. When it becomes real, its refusal-kind detection must read mr's `override: ` line as well as the `mr: ` line (the rule of §8.3). Not fixed.

## xr-consent-override-wd-m1

- Tier: xr-consent-override-line (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-consent-override-line.md` (M-1)
- Owed: `crates/refugium-view/src/create/mod.rs:3662-3665`: no row pins the prefix and the space of `starts_with("override: ")` (the plants `starts_with("override:")` and `contains("override: ")` pass all four `s4_override_*` rows); equivalent on real mr output, so only a unit test on a synthetic panel could pin it. Not fixed.

## xr-consent-override-wd-m2

- Tier: xr-consent-override-line (Minor, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-consent-override-line.md` (M-2)
- Owed: `crates/refugium-view/tests/create_menu.rs` (`OverrideRows::create`): the rows-file path is written unquoted into the `slots ` line; a `CARGO_TARGET_TMPDIR` holding a space may fail to parse, and the row would then fail for a reason other than the one it names. CI paths hold no space. Not fixed.

## xr-consent-override-wd-n1

- Tier: xr-consent-override-line (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-consent-override-line.md` (N-1)
- Owed: `crates/refugium-view/tests/create_menu.rs`: the four `s4_override_*` rows keep their `eprintln!("PANEL ...")` debug prints (noise only). Not fixed.

## xr-consent-override-wd-n2

- Tier: xr-consent-override-line (Nit, unfixed)
- Status: deferred-minor
- Owning phase: xr-2026-11-11 rw minors batch
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-xr-consent-override-line.md` (N-2)
- Owed: no row shows that a refusal naming no consent offers no tick after the fix; the review argued it from the flag names and did not run it. Not fixed.

## monkey-f1-parley-cluster-cap

- Tier: mr-gui monkey F1 (Minor, unfixed)
- Status: deferred-minor
- Owning phase: the Slint 1.19 upgrade (parley 0.12)
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-monkey-findings.md` (F1); triage `coordinator/agent-reports/triage-rw-monkey-findings.md` (F1)
- Owed: one grapheme cluster of 256 or more characters panics `parley-0.11.1/src/shape/mod.rs:270` ("attempt to add with overflow", a u8 `map_len`) in any build with overflow checks on (test, dev); with 255 Arabic marks it is instead the `debug_assert_ne!(glyph_len, 0)` at `parley-0.11.1/src/layout/data.rs:947`. The installed and shipped builds use `[profile.release]` (overflow checks off): no panic, at worst another font for that cluster. After the length rule (UI §4.6.1) a name field (200 characters) cannot hold such a cluster; a one-line value field (4,096), a multi-line field (16,384) and any text shown from a working file or a node message still can. Fixed by parley 0.12 (no `map_len`), which Slint 1.19 requires; with that upgrade replay `crates/mr-gui/tests/monkey_findings/parley-cluster-overflow.log` (on rw#115) clean and add a row that types one letter plus 255 U+0301 into a field and shows the same in a read-only block, both GREEN with overflow checks on. Not fixed.

## monkey-f2-open-over-long

- Tier: mr-gui monkey F2 (Minor, unfixed; residual of the length rule)
- Status: deferred-minor
- Owning phase: save/load after v0
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-monkey-findings.md` (F2, ruling 3)
- Owed: the length rule runs on an edit only. A value over its class's limit already in a working file (one saved before the rule, or a file made by hand with its password) opens as saved: `crates/refugium-view/src/create/draft.rs:528,549,616` read names as stored, with no length check. Measured on the unfixed code: Open of a file holding a 100,000-character name takes about 10 ms and clearing it through the model is immediate, but the step-2 glance then is about 40,000 px tall, no "Name" field is in a 40,000 px window, and Slint's software renderer overflows its i16 coordinates (`euclid-0.22.14/src/length.rs:201`, a panic with overflow checks, a silent wrap without). Product question for Brian: keep "opens as saved", or clear each over-limit value on Open with the length rule's text under its field. Not fixed.

## monkey-f2-accessibility-walk

- Tier: mr-gui monkey F2 (Minor, unmeasured)
- Status: deferred-minor
- Owning phase: v1 ship prep (accessibility pass)
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-monkey-findings.md` (F2, 2(c))
- Owed: the monkey's multi-second stall at 10,000 characters is Slint's element walk (`i-slint-backend-testing-1.18.1/search_api.rs:374-377` `is_visible()` per item), not the drawn frame (2066x3000 software-renderer frames stay under 0.1 s at 30,000 characters). AccessKit's tree build makes the same calls (`i-slint-backend-winit-1.18.1/accesskit.rs:761-772`) while an accessibility client is attached. Measure one action with a screen reader attached, on a 4,096-character one-line value and a 16,384-character multi-line value (the length rule's limits); if either takes over 1 s, lower that limit or file it upstream. Not measured.

## monkey-f2-secret-field-length

- Tier: mr-gui monkey F2 (Minor, unfixed)
- Status: closed, by this PR (limit 100 characters)
- Owning phase: save/load after v0
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-monkey-findings.md` (F2, reach)
- Owed: the length rule covers every `GuardedField`; the Save and Open dialogs' password fields (`crates/mr-gui/ui/round/save_dialog.slint:110`, their own `TextInput`) and the Sitting window's field (`crates/mr-gui/ui/sitting.slint:108`, `sitting` feature) have none. zxcvbn scores the first 100 characters only. Decide a limit for them (with their own text: a password field never echoes its value). Not fixed.

## monkey-f3-multiply-overflow

- Tier: mr-gui monkey F3 (not reproduced)
- Status: closed
- Owning phase: none (the monkey's long run watches for a repeat)
- Source: refugium-coordinator `coordinator/agent-reports/grade-rw-monkey-findings.md` (F3); triage `coordinator/agent-reports/triage-rw-monkey-findings.md` (F3)
- Owed: nothing now. "attempt to multiply with overflow" at `core/src/iter/traits/accum.rs:204` was seen once (seed 1180) and not again in 56 reruns, a 5,000-action run and a 500-action run; candidates (`zxcvbn-3.1.1/src/scoring.rs:272-273` factorial, `mr-codec` `plates.rs:1634`) not shown reachable. A repeat prints its seed, action and full backtrace (`crates/mr-gui/tests/monkey.rs:624-640` on rw#115, `Backtrace::force_capture`); reopen with that backtrace.
- Closed: not reproduced (grade 2026-11-13).

## field-length-wd-m3

- Tier: mr-gui field length rule (Minor, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-field-length.md` (M-3)
- Owed: `crates/mr-gui/src/round_fields.rs` `class_of` maps every number but 1 and 2 to `Line` (`_ => Line`), so a mistyped class number silently gets the 4,096 limit on a name field. Not reachable today: the only caller passes 0, 1 or 2 (`crates/mr-gui/ui/parts.slint:417`). No row passes an out-of-range number. Not fixed.

## field-length-wd-m4

- Tier: mr-gui field length rule (Minor, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-field-length.md` (M-4)
- Owed: `crates/mr-gui/tests/field_length.rs`: the one-line fields other than the Restore digest and the parts window (Send, Save to, Open from, Port, Cookie file, seat check, Create path numbers) have no row of their own and rely on the default class; a `holds-name` or `multi-line` added to one of them by mistake is not seen (it would give a smaller limit, not a wrong text). Not fixed.

## field-length-wd-n1

- Tier: mr-gui field length rule (Nit, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-field-length.md` (N-1)
- Owed: `crates/mr-gui/tests/field_length.rs`, first row, step 3 (the 100,000-character paste): `has_label(LINE_TEXT)` already holds from step 2 and adds nothing; the `field == ""` assert carries the step. Not fixed.

## field-length-wd-n2

- Tier: mr-gui field length rule (Nit, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-field-length.md` (N-2)
- Owed: `crates/mr-gui/ui/parts.slint`: the comment on `FieldEdit.accepted` has an 86-character line; the file's other comments wrap at about 80. Not fixed.

## monkey-wd-m1

- Tier: mr-gui monkey test (Minor, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-monkey.md` (M1)
- Owed: `crates/mr-gui/tests/monkey.rs` (`Job::spawn`): `remove_dir_all(&sand)` runs before the walk only, so every walk leaves `target/tmp/monkey-sandbox/<pid>-<seed>-<n>` behind (415 directories, 1.6 GB after about 25 runs). Remove the sandbox after a passing walk in `run_all`, keep it on failure. Not fixed.

## monkey-wd-m2

- Tier: mr-gui monkey test (Minor, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-monkey.md` (M2)
- Owed: possible nondeterminism under load, not confirmed in the spawn environment: replaying one logged prefix (seed 10, first 1608 actions, `monkey_walk` run directly in 4 fresh HOMEs at once) ended in 3 of 4 with `1 found nothing to act on` and in 1 of 4 with `122 found nothing` (the node shown as "No node set up" rather than the scripted synced one). If real, `monkey_default_run`'s `again` equality assertion can flake and a printed replay may not reproduce. Confirm with 20 concurrent spawn-environment replays. Not fixed.

## monkey-wd-m3

- Tier: mr-gui monkey test (Minor, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-monkey.md` (M3)
- Owed: `crates/mr-gui/tests/monkey.rs`: `Real::new` (connect, `prepare`, settle) runs before the panic hook and the watchdog exist, so a stall there has no cap, and there is no nextest or job timeout (a panic there still fails, but without seed or action). Install the hook and a prepare cap first. Not fixed.

## monkey-wd-m4

- Tier: mr-gui monkey test (Minor, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-monkey.md` (M4)
- Owed: `crates/mr-gui/tests/monkey.rs`: a walk killed by a signal or abort (stack overflow, double panic) prints `seed N exited None:` and its stderr but not the action; only `actions.log` names it, and that branch does not print its path. Print the `actions.log` path and its last line there. No plant was run. Not fixed.

## monkey-wd-n1

- Tier: mr-gui monkey test (Nit, unfixed)
- Status: deferred-minor
- Owning phase: crash testing part 2 (mr-gui monkey) follow-ups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-mr-gui-monkey.md` (N1)
- Owed: `design/agent-reports/build-mr-gui-monkey.md` line 7 says "Not pushed", and the replay commands under Findings use `/scratch/cache/wt-rw-monkey/...` paths, stale once the PR exists; use repo-relative paths. Not fixed.

## regtest-port-race-m2

- Tier: rw regtest harness (Minor, unfixed)
- Status: deferred-minor
- Owning phase: rw regtest harness follow-ups
- Source: `coordinator/agent-reports/review-rw-regtest-port-race.md` (M2)
- Owed: a half-bound port collision (IPv6 bound, IPv4 foreign) is not retried and gives an auth error (Task 4); fails closed; needs a collision of one address family only.

## regtest-port-race-m3

- Tier: rw regtest harness (Minor, unfixed)
- Status: deferred-minor
- Owning phase: rw regtest harness follow-ups
- Source: `coordinator/agent-reports/review-rw-regtest-port-race.md` (M3)
- Owed: a failed row leaves its datadir and now a `.stderr` in the fix (same as base for the datadir).

## regtest-port-race-n1

- Tier: rw regtest harness (Nit, unfixed)
- Status: deferred-minor
- Owning phase: rw regtest harness follow-ups
- Source: `coordinator/agent-reports/review-rw-regtest-port-race.md` (N1)
- Owed: comment "writes the cookie only after it has bound its RPC port" is true only for at least one of the two RPC binds (see M2); say "after it has bound an RPC port".

## reopen-r1-m1

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (M1)
- Owed: D2's rationale says "The card does not depend on the tip". It does: the request carries height and time (run.rs:180-183), and a Build my own Not before in Blocks mode is `height + n` (path.rs:577). Harmless, because the tip is stored. Say "The card and its kit notes depend on the tip".

## reopen-r1-m2

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (M2)
- Owed: The FIX does not say that 0x0002 and 0x000A stay out of `setup_work`'s key (model.rs:1360-1369, as the kit notes do), nor name the existing guards that catch a key holding them: `sl5_change_after_mint_new_item` (the "p5-change-none" leg) and `slp5_remint_same_card_later_tip_writes_nothing`. Add one D14 sentence and a "plausible wrong build" bullet.

## reopen-r1-m3

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (M3)
- Owed: The shapes file can fail to be written (`SHAPES_FILE_TEXT`, run.rs:112-115), for example when the temp folder is full. T31 then names the wrong cause (this version cannot make the plate again); a reopen works once there is space. On that refusal, show `SHAPES_FILE_TEXT` in the message line instead of T31 and keep Continue enabled. This is a holder text and needs a ruling.

## reopen-r1-m4

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (M4)
- Owed: `sl5_continue_opens_plate_plan` asserts "`save_text()` equals the 0x0009 text" for the preset only; its BMO leg reads "step 6". State that the BMO leg asserts the same kit-notes equality.

## reopen-r1-m5

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (M5)
- Owed: S4/D3 do not say that the replay skips Mint's gate (`mint_gate`: other-cards tick, first-word ticks, key records, node; mod.rs:3430-3452). A first save made after the Mint can hold an unticked first word (a tick leaves the card). Add "without Mint's gate" to D3.

## reopen-r1-m6

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (M6)
- Owed: Whether 0x000A joins `KNOWN_KINDS` (file.rs:711-721) is not stated. Harmless today, because no save rewrites a kind-3 item. State "0x000A joins `KNOWN_KINDS`, as 0x0009 did".

## reopen-r1-n1

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (N1)
- Owed: T30 with a setup that has no name record (`setup_row`'s fallback "Finished setup") reads "Finished setup is minted, and no engraving...". Every Mint writes a name record, so this is unreachable in practice.

## reopen-r1-concern

- Tier: save/load v0 (mr-gui), Design concern (ungraded), unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-fix-gui-reopen-unengraved-r1.md` (Design concern)
- Owed: Nothing ever stops the question: after Continue and a change, after old-build Restore plates, or after engraving outside the app, the setup asks at every open until the Engrave spec's FOLLOWUP (`reopen-unengraved-engrave-progress`) lands.

## reopen-unengraved-engrave-progress

- Tier: save/load v0 (mr-gui)
- Status: deferred
- Owning phase: the Create Engrave step's spec
- Source: design/FIX_gui_reopen_unengraved.md D10
- Owed: decide how engraving progress, per plate, is recorded on a finished setup, and when such an item stops asking T30 (the kept 0x0002 and 0x000A go, or a new record says engraving is done)

## reopen-wording-m2

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui GUI-wide rename FIX
- Source: `design/agent-reports/review-wording-reopen-unengraved.md` (M2)
- Owed: "setup" collides with the new texts: the item name "Setup <8 chars>" (T30's `<name>`), the kind "Finished setup", and Restore's button "Watch this setup" (restore/texts.rs:30). T30 reads "Setup 1a2b3c4d is minted, ..." until the rename lands.

## reopen-wording-m3

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-wording-reopen-unengraved.md` (M3)
- Owed: "Open in Restore to watch its wallet" does not say that Restore then asks for each seat's mk1 plate (step 3, Plates; restore/texts.rs:20-21). A holder who has not made the plates yet is stopped on step 3. Optional: T30 "... or open it in Restore, with its plates, to watch its wallet?" (a wording point for Brian).

## reopen-wording-m4

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved build
- Source: `design/agent-reports/review-wording-reopen-unengraved.md` (M4)
- Owed: "minted" is the Create rail's own word ("Check and mint"); an heir who never used Create may not know it. The review requires no change (the default button leads back to that rail); recorded in case a later wording pass wants a plainer word.

## reopen-s1-m1

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M1)
- Owed: Where `crates/refugium-view/src/saveload/items.rs:216-241` (`continuation`); `create/mod.rs:3755-3770` (`consent_offers`), `create/run.rs:186-196` (`Inputs::request`). `continuation` accepts consents bit 4 (`hot_cold_seed`) on a preset's setup: Plate plan opens with kit notes equal and a ticked `hot_cold_seed` that `consent_offers` never shows for a preset, so the holder cannot untick it, and `Inputs::request` sends it on every later Mint of the session. Hand-edit only. Fix: in `continuation`, return `None` when the byte ticks a consent the draft's entry and level cannot offer (bit 4 with `Entry::Preset`; bits 0 to 3 at `Level::Guided`).

## reopen-s1-m2

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M2)
- Owed: Where `design/FIX_gui_reopen_unengraved.md` D3 "why". A hand-edited 0x0002 that changes only people's names (probe `name-Ben-to-Bob`) is accepted with card, digest and kit notes equal; Plate plan's kit titles (D15) then differ from the Mint's. Inherent: the kept draft is the only record of the names. Fix: say so in D3's "why" so no reader takes D3 as covering kit titles.

## reopen-s1-m3

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M3)
- Owed: Where `crates/refugium-view/tests/save_file.rs` `sl5_damaged_setup_opens_plates`. It has no "two 0x0002 records" leg, though D1 says "exactly one of each"; probe `two-drafts` opens Restore on step 3 with no question (correct). Fix: add the leg so a mutant of `only_record` for kind 2 is caught.

## reopen-s1-m4

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M4)
- Owed: Where the consents-byte validity test in `crates/refugium-view/tests/save_file.rs`. It uses only 0x20 (bit 5); bits 6 and 7 share the mask but have no row. Fix: add a 0x80 leg.

## reopen-s1-m5

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M5)
- Owed: Where `crates/refugium-view/tests/save_file.rs` `sl5_reopen_asks_first`. It asserts only `reopen_question().is_some()`, yet the FIX coverage map credits it with "T30, the name"; the filled text is pinned only in the GUI row. Fix: add `assert_eq!(session.reopen_question().unwrap(), texts::fill(texts::T30, &[("name", <the setup's name record>)]))`.

## reopen-s1-m6

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M6)
- Owed: Where `sl5_continue_opens_plate_plan`'s dated leg. It sets the live clock before Continue, but `replayed` returns the model at the stored clock, and no assertion runs after a redraw's `set_now(live)` (`create_round.rs:1771`). Fix: after Continue, `create.set_now(*live_clock)` then the same asserts (minted, step, `begin_save_with` None, file unchanged).

## reopen-s1-m7

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (M7)
- Owed: Where FIX D4 and the dated leg. The dated leg lands on step 6 with the same card, but after the live clock is set again (NOW + 2 days) the rail reads steps 1 to 3 open and 4 to 10 closed while `current_step()` stays 6, and `open_step(4)` is false. A live session crossing the same date does the same (existing D3 precedent), but neither D4 nor the row says what the rail shows. Fix: add one sentence to D4 ("a setup whose dates have passed opens on its step with the rail as a live session past that date shows it") and an assert of the rail in the dated leg.

## reopen-s1-n1

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (N1)
- Owed: Where `crates/refugium-view/src/saveload/items.rs` `continuation`. It does not check the tier of 0x000A or 0x0002 (D2 says home tier 2); a tier-1 record is accepted. Harmless (a tier is a home, not a meaning). Fix: note only.

## reopen-s1-n2

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s1.md` in the coordinator repo (N2)
- Owed: Where `crates/refugium-view/src/create/replay.rs:54-56` `u64_at`. It returns `Option` with `?` though the length check above makes every slice exist. Style only. Fix: plain slicing, no `Option`.

## reopen-s2-m1

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s2.md` in the coordinator repo (M1)
- Owed: Where `continuation()` and SPEC §SL-11. It requires more than the spec's can-continue sentence (valid UTF-8 single 0x0004/0x0005/0x0009 records, Restore loads); fail closed, harmless. Fix: add one clause to §SL-11 or note it in FIX D1.

## reopen-s2-m2

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s2.md` in the coordinator repo (M2)
- Owed: Where FIX D12 ("old builds open the new file in Restore"). It has no executable row; it is reasoned from 02fa78a only. Fix: a row run against an old build, or a recorded probe.

## reopen-s2-n1

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui reopen-unengraved follow-ups
- Source: `agent-reports/whole-diff-reopen-unengraved-s2.md` in the coordinator repo (N1)
- Owed: Where the plant-proof rows in `crates/refugium-view/tests/save_file.rs`. They would be cheaper as unit tests of `MintReplay::{to_bytes,from_bytes}` inside replay.rs (cfg(test)) than as file edits. Style only.

## bmo-scroll-wd-m1

- Tier: BMO step 4 scroll (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: BMO step 4 scroll follow-ups (fix/bmo-step4-scroll)
- Source: `agent-reports/whole-diff-bmo-tick-scroll.md` in the coordinator repo (M-1)
- Owed: the `+ steps.padding-bottom` term of content-height is not covered. Removing it leaves all 6 rows green and the full mr-gui suite untested for it (create.slint content-height). The claim "the page ends where the step ends including its bottom padding" has no test. Likelihood: fails closed (a missing 32 px of air under the last control; the control stays reachable), so Minor. Fix: in last_control_errors also require `qy + qh - (n.y + n.h) >= 32.0 - 0.5` after the wheel.

## bmo-scroll-wd-m2

- Tier: BMO step 4 scroll (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: BMO step 4 scroll follow-ups (fix/bmo-step4-scroll)
- Source: `agent-reports/whole-diff-bmo-tick-scroll.md` in the coordinator repo (M-2)
- Owed: the narrow term `root.narrow ? steps.y + self.height : 0px` of content-height is not covered anywhere. Removed, the full mr-gui nextest run (347 run: only my own new narrow test fails, as on head, 346 pass, including the screenshot goldens). The term was carried over from main (same expression, now inside the max), so nothing regressed; but nothing would notice a slip. Fails closed (a short step's first line cannot be scrolled to the top). Fix: a test at 600 x 700 on Build my own step 2 that scrolls to the end and asserts the step's title sits at the page's top.

## bmo-scroll-wd-m3

- Tier: BMO step 4 scroll (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: BMO step 4 scroll follow-ups (fix/bmo-step4-scroll)
- Source: `agent-reports/whole-diff-bmo-tick-scroll.md` in the coordinator repo (M-3)
- Owed: both PR texts tests run only on a 1440 px window. bmo_step4_texts_do_not_overlap fixes `n.x > 290.0` (the rail) and a 1440 px width; narrow window layouts of step 4 (< 960 px) are only exercised by my probe (step 4 tick reachable at every width 360-1890 on head; no step 4 overlaps from the Piece change). I-1's test closes this for steps 2 to 4.

## bmo-scroll-wd-n1

- Tier: BMO step 4 scroll (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: BMO step 4 scroll follow-ups (fix/bmo-step4-scroll)
- Source: `agent-reports/whole-diff-bmo-tick-scroll.md` in the coordinator repo (N-1)
- Owed: BMO step 3 (MenuPlane) "Add a refuge here" is not inside the page when the window is 500 px high, at every width, on main and head alike (probe; not in the PR's scope, and 500 high is below the PR's 700/900 rows). File with the coordinator's "other content-height pages" sweep.

## bmo-scroll-wd-n2

- Tier: BMO step 4 scroll (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: BMO step 4 scroll follow-ups (fix/bmo-step4-scroll)
- Source: `agent-reports/whole-diff-bmo-tick-scroll.md` in the coordinator repo (N-2)
- Owed: create.slint comment on `steps-end` ("Where the step ends as laid out.") could say it is read by `content-height`.

## gui-combined-s1-m1

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s1.md` in the coordinator repo (M-1)
- Owed: (close-and-open) save_load.rs:1084-1110 with create_round.rs:2196: window X while the close-and-open question's Save dialog shows asks T15 but hides it (`question_hidden`), so X seems to do nothing; after the dialog's save the stale "Close Refugium Wallet? Your work in Create is not saved." shows over saved work (save line "Autosave is on") and the Open dialog never comes (probe_x_during_open_question_save_dialog). Fails closed; needs the question's Save dialog open plus a window X. Fix: `finish_close` drops a pending question Save first (`after = None`, close the Save dialog as `on_save_cancel` does) so the close question shows at once.

## gui-combined-s1-m2

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s1.md` in the coordinator repo (M-2)
- Owed: (close-and-open) save_load.rs:840-880: an "Open saved work" that waits for a running save goes on after the holder has left the start screen; T32 then shows over Create (probe_open_waits_then_create: route CreateSetup with T32), where §SL-5 says "a modal over the start screen". Fails closed; needs a slow save plus leaving Start inside it. Fix: `on_left_start` clears `ctl.save.opening`.

## gui-combined-s1-m3

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s1.md` in the coordinator repo (M-3)
- Owed: (rename, afadd2a) refugium-view/src/create/texts.rs:275: RAIL_NOTE "what you entered is kept, also through Back to start, until you close Refugium Wallet." is false: the header Close and now the close-and-open question's "Close and open" / "Close without saving" end Create's work with the app still open (each asks first, so nothing is lost unasked).

## gui-combined-s1-n1

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s1.md` in the coordinator repo (N-1)
- Owed: (rename, afadd2a) refugium-view/src/balance/texts.rs:56: "Refugium Wallet (mr) and Bitcoin Core derived different addresses ... a bug in Refugium Wallet": the parenthesis reads as if mr were the app; "Refugium Wallet's mr" or "mr, in Refugium Wallet," says it.

## gui-combined-s2-m1

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s2.md` in the coordinator repo (M-1)
- Owed: (close-and-open) save_dialog.slint:280 `focus-last => { list-go-back.focus(); }`: the item list's Shift+Tab wrap is unpinned; a plant `list-open-another.focus()` leaves all 111 rows green (fold_d_list_default_and_tab_order pins the forward ring, assert_trapped only membership). Fails closed (focus stays inside the list). Ready test: /scratch/cache/whole-diff-gui-combined-s2/fixtexts/s2_list_backtab_wraps_to_go_back.rs (append to save_load_behaviour.rs; GREEN 1 passed, RED with the plant: left ["Open another file", "Delete"] vs ["Go back", "Open another file"]).

## gui-combined-s2-m2

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s2.md` in the coordinator repo (M-2)
- Owed: (close-and-open) save_load.rs close_back: `from_header = false` is redundant (equivalent plant; the window-close path resets it); a comment saying so would help.

## gui-combined-s2-m3

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s2.md` in the coordinator repo (M-3)
- Owed: (close-and-open) save_load.rs ~:376 list_open_another: `delete_row = None` survives a plant; not shown reachable (the T22 modal blocks the button); defensive.

## gui-combined-s2-n1

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s2.md` in the coordinator repo (N-1)
- Owed: PR #123 body's RED/GREEN line still says 1146 / 378 tests; the s1 fold report says 1150 / 382. Stale, not a command.

## gui-combined-s2-n2

- Tier: save/load v0 (mr-gui), Nit, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: `agent-reports/whole-diff-gui-combined-s2.md` in the coordinator repo (N-2)
- Owed: scripts/spec-saveload-gate.sh run bare prints 47-57 failures (it needs FOLLOWUPS_FILE and the spec-gates.sh wrapper); `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-gates.sh` prints "cites 92, trace rows 68, errata 38, tests-that-change 23, stops left 0, build-impact slugs 9: 0 failures".

## g8-close-other-screen-autosave

- Tier: save/load v0 (mr-gui), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui combined GUI PR #123 follow-ups
- Source: coordinator agent-reports/triage-g8-real-eacces-close.md (walk #123 C)
- Owed: Header Close with a Restore item open and unsaved Create input goes to Start; Create's input becomes a new item whose autosave (1 s later) fails on a read-only folder, and the failure shows only in Open saved work's T33 message line. Nothing is lost ("Create a Refugium" brings the work back). Option: Close writes the other screen's input first and asks T36 on failure. Triage: coordinator agent-reports/triage-g8-real-eacces-close.md (RED row and scratch tests /scratch/cache/triage-g8-eacces/scratch-tests.diff). Brian 2026-11-17: follow-up, not a fix now.

## plane-wording-deferred-minors

- Tier: mr-gui plane wording (D24-E37, D24-E38), Minor and Nit, unfixed
- Status: deferred-minor
- Owning phase: backlog
- Source: coordinator `agent-reports/architect-plane-wording-texts.md` (m1, m3, n2), `architect-title-line-texts.md` (F1 to F3) and `architect-title-line-s1.md` (F2, F3)
- Owed: (m1) on a Refugium with several refuges, Receive's "this refuge's Origin epoch" does not say which refuge (refuge 0, SPEC_ui MD23-7); the title line could name it. (m3) until the mr trailer fix lands, rv's trailer copy says "refuge" and `mr address` says "shape" (CLI only). (n2) `round_rail_roman_discs` and `ROMAN` keep their names but assert Arabic numerals. (T-F1) the title's wait reads "wait 409 days", not "wait 15 months": §5.4 never converts blocks to time; months would be a §5.4 change (Figma/wordsmith queue). (T-F2) the title parsers read mr text (`refuge k "…" (shape `, `shape k (id …)`, `member (e, s)`): the deferred mr wording pass must change them in lockstep, with an mr-codec pin bump. (T-F3) `Kept`'s titles decode the card a second time with `read_card_any_network`; a card mr exports and the reader refuses falls back to bare labels. (S-F2) the disambiguator reads "OWNER AND HEIR OR EMERGENCY KEY 2", which can be taken as "key 2". (S-F3) the title widths ignore kerning (+-2%) and line counts above 2 are width ratios, not a Slint render.

## restore-people-and-roles

- Tier: mr-gui Restore, feature, not started
- Status: deferred-minor
- Owning phase: backlog
- Source: coordinator `agent-reports/architect-title-line-s1.md` §2 (Brian 2026-11-17: R later; full track, rw only)
- Owed: an optional Restore step "People and roles" (after Seat checks, before Check) where the holder declares who keeps which seed and as what, so a later one-key path reads its holder's role instead of "heir or emergency key"; a new Restore draft record kind, a spec section in SPEC_ui §12.1 and SPEC_gui_save_load_v0, no mr change. W's `roles_known` hook becomes its per-path role lookup.

## mr-gui-pressed-edge-contrast

- Tier: mr-gui motion (button shades set C), Minor, unfixed
- Status: deferred-minor
- Owning phase: mr-gui-design-rules
- Source: coordinator brief build-mrgui-motion-consolidate.md (walk M1c 2026-11-17)
- Owed: control-edge #5F80AE on button-pressed #2C5288 is 1.94:1 (< 3:1 control floor), transient press state; Brian saw the edge (walk M1c 11-17); pick a pressed edge colour when the design rules doc settles G2

## w2-m-c9-duration

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: Build my own wording review
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-16 (RS C9, coordinator agent-reports/recon-setup-workflow-secret-entry.md C9)
- Owed: older(65535)'s duration reads "about 409 days" (S4), "about 13 months" (DN) and "about 15 months" (IDEA); one block-time convention for every text. No W2 text shows it.

## w2-m-export-next-time

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase A (I1 export)
- Source: design/agent-reports/review-w2-spec-r1.md (M-2); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-6 "the next export time is taken" is undecided (+1 s, or the clock read again, which a fixed test clock returns unchanged). Write "the export time plus 1 s, repeated until the name is free" and a row.

## w2-m-stale-handback-kept

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase A (Mint and staleness)
- Source: design/agent-reports/review-w2-spec-r1.md (M-3); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-9 does not say whether a stale hand-back is kept (and fills the key fields again when an undo makes the plan current) or discarded; "Current" implies kept. Say so, with a row (change, undo: fields filled again, plate states kept).

## w2-m-emergency-person-rule-sites

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W1 small-fix (§W2-23 item 16)
- Source: design/agent-reports/review-w2-spec-r1.md (M-4, N-4); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-23 item 16 names only ST-PP-05; the same "person is its root's" rule is in W1 §8.4 L494, §10 L598, §11.2 step 3 and §14.4 L829-830, and W1 needs a stated rule to recognise `<root person>-emergency`. List every site in the W1 small-fix; its test row name may stay with the W1 plan.

## w2-m-handback-hot-letter

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase B (hand-back read)
- Source: design/agent-reports/review-w2-spec-r1.md (M-5); coordinator agent-reports/architect-w2-spec-r1.md
- Closed by rw#144 fold r1 (architect rw144-i1-i2 Q2): W2-HB-04's list gained "the phone wallet's parent differs", row `w2_handback_hot_parent_differs`.
- Owed: §W2-7 item 4: a hand-edited I2 whose `hot <X>` is not the plan's `hot <L>` (or, for `hot ?`, the hot parent's read letter) is not in W2-HB-04's list; `create` cross-checks the fingerprint, so it fails closed later. Add it to W2-HB-04's list with a row.

## w2-m-phase-d-gate-scripts

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase D
- Source: design/agent-reports/review-w2-spec-r1.md (M-6); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-14 misses the gate scripts that run `--features sitting` or `sitting-feature-check.sh` (scripts/plan-w14s4-gate.sh L118-245, xr-create-entry-fix-gate.sh L270-280, xr-send-change-fix-gate.sh L203-215, w14s4-spec-gate.sh L27, L405) and the ci.yml L251 comment; "its README row" does not exist at b4cd8744. Phase D's plan lists each by grep.

## w2-m-terminal-reap

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase A (spawn)
- Source: design/agent-reports/review-w2-spec-r1.md (M-7); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-6: after the 2-second watch mr-gui "waits no longer" but must still reap the terminal process (a thread that waits and drops the status), else one zombie per spawn. Say so, with a row.

## w2-m-fast-refusal-text

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase A (spawn)
- Source: design/agent-reports/review-w2-spec-r1.md (M-8); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-6: a `sit` refused at once (exit 2, window held) with Enter pressed inside 2 s shows W2-SI-03 "The terminal could not be started (exit status 2)"; the command is shown and it fails closed, but the text misnames the cause. Word it for the wording review.

## w2-m-phone-wallet-heading-row

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: closed (GREEN B1: w2_page_parts lists `Phone wallet` after `The root`)
- Owning phase: W2 phase B
- Source: design/agent-reports/review-w2-spec-r1.md (M-9); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-23 item 12: row w2_page_parts (phase A) has no `Phone wallet` heading; phase B adds the section (§W2-1 item 4), so item 12 says the row gains it.

## w2-n-text-roles

- Tier: W2 spec (mr-gui side of the sitting), Nit
- Status: deferred-minor
- Owning phase: Build my own wording review
- Source: design/agent-reports/review-w2-spec-r1.md (N-1); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: §W2-17 lists roles "body, hint, warning, field label", but the table also uses `radio` and `description`. Name them.

## w2-n-v01-keys-format

- Tier: W2 spec (mr-gui side of the sitting), Nit
- Status: deferred-minor
- Owning phase: W2 phase A (texts)
- Source: design/agent-reports/review-w2-spec-r1.md (N-2); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: W2-V-01's `<the keys it covers>` format (`root 1, key B, key D`) is given only by row w2_verified_no_warning; put it in the table cell.

## w2-n-q18-unused

- Tier: W2 spec (mr-gui side of the sitting), Nit
- Status: deferred-minor
- Owning phase: W2 spec, next fold
- Source: design/agent-reports/review-w2-spec-r1.md (N-3); coordinator agent-reports/architect-w2-spec-r1.md
- Owed: quote Q18 is cited by no sentence (Q17 is, by E-W2-10). Drop Q18 or cite it in E-W2-10.

## w2-m-hot-words-null

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase B (phone wallet)
- Source: design/agent-reports/review-w2-spec-r2.md (M-1); coordinator agent-reports/architect-w2-spec-r2.md
- Owed: §W2-15 `hot.words` reads "(12 or 24)" and has no value for a brought parent (r1 I-15 asked for null). Write "12, 24 or null (brought parent)", with the draft row's case.

## w2-m-hot09-other-answer-row

- Tier: W2 spec (W1 prerequisite, mnemonic-refugium), Minor
- Status: deferred-minor
- Owning phase: W2 build, W1 item 18 (before phase B)
- Source: design/agent-reports/review-w2-spec-r2.md (M-2); coordinator agent-reports/architect-w2-spec-r2.md
- Owed: §W2-23 item 18.3's "any other answer: ST-HOT-09 again" has no W1 row (only `ms_sit_hot_brought_made_before` for `y`). Add `ms_sit_hot_brought_other_answer` (`x`, then `n`) and decide an empty line and end of input at ST-HOT-09 (ST-HOT-06 treats an empty line as none).

## w2-m-export-again-handback-written

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase A (spawn)
- Source: design/agent-reports/review-w2-spec-r2.md (M-3); coordinator agent-reports/architect-w2-spec-r2.md
- Owed: §W2-6 Export again after the first sitting wrote its hand-back: `mr-sitting` refuses with ST-START-03, whose W1 text says "give a new path", which mr-gui cannot give; W2-SI-02 has no case for it. Say that the hand-back is then read from the default path ("Read the hand-back"), and word the case for the wording review.

## w2-m-x04-other-bytes-remedy

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: Build my own wording review
- Source: design/agent-reports/review-w2-spec-r2.md (M-4); coordinator agent-reports/architect-w2-spec-r2.md
- Owed: W2-X-04's remedy "Put back the drive the plan was exported to" does not fit its "<file name> holds another file" case (approved text); the other-bytes case needs its own advice or a wording-review note.

## w2-m-closing-in-after-reload

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 phase B (closing check)
- Source: design/agent-reports/review-w2-spec-r2.md (M-5, pre-existing); coordinator agent-reports/architect-w2-spec-r2.md
- Owed: I8's bytes are not in §W2-15, so "Write the closing file again" after a reload has no K16 line to rebuild from. Keep a `hot.closing_in` string in the draft, or say the action exists in the open session only.

## w2-m-si05-verify-lead

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: Build my own wording review
- Source: coordinator agent-reports/architect-w2-spec-r2.md (M-6, new in the r2 architect pass)
- Owed: W2-SI-05's lead "Copy the plan file there, run this command in its folder, and bring the hand-back file back here" fits `sit`; as a `verify` fallback (§W2-10 action 1) both files must be there and nothing comes back. The command works when run in the exported folder; word a verify case for the wording review.

## w2-build-01-pin

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A2: pinned to mr rev 1131b2792 of build/w1-sitting by Brian's speed-up ruling 2, 2026-11-18; the repin to mr master is w2-repin-mr-master)
- Owning phase: W2 build (pin, after phase D)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 1; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: rw's mr-codec rev (K1) moves to the mr master commit holding `mr_codec::sitting::{plan, closing}` and `verify_code`, with `Cargo.lock`; the miniscript patch stays equal to mr's. Closed by its GREEN commit.

## w2-build-02-phase-d-deletions

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN D2: the deletions of W2-14, row `w2_sitting_deleted` green)
- Owning phase: W2 build (phase D)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 2; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: §W2-14's deletions, row `w2_sitting_deleted`. Closed by its GREEN commit.

## w2-build-03-phase-d-ci

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (commit D3: the four sitting steps and the S4-16 comment removed from `.github/workflows/ci.yml`)
- Owning phase: W2 build (phase D)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 3; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: the CI steps of §W2-14 (`.github/workflows/ci.yml`), said in the PR description. Closed by its GREEN commit.

## w2-build-04-phase-d-followups

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (commit D4: 12 w14s4 entries closed moot; S4R superseded note, E-W2-6)
- Owning phase: W2 build (phase D)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 4; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: the FOLLOWUPS closures of §W2-14 and S4R's superseded note (E-W2-6). Closed by its GREEN commit.

## w2-build-05-step4-page

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A1: step 4's page model and screen, W2-1 to W2-4; errata E-W2-2, -3, -4 and -7 applied)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 5; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: step 4's page (§W2-1 to §W2-4), the seed model's `make` and the letter rules; rows `w2_page_*`, `w2_make_defaults`, `w2_cosigner_grown_warns`, `w2_grown_letter_a_disabled`, `w2_letter_defaults_from_b`, `w2_brought_no_pills`, `w2_root_section`, `w2_no_root_when_none_grown`, `w2_plate_count`. Closed by its GREEN commit.

## w2-build-06-i1-export

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A3: I1 export, the sitting section's texts and buttons; the Slint wiring and the OS folder picker wait on the report's Q2)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 6; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: I1 export (§W2-5); rows `w2_plan_bytes`, `w2_plan_person_tokens`, `w2_export_refusals`. Closed by its GREEN commit.

## w2-build-07-spawn

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A4: spawn and command texts; closed here, in the A5 GREEN commit, by oversight at A4; the holder test of W1 17 is not a row of this build)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 7; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: the spawn (§W2-6) in mr-gui, the model holding the command text; rows `w2_spawn_argv`, `w2_spawn_holds`, `w2_spawn_early_exit`, `w2_spawn_fallback`, `w2_not_linux_text`. Closed by its GREEN commit.

## w2-build-08-i2-read

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A5: reading the hand-back, seat keys, brought letters, the clash notice)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 8; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: I2 read (§W2-7, §W2-8); rows `w2_handback_*`, `w2_brought_letter_read`, `w2_networked_warns`. Closed by its GREEN commit.

## w2-build-20-brought-letter

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A9a: the question, answers, moves, refusals, W2-S-08..16, the draft's `known`, hidden after a read)
- Owning phase: W2 build (phase A, step A9a)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 20; coordinator memory brought-seed-letter-table (Brian 2026-11-18); coordinator agent-reports/architect-w2-letter-table.md
- Owed: the brought seed's letter question (§W2-2 item 4), the draft's `known` (§W2-15), the question hidden after a read (§W2-7); rows `w2_brought_letter_table`, `w2_brought_letter_moves`, `w2_brought_letter_refused`, `w2p_brought_answer_lasts`, `w2p_brought_moves_onto_a`, and the A9a extensions of `w2_draft_schema2`, `w2_texts_unique`, `w2_brought_letter_read`. Closed by its GREEN commit.

## w2-build-09-mint

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A6: Mint's gate and request, stale rule, root_record file)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 9; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: Mint (§W2-9); rows `w2_stale_on_change`, `w2_mint_request`, `w2_mint_real`, `w2_mint_records_only`. Closed by its GREEN commit.

## w2-build-10-verified-no-label

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A7: plate warnings, verify code, holder's word, Check this plate; GREEN A9: Receive's W2-V-07 warnings and the root label plate; Receive's W2-C-01 and W2-C-06 are B3's)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 10; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: `verified no` (§W2-10), rows `w2_verified_no_warning`, `w2_verify_code`, `w2_holder_word`, `w2_check_plate_spawns`, `w2_receive_warns`; label (§W2-11), row `w2_label_offer`. Closed by its GREEN commit.

## w2-build-11-draft-texts-tests

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A8: draft schema 2, the phase D and A texts check; two tests off the first list, slp1_draft_every_word_loads and w2p_draft_load_makes, added by rulings Q1, Q2)
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 11; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: the draft schema 2 (§W2-15, E-W2-5), row `w2_draft_schema2`, every schema-2 draft carrying `sitting` and phase A writing no `hot` (plan STOP-P5 (a), STOP-P1 (b)); texts module, row `w2_texts_unique`; the tests of §W2-26, with the four `save_file.rs` tests of the plan's CHANGE A8 line. Closed by its GREEN commit.

## w2-build-12-phone-wallet

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN B1, B2, B3: the `w2_hot_*` and `w2_closing_*` rows green; phase B PR)
- Owning phase: W2 build (phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 12; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: phone wallet (§W2-12), rows `w2_hot_*`, `w2_closing_files`; at B1 a schema-2 draft with no `hot` loads with the phase-B defaults (plan STOP-P1 (b)). Closed by its GREEN commit.

## w2-build-13-spend-or-watch

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN B4: row `w2_spend_or_watch` green)
- Owning phase: W2 build (phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 13; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: spend or watch (§W2-13), row `w2_spend_or_watch`. Closed by its GREEN commit.

## w2-hot-watch-balance

- Tier: W2 build (mr-gui side of the sitting)
- Status: open
- Owning phase: hot wallet
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 14; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: watching the phone wallet's balance from the node.

## w2-hot-wallet-spend

- Tier: W2 build (mr-gui side of the sitting)
- Status: open
- Owning phase: hot wallet
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 14; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: STOP-4's spend branch.

## w2-build-15-trace-file

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A10: the TRACE file is complete (every spec row, the wiring rows listed))
- Owning phase: W2 build (phase A)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 15; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: `design/TRACE_w2_mr_gui_sitting.md` with §W2-21's rows (the build's index of its rows). Closed by its GREEN commit.

## w2-build-16-w1-st-pp-05

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1 small-fix, before phase A Mint with a grown emergency key)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 16; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: W1 ST-PP-05 asks a grown key its own passphrase also when the key is the root holder's grown emergency key (person `creator-emergency`), plus one test row (STOP-5, E-W2-9). Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-17-w1-spawn-env-note

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1 note erratum, before phase A spawn)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 17; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: W1 note §2.2 "Spawn environment (I6)" replaced by §W2-23 item 17's text (STOP-8, B45). Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-18-1-w1-plan-grammar

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1, before phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 18.1; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: SPEC_mr_sitting §4.2 grammar: L240 `hot <L> <12|24> | hot ?`; L245 deleted; L244 "(exactly when `hot <L>`)"; and the unbuilt I1 parser with it. Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-18-3-w1-hot-brought-path

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1, before phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 18.3; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: SPEC_mr_sitting §8.5's `hot ?` path as item 18.3 writes it (ST-HOT-09, ST-HOT-06 search, ST-HOT-07/08/04/03), built in `mr-sitting`. Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-18-4-w1-hot-found

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1, before phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 18.4; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: SPEC_mr_sitting §5 `hot` bullet: "the index chosen or, for `hot ?`, found". Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-18-5-w1-hot-texts

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1, before phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 18.5; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: SPEC_mr_sitting §15: ST-HOT-01 deleted; ST-HOT-06, -07, -08, -03, -09 as item 18.5 gives them. Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-18-6-w1-hot-rows

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1, before phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 18.6; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: SPEC_mr_sitting §18: `plan-hotq.txt`, drop `plan-hotq15.txt` and two rows, add the five `ms_sit_hot_brought_*` rows with the vectors of rw `design/fixtures/w2-hot-vectors.txt`. Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-build-18-7-w1-note-errata

- Tier: W2 build (W1 prerequisite, mnemonic-refugium)
- Status: owed-to-build
- Owning phase: W2 build (W1, before phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 18.7; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: note errata: B42 superseded; §2.4 Hot child row and §2.11 as item 18.7 writes them. Closed by its GREEN commit.
- Companion: pending (mnemonic-refugium design/FOLLOWUPS.md entry of the same slug)

## w2-real-terminal-e

- Tier: W2 build (mr-gui side of the sitting)
- Status: open
- Owning phase: W3 (stick image)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-23 item 19; coordinator agent-reports/architect-w2-spec-r2.md
- Owed: on the stick's image, a real `x-terminal-emulator -e /bin/sh -c '<script of §W2-6>' sh …` runs the script with its arguments as `execvp` would (Debian Policy §11.8.3); rows `w2_spawn_argv` and `w2_spawn_holds` stub the terminal.

## w2-trace-brought-request-letter

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN B2: row `w2_hot_brought_request` green)
- Owning phase: W2 build (phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-21 row w2_hot_brought_request; design/agent-reports/review-w2-spec-r3.md I-1
- Owed: RED row w2_hot_brought_request as fixed (a hand-back with Bob `key B` must instead give W2-HB-04, which the build may add as a second case). Closed by its GREEN commit.

## w2-closing-parentage-span

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN B3: `w2_closing_no_span` (none, two spans: W2-C-08) and `w2_closing_files`; `w2_hot_mint_real` at B4)
- Owning phase: W2 build (phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-12 and §W2-21 rows w2_hot_mint_real, w2_closing_files; design/agent-reports/review-w2-spec-r3.md I-2; design/agent-reports/architect-w2-r3.md Point 1 (final line)
- Owed: RED rows w2_hot_mint_real as fixed (with the line-215 span chosen it fails on `--hot-record`) and w2_closing_files' no-span and two-span case (a build that takes the first span, or shows W2-C-07, fails on W2-C-08 or on the I8 file). Closed by its GREEN commit.

## w2-plate-title-fill

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (A texts by GREEN A8; the hot case by GREEN B4)
- Owning phase: W2 build (phase A texts, hot case phase B)
- Source: design/SPEC_w2_mr_gui_sitting.md §W2-10 and §W2-21 rows w2_verified_no_warning, w2_hot_mint_real; design/agent-reports/review-w2-spec-r3.md I-3; design/agent-reports/architect-w2-r3.md Point 2
- Owed: RED row w2_verified_no_warning's new hot case. Closed by its GREEN commit.

## w2-r3-m-1

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md M-1 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [fold 8b442c4] W2-SI-08 (Q1-B) is also a `verify` fallback (§W2-10 "same fallbacks"), with the sit-only lead "Copy the plan file … bring the hand-back file back here"; deferred `w2-m-si05-verify-lead` names W2-SI-05 only. Extend that entry to W2-SI-08. Not re-graded: the command works in the exported folder (fails closed otherwise; not Linux or no mr-sitting, plus a hand-back absent from that folder).

## w2-r3-m-2

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md M-2 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [pre-existing] §W2-12 `hot-taken` "(brought seeds' letters are unknown and added by `mr-sitting`)": once a hand-back is read they are known; no row pins that a hot plan with a brought non-parent seed stays current after the read (a builder that adds the read letter makes every such plan stale at once; Mint waits, fails closed). Add to w2_brought_letter_read: "with a phone wallet (Alice, her seed): the plan stays current and `hot-taken` in the rebuilt plan omits K".

## w2-r3-m-3

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md M-3 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [pre-existing] §W2-13 "the four first addresses Mint printed" names no stdout line; two carry them (`first receive address of account 0: … (BIP 86), …` and the cheap-wallet checklist line; probe em-out.txt L83, L240), equal, so no wrong address.

## w2-r3-m-4

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md M-4 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [pre-existing, c106baf] §W2-6 "A spawn error shows W2-SI-03." does not name the command after its colon; the early-exit case says "the command of W2-SI-04". Say the same.

## w2-r3-m-5

- Tier: W2 spec (mr-gui side of the sitting), Minor
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md M-5 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [pre-existing] W2-C-02 "In the sitting, type ready" when `exported_to` is not the folder the sitting runs in (not Linux, the plan copied to another drive as W2-SI-05 says): I8 is not where `sit` reads it; ST-CI-01 then ST-CL-01 again (fails closed; conditions: not Linux, plan copied off `exported_to`, phone wallet).

## w2-r3-n-1

- Tier: W2 spec (mr-gui side of the sitting), Nit
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md N-1 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [fold 8b442c4] §W2-6 L209's list "W2-SI-02, W2-SI-03, W2-SI-04 and W2-SI-05" omits W2-SI-08 (it shows W2-SI-05's command, so it is covered).

## w2-r3-n-2

- Tier: W2 spec (mr-gui side of the sitting), Nit
- Status: deferred-minor
- Owning phase: W2 plan (spec text pass before the plan goes GREEN)
- Source: design/agent-reports/review-w2-spec-r3.md N-2 (review r3 of the W2 spec at 8b442c4; not fixed in the spec)
- Owed: [pre-existing] §W2-5 `plan-id` cell parses two ways ("… SHA-256 of the plan's bytes …, followed by the export time"); the fixture paragraph (L765-767) and gate check 9 settle it (recomputed: 2290d2c2).

## restore-26-27-m1-two-values-no-backticks

- Tier: Restore step 4 seat-check entry, Minor, closed
- Status: closed by the whole-diff s1 I-1 fold (SEAT_CHECK_MANY also counts "=sc:", so a `--seat-check A --seat-check B` tail gets it)
- Owning phase: restore-26-27-followups
- Source: design/agent-reports/fix-review-restore-26-27-r1.md (M-1)
- Owed: two `--seat-check` values with no backticks in one entry (a printed `mr verify ... --seat-check A --seat-check B` tail) get the FORM refusal, not SEAT_CHECK_MANY. Fails closed. The review's design line: count "--seat-check " (no backtick) occurrences for SEAT_CHECK_MANY.

## restore-26-27-m2-spec-no-intro-sentence

- Tier: Restore spec text, Minor, unfixed
- Status: deferred-minor
- Owning phase: restore-26-27-followups
- Source: design/agent-reports/fix-review-restore-26-27-r1.md (M-2)
- Owed: design/SPEC_ui_refugium_wallet.md "On a step page with no intro (Restore, §12.1), 26 px stand under the page title" (D24-E33 (5), near line 3897) is stale now that step 4 has an intro. Suggested wording: "(Restore's steps but step 4, §12.1)". (The kits.rs:3598 -> 3874 anchor in the 5251 row was fixed.)

## restore-26-27-n1-intro-example-set-id

- Tier: Restore step 4 intro, Nit, unfixed
- Status: deferred-minor
- Owning phase: restore-26-27-followups
- Source: design/agent-reports/fix-review-restore-26-27-r1.md (N-1)
- Owed: SEAT_CHECK_INTRO's example has an 8-hex set id (`2137a84b:@0=...`) while the kit-note line prints 16. It parses, and the text is ratified.

## restore-26-27-wd-n1-cut-then-strip-wording

- Tier: Restore step 4 seat-check entry, Nit, unfixed
- Status: deferred-minor
- Owning phase: restore-26-27-followups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-restore-26-27-s1.md` (N-1)
- Owed: the mod.rs `seat_check_check` doc and the spec bullet say the cut value is "then" stripped of backticks and a leading `--seat-check `; the cut path goes straight to parse. Only `` `--seat-check --seat-check SC0` `` differs (spec reading accepts; code gives FORM). Fails closed.

## restore-26-27-wd-n2-dead-unwrap-or

- Tier: Restore step 4 seat-check entry, Nit, unfixed
- Status: deferred-minor
- Owning phase: restore-26-27-followups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-restore-26-27-s1.md` (N-2)
- Owed: mod.rs `seat_check_check` `.unwrap_or(after)` is dead (`split` always yields a first item).

## restore-26-27-wd-m1-unquoted-mark-leg

- Tier: Restore step 4 seat-check entry, Minor, unfixed
- Status: deferred-minor
- Owning phase: restore-26-27-followups
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-restore-26-27-s2.md` (M-1)
- Owed: no test pins the backtick in MARK (`` "`--seat-check " ``): planted as "--seat-check " it passes 29/29, and an unquoted mid-text entry such as `see --seat-check <SC0>` would then be accepted. Missing leg in `restore_seat_check_entries`' refused list: `format!("see --seat-check {SC0}")`.

## w2-r1p-m-1

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 218 (M-1; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: [fold 19241b0] After an export with no Synced node, a later Synced step-3 call with no paths (`PathLine::Other`: mr's tip check refuses, or a lock value mr refuses) leaves no plan to compare, so the hand-back goes stale and W2-HB-06 says "The plan changed ... run a new sitting" though the plan did not change; fails closed (Mint waits); needs two unusual conditions (unsynced export, then a refused Synced call).

## w2-r1p-m-2

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 219 (M-2; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: [pre-existing/b641a38] Between A1's and A8's GREEN the draft is still schema 1 with no `sitting`, so a holder testing milestone M1 (plan :32-37) who saves and reloads gets every seed W2-S-00; the M1 note to Brian should say step 4's choices are saved from A8.

## w2-r1p-m-3

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 220 (M-3; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: [pre-existing/b641a38] `plan-w2-gate.sh built` defaults STEPS to every step, so it FAILs at D5 and A10 (later rows absent); the plan prints no per-phase `built` command with its STEPS value (fails closed).

## w2-r1p-m-4

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 221 (M-4; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: [pre-existing/b641a38] Gate D4 check (`plan-w2-gate.sh` :108-116) skips any `w14s4-*` entry whose block holds "mr " (case-insensitive), so a Sitting-only entry mentioning mr passes unchecked, while plan :221 says every such entry is checked.

## w2-r1p-m-5

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 222 (M-5; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: [pre-existing/b641a38] Gate header :9-10 and plan :26-27 say `built` checks "no file outside this repository"; the code checks only `^docs/manual` (the other half is vacuous for a git diff).

## w2-r1p-m-6

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 223 (M-6; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: [pre-existing/b641a38] Plan :99 prints the RED run as `cargo nextest run --locked ... --no-fail-fast -j 8` with a literal `...`; not runnable as printed (the row command at :182 is).

## w2-r1p-n-1

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 227 (N-1; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: Plan :502 "`develop .#xvfb`" lacks `nix --extra-experimental-features 'nix-command flakes'` (CI-only job).

## w2-r1p-n-2

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 228 (N-2; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: Legs table lists L14 before L13 (:378-379).

## w2-r1p-n-3

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 229 (N-3; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: L13's "Decisive expected output" holds "(ST-HOT-02 may change it)"; the decisive value is `hot_child "B:12"`.

## w2-r1p-n-4

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 230 (N-4; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: The full-gate list omits the regtest job's `test-regtest` clippy and the two "No ... enables test-regtest" checks (ci.yml:469-473); covered only by "green CI on the head".

## w2-r1p-n-5

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r1.md line 231 (N-5; review r1 of the W2 plan at cfdba7c; not fixed in the plan)
- Owed: Plan :132 says mr 5c4f5966 "holds `sitting::handback`" while rw's pin 3815bb4e has no `sitting` module at all, so A2's RED names `mr_codec::sitting` (I-3's fix text uses the real message).

## w2-r2p-m-1

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r2.md line 32 (M-1; review r2 of the W2 plan fold eb08375; not fixed in the plan)
- Owed: Spec :347-349 "When that result arrives the verdict is recomputed" covers only the first result; with a Synced node the second result (step 3's or the anchor's) can differ in principle (L15 shows tip and anchor bytes equal, so low risk). Say "each result".

## w2-r2p-m-2

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r2.md line 33 (M-2; review r2 of the W2 plan fold eb08375; not fixed in the plan)
- Owed: "S4's path wait line" for a Synced node reads "shows once your node is synced (Node: Synced)" (texts.rs:162), self-contradictory; with step 3's gate off path_line returns the gate's reason instead (mod.rs:3312-3317). Name which line shows in the gate-off case.

## w2-r2p-m-3

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r2.md line 34 (M-3; review r2 of the W2 plan fold eb08375; not fixed in the plan)
- Owed: Spec :346 "starts step 3's call too when the node is Synced" omits the gate-off case (no call made, S4-9); the anchor call alone ends the window.

## w2-r2p-n-1

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r2.md line 35 (N-1; review r2 of the W2 plan fold eb08375; not fixed in the plan)
- Owed: Plan "Who builds it" RED sentence (plan :11-16) nests the stub rule and "the tests, the rewrites" in one parenthesis; reads awkwardly.

## w2-r3p-m-1

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r3.md line 41 (M-1; review r3 FINAL of the W2 plan at 23c56ed; not fixed in the plan)
- Owed: plan L406 (L14): "change a name that alters the plan (a person's role)" reads as a rename; a rename keeps the plan bytes (spec W2-9), so the leg would see no new file. Say "change a person's role (this alters the plan)".

## w2-r3p-m-2

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r3.md line 42 (M-2; review r3 FINAL of the W2 plan at 23c56ed; not fixed in the plan)
- Owed: plan L409 (L16): the read with no path result opens the window (spec W2-9); the leg does not say the test delivers the anchor result before it asserts "key fields filled".

## w2-r3p-m-3

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r3.md line 43 (M-3; review r3 FINAL of the W2 plan at 23c56ed; not fixed in the plan)
- Owed: coverage tags `GATE:changed-tests` and `GATE:trace-file`: plan-w2-gate.sh has no check for the changed-tests TSV, and the TRACE row check runs only when `TRACE` is set; the tags promise more than the script checks.

## w2-r3p-m-4

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r3.md line 44 (M-4; review r3 FINAL of the W2 plan at 23c56ed; not fixed in the plan)
- Owed: plan L143-153, L155-159: no command is printed for finding "the first mr master commit that holds" `plan`, `closing`, `verify_code`; the implementer picks one (e.g. `git log -S`); it fails closed (the A2 RED/GREEN rows).

## w2-r3p-m-5

- Tier: W2 build plan, Minor
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r3.md line 45 (M-5; review r3 FINAL of the W2 plan at 23c56ed; not fixed in the plan)
- Owed: plan L245-247: the prose "`git grep` ... finds nothing outside `design/`" also matches `scripts/plan-w2-gate.sh:106` (its own pattern literal); the gate's own grep is restricted to `crates` and `Cargo.toml`, so it is fine; widen the sentence ("under `crates` and `Cargo.toml`").

## w2-r3p-n-1

- Tier: W2 build plan, Nit
- Status: deferred-minor
- Owning phase: W2 build
- Source: design/agent-reports/review-w2-plan-r3.md line 46 (N-1; review r3 FINAL of the W2 plan at 23c56ed; not fixed in the plan)
- Owed: spec W2-14 cites ci.yml L252/L255/L377/L378 at b4cd8744; the file now has them at 254/257/379/380 (the plan says only "four", so no effect).

## mrgui-m9-balance-refresh-flash

- Tier: mr-gui motion, new feature (product request), not a defect
- Status: open
- Owning phase: mr-gui new wallet screen build (Horizon grid/wallet spec delta)
- Source: Brian 2026-11-18 on M9 (refugium-coordinator `coordinator/agent-reports/architect-design-rules-open-points.md`, TOP 5 Q4): "Not now. But file a followup to animate and flash highlight if number changed and flash highlight if number not changed".
- Owed: after Refresh, animate and flash-highlight each balance whose number changed, and also flash a highlight when the number did not change (so the holder sees Refresh ran). Exact durations, colours and the changed/unchanged distinction are decided in the wallet-screen spec; keyboard-triggered Refresh is instant per the 11-17 ruling unless that spec rules otherwise.

## w2-repin-mr-master

- Tier: W2 build (mr-gui side of the sitting)
- Status: closed (GREEN A10: mr-codec pinned to mr master f2ec1a65 (the merge of mr#193), Cargo.toml comments fixed, codec-check green)
- Owning phase: W2 phase A (before A10's PR merges)
- Source: Brian's go 2026-11-18 (speed-up ruling 2); coordinator agent-reports/recon-w2-stack-on-w1.md
- Owed: repin mr-codec from mr rev 1131b2792 (build/w1-sitting, mr#193 unmerged) to mr#193's merge commit on mr master (40-hex rev), fix the two Cargo.toml comments (the pin comment and the miniscript patch comment), rerun `scripts/codec-check.sh`, `plan-w2-gate.sh`, the suites and G-13.

## mrgui-w3d-balance-to-grid

- Tier: Minor
- Status: closed (GREEN 1.5: the grid is home and the stub grid is gone; Claude Sonnet 5.5, claude-sonnet-5-5)
- Owning phase: the grid build brief (not yet written)
- Source: refugium-coordinator `coordinator/agent-reports/architect-w3-w4-walk-batch.md` (walk W3/W4 batch, 2026-11-17)
- Owed: as Q4.

## mrgui-w2-screens-page-keys

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 plan, Phases A/B
- Source: refugium-coordinator `coordinator/agent-reports/architect-w3-w4-walk-batch.md` (walk W3/W4 batch, 2026-11-17)
- Owed: The W2 mr-gui sitting screens that replace `ui/sitting.slint` sit in one `PageKeys` (UI §5.5 "Paging keys" [W3a-E1]); W2 Phase D deletes the old sitting window, so the walk W3/W4 batch did not wrap it.

## mrgui-w3c-scan-progress

- Tier: Minor
- Status: deferred-minor
- Owning phase: its own brief, after Brian's F1
- Source: refugium-coordinator `coordinator/agent-reports/architect-w3-w4-walk-batch.md` (walk W3/W4 batch, 2026-11-17)
- Owed: as Q3 (b).

## mrgui-send-panel-fold

- Tier: Minor
- Status: deferred-minor
- Owning phase: its own probe brief (Brian Q4 (a) 11-17)
- Source: refugium-coordinator `coordinator/agent-reports/architect-w3-w4-walk-batch.md` (walk W3/W4 batch, 2026-11-17)
- Owed: Send's mr panel below the PSBT review, same rule after a measured probe.

## mrgui-save-load-timing-flakes

- Tier: Minor
- Status: deferred-minor
- Owning phase: next rw mr-gui PR
- Source: refugium-coordinator `coordinator/agent-reports/architect-w3-w4-walk-batch.md` (walk W3/W4 batch, 2026-11-17)
- Owed: Under heavy box load two save_load_behaviour rows fail and pass alone: `slp1_gui_save_off_ui_thread` ('the field waited 563 ms on the save', build gate of rw 9461603, 2026-11-17) and `co_save_then_open` ('the reader opens the file: Missing', mutation-gate baseline on rw c853df1, 2026-11-18); each passed 3/3 alone. A timing assertion or a missing wait under load.

## rw127-wd-s1-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: next mr-gui wording PR; product point for Brian
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: M1: `send/texts.rs:19` EVERYTHING_LABEL "Send everything from this epoch" with S-2 (a) (`send/mod.rs:286-293`, one From item per member): two members of one refuge and epoch both holding confirmed funds give two From items with the same title, and the label on either spends that member's coins only. Fails closed (sends less). Ways out: S-2 (c) (one From item per title) or a label change for the variant case.

## rw127-wd-s1-m2

- Tier: Minor
- Status: deferred-minor
- Owning phase: next mr-gui wording PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: M2: "refresh" has two holder meanings: restarting a wait (A8-A12, Create) and re-reading amounts (Balance "Refresh" button, `balance/texts.rs:10,25,36`; Receive "Refresh", SPEC_ui L6021). The glossary has no "refresh" entry. Fix: rename the button "Read again", or add a glossary entry naming both senses.

## rw127-wd-s1-m3

- Tier: Minor
- Status: deferred-minor
- Owning phase: next mr-gui wording PR; product point for Brian
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: M3: `create/menu/path.rs:91` PrimaryHeir info "Refreshing your coins (sending them to a new address of this refuge) starts the wait again.": for a Build my own refuge k >= 1 the GUI gives no address of that refuge (Receive hands out refuge 0's member (0, 0) only, `receive.rs:62`), so the holder needs mr. The same gap existed with "Moving your coins".

## rw127-wd-s1-n1

- Tier: Nit
- Status: deferred-minor
- Owning phase: next mr-gui wording PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: N1: `design/SPEC_w14s2_s4_create.md:1318` test table still reads `s4_rail_ten_steps | S4-2: titles, "STEP III OF X"`; the test asserts "STEP 3 OF 10" now.

## rw127-wd-s1-n2

- Tier: Nit
- Status: deferred-minor
- Owning phase: next mr-gui wording PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: N2: `send/mod.rs:126` doc `/// "Send everything from this member".` keeps the old label text.

## rw127-wd-s1-n3

- Tier: Nit
- Status: deferred-minor
- Owning phase: next mr-gui wording PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: N3: SPEC_ui D24-E38 block (U1) and U2 do not say what code does for a lead path with no key ("No key", `title.rs:15`) or an unreadable card (no title line, each member its own row, `watch.rs:349-352`). Faithful to the architect's printed U1/U2; a spec completeness Nit.

## rw127-wd-s1-n4

- Tier: Nit
- Status: deferred-minor
- Owning phase: next mr-gui wording PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s1.md` (rw#127 whole-diff review)
- Owed: N4: A8 says "a new address of this Refugium" and A9 "a new address of this refuge" for the same act (both as the architect printed; different screens).

## rw127-wd-s2-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: triage `agent-reports/triage-mrgui-saveload-flakes.md`
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s2.md` (rw#127 whole-diff review)
- Owed: M-1: `co_save_then_open` (`crates/mr-gui/tests/save_load_behaviour.rs:985`) and `g2_modal_keyboard_save_open_dialogs` (:140) fail on the base and head CI and in the gate baseline: a pre-existing flake, not from the fold.

## rw127-wd-s2-n1

- Tier: Nit
- Status: deferred-minor
- Owning phase: next mr-gui wording PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw127-s2.md` (rw#127 whole-diff review)
- Owed: N-1: `crates/refugium-view/src/send/texts.rs:35` `NO_ANYTIME_TEXT` is now one 140-column line (rustfmt cannot wrap a string); harmless.

## mrgui-motion-1-timing-pins

- Tier: Minor
- Status: deferred-minor
- Owning phase: next rw mr-gui motion PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw126-motion.md` (whole-diff rw#126, 2026-11-18)
- Owed:
  - M-1 `theme.slint:99` press 90 ms: plant 120 ms passes every row (m1 samples 10 ms and 95 ms only).
  - M-2 `theme.slint:100` release 150 ms: plant 90 ms passes every row (m1 samples 15 ms and 155 ms).
  - M-3 `theme.slint:101` hover 120 ms: plant 90 ms passes every row (m2 samples 30 ms and 130 ms).
  - M-4 `theme.slint:103` enter 220 ms: plant 180 ms passes all three m4 rows (110 ms and 230 ms).
  - M-5 `theme.slint:110` `strong` -> `linear` passes every row.
  - M-6 `theme.slint:111` `soft` -> `linear` passes every row.
  - M-7 `theme.slint:112` `sine` -> `linear` passes every row (the pulse row samples the exact midpoint, where both curves agree).
  - N-1 `design/DESIGN_RULES_mr_gui.md` at 3617b945 is stale against the rulings (M6 40/220 ms, M16 220 ms, old shades); update it when the doc lands.

## mrgui-saveload-isolation-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: next rw mr-gui motion PR
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-rw133.md` (whole-diff rw#133, 2026-11-18)
- Owed:
  - Minor-1 (:106 and :553). The 30 s cap is a clock again, in the other direction: if the test's own pump/edit takes >30 s (a starved host), the held write proceeds and "the save ended first" fails falsely. 30 s vs the old 0.5 s margin makes this very unlikely; no fix required. Cost of the guard: a UI-blocking regression now fails only after 30 s, not in 1 s.
  - Minor-2. A UI wait shorter than the hold on something other than the save is not detected (it was not before either: only waits >500 ms on the save were). Not a loss of the named guard.
  - Nit-1. Stale pre-fix folders (`target/tmp/save_load_behaviour/<name>`) stay in target; harmless.
  - Nit-2. `root_is_one_folder_per_test` compares only that two thread names give different paths; it does not exercise nextest's naming, which I checked above by directory listing.

## w2-d-a1-s1-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-d-a1-s1.md` (Opus 5.5 s1)
- Owed:
  - M-D1 (D): `crates/mr-gui/tests/monkey.rs:1683` still prints, in its "monkey does NOT cover" line, "the Sitting
  - M-D2 (D, brief's grading): `w2_sitting_deleted` (`w2_sitting.rs:45-58`) runs `git ls-files`, so it fails in any tree
  - M-D3 (D): `scripts/plan-w14s4-gate.sh:118,152,186,241,243` still builds `--features sitting` and reads
  - M-G (pre-existing, not in this diff: `scripts/plan-w2-gate.sh:108-115`, plan commit b641a38): the D4 check fails
  - M-A1 (A1): `set_seed_letter`'s `!self.seed_pills_shown(s)` guard (`mod.rs:1905`; a brought seed's letter cannot
  - M-A2 (A1): `edit_key` (`mod.rs:3040-3044`) returns `false` for a sitting seat. Its contract is "whether the seed
  - M-A3 (A1): the four "How it is made" choices are `Pill`s in a `PillRow` (`create.slint:1699-1707`), so they are
  - N-1 (A1): a brought seed's block shows the muted "Letter" label and then "Letter: read from the seed in the
  - N-2 (A1): E-W2-2 as applied (`SPEC_ui_refugium_wallet.md:3412`) leaves "In step 2 each seat picks a seed, and one
  - N-3 (A1): after E-W2-3 (`SPEC_ui_refugium_wallet.md:4323-4327`), the paragraph still goes on "its holder makes it
  - N-4 (pre-existing): `w14s4-plan-r3-i1-code-docs` carries two `Status:` lines (owed-to-build and closed).
  - N-5 (A1): "How it is made" is a `.slint` literal (`create.slint:1698`), not a `texts.rs` constant. It is not a
  - Reword `w14s4-rw-doc-baseline` clause 'documented with `--features sitting`' (s1 D4 grading)
  - Retarget `w14s4-r3-m3-slint-paste` and `w14s4-p3-pasted-cr` off the Sitting build to mr-gui save_dialog.slint:139 (s1 D4 grading)

## w2-d-a1-s2-m3-grown-on-a-silent

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-d-a1-s2.md` M-3 (Sonnet 5.5 s2)
- Owed:
  - `set_seed_make` returns false (STOP-Q1 ruling: refuse) and no text says why; for a 16th seed on A there is no free
    B-P letter to move to either. Reach needs 16 seeds, so Minor. Needs a product wording (WORDING_REVIEW) before a fix.

## w2-a-s1-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s1.md` (W2 phase A whole-diff s1, Opus 5.5, M-1)
- Owed:
  - M-1 (builder wiring bba7004): `crates/mr-gui/src/create_round/sitting.rs:440` starts the anchor call only after a read; §W2-9 says a change at steps 1 to 3 that drops the path result starts it too, and a reloaded draft's window (load_sitting's `refresh_handback`) has none either. With a node not Synced the sitting seats' key fields stay empty and neither "current" nor W2-HB-06 is decided until the node syncs and step 3's call ends the window. Likelihood: fails closed (Mint needs Synced, mod.rs:3898); no printed command; two unusual conditions (node not Synced; a step 1-3 change after a read, or a reload with a kept hand-back). Fix: call `sitting::start_anchor_call(app, c)` wherever a change can drop the path result (the redraw after a step 1-3 edit) and after a draft open.

## w2-a-s1-n1

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s1.md` (W2 phase A whole-diff s1, Opus 5.5, N-1)
- Owed:
  - N-1 (merge 8344967): the commit and merge-w2-main.md say W2's duplicate `accepted` handler was dropped; the line removed is main's (after `edited`), W2's (before `edited`, parts.slint:443) stays. Same text, no behaviour change.

## w2-a-s1-n2

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s1.md` (W2 phase A whole-diff s1, Opus 5.5, N-2)
- Owed:
  - N-2 (A10 b79852f era, sitting.rs:1153 `fill_keys`): take `handback::parse`'s `Record`s, not the raw `record @` lines (one parser; equal today).

## w2-a-s1-n3

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s1.md` (W2 phase A whole-diff s1, Opus 5.5, N-3)
- Owed:
  - N-3 (PR #137 body): its gate block (1257 tests, head 7b032ca) predates the merge; head 75d4fc93's gate is 1351/1351 (merge-w2-main.md), and the merge is not mentioned.

## w2-a-s1-n4

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s1.md` (W2 phase A whole-diff s1, Opus 5.5, N-4)
- Owed:
  - N-4 (wiring): `CreateHandle::with_model` is public API on a production type used only by rows; mark it `#[doc(hidden)]` or gate it.

## w2-a-s2-m1

- Tier: Minor
- Status: closed
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s2.md` (W2 phase A whole-diff s2, Sonnet 5.5, M1)
- Owed:
  - closed by 437ba58 (row `w2_handback_refusals_plan_id` added): **M1 (Minor) W2-HB-03 `plan-id` leg untested.** `crates/refugium-view/src/create/sitting.rs` `hb.plan_id != e.plan_id` replaced by `false`: every row passes (w2_handback_refusals row 3 drives `plan-sha256` only; the spec/TRACE names three). Fails closed today, no printed command involved; conditions: the sha check passes while the id differs (a hand-edited hand-back). RED row `w2_handback_refusals_plan_id` (in the fix diff): GREEN passes; with the plant `left: Read`, `right: Refused(... its plan-id differs.)` (run).

## w2-a-s2-m2

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s2.md` (W2 phase A whole-diff s2, Sonnet 5.5, M2)
- Owed:
  - **M2 (Minor) Receive's address guard unpinned.** `balance_round.rs` `if r.address.is_some() { warns(&card) }` -> `if true`: my on-screen row still passes (plant run). The "only while a Receive read shows one" rule (the comment) is unpinned; consequence is a warning line shown above no address during a refresh. Add a row asserting no warning before the read finishes if wanted.

## w2-a-s2-n1

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s2.md` (W2 phase A whole-diff s2, Sonnet 5.5, N1)
- Owed:
  - **N1** the `network` leg of W2-HB-03 cannot be driven by editing `network`: a `network main` hand-back is refused earlier by `handback::parse` at its signet `tpub` records (line 18, W2-HB-02), so `hb.network != plan.network` is effectively unreachable and its plant passes by construction.

## w2-a-s2-n2

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s2.md` (W2 phase A whole-diff s2, Sonnet 5.5, N2)
- Owed:
  - **N2** `w2_plate_count` does not fail when the root plate is always counted (`root = 1`); only `w2p_*` rows do.

## w2-a-s2-n3

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s2.md` (W2 phase A whole-diff s2, Sonnet 5.5, N3)
- Owed:
  - **N3** `w2_letter_defaults_from_b` does not fail when the trailing 'A' is dropped (only w2p_ rows with 16 seeds do).

## w2-a-s2-n4

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/whole-diff-w2-a-s2.md` (W2 phase A whole-diff s2, Sonnet 5.5, N4)
- Owed:
  - **N4** Judgement-6 text in build-w2-a10.md should be marked superseded once the row lands.

## w2-a-fs-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/review-w2-a-fold-scoped.md` (W2 phase A scoped re-review of the s1 fold, Claude Sonnet 5.5 claude-sonnet-5-5, M1)
- Owed:
  - M1 (Minor, c18d206 mod.rs) `label_refusal = None` at mod.rs:4074 unpinned
    Plant B2 passes the two targeted rows and the earlier whole-suite plant is not run for it. Conditions: a refused label run (AW 3 mismatch) then a re-Mint that gives a card (two). Fix: in `probe_s1_label_after_remint` after the first `add_label_plate`, nothing; instead add to the new reload row or a row using `Changing` (w2_sitting_behaviour.rs) then re-Mint and `assert_eq!(m.label_refusal(), None)`. Not run.

## w2-a-fs-m2

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/review-w2-a-fold-scoped.md` (W2 phase A scoped re-review of the s1 fold, Claude Sonnet 5.5 claude-sonnet-5-5, M2)
- Owed:
  - M2 (Minor, c18d206 sitting.rs `letter_moved`) W2-S-14 on the I-2 path unpinned though the coverage line :320 claims it
    Plant F passes the full 1276. Conditions: a person added after the export, whose default letter the hand-back reads (two). Row proven (PASS at 0e84943, FAIL under F; `-E 'test(w2_read_moves_drawn_seed_letter_notice)'`); append to crates/refugium-view/tests/w2_sitting.rs and map :320 to it instead of `probe_s1_read_letter_unique`:
    ```
    /// §W2-7 / W2-S-14: a drawn seed whose letter a read takes shows the move.
    #[test]
    fn w2_read_moves_drawn_seed_letter_notice() {
        let mut ex = example_at(EXPORT_T);
        let bob = seed(ex.b, SeedKind::Cosigner);
        assert!(ex.m.set_seed_make(bob, Make::Existing));
        let (_dir, bytes, hb) = exported(&mut ex);
        let d = person(&mut ex.m, "Dave", &[Role::Heir]);
        add_path(&mut ex.m, ex.vault, &[d], PathKind::PrimaryHeir);
        let dave = seed(d, SeedKind::Heir);
        let l = ex.m.seed_letter(dave).expect("Dave's letter");
        std::fs::write(&hb, handback_for(&bytes, &[("cosigner1", l)], false)).unwrap();
        let _ = ex.m.read_handback(None);
        assert_ne!(ex.m.seed_letter(dave), Some(l));
        let n = ex.m.seed_letter_notice(dave).expect("W2-S-14 under Dave");
        assert!(n.contains(&l.to_string()), "{n}");
    }
    ```
    The fold's STOP 1 (coverage tag `existing:probe_s1_read_letter_unique`): acceptable as a tag, but it covers only "no two seeds share a letter", not "shows W2-S-14"; use the row above.

## w2-a-fs-m3

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/review-w2-a-fold-scoped.md` (W2 phase A scoped re-review of the s1 fold, Claude Sonnet 5.5 claude-sonnet-5-5, M3)
- Owed:
  - M3 (Minor, c18d206 sitting.rs:570) `load_sitting` brought mapping unpinned
    Plant G (positional zip back in `load_sitting`) passes 1259/1259 (all but monkey, walk1, screenshots, which the box's load timed out). Conditions: a change since the export and a save and reopen (two). No fix text run; a row would reload `probe_s1_read_after_change`'s model through `to_draft`/`from_draft` and assert `seed_letter(carol)` and that the question stays hidden for Bob only.

## w2-a-fs-n1

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/review-w2-a-fold-scoped.md` (W2 phase A scoped re-review of the s1 fold, Claude Sonnet 5.5 claude-sonnet-5-5, N1)
- Owed:
  - N1 (Nit, c18d206) stale "first Mint" doc comments
    sitting.rs:325, 1513, 1535, 1545 and the :1545 doc "the request again at the first Mint's tip and clock" still say "first Mint"; the code now means the Mint that made the card shown.

## w2-a-fs-n2

- Tier: Minor
- Status: deferred-minor
- Owning phase: W2 A10 (A1 PR)
- Source: refugium-coordinator `coordinator/agent-reports/review-w2-a-fold-scoped.md` (W2 phase A scoped re-review of the s1 fold, Claude Sonnet 5.5 claude-sonnet-5-5, N2)
- Owed:
  - N2 (Nit, 437ba58) the three `probe_s1_*` rows keep "PROBE ... (review only)" doc lines and `eprintln!` PROBE output in the permanent suite
    w2_sitting.rs:2540, 2584; w2_sitting_behaviour.rs `probe_s1_label_after_remint`.

## screens-plan-m1-no-deadline-change-epoch

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: refugium-coordinator `coordinator/agent-reports/architect-screens-plan-rulings.md` Q3 "Minor (M1): anchor-only shapes" (Claude Opus 5.5)
- Owed:
  - Card shapes with an epoch axis and no `after()` (anchor-only): mr hands out epoch 0, but the Send-change rule max(e, d(k)) gives 1 (and Receive's d(k) has the same gap, api.rs:294-296). Both carry the same conditions since such deadlines lock nothing; decide whether the rule or mr's hand-out is the reference when the screens-plan build reaches Send's change and Receive.

## screens-plan-m2-time-axis-height-texts

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: refugium-coordinator `coordinator/agent-reports/architect-screens-plan-stops-3-5.md` "M2" (Claude Opus 5.5)
- Owed:
  - SP-2's <HEIGHT>/<EPOCH WHEN> come only from a `from height` label part; a time-axis epoch (Build-my-own) has none, so T-AC-18, T-AC-27, T-AC-28, T-SD-11 and T-SD-12 have no value there. Decide the text for time-axis epochs (with P1's time-axis waits) when the build reaches them.

## mrgui-batch-review-m1

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-1)
- Owed:
  - (#132) R4 spec delta absent (see M-a above). Fix: add to SPEC_ui §8.3 "The rail": "A done step: its disc filled `surface-done`, its title in `ice` [walk D8b]."

## mrgui-batch-review-m2

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-2)
- Owed:
  - (#132+#134) Restore step 5 "Show details" has no `ArriveIn { length: Motion.reveal; ... }` after the merge (M-b above); the landing worker wraps it (restore.slint, #134's block) and should add the site to the M8 row (the row lists the Node site only).

## mrgui-batch-review-m3

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-3)
- Owed:
  - (combined) wizard-* goldens (63 PNGs) must be regenerated by whoever lands second; the suite is otherwise green (check 4).

## mrgui-batch-review-m4

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-4)
- Owed:
  - (#135) `can-open` busy term unpinned (c5). Equivalent in practice (every field is `enabled: !open-busy`). Optional row.

## mrgui-batch-review-m5

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-5)
- Owed:
  - (#134) `restore_round.rs` `s5_tie`'s `Step5State::NotEveryTied` guard is redundant with `state_of` (restore/mod.rs:659-660); a plant (`if true`) passes. Equivalent by construction, no test needed.

## mrgui-batch-review-m6

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-6)
- Owed:
  - (#132) G4: a click on a disabled IceButton now runs `focus.focus()` before the `enabled` check (`widgets.slint` touch `clicked`), so a disabled button takes the focus ring where before its disabled TouchArea took no click. Consistent with X8 ("focus stays put") and harmless (Enter/Space still guarded), but unspecified; one-line fix `if (root.enabled) { focus.focus(); root.clicked(); }` if Brian wants the old behaviour.

## mrgui-batch-review-m7

- Tier: mrgui batch review (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (M-7)
- Owed:
  - (#134, gate scope) gate B's first pass ran `-p refugium-view` tests only, so mutants that only the mr-gui rows kill (texts.rs:102 x2, :103, watch.rs:574, watch.rs:710) showed as missed. I graded them: watch.rs:574 and :710 die by `w3b_w3d_step6_says_what_next` (my b8 and b3 plants, same effect; RED as run), texts.rs:102 x2 and :103 die by that row's HOLDS_NONE and by the new holds_text row. The `--test-workspace=true --iterate` rerun of the 23 had no `summary.txt` when I stopped (mutants.out had 0 caught/0 missed, 20 unviable so far), so the list I graded is the FIRST pass's missed.txt (22 lines, all graded above) plus its 1 timeout; the rerun's list is not graded.

## mrgui-batch-review-n1

- Tier: mrgui batch review (Nit, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (N-1)
- Owed:
  - Advice lens: Restore step 6 can show "This Refugium's watch wallet in Bitcoin Core holds no transactions." directly above the amber rescan offer ("Refugium Wallet has no record that Bitcoin Core finished a scan ... amounts and addresses can miss payments"). Both are spec'd and Brian-ruled (W3d); a holder may read the first as "no funds". Wording is not reopened here; flagged for Brian only.

## mrgui-batch-review-n2

- Tier: mrgui batch review (Nit, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/review-mrgui-batch-132-134-135.md (N-2)
- Owed:
  - `plain.rs:324-380` `plain_conditions` builds the "Heir 1/Heir 2" numbering with two passes; fine, no defect.

## rw134-s1-m1

- Tier: whole-diff rw134 s1 (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/whole-diff-rw134-s1.md (M1)
- Owed:
  - Balance's and Send's row-local "Show details" close on every redraw
    - Where: round/balance.slint:175 (`property <bool> details-open` in MemberRow) and round/send.slint:129 (in the `for f[i] in SendBridge.from` item); balance_round.rs:695 (`b.set_members(members(&s.rows))`) and :435 (`s.set_from(froms(v))`) set a new `ModelRc` on every `refresh()`, and Slint 1.18.1 drops and recreates every repeater instance when the model changes (`model/repeater.rs` L663-673: `RepeaterInner::default()` when `old_model != m`).
    - Run: zz_s1_send_probe.rs `s1_send_fold_after_tick`: `PROBE ticked=Some(true) label shown after tick: false`; `s1_balance_fold_after_refresh`: `PROBE balance label shown after Refresh: false`. Fails closed (mr's label is folded again, one press reopens it); a holder comparing the label while ticking loses it each tick. Fix direction: keep the open rows in a bridge array keyed by the row's label (as Restore's `RestoreBridge.details-open`), or update the models in place.

## rw134-s1-m2

- Tier: whole-diff rw134 s1 (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/whole-diff-rw134-s1.md (M2)
- Owed:
  - at row E38 (a rescan refused, still Watching) WK-W3 disappears
    - Where: refugium-view restore/watch.rs:573-576 takes `txcount` only from `Outcome::Watching`; the E38 arm (`RecordUnwritable { rescan: true }`, watch.rs:598-604) ends in `Ended::Watching` with `txcount: None`, although run.rs:541 read the count (`let before = self.txcount()?`). SPEC_ui §12.1 item 8 (delta) puts the line under Watching's name in every Watching. Fails closed (no number shown, no wrong number). Fix direction: carry the previous `latest`'s txcount (or `txcount_seen`) into the E38 `Latest`.

## rw134-s1-m3

- Tier: whole-diff rw134 s1 (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/whole-diff-rw134-s1.md (M3)
- Owed:
  - WK-W2 is not spoken by the disabled Continue
    - Where: round/restore.slint:382-393: Continue is an `IceButton` (no `reason`/`accessible-description`, widgets.slint:100-130) and the reason is a bare `Muted` under it. SPEC_ui §5.5 (L3976) classes "a reason under a disabled control (the control speaks it as its description)"; Watch's reason (a WizButton) is spoken, Continue's is not. As ruled (Q2 named a `Muted`), so a screen-reader gap rather than a transcription error. Fix direction: Continue as a `WizButton { reason: RestoreBridge.s6-continue-reason; }` or give IceButton an `accessible-description`.

## rw134-s1-m4

- Tier: whole-diff rw134 s1 (Minor, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/whole-diff-rw134-s1.md (M4)
- Owed:
  - (narrow Home guard): weaker than R9 in principle, no wrong Home passes it in practice
    - Where: crates/mr-gui/tests/scroll.rs:275-281: `exact_home` is false for the dashboard's NARROW size and for the only wizard size (NARROW), so those rows check only "first control back in view", not R9's "first back at its y".
    - Plants run (crates/mr-gui/ui/widgets.slint PageKeys Home, each reverted with `git checkout`): (A) Home -> `PageKey.up`: start FAIL (`Home: "Create a Refugium" is back where it was`, left 160), dashboard FAIL (`"New setup" not back in view after Home`), wizard PASS; (B) Home a no-op (`return accept`): wizard FAIL and dashboard FAIL (`"Guided" not back in view after Home`, `"New setup" not back in view`). So a Home that does nothing is caught; the wizard row passing (A) is because one page up from the wizard's end already reaches its top at 720x1080 (its page is under two pages tall), not a hole a real bug walks through. Not Important.
    - A tighter check that holds on the narrow window too (the outer stack moves the whole screen; only the page's `content-y` moves a control on the screen): fixtexts/I3-narrow-home-guard.diff (`git apply --numstat`: `9 0 crates/mr-gui/tests/scroll.rs`) records `first.y - bounds().1` before the keys and asserts `back.y - bounds().1` equals it after Home, for every size. Run: see GREEN below.

## rw134-s1-n1

- Tier: whole-diff rw134 s1 (Nit, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/whole-diff-rw134-s1.md (N1)
- Owed:
  - "<n> seconds after each deposit" prints n without thousands separators (plain.rs:66-71, `{n}`), while mr's label beside it prints `51,200 seconds` (mr-codec 3815bb4 tip.rs:385 `count_noun` uses `fmt_int`). Only waits under a day (n < 86,400) reach it.

## rw134-s1-n2

- Tier: whole-diff rw134 s1 (Nit, deferred)
- Status: deferred-minor
- Owning phase: ownerless Minors batch (end of line)
- Source: refugium-coordinator coordinator/agent-reports/whole-diff-rw134-s1.md (N2)
- Owed:
  - a repeated quorum word is numbered like a role: two "2-of-3" paths read "2-of-3 1: ... · 2-of-3 2: ..." (plain.rs numbering applies to every who-word). Faithful to Q5 ("A who-word that occurs more than once is numbered"); flag for F2.


## screens-plan-r1-m1-current-lead-claim

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-1" (Claude Opus 5.5)
- Owed:
  - SP-2 says d(k) "is mr's current rule, `mr current --lead 180d`": false for deadlines 25,920 to 28,799 blocks ahead (`current` measures a lead at 540 s a block, `first_receivable_epoch` and the deadline guard at 600 s, `Lead::from_days`). Fix: "It is the epoch `mr address` hands out at `--min-lead 180` without `--accept-deadline`; `mr current --lead 180d` agrees except for deadlines 25,920 to 28,799 blocks ahead, which `current` skips." The printed `mr current --lead 180d` exits 2 as written (missing `--height`, `--time`, the card); give it as a reference, not a command. Follow-up `screens-deposit-epoch-choice`'s reference changes with it.

## screens-plan-r1-m2-picker-refused-row-text

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-2" (Claude Opus 5.5)
- Owed:
  - A picker row whose d(k) is refused shows T-WS-19, "mr refused, as shown below", and the picker shows no mr panel (SP-9; r1 fold keeps T-WS-19 there for refused, T-SD-10 for none). Fix: a picker-only text T-RC-07 "<R>: Refugium Wallet cannot tell which epoch takes deposits; open the wallet to see mr's reason." Fails closed (the row is greyed).

## screens-plan-r1-m3-recheck-receive-after-rollover

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-3" (Claude Opus 5.5)
- Owed:
  - SP-7 re-runs the Receive read "for the same wallet" after a Recheck balance press; when that read's d(k) (now computed in the read job, r1 I-3) has moved past e, SP-8 turns Receive off but the second job still hands out epoch e, which mr refuses with CLI-only lines. Fails closed. Fix: "... the Receive read for the same wallet, only when e is still d(k) after the read; otherwise the section shows the off reason."

## screens-plan-r1-m4-days-to-date-zero

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-4" (Claude Opus 5.5)
- Owed:
  - <DAYS TO DATE> = `wait_text(H - blocks)` reaches H = blocks (a deadline at the tip is inside the lead), while SP-23 defines `blocks_wait_text` for N >= 1 only and `wait_text` takes u32 from an i64 difference. Fix: SP-2 "H - blocks, at least 1", or SP-23 adds "0 gives "0 blocks (now)"".

## screens-plan-r1-m5-note-amount

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-5" (Claude Opus 5.5)
- Owed:
  - <AMOUNT> in T-PN-01 to T-PN-03 and the note record's "amount (u64, satoshis)" are undefined (Send: the Amount field or the payee output with everything; refresh/move: inputs' sum or the output after the fee). Fix: "amount: the PSBT's payee output (Send) or its one output (refresh, move), after the fee."

## screens-plan-r1-m6-target-exists-test

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-6" (Claude Opus 5.5)
- Owed:
  - SP-8's Move forward "the target epoch (SP-11) exists" has no test (mr's `epoch_exists`, the kept export, or the default scan). Fails closed. Fix: "exists: the kept export lists wallet (k, t)'s receive descriptor; else off with T-RH-06."

## screens-plan-r1-m7-refresh-target-reuses-shown-address

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-7" (Claude Opus 5.5)
- Owed:
  - Refresh's and Move forward's target is Receive's next unused address, possibly the one Receive here showed and the holder gave a payer (T-RB-06: "Shown until a payment to it arrives"); the refresh output then lands on it. Funds stay in the wallet; privacy and T-RB-06's promise break. Fix: the target takes the next unused index after the one Receive here last showed.

## screens-plan-r1-m8-kind-0x000b-collision

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build (E11 owner)
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-8" (Claude Opus 5.5)
- Owed:
  - Kind 0x000B is also the example kind of the title-line architect's Restore "roles" record (coordinator `agent-reports/architect-title-line-s1.md`:110, "e.g. 0x000B"). Latent collision. Fix: the save-load kinds table reserves 0x000B for the saved-PSBT note now, so the roles record takes 0x000C.

## screens-plan-r1-m9-ui-spec-refresh-errata

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-9" (Claude Opus 5.5)
- Owed:
  - SP-17 E5 misses UI spec text that still says Refresh after the build (the review's lines are at 331d9c50: L1612-1615, L1831-1832, L1837, L5946, L6029, L6060-6061, L6125-6128; re-find them at the build's base, the UI spec moved 24 to 47 lines by 9eb7c616). Fix: E5 "every 'Refresh' of §4.2.1, §12.2 and §12.3 that names Balance's or Receive's read button reads 'Recheck balance'".

## screens-plan-r1-m10-text-pin-rows

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-10" (Claude Opus 5.5)
- Owed:
  - `scp_texts_q18` asserts two constants and no screen; `scp_recheck_texts` pins the label and read line by constant. Fix: `scp_texts_q18` also presses Save on a fixture and finds T-SD-07 on screen; `scp_recheck_texts` finds both on screen.

## screens-plan-r1-m11-refuge-1-rows

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-11" (Claude Opus 5.5)
- Owed:
  - Every SP-20 row uses refuge 0 (shape `None`); none pins `shape` Some(k) on the Receive, change or target AddressRequest, or the "member (e, 0) ... shape k (id" lookup for k >= 1. Fix: "refuge 1" variants of `scp_receive_hands_out_deposit_epoch` and `scp_send_change_in_deposit_epoch` (shape Some(1)).

## screens-plan-r1-m12-finding-your-way-texts

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-12" (Claude Opus 5.5)
- Owed:
  - T-FW-02 "The rail on the left" is false below 1200 px (SP-3: a top bar). Fix: "The rail (a bar along the top in a narrow window) ...". T-FW-04/-05/-07/-11 describe Plates, Signers, Settings and the tour as built while each shows T-NV-01: Brian's STOP-2 (a) consequence, note only.

## screens-plan-r1-m13-time-axis-texts-more

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-13" (Claude Opus 5.5); extends `screens-plan-m2-time-axis-height-texts`
- Owed:
  - Add to that entry's list: T-WS-05 (<HEIGHT>) and T-WS-06 (<EPOCH WHEN>, <DAYS TO DATE>) have the same time-axis gap; SP-8 item 4 has no card for a date wallet with coins and no epoch date (time-axis "from <date>" parts): neither T-WS-09 nor T-WS-10 applies.

## screens-plan-r1-m14-anchor-only-regrade

- Tier: Minor
- Status: closed (re-grade only: `screens-plan-m1-no-deadline-change-epoch` stays Minor, no change owed)
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "M-14" (Claude Opus 5.5)
- Owed:
  - None: anchor-only shapes lock nothing, so d = 1 against mr's 0 changes only which equivalent epoch receives; both hand-outs pass the guard.

## screens-plan-r1-n1-t-ac-01-source

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "N-1" (Claude Opus 5.5)
- Owed:
  - SP-14 T-AC-01's source "P14" names no input in SP-0; name the board or ruling it comes from.

## screens-plan-r1-n2-stop-status-line

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "N-2" (Claude Opus 5.5)
- Owed:
  - SP-0's "Text marked "STOP-n" is not built until Brian answers" while every STOP is ruled: say "No STOP is open."

## screens-plan-r1-n3-lead-in-blocks

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "N-3" (Claude Opus 5.5)
- Owed:
  - SP-2's "at least L after the tip" hides `Lead::from_days`'s 600 s a block (M-1): say "L = 25,920 blocks (180 days at 10 minutes, mr's `Lead::from_days`)".

## screens-plan-r1-n4-fake-answer-shape

- Tier: Nit
- Status: closed (r1 fold: SP-19's change row now reads "a fake `first_receivable_epoch` answers `Ok` with epoch d"; SP-2 gives the three typed answers)
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r1.md` "N-4" (Claude Opus 5.5)
- Owed:
  - None.

## screens-plan-r2-m1-d-some-o-refused-cell

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-1" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] SP-2 line 71, kinds with d none: the cell (d Some, o none or refused) is undecided in the "Each epoch's kind" rule, and "e is open when o is refused" makes T-WS-04 "Your heirs can spend these coins now" a statement of fact on an unread o. Unreachable: o is the same call at a smaller lead, so d Some implies o Some and o none implies d none, and at lead 0 `TipLeadOverflow` cannot occur if it did not at 180. Fails closed. Fix wording: add to SP-2 "d(k) none or Some with o(k) refused cannot arise; if it does, treat it as d refused."

## screens-plan-r2-m2-mixed-label-distinct-waits

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-2" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] SP-2 line 74: a mixed label with two or more distinct block waits plus a seconds wait: "each distinct wait's text (block waits as above, ...)" can mean the smallest block wait only or every distinct block wait; row scp_seconds_wait_has_no_open_height pins only one block plus one seconds. Fix wording: "when the label holds both, `<WAIT>` is the smallest block wait's text and each distinct seconds wait's text, in label order, joined by ' or '".

## screens-plan-r2-m3-one-block-label-singular

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-3" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] SP-2 line 74: mr's label for one block reads "each UTXO's confirmation + 1 block" (`count_noun`, mr export.rs@3815bb4e:L951-958), but the rule names the pattern `<n> blocks`; a 1-block wait would not match and the wallet would be a date wallet or wait-less. Fix wording: "`<n> block` or `<n> blocks`" (the built plain.rs:75-78 already reads both).

## screens-plan-r2-m4-picker-refused-row-no-reason

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-4" (Claude Sonnet 5.5)
- Owed:
  - [pre-existing T-WS-19, extended by fold 73999a1] T-WS-19 ends "mr refused, as shown below." The picker rows (SP-9, one-refuge picker) show T-WS-19 with nothing below it; the holder cannot reach mr's refusal there. Fails closed (row greyed). Fix wording: SP-9 says a greyed T-WS-19 row also shows mr's failure line under the row, or T-WS-19 loses "as shown below" and the wallet screen's panel carries it.

## screens-plan-r2-m5-stale-d-vocabulary

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-5" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] Stale vocabulary after the none/refused split: SP-21 STOP-3 ruling (line 500) and P4 (line 409) say "d(k) has no value"; T-WS-19's column reads "d(k) unknown". A reader of those lines meets a third term. Fix: "d(k) none" and "d(k) refused" there.

## screens-plan-r2-m6-order-cells-first-that-applies

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-6" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] Order cells: Receive row lists "e is not d(k): T-WS-16" before "d(k) none: T-SD-10" and, with d none, "e is not d(k)" is true with no <D> to print; SP-2 line 71 resolves it but the table does not. Same for Refresh: "a date wallet: T-AC-05; d(k) refused: T-WS-19" against SP-2 line 72 "Refresh the wait ... off with T-WS-19" on a date wallet. SP-11 lines 166-167 still list T-AC-19 and T-AC-20 unconditionally; only SP-2 omits them. Fix wording: add "first that applies, in this order" to the cells and "(not shown when d(k) is none, SP-2)" after T-AC-19 and T-AC-20 in SP-11.

## screens-plan-r2-m7-continue-action-off-screen

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "M-7" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] SP-11 Continue (line 170): when d moves from Some to none or refused between step 1 and Continue, "Move forward's target differs" but step 1 "is drawn again for the new values" has no screen for an off action. Fix wording: "when the action is then off, step 1 is left and the wallet screen shows the action off with T-AC-33's text beside it".

## screens-plan-r2-n1-w3e-forms-row-name

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "N-1" (Claude Sonnet 5.5)
- Owed:
  - [fold 73999a1] SP-19 w3e_forms row: "its seconds rows stay" names rows in a different test (`w3e_forms_seconds_locks`, balance_plain.rs:84); say "the seconds tests stay".

## screens-plan-r2-n2-until-next-recheck-read

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/review-screens-plan-spec-r2.md` "N-2" (Claude Sonnet 5.5)
- Owed:
  - [pre-existing] SP-7 "until the next read": a Receive read (T-RH-02) is not a Balance read and does not refresh d/o; say "until the next Recheck balance read". Fails closed: since `c117e58` the Receive read asks d at its own tip and shows T-WS-16 (or the none-receivable text, or T-WS-19 and mr's line) instead of handing out at a stale epoch (FOLLOWUP `receive-refusal-printed-command-fails`); before it, mr's deadline guard refused the stale hand-out.
  - [superseded for Receive, Brian 2026-11-28] "a Receive read refreshes neither" no longer holds: a Receive read whose d(k) at its own tip moved replaces refuge k's d, o and tip, as a Continue does (receive-race whole-diff review M1, option (a); plan B2, spec SP-7). A Receive read whose d did not move still refreshes nothing, so "until the next Recheck balance read" stays the wording for every other case.

## grid-spec-faithfulness-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-spec-faithfulness.md` M-1 to M-13, N-1 to N-3 (Claude Opus 5.5), and `design/agent-reports/author-grid-spec.md` Minors M-1, M-2, M-4; filed unfixed by `design/agent-reports/grid-spec-fold-1.md` (Claude Sonnet 5.5, claude-sonnet-5-5). M-8 is fixed by that fold (E-G6, GR-12.4, GR-26), the catalog-row Minor (author M-3) is the coordinator's; neither is filed.
- Owed:
  - [pre-existing] faithfulness M-1: "card" in GUI text: T-GR-61 ("plus your card", Brian's ruled text) and T-GR-84 ("by its card") conflict with `C:status/mrgui-open-save-walk.md:18` ("no 'card' in GUI text"); note both in the WORDING_REVIEW list for Brian's wordsmithing pass (the ruled definition allows it).
  - [pre-existing] faithfulness I-2 part, owed to the coordinator: add the reworded T-GR-80 and T-GR-81 to the WORDING_REVIEW list (direct-to-master record, `coordinator/scripts/direct-push.sh`).
  - [pre-existing] faithfulness M-2: the Empty tag outline is `line-muted` (GR-5.4); UI §7 (`design/SPEC_ui_refugium_wallet.md:4156`) says `control-edge`. Add the change to E-G2 or use `control-edge`.
  - [pre-existing] faithfulness M-3: an empty wait cell draws the bezel and track (GR-6); the synthesis says "An empty wait wallet shows only the numeral" and RingAlign "no coins, so no ring". Draw the face without the track, or cite the reason.
  - [pre-existing] faithfulness M-4: the axis-row total chip scrolls with the track (GR-14.2), so at 960 px it leaves the "top-right cell" synthesis Q4 ruled. Make it sticky at the panel's right edge.
  - [pre-existing] faithfulness M-5: GR-17 names no variant, but the CHOSEN VariantHiddenRuled card and banner do. Cite the parent's binding reason (`design/SPEC_screens_plan.md:64`, "named in Send's stays line (SP-10) only") instead of "the variants spec's".
  - [pre-existing] faithfulness M-6: GR-8.3 does not give the definition card with More `role="dialog"` (ruled-boards Q9 "card is a dialog"). Add it for the definitions build.
  - [pre-existing] faithfulness M-7: the label card's pointer look (r3: "the card border turns ice") is missing from GR-4 and GR-15.
  - [pre-existing] faithfulness M-9: S-C left the fixture "member" texts to this spec; GR-21 item 11 leaves them untouched without saying why. State that they are unreachable in the round (UI spec L417-419: no sidebar), or reword them.
  - [pre-existing] faithfulness M-10: nothing covers an heir reading the grid (memory product-goals-v1: holders and heirs). Name it in GR-26 with an owner.
  - [pre-existing] faithfulness M-11: the epoch taking deposits now is not marked on the grid (architect Q4 "current", never ruled). Add it to GR-26 as an open point.
  - [pre-existing] faithfulness M-12: GR-21 does not list these product-adjacent choices: the cell hover shade `surface-active`, "selected" meaning the card is open, the hover card role `tooltip`, T-GR-03 not remembered, the scroll position not remembered. List them with reasons.
  - [pre-existing] faithfulness M-13: the claim in GR-11 that a description change on the focused arrow is spoken is unverified; TRACE `grid_move_announcement` checks only the property. Add an Orca or AT-SPI check to the build.
  - [pre-existing] faithfulness N-1: T-GR-87's source is W-D9-1, but D9 is now excluded (NARROW PICK); cite R4 frame 1, which carries the same hint.
  - [pre-existing] faithfulness N-2: GR-5.2 does not say the calendar page is neutral in every state (synthesis tension 3).
  - [pre-existing] faithfulness N-3: T-GR-70 "Open <E>" does not say which refuge when several refuges have an open epoch; consider "Open <W>".
  - [pre-existing] author M-1: the brief addendum's line cites into the rulings file are off by one to four lines against 28f29cbb0 (:248 is :247; :226 is :222; :196-198 is :197-198; :208-214 is :207-213; :219-221 is :218-221); the spec cites the file's own lines.
  - [pre-existing] author M-2: D1's aria labels gloss "Epoch I (epoch 1 in mr)" for the second epoch (the off-by-one pass 2 I1 found); the spec's names use `epoch_a11y` and SP-2's gloss. Retire the board's old gloss when the boards are next touched.
  - [pre-existing] author M-4, follow-up `grid-amount-fit` (GR-26): measure the 14 px amount value, the 12 px unit and the tag lines in 124 px cells at scale 1, 1.5 and 2 (DR R14's build check); its GREEN commit closes this line.

## grid-spec-wording-review-rows-owed

- Tier: Minor
- Status: owed-to-coordinator
- Owning phase: coordinator (WORDING_REVIEW is a direct-to-master record: `coordinator/scripts/direct-push.sh`)
- Source: `design/agent-reports/grid-spec-fold-2.md` (Claude Sonnet 5.5, claude-sonnet-5-5); fold 1 left the T-GR-80 and T-GR-81 line in `grid-spec-faithfulness-deferred-minors` (faithfulness I-2).
- Owed: WORDING_REVIEW rows for T-GR-80 and T-GR-81 (reworded for the ring and the rail marks), and for the fold 2 texts: T-GR-86 (key line for the variant marks, with its future-version sentence), T-GR-94 (key line for the ticks, now with the thinning and spacing sentences), T-GR-97 (hover, "Variant wallets holding coins in this epoch: <COUNT>") and T-GR-98 (hover explainer, "A future version of Refugium Wallet will show variants."). Brian did not understand the word "hidden": none of these holder texts uses it.

## grid-spec-r1-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-spec-r1.md` Minors and Nits (Claude Opus 5.5, claude-opus-5-5); filed unfixed by `design/agent-reports/grid-spec-fold-3.md` (Claude Sonnet 5.5, claude-sonnet-5-5).
- Owed:
  - `grid-spec-r1-m1`: GR-2 Due is one block late on the wait path (BIP-68: valid at height >= coin height + N). Fix: "Due: L at most 0 on the date path, at most 1 on the wait path" (or open height (blocks - c + 1) + N - 1 in the parent).
  - `grid-spec-r1-m2`: GR-8.4 Open-to-heir state lines miss a date-path cell at L = 0 (mr's o counts e unopened). Fix: "Open to heir, first coins due on the date path: T-GR-39 then T-GR-40."
  - `grid-spec-r1-m3`: GR-3.4 P unclamped: above P = 5,062,765 blocks no k reaches 68 px; tiny P passes f32's exact range. Fix: "with k = 50 still under 68 px, label only ticks at least 68 px from the last label; tick marks are not drawn closer than 2 px".
  - `grid-spec-r1-m4`: GR-17.3 the 12 px under the cell holds only 5 px of the 10 px stack line. Fix: "a row with a cell carrying two stack lines is 5 px taller (227 px, or its tallest cell plus 37 px)".
  - `grid-spec-r1-m5`: GR-14.4 "7.6 at 1440 px (996 px / 131 px)" is not derivable (1440 gives 1036 px, 7.9 epochs). Fix: state the column rule or the figure.
  - `grid-spec-r1-m6`: T-GR-56 with no tag reads "<R>, Epoch 3: , 0.1 sBTC"; <TAG> covers only d(k) refused. Fix: "with no tag, T-GR-56 reads <R>, <EPOCH A11Y>: <AMOUNT>".
  - `grid-spec-r1-m7`: T-GR-80 "amber when nearly empty" is wrong for waits of 25,920 blocks or less and a clamped date-path ring. Fix: "amber when it opens within 25,920 blocks (mr's 180-day lead)".
  - `grid-spec-r1-m8`: T-GR-33 and T-GR-35 on an empty cell of an open epoch print "open at block ..., reached". Fix: an empty cell of an open epoch shows "This wallet holds no coins. Coins sent here are open to your heirs at once." in place of T-GR-33 or T-GR-34 + T-GR-35.
  - `grid-spec-r1-m9`: an amount of 14 or more characters is wider than the 112 px inside a cell (GR-5.2). Fix: "a value wider than the cell widens that cell (the placement rule uses its real width)".
  - `grid-spec-r1-m10`: GR-6 N is undecided when two wallets tie at F with different N. Fix: "the smallest N among them".
  - `grid-spec-r1-m11`: GR-5.4 handles d(k) refused only, not o(k) refused with d(k) Ok. Fix: "with o(k) refused, cells follow the d(k)-refused rule".
  - `grid-spec-r1-m12`: GR-10.6 back from a wallet whose cell is no longer drawn is undecided. Fix: "focus goes to the row's last drawn cell".
  - `grid-spec-r1-m13`: no TRACE row pins GR-5.1 placement and leaders, GR-5.5 rail marks, GR-5.2 bar heights, T-GR-69, GR-8.2's horizontal shift or T-GR-05's hide. Fix: add rows.
  - `grid-spec-r1-m14`: CLOSED by fold 5 (review r2 M9), decided the other way: T-GR-88 replaces every other state line, T-GR-42 included (GR-8.4). Was: d(k) refused plus a seconds-only cell, T-GR-42 or T-GR-88 undecided; fix "T-GR-42 wins".
  - `grid-spec-r1-m15`: a press-and-drag starting on a cell or an arrow (pan, row drag, or activation) is undecided (GR-14.2, GR-9.6). Fix: "a press on a cell or arrow that moves more than 4 px pans the track (cell) or drags the row (arrow) and does not activate it".
  - `grid-spec-r1-m16`: GR-6 "ring, rail mark and tag agree" holds only when the header has a height kind alone (mr's d can come from a time deadline). Fix: say so, or derive the date-path amber from the tag.
  - `grid-spec-r1-m17`: TRACE `grid_esc_from_wallet_focuses_its_cell` last clause holds only when the wallet's cell is among the earlier epochs. Fix: "a wallet among the earlier epochs".
  - `grid-spec-r1-n1`: GR-22 "`git grep -i grid -- crates` finds only ..." also finds crates/refugium-view/tests/create_menu.rs:2675 and :2724 (unrelated). Fix: name them.
  - `grid-spec-r1-n2`: GR-17.3 "99+" is unreachable (a cell has 1 to 32 wallets); harmless.
  - `grid-spec-r1-n3`: T-GR-96 ("no tip") cannot show under a read with amounts (SP-7); harmless.
  - `grid-spec-r1-n4`: GR-8.4's T-WS-08 branch on the wait path is dead (every coin opens at or before H, GR-2); harmless.
  - `grid-spec-r1-n5`: GR-21 item 20's "card count min(n, 2)" holds only when the Main wallet holds coins; the decision itself is sound for v1.

## grid-spec-r2-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-spec-r2.md` Minors (Claude Sonnet 5.5, claude-sonnet-5-5); filed unfixed by `design/agent-reports/grid-spec-fold-r2.md` (Claude Sonnet 5.5, claude-sonnet-5-5). M9 is closed by fold 5 (see `grid-spec-r1-m14`).
- Owed:
  - `grid-spec-r2-m1` (design/agent-reports/review-grid-spec-r2.md:61): GR-5.1 sentence 1 still ends "else the x of tip + N" for a no-opening cell, and "the rule for a cell with no opening (GR-5.4)" points at GR-5.4. Fix: "A cell with no opening, in place of the above, takes ..." citing the next sentence.
  - `grid-spec-r2-m2` (design/agent-reports/review-grid-spec-r2.md:62): GR-5.2 "A cell with no opening shows T-GR-26" also hits an empty seconds-only wait cell that T-GR-20 read. Fix: "T-GR-26 (T-GR-20 for an empty wait cell)" or a TRACE case.
  - `grid-spec-r2-m3` (design/agent-reports/review-grid-spec-r2.md:63): GR-5.5 "min(tip + N, H(d(k)))" has no N for a seconds wait with an epoch date, and tip + N can lie left of the window edge. Fix: "N undefined: H(d(k)); a dot left of the edge is not drawn".
  - `grid-spec-r2-m4` (design/agent-reports/review-grid-spec-r2.md:64): TRACE `grid_empty_cell_ideal_x` uses H = tip + 20,000 for a d(k) cell, below mr's 25,920-block lead. Fix: H = tip + 30,000.
  - `grid-spec-r2-m5` (design/agent-reports/review-grid-spec-r2.md:65): GR-10.5 a read that closes the open order menu leaves focus undefined. Fix: "closes the menu as Esc does, focus returning to its opener".
  - `grid-spec-r2-m6` (design/agent-reports/review-grid-spec-r2.md:66): GR-21 item 6: txid hex order, schema mismatch counted as unparsable, and a write keeping other Refugia's records. Fix: the report's sentence.
  - `grid-spec-r2-m7` (design/agent-reports/review-grid-spec-r2.md:67): GR-8.1 when the pointer leaves cell B while focus stays on cell A, A's card is not said to return. Fix: "when the pointer leaves, the focused cell's card shows".
  - `grid-spec-r2-m8` (design/agent-reports/review-grid-spec-r2.md:68): GR-5.1 cell 124 px + gap 8 px = 132 px against the 131 px pitch: a yearly row gets a 1 px leader from the third cell. Fix: min gap 7 px, or leaders only above 4 px.

## grid-spec-r3-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-spec-r3.md` Minors and Nits (Claude Sonnet 5.5, claude-sonnet-5-5); filed unfixed by fold 6 per the architect's fix texts (refugium-coordinator `agent-reports/architect-grid-r3-fixtexts.md`, Claude Opus 5.5, claude-opus-5-5). M-1 is fixed by fold 6 (E-G8).
- Owed:
  - `grid-spec-r3-m2` (design/agent-reports/review-grid-spec-r3.md:33): TRACE `grid_calendar_date_placement_future` and `_past` name the calendar refuge's wallets "(0, 0)" and "(1, 0)", which in the spec's (k, e) notation are Family vault's and Long horizon's. Fix: a fourth refuge k = 3 with wallets (3, 0) and (3, 1), and say whether Long horizon and Rainy-day are in the fixture.
  - `grid-spec-r3-m3` (design/agent-reports/review-grid-spec-r3.md:34): a calendar cell whose hidden variant (a wait wallet) holds the first coins gets T-GR-44 ("the ring, the mark and the tag follow them") and an F from that variant, although GR-2 says a calendar cell has no opening height. Fix: "T-GR-44 is not shown on a calendar cell", and say whether such a variant's F decides the calendar cell's tag.
  - `grid-spec-r3-m4` (design/agent-reports/review-grid-spec-r3.md:35): a calendar date far in the future places its cell thousands of px right and the track, footer scroll width and ticks grow without bound (layout only). Fix: cap the placement at 1,000 epochs of P right of the tip, or leave to the build.
  - `grid-spec-r3-n1` (design/agent-reports/review-grid-spec-r3.md:38): E-G8's "never printed text" stands beside E-G3's printed tick labels "+1 yr". Fix: one line in E-G8's Why, "the tick labels are graphic labels, E-G3".
  - `grid-spec-r3-n2` (design/agent-reports/review-grid-spec-r3.md:39): TRACE `grid_calendar_date_placement_past`'s "a date equal to the tip's date maps to Hp = tip" holds only at a mediantime of 00:00:00 UTC. Fix: "with the fixture's tip, the date 2030-01-01 maps to Hp = tip".

## grid-spec-r3-i1

- Tier: grid build
- Status: closed (GREEN 1.3: `grid_no_opening_cell`; Claude Sonnet 5.5, claude-sonnet-5-5)
- Owning phase: grid build
- Source: design/SPEC_grid.md GR-2 (a refuge with no lock) and GR-23 row grid_no_opening_cell; design/agent-reports/review-grid-spec-r3.md I-1; refugium-coordinator agent-reports/architect-grid-r3-fixtexts.md
- Owed: RED row grid_no_opening_cell as fixed (a build that reads "any time" as a whole label fails its `2 of @0, @1, @2 any time` case; one that takes any part ending ` any time` fails its Family vault case, which must read T-GR-11). Closed by its GREEN commit.

## grid-spec-r3-i2

- Tier: grid build
- Status: owed-to-build
- Owning phase: grid build
- Source: design/SPEC_grid.md GR-5.4, GR-8.4, GR-9.1, GR-12.1, GR-13.3, T-GR-103, E-G9 and GR-23 rows grid_cell_tags_by_first_coins, grid_calendar_date_placement_future, grid_calendar_cell_tags_by_kind, grid_sort_calendar_refuge_by_placement; design/agent-reports/review-grid-spec-r3.md I-2; Brian 2026-11-19 (refugium-coordinator status/screens-designer-qs.md@3e77615a1:L76)
- Owed: RED rows grid_cell_tags_by_first_coins and grid_calendar_date_placement_future as fixed, and the new rows grid_calendar_cell_tags_by_kind and grid_sort_calendar_refuge_by_placement (a build that draws no Move now, leaves a calendar cell untagged, raises the banner on a confirmed calendar coin, or sorts a calendar refuge after every refuge with an F fails one). Closed by its GREEN commit.

## lock-kind-coin-opening

- Tier: build
- Status: closed (GREEN G1: regtest row `scpp_regtest_coin_opening` on Core 31.1 with small locks (older(50), after(120 to 300)) per ruling R4 and the resume 11 ruling (a); the boundary values older(65535) and after(1260000) stay proven by the label-driven rows `scp_coin_opening_oldest` and `scp_coin_opening_no_confirmed` in screens_plan.rs, ruling (b))
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5
- Owed: TRACE scp_coin_opening_oldest / _no_confirmed on signet coins from a funded preset card (3of5-2heirs: older(65535) | after(1260000)) and a Build-my-own S5 card: T-WS-07, T-WS-13 rows, T-RC-12, T-WS-34 match `testmempoolaccept` of an heir spend at the named height (RED at h + N - 1 too).

## lock-kind-refresh-recompute

- Tier: build
- Status: closed (GREEN G1: regtest row `scpp_regtest_refresh_recompute` on Core 31.1 with small locks (older(50)) per ruling R4 and the resume 11 ruling (a); the label-driven side is `scp_coin_opening_oldest`'s refresh leg in screens_plan.rs, ruling (b))
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5
- Owed: refresh the oldest signet coin; the next read's T-WS-07 names the next-oldest coin's opening (no carried value).

## lock-kind-height-floor

- Tier: build
- Status: closed (GREEN G1: regtest row `scpp_regtest_height_floor` on Core 31.1 with a small floor (older(50) and after(300)) per ruling R4 and the resume 11 ruling (a); the boundary values stay proven by the label-driven S2 rows in screens_plan.rs (`scpp_wallet_cards` and `scpp_wallet_deposits`' T-WS-34 legs, `scpp_fallback_texts_calendar`'s T-SD-21 leg), ruling (b))
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5
- Owed: S2 label; open height the later; T-WS-34, T-SD-21.

## lock-kind-unordered

- Tier: build
- Status: closed (GREEN G1: regtest row `scpp_regtest_unordered` on Core 31.1 (B1, B2 and S4 cards; a date 30 days ahead or 30 days past at creation, small height locks) per ruling R4 and the resume 11 ruling (a); the label-driven unordered rows in screens_plan.rs (`scpp_wallet_cards`, `scpp_wallet_deposits`, `scpp_fallback_texts_calendar`) stay the proof of the preset's boundary values, ruling (b))
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5
- Owed: (QT (a)) B1, B2 and S4 cards; texts while unreached, the one answer after each lock is reached (signet: a date in the past at mint and a height ahead).

## lock-kind-grid-coin-opening

- Tier: build
- Status: closed (GREEN grid 6.1: `grp_regtest_coin_opening_oldest`, `grp_regtest_wait_cell_floor`, `grp_regtest_cell_both_dates` in refugium-view `tests/regtest_grid.rs` on Core 31.1 via `scripts/regtest.sh`; the unit rows `grid_coin_opening_oldest`, `grid_wait_cell_floor`, `grid_cell_both_dates` of 1.1 and 1.2)
- Owning phase: grid build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5
- Owed: grid_coin_opening_oldest, grid_wait_cell_floor, grid_cell_both_dates, T-GR-116 (this entry and `lock-kind-grid-unordered` are one bullet in the report: "`lock-kind-grid-coin-opening` / `lock-kind-grid-unordered` owed-to-build, grid build").

## lock-kind-grid-unordered

- Tier: build
- Status: closed (GREEN grid 6.1: the three `grp_regtest_*` rows with `lock-kind-grid-coin-opening`; the unit rows of 1.1 and 1.2)
- Owning phase: grid build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5
- Owed: grid_coin_opening_oldest, grid_wait_cell_floor, grid_cell_both_dates, T-GR-116 (shared bullet with `lock-kind-grid-coin-opening`; see that entry).

## lock-kind-relative-due-off-by-one

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan spec
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 5 and 4
- Owed: P L125 / G L72 call a block wait due when h + N is at or below `blocks`, but BIP 68 L51 lets the spend into block h + N, i.e. at tip h + N - 1: rw names the opening one block late. `from height H` is consistent (nLockTime H is final in block H + 1). Owner: screens-plan build, pin on signet (section 5); the report's section 5 bullet names the owner as screens-plan spec.

## lock-kind-blocks-due-boundary

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 4
- Owed: same finding as `lock-kind-relative-due-off-by-one` (report line 119): a block wait is called due when h + N is at or below `blocks`, but BIP 68 L51 lets the spend into block h + N, i.e. at tip h + N - 1; rw names the opening one block late. Pin on signet.

## lock-kind-date-reached-two-dates

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw `design/agent-reports/architect-lock-kind-sweep-truth.md` (coordinator agent-reports; Claude Opus 5.5, claude-opus-5-5), section 4
- Owed: "a date is reached" via o(k) is exact only when e's dates are one value per kind; a calendar floor beside a separate earlier date part reads "reached" at the earlier date. Build-my-own-only; QT (a) texts stay true (they name both), the floor's due test may be early.

## screens-plan-plan-r1-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-1 (Claude Opus 5.5, claude-opus-5-5)
- Owed: PLAN:460 `scpp_continue_action_off_to_wallet` "RED fails because Build hands out to step 1's target": at E2's RED Continue's body is a stub that sends nothing, so the row's first leg ("no AddressRequest is sent") PASSES on the stub and the row fails later, on the route (still step 1). The R3-revised fc keeps this cell. Fix: "RED fails because the stub stays on step 1 (no wallet screen)"; order the route assertion first.

## screens-plan-plan-r1-m2

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-2 (Claude Opus 5.5, claude-opus-5-5)
- Owed: PLAN:385 D2 leg "RED state: `shape` None": built Send already passes the From member's shape (crates/refugium-view/src/send/mod.rs:632 `shape_of(&item.label)`, :662 `shape: shape.filter(|k| *k != 0)`; send/build.rs:162-170 `change_request(.., shape, ..)`), so the RED request has `shape` Some(1) and fails on `epoch` 0 (vs 3). Fix: "RED state: `epoch` 0 (Q-20), `shape` already Some(1)"; the "shape fixed at 0" mutant is still caught.

## screens-plan-plan-r1-m3

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-3 (Claude Opus 5.5, claude-opus-5-5)
- Owed: PLAN:289, :305, :306 "stub shows T-WS-07", "Move forward is on", "Refresh is on" contradict the plan's own stub rule (PLAN:15-16, stubs return empty / `false`): an empty stub shows no card and leaves both buttons off; each row still fails, on the empty `<WAIT>` text or the missing T-AC-08 / T-AC-05 reason. Fix the three cells to "stub `<WAIT>` is empty", "no T-AC-08 reason", "no T-AC-05 reason".

## screens-plan-plan-r1-m4

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-4 (Claude Opus 5.5, claude-opus-5-5)
- Owed: PLAN:88 R2 names "B3a (T-WS-06, T-WS-29, row `scpp_days_to_date`)" but that row is B1's (PLAN:255). Fix: "B1 (row `scpp_days_to_date`) and B3a (T-WS-06, T-WS-29)".

## screens-plan-plan-r1-m5

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-5 (Claude Opus 5.5, claude-opus-5-5)
- Owed: the closing commit of `screens-plan-r1-m4-days-to-date-zero` ("the B3a commit made once the pin carries the mr fix", PLAN table and R5) has no step, FILTER, row name or pin check: the build can end with no owner scheduling it. Two conditions (mr fix lands after the build; nobody re-reads R5). Fix: a step "P3 (after mr's R2 fix lands): repin, add the equal-case legs to `scpp_days_to_date`, T-SD-12, T-AC-27, T-AC-28 rows", or a FOLLOWUPS line owned by the repin.

## screens-plan-plan-r1-m6

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-6 (Claude Opus 5.5, claude-opus-5-5)
- Owed: Phase F amends design/SPEC_gui_save_load_v0.md (E11), which scripts/spec-saveload-gate.sh and scripts/plan-saveload-check.py quote-check (not in CI, ci/run-decision.sh:105-106); F does not say to run them (lesson 193). F is blocked on the notes erratum, which rewrites F. Fix: F's lead adds "run scripts/spec-saveload-gate.sh and the save-load plan gate after E11".

## screens-plan-plan-r1-m7

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-7 (Claude Opus 5.5, claude-opus-5-5)
- Owed: SPEC:156 SP-10 Change says "with the everything choice on, Build needs no d(k) and runs as built", but the built Build always makes the change request (send/build.rs:322 `change_address(..)` and :344 `changeAddress`, also with everything; regtest_send.rs:214), while the binding TRACE rule (SPEC:505, "With the everything choice: no block and no change request") and PLAN's `scpp_send_change_everything_no_change` say none. The plan follows the TRACE row (binding), so no build choice; record a spec wording erratum ("runs as built, without the change request").

## screens-plan-plan-r1-m8

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md M-8 (Claude Opus 5.5, claude-opus-5-5)
- Owed: the CHANGE lines omit tests the steps must rewrite: round_screens.rs `continue_after_synced_connect` (2305), `fold_i1_status_bar_not_reachable_text_and_retry` (1742), `status_bar_name_only_on_node_form` (2176), `stop_1_retry_beside_node_text` (1577) hold `Route::Balance` (A1) and the first and last `Route::RoundReceive` (C2, "Continue to Balance"/"Continue to Receive" presses), and C2 lists no round_screens test though SP-19 names its 9 `RoundReceive` sites (`round_entry_points`, `round_no_call_on_mock_time` hold 2 each and are listed at A1 only). Fails closed (the variant removals break the build), but the gate's counts do not cover them. Fix: add `CHANGE A1 mr-gui round_screens` names (fold_i1..., status_bar_name_only_on_node_form, continue_after_synced_connect, stop_1_retry_beside_node_text) and a `CHANGE C2 mr-gui round_screens 4 round_entry_points round_no_call_on_mock_time continue_after_synced_connect stop_1_retry_beside_node_text`.

## screens-plan-plan-r1-n1

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md N-1 (Claude Opus 5.5, claude-opus-5-5)
- Owed: PLAN:3-5 "rw#140 was OPEN when this was written; when it merges, merge origin/main": done at bbc4976; drop the sentence.

## screens-plan-plan-r1-n2

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r1.md N-2 (Claude Opus 5.5, claude-opus-5-5)
- Owed: SPEC:431 E12 reuses `<W>` for `wait_text(N)` while SP-2 (SPEC:81) and ruling R1's stub label use `<W>` = "<R>, <E>"; name E12's placeholder `<WAIT>` (P1 applies E12, A4 uses `<W>`).

## screens-plan-plan-r2-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r2.md M-1 (Claude Sonnet 5.5, claude-sonnet-5-5)
- Owed: PLAN 272 (`scpp_epoch_values_until_next_recheck`, B2): the new clause "a Continue whose reads leave the action off replaces refuge k's d, o and tip" is an E2 behaviour, but the row sits in B2, where Continue's Build does not exist. B2's GREEN cannot exercise it, and the clause is covered only by the E2 row. Move the clause out of B2 (or mark "(tested at E2)").
## screens-plan-plan-r2-m3

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r2.md M-3 (Claude Sonnet 5.5, claude-sonnet-5-5)
- Owed: PLAN 520 (G1 command): without `--no-fail-fast` nextest stops scheduling after the first failure, so "4 tests run, 4 failed" is likely but not guaranteed; `scripts/regtest.sh` uses `--no-fail-fast --no-tests=fail`. Add both flags. I ran the command as printed with `RW_BITCOIN_BIN` unset on this HEAD: it stops with "no test target named regtest_screens" (exit 101), as expected before G1 writes that file; the RED claim is therefore only checkable in G1's own RED commit.
## screens-plan-plan-r2-m4

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r2.md M-4 (Claude Sonnet 5.5, claude-sonnet-5-5)
- Owed: PLAN 279 "every row asserts H above `blocks` only": G1's `scpp_regtest_coin_opening` has a `from height` spend that succeeds at tip X = H, i.e. H equal to `blocks`. If that row renders the app's text at that tip it asserts the equal case, before the pin may carry R2's mr change. Say that G1 names X from the label only and renders no text at tip = H until the pin, or scope the sentence to B3a.
## screens-plan-plan-r2-n1

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r2.md N-1 (Claude Sonnet 5.5, claude-sonnet-5-5)
- Owed: PLAN 520: expected "4 tests run, 4 failed" is not nextest's printed line ("4 tests run: 0 passed, 4 failed, 0 skipped"); quote the real line.

## screens-plan-plan-r3-i1

- Tier: Important (round 3, fixed by its exact fix text)
- Status: owed-to-build
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md I-1, line 9 (Claude Opus 5.5, claude-opus-5-5)
- Owed: step G1: the folded text is built and its RED row runs as printed (G1's one RED plant (h + N - 1) does not make three of its four rows fail, or not for their stated reason).

## screens-plan-plan-r3-i2

- Tier: Important (round 3, fixed by its exact fix text)
- Status: owed-to-build
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md I-2, line 45 (Claude Opus 5.5, claude-opus-5-5)
- Owed: step D2: the folded text is built and its RED row runs as printed (D3's RED row `scp_send_change_refusal_is_not_fallback` passes on D2's head).

## screens-plan-plan-r3-i3

- Tier: Important (round 3, fixed by its exact fix text)
- Status: owed-to-build
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md I-3, line 94 (Claude Opus 5.5, claude-opus-5-5)
- Owed: step E2: the folded text is built and its RED row runs as printed (No row tests the r2 I-2 rule "a refresh with d none at Continue goes on" (missing case)).

## screens-plan-plan-r3-i4

- Tier: Important (round 3, fixed by its exact fix text)
- Status: owed-to-build
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md I-4, line 122 (Claude Opus 5.5, claude-opus-5-5)
- Owed: step A1: the folded text is built and its RED row runs as printed (The per-step gate command fails as printed).

## screens-plan-plan-r3-m1

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md M-1, line 148 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [fold efffe45] PLAN:461 `scpp_continue_kind_changed_replaces_held` RED cell "Continue keeps the held values": at E2's RED, Continue's body is a stub that reads nothing and shows nothing, so the row fails on its first leg (no T-AC-33), not on held values (the class of filed `screens-plan-plan-r1-m1`; same at :454 "`accept_deadline` false" and :456 "the call has a change address", where no request or call is made at all) [pre-existing for :454/:456]. Fix: "the stub Continue makes no reads and shows no T-AC-33".

## screens-plan-plan-r3-m2

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md M-2, line 149 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [fold r1 1af7c83, kept by efffe45] PLAN:460 `scpp_continue_action_off_to_wallet`, d-refused leg: the row does not assert mr's panel on the wallet it lands on, but T-WS-19 (SPEC:246) ends "mr refused, as shown below". A build that holds "refused" without Continue's failure passes the row and shows T-WS-19 pointing at nothing (two conditions: d refused at Continue but not at step 1; the build drops the failure). Fix: add "with mr's panel of Continue's refused call once under the buttons".

## screens-plan-plan-r3-m3

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md M-3, line 150 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [pre-existing] PLAN:604-612 "The full gate (every CI job)" omits three steps of CI's `regtest` job: `cargo clippy --locked -p refugium-node -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest --all-targets -- -D warnings` and the two "test-regtest" graph checks (.github/workflows/ci.yml:472-480). G1's new `regtest_screens` target is linted only by that clippy line. Fails closed on the head's CI.

## screens-plan-plan-r3-m4

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md M-4, line 151 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [pre-existing] PLAN:551 closes "screens-save-note-kind (SP-22)" at GREEN F1, but design/FOLLOWUPS.md has no `## screens-save-note-kind` entry (only SPEC:565 names it). F is blocked on the notes erratum. Fix: file the entry, or say F1's commit files and closes it.

## screens-plan-plan-r3-m5

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md M-5, line 152 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [pre-existing] PLAN:458 `scpp_continue_target_hand_out` "shape k (Some(1) for refuge 1)" names no refuge-1 case; both its fixtures are refuge 0 ((0, 0), (0, 2)). The builder has to make up the refuge-1 wallet and d. Fix: "and Move forward from (1, 0) with d(1) = 2 sends epoch 2 with `shape` Some(1)".

## screens-plan-plan-r3-m6

- Tier: Minor
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md M-6, line 184 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [pre-existing] PLAN:126 `CHANGE P1 refugium-view create_menu 3 ...` omits `s4_minted_who_can_spend` (crates/refugium-view/tests/create_menu.rs:4048), which reads mr's own `create` output and changes with the pin alone. Run: a scratch worktree at 267f7f5 with only the mr-codec rev moved to 6a5d05c9eb58c22fb149b37edade7c04a51a23f5 (Cargo.toml and Cargo.lock), `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`: "1358 tests run: 1357 passed (3 slow), 1 failed, 20 skipped", the one failure `refugium-view::create_menu s4_minted_who_can_spend` at create_menu.rs:4067, left "spending path 2: @1 (creator) alone, 61,215 blocks (382 to 468 days) after each deposit", right "... 382 days after each deposit". Fails closed (the phase's full gate), the class of filed `screens-plan-plan-r1-m8` (SP-19's grep list is incomplete). Fix: "CHANGE P1 refugium-view create_menu 4 s4_editor_field_refusals s4_path_summaries s4_what_mint_makes s4_minted_who_can_spend". The run also shows the pin compiles with no rw change (no epoch seam exists before B2), so P1's "minimal compile fix" is empty when P1 precedes B2.

## screens-plan-plan-r3-n1

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md N-1, line 156 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [pre-existing] PLAN:33-34, :41, :107-110 still say phase 0 "waits on mr#201 landing"; it landed (mr master merge 6a5d05c9eb58c22fb149b37edade7c04a51a23f5, 2026-11-19) and P1 can name that rev. Add that this pin does NOT carry R2's mr change (mr 6a5d05c9 crates/mr-codec/src/guard.rs:2385 is still `if v < now`), so R2's "until the pin carries it" stays in force after P1.

## screens-plan-plan-r3-n2

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md N-2, line 157 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [fold r1 1af7c83] PLAN:340, :386 "appends the leg to the row's TRACE Rule cell, the Quote cell unchanged": SP-20's columns are name | rule | expected (SPEC:482); there is no Quote cell, and "Rule cell" can be read as the `rule` column (which holds "SP-9") or the expected cell. Say "the expected cell".

## screens-plan-plan-r3-n3

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md N-3, line 158 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [fold r1, efffe45] PLAN:89, :450, :460 "wallet (k, e) drawn for (or shows for) the new read": SPEC:174 says "drawn for the new values"; Continue makes no balance read, and "new read" can be taken as running one. Use "the new values".

## screens-plan-plan-r3-n4

- Tier: Nit
- Status: deferred-minor
- Owning phase: screens-plan build
- Source: rw design/agent-reports/review-screens-plan-r3.md N-4, line 159 (Claude Opus 5.5, claude-opus-5-5)
- Owed: [pre-existing] PLAN:104 "expected "N tests run, N failed"" is not nextest's line ("N tests run: 0 passed, N failed, 0 skipped"); filed `screens-plan-plan-r2-n1` names only :521.
## grid-plan-r3-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-plan-r3.md` Minors and Nit (Claude Opus 5.5, claude-opus-5-5); filed unfixed; M-1 closed by the architect r3 DQ fold 8155653 (M-1 (a) rows, M-1 (b) focus to T-RB-01)
- Owed:
  - `grid-plan-r3-m2` (design/agent-reports/review-grid-plan-r3.md:22): M-2 (Minor) `grid_banner_confirmed_over_own_coins` leaves h free, so its <HEIGHT> mutant can survive
  - `grid-plan-r3-m3` (design/agent-reports/review-grid-plan-r3.md:28): M-3 (Minor) `grid_tab_order` does not say no banner is shown
  - `grid-plan-r3-m4` (design/agent-reports/review-grid-plan-r3.md:34): M-4 (Minor) plan header names the spec as rw#139 head 1181abf "final"
  - `grid-plan-r3-m5` (design/agent-reports/review-grid-plan-r3.md:42): M-5 (Minor) "The full gate (every CI job)" omits the regtest job's three other steps
  - `grid-plan-r3-n1` (design/agent-reports/review-grid-plan-r3.md:117): N-1 (Nit) RED expected text is not nextest's

## grid-plan-r2-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-plan-r2.md` Minors and Nit (Claude Sonnet 5.5, claude-sonnet-5-5); filed unfixed by the r2 fold
- Owed:
  - `grid-plan-r2-m1` (design/agent-reports/review-grid-plan-r2.md:44): M-1 (Minor) 1.1 `grp_calendar_cell_hp`: "52,559.5, not rounded" reads as a fractional Hp
  - `grid-plan-r2-m2` (design/agent-reports/review-grid-plan-r2.md:50): M-2 (Minor) 6.1: the two acceptance rules, by lock kind, meet at a tie for `grp_regtest_wait_cell_floor`
  - `grid-plan-r2-m3` (design/agent-reports/review-grid-plan-r2.md:58): M-3 (Minor) 1.5 `grid_crumb_row_focus` "in view" has no stated geometry at 1.5
  - `grid-plan-r2-n1` (design/agent-reports/review-grid-plan-r2.md:69): N-1 (Nit) 4.1 `grp_banner_texts_and_set` catches cell still reads "counting variant coins in another cell"

## grid-plan-r1-deferred-minors

- Tier: Minor
- Status: deferred-minor
- Owning phase: grid build
- Source: rw `design/agent-reports/review-grid-plan-r1.md` Minors and Nits (Claude Opus 5.5, claude-opus-5-5); filed unfixed by the r1 fold
- Owed:
  - `grid-plan-r1-m1` (design/agent-reports/review-grid-plan-r1.md:147): design/PLAN_grid.md:327 `grid_calendar_cell_tags_by_kind` RED cell "tags or banner empty": its tags (1.1), hover lines (1.2) and footer cell (1.3) pass at 4.1 RED and, under :332's planted stub, the banner is not empty; it fails on the banner legs. Say "the banner legs fail (the planted stub's banner; no T-GR-68 banner)".
  - `grid-plan-r1-m2` (design/agent-reports/review-grid-plan-r1.md:148): PLAN:118 / :210 / :251 no row sums past `u64::MAX` (cell amount, <ROW TOTAL>, <TOTAL>, footer sums); unreachable from Core (21e6 BTC = 2.1e15 sats, four orders below u64::MAX; per-member values already saturate, balance/read.rs:218, :226); conditions: a node answering amounts beyond the supply, in a release build. Name `saturating_add` as the built read does.
  - `grid-plan-r1-m3` (design/agent-reports/review-grid-plan-r1.md:149): PLAN:121 Hp for a past date not on a 600 s boundary: "plain division" is Rust's truncation toward zero or a floor (`div_euclid`); the spec does not say; position only, sub-block. Also `Tip.mediantime` is `u64` (SPEC Q-47): add "signed arithmetic (a past date in u64 overflows)" to the catches cell.
  - `grid-plan-r1-m4` (design/agent-reports/review-grid-plan-r1.md:150): PLAN:440-442 (Tests that change) says `w38_every_screen_shift_tab_back_one_forward_one` and `round_screens_contrast` are extended at 3.2, 3.3, 4.2, 5.1 and 5.2, but only 1.5 has a CHANGE line, so the built gate never counts those rewrites. Add CHANGE lines for those steps.
  - `grid-plan-r1-m5` (design/agent-reports/review-grid-plan-r1.md:151): SPEC_grid.md:432 E-G7 cites the parent's SP-6 "at L107" and T-DB-04 "at L202"; on main 5da7204 they are :111 and :206 (e8476ef added lines). PLAN:127 names neither; add "(main 5da7204 :111, :206)".
  - `grid-plan-r1-m6` (design/agent-reports/review-grid-plan-r1.md:152): PLAN:371-384 6.1 names no card or labels; the unit rows' labels (52,560-block waits, `from height 1,260,000`) need 52,560 to 1.26 M mined blocks, so the implementer must pick mineable Build-my-own labels; no 6.1 row exercises a time-lock refuge's Hp against a real `mediantime`. Name the labels (or "Build-my-own labels with waits under 200 blocks and floors under tip + 400").
  - `grid-plan-r1-m7` (design/agent-reports/review-grid-plan-r1.md:153): PLAN:382 `grp_regtest_cell_both_dates` "the heir spend is accepted at the first moment": say "accepted at creation through the past date's part (BIP 113 median time past), rejected through the height part until tip H".
  - `grid-plan-r1-n1` (design/agent-reports/review-grid-plan-r1.md:154): PLAN:102-104 the generic RED command omits the `nix develop .# -c` wrapper that :16 mandates for every cargo call; print it once in the form.
  - `grid-plan-r1-n2` (design/agent-reports/review-grid-plan-r1.md:155): PLAN:45 "steps 1.2, 1.3 go after the pin lands" means after screens P1's GREEN (`wait_text` routed through mr), not the rev bump alone; say "after screens P1 GREEN".

## debuginfo-profile-comment

- Tier: Minor
- Status: deferred-minor
- Owning phase: ownerless
- Source: coordinator `agent-reports/whole-diff-debuginfo.md` (whole-diff debuginfo mr#206 + rw#142, Claude Sonnet 5.5, claude-sonnet-5-5)
- Owed: M mr/rw Cargo.toml [profile.dev/test] comment should state why `debug = "line-tables-only"` is set, and for rw that ci.yml overrides it to 0 (review whole-diff-debuginfo M2).

## w2-b-temp-pin-a761c728

- Tier: W2 build (phase B)
- Status: deferred-minor
- Owning phase: W2 phase B (before merge, or the first PR after mr #199 merges)
- Source: coordinator RULING 2 (11-19) in briefs/build-w2-phase-b.md
- Closed by rw#144 fold r1: the TEMP PIN is gone. mr-codec is pinned to mr master 7fc61f6afa33afecb503817740a3eeb38b37571d (the merge of #210; first pinned at #199 head a761c728, then #210 head 570bfd18); the two Cargo.toml comments fixed; codec-check, plan-w2-gate and the suites rerun.
- Owed (done): the `hot-parent` role grammar line of SPEC_w2 §W2-12 was re-copied from mr SPEC_mr_sitting §4.2 (ST-PLAN-28) at this repin (s1 M-2).

## w2-b-record-seed-blocks

- Tier: W2 build (phase B)
- Status: deferred-minor
- Owning phase: W2 (next phase)
- Source: mr SPEC_w1t_mr_sitting_tui.md §T19.7 (a761c728)
- Owed: I1 `record-seed <name>` blocks (a seat filled from a key record typed in mr-gui; `Plan.records` is written empty) and the bring-your-own-seed warning in mr-gui.

## w2-b-w1t-errata-rest

- Tier: W2 build (phase B)
- Status: deferred-minor
- Owning phase: W2 (next phase)
- Source: mr SPEC_w1t_mr_sitting_tui.md §T19.3 items 5, 6, 7, 9, 10 (a761c728)
- Owed: the practice banner and the mainnet refusal for a `practice yes` hand-back (item 5; a practice hand-back is now read, host-test M-1), the passphrased seat's checklist route (6), mr-gui reading the hand-back by itself (7), Receive off after a failed or replaced closing check (9; phase B shows W2-C-06 on Receive only), the record seat's signer route first (10). Receive's W2-C-01/W2-C-06 are shown only for a card with a phone wallet (W1T item 2 says every plan). The cross-repo row `w2_cross_repo_w1t` runs mr's codec at the pin (the grammar both binaries share), not the mr-sitting binary; the real binary at the pin is run by the ignored row `w2_cross_repo_mr_sitting` (`crates/mr-gui/tests/w2_cross_repo_sitting.rs`, command in its header; not in CI: it needs mr-sitting built from mr at the pin).

## w2-b-slint-wiring

- Tier: W2 build (phase B)
- Status: deferred-minor
- Owning phase: W2 (wiring, as phase A's)
- Source: PLAN_w2_mr_gui_sitting.md B1-B4 name view rows only
- Owed: `w2_finish_waits_for_exchange` and the finish button T-EN-01 (FIX-D1 PR; `CreateModel::exchange_complete` is the predicate). The Slint controls (the phone wallet answers, the closing check, "Make the card without a phone wallet", spend or watch) are wired in resume 2: rows `w2_wire_phone_*` in crates/mr-gui/tests/w2_sitting_wiring.rs.

## rw144-review-minors

- Tier: W2 build (phase B), rw#144 review minors and nits
- Status: deferred-minor
- Owner: none (ownerless)
- Source: agent-reports/whole-diff-rw144-s1.md (Opus) and whole-diff-rw144-s2.md (Sonnet), coordinator repo; fold r1
- Owed (each report's lines verbatim; s1 M-1 CLOSED: ruled no Mint gate, architect rw144-i1-i2, one spec sentence in §W2-12; s1 M-2 CLOSED at the repin (hot-parent grammar re-copied); s2 M-2 CLOSED: the three doc comments in sitting.rs now say every plan, applied directly):
  - s1 M-1. phone.rs:465-470 / builder's logged decision: Mint is not gated on "Make the card without a phone wallet" (a plan with `hot`, a hand-back without it, Mint makes a cold-only card before the holder takes the one action STOP-9 offers). Harmless to funds (`exchange_complete` still waits for `declined`), but the spec's "with one action" reads as the route; the coordinator should confirm or the spec should say Mint is open meanwhile. FOLLOWUPS: `w2-b-decline-not-gating — Mint is open before the W2-H-03/-07 action; confirm or gate (s1 M-1)`.
  - s1 N-1. phone.rs:49-57 `closing_args` splits all of stdout on backquotes: one unpaired backquote anywhere earlier flips the odd/even parity. Today it falls to W2-C-08 (no span), so no wrong I8; a span scanner per line would be exact. FOLLOWUPS: `w2-b-closing-span-parity (s1 N-1)`.
  - s1 N-2. phone.rs:692 `read_closing_result` has no guard once a result is kept: a second call turns Pass into Fail or Fail into Pass (row w2_closing_files does exactly that). The GUI hides the action, so only the model API reaches it. FOLLOWUPS: `w2-b-closing-read-once (s1 N-2)`.
  - s1 N-3. PR body says "W1 18.7 not at pin; doc erratum landing separately": it landed on mr master (mr#207, 6c6323534); say so in the body at repin.
  - s2 M-1. phone.rs:639 `exchange_complete`'s `closing == Pass` conjunct and `choose_watch`/`choose_account`'s dependence on `spend_or_watch()` make the conjunct unreachable by the public calls (plant: 86/86 GREEN). Only a crafted draft reaches it: `load_hot` (phone.rs:903-945) accepts `closing` null with `use watch` and `account 84`. Fix: a draft-load row for that draft asserting `!exchange_complete()` and `spend_or_watch() == None`, or make load_hot refuse it.
  - s2 M-2. sitting.rs:94, 99-100, 853: doc comments say the closing pair is for "a plan with a `hot` block only"; the code (sit_command) and spec §W2-6 give it to every plan. Fix: reword to "every plan".
  - s2 M-3. Slint plant (`enabled: true` on the Spend pill in create.slint) was started but the mr-gui link failed after my earlier run was killed by a timeout (rust-lld undefined hidden symbol; not re-run to completion). The row w2_wire_phone_closing_and_watch asserts `accessible_enabled() == Some(false)` at line 1349, so I expect red, UNVERIFIED.
  - s2 M-4. `practice yes` hand-back: nothing to fail (W1T §T11.2: read as any other); w2_cross_repo_w1t only asserts it reads. If the intent was that Mint must show a practice notice, that is a product point for the coordinator; spec has no such text.
  - s2 N-1. build-w2-phase-b.md's closing line says "0 Critical, 0 Important, 0 Minor, 0 Nit" for a builder report; harmless.
- Fold r1 re-review (agent-reports/review-rw144-fold-r1.md, Sonnet), I-1 folded (the `hot ?` two-brought-seeds leg), M-1 and M-3 and N-1 applied; open:
  - M-2. W2-C-09 (texts.rs `W2_C_09`, SPEC_w2:695) names no next step. After a re-Mint on a finished sitting a new `mr-sitting sit` refuses the existing closing-out path (ST-START-07, mr SPEC_mr_sitting:1200), and W2-C-02 beside it says "Go back to mr-sitting to verify it", which is not runnable then. Safe (no deposit is enabled) but a dead end. Proposed ending, matching W2-C-08's own wording: append ` Make no deposit to this card until a wallet check passes.` A recovery step (answer ready again in the open sitting, or move the old closing result aside and run a new sitting) is undecided; see mr's `w1t-recheck-after-pass`.
  - N-2. FOLLOWUPS "Source: ... (a761c728)" lines name a superseded rev; fine as history.

## h8-wayland-root-cause

- Tier: mr-gui renderer (walk H-8)
- Status: open
- Owner: unset
- Source: coordinator agent-reports/triage-femtovg-glyph-ghosting.md; branch fix/h8-x11-interim
- Owed: find and fix why femtovg on native Wayland ghosts glyphs (clean under X11 and under the software renderer). Re-test native Wayland on slint 1.19 / femtovg 0.28, which needs Rust 1.95. Then drop the interim in `launcher.rs` (`renderers`, `drops_wayland`, `REFUGIUM_FEMTOVG_WAYLAND`).

## g4-spec-erratum-x11

- Tier: spec erratum (not edited here)
- Status: open
- Owner: unset
- Source: walk H-8; branch fix/h8-x11-interim
- Owed: `design/SPEC_framework_slint.md` G-4 step 1 ("It checks the X11 set or the Wayland set, according to the session (`WAYLAND_DISPLAY` or `DISPLAY`), not both") and step 2 ("It starts the real UI with femtovg in a child process") are out of step: on Wayland the femtovg child now runs with `WAYLAND_DISPLAY` removed (X11 via Xwayland) when `DISPLAY` is set, and with no `DISPLAY` the launcher starts software only. Opt-out: `REFUGIUM_FEMTOVG_WAYLAND=1`. Remove with `h8-wayland-root-cause`.

## h8-interim-review-minors

- Tier: mr-gui renderer (walk H-8 interim), rw#148 review minors
- Status: deferred-minor
- Owner: none (ownerless); remove with `h8-wayland-root-cause`
- Source: coordinator agent-reports/review-rw148-h8.md (Sonnet), fold r1; branch fix/h8-x11-interim
- Owed: (M-1 CLOSED in fold r1: `WAYLAND_SOCKET` counts as Wayland and is removed from the femtovg child with `WAYLAND_DISPLAY`.)
  - M-2. `libcheck` on Wayland checks only the Wayland set and `WAYLAND_GL`; the femtovg child, now on X11, needs `X11_SET` and libEGL/libGL. If they are missing it fails before the first frame and falls to software (safe, but a failed start or a 20 s timeout), and `--check-libs` still says "Session: Wayland". Fix: check the X11 set when `HostEnv` sends femtovg to X11.
  - M-3. Under `--diagnostic` nothing prints the `HostEnv` decision or that `WAYLAND_DISPLAY` was removed for femtovg. Fix: `diag!("host env: {host:?}")` after `HostEnv::from_env()` in `launcher::run`.

## h8-interim-rereview-minors

- Tier: mr-gui renderer (walk H-8 interim), rw#148 re-review minors
- Status: deferred-minor
- Owner: none (ownerless); remove with `h8-wayland-root-cause`
- Source: coordinator agent-reports/rereview-rw148-fold1.md (Sonnet 5.5), fold r2; branch fix/h8-x11-interim
- Owed: (I-A and M-B CLOSED in fold r2: the `run` carrier wiring has an integration row, and the launcher removes an inherited `REFUGIUM_HOST_WAYLAND_DISPLAY` from every child.)
  - M-A. `libcheck` (libcheck.rs ~111) checks only `WAYLAND_DISPLAY`, while `HostEnv.wayland` also counts `WAYLAND_SOCKET`; with SOCKET only, libcheck picks the X11 set while `renderers()` treats the host as Wayland. Harmless today (SOCKET-only plus DISPLAY drops it; SOCKET-only without DISPLAY goes software). Fix: make both read the same source.
  - M-C. A WAYLAND_SOCKET-only host with an empty `WAYLAND_DISPLAY` makes the carrier `Some("")`, so the sitting terminal gets an empty `WAYLAND_DISPLAY` (set but empty). Fix: skip the carrier when the value is empty.
  - N-A. Process notes only (the r1 fold report's "not re-run for terminal-spawn sanity" and an unfenced final batch); no action.

## fwc-first-word-checks-minors

- Tier: walk 2026-11-20 H-7 fix (first-word checks dropped for sitting-made seeds), architect minors
- Status: deferred-minor
- Owner: walk2-fix-provisional
- Source: coordinator agent-reports/architect-first-word-checks.md (Opus 5.5, 2026-11-20)
  - M-1. Ticks survive a make change: under §8.3 "any other change keeps the ticks", so a tick given to a Record seed comes back ticked after Record, then a sitting make, then Record (possibly with a different record). Today's record-field edit has the same gap; it does not get worse here. Proposal: drop a letter's tick when its seed's make or key record changes.
  - Not covered by a row: the create.slint `first-words.length > 0` condition (the hint hides when no tick is shown); checked by Brian's walk.

## rw147-whole-diff-minors

- Tier: walk 2026-11-20 H-7 fix (rw#147, first-word checks dropped for sitting seeds), whole-diff review minors
- Status: deferred-minor
- Owner: none (cross-cutting residue)
- Source: rw#147 whole-diff (coordinator agent-reports/whole-diff-rw147.md)
  - M-1. The brought (`Make::Existing`) leg of `sitting_letter` has no row that can fail: a regression that re-asks brought seeds' checks passes every suite (plant: 1307/1307 PASS). Fix: a third row in w2_sitting.rs with a seed set to `Make::Existing`, asserting `first_word_checks() == []` and `mint_gate(&node).enabled` with no tick.
  - M-2. The ruling's "plate type-back is strictly stronger" holds only when the plate is verified: with `verified no` (W2-V-01) a brought seed whose first word was mistyped in the sitting loses the old check (needs a skipped plate and a mistyped first word with a valid checksum). Read the SPEC erratum "checks its plate against them" as conditional.
  - N-1. The doc comment on `sitting_letter` (mod.rs:4435-4437) says the sitting "checks its plate against them"; make it "can check" (see M-2). Wording-only.

## rw151-whole-diff-minors

- Tier: walk 2026-11-20 mr-gui tests never open a real terminal (rw#151), whole-diff review minors
- Status: deferred-minor
- Owner: none (cross-cutting residue)
- Source: rw#151 whole-diff (coordinator agent-reports/review-rw151-term-leak.md)
  - M-1. w2_sitting_wiring.rs:398-400: the doc comment says the export "shows the not-found text", but the assertion is only `assert_ne!(... W2_SI_02)`, which also passes on an empty start line. Fix: reword the comment to "does not show the started text", or assert the exact not-found StartText.
  - M-2. The guard covers rows built through `rig()` only. A future row calling `set_env(EnvSnapshot::from_process())`, or a new test file building the controller with the default env, would leak unnoticed. Acceptable now (no other file reaches the export).
  - M-3. The guard sets process PATH with `unsafe set_var`, sound only under nextest (one process per test); under threaded `cargo test` it races other rows. Same pre-existing pattern at w2_sitting_behaviour.rs:211; CI uses nextest.
  - N-1. `inert_env()` assumes `<tmp>/w2-wire-no-such-dir` does not exist; a leftover directory of that name holding an `x-terminal-emulator` would be found. Negligible.
- [rw160-error-pulse-row] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw160-h4h2.md#m2 repo=rw :: The h2 rows cover only the success clear of the working pulse; no row covers the error, refusal or T31 paths.
- [rw160-finish-picks-double-redraw] status=open grade=M kind=perf owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw160-h4h2.md#m3 repo=rw :: finish_picks redraws twice per chooser answer (loop body and after the loop); harmless.
- [rw160-release-panic-abort] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw160-fold1.md#m1 repo=rw :: Cargo.toml [profile.release] panic = "abort" means catch_unwind in picker::on_thread cannot catch a chooser panic in a release build, so the "never stays open" comment at picker.rs:36 holds only for unwind builds; say so in the comment or accept.
- [rw160-open-step-bump-refused] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw160-fold1.md#m2 repo=rw :: on_open_step bumps chooser_gen on every call, including a refused step or the current step, so an open chooser's answer is silently dropped though the holder never left; bump only when the step is accepted and changed.
- [rw160-dropped-answer-silent] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw160-fold1.md#m3 repo=rw :: A chooser answer dropped by the generation filter gives no message (a holder who picked a folder then clicked a step bar sees nothing happen); a wording call, not decided.
- [rw160-run-held-leaving-tidy] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw160-fold1.md#n1 repo=rw :: w2_sitting_wiring.rs:1629 run_held_leaving follows HeldPicker's impl with no blank line and carries an unused label/en2 (let _ = (label, &en2)); cargo fmt accepts it, tidy only.
- [rw160-enditem-ended-arm-untested] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/fold-rw160-r2b.md#enditem-minor repo=rw :: No row reaches the Step::EndItem Closing::Ended arm of advance (crates/mr-gui/src/save_load.rs ~:1533), so its drop_chooser_answers() is untested; it needs a window with an item open, nothing due and unsaved work that is not the item's.
- [rw-resolve1121-timer-count-exact] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw-resolve-1121.md#n1 repo=rw :: round_no_call_on_mock_time counts timer lines exactly per file, so one timer swapped for another on equal line counts in sitting.rs passes; same design as every other entry.
- [rw-resolve1121-h13-hide-details-order] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw-resolve-1121.md#n2 repo=rw :: h13_page_keys_after_hide_details fails under the H-13 break at the press("Hide details") lookup (page_keys_create.rs:56) rather than at its own End/Home assertions.
- [rw-resolve1121-shared-target-dir] status=open grade=N kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw-resolve-1121.md#n3 repo=rw :: A reviewer's target dir name rv1121-target was also used by another agent's worktree, causing a cargo lock wait; process only.
- [rw-after-continue-stale] status=closed@a88fc5d7 grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/architect-rw146-sl-e38.md#minor repo=rw :: Main's "After Continue ... starts a new Create draft item" sentence (added by b39542a, missed by SL-E38) was stale against SL-E38; fixed by rw#146 (2026-11-21).
- [rw-fee-rate-wsh-only] status=open grade=M kind=funds owner=none filed=2026-11-21 src=agent-reports/review-rw159-classb-s1.md#m1 repo=rw :: send/rate.rs input_weight sizes non-wsh descs (sh, sh(wsh), pkh, wpkh) without their scriptSig, so a non-wsh listunspent desc shows a rate above the paid one; return None unless Descriptor::Wsh.
- [rw-fee-rate-node-binding] status=open grade=M kind=funds owner=none filed=2026-11-21 src=agent-reports/review-rw159-classb-s1.md#m2 repo=rw :: Review's paid rate trusts node-said listunspent desc and decodepsbt tx.weight and never checks the input count; bind each desc's script_pubkey to the PSBT input's witness_utxo, take the weight from the PSBT bytes, and drop the rate on any mismatch. (2026-11-25: since 89adaae the PSBT bytes are parsed locally and bound to decodepsbt's vin, input amounts and outputs (bug hunt r3 F1), so the input count is checked; the weight and the desc are still the node's.)
- [rw-fee-rate-action-no-label] status=open grade=M kind=ux owner=none filed=2026-11-21 src=agent-reports/review-rw159-classb-s1.md#m3 repo=rw :: action/mod.rs Step2 any_time falls back to empty and the fee line then shows one value where a range may apply; built_rate should return None when any_time_parts is 0.
- [rw159-two-rate-rounding-blind] status=open grade=M kind=test owner=none filed=2026-11-20 src=coordinator/agent-reports/review-rw159-classb-s2.md#m1 repo=rw :: R2's 1.500 rate is exact so it cannot see a rounding direction; only R1, R3 and R4 do; no action.
- [rw159-r5-line-filtered-run] status=open grade=N kind=docs owner=none filed=2026-11-20 src=coordinator/agent-reports/review-rw159-classb-s2.md#n1 repo=rw :: The build report's R5 line says "1 passed" (a filtered run), not the script's 21/21; say which.
- [rw159-multi-input-desc-row] status=open grade=N kind=test owner=none filed=2026-11-20 src=coordinator/agent-reports/review-rw159-classb-s2.md#n2 repo=rw :: No row has two inputs with different descs, so the sum of per-input witness weights over more than one input is untested (a weight = input_weight(first) plant would pass); add a row if cheap.
- [rw-file-workflow-not-in-fix] status=open grade=M kind=ux owner=none filed=2026-11-20 src=coordinator/agent-reports/resolve-rw-skipped-1120.md#file-workflow-not-in-fix repo=rw :: Not in the file workflow FIX: the H-2 hang and T30's offer for a file that cannot rebuild (triage owed), Ctrl+S and Ctrl+O (G9, G10), a file browser (S2), and the save line's visibility (walk item 28); texts T38 to T48 are in the wording review (SL-19).
- [rw-take-result-later-mint-keys-row] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/fix-rw153-after-146-1121.md#finding-1 repo=rw :: scp_create_finish_keys_pinned_at_mint cannot observe "the finish takes the later Mint's keys" (any key edit clears the card, so a kept card always has the first Mint's keys; a planted take_result change passes); add a unit row on take_result for a refused Mint with other keys (builder graded I as a coverage gap; coordinator regraded M 2026-11-21: path unreachable through the public flow, no wrong result).
- [rw143-s1-m1-chained-receive-on-check] status=open grade=M kind=ux owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#m1 repo=rw :: balance_round.rs:1144-1151 the chained Receive read after Recheck balance runs for (k, e) without re-checking Receive is still on (e = the new d(k)); real mr refuses it (fails closed); SP-7/SP-9 do not say which wins; run the follow-up only when wallet_actions(k, e).controls[0].enabled, else drop the chain.
- [rw143-s1-m2-o-refused-kind] status=open grade=M kind=docs owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#m2 repo=rw :: epoch.rs:27 with d(k) an epoch and o(k) refused every e (even e = d) is Open, so Refresh of the deposit epoch asks the typed sentence and sends accept_deadline true; SP-2 defines kinds only from o and d; spec erratum to decide (practically unreachable).
- [rw143-s1-m3-action-output-mark-check] status=open grade=M kind=input owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#m3 repo=rw :: action/mod.rs:488-492 step 2 marks every decoded output with T-AC-30 without comparing decodepsbt's address to the mr-checked address from job.rs:144; require one output equal to it (else Unreadable(DecodePsbt)) so the mark is only on an address rw handed out.
- [rw143-s1-m4-deposit-refused-panel] status=open grade=M kind=ux owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#m4 repo=rw :: send/mod.rs:963 DepositRefused shows only mr's last line (Shows::Text) while SP-10 says d refused stops Build with mr's refusal as a refused change address does (Shows::Change with mr's panel).
- [rw143-s1-m5-receive-doc-00] status=open grade=M kind=docs owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#m5 repo=rw :: balance/receive.rs:1-7 module doc still says this round hands out member (0, 0) only and begin_receive (balance/mod.rs:808-815) still targets (0, 0); stale after C2 and the (0, 0) entry has no caller in mr-gui.
- [rw143-s1-n1-g1-doc-heights] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#n1 repo=rw :: regtest_screens.rs:349-353 the doc says the heights match Core; say the spend uses the card's own lock values so the screen's height is checked in both directions (folded as I3 in c70e169; check the doc reads so).
- [rw143-s2-m1-walk-row-receive-here] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s2.md#m-1 repo=rw :: scpp_walk_start_to_finish uses the dashboard header Receive and opens then closes Send (no Build), so the plan's walk Receive here on the wallet screen and the Send screen's own steps are not walked.
- [rw143-s2-m2-receive-scroll-focus] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s2.md#m-2 repo=rw :: scpp_receive_scroll_focus_press second half asserts only no second hand-out with an address showing; the plan's scrolls to the section and focuses for that second press is not asserted.
- [rw143-s2-m3-fakeepochs-ignores-shape] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s2.md#m-3 repo=rw :: scpp_continue_target_hand_out and other E2 rows use FakeEpochs::new(|_, lead| ...) that ignores the shape so d for the wrong refuge is not distinguishable (the two-refuge fixture of ca45d70 covers that row; check the other E2 rows).
- [rw143-s2-m4-unordered-b1-ahead-leg] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s2.md#m-4 repo=rw :: regtest_screens.rs:547-563 unordered_b1 ahead leg stops Core checks at x - 1 and reads reached at x without asking Core at x for the wait heir; add one fx.expect(.., x, ..).
- [rw143-s2-n1-d3-reuse-first-d] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s2.md#n-1 repo=rw :: The D3 plan catch reusing the first Build's d has no plantable form: Build re-reads d inside the job by construction, so the row cannot fail for it; drop or reword the catch.
- [screens-plan-floor-reached-unit-row] status=open grade=M kind=test owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/rereview-rw143-classb-fold.md#m-1 repo=rw :: the reached-floor rule (c70e169) is covered only by the Core row unordered_s4; add a pure refugium-view row beside scpp_wallet_cards (FLOOR_CAL, kind Open, one coin: card names h + N, rows too) so the plant Lock::FromDate(_) if date_reached -> if false fails without Core.
- [screens-plan-wallet-header-no-body] status=open grade=N kind=test owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/rereview-rw143-classb-fold.md#n-1 repo=rw :: no row for the wallet screen header when wallet-body is false (no Recheck balance, no read line); the if ShellBridge.wallet-body gate is unasserted.
- [screens-plan-g1-doc-comment-wrap] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw143-classb-fold.md#n-2 repo=rw :: the G1 doc comment on scpp_regtest_coin_opening (regtest_screens.rs:350) runs to one 200-column line; wrap it.
- [screens-plan-d1-dashboard-send] status=open grade=M kind=ux owner=screens-plan filed=2026-11-21 src=coordinator/handoffs/coordinator-continuity.md#screens-plan-d1-dashboard-send repo=rw :: the dashboard's Send button still opens the From list (no wallet); remove with the dashboard Send button.
- [rw-deny-chrono-unmaintained] status=open grade=M kind=supply owner=none filed=2026-11-21 src=coordinator/agent-reports/directfix-rw-advisory-db-bump-2.md#minor-1 refs=rw-deny-ignores-recheck repo=rw :: chrono 0.4.45 is flagged unmaintained (RUSTSEC-2026-0543, ignored in deny.toml); a direct dependency of mr-gui and refugium-view; consider replacing it before any non-alpha release.
- [rw-deny-ignores-recheck] status=open grade=M kind=supply owner=none filed=2026-11-21 src=coordinator/agent-reports/directfix-rw-advisory-db-bump-2.md#minor-2 repo=rw :: re-check the RUSTSEC-2026-0441 (pin-utils) and RUSTSEC-2026-0543 (chrono) ignores in deny.toml at the next Slint upgrade.
- [h13-restore-step5-home-row-vacuous] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-h13-page-keys-mint.md#m-1 repo=rw :: h13_restore_step5_home_after_the_wheel_scrolled_the_focus_away passes on origin/main (Tab did not land on a control the wheel scrolls away), so it guards nothing for H-13; drop it or assert its precondition (a focus ring found before the wheel).
- [h13-wheel-steals-button-focus] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-h13-page-keys-mint.md#m-2 repo=rw :: any wheel flick takes the focus from a focused Tab-stop button (a user who Tabs to Mint then wheels): Enter and Space then reach PageKeys and the next Tab starts from PageKeys; document it in the PageKeys comment or restrict the steal to a focused item no longer visible.
- [h13-widgets-comment-wrap] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-h13-page-keys-mint.md#n-1 repo=rw :: widgets.slint L477-479 comment line is over-long and runs on (PageKeys then takes the focus, since Slint 1.18.1 drops...); rewrap it.
- [rw150-m1-rows-untouched-letter-card] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw150-h11.md#m1 repo=rw :: rows_untouched conditions heir_card == Sealed and sets all empty (mod.rs ~2548-2551) have no test (dropping both leaves preset_people 9/9 green), the one data-loss path of the preset switch; add h11_a_letter_or_card_mode_counts_as_an_edit rows to preset_people.rs (toggle_kit_letter, then set_person_heir_card with a non-Sealed card, then choose_preset keeps 4 rows).
- [rw150-m2-gui-preset-roles] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw150-h11.md#m2 repo=rw :: h11_gui_preset_fills_the_rows checks row counts only; add the roles (Role tick flags on rows 0..3).
- [rw150-m3-bare-shape-tests] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw150-h11.md#m3 repo=rw :: about 60 tests use the bare one-row shape a holder reaches only by deleting rows; add one full-flow Mint test on the default prefilled 2of3 (4 rows) and 3of5 (7 rows) with letters chosen by hand.
- [rw150-m4-switch-after-edit] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw150-h11.md#m4 repo=rw :: switch after an edit to owner-heir leaves roleless New participant rows (step1_changed unticks Co-signer); refill on switch is not offered after any row edit or removal; optionally note it in the erratum line.
- [rw150-n1-creator-number] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw150-h11.md#n1 repo=rw :: Creator numbers is 0 for a new Create but 1 for the prefilled one; invisible today, any future use of the Creator number would split.
- [rw150-n2-noop-tick-calls] status=open grade=N kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw150-h11.md#n2 repo=rw :: redundant no-op invoke_tick_row_role(..., true) calls remain in the mr-gui builders fill_steps_1_and_2 and owner_heir_step_2.
- [h12-watch-ui-stat] status=open grade=M kind=perf owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m1 repo=rw :: watch_tick stats and reads the hand-back path on the UI thread once a second; a hung network or removable mount freezes the window; move the stat to a worker thread and post the result back.
- [h12-watch-midedit] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m2 repo=rw :: the H-12 auto read can clear a typed record key field (W2-HB-07 clash) or move a letter picker while the holder edits the same step; consider pausing the tick while a key field has typed text.
- [h12-watch-modal-not-paused] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m3 repo=rw :: a modal (save, open, mint question) does not pause the H-12 watch (route stays CreateSetup) so the read happens under the modal; low risk since Mint needs the read first.
- [h12-watch-preexisting] status=open grade=M kind=input owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m4 repo=rw :: on an Unchanged re-export with an old hand-back file on disk the watch reads it within 1 s, its keys possibly from an earlier run; record the file's (mtime,len) in failed at arm time so only a later write is read.
- [h12-watch-fat-mtime] status=open grade=M kind=input owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m5 repo=rw :: the watch's failed signature is mtime+len; on FAT (2 s mtime) an equal-length rewrite inside 2 s is not re-read (the button retries).
- [h12-watch-load-sitting-unarmed] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m6 repo=rw :: the H-12 watch is armed only by Export; a saved draft reopened with an export and no read (load_sitting) is not watched (the button works); rule 1 says after an export, as decided.
- [h12-watch-waits-wording] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#m7 repo=rw :: rule 5 text says the watch stops when the holder leaves Create but the build pauses it (logged decision); the brief wording and the spec erratum should say waits.
- [h12-arm-watch-silent-none] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#n1 repo=rw :: arm_watch bails silently when sit_command() is None (cannot happen after Written or Unchanged).
- [h12-watch-missing-stop-rows] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw152-h12.md#n2 repo=rw :: no rows for the minted().is_some() stop, the current != w.path stop for open-another-file, the is_file() check and window close (rule 6 did not list them).
- [h12-spec-erratum] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/build-h12-handback-autoread.md#h12-spec-erratum repo=rw :: design/SPEC_w2_mr_gui_sitting.md The sitting line 289 says Reading never happens on its own; mr-gui now reads the default-path hand-back once on its own when the file appears (about once a second after an export, while Create is shown; a refused file is read again only when it changes); the sentence and plan row w2p_handback_not_automatic need the erratum; the spec was not edited.
- [h14-minted-reason] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw153-h14.md#m-2 repo=rw :: while Mint's gate is off for another reason (step-3 sibling answer, node job, not synced) the Minted button's bar reason and accessible description are the gate's text, not the Minted text (mod.rs:3613-3616 action_bar step 4), so a screen-reader user hears no explanation of Minted.
- [h14-remint-label] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw153-h14.md#m-3 repo=rw :: while a re-Mint runs after a refusal (begin_mint clears refused, mod.rs:3952) the bar reads Minted (disabled, with the job line as reason) until the result arrives; cosmetic and transient.
- [h14-build-report-minor-count] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw153-h14.md#n-1 repo=rw :: the H-14 build report says 2 Minor in its open items but those two are FOLLOWUPS lines, not findings; tidy only.
- [h14-spec-erratum] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw153-h14.md#followups repo=rw :: UI spec section 8.3 The action bar (P-21) says Mint sits beside Continue once Minted; now it reads Minted and is disabled until a change clears the card, a consent is unticked since the Mint, or a re-Mint is refused (PR #153).
- [h14-reopen-row] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw153-h14.md#m-1 repo=rw :: no dedicated GUI test that a reopened minted file shows Minted (shared path through take_result).
- [rw149-m2-no-item-open-writes-nothing] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw149-file-workflow.md#m-2 repo=rw :: no row fails when model.rs pending(None, _) appends an item (plant create.has_input().then(...)); add sl3_no_item_open_writes_nothing (open a several-item or T30 file, type into Create, assert begin_save_with is None and autosave_due_with false).
- [rw149-m3-seat-check-edit-row] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw149-file-workflow.md#m-3 repo=rw :: no row fails when edit_inputs (file.rs retain) keeps old seat-check records; extend sl4_plate_on_opened_setup_stays_in_its_item with a seat-check edit and assert the item's 0x0007 records equal Restore's.
- [rw149-m4-fix-text-h9-save-line] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw149-file-workflow.md#m-4 repo=rw :: the FIX text for the H-9 mg row says save line T1 after Close and start; the row asserts title, closed file and bytes (a fresh Create has no input so T1 cannot show); correct the FIX text.
- [rw149-n1-install-close-equivalent] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw149-file-workflow.md#n-1 repo=rw :: SaveSession::install closing the old file is an equivalent mutant (OpenFile::drop closes); keep the explicit close as documentation.
- [rw146-s1-m1-record-plates-prefix] status=closed@22e579a grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s1.md#m-1 repo=rw :: create/finish.rs:62 a refused record_plates shows without the mr: prefix unlike every other mr refusal in the block; map_err to format!("mr: {}", f.message) or rule it in SP-4. (2026-11-25: closed by bug hunt X3, 22e579a: held_inputs maps a refusal to mr_panel::FAILURE_PREFIX + message; review r1 M2.)
- [rw146-s1-m2-refused-mint-releases] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s1.md#m-2 repo=rw :: create_round.rs:793-797 any landed Mint result, a refusal included, calls release_finish; after a refused re-Mint the first card stays shown but the dashboard loses its watch; release only when the Minted card changed (compare finish_source() before and after finish_mint).
- [rw146-s1-m3-finish-survives-clear-card] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s1.md#m-3 repo=rw :: the finish does not stop when the card it gave is cleared (a key edit right after the press): the run still opens the dashboard on the cleared card; clear_card (create/mod.rs:940) should tell Restore to release_finish when a finish is Checking or Running, or the spec rules that the run goes on.
- [rw146-s1-m4-park-current-kit-notes] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s1.md#m-4 repo=rw :: restore/mod.rs:379-428 Parked omits current, kit_notes and roles_known; after a release the holder's Restore opens at step 6 with their inputs but a loaded setup's kit notes and refuge title parts are gone; park and restore those three.
- [rw146-s1-m5-finish-buttons-bypass] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s1.md#m-5 repo=rw :: restore_round.rs:263-266 and 392-393 the finish block's Check and Watch this Refugium (at Checked, after a refused or interrupted finish Check) run outside Finish::Checking or Running so a Watching reached that way opens no dashboard; set finish in on_check and the Ready arm when model.held().
- [rw146-s1-n1-add-plate-while-held] status=open grade=N kind=input owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s1.md#n-1 repo=rw :: restore/mod.rs add_plate and add_seat_check (546-549, 589-593) do not go through edit_with so they are not refused while held (the UI's inputs-enabled hides them; the model does not refuse).
- [rw146-s2-m1-keys-survive-export-row] status=closed@0d04779 grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s2.md#m-1 repo=rw :: rows could not fail for plant B; row scp_create_finish_bmo_keys_survive_export and the doc comment of scp_create_finish_keys_pinned_at_mint added in fold r1 step 3 (2026-11-21: filed already fixed).
- [rw146-s2-m2-foreign-seat-check-row] status=closed@0d04779 grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s2.md#m-2 repo=rw :: no row discriminated the seat_checks set-id filter; row scp_create_finish_drops_foreign_seat_check added in fold r1 step 3 (2026-11-21: filed already fixed).
- [rw-finish-watching-guard-row] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s2.md#m-3 repo=rw :: RestoreModel::watching_set_id's parked.is_some() guard (restore/draft.rs ~L180) has no row (plant M left 32 of 32 green; redundant by construction); a row needs a Restore draft item open while Create finishes, which no fixture builds.
- [rw146-s2-m4-wiring-rig-hermetic] status=closed@71a840a grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s2.md#m-4 repo=rw :: the w2_sitting_wiring rig's default EnvSnapshot was the host env, so a row reaching launch_args could start the real x-terminal-emulator; rig() now ends with set_env(EnvSnapshot::default()) (2026-11-21: filed already fixed in fold r1 step 1).
- [rw146-s2-n1-sp4-keys-wording] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/whole-diff-rw146-s2.md#n-1 repo=rw :: SP-4 item 3 says the keys.keys values are each the mk1 plate mk encode makes, but the request holds @i= key records and record_plates makes the plates; reword to each a @i= key record, api::record_plates gives the mk1 plate mk encode makes.
- [rw154-picker-open-modal-test] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw-resolve-154-146-145.md#m-1 repo=rw :: no test in crates/mr-gui/tests covers BalanceBridge.picker-open in modal-open (shell.slint); main's own gap, kept intact by the #154 merge resolution.
- [rw-shared-target-dir-unsafe] status=open grade=N kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw-resolve-154-146-145.md#n-1 repo=rw :: a shared --target-dir across worktrees of one repo is unsafe (cargo reused refugium-view built from another head, bogus could not find finish in create errors); run cargo clean -p refugium-view -p mr-gui for each head, and add it to the brief template.
- [grid-review-s1-m1] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#m-1 repo=rw :: a relative-lock coin is due one block late on every screen ((blocks - c + 1) + N <= blocks; BIP-68 allows block h + N); decide the convention with mr's and fix wallet/label.rs:369-378 and grid.rs:487 together (parent SP-2 rule).
- [grid-review-s1-m2] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#m-2 repo=rw :: after a Continue the grid mixes a new tip with old confirmations (replace_epochs replaces blocks but not the coins' confirmations, so wait F moves later by the gap); keep confirmation heights or the Recheck tip for wait coins.
- [grid-review-s1-m3] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#m-3 repo=rw :: grid/banner.rs:124-128 banner cells, W and T-GR-70's target follow k, not the refuge order (GR-12.2); with Your order or a sort active the banner names and opens a cell other than the top-most one.
- [grid-review-s1-m4] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#m-4 repo=rw :: grid/settings.rs:107-116 Store::set merges with or_insert so a stale in-memory record overwrites another run's newer write; the comment its records stay is true only for keys this run never loaded.
- [grid-review-s1-m5] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#m-5 repo=rw :: balance/mod.rs:590-592 a member whose label member_of/shape_of cannot read is dropped from the grid silently while the header's sums still count it, so GR-13.2's same TOTAL three times can disagree.
- [grid-review-s1-n1] status=open grade=N kind=input owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#n-1 refs=grid-s2-m3 repo=rw :: balance/mod.rs:608 a coin with no readable txid or vout becomes ("", 0) so every such coin shares one dismissed entry and one Dismiss hides them all (needs a node that omits txid).
- [grid-s1-n2-dismissed-coin-hash] status=open grade=N kind=secret owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#secret-list-rows repo=rw :: grid/settings.rs:39-44 writes SHA-256(set id + newline + txid:vout) per dismissed coin; anyone holding the settings file and the set id can test candidate outpoints from the chain and link this computer to them; a per-install random salt would stop it (row in status/secret-criticals.md).
- [grid-s2-m1] status=open grade=M kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#m1 repo=rw :: tag_of (grid.rs:606-607) duplicates Cell::due and Cell::soon (grid.rs:188-195); use one shared predicate to prevent the I2 drift.
- [grid-s2-m2] status=open grade=M kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#m2 repo=rw :: balance/mod.rs:588-590 label dedupe in grid_read is an unreachable branch and, if two receive labels ever matched, would drop the later one's coins; delete it or test it.
- [grid-s2-m3] status=open grade=M kind=input owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#m3 refs=grid-review-s1-n1 repo=rw :: balance/mod.rs grid_read a coin with no readable outpoint gets txid empty and vout 0 (unwrap_or_default); two such coins share one dismissed entry; skip such coins or key on index.
- [grid-s2-m4] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#m4 repo=rw :: no row ties replace_epochs (a Continue read, SP-11) to the grid; grid_read reads c.epochs which replace_epochs mutates by shared field, and a refactor to a copy would pass every row; variant slot (s > 0) through the real read is also untested.
- [grid-s2-m5] status=open grade=M kind=perf owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#m5 repo=rw :: grid_behaviour tests loop with 60 s pump_until timeouts; a hung glue wait costs a minute per row (headless).
- [grid-s2-n1] status=open grade=N kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#n1 repo=rw :: PLAN_grid-coverage.tsv GATE:changed-tests and GATE:errata rows were not run by the s2 reviewer (gate scripts are the builder's).
- [grid-s2-n2] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#n2 repo=rw :: P4 (Wait overwrites floor in openings, grid.rs:411) is equivalent only while mr prints the wait lock before from height; add a comment pointing at export.rs:962-975.
- [grid-fold-m1-o-refused-assert] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold.md#m-1 repo=rw :: grid_o_refused_no_open_claim (tests/grid.rs:1991) asserts tag != OpenToHeir; the erratum says no tag and hover T-GR-42, so Funded or Empty would pass; assert_eq the tag None and the hover equals the T-GR-42 text.
- [grid-fold-m2-tsv-mapping] status=open grade=M kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold.md#m-2 repo=rw :: grid_floored_wait_open_epoch_not_open_to_heir is attached to the T-GR-21 Empty rows (generator key GR-5.4.s1) while the erratum is T-GR-22; move it to GR-5.4.s2 in scripts/plan-grid-cov-gen.py:57 and regenerate.
- [grid-fold-m3-doc-drift] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold.md#m-3 repo=rw :: grid.rs:126 doc says none when d(k) is refused; it is also none when o(k) is refused; change to none when d(k) or o(k) is refused.
- [grid-m3-variant-floor] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold.md#m-4 repo=rw :: no row for a cell whose slot 0 is unfloored and a variant (s > 0) holds floored coins; Cell.floored ORs over every wallet with coins.
- [grid-fold-n1-assert-ne-style] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold.md#n-1 repo=rw :: grid_o_refused_no_open_claim and the floored row use assert_ne! whose failure prints left == right with identical values; assert!(tag != Some(..), "{tag:?}") reads better.
- [grid-balance-no-scroll-cue] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold2.md#m-5 repo=rw :: with the grid, banners and key, Balance's sums line and Send button start below the fold at 1440x1080 and 960x560 with no visible scroll cue (reachable by wheel, Tab, Page keys); a design question for Brian: a more-below cue or sums above the grid.
- [grid-pyc-committed] status=open grade=M kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw155-grid-fold2.md#m-6 repo=rw :: commit 209621e adds scripts/__pycache__/plan-grid-units.cpython-314.pyc (a build artefact); git rm --cached it and add __pycache__/ to .gitignore.
- [grid-balance-taller-than-1200] status=open grade=N kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/fold2-rw155-grid.md#part-2 repo=rw :: other mr-gui tests that reach Balance at a window under about 1800 px time out since 765f895; send_behaviour page_keys fixed by a tall window (hard-coded 1800 px, fails again with a few more refuges or banners), then shrink.
- [grid-build-m4] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m4 repo=rw :: remaining of the grid build: planted-mutant runs not done (mutation paused).
- [grid-build-m5] status=open grade=M kind=test owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m5 repo=rw :: tests/regtest_grid.rs copies Fx (about 200 lines) from tests/regtest_screens.rs; both should share one regtest_support::fx module.
- [grid-spec-build-m6] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m6 repo=rw :: PLAN_grid 6.1's grp_regtest_cell_both_dates says a past from <date> but a past date makes the cell open now (T-GR-104, no second line); built with a date 2 days ahead; and SPEC_grid GR-23 grid_calendar_cell_tags_by_kind says every reading line is T-GR-100 while (3, 0)'s date is before the tip (T-GR-104).
- [grid-build-m7] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m7 repo=rw :: GR-10.5 focus tracking covers cells, banner buttons, the earlier button, the order button, the arrows and the marker; a menu item is not tracked.
- [rw-h3-old-file-continue-refused] status=open grade=M kind=ux owner=format-freeze filed=2026-11-21 src=coordinator/status/walk-host-2026-11-20.md#item-5 repo=rw :: walk H-3: an old Build-my-own save file (written 11-19 by an older mr-gui) is offered Continue at Backup kits (T30) and then refused (T31, this version cannot rebuild it from the saved inputs); Brian 11-20: no backward compatibility yet, so decide at the format freeze (the H-2 hang during the rebuild is separate).
- [grid-spec-build-m1] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m1 repo=rw :: GR-5.1 says "+8 px" but the gaps between cells are 7 px; built to 7 px.
- [grid-spec-build-m2] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m2 repo=rw :: The 644 px track is not reachable with 32 px + 22 px paddings; built with the paddings.
- [grid-spec-build-m3] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/build-grid.md#m3 repo=rw :: Slint has no tooltip accessible role (the hover card uses role text) and no dashed border (held-row outline is solid ice).
- [rw-finish-export-again-hot] status=open grade=I kind=ux owner=w2-b-slint-wiring filed=2026-11-21 src=coordinator/agent-reports/review-rw161-hotfinish-s1.md#i-1 repo=rw :: Export again after a phone-wallet Mint keeps the card but drops the hand-back; Create's finish stays disabled with T-EN-03 and no control can complete the exchange (ruling needed: clear the card, refuse the export, or tie the exchange to the Mint).
- [rw-finish-exchange-retracted-inflight] status=open grade=I kind=ux owner=w2-b-slint-wiring filed=2026-11-21 src=coordinator/agent-reports/review-rw161-hotfinish-s1.md#i-2 repo=rw :: Taking the phone-wallet answer back after Open your Refugium was pressed does not stop the finish's Check, run or the Restore actions under it (ruling needed).
- [rw-replay-drops-hot-answers] status=open grade=I kind=ux owner=w2-b-slint-wiring filed=2026-11-21 src=coordinator/agent-reports/review-rw161-hotfinish-s1.md#i-3 repo=rw :: The Mint replay's write_closing resets hot.closing, watch and account after the draft loads them; a reopened item's finish waits again and §W2-15's kept answer is lost.
- [rw161-rereview-m1-sp4-exchange-wording] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw161-fold.md#m1 repo=rw :: SPEC_screens_plan.md SP-4 item 3: reword "the card's exchange stops being complete" to "the holder takes the card's exchange back at step 5", since Export-again or a step 1-4 change also clears the card without releasing Restore's held inputs (rw#161 rereview M1).
- [rw-wa1-known-case-deposit-epoch] status=open grade=M kind=funds owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#m-1 repo=rw :: W-A1 "Known, not a defect" case is coins at e_hi-1 (the deposit epoch on long-spacing cards), not e_hi; Move forward on, mr refuses at Continue naming --beyond-horizon; consider mapping the typed refusal to T-AC-43.
- [rw-wa1-t-ac-08-anchor-axis] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#m-2 repo=rw :: T-AC-08 "one epoch only" shows on an anchor-axis card (slot 0 has no after()) when the target is unlisted; the text is false there.
- [rw-wa1-test-table-rows] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#m-3 repo=rw :: W-A1 FIX leaves the spec test-table rows for the 4 new tests to the builder; give them verbatim.
- [rw-plan-grid-42-old-target-rule] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#m-4 repo=rw :: design/PLAN_grid.md:42 restates the pre-W-A1 "has a target" rule (not off for T-AC-08 or T-SD-10).
- [rw-wa1-act-uses-count] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-1 repo=rw :: W-A1 ruling says Act.later_member has 2 uses; it has 3 (screens_plan.rs:1508,1523,1653).
- [rw-wa1-t-ac-43-past-last-epoch] status=open grade=N kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-2 repo=rw :: T-AC-43 "yet" is false when the target is past slot 0's last valid epoch (locktime overflow, centuries out).
- [rw-wa1-turns-on-by-itself] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-3 repo=rw :: W-A1 rationale "turns on by itself, with no holder step" holds only across Checks; the kept export is fixed until E4/E5.
- [rw-wa1-t-ac-43-backticks] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-4 repo=rw :: The FIX's T-AC-43 row is wrapped in backticks that the inner from-lock code span closes.
- [rw-wa1-grid-target-helper] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw164-wa1-s1.md#m-1 repo=rw :: grid.rs:288-294 repeats the W-A1 "has a target" rule inline against read.wallets instead of the balance helper; share one predicate (action/mod.rs) so they cannot drift.
- [rw-due-note-send-off-advice] status=open grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw164-wa1-s1.md#m-2 repo=rw :: T-WS-26/27 and T-GR-109/41 name Move forward or Refresh for a due wait wallet whose Send is off (tr( or no any-time part), where both actions are off with Send's reason.
- [rw-open-note-last-sentence-target] status=open grade=N kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw164-wa1-s1.md#n-1 repo=rw :: T-WS-05/06/21/22/28 last sentence and T-AC-19/20 key on d(k) being an epoch, not on has-a-target; they differ only when the kept export is more than 10 years older than the read.
- [rw-grid-dk-twice] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw164-wa1-s1.md#n-2 repo=rw :: grid.rs:283 d_k and :301 d compute the same value in one loop.
- [rw-restore-step1-mark-drops-on-revisit] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-s1.md#m1 repo=rw :: Restore rail step-1 done mark drops on revisit of step 1 (Q22 as ruled); consider a latched node-passed flag.
- [rw-restore-behaviour-done-marks-steps2-5] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-s1.md#m2 repo=rw :: Add an on-screen assertion of the done marks for steps 2-5 in the restore_behaviour test.
- [rw-restore-rail-row-not-every-tied] status=open grade=N kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-s1.md#n1 repo=rw :: Add a rail row for Step5State::NotEveryTied.
- [rw-h4-held-answer-window-1-2s] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-h4-fix.md#m1 repo=rw :: w2_sitting_wiring.rs run_held: the chooser reply must post chooser-done before turn 60 (about 1.2 s nominal), a theoretical flake under a stall above 1 s; raise the quit to n >= 150 (3 s) or quit when calls/answer is observed.
- [rw-h4-run-held-runtime] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-h4-fix.md#m2 repo=rw :: Each run_held still runs about 1.2 s nominal because it always waits to turn 60; quit a few turns after the answer is applied (for example when chooser_open is false again).
- [rw-h4-loop-guard-equals-picker-timeout] status=open grade=N kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-h4-fix.md#n1 repo=rw :: The Duration::from_secs(30) guard in the run_held quit condition equals the picker's 30 s timeout; make the loop guard longer (35 s) so the expired flag, not the guard, decides.
- [rw170-step6-omits-extra-mk1-plates] status=open grade=I kind=funds owner=create-6-engrave filed=2026-11-22 src=coordinator/agent-reports/spec-kit-S4.md#i-1 repo=rw :: rw#170 step 6 lists kit tiles only, so mr's mandatory extra mk1 plates (kits.rs read_owning_extras) are not listed and a Creator-only set reaches Done with them unengraved; spec S4 E6-3 item 3 (row c6e_extra_plates_listed) closes it in the S4 build.
- [flake-xvfb-round-restore-window] status=open grade=M kind=test owner=none filed=2026-11-22 src=gh-run:bg002h/refugium-wallet/45026813411 repo=rw :: xvfb_round_restore_window (crates/mr-gui/tests/xvfb.rs) failed in the real windows (Xvfb) job of rw#170 CI run 45026813411 (build/create-6-9, 273b1af9); intermittent, find the race.
- [flake-w2-receive-warns-on-screen] status=open grade=M kind=test owner=none filed=2026-11-22 src=gh-run:bg002h/refugium-wallet/44992035365 repo=rw :: w2_receive_warns_on_screen (crates/mr-gui/tests/w2_receive_warns_screen.rs) failed after 62.5s in linux nextest of run 44992035365 (build/create-6-9), with c69_receive_waits_for_step9 FAIL in 0.1s in the same file in runs 45002105702 and 45018409607; the rw#173/#174 runs did not show it (their red is the regtest job).
- [mrgui-fh-fh11-wording] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m1 :: FH-11 'For more ... Build my own' implies the preset refuge carries over; replace with '<preset title> has one refuge, and a preset cannot take more. For several refuges, build them yourself: choose Build my own at step 1. Nothing of <preset title> carries over: you add every refuge at step 3 and paste every key again at step 4.' and name no button (journey I-4, safety I-3, consistency I-4 wording).
- [mrgui-fh-view-save-line] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m2 :: In view the save line still reads T2 'Autosave is on' (model.rs:952); in view the save line is empty and FH-02 shows once, and a several-item file shows FH-19 '<file name> holds more than one Refugium, so this version does not write it. Save as… puts this one in a file of its own.' with no Edit sentence (consistency I-1, M-4, M-7).
- [mrgui-fh-spec-errata-sle39] status=open grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m3 :: Add note §8 SL-E39 errata (SPEC L233 'while Edit is on', SL-4 view save line, L226/L366 Save shown while Edit is on, SL-9 FH-19, SL-10 plates while Edit is on) and a Word-difference table, same commit as the GREEN (consistency I-2).
- [mrgui-fh-inputs-line-order] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m4 :: Inputs line precedence is undecided; first that applies: LIVE_NOTE, the Mint job line, FH-02, then FH-15 on steps 1-2 and FH-09 per other refuge card; FH-15 reads 'Locked while you edit <target>' filled as FH-04 ('a new refuge' in Adding) (consistency I-5, code I-4 cells 6 and 9).
- [mrgui-fh-picker-opens-step] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m5 :: Say which step opens after an Edit picker choice: 'A refuge row opens step 3; The whole Refugium keeps the current step.' (code I-4 cell 2).
- [mrgui-fh-step4-shared-keys] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m6 :: In Refuge(r) a step 4 key change also changes or clears keys of locked refuges sharing the seat; append to FH-09 'Its keys at step 4 serve every refuge.' and add a step 4 line 'A key here is shared by every refuge that uses its seat.' (journey M-1, safety M-1).
- [mrgui-fh-picker-row-names] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m7 :: Edit picker rows can be blank or duplicate; 'A row whose name is empty or repeats an earlier one reads <band title> refuge <n in plane order>.' (journey M-2).
- [mrgui-fh-done-refusal-close] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m8 :: When Done editing meets T39/T39R/T40 the save line also names Close to drop the change (journey M-3).
- [mrgui-fh-fh17-after-remove] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m9 :: Removing the target sets Adding and shows FH-17 though the holder only deleted; 'FH-17 shows only when Add a refuge started Adding; after a removal the line reads FH-04 Editing a new refuge. alone.' (journey M-4).
- [mrgui-fh-fh04-no-file] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m10 :: Undecided whether FH-04 prefixes the save line with no file open; 'With no file open the save line has no FH-04 prefix.' (journey M-5).
- [mrgui-fh-late-step-numbers] status=open grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m11 :: Note says late steps 6-9; Build my own's are 7-10 (first_late=7, mod.rs:3533); write 'steps 6-9 (7-10 for Build my own)' and R4 names its fixture's entry (journey N-1, code M-2).
- [mrgui-fh-fh14-reason] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m12 :: FH-14 'Add the people at step 2 first.' is wrong when people exist but the step 3 gate fails otherwise; FH-14 = the rail's step 3 reason (people.gate().reason, menu/people.rs:249-267) (code M-3, consistency M-3).
- [mrgui-fh-schema1-save-on-edit] status=open grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m13 :: An opened schema-1 draft is due at Edit and saves with no holder change; add walk divergence 'an old draft saves once right after Edit with no change (default)' (code M-4).
- [mrgui-fh-install-sets-off] status=open grade=M kind=input owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m14 :: Off is set at three open call sites (model.rs:666, 1603, 1735); install with an item sets editing Off, except the first-save/Save as path (model.rs:431) which keeps the mode (safety M-2).
- [mrgui-fh-done-runs-finish] status=open grade=M kind=input owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m15 :: Done editing on a Restore draft just reaching Watching goes Off before begin_finish; Done editing first runs a due begin_finish (safety M-3).
- [mrgui-fh-fh12-dup-text] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m16 :: FH-12 restates the existing cap text and its 'most one Refugium holds' is false under addendum cards; FH-12 = 'A card holds at most 8 refuges.' (consistency M-1).
- [mrgui-fh-fh01-spoken] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m17 :: FH-01 is spoken bare 'Edit' beside path-row Edit buttons against c11; keep visible 'Edit', spoken 'Edit this Refugium' (consistency M-2).
- [mrgui-fh-walk-saved-line] status=open grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m18 :: Walk step 3 expects a 'Saved' line that does not exist; write 'the save line reads Editing Vault. Autosave is on: walk.dat. and the file changes within ~1 s.' (consistency M-5).
- [mrgui-fh-fh17-offers] status=open grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m19 :: FH-17 omits the band offers; FH-17 = 'Press Add a refuge here, or an offer, in the band where it fits. The refuges already here are locked.' (consistency M-6).
- [mrgui-fh-cite-drift] status=open grade=N kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#n1 :: SCHEMA is draft.rs:20 not :19; sl3_several_read_only starts at 3170 not 3190 (code N-1).
- [mrgui-fh-red-compile-only] status=open grade=N kind=test owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#n2 :: R3-R11 are RED only by not compiling; write each against a stub so its assertion fails first (code N-2).
- [mrgui-fh-wording-row-format] status=open grade=N kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#n3 :: FH proposals are not in WORDING_REVIEW row format; use '- **FH-01** (mr-gui header button; source: architect-mrgui-file-handling §2; status: PROPOSED): > Edit' (consistency N-1).
- [mrgui-fh-set-band-cite] status=open grade=N kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#n4 :: Tie the 'no set_band' reasoning (note §1 line 10) to SPEC_w14s2_s4_create.md L233 'The order of refuges' (consistency N-2).
- [rw-walkd-open-in-restore-no-plates] status=open grade=I kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d1 repo=rw :: T30 "Open in Restore" on a minted Create file lands on Restore step 3 with no plate and no line saying what to type; Check stays on with zero plates (check_gate) and shows mr's "export needs the keys: --keys MK1_PLATES or --seeds -".
- [rw-walkd-digest-refusal-wording] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d2 repo=rw :: A well-formed wrong digest is refused at Check, but Watch's reason "correct what its text names" next to the shown plate digest invites copying it instead of checking the kit notes.
- [rw-walkd-restore-empty-entry-steps] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d3 repo=rw :: Restore steps 3 and 4 open with no field (only "Add another"); Watch this Refugium is off with no reason before Check.
- [rw-walkd-dialog-stale-message] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d4 repo=rw :: Save and Open dialogs keep the last refusal after the fields change ("The two passwords differ" with equal passwords; "Wrong password" beside "Name the file.").
- [rw-walkd-failed-open-lock-debris] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d5 repo=rw :: A failed Open leaves an empty <path>.lock beside what was typed, e.g. send.psbt.lock and <folder>.lock in its parent.
- [rw-walkd-list-stale-after-delete] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d6 repo=rw :: After Delete leaves one item the list still says the file holds more than one Refugium and that this version does not write it.
- [rw-walkd-weak-line-empty-and-t48g] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-d.md#w-d7 repo=rw :: The weak-password line shows with empty password fields; after the Mint offer's Not now Create's save line is T1, not T48G.
- [rw-walka2-t30-engraving-recorded] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-1 repo=rw :: T30 says "no engraving is recorded" on reopening a file whose step record holds every Engrave tick (it rightly offers Closing sitting).
- [rw-walka2-activity-coin-list] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-2 repo=rw :: Wallet Activity lists unspent outputs only: a payment or a Move forward leaves no row, change and moved coins read "Received".
- [rw-walka2-tac43-stale-export] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-3 repo=rw :: In a session whose tip passes the export boundary, Move forward stays off with T-AC-43 "beyond what an heir's default recovery scan finds today" (false then); only Return to your work, Check, Watch turns it on.
- [rw-walka2-step9-stale-run-line] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-4 repo=rw :: Create step 9 keeps "holds no transactions" after deposits; after Check its Open your Refugium is off with no reason.
- [rw-walka2-move-step1-wording] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-5 repo=rw :: Move forward step 1: Before side lacks the date estimate; Details says "or on Epoch I's date if that comes first" and "the arrival banner clears" on a date refuge.
- [rw-walke-move-picture-no-date] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e7 repo=rw :: Move forward step 1 never names the date it changes (1,260,000 to 1,312,560) when the wait opens first.
- [rw-walke-no-engraving-recorded] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e3 repo=rw :: Open saved work says "no engraving is recorded" after all Engrave ticks were made, then offers Closing sitting.
- [rw-walke-preset-path-order-warning] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e2 repo=rw :: Minting 3of5-2heirs shows mr's "give path 3 an older()" warning in the to-do list; Guided cannot act on it.
- [rw-walke-more-marker-overlap] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e4 repo=rw :: The grid's more marker overlaps the first cell, needs two presses, and the funded cell scrolls off after each Recheck.
- [rw-walke-own-date-clause] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e8 repo=rw :: Action picture appends "or on <E>'s date if that comes first" when the block it names is that date.
- [rw-walke-card-dots] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e1 repo=rw :: Create step 1's owner-heir and 2of3-heir cards draw bullet dots ~35 px below their lines.
- [rw-walki-node-continue-start] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i1 repo=rw :: Node opened from a manual, glossary or Finding-your-way page offers "Continue to the start screen" and leaves the Refugium's screens (app.rs continue_to sends those origins to Start).
- [rw-walki-crumb-no-focus] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i2 repo=rw :: The refuge crumb returns to the dashboard with no cell focused or revealed when the first cell lies outside the view (T-FW-12, SP-5); "All refuges" does reveal it.
- [rw-walki-node-send-forgets-wallet] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i3 repo=rw :: After Node then "Continue to Send", Send loses its wallet crumb and Back/Escape go to the dashboard (navigate sets send_from_wallet only when the route is Wallet); a build still spends only Origin's coins.
- [rw-walki-finding-way-rail-text] status=open grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i4 repo=rw :: "Finding your way" T-FW-02 and T-FW-06 describe a left rail at 1199 px and below, where SP-3 puts the items in a top bar.
- [rw-walki-message-window-escape] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i5 repo=rw :: The crash message window ignores Escape (Return and Space dismiss) and at 360 px its --software-render flag breaks across lines at the hyphen.
- [rw-walki-send-esc-keeps-typed] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i6 repo=rw :: Escape on Send drops the build but keeps Pay to, Amount and Fee rate typed, where SP-5 says both go (fix the screen or amend SP-5).
- [rw-walki-keyboard-focus-details] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i7 repo=rw :: Six dashboard Tab stops are focusable texts with no accessible label; focus is lost after Escape closes the Send save dialog; Start has no focus until a first Tab.
- [rw-walki-launcher-sigterm-child] status=open grade=N kind=tooling owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i8 repo=rw :: A launcher stopped by SIGTERM leaves its --internal-message-child process running (ppid 1).
- [rw-plain-wait-strict] status=open grade=M kind=input owner=none filed=2026-11-22 src=coordinator/agent-reports/review-walk-plainwords-1122.md#m1 repo=rw :: plain.rs lock_words accepts any well-formed "(a to b unit)" after a wait (also after seconds, "1 blocks", "26,280 block") and a block count of 0 or above 65,535 (debug panic, release wrap at plain.rs:99); read only mr's exact blocks_wait_text(n) with n in 1..=65,535 (fix text in the report).
- [rw-plain-row-part-none] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-walk-plainwords-1122.md#outside repo=rw :: mr export labels of members (e, s>0) carry "; row: keep keep" or "; row: keep open (open: not for receiving)", so plain_conditions gives None and plain_lines drops the W3e plain line for the whole row; decide whether the row part is skipped or shown.
- [rw-plain-seconds-commas] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-walk-plainwords-1122.md#outside repo=rw :: a seconds wait under a day loses mr's thousands separator in the plain line (mr "86,016 seconds" -> "86016 seconds after each deposit"; after_deposit prints n unformatted).
- [rw-plain-range-bounds-unchecked] status=open grade=M kind=input owner=none filed=2026-11-23 src=coordinator/agent-reports/review-walk-plainwords-1122-s2.md#m1 repo=rw :: lock_words checks the range numbers only as whole numbers, not that a<=b or that they match blocks_wait_text(n); the later line recomputes the text so no wrong card results, and neither behaviour is pinned by a test.
- [rw-plain-read-label-test-weak] status=open grade=N kind=test owner=none filed=2026-11-23 src=coordinator/agent-reports/review-walk-plainwords-1122-s2.md#n1 repo=rw :: wf2_read_label_takes_mr_day_range asserts only is_some(), so it cannot tell a wrong parse from a right one; compare the parsed wait if the type allows.
- [rw-mrgui-card-check-row] status=closed@e76999a7 grade=I kind=funds owner=none filed=2026-11-23 src=mnemonic-refugium:design/FIX_seat_swap_verify_step.md repo=refugium-wallet :: mr-gui create step 7 Part 2 gains mr's card-check row (errata E101) once rw pins mr-codec at the seat-swap-verify build; mr-gui shows mr's role table (the lines from "role table (" up to the "from now on, in the stored numbering" line, verbatim) beside that row, since the row's first-create check reads it and step 5 shows only the lines from the first "kit " line on, and the closing sitting either runs the row's re-mint check (`mr verify MR1_CARD --network <net> --digest KIT_DIGEST`, KIT_DIGEST typed from the kit sheet) or says it runs on the offline computer; re-bless the closing-row tests that list rows.
- [rw-exit-codes-7k-erratum] status=open grade=M kind=docs owner=none filed=2026-11-26 src=mnemonic-engrave:design/agent-reports/exit-codes-2026-11-26/final-review-rw.md#m1 repo=rw :: The exit-code spec's §7k says `sitting_spawn.rs` shows the decoded names of `mr-sitting`'s status; mr-gui shows the bare number, since the status it reads is `x-terminal-emulator`'s (UI spec [EXIT-1]). The erratum to §7k is owed to the exit-code spec thread (mnemonic-engrave design/SPEC_constellation_exit_codes.md).
- [rw-exit-codes-merge-gate] status=open grade=I kind=build owner=none filed=2026-11-26 src=mnemonic-engrave:design/agent-reports/exit-codes-2026-11-26/final-review-rw.md#m1 repo=rw :: Merge gate: the exit-code branch pins mr-codec at 9131377b on mnemonic-refugium's claude/project-thread-o57s2k, not master. Do not offer it for merge until that branch (or 9131377b's successor) is on mr master; then re-pin Cargo.toml and Cargo.lock to the master merge commit, check the miniscript [patch.crates-io] against mr's, and rerun the gate.
- [rw-exit-codes-gui-manual] status=open grade=M kind=docs owner=none filed=2026-11-26 src=mnemonic-engrave:design/agent-reports/exit-codes-2026-11-26/final-review-rw.md#m1 repo=rw :: The GUI manual (toolkit docs/manual-gui) owes the exit-code lines in lockstep: mr-gui exits 0, 64 (bad command line), 32 (cannot start, or cannot write its output) and 101 (a crash); `-h`/`--help` prints the usage and the legend; mr's panel states (refusal 1 to 63, usage 64, the new internal state for 101).
- [rw-exit-codes-internal-text-ratify] status=open grade=M kind=docs owner=brian filed=2026-11-26 src=mnemonic-engrave:design/agent-reports/exit-codes-2026-11-26/final-review-rw.md#m1 repo=rw :: Brian to ratify the new internal-state text (`mr_panel::INTERNAL_TEXT`, "mr stopped on an internal error. This is a bug in mr, not in what you gave it; nothing was saved."), an amendment of the D24 class recorded in UI spec [EXIT-1].
- [rw-exit-codes-close-mr-followup] status=open grade=M kind=docs owner=none filed=2026-11-26 src=mnemonic-engrave:design/agent-reports/exit-codes-2026-11-26/final-review-rw.md#m1 repo=rw :: Close mnemonic-refugium's FOLLOWUP mr-exit-codes-refugium-wallet against this branch's commits once it merges (companion; mr's line names the merge commit).
- [rw-mrgui-help-args-order] status=open grade=N kind=input owner=none filed=2026-11-26 src=mnemonic-engrave:design/agent-reports/exit-codes-2026-11-26/final-review-rw.md#n2 repo=rw :: args.rs:88-90 returns at once on `--help`, `--version` and `--check-libs`, so `mr-gui --help --bogus` and `mr-gui --version extra` exit 0 while `mr-gui --bogus --help` exits 64; the exit-code spec's R2 puts the usage check first. Predates the exit-code work.
- [rw-card-check-root-real-run] status=open grade=N kind=test owner=none filed=2026-11-26 src=design/agent-reports/exit-codes-card-check-rereview-2026-11-26.md#n1 repo=rw :: The `--root` form of mr's card check (no re-mint command, so no T-CE-53) is pinned only from mr-codec's constants (c69_card_check_row's root leg). No test runs a real root-mode Mint (a `--root-record` grown-root run, run.rs request) through the card-check row: w2_hot_mint_real is not one (its card check prints the re-mint form, measured). Add a row on that path.
- [rw-card-check-before-engraving] status=closed@46509782 grade=I kind=funds owner=brian filed=2026-11-26 ruled=2026-11-27 (Brian chose "Before engraving (step 5)") src=design/agent-reports/exit-codes-card-check-rereview-2026-11-26.md#i1 repo=rw :: mr's card-check line (errata E101) says "before engraving … if that check fails, engrave nothing", and the closing step opens only after every plate is ticked engraved. Built as the recommended option (SPEC_create_6_9 C9-3 item 7): step 5 shows mr's line and role table with a tick that opens Engrave; the closing step's row stays as the repeat. Brian to rule between it and the closing-step-only form; the build keeps it in its own commit so it can be dropped. Companion: mnemonic-refugium design/FIX_seat_swap_verify_step.md §10 should say the GUI shows the card check before engraving, not only in the closing sitting (mr FOLLOWUPS line owed; not filed from this repo).
- [rw-card-check-step5-nits] status=open grade=M kind=ux owner=brian filed=2026-11-26 src=design/agent-reports/exit-codes-card-check-rereview-2-2026-11-26.md#m2 refs=rw-card-check-before-engraving repo=rw :: Kept as specified, recorded here with the before-engraving option: (M2) a step record without "card_checked" reads as checked on an "engraved" or a "seeds" tick, so an older record with seed-plate ticks only lets the card plates be engraved without the check shown first (the closing step repeats it; narrow to "engraved" only if Brian prefers); (N1) while Save has a reason the step 5 bar shows it in place of T-CE-56 though Save does not gate Continue; (N3) no Build my own test of the disabled "Continue to Engrave" with T-CE-56 (preset step 5 covers the same branch); (N4) with no card, the reopen preview reads "card_checked" only, while Continue also passes a card whose output holds no card-check line, unreachable at mr-codec 9131377b, which prints the line on every create.
- [secfix-rw-sldlg-zxcvbn-copies] status=open grade=I kind=secret owner=sec-rw-mrgui-zero-free filed=2026-11-22 src=design/FIX_sec-rw-sl-dialog-pw.md#0 refs=saveload-secret-hardening :: SL-13's zxcvbn check (model.rs weak_password) frees 144 heap blocks still holding the typed save password per call, run on every edit of Password via mr-gui's probe; closed by FIX sec-rw-mrgui-zero-free (architect-sec-dialogpw-guiresidual Q1).
- [secfix-rw-sldlg-model-draft-churn] status=open grade=M kind=secret owner=sec-rw-mrgui-zero-free filed=2026-11-22 src=design/FIX_sec-rw-sl-dialog-pw.md#0 refs=saveload-secret-hardening :: CreateModel::to_draft (4 blocks per call), SaveSession due checks (3) and an open (37, serde_json and items.rs) free unwiped copies of decrypted draft text; the save layer's kept copies are wiped by FIX_sec-rw-sl-dialog-pw (freed copies close with sec-rw-mrgui-zero-free; live copies are A5b).
- [rw186-save-finish-ok-zeroize-untested] status=open grade=M kind=test owner=none filed=2026-11-23 src=coordinator/agent-reports/review-build-rw186.md#m1 repo=rw :: success-path password/again zeroize() in SaveDialog::finish (model.rs:433-434) has no row (a clear() plant passes all nine rows); add a kept-dialog block_is_zero row.
- [rw186-save-uncovered-regrowth-areas] status=open grade=M kind=test owner=none filed=2026-11-23 src=coordinator/agent-reports/review-build-rw186.md#m2 repo=rw :: setup_work stamp, card_part and First::Setup/Item regrowth is uncovered by rows (declared in FIX section 6; types only).
- [rw186-save-test-unsafe-spare-capacity] status=open grade=N kind=test owner=none filed=2026-11-23 src=coordinator/agent-reports/review-build-rw186.md#n1 repo=rw :: the new tests use unsafe as_mut_vec/assume_init to read spare capacity (sound only because the allocator is zeroing and the field was written); documented in the SAFETY comment, no action unless the allocator assumption changes.
- [rw-canvas-s10-receive-card-residual] status=open grade=M kind=ux owner=wave-2-gui filed=2026-11-24 src=C/agent-reports/build-canvas-fix-A-s10.md#proposed-lines refs=rw173 repo=rw :: Canvas S-10 residual after rw#173: the Receive card is 4-40 px short (mr's panel below the card) at 1200, 1230, 1320 and 1590 px wide; suspected rounding of measured vs final text width (sweep /scratch/cache/fix-canvas-A-s10-logs/green11.log). Filed late 2026-11-24 (dropped 11-22).
- [rw127-wd-s1-m1] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw127-s1.md#M1 :: Send From items: two members of one refuge and epoch both holding confirmed funds give two From items with the same EVERYTHING_LABEL title (send/texts.rs:19, send/mod.rs:286-293); machine line for the old block at "## rw127-wd-s1-m1" (2026-11-24: Brian ruled LABEL naming the member on the From item, not one item per title).
- [rw189-s1-m1-replace-epochs-stale-confs] status=open grade=M kind=ux owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md refs=grid-review-s1-m2 repo=rw :: crates/refugium-view/src/balance/mod.rs:645-671 replace_epochs moves blocks to a Continue's tip but keeps the read's coin confirmations, so after any move-in Continue the notice and step 1 draw hv/hy/hm later than real by the blocks since Recheck (the block choice errs conservative); store each coin's confirm height, or re-read.
- [rw189-s1-m2-begin-continue-recheck] status=open grade=M kind=input owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/src/action/mod.rs begin_continue_move_in does not re-check VM-5 orders 5 and 6 (taproot, no any-time part); only the GUI button's enabled stops a tr( variant's move-in (F12); call variants::button there and refuse when off.
- [rw189-s1-m3-regtest-thin] status=open grade=M kind=test owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/tests/regtest_variants.rs vm_regtest_move_in funds one variant coin only (no Main-wallet coins, no change-chain coin, no unconfirmed coin) and accepts whatever block; extend it with the reviewer probe's setup and exact-sat checks so F3/F4 run on real Core in CI.
- [rw189-s1-m4-dev11-past-block-wording] status=open grade=M kind=docs owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/src/variants.rs:595-612 Deviation 11's no-DAYS form "at <block>" is reached only when h is at or below the tip (days_to_date none, label.rs:361-367): true, but it names a past block without saying the heirs can spend at once; add a WORDING_REVIEW row for it.
- [rw189-s1-m5-view-move-in-ack-gate] status=open grade=M kind=input owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/src/action/mod.rs view_move_in gates Continue on the drawn block, not on ack != AckKind::None; move_block returning none for a non-None kind (unreachable by today's arms) would leave Continue on (fail-open); gate on the ack kind.
- [rw189-s1-n1-spec-vm5-order3] status=open grade=N kind=docs owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: design/SPEC_variants_move_in.md:139 VM-5 order 3's parenthetical is wrong (kind_of gives Open for o(k) refused; block_text then answers the open block); the build follows the table (Deviation 2 is right); erratum.
- [rw189-s1-n2-setchanged-keeps-tick] status=open grade=N kind=ux owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/src/action/mod.rs Outcome::SetChanged keeps the typed sentence and tick (only Sooner{all} <-> Sooner{some} can carry, same tick text); clear them as Changed does for symmetry.
- [rw189-s1-n3-details-date-twice] status=open grade=N kind=ux owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/src/action/picture.rs:476-481 for a date wallet the Details value reads "block 1,260,000 - about Aug 2049, or on Origin's date if that comes first" (the date named twice; inherited from the built Move form).
- [rw189-s1-n4-slot-unwrap-or-1] status=open grade=N kind=input owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/mr-gui/src/balance_round.rs u64::try_from(slot).unwrap_or(1) would open Variant 1 for a bad slot; prefer ignoring the press.
- [rw189-s2-m1-regtest-ci-evidence] status=owed-to-build grade=M kind=test owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s2.md repo=rw :: the regtest row vm_regtest_move_in is #[ignore] and only scripts/regtest.sh runs it; confirm the CI regtest lane runs it (scripts/regtest.sh EXPECT_310100=25 includes it).
- [rw189-s2-n1-no-notice-window-row] status=open grade=N kind=test owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s2.md repo=rw :: vm_gui_* has no window test for the notice being absent without coins (VM-4 no-coin case); add a window row.
- [rw189-fixture-row-slot0] status=open grade=N kind=test owner=s8-followup filed=2026-11-24 src=design/agent-reports/rereview-rw189-fold-1124.md :: variants_support variant_descs/variant_label write `row: keep keep` for any slot; guard it to s >= 1 as the comment says.
- [rw189-merge-m1-movein-date-clause-unpinned] status=open grade=M kind=test owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-merge-resolution-1124.md#m1 repo=rw :: the MoveIn Details date-clause text (picture.rs:546-548, the row built at 537-557) is unpinned; add a unit test next to walke_we7_move_names_the_date (L798) with ActionKind::MoveIn{slot} and a calendar-date wait target asserting the "Their new wait ends" value ends with the comma, newline and "or on <D> if that comes first", and cover the height-date-equals-h case (no clause).
- [rw189-merge-n1-t-vm-19a-wording] status=open grade=N kind=docs owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-merge-resolution-1124.md#n1 repo=rw :: variants.rs:647 (T-VM-19a lead, untouched, settled) still says "or until {e_title}'s date if that comes first" while the MoveIn Details row now names the calendar date or block; observation only, it is the spec's own wording.
- [rw195-b1-m1] status=open grade=M kind=test owner=none filed=2026-11-24 src=C/agent-reports/review-rw195-b1-1124.md repo=rw :: scripts/check-unwrap-deny.sh:185-187 has no clippy plant for mr-gui-ui (build.rs) or mr-gui/src/ui.rs; add `plant crates/mr-gui-ui/build.rs mr-gui-ui` (needs --lib clippy).
- [rw195-b1-n1] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/review-rw195-b1-1124.md repo=rw :: deny.toml:35-36 comment says slint-build is a build-dependency of mr-gui; now mr-gui-ui.
- [rw195-b1-n2] status=open grade=N kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-rw195-b1-1124.md repo=rw :: crates/mr-gui/Cargo.toml double blank line left after removing [build-dependencies] (line ~83-85).
- [rw195-b1-n3] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/review-rw195-b1-1124.md repo=rw :: scripts/check-unwrap-deny.sh:8 header comment line runs past 100 columns.
- [rw195-fold-n1-unwrap-deny-comment] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/rereview-rw195-fold-1124.md repo=rw :: scripts/check-unwrap-deny.sh:190 comment names the pre-I-1 clippy command; reword to the two lines (--all-targets plus a separate -p mr-gui-ui --lib line).
- [rw196-win-first-run-check] status=open grade=M kind=test owner=none filed=2026-11-24 src=review-rw196-ci-speedup-1124 repo=rw :: first Windows run after rw#196: confirm the leftover-compiler step logs "checked ... process(es)" for RUSTUP_HOME and CARGO_HOME (set in each runner's env) and that a grid_behaviour retry shows FLAKY.
- [rw196-prereq-comment-per-runner] status=open grade=N kind=docs owner=none filed=2026-11-24 src=review-rw196-ci-speedup-1124 repo=rw :: ci.yml:54-58 prerequisites comment should say RUSTUP_HOME and CARGO_HOME are per runner too.
- [rw196-n1-ci-comment-long] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/review-rw196-ci-speedup-1124.md repo=rw :: ci.yml:56 comment line over-long after the step rename.
- [rw196-n2-stale-job-name] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/review-rw196-ci-speedup-1124.md repo=rw :: design/PLAN_variants_move_in.md:78 and scripts/test-ci-fail.sh:98,102 still name the old `linux (nextest, clippy, clippy windows-gnu, fmt)` job; fixtures only, harmless.
- [rw198-m1-live-preview-marker-unpinned] status=open grade=M kind=test owner=none filed=2026-11-24 src=C/agent-reports/review-rw197-198-slint-speed-1124.md repo=rw :: crates/mr-gui/src/save_load.rs:546-552 the two tests pin with_live_preview_marker only; removing the call site or the MR_GUI_LIVE_PREVIEW signal in crates/mr-gui/build.rs:17-22 passes everything; say so in the script header or test doc, or grep the built title in the script.
- [rw198-m2-live-preview-crates-unlocked] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-rw197-198-slint-speed-1124.md repo=rw :: scripts/dev-live-preview.sh:17 cargo run --locked with --features slint/live-preview does not pin notify, slint-interpreter, i-slint-live-preview (absent from Cargo.lock); dev-only, say so in the script header or add them to the lock deliberately.
- [rw197-m3-monkey-700ms-cap-windows] status=open grade=M kind=perf owner=none filed=2026-11-24 src=C/agent-reports/review-rw197-198-slint-speed-1124.md repo=rw :: monkey_default_run has no margin statement; the 700 ms hang-test caps (monkey.rs:1821, 1836) could trip on slower runners with an unoptimised UI; look at the windows job time at the batch tip.
- [rw198-n1-guard-release-wording] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/review-rw197-198-slint-speed-1124.md repo=rw :: the guard message says "Unset SLINT_LIVE_PREVIEW" but with --release passed through scripts/dev-live-preview.sh the script sets it itself; reword to "Do not pass --release to scripts/dev-live-preview.sh, and unset SLINT_LIVE_PREVIEW in other builds."
- [rw199-n1-land-header-repo-scope] status=open grade=N kind=docs owner=none filed=2026-11-24 src=C/agent-reports/review-ci-nightly-windows-1124.md repo=rw :: land.conf header (:19-21) says `-` or `none`; fine, but the land.sh header says "rw 2026-11-24" while the code accepts any repo; harmless.
- [rw184-fold-m1] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/review-rw184-fold-1124.md repo=rw :: crates/mr-gui/src/child.rs:209: no test fails when `help::launch(&app)` is deleted; add an xvfb row with REFUGIUM_TEST_HOOK=intro-auto.
- [rw184-fold-m2] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/review-rw184-fold-1124.md repo=rw :: crates/mr-gui/tests/motion.rs: step-number wording (4 vs 5) and unwrapped doc line.
- [rw184-fold-n1] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/review-rw184-fold-1124.md repo=rw :: crates/mr-gui/tests/motion.rs: near_end[5] duplicates [4]; no mid-flight check of index 5.
- [rw184-fold-n2] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/review-rw184-fold-1124.md repo=rw :: crates/mr-gui/src/help.rs: start_opened doc lost its summary line.
- [rw-wizard-rails-no-node-mark] status=open grade=I kind=ux owner=canvas-c2 filed=2026-11-24 src=coordinator/agent-reports/canvas-cmp-1124/refute.md repo=rw :: #194 removed the Footer from Route.create-setup and Route.restore; their step rails have no RailNodeMark, so no Create/Restore screen shows the node state (shell.slint diff @@ -481 / -508; board D7).
- [rw-create-step5-not-done] status=open grade=I kind=ux owner=canvas-fix filed=2026-11-24 src=coordinator/agent-reports/canvas-cmp-1124/refute.md repo=rw :: Preset rail_status has no arm for step 5, so "Plate plan" is never done, also beside "Every step is done." (create/mod.rs:3714-3721; architect Q21).
- [rw-confirm-open-ring-centre] status=open grade=I kind=ux owner=canvas-fix filed=2026-11-24 src=coordinator/agent-reports/canvas-cmp-1124/refute.md repo=rw :: The confirm's open ring prints "0 of 12 months left" on a grey track (picture.rs ring(0, of, None, true)); Q12 no centre text without an arc, Q15 empty amber ring.
- [rw-rail-places-stretch] status=open grade=M kind=ux owner=canvas-fix filed=2026-11-24 src=coordinator/agent-reports/canvas-cmp-1124/cmp-G1.md repo=rw :: Rail places stretch to the window height since alignment start was removed (9d4123a4); RailItem lacks vertical-stretch 0 (rail.slint:18-24).
- [rw-wallet-empty-pill-amber] status=open grade=M kind=ux owner=canvas-fix filed=2026-11-24 src=coordinator/agent-reports/canvas-cmp-1124/refute.md repo=rw :: Wallet StatePill draws Empty in the amber outline (wallet.slint:99-118); grid draws it grey (grid.slint:428-462).
- [rw-wallet-date-open-lanes] status=open grade=I kind=test owner=canvas-fix filed=2026-11-24 src=coordinator/agent-reports/canvas-cmp-1124/refute.md repo=rw :: Suspected: a wait epoch opened by a separate calendar-date part prints h + N (a future block) in lanes/Activity under "can spend now" (label.rs:427-434 drops the reached date part); RED test owed.
- [alpha-ci-m1-concurrency-group-text] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/review-alpha-ci-1124.md#m1 repo=rw :: Concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }} in rw (ci- prefix and a dead pull_request.number ||), also mr, tk, md, ms, mk, mt, me, gui, seedhammer (many use github.run_id, so they never cancel on a re-push); harmless, folds into I2 for rw/mr.
- [rw-resolve1121-shared-target-dir] status=wontfix@stale-recon-1124 grade=N kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw-resolve-1121.md#n3 repo=rw :: A reviewer's target dir name rv1121-target was also used by another agent's worktree, causing a cargo lock wait; process only. (2026-11-24: process-only reviewer note about a cargo target dir name; no code)
- [rw159-r5-line-filtered-run] status=wontfix@stale-recon-1124 grade=N kind=docs owner=none filed=2026-11-20 src=coordinator/agent-reports/review-rw159-classb-s2.md#n1 repo=rw :: The build report's R5 line says "1 passed" (a filtered run), not the script's 21/21; say which. (2026-11-24: text lives in a past build report; no code at head)
- [rw-wa1-act-uses-count] status=wontfix@stale-recon-1124 grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-1 repo=rw :: W-A1 ruling says Act.later_member has 2 uses; it has 3 (screens_plan.rs:1508,1523,1653). (2026-11-24: later_member symbol is gone from crates at origin/main 3965e5f7)
- [mrgui-fh-fh11-wording] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m1 :: FH-11 'For more ... Build my own' implies the preset refuge carries over; replace with '<preset title> has one refuge, and a preset cannot take more. For several refuges, build them yourself: choose Build my own at step 1. Nothing of <preset title> carries over: you add every refuge at step 3 and paste every key again at step 4.' and name no button (journey I-4, safety I-3, consistency I-4 wording). (2026-11-24: first-draft FH numbering replaced; FH_11 is now 'Name the new refuge', FH_26 is the preset-cannot-add reason (texts.rs))
- [mrgui-fh-view-save-line] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m2 :: In view the save line still reads T2 'Autosave is on' (model.rs:952); in view the save line is empty and FH-02 shows once, and a several-item file shows FH-19 '<file name> holds more than one Refugium, so this version does not write it. Save as… puts this one in a file of its own.' with no Edit sentence (consistency I-1, M-4, M-7). (2026-11-24: view-first model gone; overview.rs Focus enum has no view mode)
- [mrgui-fh-spec-errata-sle39] status=wontfix@stale-recon-1124 grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m3 :: Add note §8 SL-E39 errata (SPEC L233 'while Edit is on', SL-4 view save line, L226/L366 Save shown while Edit is on, SL-9 FH-19, SL-10 plates while Edit is on) and a Word-difference table, same commit as the GREEN (consistency I-2). (2026-11-24: no 'Edit is on' wording left in design/ or crates)
- [mrgui-fh-inputs-line-order] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m4 :: Inputs line precedence is undecided; first that applies: LIVE_NOTE, the Mint job line, FH-02, then FH-15 on steps 1-2 and FH-09 per other refuge card; FH-15 reads 'Locked while you edit <target>' filled as FH-04 ('a new refuge' in Adding) (consistency I-5, code I-4 cells 6 and 9). (2026-11-24: first-draft FH-15/FH-09 numbering replaced by step_access)
- [mrgui-fh-picker-opens-step] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m5 :: Say which step opens after an Edit picker choice: 'A refuge row opens step 3; The whole Refugium keeps the current step.' (code I-4 cell 2). (2026-11-24: no Edit picker at head; per-row Edit actions)
- [mrgui-fh-picker-row-names] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m7 :: Edit picker rows can be blank or duplicate; 'A row whose name is empty or repeats an earlier one reads <band title> refuge <n in plane order>.' (journey M-2). (2026-11-24: picker gone; overview per-refuge rows)
- [mrgui-fh-fh17-after-remove] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m9 :: Removing the target sets Adding and shows FH-17 though the holder only deleted; 'FH-17 shows only when Add a refuge started Adding; after a removal the line reads FH-04 Editing a new refuge. alone.' (journey M-4). (2026-11-24: FH_17 is now the delete question; model replaced)
- [mrgui-fh-fh04-no-file] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m10 :: Undecided whether FH-04 prefixes the save line with no file open; 'With no file open the save line has no FH-04 prefix.' (journey M-5). (2026-11-24: FH_04 is now just 'Edit'; the save-line prefix is gone)
- [mrgui-fh-late-step-numbers] status=wontfix@stale-recon-1124 grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m11 :: Note says late steps 6-9; Build my own's are 7-10 (first_late=7, mod.rs:3533); write 'steps 6-9 (7-10 for Build my own)' and R4 names its fixture's entry (journey N-1, code M-2). (2026-11-24: number correction in a folded architect note; nothing in code)
- [mrgui-fh-fh14-reason] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m12 :: FH-14 'Add the people at step 2 first.' is wrong when people exist but the step 3 gate fails otherwise; FH-14 = the rail's step 3 reason (people.gate().reason, menu/people.rs:249-267) (code M-3, consistency M-3). (2026-11-24: FH_14 is now 'Where does <name> sit?'; old text obsolete)
- [mrgui-fh-install-sets-off] status=wontfix@stale-recon-1124 grade=M kind=input owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m14 :: Off is set at three open call sites (model.rs:666, 1603, 1735); install with an item sets editing Off, except the first-save/Save as path (model.rs:431) which keeps the mode (safety M-2). (2026-11-24: editing-Off flag replaced by Focus)
- [mrgui-fh-done-runs-finish] status=wontfix@stale-recon-1124 grade=M kind=input owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m15 :: Done editing on a Restore draft just reaching Watching goes Off before begin_finish; Done editing first runs a due begin_finish (safety M-3). (2026-11-24: Done/Edit-on mode replaced by the focus model)
- [mrgui-fh-fh12-dup-text] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m16 :: FH-12 restates the existing cap text and its 'most one Refugium holds' is false under addendum cards; FH-12 = 'A card holds at most 8 refuges.' (consistency M-1). (2026-11-24: FH_12 is now 'Start <name> from'; cap text is CAP_REASON)
- [mrgui-fh-fh01-spoken] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m17 :: FH-01 is spoken bare 'Edit' beside path-row Edit buttons against c11; keep visible 'Edit', spoken 'Edit this Refugium' (consistency M-2). (2026-11-24: FH_01 is now the title, not the Edit button)
- [mrgui-fh-walk-saved-line] status=wontfix@stale-recon-1124 grade=M kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m18 :: Walk step 3 expects a 'Saved' line that does not exist; write 'the save line reads Editing Vault. Autosave is on: walk.dat. and the file changes within ~1 s.' (consistency M-5). (2026-11-24: FH_SAVED 'Saved' exists at texts.rs:256)
- [mrgui-fh-fh17-offers] status=wontfix@stale-recon-1124 grade=M kind=ux owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#m19 :: FH-17 omits the band offers; FH-17 = 'Press Add a refuge here, or an offer, in the band where it fits. The refuges already here are locked.' (consistency M-6). (2026-11-24: FH_17 is a different text; the Adding-lock text is gone)
- [mrgui-fh-cite-drift] status=wontfix@stale-recon-1124 grade=N kind=docs owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#n1 :: SCHEMA is draft.rs:20 not :19; sl3_several_read_only starts at 3170 not 3190 (code N-1). (2026-11-24: line-number correction in a folded architect note)
- [mrgui-fh-red-compile-only] status=wontfix@stale-recon-1124 grade=N kind=test owner=mrgui-file-handling-build filed=2026-11-22 src=agent-reports/review-mrgui-fh-uc.md#n2 :: R3-R11 are RED only by not compiling; write each against a stub so its assertion fails first (code N-2). (2026-11-24: RED-phase note for a build that has landed (c3ad0eb0))
- [rw143-s1-n1-g1-doc-heights] status=closed@c70e169 grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw143-classb-s1.md#n1 repo=rw :: regtest_screens.rs:349-353 the doc says the heights match Core; say the spend uses the card's own lock values so the screen's height is checked in both directions (folded as I3 in c70e169; check the doc reads so). (2026-11-24: regtest_screens.rs doc now says a screen height is checked in both directions)
- [grid-s2-m1] status=closed@efcd754f grade=M kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#m1 repo=rw :: tag_of (grid.rs:606-607) duplicates Cell::due and Cell::soon (grid.rs:188-195); use one shared predicate to prevent the I2 drift. (2026-11-24: Cell::due/soon and tag_of share is_due/is_soon in dashboard/grid.rs)
- [rw-wa1-test-table-rows] status=closed@061dfd05 grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#m-3 repo=rw :: W-A1 FIX leaves the spec test-table rows for the 4 new tests to the builder; give them verbatim. (2026-11-24: SPEC_screens_plan.md:508-514 lists the W-A1 test rows)
- [rw170-step6-omits-extra-mk1-plates] status=closed@3a490239 grade=I kind=funds owner=create-6-engrave filed=2026-11-22 src=coordinator/agent-reports/spec-kit-S4.md#i-1 repo=rw :: rw#170 step 6 lists kit tiles only, so mr's mandatory extra mk1 plates (kits.rs read_owning_extras) are not listed and a Creator-only set reaches Done with them unengraved; spec S4 E6-3 item 3 (row c6e_extra_plates_listed) closes it in the S4 build. (2026-11-24: step 6 lists extra mk1 plates; test c6e_extra_plates_listed)
- [rw-walka2-activity-coin-list] status=closed@af560883 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-2 repo=rw :: Wallet Activity lists unspent outputs only: a payment or a Move forward leaves no row, change and moved coins read "Received". (2026-11-24: Activity card worded as coins)
- [rw-walka2-tac43-stale-export] status=closed@06323e53 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-3 repo=rw :: In a session whose tip passes the export boundary, Move forward stays off with T-AC-43 "beyond what an heir's default recovery scan finds today" (false then); only Return to your work, Check, Watch turns it on. (2026-11-24: T-AC-44 shown when the export lacks the target)
- [rw-walka2-step9-stale-run-line] status=closed@bc6bf20f grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-4 repo=rw :: Create step 9 keeps "holds no transactions" after deposits; after Check its Open your Refugium is off with no reason. (2026-11-24: W-A2-4 dated Watching line and Create-off reason)
- [rw-walka2-move-step1-wording] status=closed@f2973a33 grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-a2.md#w-a2-5 repo=rw :: Move forward step 1: Before side lacks the date estimate; Details says "or on Epoch I's date if that comes first" and "the arrival banner clears" on a date refuge. (2026-11-24: test walka2_5_move_date_forms at picture.rs:825)
- [rw-walke-move-picture-no-date] status=closed@f2973a33 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e7 repo=rw :: Move forward step 1 never names the date it changes (1,260,000 to 1,312,560) when the wait opens first. (2026-11-24: test walke_we7_move_names_the_date at picture.rs:798)
- [rw-walke-more-marker-overlap] status=closed@9c55c0e6 grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e4 repo=rw :: The grid's more marker overlaps the first cell, needs two presses, and the funded cell scrolls off after each Recheck. (2026-11-24: grid.slint reserves 104 px for the more marker)
- [rw-walke-own-date-clause] status=closed@f2973a33 grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e8 repo=rw :: Action picture appends "or on <E>'s date if that comes first" when the block it names is that date. (2026-11-24: test walke_we8_no_clause_when_shown_is_the_date at picture.rs:778)
- [rw-walke-card-dots] status=closed@bc6bf20f grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e1 repo=rw :: Create step 1's owner-heir and 2of3-heir cards draw bullet dots ~35 px below their lines. (2026-11-24: create.slint W-E1 change)
- [rw-walki-node-continue-start] status=closed@30ff680d grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i1 repo=rw :: Node opened from a manual, glossary or Finding-your-way page offers "Continue to the start screen" and leaves the Refugium's screens (app.rs continue_to sends those origins to Start). (2026-11-24: app.rs:177-196 continue_to keeps node pages)
- [rw-walki-node-send-forgets-wallet] status=closed@30ff680d grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i3 repo=rw :: After Node then "Continue to Send", Send loses its wallet crumb and Back/Escape go to the dashboard (navigate sets send_from_wallet only when the route is Wallet); a build still spends only Origin's coins. (2026-11-24: app.rs:131-133 send_via_node keeps send_from_wallet)
- [rw-walki-finding-way-rail-text] status=closed@30ff680d grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i4 repo=rw :: "Finding your way" T-FW-02 and T-FW-06 describe a left rail at 1199 px and below, where SP-3 puts the items in a top bar. (2026-11-24: texts.rs:136 FW_LEAD names the rail position)
- [rw-walki-message-window-escape] status=closed@30ff680d grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i5 repo=rw :: The crash message window ignores Escape (Return and Space dismiss) and at 360 px its --software-render flag breaks across lines at the hyphen. (2026-11-24: message.slint Escape dismisses)
- [rw-walki-send-esc-keeps-typed] status=closed@30ff680d grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i6 repo=rw :: Escape on Send drops the build but keeps Pay to, Amount and Fee rate typed, where SP-5 says both go (fix the screen or amend SP-5). (2026-11-24: shell.rs leaving Send drops typed; tests at screens_plan.rs:4374)
- [rw-walki-launcher-sigterm-child] status=closed@30ff680d grade=N kind=tooling owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-i.md#w-i8 repo=rw :: A launcher stopped by SIGTERM leaves its --internal-message-child process running (ppid 1). (2026-11-24: message_child.rs:25 prctl PDEATHSIG; test message_pdeathsig.rs)
- [rw189-s1-n3-details-date-twice] status=closed@9cba3d6f grade=N kind=ux owner=s8-followup filed=2026-11-24 src=C/agent-reports/review-rw189-s1.md repo=rw :: crates/refugium-view/src/action/picture.rs:476-481 for a date wallet the Details value reads "block 1,260,000 - about Aug 2049, or on Origin's date if that comes first" (the date named twice; inherited from the built Move form). (2026-11-24: picture.rs:138-150 date_clause rewrite; 'about Aug' text gone)
- [rw184-fold-n2] status=closed@73e83751 grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/review-rw184-fold-1124.md repo=rw :: crates/mr-gui/src/help.rs: start_opened doc lost its summary line. (2026-11-24: help.rs start_opened has a doc summary)
- [rw160-dropped-answer-silent] status=wontfix@architect-followups-decisions-1124 grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/rereview-rw160-fold1.md#m3 repo=rw :: A chooser answer dropped by the generation filter gives no message (a holder who picked a folder then clicked a step bar sees nothing happen); a wording call, not decided. (2026-11-24: accepted: the drop follows the holder's own navigation, writes nothing and restores the buttons (sitting.rs:283-285))
- [grid-review-s1-m1] status=wontfix@architect-followups-decisions-1124 grade=M kind=ux owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s1.md#m-1 repo=rw :: a relative-lock coin is due one block late on every screen ((blocks - c + 1) + N <= blocks; BIP-68 allows block h + N); decide the convention with mr's and fix wallet/label.rs:369-378 and grid.rs:487 together (parent SP-2 rule). (2026-11-24: kept: rw opens a relative lock at h + N, mr spec 6 opening model (SPEC_refugium_mr1.md:37347-37349); one answer in both tools)
- [rw-restore-step1-mark-drops-on-revisit] status=wontfix@architect-followups-decisions-1124 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-rw172-s1.md#m1 repo=rw :: Restore rail step-1 done mark drops on revisit of step 1 (Q22 as ruled); consider a latched node-passed flag. (2026-11-24: Q22 ruled the drop; no wrong result)
- [rw-walke-preset-path-order-warning] status=wontfix@architect-followups-decisions-1124 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/walk-e.md#w-e2 repo=rw :: Minting 3of5-2heirs shows mr's "give path 3 an older()" warning in the to-do list; Guided cannot act on it. (2026-11-24: Brian 2026-10-04 keeps the warning at every hand-out (SPEC_refugium_mr1.md:3509-3513); the fact is true)
- [rw-plain-row-part-none] status=wontfix@architect-rw189-rowpart-1124 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-walk-plainwords-1122.md#outside repo=rw :: mr export labels of members (e, s>0) carry "; row: keep keep" or "; row: keep open (open: not for receiving)", so plain_conditions gives None and plain_lines drops the W3e plain line for the whole row; decide whether the row part is skipped or shown. (2026-11-24: Q2 keeps the plain rule None on a variant label (mr's label shows); only any_time_words drops row)
- [h14-build-report-minor-count] status=wontfix@architect-followups-decisions-1124 grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw153-h14.md#n-1 repo=rw :: the H-14 build report says 2 Minor in its open items but those two are FOLLOWUPS lines, not findings; tidy only. (2026-11-24: the text is in a past build report, a record; nothing at rw head)
- [rw-wa1-turns-on-by-itself] status=wontfix@architect-followups-decisions-1124 grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-3 repo=rw :: W-A1 rationale "turns on by itself, with no holder step" holds only across Checks; the kept export is fixed until E4/E5. (2026-11-24: stale: the sentence is not in rw at head (git grep empty); it lives in a coordinator ruling, a record)
- [rw-wa1-t-ac-43-backticks] status=wontfix@architect-followups-decisions-1124 grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/fixreview-walka-w-a1.md#n-4 repo=rw :: The FIX's T-AC-43 row is wrapped in backticks that the inner from-lock code span closes. (2026-11-24: stale: SPEC_screens_plan.md:337 row has no wrapping backticks)
- [grid-s2-n1] status=wontfix@architect-followups-decisions-1124 grade=N kind=tooling owner=none filed=2026-11-21 src=coordinator/agent-reports/review-rw155-grid-classb-s2.md#n1 repo=rw :: PLAN_grid-coverage.tsv GATE:changed-tests and GATE:errata rows were not run by the s2 reviewer (gate scripts are the builder's). (2026-11-24: process note on a past review's scope; the GATE rows are the builder's by design (plan-grid-cov-gen.py) and the grid build merged)
- [rw-date-opened-wait-future-block] status=owed-to-build grade=C kind=funds owner=rw-date-opened-wait filed=2026-11-24 src=coordinator/agent-reports/architect-c3a-item7-1124.md repo=rw :: a wait epoch opened by a separate from-date part prints h+N, a future block, in lanes, deposit rows and Activity Opens under "can spend now" (wallet/label.rs:399-443@457beecf); RED canvas_c3a_date_opened_wait_names_no_future_block
- [rw-grid-later-date-reached] status=open grade=I kind=funds owner=none filed=2026-11-24 src=coordinator/agent-reports/architect-c3a-item7-1124.md repo=rw :: lead, untested: dashboard/grid.rs:455-459@457beecf counts every from-date lock as reached once the epoch is open, not only the earliest (label.rs:433, rw#143 C-A); a floored part with a later date may give the grid cell an h+N the coin cannot be spent at; triage with a two-floor grid row
- [rw-refresh-details-calendar-open] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/architect-c3a-item7-1124.md repo=rw :: Refresh Details in an open epoch name "Your heirs can spend them now" only for a height date (action/picture.rs:482-498@457beecf); a calendar-opened epoch gets no such row
- [rw-open-epoch-anchor-only-height] status=open grade=I kind=funds owner=rw-date-opened-wait filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw207-s1.md repo=rw :: Kind::Open from an anchor-only height axis (mr eval.rs try_first_receivable_epoch, any kind) makes calendar_reached true with the date ahead, so rows, lanes and Activity print "open" (wallet/screen.rs:229-234@6110a7d2); RED rw207_open_epoch_before_its_date_opens_no_coin; fix A/B/C for the architect
- [rw-same-day-time-locks-date-reached] status=open grade=M kind=funds owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw207-s1.md repo=rw :: two time locks on one UTC day read as one label date; date_part_open can say "open" up to a day early when the earlier lock is in a floored part (wallet/label.rs:397-419@6110a7d2); closed by I-1 fix A
- [rw-unconfirmed-row-date-opened] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw207-s1.md repo=rw :: in a date-opened wait epoch an unconfirmed coin's row reads "its wait starts when it confirms" though its heirs can spend at once; wording held for Brian (wallet/screen.rs:354,381@6110a7d2)
- [rw-open-epoch-anchor-only-height] status=owed-to-build grade=I kind=funds owner=rw-date-opened-wait filed=2026-11-24 src=coordinator/agent-reports/architect-rw207-i1-1124.md repo=rw :: Kind::Open from an anchor-only height axis makes calendar_reached true years before the date, so rows, lanes and Activity print "open" (wallet/screen.rs:229-234@6110a7d2); fix D (EpochValues::date_passed from mr's D_time(e) vs mediantime); RED rw207_open_epoch_before_its_date_opens_no_coin
- [rw-grid-later-date-reached] status=owed-to-build grade=I kind=funds owner=rw-date-opened-wait filed=2026-11-24 src=coordinator/agent-reports/triage-rw-grid-later-date.md refs=rw-open-epoch-anchor-only-height repo=rw :: grid openings() counts every from-date lock once the epoch is open, not only the earliest; two floored heir parts from rw's own wizard give h+100 for h+52,560 (dashboard/grid.rs:455-459@6110a7d2); RED grid_later_floored_date_part_is_not_reached
- [rw-open-kind-claims-anchor-only] status=open grade=I kind=funds owner=none filed=2026-11-24 src=coordinator/agent-reports/architect-rw207-i1-1124.md refs=rw-open-epoch-anchor-only-height repo=rw :: pre-existing: on an anchor-only axis card the kind alone still claims "opened to your heirs": open notes T-WS-21 (wallet/screen.rs:255-266), Activity of a date wallet (:440), Refresh block body and its duplicate calendar_reached (action/block.rs:37-66), grid tag (dashboard/grid.rs:672), Refresh OPEN_NOW (action/picture.rs:201); a calendar claim should read EpochValues::date_passed, a height claim its from-height lock vs blocks
- [rw-screens-plan-r2-doc-line-length] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw207-s1.md#n-1 repo=rw :: the R2 doc line at tests/screens_plan.rs:4414 is 128 bytes, past the file's ~100-column comment style (rustfmt does not wrap comments, so the gate passes).
- [screens-plan-floor-reached-unit-row] status=closed@727adc6b grade=M kind=test owner=screens-plan filed=2026-11-21 src=coordinator/agent-reports/rereview-rw143-classb-fold.md#m-1 repo=rw :: the reached-floor rule (c70e169) is covered only by the Core row unordered_s4; add a pure refugium-view row beside scpp_wallet_cards (FLOOR_CAL, kind Open, one coin: card names h + N, rows too) so the plant Lock::FromDate(_) if date_reached -> if false fails without Core. (2026-11-24: closed by rw #207 R1 FLOOR_CAL guard, build-rw-date-opened-wait-1124)
- [rw-open-kind-claims-anchor-only] status=open grade=I kind=funds owner=none filed=2026-11-24 src=coordinator/agent-reports/architect-rw207-i1-1124.md refs=rw-open-epoch-anchor-only-height repo=rw :: pre-existing: on an anchor-only axis card the kind alone still claims "opened to your heirs": open notes T-WS-21 (wallet/screen.rs:255-266), Activity of a date wallet (:440), Refresh block body and its duplicate calendar_reached (action/block.rs:37-66), grid tag (dashboard/grid.rs:672), Refresh OPEN_NOW (action/picture.rs:201); a calendar claim should read EpochValues::date_passed, a height claim its from-height lock vs blocks (2026-11-24: adds send/fallback.rs:97, rereview-rw207 M-1)
- [rw-flake-dangling-comment] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw209.md#m1 repo=rw :: flake.nix:100-101 comment "The two must give cargo the same" is truncated and dangling (pre-existing).
- [rw-flake-rustflags-override-note] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw209.md#m2 repo=rw :: an exported RUSTFLAGS silently overrides the mold link-arg variable (cargo does not merge them) and links with plain cc; append a one-line note to the flake.nix:115 comment.
- [rw211-unwrap-deny-stale-comment] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw211.md#minor-1 repo=refugium-wallet :: scripts/check-unwrap-deny.sh:15 still reads "the CI clippy job covers the unplanted tree (generated module included)". After this PR clippy no longer lints the generated module (rustc lints still do). Fix: replace "(generated module included)." with "(the generated module is clippy-exempt: crates/mr-gui-ui/src/lib.rs allows every clippy group)." Comment only, no behaviour.
- [rw211-gui-ui-lib-doc-reason] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw211.md#minor-2 refs=rw211-unwrap-deny-stale-comment repo=refugium-wallet :: crates/mr-gui-ui/src/lib.rs:5-6 doc says the crate "does NOT deny clippy::unwrap_used"; true, but now the reason is the blanket allow as well. Optional one-clause addition; ignore if the Minor 1 comment is fixed.
- [rw-r5-details-unreached-epoch-height] status=open grade=I kind=funds owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw210-s1.md#m7 repo=rw :: R5 Details "Your heirs can spend them" names an unreached epoch height as "opened at" when the epoch opened by its calendar date (action/picture.rs:497-512); gate on the height being reached as the wallet note does.
- [rw-refresh-lead-smallest-wait] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw210-s1.md#m2 repo=rw :: Refresh lead and subtitle name the label's smallest wait; with two floored waits it names the wait behind the later floor.
- [rw-refresh-lead-height-date-clause] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw210-s1.md#m3 repo=rw :: Refresh lead adds "or until <E>'s date if that comes first" for calendar dates only, not for a height-dated epoch, and also after the date has passed in an Open epoch (M4).
- [rw-gettransaction-soft-node-state] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw210-s1.md#m5 repo=rw :: A gettransaction with no reply, 503, -28 or -18 leaves the node Synced; the fake cannot hold a gettransaction; no cap on per-txid calls.
- [rw-open-card-calendar-sentence] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-rw210-s1.md#m1 repo=rw :: Open wait wallet opened by a calendar date: the card has no second sentence saying the heirs can already spend (wording decision).
- [rw-monkey-default-run-flake] status=open grade=M kind=test owner=none filed=2026-11-24 src=agent-reports/whole-diff-rw210-s2.md#item-1 repo=rw :: monkey_default_run failed once on rw#210 head 51b29745 (two same-seed walks gave different action lists at line 968, Forget cookie vs Connect on the Node screen) and passed 12 of 12 reruns on head and base 4a05b88e with the real and a temp HOME; the walks run in their own sandbox HOME so the machine's ~/.bitcoin is not the cause. Find the timing dependence (a remembered-cookie list or cookie check finishing at a different moment under load); reproduce with a loaded host before changing the test.
- [rw-s4gate-signal-leak] status=open grade=M kind=tooling owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw213.md#m1 repo=rw :: scripts/s4-spec-gate.sh:101-103 (atexit only): SIGTERM and SIGHUP leak the s4gate-* temp dir when no row has failed (Python's default action skips atexit; same as base, no regression). Fix text is in whole-diff-rw213.md M1: after the atexit line add a signal.signal(SIGTERM/SIGHUP) handler that calls sys.exit(128 + n), and add signal to the import line.
- [rw-s4gate-selftest-kept-message] status=open grade=N kind=tooling owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw213.md#n1 repo=rw :: scripts/s4-spec-gate.sh:134 with :144 (trap): in --self-test the log prints "kept in ...; remove it when done" for a dir the EXIT trap then removes. Harmless; no fix needed, or filter the tail with sed 's/ (output kept in .*//' in plant().
- [rw-spec-opens-cell-hover-split] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/review-rw210-merge-1125.md#n1 repo=rw :: SPEC_screens_plan.md has no row stating the Activity Opens cell (about form) vs hover (full "estimated between ..." text) split for #207's wait+calendar case (near T-DB-04/GR-18, line ~111); consider one sentence in a later spec pass.
- [rw-mrgui-all-rs-contrast-comment] status=open grade=M kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/review-rw212-1124.md#minor-1 repo=rw :: crates/mr-gui/tests/all.rs:6 comment says contrast is "Shared by three modules", but no module uses it (contrast.rs is just its own test file); misleading. The #[path] comment belongs on menu_records (all.rs:25).
- [rw-212-builder-report-binary-counts] status=open grade=M kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/review-rw212-1124.md#minor-2 repo=rw :: rw #212 builder report says "Binaries (nextest rust-suites): 98 -> 42" and "2132 -> 2132"; the reviewer measured -p mr-gui only (777 -> 777, 59 -> 3). Not contradicted, different scope; state the scope in the report.
- [rw-mrgui-readme-no-run-wording] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/review-rw212-1124.md#nit-1 repo=rw :: README.md:77 `--test gui_tests --no-run` now builds all mr-gui tests, not just launcher_windows; fine, wording only.
- [rw-s4gate-default-cite-drift] status=open grade=M kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/fix-rw-s4gate-tmp-leak-1124.md repo=rw :: scripts/s4-spec-gate.sh default run exits 1 on main: cite crates/refugium-view/src/create/mod.rs:2862 no longer contains anchor `fn token`
- [rw-p19-rail-note] status=closed@bd9b654 grade=M kind=ux owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md refs=rw-rail-note-false repo=rw :: P-19 (design/FOLLOWUPS.md:1207) closed by the 2026-11-24 ruling (synthesis question 6): the Create rail draws no note; rw#214 G5-N4 removed RAIL_NOTE.
- [rw-rail-note-false] status=closed@bd9b654 grade=M kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: The Owed line at design/FOLLOWUPS.md:6651 (RAIL_NOTE "kept ... until you close" is false) is closed: rw#214 G5-N4 deleted the note.
- [rw-listrow-keys-test] status=open grade=M kind=test owner=canvas-c3c filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: Settings ListRow has no committed keyboard test (Tab reach, Space, Return); add g5_n7_settings_rows_keys (text in the review report, Minor 4).
- [rw-spec-back-to-start-below] status=open grade=M kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: design/SPEC_ui_refugium_wallet.md:4441 "Back to start" stays in the header and keeps every entry (below)." now points at nothing (the deleted rail-note paragraph). Replace the line's sentence with: `gone. "Back to start" stays in the header and keeps every entry: Create's entries stay in memory until Refugium closes or a question that ends the work (SPEC_gui_save_load_v0 T32 to T35, T42 to T45) ends them, and the start screen then shows "Return to your work" first.` (whole-diff-rw214 Minor 1; executed in the review worktree, create_texts_are_the_specs and wizard_texts passed)
- [rw-plan-create69-chevron-quotes] status=open grade=M kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: design/PLAN_create_6_9.md:244 (row c69p_e_settings_rows_and_keys) still says the rows "Recovery manual ›" and "Glossary ›"; replace `the rows "Recovery manual ›" and "Glossary ›" each opening` with `the rows "Recovery manual" and "Glossary" (a chevron drawn at the right; G5-N7) each opening` (whole-diff-rw214 Minor 2)
- [rw-texts-row-manual-dup] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: crates/refugium-view/src/texts.rs:266 ROW_MANUAL now equals RECOVERY_MANUAL (:167): two constants for one string; keep or alias, either is fine (whole-diff-rw214 Nit 1)
- [rw-texts-row-manual-doc] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: crates/refugium-view/src/texts.rs:265 ROW_MANUAL doc line still says "The Settings rows ... and the glossary pages" (plural, both) though ROW_GLOSSARY has its own doc line (whole-diff-rw214 Nit 2)
- [rw-plan-walk2-pr2-coverage-removed] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw214.md repo=rw :: design/PLAN_walk2_pr2-coverage.tsv:68 still maps the deleted spec sentence ("Under the rail's steps and their reason line, the note ...") to create_rail_on_screen; mark it removed by G5-N4 (whole-diff-rw214 Nit 3)
- [rw-theme-disc-radius-token] status=open grade=M kind=ux owner=theme-canvas-next filed=2026-11-25 src=coordinator/agent-reports/review-rw215-1125.md repo=rw :: Disc `border-radius: 18px` should derive from Theme.disc (crates/mr-gui-ui/ui/wizard/parts.slint:240); owning phase is the next theme/canvas PR.
- [rw-theme-ratchet-corner-radii] status=open grade=M kind=test owner=theme-canvas-next filed=2026-11-25 src=coordinator/agent-reports/review-rw215-1125.md repo=rw :: The item-2 ratchet (theme_tokens.rs) scans only `border-radius`; add the four per-corner radius names (grid.slint 14px sites) when grid.slint is next opened; owning phase is the next theme/canvas PR.
- [rw-theme-offscale-literals] status=open grade=N kind=ux owner=theme-canvas-next filed=2026-11-25 src=coordinator/agent-reports/build-rw-theme-tokens-cont-1125.md repo=rw :: Off-scale literals 3, 5, 9, 11, 22, 28 px have no token; 5 px radius x7 and 22 px padding x7 need a ruling (merging changes pixels); owning phase is the next theme/canvas PR.
- [rw-theme-control-size-roles] status=open grade=N kind=ux owner=theme-canvas-next filed=2026-11-25 src=coordinator/agent-reports/build-rw-theme-tokens-cont-1125.md repo=rw :: Control-size role calls left for a ruling: shell.slint:178 footer 52 (topbar-h?), action.slint:342 96 box (tile?), help.slint:268 DefWord 44, restore/create GuardedField 96; owning phase is the next theme/canvas PR.
- [rw-c3d-kicker-spec-strip] status=open grade=M kind=test owner=canvas-c3f filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw216.md#m1 repo=rw :: create_texts_are_the_specs (tests/create_round.rs:2565) strips the two kicker prefixes before the spec check; remove the strip in the commit that lands the kicker spec erratum.
- [rw-c3d-round-header-golden] status=open grade=N kind=test owner=canvas-c3f filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw216.md#n4 repo=rw :: No golden shows the round dashboard header or the round wallet header, so the C3d glyphs, outlined Recheck and crumb links are checked by no picture; add one shot of each.
- [rw-c3e-finished-row-no-step-test] status=open grade=N kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/whole-diff-rw217.md#n-2 repo=rw :: Open saved work's no-step line ("Finished Refugium · Last saved ...", save_dialog.slint:345) is rendered by no test.
- [cmp-board-fonts-cinzel] status=open grade=N kind=tooling owner=canvas-cmp filed=2026-11-25 src=coordinator/agent-reports/architect-canvas-c3f-1125.md#ruling-1 :: Board captures draw Liberation Serif in place of Cinzel (no @font-face, Cinzel not installed); install the app's Cinzel-600/700 before the next board capture so titles stop reading as a difference.
- [cmp-shot-settle] status=open grade=N kind=tooling owner=canvas-cmp filed=2026-11-25 src=coordinator/agent-reports/architect-canvas-c3f-1125.md#ruling-3 :: cmp shot() snapshots straight after set_size with no event-loop turn, so a frame can mix two layouts (G1-N5); settle after set_size and re-shoot the grid-wait frames.
- [rw-c3de-spec-errata] status=open grade=M kind=docs owner=canvas-c3f filed=2026-11-25 src=coordinator/agent-reports/build-rw-canvas-c3d-1125.md,coordinator/agent-reports/whole-diff-rw216.md :: Spec rows left stale by #216/#217, fix in one docs PR: SPEC_screens_plan W-E7 note, W-A2-5 banner, T-RB-02 add "(grouped, as format::block)" (SPEC_screens_plan.md:216), intro spec / memory intro-3panel (stepper decision of 11-22 overridden), and every kicker row (M2): SPEC_ui_refugium_wallet.md:979, :4397, :5595; SPEC_w14s2_s4_create.md:101; SPEC_create_6_9.md:85, :540, :541, :732; SPEC_w14s2_s6_kits.md:72; PLAN_create_6_9.md:124; SPEC_screens_plan.md:216; SPEC_screens_plan.md:606 needs none (I1 fixed in code).
- [rw-bughunt-1125-psbt-fee-sum] status=closed@10d59e3 grade=I kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r1.md#m1 repo=rw :: ELEVATED (funds): Built::pays and Built::sweeps_to (send/build.rs) do not check inputs_sum == sum(outputs) + fee, and with Send everything or a sweep the single output's value is otherwise unchecked; a buggy Core reply with a matching small fee field would make the Review (and its fee warning, which reads Core's fee) show a fee other than the real one; the signer still shows the real values. Add inputs_sum.checked_sub(outputs_sum) == Some(fee) to both checks (all values are already decoded). (2026-11-25: re-graded Important by review r2 F1, coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r2.md#f1, and fixed in 10d59e3: Built::balances requires decoded inputs = listunspent sum of the coins given = outputs + fee, in pays and sweeps_to.)
- [rw-bughunt-1125-first-address-digest-row] status=open grade=M kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r1.md#m3 repo=rw :: wallet#1's digest branch (create/first_address.rs finish_first_address) is likely never the deciding check in the rows (preset and Build my own models probably differ in generation); add a row where A's result lands on a model of equal generation and another card, or assert equal generations in c69p_d_first_address_of_another_card_dropped; also no row covers the move-in's new "not change" condition of Built::sweeps_to (add a move-in case with changepos 0).
- [rw-bughunt-1125-wallet4-ui-thread-mr-calls] status=open grade=M kind=perf owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r1.md#m4 repo=rw :: bug hunt wallet#4 left unfixed: ask_epoch (create/register.rs), finish::held_inputs (called on the event loop from create_round.rs maybe_start_finish), late.rs MrPlates and balance/title.rs card_words spawn a STACK_BYTES thread and join it on the UI thread. Measured at opt-level 2: record_plates 4.3 ms (preset card) / 0.2 ms (two-refuge Build my own), first_receivable_epoch 0.9 ms / 0.09 ms; moving them to worker::mr_call needs new pending states on four screens and shows "mr is working" where it does not today. Revisit if a card shows a visible pause; move maybe_start_finish first.
- [rw-bughunt-1125-payto-fallback-case] status=closed@89adaae grade=N kind=input owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r1.md#n1 repo=rw :: send/build.rs calls: if validateaddress ever returns no address, Pay to falls back to the typed text and an uppercase bech32 Pay to is refused as a mismatch (fails closed); optionally lowercase a bech32 Pay to in that fallback. (2026-11-25: closed by 89adaae, which compares Pay to, change and target addresses as scripts, so the case of a bech32 address no longer matters.)
- [rw-bughunt-1125-e101-now-owed] status=open grade=I kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r1.md#m4 refs=rw-mrgui-card-check-row repo=rw :: the X3 pin bump (22e579a, mr-codec at mnemonic-refugium 25051a06) brings mr's card-check line (E101, 3344f8a): the trigger of rw-mrgui-card-check-row ("once rw pins mr-codec at the seat-swap-verify build") has happened, so that row is now owed; mr prints the card check and step 5 still hides it (not a regression).
- [rw-bughunt-1125-psbt-bytes-binding] status=closed@89adaae grade=I kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r3.md#f1 repo=rw :: every PSBT check (wallet#3, r2 F1) read decodepsbt's JSON, never the PSBT bytes kept, saved and signed, so a node returning a real PSBT that pays elsewhere or hides a fee with a fabricated honest decode passed. Fixed in 89adaae: send/build.rs bytes_agree parses the bytes (miniscript::bitcoin::Psbt) and requires decodepsbt's vin in order, per-input witness_utxo equal to decodepsbt's and listunspent's amounts, non_witness_utxo (where present) being the spent transaction with that output, and decodepsbt's outputs by script and exact sats; else PSBT_CHECK_FAILED. 084aa63 adds: no input's sighash_type other than DEFAULT (0) or ALL (1).
- [rw-bughunt-1125-psbt-per-input] status=closed@89adaae grade=N kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r3.md#n2 repo=rw :: Built::balances checked the input total, not each input, so amounts swapped between two inputs passed. 89adaae requires each input's witness_utxo amount to equal listunspent's for its outpoint (row "input amounts swapped, bytes and decodepsbt alike").
- [rw-bughunt-1125-psbt-unbound-fields] status=open grade=M kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r3.md#f1 refs=rw-fee-rate-node-binding repo=rw :: after 89adaae/084aa63 the PSBT bytes' vin, input amounts, non_witness_utxo, sighash types and outputs are bound; still the node's and unchecked: (a) the coin amounts themselves (listunspent and witness_utxo agreeing on an understated amount, no non_witness_utxo): a BIP 143/341 signature over it is invalid, so no loss, unless the signer adds the previous transaction from its own records and signs at the real, larger fee; (b) witness_utxo's script, the inputs' witness/redeem scripts and bip32_derivation, and the outputs' bip32_derivation (a signer that labels change from them could mislabel an output; the outputs paid are still Review's); (c) version, locktime and sequence (a far locktime delays validity, no loss); (d) tx.weight and desc (the paid rate, rw-fee-rate-node-binding). Option: bind witness_utxo.script_pubkey to listunspent's scriptPubKey and the derivations to the card's descriptors.
- [rw-bughunt-1125-review-address-from-script] status=open grade=M kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r4.md#m1 repo=rw :: since 89adaae Pay to, change and target are bound by script (script_of uses assume_checked), but the Review (send/mod.rs output_line, action/mod.rs step 2 text) still shows decodepsbt's address string, so a node may show bc1, uppercase or another network's base58 form of the right script; no funds loss, but the Review is the user's check. Render each output's address from the bytes' script_pubkey with Address::from_script(.., Network::Signet), or show the typed or cross-checked string.
- [rw-bughunt-1125-real-core-psbt-row] status=open grade=M kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r4.md#m2 repo=rw :: MERGE GATE (corrected by the Fable review, coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-fable.md#f3): bytes_agree has only seen PSBTs made by rust-bitcoin 0.32 in the runs made for this PR. The real-Core rows exist and were not run for it: crates/refugium-view/tests/regtest_send.rs has four #[ignore]d rows that run send::run_build against Bitcoin Core and decode the saved PSBT (regtest_send_psbt_member_inputs_only, regtest_send_everything_no_change, regtest_amount_strings_accepted, regtest_send_change_stays_in_its_refuge), and regtest_variants.rs runs the action round the same way. CI's regtest job is nightly-only, so the PR's own CI does not run them. Before merge, run them: dispatch the ci workflow on the branch with full: true, or run scripts/regtest.sh <core-bin-dir>. If real Core output trips a check, every Send, Refresh, Move forward and move-in shows PSBT_CHECK_FAILED (fails closed, no funds move).
- [rw-bughunt-1125-round-screens-stale-doc] status=open grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r4.md#n1 repo=rw :: crates/mr-gui/tests/round_screens.rs:61-62 keeps the old "BIP 174's magic and two more bytes" doc comment, now in front of CHANGE0's; delete it.
- [rw-bughunt-1125-sighash-default-row] status=open grade=N kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r4.md#n2 repo=rw :: send_build_psbt_bytes_checked keeps only SIGHASH_ALL (1); add a kept SIGHASH_DEFAULT (0) case so a mutation to matches!(.., 1) fails.
- [rw-bughunt-1125-sweep-non-witness-positive] status=open grade=N kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r4.md#n3 repo=rw :: only Send's row keeps an honest non_witness_utxo; add one to scpp_continue_psbt_bytes_checked and vm_build_psbt_bytes_lie_stops for symmetry (bytes_agree is shared, so coverage only).
- [rw-bughunt-1125-payto-validateaddress-binding] status=closed@1e40640 grade=I kind=funds owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-fable.md#f1 repo=rw :: Send bound the paid output to validateaddress's address field, not the Pay to typed, so a node naming another address there and paying it passed. Fixed in 1e40640: pays takes call.pay_to (compared by script); rows in send_build_psbt_checked.
- [rw-bughunt-1125-pin-comment-scope] status=closed@bc53e38 grade=N kind=docs owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-fable.md#f4 repo=rw :: the mr-codec pin comment (Cargo.toml) and the PR body's X3 row described 2c67cebf..25051a06 as security fixes only; it is 158 commits, also bringing E100, E103, `export --next` from shape 0 and a rewrite of sitting/sealed.rs (the wallet uses only public_data_hash and format_hash from it, unchanged byte for byte). Corrected in the comment (bc53e38) and the PR body.
- [rw-bughunt-1125-payto-local-network] status=open grade=M kind=input owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-refold.md#m1 repo=rw :: Pay to's network is checked only by the node: script_of (send/build.rs) uses assume_checked, so a node answering isvalid true for a mainnet bc1q... typed on signet passes (same script as the tb1q form). The PSBT still pays exactly the script typed, so no redirection; only the user's own wrong-network address goes uncaught. Add a local Address::from_str(pay_to)?.require_network(net) before the Build.
- [rw-bughunt-1125-payto-unparsed-refusal-text] status=open grade=N kind=ux owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-refold.md#n1 repo=rw :: a Pay to that Core accepts and rust-bitcoin cannot parse would be refused as "PSBT check failed" rather than as Pay to invalid; no realistic signet form does this (all parse), so a note only.
- [rw-bughunt-1125-psbt-fail-closed-rows] status=open grade=N kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r3.md#n3 repo=rw :: no row asserts the fail-closed parses of a missing, negative or exponent walletcreatefundedpsbt fee (Unreadable) or of a decodepsbt input carrying only non_witness_utxo (Unreadable); all fail closed by construction (sats, decoded_amounts). Bytes whose input lacks witness_utxo now have a row (send_build_psbt_bytes_checked).
- [rw226-ring-centre-a11y] status=open grade=M kind=ux owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#m-1 repo=rw :: the confirm ring's three centre texts are accessible-role none and nothing carries "<n> of <M> months left"; give the ring one accessible text (big + small + left) when a figure is drawn.
- [rw226-timeline-past-dot-order] status=open grade=M kind=ux owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#m-2 repo=rw :: with "ended <DATE>" (coins open) the Before dot still sits right of the Today tick, so the drawing places a past date after Today; the words are right.
- [rw226-timeline-doc-ended-date] status=open grade=M kind=docs owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#m-3 repo=rw :: picture.rs time_line doc says its dates are the Details rows', but the ended date of a wait that ran out outside an Open epoch (open_now) is on no Details row.
- [rw226-ring-lines-untested] status=open grade=M kind=test owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#m-4 repo=rw :: balance_round.rs ring_lines (split of "of M months left") is reached by no test (planted no-split fault: 20 of 20 confirm tests pass); add a unit test or drop the claim from confirm_ring_centre_text_three_lines' doc.
- [rw226-wording-records] status=open grade=M kind=docs owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#m-5 repo=rw :: the coordinator wording "ended <DATE>" and the "Same wallet" kicker (Brian 2026-11-25) have no wording record; the builder report stops before its WORDING rows.
- [rw226-merge-commit-trailers] status=open grade=N kind=tooling owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#n-1 repo=rw :: merge commits 37a0dd96 and 51fe2856 on fix/confirm-timeline-1125 carry no Co-Authored-By or Model-Id trailers.
- [rw226-timeline-date-face] status=open grade=N kind=ux owner=none filed=2026-11-29 src=coordinator/agent-reports/rv-rw226-s1-1129.md#n-2 repo=rw :: board SynthConfirm sets the time line's dates in mono; the built labels use the body face throughout.
- [rw223-m1] status=open grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-rw223-1129.md#m1 repo=rw :: design/SPEC_create_6_9.md:733 STOP-13 still says the built kicker is "STEP 9 OF 9"; add "(superseded by C3d item 5, note below)".
- [rw223-m2] status=open grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-rw223-1129.md#m2 repo=rw :: design/SPEC_create_6_9.md:278 intro.slint/help.slint cites lack the crates/mr-gui/ prefix; prefix them.
- [rw223-m4] status=open grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/re-rv-rw223-1129.md#m1 repo=rw :: design/SPEC_screens_plan.md:604 "left out only when" omits the label with no dates (None,None); reword to "left out when no date remains to name (a label with no calendar date whose block date is the opening shown, or no date at all)".
- [rw226-will-end-height-dup] status=open grade=N kind=test owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-rw226-s2-1129.md#n1 repo=rw :: picture.rs:182,515 the "will end" height (tip + 1 + wait) is duplicated and its off-by-one is not caught by the date-text tests; use a shared helper `new_wait_end(f, wait)` in both places, or a height-level unit assertion.
- [rw226-decorations-control-edge] status=open grade=M kind=test owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-rw226-s2-1129.md#m1 repo=rw :: tests/round_screens.rs:923 the `decorations` allowlist now lists `control-edge`, so no contrast pair is checked for a future text on that colour (today only a border, a rail tone and the crown ground).
- [rw-233-rebase-land] status=open grade=M kind=tooling owner=after-w4 filed=2026-11-30 src=coordinator/agent-reports/unfinished-sweep-1201.md#a18 refs=mr-254-rebase-land repo=rw :: rw #233 is open and idle since 2026-11-29; it pairs with mr #254 (needs a rebase). Land it after mr #254.
- [rw-229-regtest-unverified] status=open grade=M kind=test owner=pre-non-alpha-release filed=2026-11-30 src=coordinator/agent-reports/unfinished-sweep-1201.md#f5 refs=mr-m14-regtest-rows-unverified repo=rw :: rw #229 was merged with no recorded Bitcoin Core regtest run in the handoffs. Run the regtest rows and record the result.
- [rw-r7-purpose-number-test-cannot-red-on-literal] status=open grade=M kind=test owner=alpha-residue filed=2026-12-01 src=crates/refugium-view/tests/create_menu.rs:6028 repo=rw :: the r7 test is a byte-neutral refactor, so reverting the record command to the 270028 literal stays green; only a change of mr_codec::layout::PURPOSE_NUMBER or the format fails. Acceptable per the review, recorded.
- [rw-lib-doc-m0-not-yet-built-contradiction] status=open grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-rw-1201.md#m1 :: lib.rs:6-9 says the modules are "not yet built on the mr library API (plan M0)" but lib.rs:11 says "the round on the built mr API"; part of M0 exists, so it reads as a contradiction; say "...which are not yet built (A2 needs M0c's hand-out), so ..."; can fold into R1's retirement of the stand-in shell.
- [rw-lib-doc-fixtures-link-target] status=open grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-rw-1201.md#n1 :: lib.rs links [`fixtures`] (crate::fixtures), but the dashboard is fed from dashboard::fixtures (which calls into crate::fixtures::wizard); pre-existing link, fix with R1.
- [rw-stand-in-shell-unreachable-unsaid] status=open grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-rw-1201.md#n2 :: None of the three dead-code G4 comments (lib.rs:6-9, dashboard/mod.rs:933-935, mr-gui/src/dashboard.rs:91-94) says the stand-in shell is unreachable from the shipped UI (handoff R1, decision 3); not false, left to R1.
- [rw238-cannot-tell-worst-case] status=open grade=M kind=funds owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw238-s1-1204.md#m-1 repo=rw :: Move-in K4 warning (variants.rs CANNOT_TELL_BODY) lost "your heirs may be able to spend them as soon as the move confirms"; restore the worst-case sentence.
- [rw238-refresh-open-before-confirm] status=open grade=M kind=funds owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw238-s1-1204.md#m-2 repo=rw :: Refresh review of an open wait-only epoch (action/block.rs:58) no longer says heirs can spend the coins until the refresh confirms; add that sentence.
- [rw238-network-marker-old-build] status=open grade=N kind=input owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw238-s1-1204.md#n-1 repo=rw :: Pre-PR builds ignore KIND_NETWORK and read testnet4 Restore/setup items as signet.
- [rw238-codec-testnet3-tip] status=open grade=N kind=funds owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw238-s1-1204.md#n-2 repo=rw :: Testnet4 windows run the codec tip check as testnet3 (genesis 2011, rough-dates note); warn-only.
- [rw-t4-codec-network-untested] status=open grade=I kind=test owner=none filed=2026-12-04 src=agent-reports/review-rw238-s2-1204.md repo=rw :: 12 session_network()/cookie-chain call sites (create finish/first_address/late/run/register/sitting/mod/menu, restore watch, node cookie.rs) survive reverting to the Signet constant; add testnet4-bound assertions per site.
- [rw-heir-open-predicate-edges] status=open grade=I kind=test owner=none filed=2026-12-04 src=agent-reports/review-rw238-s2-1204.md repo=rw :: label.rs independent_path_open/opening_at_tip same-day (407, 397) and FromNever (399) faults survive and the balance/mod.rs:835 wiring is untested; add the three s2_boundary tests and a BalanceModel-level Refresh-line test.
- [rw-rail-step3-unpinned] status=open grade=M kind=test owner=none filed=2026-12-04 src=agent-reports/review-rw238-s2-1204.md repo=rw :: restore rail step 3 plate_values non-empty, verified_state code guard, extra_plate_check guard, lead_text ReviewLocks and picture src_open lines survive mutation.
- [rw-grid-cell-conditional-asserts] status=open grade=N kind=test owner=none filed=2026-12-04 src=agent-reports/review-rw238-s2-1204.md repo=rw :: grp_cell_faces now skips reading/tag asserts for empty strings; check_s5_2 no longer covers the no-seat-check case.
- [rw-t4-codec-network-equiv-sites] status=open grade=M kind=test owner=none filed=2026-12-04 src=agent-reports/fold-rw238-review-1204.md repo=rw :: finish.rs held_inputs, late.rs MrPlates, register.rs member_policy, menu/checks.rs too_many_paths and restore/watch.rs rescan_rule[1] pass session_network() but mr answers the same on Signet and Testnet, so no test fails when one is reverted; needs a recording seam or an accepted-equivalent note.
- [rw-label-own-day-doc] status=open grade=M kind=docs owner=none filed=2026-12-04 src=agent-reports/rv-rw238-fold-1204.md#m1 repo=rw :: label.rs independent_path_open doc says the whole day is surely not ahead, opposite of the `<=` rule; reword.
- [rw-label-midnight-second] status=open grade=M kind=test owner=none filed=2026-12-04 src=agent-reports/rv-rw238-fold-1204.md#m2 repo=rw :: at mediantime == lock date 00:00:00 the label says reached but BIP-113 needs locktime < MTP (one second); accept or pin with a test.
- [rw240-unreadable-change-outcome-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-s2-1204.md#m1 repo=refugium-wallet :: codex_rw_change_unverified_unreadable_change_reply_refuses never asserts the Unreadable outcome text; a reply error turned into a Disagree passes.
- [rw240-change-descriptor-param-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-s2-1204.md#m2 repo=refugium-wallet :: ScriptedCore records Methods only, so no test checks that the change branch asks Core about the change descriptor (receive descriptor twice passes); fails closed in production.
- [rw240-change-descriptor-filter-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-s2-1204.md#m3 repo=refugium-wallet :: label.rs change_descriptor filter on w.change has no test with a non-change successor (moved code, previously untested too).
- [rw240-nochange-descriptor-text] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-s1-1204.md#n1 repo=refugium-wallet :: A missing change descriptor ends step 9 on NoDescriptor whose T-RH-06 says mr listed no receive descriptor (false then); Send shows the same text (consistent, Q4 no new text).
- [rw240-multiroot-handback-fixture] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-s2-1204.md#n1 repo=refugium-wallet :: No multi-root plan fixture, so the per-root letters clause in the hand-back import check (sitting.rs) is exercised for root 1 only.
- [rw-c240-comment-garbled] status=open grade=M kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-fold-1204.md#m1 repo=refugium-wallet :: first_address.rs:391-394 comment "holds back neither ... nor ... the Receive hand-outs" reads inverted; reword per report.
- [rw240-untick-disagree-row] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw240-fold-1204.md#n1 repo=refugium-wallet :: the three s2_ un-tick rows in create_6_9.rs do not include a change-Disagree outcome (only the differing-change panel row covers it).
- [rw242-xrepo-sitting-stale] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw242-1204.md#m1 repo=refugium-wallet :: w2_cross_repo_mr_sitting (ignored) fails at w2_cross_repo_sitting.rs:358 on both pins: its dialogue sends the plates password before the plates, but mr 7c29adb8 moved plates password and steel plates after the wallet check; reorder the dialogue and update the 7fc61f6a pin text (lines 2, 233).
- [rw242-handback-coverage-row] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw242-1204.md#m2 repo=refugium-wallet :: Add a differential row: for mutated hand-backs, check_plan_coverage Err implies read_handback refuses (sitting.rs answers stays at least as strict as mr#267's check); the review probe's 16 mutations are in the report.
- [rw242-pin-comment-range] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw242-1204.md#n1 repo=refugium-wallet :: Cargo.toml mr-codec pin comment says it carries mr #219-#255; at a904ac9b it carries through #269.
- [rw242-recovery-readme-pin] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw242-1204.md#n2 repo=refugium-wallet :: design/recovery-package/README.md:7 links codec fold_j_pages.in at d61c4841; unchanged at a904ac9b, relink when next touched.
- [rw241-preset-set-raw-names] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#m1 repo=refugium-wallet :: Combined preset sets mint raw preset ids as refuge names (card, kits, register, Core wallet) and show them in the summary and seat Spends; use card titles, unique per wsh/tr pair.
- [rw241-draft-seats-check-schema2] status=open grade=M kind=input owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#m2 repo=refugium-wallet :: Seats/keys length check runs for schema 3 only; a schema-flipped or reordered combined draft half-loads; apply it to every preset-entry draft.
- [rw241-delete-reason-primary] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#m3 repo=refugium-wallet :: Delete reason "uncheck it under Add another preset" cannot be followed for the primary preset's row.
- [rw241-minted-raw-paths] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#m4 repo=refugium-wallet :: A combined set's Minted "Who can spend" shows mr's raw @j block text instead of worded lines.
- [rw241-guided-drops-refuge] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#m5 repo=refugium-wallet :: Advanced to Guided silently drops a ticked -tr refuge whose wsh twin is ticked; add a step-1 notice.
- [rw241-s1-n1-fh26-on-bmo] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#n1 repo=refugium-wallet :: FH_26 is also returned by add_refuge_as(StartFrom::Preset) on a Build my own draft (overview.rs:333); unreachable from the UI because add_choices filters those presets.
- [rw241-s1-n2-sharing-note-collapsed] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#n2 repo=refugium-wallet :: Start's sharing disclosure shows only while Add another preset is expanded; collapsed, the ticked boxes stay without it (the per-seat Spends lines still show the sharing).
- [rw241-s1-n3-bmo-extras-not-saved] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s1-1204.md#n3 repo=refugium-wallet :: Build my own and back keeps extra_presets in memory but the Build my own draft does not save them (live 5 seats, reloaded 2); consistent with the session-only preset_kept.
- [rw241-s2-m1-toggle-primary-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m1 repo=refugium-wallet :: Toggling the primary preset as an extra, or toggling outside Preset entry, is not refused by any test (plants P13, P14 survive).
- [rw241-s2-m2-guided-dedupe-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m2 repo=refugium-wallet :: Guided-level dedupe of extra_presets is untested beyond an already-distinct set (plant P24 survives).
- [rw241-s2-m3-choose-preset-swap-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m3 repo=refugium-wallet :: The swap in choose_preset when an existing extra is chosen as the primary preset is untested (plant P25 survives).
- [rw241-s2-m4-seat-names-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m4 repo=refugium-wallet :: Seat names of a combined set are untested (plant P27 survives).
- [rw241-s2-m5-glance-spends-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m5 repo=refugium-wallet :: The glance spends row of a combined set (combined text) is untested (plant P29 survives).
- [rw241-s2-m6-card-title-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m6 repo=refugium-wallet :: The combined card title and its line prefix are untested (plants P22, P34 survive).
- [rw241-s2-m7-who-can-spend-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m7 repo=refugium-wallet :: who_can_spend for a combined set is untested (plant P33 survives).
- [rw241-s2-m8-overview-rows-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m8 repo=refugium-wallet :: The overview rows of a combined set (key counts, names) are untested (plants P35, P36 survive).
- [rw241-s2-m9-delete-gate-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m9 repo=refugium-wallet :: The delete gate of a combined set's refuge rows and its text are untested (plants P37, P49 survive).
- [rw241-s2-m10-refuge-label-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m10 repo=refugium-wallet :: The refuge label of a combined set (register_view) is untested (plant P39 survives).
- [rw241-s2-m11-shape-seats-sort-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m11 repo=refugium-wallet :: The sort in shape_seats (a refuge's seats in card order) is untested (plant P45 survives).
- [rw241-s2-m12-saveload-text-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m12 repo=refugium-wallet :: The save/load text that points a holder to Add another preset (saveload/texts.rs:248) is untested (plant P48 survives).
- [rw241-s2-m13-gui-editable-guard-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw241-s2-1204.md#m13 repo=refugium-wallet :: The mr-gui editable guard on the Add another preset toggle is never exercised while the item is live (plant P51 survives).
- [rw-receive-register-member-first] status=open grade=I kind=funds owner=none filed=2026-12-04 src=coordinator/agent-reports/architect-rw241-i1-1204.md repo=rw :: Receive hands out on any wallet (k, e) whose d(k) equals e (crates/refugium-view/src/balance/receive.rs:364-382), including a card's refuges other than step 9's (Build my own, combined presets) and later epochs of step 9's refuge; none was registered at step 8 or anchored on a signer, and once live no step registers them (create/register.rs:431-434). Build UI §7 Receive's gate (design/SPEC_ui_refugium_wallet.md:4273-4275: "Register this member" (the step 8 flow), then "Show on signer", before any copy); phase per Brian (architect-rw241-i1-1204 Q1). (2026-12-04: Brian: own round before v1, Receive/dashboard phase.)
- [rw243-s1-m1-rewatch-after-back] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s1-1204.md#m1 repo=rw :: An unchanged re-export while an earlier helper still runs, then "Back to setup", leaves no hand-back watch (after_export clears sit.watch; that helper's hand-back is no longer auto-read, the button still reads it). Suggested fix: keep the watch across the guide and make watch_tick wait while CreateBridge.sitting-guide-open is true instead of clearing sit.watch.
- [rw243-s1-m2-presets-no-guide] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s1-1204.md#m2 repo=rw :: Scope note, not a defect: the sitting guide, plan export and role_values are reachable only from Build my own; single presets and the rw#241 combined preset sets never show the guide. Whether preset cards should get a sitting guide is an undecided product point for Brian.
- [rw243-s1-n1-guide-holder-format] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s1-1204.md#n1 repo=rw :: guide_paths record-seed rows show the holder as person_title alone ("Bob") while plan rows read "Name · role" ("Bob · cosigner"): one list, two formats (crates/mr-gui/src/create_round/sitting.rs guide_paths).
- [rw243-s1-n2-record-seed-two-seats] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s1-1204.md#n2 repo=rw :: A record seed on two seats draws two "External signer" nodes and two text rows (sitting_map.rs and guide_paths iterate seat_seeds per seat), while plan seeds draw one node with two outlets.
- [rw243-s2-m1-diagram-edges-roots-untested] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s2-1204.md#m1 repo=rw :: The sitting diagram's refuge edges, the sitting_refuge_seats seat set (dedup) and the BIP-85 root boxes have no test; assert on the SVG text from sitting_map::draw like the MK1 count test (edge count equals the sum of refuge seats, one ROOT n label per plan root).
- [rw243-s2-n1-listed-seeds-helper-return] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s2-1204.md#n1 repo=rw :: The Role::Helper early return in listed_seeds is equivalent in both callers (role_values continues first, and a helper holds no seeds), so no test can kill it; drop it or note it.
- [rw243-s2-n2-back-test-sets-property] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-s2-1204.md#n2 repo=rw :: w2_wire_guide_keeps_plan_bytes_and_launch ends its guide with set_sitting_guide_open(false) rather than pressing Back, so only w2_wire_export_spawns (and the new refused re-export test) cover the Back button by its accessible label.
- [rw243-fold-m1-listed-seeds-emergency-clause-unreachable] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw243-fold-1204.md#m1 repo=rw :: The `s.is_emergency()` clause of listed_seeds (refugium-view derive.rs:254) is reached only by a state the Refuges gate refuses (emergency path plus Creator unticked plus two other seeds); with Creator kept the cosigner/heir seats are Creator-kind seeds and `two` is false. s5_role_values_keep_emergency_seed pins the model, not a mintable card. Note it in the clause comment or drop the clause.
- [rw245-fileset-narrow] status=open grade=M kind=tooling owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw245-1204.md#m1 repo=rw :: flake.nix fileset takes the whole design/assets/small-marks and map-stations directories (97 files incl. zips/PNGs the build never reads), so editing any of them rebuilds all three nix packages; list the 8 SVGs the .slint files load, as ci.yml:112-119 does.
- [rw245-ci-nix-build-guard] status=open grade=N kind=tooling owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw245-1204.md#n1 repo=rw :: Only the weekly g13 workflow builds the nix packages, so rw#238 broke .#linux-portable/.#windows unseen; add a ci.yml job running `nix build .#linux-portable --no-link` when flake.nix, crates/mr-gui/ui/** or design/assets/** change.
- [cxint-s2-xrepo-hang] status=open grade=M kind=test owner=none filed=2026-12-04 src=agent-reports/review-codex-integration-s2-1204.md#m1 repo=rw :: w2_cross_repo_sitting hangs on mr#270 paper-kit prompt; send "paper" then Enter, bound the final wait, update header pin.
- [cxint-s2-receive-wait-screen] status=open grade=M kind=test owner=none filed=2026-12-04 src=agent-reports/review-codex-integration-s2-1204.md#m2 repo=rw :: Receive's on-screen wait/refusal line (wallet.slint:888) is pinned only via the bridge getter.
- [cxint-s2-guide-multirefuge] status=open grade=M kind=test owner=none filed=2026-12-04 src=agent-reports/review-codex-integration-s2-1204.md#m3 repo=rw :: Pre-sitting guide counts untested against an exported multi-refuge plan.
- [rw244-overview-openrow-warn] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s1-1204.md#m-1 repo=rw :: refugium-view dashboard epoch_warn (mod.rs:1155-1164) skips Opening::OpenRow, so an amber epoch whose heir path is an open row gets no edge warning or a later path's wait; treat OpenRow as spendable now (height tip, left 0) when A2 builds real EpochData.
- [rw244-seconds-wait-no-warning] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s1-1204.md#m-2 repo=rw :: A heir path whose relative wait counts seconds gets no Refresh soon tag (T-GR-26) and so no edge indicator in any presentation; the Overview's Opening::Relative is blocks-only; decide how a seconds wait is warned.
- [rw244-grid-gutter-hides-cell] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s1-1204.md#n-1 repo=rw :: presentations.slint:467 x-edges reserves the 104 px marker gutter (track-w - 228px) even for a row with no marker (track-w wide, grid.slint:1479), so a whole cell in that last 104 px is reported hidden and gets an indicator (safe direction).
- [rw244-relative-one-block-skew] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s1-1204.md#n-2 repo=rw :: One-block skew between path kinds, inherited from the grid's F convention: a relative F says can spend in 1 block at tip F-1 when Core already accepts the spend for the next block (regtest_grid.rs header), while an absolute F says now at tip F in the same situation.
- [rw244-earlier-lines-order-test] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s2-1204.md#m1 repo=rw :: mod.rs:1136 found.sort_by_key (earliest first among several earlier-deadline lines) is untested; fixtures have at most one such path per epoch; add a unit test with two relative paths in reverse order.
- [rw244-edge-pointer-press-test] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s2-1204.md#m2 repo=rw :: No test presses an edge indicator with a pointer (they use invoke_accessible_default_action); removing the TouchArea clicked in dashboard.slint:224 DashButton and edge-bar.slint:37 EdgeButton leaves all tests green; dispatch PointerPressed/Released at the button centre (create_menu_behaviour.rs:2114 pattern).
- [rw244-edge-row-reserve-test] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s2-1204.md#m3 repo=rw :: dashboard.slint:671 edge-row has-warn && overflow: removing has-warn leaves tests green (the strip reserves the row with no warning; layout only); pin that an overflowing no-warn strip keeps its old 360 px height.
- [rw244-banner-earliest-fixture-pin] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s2-1204.md#m4 repo=rw :: epoch_status_banner_and_calendar_keep_the_earliest_deadline (dashboard_behaviour.rs) pins fixture data and untouched code; only fixtures.rs opens could break it, which the own-lock test covers; cannot be planted; noted only.
- [rw244-nextest-in-printed-commands] status=open grade=N kind=tooling owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s2-1204.md#n1 repo=rw :: cargo test -p mr-gui --test gui_tests (not nextest) fails five grid tests at grid_behaviour.rs:52 (AppWindow::new on a non-init thread); nextest passes and CI uses it; builders' printed commands should say nextest.
- [rw244-tab-test-wrap-comment] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-s2-1204.md#n2 repo=rw :: The two changed Tab tests (dashboard_accessibility.rs, keyboard.rs) drop the explicit traversal-wraps-to-the-start assertion for a loop that breaks on first repeat; equivalent, but a one-line comment saying so would help.
- [deep-l2-open-note-unconfirmed] status=open grade=M kind=funds owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l2-1204.md#minor repo=rw :: Open epoch holding only unconfirmed coins gets the empty-wallet note (wallet/screen.rs:269-275); heading and solid should follow any coins.
- [deep-l2-move-seconds-wait-heirs] status=open grade=M kind=funds owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l2-1204.md#minor repo=rw :: Move forward lead (action/mod.rs:842-864) is silent on heir access for seconds-wait wallets in an open epoch.
- [deep-l2-variant-case] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l2-1204.md#nit repo=rw :: Move in source line prints lowercase "variant {slot}" against vshort's "Variant {slot}".
- [deep-l2-spot-pager-notice] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l2-1204.md#nit repo=rw :: Spot-check pager shows a misengraved notice only on its own plate's page.
- [deep-l1-custody-own-key] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l1-1204.md#m1 repo=refugium-wallet :: root_custody counts only grown keys: with the Creator's own key drawn and a co-signer grown, a 2-of-2 path says "one additional signature is needed" though root 1's holder alone meets it; count the holder's own key (patch in report).
- [deep-l1-readme-custody-seats] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l1-1204.md#n1 repo=refugium-wallet :: README.md:37 says the creation summary shows "which seats derive from root 1"; the summary names people ("root 1 (Alice) can sign for Bob"), not seats; say "whose keys derive from root 1".
- [deep-l1-combined-replay-row] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-deep-l1-1204.md#n2 repo=refugium-wallet :: No repo row replays a combined-preset Mint or checks export/address/registration agreement beyond owner-heir+2of3-heir; the probes P2-P5 in review-codex-deep-l1-1204 (all 70 mintable sets) could become a committed row.
- [rw244f-clip-exempt-coarse] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-fold-1204.md#m1 repo=rw :: dashboard_accessibility.rs:109-117 exempts a column whose right edge passes window-74 by more than 0.5 px, however much of it shows, so a mostly visible last column with an unnamed numeral passes; exempt only when the column's left edge plus the numeral width passes the strip edge, or assert the numeral is absent exactly when the column is clipped past its centre.
- [rw244f-strip-edge-magic-74] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-fold-1204.md#m2 repo=rw :: The test hard-codes the strip's right edge as window width minus 74; a shell sidebar or padding change moves it and either exempts a whole column or fails a clipped one; read the strip's own right edge (the horizon viewport node) from the dump.
- [rw244f-paper-test-no-elide] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw244-fold-1204.md#n1 repo=rw :: paper_map_station_shows_its_heir_warning matches the full text string, which Slint keeps under overflow: elide, so a station too narrow to show even the tag passes; also assert the Note's width fits the tag at the test's station width.
- [cx1204b-seatkey-mainnet-lead] status=open grade=M kind=input owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s1.md#m-2 repo=rw :: a mainnet seat-key line on signet is refused with "no seed and no plate given"; refuse at plate_check with a network reason.
- [cx1204b-receive-wait-backup-kits] status=open grade=M kind=ux owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s1.md#m-3 repo=rw :: Receive's BMO step-7 reason names the sitting's backup checks even when none exist.
- [cx1204b-block-line-vs-session-tip] status=open grade=M kind=ux owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s1.md#m-6 repo=rw :: the node mark's block can run ahead of the session tip used by heir timing and Build, with no hint.
- [cx1204b-rw-crossrepo-ci] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s2.md#m-1 repo=rw :: w2_cross_repo_sitting rows are ignored and in no CI job; offline_paper_kit_round_trip passes against mr cd471167, w2_cross_repo_mr_sitting does not finish.
- [cx1204b-rw-handback-advance-tests] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s2.md#m-2 repo=rw :: Hand-back advance flag untested for missing record, Stale and navigate-away; plants v7a-d pass.
- [cx1204b-rw-backup-watch-tests] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s2.md#m-3 repo=rw :: Desktop backup_watch and arm_watch wiring has no gui test; plants gg1-gg4 pass.
- [cx1204b-rw-probe-tests-on-head] status=open grade=N kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/architect-record-seed-backups-1204.md repo=rw :: rw 8f5796e1 carries "PROBE s1 (review only)" tests at crates/refugium-view/tests/w2_sitting.rs:2722-2783 (eprintln PROBE lines); drop them or make them real rows.
- [cx1204b-paper-card-check-phrases] status=open grade=M kind=test owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s2.md#i-4 repo=rw :: Plant v5b (paper_checklist_line's "before engraving:" and "engrave nothing, record nothing" replacements) is caught by no test: those phrases print only in a non-root run's card-check line and the sitting example has a root; needs a root-less BMO sitting or a paper report on a preset.
- [cx1204b-s2-i1-recipe] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-s2.md#i-1 repo=rw :: Review s2 I-1's recipe (ListWallets empty) fails the Watch, not the Check; the revalidation refusal needs inputs whose Check is not Checked (done in scpp_open_saved_work_refuses_failed_revalidation).
- [cx1204bs-i1-other-states] status=open grade=M kind=test owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-rw247-s2fold-1204.md#2 repo=rw :: scpp_open_saved_work_refuses_failed_revalidation covers only NotEveryTied on open; plant r1c (restore_round.rs finish_checked sends VerifyRefused/ExportRefused/NothingToWatch to watch) passes; needs a saved kind-3 file whose Check refuses (hand-written save file).
- [cx1204bs-i1-opening-note] status=open grade=N kind=test owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-rw247-s2fold-1204.md#2 repo=rw :: plant r1d (`Step5State::NotEveryTied if !opening` without the guard) is caught by no test; assert has_label(T_EN_05) is false in scpp_open_saved_work_refuses_failed_revalidation.
- [cx1204bs-former-guard-test] status=open grade=M kind=test owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-rw247-s2fold-1204.md#3 repo=rw :: v4c (`&& !arg.former` in create/mod.rs kit_step) uncaught; test former_form_seat_check_is_not_copied_to_a_kit_card (Recorder former_check) is GREEN and FAILs with the plant; diff at coordinator/agent-reports/review-rw247-s2fold-1204-extra-tests.diff.
- [cx1204bs-paper-reason-test] status=open grade=M kind=test owner=codex-lifecycle-reopen filed=2026-12-04 src=coordinator/agent-reports/review-rw247-s2fold-1204.md#3 repo=rw :: v5d uncaught; add open_step(6) and an action_bar reason assertion to physical_copy_reports_follow_the_minted_wallet_and_each_medium (GREEN; FAIL with the plant at w2_sitting.rs:4534); diff at coordinator/agent-reports/review-rw247-s2fold-1204-extra-tests.diff.
- [cx1204bs-stale-lines] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw247-s2fold-1204.md#1 repo=rw :: the I-3 commit message cites v6c/v6e/v6i FAIL lines 4389/4416/4444; on a04d3ab6 they are 4403/4430/4458.
- [cx1204b-q03-check-again-repin] status=open grade=N kind=docs owner=none filed=2026-12-04 src=coordinator/reports/fold-rw247-s1-1204.md repo=rw :: SPEC_screens_plan.md Q-03 quotes CHECK_AGAIN_TEXT pinned at texts.rs@9eb7c616:L19 (an older text); the text is now "Press Check and open wallet to check this wallet again and read its balance." (rw#247 fold); add a new pinned row at the landed sha instead of editing the dated quote, and run spec-gate-screens-plan.sh.
- [cx1204bf-check-again-on-send] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-codex-1204b-folds.md repo=rw :: the check-again text (rw#247 fold s1 I-2) names "Check and open wallet" also on the Send and Receive gates, where that button is not shown (it is on the dashboard, balance.slint only); name the screen or show the button there.
- [nightly1205-testnet4-post29-row] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw249-1205.md repo=rw :: crates/refugium-node/src/checks.rs:247 guard has no row for testnet4 on Core >= 29 with a signet_challenge field in the reply; add version 290_000, chain testnet4, expect no challenge line.
- [nightly1205-regtest-row-feature-gated] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw249-1205.md repo=rw :: pre_29_regtest_shows_challenge_not_shown_line runs only with the test-regtest feature, so a plain cargo test skips it silently (CI runs it); note it in the test or run it in the default feature set.
- [cx1204u-kit-title-cr] status=open grade=M kind=input owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw248-s1-1204.md#m-1 repo=rw :: PublicKit::text comments titles/labels with str::lines (LF only) while intake splits on CR and LF, so a lone CR in a recipient name turns its tail into a record line; split on both.
- [cx1204u-saved-plate-seat] status=open grade=M kind=input owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw248-s1-1204.md#m-2 repo=rw :: from_saved puts a saved @N= Restore plate under seat N with only a syntax check when the notes lack its recipe; test it against the card's seat N as intake does.
- [cx1204u-saved-recipe-silent] status=open grade=M kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw248-s1-1204.md#m-3 repo=rw :: from_saved drops a record_plates refusal silently and the holder sees the all-seats fallback with no reason.
- [cx1204u-rebuilt-unmarked] status=open grade=N kind=ux owner=none filed=2026-12-04 src=coordinator/agent-reports/review-rw248-s1-1204.md#n-1 repo=rw :: Kits rebuilt from saved mint notes carry no rebuilt mark on their rows.
- [cx1204u-readback-ambiguity-test] status=open grade=M kind=test owner=none filed=2026-12-05 src=agent-reports/review-rw248-s2-1204.md#m1 repo=rw :: Readback finish() ambiguity guard (model.rs:125) and the intake network gate are untested.
- [cx1204u-saved-plain-dup-header-test] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/reports/fold-rw248-review-1205.md#i2-commit-a42eb106-saved-notes-binding repo=rw :: from_saved refusals of a plain-card kit (saved.rs:114) and of duplicate kit headers (saved.rs:92) still have no test that fails when the guard is removed; the s2 review gave no test text.
- [cx1204u-fallback-kit-all-seats-export] status=open grade=M kind=ux owner=none filed=2026-12-05 src=coordinator/reports/fold-rw248-review-1205.md#i5-commit-27cc61d1-fallback refs=cx1204u-fallback-export repo=rw :: Design call: saved_kits fallback() builds one all-seats kit (shown only when the saved notes rebuild no recipient kit, now pinned by s2_red_saved_kits_show_the_all_seats_fallback_only_without_mint_notes) that the holder can save or export, which hands every seat's public records to one recipient and conflicts with per-recipient export; decide to keep, mark or refuse its export.
- [cx1204u-saved-kits-second-file-test] status=open grade=N kind=test owner=none filed=2026-12-05 src=coordinator/reports/fold-rw248-review-1205.md#i4-commit-f284e3a1-stale-kit-views repo=rw :: The saved-kit clearing and stale-result tests (G6, G7) change the saved reference by editing the card digest; no test opens a second saved file while Restore holds the first, which is the route the reviewer named.
- [cx1204u-restore-step6-no-saved-picker] status=open grade=N kind=ux owner=none filed=2026-12-05 src=coordinator/reports/fold-rw248-review-1205.md#i5-commit-27cc61d1-fallback repo=rw :: An older setup file with plates opens in Restore on step 6, where the "Get public records from this wallet" picker is not shown (it is on steps 2 to 5), so the holder must go back to step 5 to reach the saved kits.
- [cx1204u-intake-other-network] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-s2-1204.md repo=rw :: scan intake does not refuse a record from another network (a signet card decoded under Main and Testnet in the s2 probe); Check is the authority and the scan status says "Run Check"; add a test, or refuse at intake.
- [cx1204u-kit-notes-card-change] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-s2-1204.md repo=rw :: the kit-notes drop on a card change (scan.rs:404-407) is untested; the title line could name an old refuge for a new card.
- [cx1204u-w-z4-guards] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-s2-1204.md repo=rw :: guards W (public_kit.rs:155) and Z4 (:148) are each redundant with the other; only removing both fails u10_export_reconstructs...; pin each alone.
- [cx1204u-read-kit-limits] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-s2-1204.md repo=rw :: read_kit limits (public_scan.rs:38-50), the UTF-8 refusal and the import epoch drop (:108) have no test.
- [cx1204u-recipient-exclusion] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-s2-1204.md repo=rw :: u10_export_reconstructs... compares saved against live kits only; nothing asserts that recipient i's records exclude recipient j's.
- [cx1204uf-qr-test-tautology] status=open grade=N kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-fold-1205.md#minors-nits repo=rw :: s2_red_kit_qr_encodes_the_record_text ends each row with assert_eq!(r.value.as_str(), v), where v is r.value.as_str(); drop it.
- [cx1204uf-is-err-only-tests] status=open grade=N kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw248-fold-1205.md#minors-nits repo=rw :: Five scan intake refusal tests (red_two_set_ids_in_checks, red_check_for_absent_seat, red_two_digests, red_damaged_key_part, red_two_different_seat_lines) assert only is_err(); add the refusal text so another refusal cannot satisfy them.
- [cx1204u-watch-question-locks-bulk-load] status=open grade=M kind=ux owner=none filed=2026-12-05 src=design/agent-reports/u10-journey.md#L5 repo=rw :: An open Watch wallet question on Restore step 6 locks editing, so Use all saved kits stays unavailable until the holder chooses Back on step 6; nothing on screen says so (Codex U10 journey, rw#248).
- [walk1205-plan-person-names] status=open grade=M kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/walk-sitting-acceptance-1205.md#step-3 repo=rw :: exported sitting plans carry person ids only, so mr-sitting, the print sheet and the public kit file name (public-kit-<set>-creator-creator.txt) say creator/heir1, never the holders' names (product choice owed).
- [walk1205-node-port-restart] status=open grade=M kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/walk-sitting-acceptance-1205.md#step-3 repo=rw :: Node screen keeps the cookie path but resets the RPC port to 38332 after restart; the refusal says "Press Retry when Bitcoin Core is running" while Core runs on another port.
- [walk1205-kits-passed-glyph] status=open grade=N kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/walk-sitting-acceptance-1205.md#further-nits repo=rw :: Backup kits shows "Wallet check passed" with the warning glyph.
- [walk1205-kits-passed-glyph] status=closed@20705681 grade=N kind=ux owner=none filed=2026-12-05 repo=rw :: Backup kits "Wallet check passed" now uses the pass glyph (closed on PR 251 merge; sha is the branch head's part commit).
- [walk1205-node-port-restart] status=open grade=M kind=ux owner=none filed=2026-12-05 repo=rw :: Error half done on PR 251 (db093e12: refused sign-in names the port, no Retry); the RPC port is still not kept across a restart, awaiting a ruling on its on-disk record.
- [walk1205-plan-person-names] status=closed@110a7e1d grade=M kind=ux owner=none filed=2026-12-05 repo=rw :: F8 done on PR 251: kit file name and file title carry role tokens, guide legend on screen (a09b4bce, 110a7e1d, 9329fe20).
- [walk1205-public-kit-name-in-file] status=closed@a09b4bce grade=M kind=secret owner=none filed=2026-12-05 repo=rw :: Public kit file line 2 now holds the role title, not the name (Q1).
- [walk1205-kits-json-names] status=open grade=M kind=secret owner=none filed=2026-12-05 repo=rw :: The closing `.kits.json` inventory carries kit and row titles with holder names; needs a token-based form on both write and read sides.
- [rw251-file-name-title-branches-untested] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw251-1205.md#m1 repo=rw :: PR 251 file_name role-differs branch, KitCard::file_title multi branch and guide_legend -emergency fold survive planted faults; add unit tests.
- [rw251-u5-spec-text-stale] status=open grade=M kind=docs owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw251-1205.md#m2 repo=rw :: SPEC_ui U5 row (:1807) and IMPLEMENTATION_PLAN_mr_gui_v1 (:3411) still show the old refused-sign-in text; update to the PR 251 text.
- [rw251-slint-glyph-legend-unrendered-test] status=open grade=M kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw251-1205.md#m3 repo=rw :: The closing pass glyph and the sitting legend are tested at the bridge property only; inverting the slint ternary or deleting the legend line passes.
- [rw251-legend-overflow] status=open grade=M kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw251-1205.md#m4 repo=rw :: Sitting guide legend sits outside the ScrollViews (create.slint:4137); a long legend could push the buttons off a small modal; unrendered, check it.
- [rw251-saved-file-title-redundant] status=open grade=N kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw251-1205.md#n1 repo=rw :: saved.rs file_title is redundant with the token title, so the from-saved half of walk1205_p1 pins nothing new.
- [rw257-fresh-approved-tui] status=open grade=M kind=test owner=fresh-recovery filed=2026-12-07 src=coordinator/agent-reports/arch-rw257-fresh-approved-sitting-1207.md :: fresh-recovery issues A and B through the bridge's continue-sitting (no button since 154900f5) and runs the approved route only to the helper's line refusal; drive the approved TUI on a pty in fresh.rs (libc::openpty, a port of mr tests/common/mod.rs Term, the creator-sheet frame rasterised to PNG for the `f` read-back as mr recovery_sheet.rs fixture_frame does, fingerprint typed into the GUI import) so approved GUI kits feed run_mr.py and the clean restore, then drop the line route; until then scripts/offline-sitting-journey.py (root and brian-liz) runs before each merge that touches the sitting, as it is in no workflow and went stale twice against the pin.
- [rw257-continue-sitting-no-button] status=open grade=M kind=test owner=fresh-recovery filed=2026-12-07 refs=rw257-fresh-approved-tui :: create.slint:618 continue-sitting has no invoking element since 154900f5, yet 14 w2_sitting_wiring.rs calls and fresh.rs drive it; when rw257-fresh-approved-tui lands, remove the callback or re-home those rows on approve-offline.
- [rw257-w2-si-02-approved] status=open grade=M kind=ux owner=w2-sitting filed=2026-12-07 :: after "Approve and start sitting" the window shows W2-SI-02 ("When it writes the hand-back ... reads it automatically"), but the approved return is read only after the fingerprint is entered (offline.rs:664-666).
- [rw257-retained-tip-test-swallows-refusal] status=open grade=M kind=test owner=none filed=2026-12-07 src=agent-reports/rereview-rw257-fold-1206.md#m1 repo=rw :: w2_sitting.rs:5327 retained_offline_approval_keeps_its_tip_and_locks passes with the retained branch planted back to approval_value(r, ..) (tip refusal off) because its `if let Ok(v2)` swallows the refusal; assert preview_offline_sitting(later).is_err() instead of tolerating Ok.
- [rw257-deadline-warning-desktop-only] status=open grade=M kind=ux owner=none filed=2026-12-07 src=agent-reports/rereview-rw257-fold-1206.md#m2 repo=rw :: catalog_deadline_warnings (run.rs:242) is wired only at the desktop Mint (mod.rs:4645), not at the offline approval, so a preset deadline under 144 blocks past the tip is approved silently on the desktop (mr's sitting warns "Soon" later); say in SPEC W2-28 that the offline warning is mr's, or add it to the approval review.
- [rw257-verify-plates-answer-inert] status=open grade=M kind=ux owner=none filed=2026-12-07 src=agent-reports/rereview-rw257-fold-1206.md#m3 repo=rw :: "Yes, verify the plates too" (create.slint PlateBlock) only records the answer (more_backup_check_answer has no caller); it changes nothing the user sees.
- [rw257-set-aside-wording-where] status=open grade=N kind=ux owner=none filed=2026-12-07 src=agent-reports/rereview-rw257-fold-1206.md#n1 repo=rw :: preview refusals say "set the approval aside first" while the button is outside the guide modal (it closes the guide); name where ("on the sitting step").
- [rw257-keep-earlier-refusal-text] status=open grade=N kind=ux owner=none filed=2026-12-07 src=agent-reports/rereview-rw257-fold-1206.md#n2 repo=rw :: the keep-earlier refusal text always says "the plan was exported again since", but keep_earlier_offline_approval also returns false when a new approval already exists (the button is hidden then, so unreachable).
- [rw-seed-guard-rarer-numbering] status=open grade=M kind=secret owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s1.md repo=rw :: Seed guard still passes rarer numbered layouts `(1) w`, `[1] w`, `#1 w`, `1- w`, `1 - w`, unspaced `1.w,2.w,...` and `w|w|...` (probe at 15fdfdfe); fails open, needs a holder pasting one of these less common layouts.
- [rw-pmd7r-record-stale] status=open grade=M kind=docs owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s1.md repo=rw :: IMPLEMENTATION_PLAN_mr_gui_v1.md:4450-4451 PMD-7r still "stands: ... words split on whitespace" though E6 (architect-secmn-stops-rw-1206) changed it; add the E6 pointer.
- [rw-seed-file-umask-existing] status=open grade=N kind=secret owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s1.md repo=rw :: S5 RREM retype `umask 077; cat > seed-<L>.txt` keeps the mode of a seed file made 0644 by the pre-fix command (truncation keeps the mode), and the umask stays 077 in the holder's shell afterwards; only for files made before rw#259.
- [rw-spec-5476-capital] status=open grade=N kind=docs owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s1.md repo=rw :: SPEC_ui_refugium_wallet.md:5476 "(§SL-12); On macOS each save" has a capital after a semicolon.
- [rw-sl18-until-then] status=open grade=N kind=docs owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s1.md repo=rw :: SPEC_gui_save_load_v0.md SL-18 item 8: the inserted macOS sentence now stands between "(Brian's standing rule)." and "Until then, ...", so "Until then" loses its A5b antecedent; move the sentence after the item's last sentence.
- [rw-token-grep-bearer-only] status=open grade=M kind=test owner=none filed=2026-12-07 src=coordinator/agent-reports/review-build-secmn-rw-5-1207-s2.md#m1 repo=rw :: ci/run-decision-test.sh greps only the literal Bearer on curl's argv; a plant using Authorization: token $RD_TOKEN fails only the "lookup sends no token" row, so the pair holds but the first grep alone is weak
- [rw-rw259-fold-commit-msg-line-ref] status=open grade=N kind=docs owner=none filed=2026-12-07 src=coordinator/agent-reports/rereview-rw259-fold-1207.md#n1 repo=rw :: commit 62d30fd1 message cites mr_panel.rs:543:5 where the line is 549 on head; ee17f007's GREEN line says see Summary line in report instead of printing it (commit messages, history only)
- [rw-e3-macos-runtime-unexercised] status=open grade=M kind=test owner=none filed=2026-12-07 src=coordinator/handoffs/coordinator-continuity.md repo=rw :: rw E3 (the macOS backup-exclusion module in refugium-view saveload/file.rs) is not exercised on macOS at runtime: the macOS CI leg builds only, so no row runs the exclusion on a mac
- [rw-gui-accept-disproved-card] status=open grade=M kind=ux owner=none filed=2026-12-07 src=coordinator/agent-reports/build-rw-mr-repin-cont-1207.md repo=refugium-wallet :: the GUI leaves CreateRequest.accept_disproved_card empty, so a holder whose mint is refused beside a disproving card (mr E113) has no GUI way to accept it; decide whether Advanced offers it as a consent
- [fresh-recovery-red-unwatched] status=closed@c540b391 grade=M kind=tooling owner=none filed=2026-12-07 src=coordinator/agent-reports/design-fresh-recovery-frequent-1207.md repo=rw :: no coordinator script or issue reads rw scheduled run results (fresh-recovery, ci nightly); a red nightly is seen only if Brian's GitHub email is; fix = alert job in the fresh-recovery head-watch PR. (fixed by rw#264: alert job opens one fresh-recovery-red issue)
- [rw-fresh-recovery-paths-third-party] status=closed@c540b391 grade=M kind=tooling owner=none filed=2026-12-07 src=coordinator/agent-reports/design-fresh-recovery-frequent-1207.md repo=rw :: .github/workflows/fresh-recovery.yml pull_request.paths lacks third_party/** (patched accesskit_atspi_common path dep, Cargo.toml:64); a third_party-only PR skips the check until the 06:00 nightly. (fixed by rw#264)
- [rw-nightly-helper-pin-red-noise] status=wontfix@brian-2026-12-07 grade=M kind=tooling owner=none filed=2026-12-07 src=coordinator/agent-reports/design-fresh-recovery-frequent-1207.md repo=rw :: ci.yml wallet recovery drill (nightly) goes red on every mr master move (pin tripwire; 12-07 run 47761664913; pin 1d8e3553 vs mr 2c501450), masking real recovery reds. Ruling: the tripwire stays hard; the coordinator re-pins ci/regtest/recovery-helper.rev after each mr merge touching its pathspec (rw#263 5561e6fc).
- [rw-pr-ci-windows-gap] status=open grade=M kind=tooling owner=none filed=2026-12-07 src=coordinator/agent-reports/recon-rw-nightly-red-1207.md repo=rw :: Windows-only test path-separator breaks (theme_tokens item4, selectable_drag) reached nightly and stayed red 5 nights; PR-time Windows coverage (and [skip ci] on 667270b3) was not examined here, confirm whether a PR-time path-separator check exists.
- [rw-alert-test-not-in-ci] status=open grade=M kind=test owner=none filed=2026-12-07 src=coordinator/agent-reports/build-rw-fresh-alert-1207.md repo=rw :: ci/fresh-recovery/tests/alert-test.sh is not run by ci.yml; wire it into the policy job beside run-decision-test.
- [rw264-alert-runlist-filter-untested] status=open grade=M kind=test owner=none filed=2026-12-07 src=coordinator/agent-reports/review-rw264-1207.md repo=rw :: The alert stub returns PREV_RUN unfiltered, so the `gh run list` jq filter and `--status success` are untested (removing `--status success` or using `select(true)` stays 19/19); last green may then be a green PR run and the issue diff wrong, never silent. Fix: have the stub emit JSON and check argv for `--status success`.
- [rw264-alert-label-force-untested] status=open grade=M kind=test owner=none filed=2026-12-07 src=coordinator/agent-reports/review-rw264-1207.md repo=rw :: `gh label create --force` is untested (dropping `--force` stays green); real gh errors when the label exists, which under set -e stops the alert on the second red after a close. Fix: the stub should fail `label create` without `--force`.
- [rw264-alert-dispatch-branch-closes-issue] status=open grade=M kind=tooling owner=none filed=2026-12-07 src=coordinator/agent-reports/review-rw264-1207.md repo=rw :: A workflow_dispatch on a feature branch that is green closes the main nightly's red issue (and a red one opens it); the ruling allows dispatch. Fix: close only when github.ref is refs/heads/main, or record it in the README.
- [rw264-fresh-concurrency-callgroup] status=open grade=N kind=tooling owner=none filed=2026-12-07 src=coordinator/agent-reports/review-rw264-1207.md repo=rw :: workflow_call from another repo whose event is push/pull_request puts the called run in group fresh-recovery-main or fresh-recovery-<ref> in the caller's repo; harmless unless a caller defines the same group name (deadlock). Note only.
- [rw-x04-create-race-remove] status=open grade=M kind=funds owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-rw-win-handback-1208.md repo=rw :: create/sitting.rs:1063-1071 (W2-X-04 copy step): after read_capped says NotFound, a create_new that fails (AlreadyExists when another process wrote the file in between) still runs remove_file(path), deleting the file it did not make; remove only when the create succeeded and the write failed.
- [rw-win-symlink-read-differs] status=open grade=N kind=input owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-rw-win-handback-1208.md refs=rw-cx1205-d6-order-lost repo=rw :: read_regular_bounded and offline::publish_identical refuse a symbolic link on Unix (O_NOFOLLOW, raw os text) but follow it on Windows (no FILE_FLAG_OPEN_REPARSE_POINT); since d3863349 (rw#257) a linked hand-back reads on Windows and is refused on Unix, and no spec row says which is ruled.
- [rw-win-backup-priv-doc] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-rw265-s1.md#n1 repo=rw :: FIX_rw_handback_folder_windows D2 says the backup-semantics bypass needs SeBackupPrivilege enabled, "which Refugium Wallet never does"; a process inheriting an enabled privilege from its parent can read past a denying DACL; the hand-back relies on no ACL, so docs only.
- [rw-win-hb-doc-history] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-rw265-s1.md#n2 repo=rw :: FIX_rw_handback_folder_windows section 0 says d3863349 introduced read_regular_bounded; it changed read_capped in place, and 72a6494c extracted read_regular_bounded.
- [rw-win-nonfile-sibling-rows] status=open grade=N kind=test owner=none filed=2026-12-08 src=design/FIX_rw_handback_folder_windows.md repo=rw :: No row puts a folder at the closing-out path (W2-C-03 with not a regular file) or at an offline publish path (A conflicting file exists at <path>.); FIX_rw_handback_folder_windows C1/C2 give them the Windows open flag, but only cx1205_rwa3_handback_cap_edge (3) runs a folder on the windows job.
- [rw-cx1205-d6-order-lost] status=open grade=N kind=docs owner=none filed=2026-12-08 src=design/FIX_rw_handback_folder_windows.md refs=rw-win-nonfile-sibling-rows repo=rw :: d3863349 (rw#257) replaced FIX_cx1205_rw_create D6's metadata-before-open read with open-then-check and did not amend D6, whose every-platform reason it dropped; the Windows folder text regressed (nightly 47999585876). D6 still describes the old order.
- [mrgui-mrsitting-version-skew] status=open grade=I kind=ux owner=none filed=2026-12-08 src=coordinator/handoffs/coordinator-continuity.md repo=rw :: mr-gui main launched mr-sitting 0.1.0-alpha.3 (19ce867f, installed by install-constellation.sh) with a refugium-approval-<id>.json it cannot read; the holder saw only "mr-sitting: plan ... line 1: not this file's text: no line end at the end of the file" (Brian 2026-12-08). mr-gui should check mr-sitting's version or capability before the sitting and say plainly that mr-sitting is too old and which version it needs.
- [rw-fresh-alert-prev-green-branch] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fresh-recovery-nightly-only-1208.md repo=rw :: ci/fresh-recovery/alert.sh:44 picks the last green run without a branch filter, so a green feature-branch dispatch becomes the "changed since last green" baseline of a red nightly; add `--branch main`.
- [rw-heir-swap-stderr-hidden] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/rereview-heir-nightly-i1-1208.md repo=rw :: kit_spend.py:381-386 captures stderr with swap=True and never prints it, so when the control fails the `require` message names only the people and the log has no signer traceback; add `refused.stderr[-500:]` to the `require` message, or print `refused.stderr` to sys.stderr when the `require` is about to fail.
- [rw-heir-count-silent-fail] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/rereview-heir-nightly-i1-1208.md repo=rw :: run.sh:96 (the success-path count) exits silently under `set -e` when the count is not 5, so the nightly goes red with no FAIL line and the display grep after it is never reached; put the display grep before the count check, or write `[[ ... == 5 ]] || { echo 'FAIL heir drill: expected 5 PASS lines' >&2; exit 1; }`.
- [rw-heir-refusal-regex-loose] status=open grade=N kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/rereview-heir-nightly-i1-1208.md repo=rw :: The run.sh refusal regex (pasted three times) lets `Brian refused as non-final` and `Liz ...` forms through because the two names are one alternation, which is harmless as the count is exact; anchor each form to its name and hold the regex in one shared variable so the three sites cannot drift.
- [rw-blind-heir-earlier-cli-check] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-blind-heir-rw270-1208.md#m1 repo=rw :: Commit the earlier-CLI control as a regression check: a small tests/ script that runs the instruction regex on a good and an old mr export line, plus a stubbed fresh-run routing check, so a later edit cannot weaken the regex or the routing unnoticed.
- [rw-blind-heir-combined-prelude] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-blind-heir-rw270-1208.md#m2 repo=rw :: wallet_surface/run.sh --personal-kits-only repeats the full prelude (preflight, cargo fetch, finalizer build) in a combined nightly; costs time against the 120-minute timeout, not correctness.
- [rw-blind-heir-mr-pr-nightly-only] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-blind-heir-rw270-1208.md#m3 repo=rw :: PR mode for the mnemonic-refugium (CLI) subject runs only wallet cases, so the next-window continuation line is checked nightly only (rw#268 ruling; noted for awareness).
- [rw-blind-heir-readme-blank-lines] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-blind-heir-rw270-1208.md#n1 repo=rw :: wallet_surface README.md has two blank lines before the new heading.
- [rw-blind-heir-readme-both-empty] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-blind-heir-rw270-1208.md#n2 repo=rw :: wallet_surface README 'Both ... finish empty' holds only for the Refugium wallet; the scenario excludes BIP85 child wallets (already stated).
- [rw-monkey-session-bus-picker-hang] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-handback-no-typed-hash-1208.md repo=rw :: monkey.rs:1587-1589 removes DISPLAY, WAYLAND_DISPLAY and XDG_RUNTIME_DIR but not DBUS_SESSION_BUS_ADDRESS, so on a desktop session the OS picker (picker.rs:54-74, thread refugium-chooser) waits on the portal and settle never goes idle: monkey_default_run seeds 1 (action 885 "Choose the sitting folder") and 14 (action 715 "Export the plan and start the sitting") fail "one action did not return within 20s" in every run on 13764k (seed 1: 3 of 3, seed 14: 2 of 2) and pass with the variable unset (replays: 4.1 s, 25.6 s); remove it in the walk environment.
- [rw-handback-compare-rule-spec] status=open grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-handback-c1-1208.md repo=rw :: design/SPEC_w2_mr_gui_sitting.md does not state when the offline result import asks the one-press result check (always, unless the mark mr-sitting writes in $XDG_RUNTIME_DIR names the exact result read at the return path); the rule lives only in mr SPEC_offline_sitting_finalization.md:25 and refugium-view offline.rs delivered_here.
- [rw-mark-guards-untested] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-handback-folds-1208.md#m-2 :: delivered_here's absolute-path, group-write, symlink and size guards have no test (all four mutations survive 2397 tests); add rows RC-13..16.
- [rw-mark-macos-doc] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-handback-folds-1208.md#n-2 :: delivered_here's not-Unix comment leaves macOS unstated (unix, reads a mark, none can exist there).
- [rw-mark-serde-order-assumption] status=open grade=N kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-handback-folds-1208.md#n-3 :: The no-press import relies on serde_json without preserve_order in both mr and rw (mark = sha256 of mr's bytes, rw hashes the re-serialised value); no cross-repo test.
- [rw-gui-journey-far-lock] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-gui-journey-rw271-1208.md#m1 repo=rw :: visible_wallet_journey.py oracle and heir check use kit_spend.HEIGHT 1_260_000 as a far absolute lock; Brian 12-08: drills use after(tip+1) / older(1) so tests run fast.
- [rw-gui-journey-shallow-checkout] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-gui-journey-rw271-1208.md#m2 repo=rw :: gui-backup-journey.yml checks out at depth 1 while fresh-recovery.yml (the proven lane) uses fetch-depth 0; match it or rely on the first dispatch.
- [rw-gui-journey-heir-no-script-check] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-gui-journey-rw271-1208.md#m3 repo=rw :: The heir check asserts locktime, non-final sequence and a complete finalize only; finalizepsbt skips CLTV so heir can spend is not script-validated (a near lock per M1 would allow testmempoolaccept).
- [rw-gui-journey-pool-share] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=coordinator/agent-reports/review-codex-gui-journey-rw271-1208.md#m4 repo=rw :: The 06:00 fresh-recovery and 06:30 GUI journey nightlies (each up to 120 min, cold build) share the self-hosted pool runner; may queue behind CI work.
- [rw-monkey-name-redraw-cost] status=open grade=M kind=perf owner=none filed=2026-12-08 src=coordinator/agent-reports/triage-rw-main-monkey-seed6-1208.md repo=rw :: People and roles Name field redraws the whole step on every keystroke (~20 ms; create_round.rs:438); a 24-word paste took 20 s CPU on a loaded CI runner and turned main red once (run 48195299074); skip the redraw when nothing displayed changed, or do it in the create-workflow redesign
- [rw-picker-start-sitting-alpha] status=open grade=M kind=ux owner=none filed=2026-12-08 src=agent-reports/fix-gui-folder-picker-start-1208.md repo=refugium-wallet :: picker first start prefers ~/sitting for alpha testing (Brian 12-08); revisit the default before a non-alpha release
- [rw-picker-handback-default-test] status=open grade=M kind=test owner=none filed=2026-12-08 src=agent-reports/review-and-land-rw272-1208.md repo=refugium-wallet :: w2_wire_handback_picker_start sets a sitting folder so the last-folder rule wins; it still passes when default_start is forced to None, so the hand-back chooser fallback to home or ~/sitting is untested; add a case with no sitting folder and no public_scan default test
- [rw-bincache-ignored-files] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=agent-reports/review-and-land-rw273-1208.md#m1 repo=rw :: bin_cache_key dirty check (git status --porcelain) ignores gitignored files, so a FRESH_WALLET_SRC developer tree with an ignored build-affecting file can still hit.
- [rw-bincache-outofkey-config] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=agent-reports/review-and-land-rw273-1208.md#m2 repo=rw :: bin cache key omits ~/.cargo/config.toml, RUSTC_WRAPPER/RUSTC_BOOTSTRAP and build.rs-read env; state in header or key them.
- [rw-bincache-store-failure-fatal] status=open grade=M kind=tooling owner=none filed=2026-12-08 src=agent-reports/review-and-land-rw273-1208.md#m3 repo=rw :: a failed bin_cache_store after a good build fails build_wallet_bin under set -e; make it a warning.
- [rw278-s1-n2-preset-refuge-atomic] status=open grade=N kind=ux owner=backup-workflow filed=2026-12-09 src=coordinator/agent-reports/review-rw278-s1-1209.md#minors-and-nits repo=refugium-wallet :: add_preset_refuge adds the refuge and new people before its fallible add_path/path_mut calls; a None leaves a half-built refuge reported as the cap (unreachable with today's catalog).
- [rw278-s2-item-number-untested] status=closed@ca24587b grade=M kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#m6 repo=rw :: checks.rs item 14's number is untested (mutant 14 -> 1 passes the suite); a gate with several items lists RF-S3 in the wrong order unnoticed. Assert `.n == 14` in rv_refuges_gate_refuses_17_paths.
- [rw278-s2-in-draft-untested] status=closed@ca24587b grade=M kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#m14 repo=rw :: overview.rs presets_to_add `in_draft` term (a preset draft's own preset is not offered again) is unguarded; mutant `in_draft = false` passes all 1494 tests. Add a Pw01 case on an Entry::Preset draft.
- [rw278-s2-preset-draft-cap-untested] status=closed@ca24587b grade=M kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#m15 repo=rw :: add_gate's Preset-draft branch (count of preset_names) is unguarded; mutant count 0 passes the suite, after which the add would materialize the draft and then fail with CAP_REASON, leaving the draft changed. Test a preset draft of 8 presets.
- [rw278-s2-add-start-default-untested] status=closed@ca24587b grade=N kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#m18 repo=rw :: saveload overview.rs add_start default `StartFrom::BuildMyOwn` is unguarded (mutant default Preset passes the suite); the fh_add tests choose explicitly. Assert the dialog's initial choice.
- [rw278-s2-export-17-paths-untested] status=open grade=M kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#checks repo=rw :: No test drives export_plan or begin_mint with a 17-path refuge; the enforcement is by shared gate (step3_gate_off) read, not by a test. Add one refusal test through export_line.
- [rw278-s2-add-refuge-as-preset-unguarded] status=open grade=M kind=ux owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#api repo=rw :: add_refuge_as(.., Preset(p), ..) does not check presets_to_add, so a caller can add a preset already in the Shape (only the dialog list hides it); and add_preset_refuge leaves a new refuge plus new people behind if `add_path` fails (returns None, state kept).
- [rw278-s2-r25-weak] status=closed@ca24587b grade=N kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=design/agent-reports/review-rw278-s2-1209.md#r25 repo=rw :: R25 (rv_add_preset_after_own_refuge) does not check the paths' catalog terms (mutant dropping set_catalog_terms is caught only by fh_mixed_refugium_round_trips); assert them in R25.
- [rw278-re-dead-test-tail] status=open grade=N kind=test owner=backup-workflow-rw-0 filed=2026-12-09 src=coordinator/agent-reports/rereview-and-land-rw278-1209.md#minors repo=refugium-wallet :: fh_add_on_preset_draft_keeps_holder_data returns after the refusal, so its add-and-keep-names body is now unreachable dead code; delete it or keep it for RW-1 when the gate lifts.
- [rw-rw1-port-remaining] status=open grade=I kind=test owner=rw-1 filed=2026-12-09 repo=rw :: 350 of 400 PORT tests of triage-rw1-deleted-tests-1209 are not ported; list in agent-reports/build-bw-rw-1-c-1209-not-ported.tsv
- [rw-rw1-drivers-shape-nav] status=open grade=M kind=tooling owner=rw-1 filed=2026-12-09 repo=rw :: scripts/offline-sitting-journey.py and scripts/visible_wallet_journey.py Create navigation still expects the pre-Shape pages; needs a live journey run
- [rw-rw1-dead-first-word-ui] status=open grade=N kind=docs owner=rw-2 filed=2026-12-09 repo=rw :: slint first-words property, CrFirstWord and toggle-first-word callback are dead after the first-word removal
- [rw-rw1-spec-r54-row] status=open grade=N kind=docs owner=none filed=2026-12-09 :: SPEC_backup_workflow R54 row says Next is not held; plan, DS-14 and RF-S4 say Next waits on the tick
- [rw1-from-draft-keys-not-sized] status=open grade=M kind=test owner=none filed=2026-12-09 src=design/agent-reports/build-bw-rw-1-d-1209.md repo=rw :: CreateModel::from_draft of a plane draft with catalog refuges leaves `keys` shorter than the seat count until the next change, so edit_key on a loaded draft is silently ignored (seen in named_preset_set_round_trips_and_mints_both_policies; not holder-visible while keys come from the hand-back).
- [rw1-heir-any-time-rule-unwired] status=open grade=M kind=funds owner=none filed=2026-12-09 src=design/agent-reports/build-bw-rw-1-d-1209.md repo=rw :: texts::HEIR_ANY_TIME ("An heir cannot keep seeds that spend at any time") has no producer on the plane; the Template rule had a test (rw241_s2_i4) that cannot be ported. Decide whether the plane needs the rule (an heir who also holds enough quorum seats) or the text is dead.
- [rw1-selection-deadline-warning-gone] status=open grade=M kind=funds owner=none filed=2026-12-09 src=design/agent-reports/build-bw-rw-1-d-1209.md repo=rw :: The Template warned at preset selection when a fixed deadline was too late (preset_warns_on_selection_when_its_fixed_deadline_is_too_late); on the plane action_bar().reason is None at steps 1 to 5 for young and mature nodes. Only catalog_deadline_warnings at Mint remains (triage I-2 group). Confirm that is the intended place.
- [rw1-classic-3of5-order-after-preset] status=open grade=N kind=ux owner=none filed=2026-12-09 src=design/agent-reports/build-bw-rw-1-d-1209.md repo=rw :: choose_slot_table(Classic) after a catalog preset is added leaves that refuge on "slots none" (no mr reorder refusal); choosing it before the preset gives the refusal. Check whether a refuge added earlier should follow a later slot-table choice.
- [rw1-spec-ui-plane-texts] status=open grade=N kind=docs owner=none filed=2026-12-09 src=design/agent-reports/build-bw-rw-1-d-1209.md repo=rw :: SPEC_ui_refugium_wallet.md section 8.3 lacks the plane's PAGE_TITLES[2], PAGE_INTROS[0], OTHER_CARDS_TEXT and RF_S4_OTHER_CARDS; create_texts_are_the_specs lists them as owed and fails when one reaches the spec.
- [rw-rail-step6-done-arm] status=open grade=M kind=ux owner=none filed=2026-12-09 src=agent-reports/build-bw-rw-1-e-1209.md :: refugium-view create rail_status has no Done arm for step 6 (Backup kits) although step_done(6) is true after the card check; the disc keeps its numeral on step 10 (g5_n2 pins this). The `5 if` arms were not shifted with the plane.
- [rw-w2-rc7-test-missing] status=open grade=N kind=test owner=none filed=2026-12-09 src=agent-reports/build-bw-rw-1-e-1209.md :: w2_wire_rc7_a_tick_lets_the_watch_read_the_same_file_again is deleted from w2_sitting_wiring.rs at HEAD and is not on the RW-1 triage list.
- [rw-w2-plane-cosigner-draws] status=open grade=M kind=ux owner=none filed=2026-12-09 src=agent-reports/build-bw-rw-1-e-1209.md :: on the plane the 2of3-heir preset plans cosigner seats as `make draws` and only creator and heir as grown from root 1 (letters B,E); the Template grew all four. Confirm that is intended.
- [rw-drill-folder-picker-local] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=agent-reports/build-bw-rw-1-f-1209.md :: the local `ci-fresh.sh nightly gui-journey` stops at the OS folder picker (no picker window) on this host for origin/main and the branch alike, so drivers cannot be checked past it locally; CI hosts show it.
- [rw-drill-ci-no-traceback] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=agent-reports/build-bw-rw-1-f-1209.md :: the gui-journey CI log keeps only stage identifiers, so a driver failure before the first stage (here in begin()) shows no cause; this cost three CI runs in RW-1. Consider printing the last error line.
- [rw1-import-backup-confirm-gap] status=open grade=M kind=funds owner=bw-mr-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m1 repo=rw :: RW-1 drops the import refusal "Confirm the backup and derivation path for each supplied seed..." (SPEC 3.3.1, RV/sitting/offline.rs accept) before DS-8's new backup for a brought seed lands in MR-2; on default branches between the two, a Brought seed is accepted with no backup confirm. PD-1 (no release between) bounds it; a ruling sentence in PD-5 should say so.
- [rw1-test-seam-gates-prod] status=open grade=M kind=test owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m2 repo=rw :: `any_make` returns false whenever the doc(hidden) pub seam `keys_by_hand` is set (create/mod.rs:2133) and `waits_for_handback` adds `&& !self.all_records()` (create/mod.rs:3238): production gates (other-cards question, Mint wait) branch on a test seam, and tests that use it never see the production gate.
- [rw1-start-deadline-warning-gone] status=open grade=M kind=ux owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m3 repo=rw :: The Start-time warning for a preset whose fixed deadline opens too late (`preset_deadline_warning`, origin/main create/seats.rs:49) is removed with no spec sentence; the codec LateUnlock refusal and `catalog_deadline_warnings` at Mint still catch it, later.
- [rw1-rf-g9-hidden-by-other-items] status=open grade=M kind=ux owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m4 repo=rw :: RF-G9 shows only when the file has no other loadable item (saveload/model.rs:679-682, the `[]` arm); a file holding an old Create draft plus a finished setup opens with no RF-G9 and the old draft silently not offered (SH-0).
- [rw1-restore-roles-known-false] status=open grade=M kind=ux owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m5 repo=rw :: restore/draft.rs:93,164 set `roles_known = false` always (was preset-made), so an old preset-made finished setup opened in Restore loses its heir wording ("one key" lines); no spec sentence.
- [rw1-approve-note-early] status=open grade=M kind=ux owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m6 repo=rw :: "This approval is saved in <file>..." (create_round.rs:2312-2319) shows whenever a save file is open, before any approval exists and with no offline review; SH-5 replaces the text at create.slint:4249, which showed only with the review.
- [rw1-approve-after-save-stale] status=open grade=M kind=ux owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#m7 repo=rw :: `approve_after_save` is not cleared when the Create save job fails to spawn (save_load.rs:1065-1070), so a later unrelated successful save runs invoke_approve_offline and starts the sitting without a new Approve press; needs a thread-spawn failure first.
- [rw1-draft5-keeps-keys] status=open grade=N kind=docs owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#n1 repo=rw :: Schema-5 drafts still write `keys`/`key_ids` when a hand-back filled them (create/draft.rs:346-351), against 4.7 "minus key records"; a documented PD-5 interim (public keys only), to delete in RW-2.
- [rw1-r54-impossible-case] status=open grade=N kind=docs owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#n2 repo=rw :: Plan R54 "phone wallet brought, no seed brought" cannot happen: the phone is brought exactly when its parent seed is Make::Existing (create/phone.rs), so DS-14's two cases are one.
- [rw1-dead-template-step2-ui] status=open grade=N kind=ux owner=bw-rw-2 filed=2026-12-09 src=coordinator/agent-reports/review-rw279-s1-1209.md#n3 repo=rw :: create.slint:4101 `Step2` (GlanceCard, Template rows) and the `toggle-extra-preset`/`manual-preset` bridge members are now unreachable or inert; delete with the Template in RW-2.
- [rw1-heir-deadline-far-future-silent] status=open grade=M kind=funds owner=none filed=2026-12-09 src=agent-reports/review-rw279-s2-1209.md repo=rw :: a preset's fixed heir deadline far past a young test chain's tip warns nowhere on the plane (Template warned at selection); mainnet unaffected; confirm.
- [rw1-driver-preset-paths-readonly-unasserted] status=open grade=M kind=test owner=none filed=2026-12-09 src=agent-reports/review-rw279-s2-1209.md repo=rw :: offline_sitting_gui.py prints Edit-named buttons on Refuges but asserts nothing for SH-3 read-only preset paths.
- [rw1-mint-gate-order-comment-drift] status=open grade=M kind=test owner=none filed=2026-12-09 src=agent-reports/review-rw279-s2-1209.md repo=rw :: create_round.rs mint_gate_order: comment says other-cards text, assert is HANDBACK_WAIT; precedence of the two gate reasons is unspecified.
- [rw1-same-seed-double-only] status=open grade=M kind=test owner=none filed=2026-12-09 src=agent-reports/review-rw279-s2-1209.md repo=rw :: same-seed consent flows (step5_bar_save_gate, mint_gate_order) run only against Recorder::gate_same_seed; no real-mr row until RW-2.
- [rw1-round-screens-deleted-for-rw2] status=open grade=M kind=test owner=rw-2 filed=2026-12-09 src=agent-reports/fold-rw279-r1-1209.md repo=rw :: Deleted as covering only the step 6 page or the Template executor page (PD-5): round_screens::create_step5_kits_on_screen (Template kit-card layout, "3 plates: ..." line) and round_screens::create_step5_executor_on_screen (Template-only executor page); RW-2 writes the plane's Backup kits page tests.
- [rw1-pw11-draft-keys-interim-pin] status=open grade=I kind=test owner=rw-2 filed=2026-12-09 src=agent-reports/review-rw279-s2-1209.md repo=rw :: draft.rs still writes keys/key_ids after a hand-back (spec 4.7 says none) as the interim keys block; pinned by sl_draft_schema5_keeps_handback_keys_interim; remove both with the Mint-page keys in RW-2.
- [rw1-fresh-recovery-brianliz-drawn-flow] status=open grade=M kind=test owner=rw-2 filed=2026-12-09 src=agent-reports/fold-rw279-r1-1209.md repo=rw :: The owner/heir fresh-recovery drill picks Grown from root 1 in the GUI because its CLI journey (brian-liz) is written for the root; no drill walks the SH-4 default (every seed drawn) through the sitting to a spend.
- [rw1-fresh-recovery-grown-pick-unasserted] status=open grade=M kind=test owner=rw-2 filed=2026-12-09 src=agent-reports/review-rw279-r2-1209.md repo=rw :: scripts/offline_sitting_gui.py begin() picks "Grown from root 1" in a 4-pass scroll loop with no assertion that any pill was found or pressed (0 pills silently no-ops); add `assert` that the count of picked pills equals the seed count so a GUI regression fails at the pick, not later in the CLI journey.
- [rw-v2-remake-refusal-wording] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/architect-rw2-groupb-1209.md repo=rw :: v2 import re-make refusals (offline.rs:565-573) show a bare fragment with no next step; text not in SPEC 5.
- [rw2-held-export-accepted] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/architect-rw2-red20-1209.md repo=rw :: after an accepted import, a Shape change plus Export drops the accepted approval without HELD_EXPORT (offline.rs:242); the spec does not decide whether it should be held
- [rw2-import-minted-wording] status=open grade=N kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/architect-rw2-red20-1209.md repo=rw :: the import-time temp-folder refusal (run.rs:155) says "nothing was minted" after Mint is dropped, and the picker title (picker.rs:93) is outside the 3.3.1 rename; wording open
- [rw2-walk-input-record] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/build-bw-rw-2-1209.md repo=rw :: KIND_WALK_INPUT 0x0010 is the builder's record beside 4.8's walk record; the spec is silent
- [rw2-keyless-path] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/build-bw-rw-2-1209.md repo=rw :: ruling 2 (keyless path never counted) is provisional, parked for Brian
- [rw2-ab-private-runtime] status=open grade=M kind=tooling owner=none filed=2026-12-10 src=coordinator/agent-reports/build-bw-rw-2-1209.md repo=rw :: scripts/offline-sitting-journey.py run_ab, run_issue and the tmux socket use $XDG_RUNTIME_DIR; a run outside a private runtime touches /run/user/1000. run_issue now refuses a non-empty runtime; make ab refuse unless XDG_RUNTIME_DIR is an empty private directory too.
- [rw2-photo-decoder-scale] status=open grade=M kind=tooling owner=none filed=2026-12-10 src=coordinator/agent-reports/build-bw-rw-2-1209.md repo=rw :: scripts/offline-sitting-journey.py: the photo decoder reads a scale-dependent subset of dense QRs; some recovery-data parts fail at every whole-page scale; the per-code photo fallback is the workaround (it only ever ran after the part(s) regex fix in f2b4079e), root cause (decoder) is open.
- [rw2-wire-autoread-flake] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/build-bw-rw-2-1209.md repo=rw :: crates/mr-gui/tests/w2_sitting_wiring.rs w2_wire_autoread_waits_while_guide_open failed once in a full gate nextest run ("a job or an mr call did not end", settle() at line 238, 6.7 s) and passes 12/12 alone; cause unknown, suspect an early slint quit_event_loop under load; passed in the gate and rowcount runs of continuation 17 and 18.
- [rw2-xrepo-unrun] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/architect-rw2-8789-1210.md repo=rw :: crates/mr-gui/tests/w2_cross_repo_sitting.rs w2_cross_repo_mr_sitting (the example shape on the approval route) runs in no workflow or script (grep of *.yml, *.sh, *.py, *.toml and *.conf finds no caller); add it to wallet_surface/run.sh or a nightly, or record why manual is enough.
- [rw2-ab-phone-file] status=closed@d058cfe9 grade=M kind=tooling owner=none filed=2026-12-10 src=coordinator/agent-reports/architect-rw2-8789-1210.md repo=rw :: scripts/offline-sitting-journey.py run_ab's holder-file loop wrote phone.txt only when a plate key starts with "hot" and no W1 consumer read it; one shared writer (write_holder_files) now serves ab and issue and fails unless exactly the drill's set is written (2026-12-10: done in d058cfe9).
- [rw2-epoch-wiring-row] status=closed@de9a8d7a grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/rereview-rw2-cont10-17-1210.md repo=rw :: crates/mr-gui/src/balance_round.rs:1292 the (k, e) epoch passed to the limit hook was covered by no row (planting 0 for e passed every rw2_receive row) (2026-12-10: row rw2_receive_asks_the_limit_at_the_wallet_epoch added in de9a8d7a, plant RED, gate PASS).
- [gdrill-normalise-run-values] status=open grade=M kind=tooling owner=none filed=2026-12-10 src=coordinator/reports/gdrill-rw2-premerge-1210.md repo=rw :: the G-DRILL checker must normalise run-random numbers and hex in PASS lines before rule (b).
- [rw-windows-nightly-mr-sitting-bin] status=closed@ff18dde1 grade=I kind=tooling owner=none filed=2026-12-10 src=coordinator/agent-reports/review-rw285-ci-mrsitting-1210.md#i1 repo=rw :: The nightly windows job ran rv_printed_sitting_commands_use_plan_network (create_6_9.rs) with no MR_SITTING_BIN (2026-12-10: fixed in rw#286, spawn blocks gated cfg(unix); full=true run 48633702217 green).
- [rw-windows-gui-tests-compile] status=closed@ff18dde1 grade=I kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/fix-rw-windows-mrsitting-1210.md repo=rw :: mr-gui gui_tests did not compile on x86_64-pc-windows-gnu (w2_sitting_wiring not found via tests/common/imported.rs, since 44d16f57) (2026-12-10: fixed in rw#286, imported module and its users gated cfg(unix)).
- [rw-windows-clippy-w2sitting-deadcode] status=closed@ff18dde1 grade=I kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/fix-rw-windows-mrsitting-1210.md repo=rw :: clippy (windows-gnu) failed on dead code C_02 and expected_i8 in refugium-view tests/w2_sitting.rs (2026-12-10: fixed in rw#286, gated cfg(unix) with their sole user).
- [rw-gui-autoread-load-flake] status=closed@53b92502 grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/fix-rw-autoread-flake-1210.md repo=rw :: mr-gui w2_sitting_wiring tests failed under CPU starvation ("a job or an mr call did not end", :238): a repeating quit timer queued a second Quit that ended the next settle loop (2026-12-10: fixed in rw#287, one-shot quit guard in run_until, run_held, run_held_leaving).
- [rw-create69-behaviour-overgated] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-rw286-windows-lane-1210.md#m1 repo=rw :: crates/mr-gui/tests/create_6_9_behaviour.rs: eight rows and minted_preset are gated cfg(unix) though only rw2_gap2b calls common::imported; they lose Windows coverage and the file-head comment is false for this file. Remove those gates (windows-gnu clippy clean per the reviewer) or fix the comment.
- [rw-create69-sitting-cfg-linux] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-rw286-windows-lane-1210.md#m2 repo=rw :: crates/refugium-view/tests/create_6_9.rs ~858/~873: mr-sitting spawn blocks are cfg(unix) but the helper ships on Linux only; a macOS lane would fail `mr-sitting runs`. Use cfg(target_os = "linux") on both blocks. Latent (no macOS lane).
- [rw-create69-behaviour-comment] status=open grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-rw286-windows-lane-1210.md#n1 refs=rw-create69-behaviour-overgated repo=rw :: create_6_9_behaviour.rs:4-5 comment ("only churn the file") gives cost, not the reason; reword with the over-gating fix.
- [rw-quit-guard-comment] status=open grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-rw287-autoread-flake-1210.md repo=rw :: w2_sitting_wiring.rs run_until guard comment (~1520) names only settle as the victim; say that every repeating quit_event_loop timer needs the one-shot guard.
- [rw-drill-scanned-timeout-silent] status=open grade=M kind=test owner=none filed=2026-12-11 src=agent-reports/review-rw290-drill-1211.md#q1 repo=rw :: scripts/offline-sitting-journey.py Walk.triggers.scanned (and typed) fall out of their 20 s wait silently; a timeout then re-enables the double answer. Call self.fail("<label> was not checked within 20 s") after the loop when the check text is absent, and add a test row with SlowPane(delay=10**6) expecting the failure.
- [rw-fresh-recovery-heir-log-tail] status=open grade=M kind=tooling owner=none filed=2026-12-11 src=agent-reports/review-rw290-drill-1211.md#q1 repo=rw :: ci/fresh-recovery/wallet_surface/run.sh run_personal_kits shows nothing of heir.log on failure, so run 48739400492 (failed 12.5 s after the build, cause unknown) cannot be diagnosed; print `tail -n 40 "$scratch/heir.log"` (or the last RuntimeError/fail() line) before the FAIL echo.
- [rw-drill-paste-handlers-result-wait] status=open grade=M kind=test owner=none filed=2026-12-11 src=agent-reports/review-rw290-drill-1211.md#q3 repo=rw :: offline-sitting-journey.py sheet_add_missing, sealed (and height/date/keep) paste and return at once, so go can answer a still-echoed prompt twice under load; give each a wait for its next screen, as typed/scanned have.
- [rw-drill-scanned-test-timeout-row] status=open grade=N kind=test owner=none filed=2026-12-11 src=agent-reports/review-rw290-drill-1211.md#q2 repo=rw :: test_offline_sitting_journey.py has no row for the never-checked path of scanned (see rw-drill-scanned-timeout-silent).
- [rw-f10-scan-from-same-chain] status=open grade=M kind=funds owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s1-1211.md#m-1 repo=rw :: F10 scan_from trusts the approval height/MTP on any node of the same chain name (no block hash, signet challenge not compared); check getblockheader(getblockhash H_ref).mediantime equals the approval MTP before using ScanFrom
- [rw-f10-e2-session-tip-wording] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s1-1211.md#n-1 repo=rw :: SPEC_ui E2 says a reference past the node tip gives 0; code compares the session tip and also gives 0 with no session tip; say so
- [rw-f10-set-inputs-held-born] status=open grade=N kind=funds owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s1-1211.md#n-2 repo=rw :: restore/draft.rs set_inputs clears parked but not held_born; clear it there too (today the parked filter in step5_kept covers it)
- [rw-f10-plan-row-item6-timestamp] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s1-1211.md#n-3 repo=rw :: IMPLEMENTATION_PLAN_mr_gui_v1.md:3660 watch_item6_import_objects still says every item 6 object has timestamp 0; add the F10 exception (SPEC_ui E2)
- [rw-f10-dead-guards] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s2-1211.md#m1 repo=rw :: born_in_sitting Brought-parent and records.is_empty() clauses and the Kept.born parked/card filter survive every plant; delete as dead or add a row that needs each.
- [rw-f10-overlap-release-kept-guards] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s2-1211.md#m2 repo=rw :: Overlapping guards in release/Kept (see the s2 I2 finding): remove one or test the other.
- [rw-f10-pass-guards-untested] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s2-1211.md#m3 repo=rw :: item_7 import flag, the s.height <= lastprocessedblock guard and the scan_from mediantime arm (s2 M4: equal blocks, later mediantime) have no row (plants import_flag, height_guard, ge_mt, no_mt_check survive).
- [rw-f10-born-preconditions-untested] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw294-f10-s2-1211.md#m5 repo=rw :: born_in_sitting preconditions self.minted and self.sitting.read (offline.rs) have no row; a finish without either can only be reached through other guards today, so likely redundant.
- [rw-f13-minted-conjunct-untested] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw295-f13-1211.md#m1 repo=rw :: The minted.is_none() and approval conjuncts of other_cards_shown have no test (plants A and B survive); a test with a Brought seed and a Minted card asserting no box kills B.
- [rw-f13-step4-site-untested] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw295-f13-1211.md#m2 repo=rw :: Step 4 OtherCards site (create.slint:3093) is untested (plant D, the old unconditional binding, survives); add a step-4 row with Brought seed, approval held and the box absent/present as the model says.
- [rw-f13-drill-assert-unrun] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw295-f13-1211.md#m3 repo=rw :: The F13 drill assert is unproven; the first run on a GUI session should be done against origin/main to see it fail there (RED), then at the head.
- [rw-f13-e1-text-thrice] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw295-f13-1211.md#n1 repo=rw :: The E1 text repeats the same long parenthesis three times in the SPEC (:4501, :4817, :5205); one sentence plus two references would not drift.
- [rw-dashvis-edge-bar-stale-comment] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw296-dashvis-1211.md#m1 repo=rw :: edge-bar.slint:62-64 says the row is kept whether or not a button shows so the page does not jump, but with if at 3 sites the row is gone when inactive; update the comment (the Register site still follows the old rule).
- [rw-dashvis-r3-test-one-site] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw296-dashvis-1211.md#m2 repo=rw :: dashvis_hidden_edge_bar_leaves_no_band runs Map at 1440 only; the other two if sites (EpochMatrix at presentations.slint:61, station map at station-map.slint:103) are untested; add rows for Cards and Guided at the same width.
- [rw-dashvis-edge-bar-active-dead] status=open grade=N kind=ux owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw296-dashvis-1211.md#n1 repo=rw :: EdgeBar active input is always true at its 3 sites; the height ternary for 0px survives only for the Register site (harmless dead branch).
- [rw-approval-readd-not-undone] status=open grade=M kind=ux owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s1-1211.md#m1 repo=rw :: After an offline approval, removing a person or path and re-adding it the same way gets new ids, so settings_differ (sitting/offline.rs:890) never matches again: step 5 stays closed and the import refuses RF-G8 although the holder followed "Undo the change"; only setting the approval aside helps (also architect-stale-approval-seed-edit-1211.md, second finding: add-then-remove moves only the id counters).
- [rw-approval-level-pill-changed] status=open grade=M kind=ux owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s1-1211.md#m2 repo=rw :: The Guided/Advanced pill after an offline approval closes step 5 with "The wallet settings changed after the approval was made" (level is in the compared draft); Advanced->Guided also drops consent ticks that switching back does not restore. Decide whether level is a wallet setting.
- [rw-w28-item4-heading-scope] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s1-1211.md#n1 repo=rw :: SPEC_w2_mr_gui_sitting.md:1228 W2-28 item 4 heading says "Edits at steps 1 to 3" but its rule (and the step-5 gate) also covers seat-step (step 4) edits such as a seed make.
- [rw-settings-differ-consents-unpinned] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s2-1211.md#m1 repo=rw :: Consents compare in settings_differ is untested (plant s2-11 survives; same gap existed in the import); tick a consent before the approval, untick_consent after, assert !step_open(5).
- [rw-approval-changed-guards-redundant] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s2-1211.md#m2 repo=rw :: The minted.is_none() and read.is_none() guards in offline_approval_changed are redundant behind the accepted guard in the offline flow (plant s2-10 survives); remove them or pin them with a test.
- [rw-settings-differ-err-silent-changed] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s2-1211.md#m3 repo=rw :: settings_differ(a).unwrap_or(true): an error in approval_configuration closes step 5 silently with CHANGED_AFTER and has no test (fails closed).
- [rw-approval-undo-one-direction] status=open grade=M kind=test owner=none filed=2026-12-12 src=coordinator/agent-reports/review-rw297-stale-s2-1211.md#m4 repo=rw :: Undo after an offline approval is tested for the Draws->Existing direction only (not Existing->Draws, and not seed-source known).
- [rw-reapprove-full-equality] status=open grade=M kind=ux owner=none filed=2026-12-12 src=coordinator/agent-reports/architect-stale-approval-seed-edit-1211.md repo=rw :: preview_offline_chain (sitting/offline.rs:423-436) compares the whole approval value, so after an add-then-remove pair or a tick change Review refuses CHANGED_AFTER while step 5 and the import accept; use settings_differ there too.
