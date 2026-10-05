# R0-22 — owner-sync review of SPEC_framework_slint.md draft 24

Reviewer: independent adversarial review (subagent), 2026-10-05.
Target: `git diff origin/main -- design/SPEC_framework_slint.md` in /home/claude/refugium-wallet
(working tree, draft 24; origin/main = a8dd5f2). Owner documents: `claude/project-thread-rcj081`
fetched at **d376ce1** ("Plan draft 8, UI spec draft 22: fold the R28/R41 re-check, 09:25Z and
09:30Z"). That is three commits past 6cc002b: 23d2c43 (plan folds PLAN-R28, UI-R41 plan side and
09:20Z), 7abf801 (re-check RECHECK-R28-R41, 0C/0I), 59cf9f7 (FOLLOWUPS F9), d376ce1. Nothing was edited.

## Sources checked

- **Bitcoin Core `src/rpc/mining.cpp`, v26.0** (raw.githubusercontent.com, tag v26.0):
  - L704–713: the `RPC_CLIENT_NOT_CONNECTED` (`GetNodeCount == 0`) and
    `RPC_CLIENT_IN_INITIAL_DOWNLOAD` guards are both inside `if (!chainman.GetParams().IsTestChain())`.
  - `src/kernel/chainparams.h` v26.0 L101: `IsTestChain() const { return m_chain_type != ChainType::MAIN; }`.
    So signet skips both guards.
  - L767–769: on a signet chain GBT must be called with the `signet` rule. L773: it also needs `segwit`.
  - L943–944: `if (consensusParams.signet_blocks) result.pushKV("signet_challenge", HexStr(consensusParams.signet_challenge));`.
  - The same structure is in v27.0 (L720, L960) and in v28.0 and v28.2 (`miner.isTestChain()`, L725; `signet_challenge` at L967 and L968).
  - The template is built by `CreateNewBlock` on the current tip. Its internal `TestBlockValidity` does not check
    PoW or the signet solution, so it is expected to succeed on a signet node that holds only genesis.
  - **Draft 24's claim is correct** ("since before v26.0 … on a test chain it needs neither peers nor a
    finished IBD"). The only stated limit is `-rpcwhitelist` (`httprpc.cpp` v26.0 L188–217 refuses
    unlisted methods per user). The claim is verified from source; it was not run against a live node.
- **UI spec and plan at d376ce1**: §4.2, §10.1, §10.3, §15 R41 and "Re-check R28/R41" tables;
  plan A1, F9a, F9b, S1, S3, S7, R1, R4, and the PLAN-R28 table.
- UI §4.6.3 "Resume": View Secret is the Coldcard's ("Coldcard's View Secret, opened before any
  passphrase is applied"). Draft 24's §3 move is correct.

## Resolution of R0-21's Importants

- **R21-I1 (signet floor, P-15): RESOLVED against 6cc002b.**
  - The 29.0 choice is withdrawn, the 26.0 floor is kept, and the GBT mechanism is offered as a
    labelled proposal to A1 with a 26.0 fixture and the `rpcwhitelist` case.
  - "`testnet4` only from Core 28.0" is corrected.
  - Fold row 8 and the §10 intro are fixed.
  - The GBT fact is verified above.
  - **However, the owner has since answered.** Plan A1 at d376ce1 adopts a block-1-hash
    mechanism and rejects GBT on a false premise. See I1 below.
- **R21-I2 (secret displays in the tree): RESOLVED against 6cc002b.**
  - The Secret display row and the accessibility row now keep displays in the tree, with a per-word
    label and no value.
  - The test fails on a missing display or a label holding a word.
  - R41-M1 is cited, and P-14 and O-11 are updated.
  - **However, the label was changed by 09:30Z item 2** after 6cc002b. See I2 below.

## Important

### I1. P-15 still proposes GBT to A1, but the plan has ruled for block-1 hashes (09:25Z item 1), on a premise draft 24 shows to be false

Plan A1 at d376ce1 (fold PLAN-R28-M3, "Flagged to the framework thread (AD7)") does the following:
- On Core 29.0 and later, it records `signet_challenge` from `getblockchaininfo`.
- On 26.0 to 28.x, it records `getblockhash 1`. A node with no block 1 shows "still syncing" until it has one.
- The default signet's block-1 hash is pinned, UNVERIFIED until A1 checks it.
- It says: "`getblocktemplate`'s `signet_challenge`, present on older Core, is not used, since it needs
  a connected, synced node".

UI §15 "Re-check R28/R41" records 09:25Z item 1 ("plan A1's block-1 fallback") as kept.

Draft 24's P-15 does not reflect this:
- It still says "Candidate mechanism for A1: on Core 26.0 to 28.x, read the challenge from
  `getblocktemplate`".
- The Ruling line ("The A1 mechanism above is a proposal to the plan") and fold row 8 are therefore
  stale. P-15 now contradicts adopted owner text.

The plan's stated reason is factually wrong. On signet, GBT skips both the peer guard and the IBD
guard (v26.0 L704, `IsTestChain()` true for signet).

