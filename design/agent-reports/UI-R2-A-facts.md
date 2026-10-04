# R2 review, lens A (facts and consistency): SPEC_ui_refugium_wallet.md, draft 2

- **Spec under review:** `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` at 2cb9d22 (392 lines). "UI Lnn" = a line of that file.
- **Round 1 reports folded:** `design/agent-reports/UI-R1-A-facts.md` (1 C / 14 I) and `UI-R1-B-ux-safety.md` (4 C / 18 I).
- **Checked against:**
  - the mr1 spec, `mnemonic-refugium` `design/SPEC_refugium_mr1.md` at master 7433a91 ("mr1 Lnn");
  - the build at `/home/claude/mr-build` 2a5ff12 (`crates/mr-codec`, `crates/mr-cli`, `scripts/signet-rehearsal`);
  - `descriptor-mnemonic` at 6cf6599 (md-codec 0.48.4), for `md-signer-compat`;
  - project memory `/tmp/claude/memory/team/silo/*.md`;
  - `desktop-app/RECOMMENDATION.md`.
- **External facts** (Coldcard, Jade, BIP-39/85, Core) were checked against the mr1 spec's source-cited passages, the M15 scripts and the M15 device-run memory, not judged on plausibility. The heir card-mode fold (mr1 §5c "Heir card modes") is not on any pushed branch of `mnemonic-refugium` (checked `git ls-remote`: master, `claude/project-thread-4lxmv5`, `-15gou7`, `-3nge7z`). The only record of it is the team memory, cited below.
- **Allowed open items** (not flagged unless handled inconsistently): seeds between sittings (§10.3), the epoch-numeral mapping (§5.4), the Jade PIN server, the SeedHammer channel, the framework, and items marked *default*. FYI: memory `refugium-ui-brainstorm.md` L19 records Brian ruling the numeral mapping at 22:12 (Origin = epoch 0, numeral n = mr epoch n). That is exactly draft 2's recommendation, so §5.4 and §14 Q3 can close at the next fold.

---

## Part 1. R1 disposition (Critical and Important)