The difference matters for exactly the case 09:25Z cites, Brian's private-signet rehearsals on an older node:
- A fresh private signet with no block 1 stays "still syncing" under A1. GBT identifies it at once.
- The default-signet check rests on an UNVERIFIED pinned hash. GBT reads the challenge directly.

This is routed to no one. The plan sent AD7 to this thread, and draft 24 predates it.

**Fix:**
- Rewrite P-15 to record the plan's A1 mechanism and 09:25Z item 1 as the owner's ruling.
- Answer AD7 with the source facts: v26.0 mining.cpp L704 and L943–944, chainparams.h L101, and the
  same structure in v27.0 and v28.x.
- Leave to the plan whether GBT replaces the block-1 hash or is added beside it. Possible uses: an
  older node with no block 1 yet, and checking or retiring the pinned default-signet hash.
- Keep the `rpcwhitelist` limit.
- Update fold row 8.

### I2. The secret display label "Word 3 of 24, hidden" contradicts UI §10.1 as amended by 09:30Z item 2

At d376ce1, UI §10.1 reads: "its role and a label such as "Word 3, hidden" by default, and the word
count and the words only after the opt-in (UI brainstorm ruling 2026-10-05 09:30Z, item 2) [R41-M1,
RC28-M5]". Plan lane U's Done-when says the same, "with no word count" (plan L2672; PLAN-R28 row RC28-M5).

Draft 24 uses "Word 3 of 24, hidden" as the default label in five places:
- the Secret display row;
- the accessibility row, twice;
- P-14's ruling note;
- O-11.

That exposes the seed length (12 or 24) by default, which the owner now hides. The test does not catch
it: it fails a display label only if it "holds a word", not a count. This is the same class of
contradiction as R21-I2, and an implementer would follow the addendum's concrete label.

**Fix:**
- Change every instance to "Word 3, hidden", with the count and words only after the opt-in.
- Cite 09:30Z item 2 and RC28-M5.
- Extend the test: without the opt-in, a display's label that states the word count fails, parallel to
  "a field's label states a length".

### I3. G-15's answer to the 09:20Z ask ("G-10a's archive covers S7's image") is incomplete. It holds only for the flake-built OS image, and only if that image is built at R1's tag

G-15 answers the ask in two parts. It says the S7 image is "a release derivation: it is listed in
`release-drvs.txt` … rebuilds it and matches its line in `SHA256SUMS`". It also says "Nothing in it is
unexportable". Two gaps follow.

- **The S7 release is not only the flake's OS image.** Plan S7 is "S1's configuration … packed as S3's
  release file with the pinned F9b image". It ships with a signed trailer and manifest carrying H0's
  reference data (S3).
  - The F9b UF2 is built in another repository, `bg002h/seedhammer`, from the fork's own flake, with
    TinyGo 0.41.1. Its sources and toolchain are in no G-10a export.
  - The UF2 is also signed, so it is not bit-reproducible as shipped.
  - So "anyone can rebuild" (UI D2) does not reach the firmware that does the engraving, the most
    trust-critical component. G-15 says nothing of this.
- **Tag alignment is assumed, not stated.** The archive is made per release by the named release builder in
  R1 (plan R1, PLAN-R28-M10). S7 is a separate step with its own two-builder hash and Done-when, and it
  has a re-sign loop: "R4 publishes the last S7 release R2 passed".
  - The S7 image is in R1's `release-drvs.txt` only if it is evaluated from R1's release tag.
  - Nothing in the addendum or the plan requires that. If the tags differ, no archive covers S7 and no
    check notices.

**Fix:** state what the archive covers, and choose one of these:
- (a) S7's OS image is built at R1's release tag. Its line is in R1's `SHA256SUMS`, and S7's hash must
  equal it.
- (b) Each S7 release gets its own G-10a archive by the named release builder, and S7's Done-when says so.

Then say plainly that the F9b UF2, the signed trailer and manifest, and H0's reference data are inputs
from outside the flake that the archive does not rebuild. Add a §10 ask to F9b (or to the fork's tracker)
for the fork's own offline source archive, or record it as a residual for Brian.

## Minor

### M1. G-13, G-13a, O-10 and P-6 omit F9a and F9b, which the owners now gate on "addendum G-13" and "addendum G-13a" (09:30Z item 3)

The plan ties both fork releases to the addendum's gates:
- **F9a** passes on "addendum G-13's one-machine gate … as S1's do".
- **F9b** needs "two builders meeting addendum G-13a".

FOLLOWUPS F9 records the same (09:30Z item 3).

The addendum's text does not match:
- G-13a's interim still says "Only S7's signed image and R1 need the second builder". Its builder list
  says "plans A0, R1, S1 and S7".
- G-13's mechanism is written for this flake: two clean stores, `--rebuild`, NAR hashes, the static Nix.
- G-13a's third bullet (checking the named release builder's G-10a archive) has no counterpart for the
  fork's build.

Add F9a to the interim and F9b to the second-builder list. Say how G-13 and G-13a apply to the fork's
flake, or that the third bullet does not.

### M2. G-5a and P-16 state the USB-PD claim as fact. The owner now marks it unverified (09:30Z item 1)

UI §10.3 at d376ce1 adds "(a claim about the device, to be verified in the plan's R2 rehearsal; if R2
finds otherwise, "or an engraving" goes back into the closing sentence below; UI brainstorm ruling
2026-10-05 09:30Z, item 1) [RC28-M3]". It also confirms the edits beyond R41's proposals as owner
edits: the PD-supply sentence, the dropped "or an engraving", the §4.6.3 "Resume" pointer and
"provisioning's writes".

Draft 24 has none of this:
- G-5a says "so a crash interrupts a payload write, never an engraving" unconditionally.
- P-16's Reason does the same.
- P-16's Ruling cites only 09:20Z.

Add the R2 caveat, and cite 09:30Z item 1 in G-5a and P-16. G-5a's content rule should not drop
engraving from the claims a crash text may not make until R2 has verified the device.

### M3. "Proposals again" for P-7 and P-8 is stale

At d376ce1, plan R1 contains the archive and the attestation clauses (PLAN-R28-M10). It names the
named release builder's archive and `ARCHIVE-SHA256SUMS`. It names `ATTESTATION-1` with the release tag
and both sums. It requires each signer to sign only `ATTESTATION-1`, and every other signer to pass
G-10a checks 1–5. Plan R4 reads "mirrored by every builder; published with the first public release
(O-12)" (PLAN-R28-I2).

Draft 24's P-7 and P-8 Ruling lines ("added in this draft … proposals again") and the §10 intro's
list "(P-1, P-7, P-8, P-9, P-15)" should record them as folded. The same holds for P-9 if the plan
took the root `--offline`; check this when re-syncing.

### M4. G-15's new licence CI check is under-specified

"A CI check fails if any non-Refugium output in the export has a licence that is neither free nor
redistributable." The export holds `.drv` files and sources (fixed-output paths). Neither carries
`meta.license`: `meta` is not in the derivation's environment, and fetchers have no licence meta.
So the check cannot read licences "in the export".

nixpkgs already enforces "free or allowed" at evaluation through `check-meta`, once `allowUnfree` is
unset. The rule can be stated as an `allowUnfreePredicate` that admits only listed names whose
`meta.license.redistributable` is true.

If a separate check is still wanted:
- Specify it as an evaluation-time walk of the release closure's package `meta`.
- Say how a derivation with no `meta.license` is treated (fail closed, or an allow-list).

### M5. `--diagnostic` on Windows: "null or invalid" and the inheritance mechanics are not defined

- **The validity test is not given.** A GUI-subsystem process launched from a console on Windows 8 or
  later can carry non-null std-handle values, so "invalid" needs a concrete test. One option is
  `GetFileType(h) == FILE_TYPE_UNKNOWN` with `GetLastError() != NO_ERROR`. Otherwise the launcher may
  skip `AttachConsole` on a handle it cannot write to.
- **The inheritance mechanics are not named.** "Hands its stderr to the UI child by handle inheritance"
  depends on two things:
  - an inheritable handle;
  - `CreateProcess` with `bInheritHandles` and `STARTF_USESTDHANDLES`. Rust's
    `Command` with `Stdio::inherit()` does this; a hand-rolled spawn must too.

  The child, not being attached to the console, then writes through the inherited ConDrv handle.
  That should work on Windows 10, but it is not cited.

U1's three cases would catch a failure, so this is Minor. Name the check and the spawn mechanism.

## Nits

- **N1.** The fold rows for R0-1-completeness C1–C3, R0-1-facts I6 and I11 now read "…, pending
  (folded on PR 2; see owner sync)". "Pending" and "folded" together read as a contradiction. Use
  "was pending; folded on PR 2".
- **N2.** The header and the R0-21 fold section name the owner documents "at 6cc002b". Draft 25 should
  name the head it syncs to (d376ce1 or later), and cite 09:25Z and 09:30Z, since both rule on
  addendum items (P-15/A1, P-16, the §10.1 display label, F9a and F9b gates).

## Results by requested check

1. **R21-I1 and R21-I2 are both RESOLVED** as written against 6cc002b.
   - The GBT claim is verified against v26.0 source: `signet_challenge` at L943–944; the peer and IBD
     guards are skipped on signet, L704 with chainparams.h L101. It holds through v28.2.
   - Both areas have since been overtaken by owner changes: I1 (plan A1 and 09:25Z) and I2 (09:30Z item 2).
2. **New text:**
   - Windows `--diagnostic`: Minor gaps only (M5).
   - G-13, G-13a, O-10 and P-6 interim: correct for A0, S1, S7 and R1, but missing the fork gates (M1).
   - G-15 S7 archive rule: incomplete (I3). The licence check is under-specified (M4).
   - P-16 four owner edits: accurate as of 6cc002b (R41-M5, M6, N1 and N6 under 09:20Z), but stale
     against 09:30Z item 1 (M2).
3. **Owner documents at d376ce1:** the signet mechanism (I1), the display label (I2), the fork gates (M1),
   the PD caveat (M2), and the P-7 and P-8 fold state (M3) have changed and now conflict.

0C/3I/5M/2N