| R1 id | Verdict | Notes |
|---|---|---|
| A-C1 per-UTXO `older()` | FIXED | D-2 (L232-237), D-3 (L240-244), step 8 (L273) and §11 `.ics` (L365-367) all carry the per-UTXO opening, counted from each UTXO's confirmation height. |
| A-I1 crate names / boundary | FIXED | Crates named. M0 milestone and the GUI-free crates rule added. The line count is wrong: see A2-M1. The library list mixes in app logic: see A2-M10. |
| A-I2 mainnet refused | FIXED | `Error::MainnetUntilPr` is correct (`mr-codec/src/network.rs` L70, `error.rs` L20). There is a network choice, a band, and sBTC/tBTC. |
| A-I3 presets | FIXED | Names, `-tr` with the Jade line, `after(1,260,000)` epoch-0 on all three, Δ 65,536, `older(65535)`, slot table, `--reorder-slot`, privacy note and no plate count all match mr1 L10220-10305. |
| A-I4 lettered seed | FIXED | Matches mr1 L6178-6230. The new 24-word clause is stricter than mr: see A2-M2. |
| A-I5 12-word rule | FIXED | The refusal, its override and the hot-child exemption match mr1 L6185-6205. |
| A-I6 hot wallet | FIXED | Toggle, parent rules, history input, index, four-address check (mr1 L10656-10716). |
| A-I7 extra plates | FIXED | Mandatory, keyed seats excluded, attached to the creator's ms1 plate, labels from the library. The one-seed card is missed: see A2-M3. |
| A-I8 open guardrail | FIXED | The definition at L337-341 matches mr1 L8911-8925 word for word. |
| A-I9 epoch 0 / numerals | FIXED | Mapping pending (allowed). Steps 1-8 are now Arabic. |
| A-I10 signer facts | PARTLY | (a), (b), (d) and (e) are folded. Left from (c): mr1 offers only signet, testnet and regtest today (MainnetUntilPr), yet the device network modes are absent. A Coldcard must be in Danger Zone > Testnet Mode > Testnet4, or it fails "wrong chain" (memory `refugium-m15-signet-rehearsal.md`, device run 1). Jade has no signet setting and uses "testnet" (same memory, "Verified from firmware source"). Add both to the per-device guides of §4.3 and step 4. The channel list is also incomplete: see A2-M6. |
| A-I11 missing create inputs | PARTLY | Keys, sibling question, roles, slot table and hot-child history are now present. The tip `--height`/`--time` that `create` requires (mr1 L10165-10230) is still unmentioned, and so is where step 4 gets it (the node of §4.2, or typed when there is no node). Add it to step 4: "the tip comes from the synced node; with no node, minting waits". |
| A-I12 set-level verify / checklist | FIXED | Step 6 and §8.1. |
| A-I13 setup = one card | FIXED | §1 L28-32. |
| A-I14 secret channels | FIXED | §10.1 L331-333. A hot-child plate is a gap: see A2-M7. |
| B-C1 kit rule | FIXED | Step 5 states the one kit rule of mr1 L3449-3452 and L6406-6409. |
| B-C2 relative locks | FIXED | Same as A-C1. Every rate comes from the library (§5.4). |
| B-C3 secret lifecycle | FIXED | §10.1 and §10.3. Persistence is pending (allowed), but §8.2 assumes one answer: see A2-M8. |
| B-C4 gating | FIXED | §8.1. |
| B-I1 extra-plate placement | FIXED | See A2-M3 for the one-seed case. |
| B-I2 seed sources | PARTLY | Three methods, letters chosen by the user, existing seed by plate. **Left:** for a seed "made on the signer", nothing says how its words reach the engraver for the ms1 plate. The fix asked for "typed or scanned once for the ms1 plate, and the screen says plainly that this happens". Step 6 still forbids a "same seed" check for such a seed (L271), which implies the app never sees it, yet typed read-back of its ms1 plate gives the app the seed anyway. State the route (typed into the app, or typed on the engraver if that channel wins §4.4) and that the app then holds the seed. |
| B-I3 engraving | FIXED | Failure table, destroy-confirm, advance gating, blocker named. The fallback route is false: see A2-I3. |
| B-I4 load + pre-flight | **FIX WRONG** | The load guide is fixed. The pre-flight alternative "(or check it with `md-signer-compat`)" introduces a false fact: see A2-I2. The pre-flight also collides with step 7: see A2-M4. |
| B-I5 registration | FIXED | Names, compare-on-device, "recorded by this app", gap = fewer than quorum, SD deletion. Name details: see A2-M5. |
| B-I6 checklist, passphrases | FIXED | Passphrase per seed, kit sheets from the library, network choice. |
| B-I7 node | FIXED | §4.2. |
| B-I8 reminders, lead | FIXED | 180-day *default*, floor at `--min-lead`, `.ics` export. |
| B-I9 move flow | FIXED | Recovery manual §7a page. |
| B-I10 several setups | FIXED | §12. |
| B-I11 recovery manual | FIXED | §11. |
| B-I12 metadata | FIXED | §10.3, "Kept at" optional. |
| B-I13 amber / ice | FIXED | 1.02:1 confirmed (computed: #7CC4FF vs #F2B35B = 1.02). Icon and hatch rule added. `heir` token at 9.88:1 on `panel`. |
| B-I14 dates, locale, numerals | FIXED | §5.4. |
| B-I15 library API | FIXED | §4.1 table. |
| B-I16 resume/abandon | FIXED | §8.2, but see A2-M8. |
| B-I17 dashboard plates | FIXED | One sub-item left (define "last verified"), listed under R1 Minor/Nit below. |
| B-I18 hot key holder | FIXED | Step 3: shown once, never stored. D-1: watched by xpub. |

**R1 Minor/Nit not (fully) fixed:**
- **A-N2 (partly):** the channel list still omits Coldcard's Virtual Disk and NFC routes (A2-M6).
- **B-I17's sub-item:** "last verified" is still undefined for the plates the user holds (D-4, L245-247).
- **B-M7:** the mockups are acknowledged out of date (L12-13) but not yet fixed. That is fine for a spec; it is listed only for tracking.
- All other A-M*, A-N*, B-M* and B-N* items are folded.

---

## Part 2. New findings on draft 2

### Critical

None.

### Important

#### A2-I1: §9's heir modes contradict Brian's ruling and the spec thread's definition (executor-mode heir kit, sealed bag contents)
- **Severity:** Important (heir privacy is the ruling's whole purpose, and a builder would build the wrong kits).
- **Where:** §9, L301-308.
- **What draft 2 says:**
  - "Executor holds: the heir's kit holds their ms1 plate and the mk1 plates, but no card."
  - "Sealed: the card sits in the heir's kit inside a tamper-evident envelope". The other plates are left loose in the kit, under step 5's one kit rule ("one mk1 plate for every other seat").
- **What is true:**
  - Brian's ruling (2026-10-04 21:47) for Executor: "heir kit = own seed + note; executor kit = card, no seeds". The spec thread's definition (22:08, mr1 §5c "Heir card modes", PR pending): "Executor = heir kit holds own ms1 + note only, helper kit holds card + mk1 per seat". Memory flags this exact line of draft 2 as wrong.
  - Sealed: the spec thread's bag holds the **card + the kit's mk1 plates + a re-mint sheet**, because loose xpubs plus a guessable preset would leak. That reason applies to draft 2 directly. An heir holding their own seed and loose mk1 plates for every other seat can rebuild a preset template (`after(1260000)` + kΔ is public, mr1 L10300-10305) and derive every address without opening the envelope. The seal then protects nothing.
  - The sealed heir checks their seed by "seat check:" lines (`mr verify --seat-lines`, Brian "Seed-only check" 21:53), and the creator verifies the whole card before sealing (see A2-M12).
- **Evidence:**
  - memory `refugium-ui-brainstorm.md` L17 and L20;
  - memory `refugium-spec-thread-status.md` L14;
  - mr1 L10300-10305 (preset privacy: the deadline is a recognisable mark);
  - no heir-mode text on any pushed branch (`git ls-remote`).
- **Fix:**
  - Executor: "the heir's kit holds their ms1 plate and a note naming the executor; no card and no mk1 plates". The executor (`helper`) kit: card + one mk1 plate per seat.
  - Sealed: "the envelope holds the card, the kit's mk1 plates and the re-mint sheet; only the heir's ms1 plate and the notes stay outside".
  - Defer every kit composition to the mr1 §5c fold and `build_kits`, as §9 L310-311 already says. Do not restate contents that the fold has not yet fixed, or restate them from the spec thread's definition only.

#### A2-I2: `md-signer-compat` does not exist in the md workspace, and never could check this pre-flight
- **Severity:** Important (a builder would plan a dependency that is not there and a check it cannot make).
- **Where:** Step 4, L269 ("register member (0, 0) slot 0 on each chosen signer (or check it with `md-signer-compat`)").
- **What is true:**
  - `descriptor-mnemonic` at 6cf6599 has workspace members `md-codec`, `md-cli` and `xtask` only (`Cargo.toml` L3; `ls crates`). There is no `md-signer-compat` crate, and `git log --all -- crates/md-signer-compat` is empty in this checkout. The repo's CLAUDE.md line that names it as a sibling crate is stale.
  - When it existed (md-codec v0.7.0-v0.7.x), it shipped only `COLDCARD_TAP`, `LEDGER_TAP`, `validate` and `validate_tap_tree`: operator allowlists for **tap leaves** on Coldcard and Ledger (`design/FOLLOWUPS.md` L914 and L980).
  - So it could check none of what step 4 needs:
    - a `wsh()` member (the default preset form);
    - anything about Jade (wsh-only, 15 keys, the 511-character template, depth 12, 16 registrations);
    - whether a Coldcard runs EDGE.
  - Those limits are already computed and warned on per member by `mr` itself (mr1 L10318-10395: "Jade cannot register member (e, s) …", key caps per vendor).
- **Fix:** Drop the `md-signer-compat` alternative. The pre-flight is:
  - the library's per-member signer warnings (the mr1 L10318-10395 checks, exposed by `create_plan`); plus
  - a real registration of one member on each chosen device, plus a device-shown address compared with the library's.

#### A2-I3: No "route the mr1 spec documents" exists for engraving the card without the SeedHammer port
- **Severity:** Important (step 6 would print a route that does not exist, and the §8.1 gating then means Create can never finish).
- **Where:** §4.4, L144-146 ("Until it does, the card is engraved by a route the mr1 spec documents, and step 6 says so").
- **What is true:**
  - mr1 §8 (L13425-13430) says only: "Rust first … then a Go port in the SeedHammer fork so it can engrave and verify `mr1`".
  - No mr1 passage gives another way to engrave a card (searched for SeedHammer, engrave, by hand, stamp, punch, paper).
  - Memory MEMORY.md: "mr1 needs Go port in SeedHammer fork".
  - §8.1 (L278-280) requires every plate, the card included, to be verified before step 7. So until the port exists, no Create can reach registration or a first address.
- **Fix:** One of these:
  - (a) say plainly that step 6 is blocked for the card until the fork's `mr1` port ships, and that Create cannot complete before then (which may be acceptable, since mainnet is also blocked); or
  - (b) name an interim route (for example a manual steel stamp of the card string, read back through `verify_plate`) as a *pending* decision for Brian and the spec thread, not as something mr1 already documents.

### Minor

#### A2-M1: The M0 line count is wrong
- **Where:** L68-69 ("About 16k lines of `create` orchestration live in … `create.rs` and `create/*`").
- **What is true:**
  - `create.rs` plus `create/*.rs` is **6,518** lines (`wc -l`: create.rs 2,771; hotrun 748; kitrun 366; policy 540; seedrun 207; sibling 1,298; uprun 588).
  - About 16k (16,261) is the whole `mr-cli/src`, which also holds `export.rs` (2,931), `member.rs`, `verify.rs`, `upgrade.rs` and the rest. (R1 A-I1 carried the same slip.)
- **Fix:** "about 6.5k lines of `create` orchestration (and more in `export`, `verify`, `member` and `upgrade`, about 16k in all of `mr-cli`)". Scope M0 to what §4.1's table needs, including the `verify` set-level logic, which lives in `mr-cli/src/verify.rs` (405 lines).

#### A2-M2: "a chosen letter needs 24 words" is stricter than mr, and the app cannot enforce it
- **Where:** Step 3, L268.
- **What is true:**
  - mr rules out only **12-word** seeds with a chosen word 1. Its cap allows chosen material on 15-, 18- and 21-word seeds (at most 32, 64 and 96 chosen bits; mr1 L6180-6184).
  - `mr` "cannot see which bits were chosen". So an existing 18-word seed with a chosen word 1 is accepted by `mr` and cannot be told apart by the app.
  - Coldcard accepts 18 words; Jade only 12 and 24 (memory `refugium-m15-signet-rehearsal.md`).
- **Fix:** "Seeds made here are 24 words. A 12-word seed needs the `--accept-12-word` confirmation; other lengths follow mr's cap advice." Do not claim a 24-word rule for existing seeds.

#### A2-M3: The extra-plate placement misses the one-seed card
- **Where:** Step 5, L270 ("appear attached to the creator's ms1 plate they are stored with … never as a separate kit").
- **What is true:** On a card with one seed (the hot seat counted as its parent's), the extra plate "goes to a place of its own, away from that seed's ms1 plate", with its own label text (mr1 L6684-6687 and L6697-6699). No preset has one seed, but a Manual template can (for example a single seat plus its own hot child).
- **Fix:** "attached to the ms1 plate the library names, or, on a one-seed card, shown as a place of its own with mr's label".

#### A2-M4: The step-4 pre-flight registration collides with step 7
- **Where:** Step 4, L269 and step 7, L272.
- **What is true:**
  - A Coldcard "refuses a duplicate name or policy, so an earlier enrollment must go first" (`scripts/signet-rehearsal/run.sh` L96-97 and L284).
  - A Jade has only 16 registrations across all wallets (mr1 L13535-13537).
  - Registering member (0, 0) in step 4 and again in step 7's grid would fail on Coldcard, and would spend Jade slots twice.
  - "member (0, 0) slot 0" is also redundant: (e, s) = (0, 0) already names slot 0.
- **Fix:** Step 7 treats a pre-flight registration as done (same name from `registration_name`), or step 4 deletes it. Say which.

#### A2-M5: The registration-name rule is wider than the tested one, and Coldcard QR import ignores it
- **Where:** §4.3, L127-129.
- **What is true:**
  - The build's rule, tested on a device, is letters, digits, `-` and `_`, 1-30 characters (`run.sh` L89-93). On SD import, a Coldcard takes the wallet name from the **file name up to the first dot** (`run.sh` L84-85), so "printable ASCII" with `/`, spaces and the like is unsafe there.
  - A Coldcard QR import "names it by checksum" (`run.sh` L284), so a member registered over QR on a Coldcard Q does not carry `registration_name`'s name. USB `stxn` by name then fails ("named wallet not found", `run.sh` L402).
- **Fix:** Name rule `[A-Za-z0-9_-]`, ≤ 15 characters on Jade and ≤ 30 on Coldcard. Register on Coldcard by SD/Virtual Disk file (or USB). Record the name the device actually shows for a QR import.

#### A2-M6: The Coldcard channel list omits Virtual Disk and NFC
- **Where:** §4.3, L130-132 ("Coldcard Mk4/Mk5 USB and microSD; Coldcard Q adds QR").
- **What is true:** mr's own Coldcard checklist line names "microSD, Virtual Disk, NFC or QR" as PSBT routes (mr1 L11013-11016 and L2982). M15 registered by Virtual Disk import (memory, device run 1).
- **Fix:** "Coldcard: USB, microSD, Virtual Disk and NFC; the Q adds QR. Jade: USB and QR. Keys at Pr: USB only on both."

#### A2-M7: A hot child engraved on an ms1 plate breaks "shown once, never stored"
- **Where:** Step 3, L268, and §10.1, L331-333.
- **What is true:**
  - A role may list `hot`. That kit then holds "the child's own ms1 plate" (mr1 L6417-6421).
  - In that case the child's words also go through the engraver channel and read-back in step 6, and under the persistence option of §10.3 they would sit in the encrypted file.
- **Fix:** "the hot child's words are shown once for loading, and, when a role lists `hot`, engraved like any seed (§4.4)". Include the child in §10.3's seed list.

#### A2-M8: §8.2's step-6 resume assumes the pending persistence answer
- **Where:** §8.2, L291-292, against §10.3, L352-356 (*pending*).
- **What is true:** Under the in-memory alternative of §10.3, a quit in step 6 loses the seeds. Resuming "at the first plate not yet verified" is then impossible for any unengraved ms1 plate.
- **Fix:** "Under in-memory seeds, a quit in steps 3-6 returns to step 3 and lists engraved ms1 plates to destroy". Or mark §8.2's resume line as depending on §10.3.

#### A2-M9: `control-edge` fails 3:1 on `panel-raised`
- **Where:** §5.1, L169.
- **What is true:** `#4A6A95` against `#12284A` is **2.65:1** (WCAG relative luminance, computed). It is 3.27:1 on `panel`. Controls on a selected card or the current step (`panel-raised`) fall below 1.4.11.
- **Fix:** Lighten `control-edge` (for example to about `#5577A6`), or require 3:1 against both panels.

#### A2-M10: `handout` and `registration_name` are app logic, but §4.1 puts them in the format library
- **Where:** L82-83, against L86-88.
- **What is true:**
  - Tracking the "next unused address index" needs the app's own records of hand-outs and the node's history.
  - mr has no wallet state: `address` takes `--index` and only warns about the scan range (`mr-codec/src/handout.rs` `index_warning`, L874).
  - Device name rules are signer facts, not mr1 format.
  - §4.1's own rule puts non-format code in GUI-free crates of this repo.
- **Fix:** `mr-codec` exposes the index *check* (scan range, warnings). The used-index store and `registration_name` live in this repo's GUI-free crates.

#### A2-M11: Jade's template limit holds only when the keys are passed separately
- **Where:** §4.3, L117-119.
- **What is true:**
  - Jade measures whatever `descriptor` string the host sends. `mr`'s 511 figure is for the BIP 388 policy form with keys in `datavalues`. "A host that inlines the xpubs sends a far longer string and passes 511 at about four keys" (mr1 L10379-10384).
  - The 3-of-5 preset has 7 keys, so a builder whose Jade transport (for example async-hwi) inlines xpubs could not register it.
- **Fix:** "Register on Jade with keys passed separately (policy form); `mr`'s per-member warning assumes this."

#### A2-M12: The "verify run per kit" cannot be run by a sealed heir
- **Where:** Step 6, L271; §9, L301-304.
- **What is true:** Under the Sealed mode, the creator verifies the whole card before sealing, and the heir checks only their seed against the "seat check:" lines (Brian "Seed-only check", 21:53; memory `refugium-spec-thread-status.md` L14).
- **Fix:** For a sealed kit, run the kit verify before sealing, then seal. Print the seat-check lines on the heir's kit sheet.

### Nit

- **A2-N1:** L118 says Jade allows "a 512-byte template". mr's limit is 511 characters for the policy form, and it warns from 512 because a terminator may be needed (mr1 L10361-10364 and L10385). Say "511".
- **A2-N2:** L116 says EDGE is "6.4.0X or later". The Coldcard Q's EDGE builds carry a "QX" suffix (6.6.1QX, memory M15 "Brian's devices"). Say "an EDGE (X / QX) build".
- **A2-N3:** L240-241: "any non-owner path" has no meaning for the 2-of-3 and 3-of-5 presets, which have no owner key. Say "any path other than slot 0's owner or quorum path".
- **A2-N4:** L230-231: D-1 points to "§8 step 3" for the spending wallet's watch-only xpub. The purpose to watch (86, 84, 49 or 44) is fixed only in step 8's confirmation. Point there, and say the app stores the child xpub for that purpose.

---

R1 disposition: fixed 33 / partly 3 / not fixed 0 / fix wrong 1
New C/I/M/N = 0/3/12/4
